# Записи 1683001–1684000

[По модулям](README.md) · [Предыдущий том](symbols-1683.md) · [Следующий том](symbols-1685.md)

<a id="sym-1683001"></a>

## boost::lockfree::detail::tagged_index::tagged_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 281 · prototype

```
boost::lockfree::detail::tagged_index::tagged_index(tagged_index const & rhs)
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1683002"></a>

## boost::lockfree::detail::tagged_index::tagged_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 283 · function

```
boost::lockfree::detail::tagged_index::tagged_index(index_t i,tag_t t=0)
```

AST · строки 283–286

```
283 Инициализирует — : index( i ), tag( t )
286 Пустое тело функции.
```

<a id="sym-1683003"></a>

## boost::lockfree::detail::tagged_index::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 290 · function

```
index_t boost::lockfree::detail::tagged_index::get_index() const
```

AST · строки 290–293

```
292 Возвращает index
```

<a id="sym-1683004"></a>

## boost::lockfree::detail::tagged_index::set_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 295 · function

```
void boost::lockfree::detail::tagged_index::set_index(index_t i)
```

Выполняет присваивание index из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–298

```
297 Записывает в index значение i
```

<a id="sym-1683005"></a>

## boost::lockfree::detail::tagged_index::get_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 303 · function

```
tag_t boost::lockfree::detail::tagged_index::get_tag() const
```

AST · строки 303–306

```
305 Возвращает tag
```

<a id="sym-1683006"></a>

## boost::lockfree::detail::tagged_index::get_next_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 308 · function

```
tag_t boost::lockfree::detail::tagged_index::get_next_tag() const
```

AST · строки 308–312

```
310 Объявляет — tag_t next = ( get_tag() + 1u ) & ( std::numeric_limits< tag_t >::max )();
311 Возвращает next
```

<a id="sym-1683007"></a>

## boost::lockfree::detail::tagged_index::set_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 314 · function

```
void boost::lockfree::detail::tagged_index::set_tag(tag_t t)
```

Выполняет присваивание tag из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в tag значение t
```

<a id="sym-1683008"></a>

## boost::lockfree::detail::tagged_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 320 · function

```
bool boost::lockfree::detail::tagged_index::operator ==(tagged_index const & rhs) const
```

AST · строки 320–323

```
322 Возвращает ( index == rhs.index ) && ( tag == rhs.tag )
```

<a id="sym-1683009"></a>

## boost::lockfree::detail::tagged_index::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 325 · function

```
bool boost::lockfree::detail::tagged_index::operator !=(tagged_index const & rhs) const
```

AST · строки 325–328

```
327 Возвращает !operator==( rhs )
```

<a id="sym-1683010"></a>

## boost::lockfree::detail::compiletime_sized_freelist_storage::compiletime_sized_freelist_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 347 · function

```
boost::lockfree::detail::compiletime_sized_freelist_storage::compiletime_sized_freelist_storage(Allocator const &,std::size_t)
```

Передаёт управление data.fill с аргументами  0 . Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает data.fill( 0 )
```

<a id="sym-1683011"></a>

## boost::lockfree::detail::compiletime_sized_freelist_storage::nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 352 · function

```
T * boost::lockfree::detail::compiletime_sized_freelist_storage::nodes(void) const
```

AST · строки 352–356

```
354 Объявляет — char* data_pointer = const_cast< char* >( data.data() );
355 Возвращает reinterpret_cast< T* >( boost::alignment::align_up( data_pointer, cacheline_bytes ) )
```

<a id="sym-1683012"></a>

## boost::lockfree::detail::compiletime_sized_freelist_storage::node_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 358 · function

```
std::size_t boost::lockfree::detail::compiletime_sized_freelist_storage::node_count(void) const
```

AST · строки 358–361

```
360 Возвращает size
```

<a id="sym-1683013"></a>

## boost::lockfree::detail::runtime_sized_freelist_storage::runtime_sized_freelist_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 374 · function

```
boost::lockfree::detail::runtime_sized_freelist_storage::runtime_sized_freelist_storage(Allocator const & alloc,std::size_t count)
```

AST · строки 374–383

```
374 Инициализирует — : allocator_type( alloc ), node_count_( count )
378 Если ( count > 65535 )
379   Вызывает boost::throw_exception( std::runtime_error( "boost.lockfree: freelist size is limited to a maximum of " "65535 objects" ) )
381 Записывает в nodes_ значение allocator_type::allocate( count )
382 Вызывает std::memset( (void*)nodes_, 0, sizeof( T ) * count )
```

<a id="sym-1683014"></a>

## boost::lockfree::detail::runtime_sized_freelist_storage::~runtime_sized_freelist_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 385 · function

```
boost::lockfree::detail::runtime_sized_freelist_storage::~runtime_sized_freelist_storage(void)
```

Передаёт управление allocator_type::deallocate с аргументами  nodes_, node_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает allocator_type::deallocate( nodes_, node_count_ )
```

<a id="sym-1683015"></a>

## boost::lockfree::detail::runtime_sized_freelist_storage::nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 390 · function

```
T * boost::lockfree::detail::runtime_sized_freelist_storage::nodes(void) const
```

AST · строки 390–393

```
392 Возвращает nodes_
```

<a id="sym-1683016"></a>

## boost::lockfree::detail::runtime_sized_freelist_storage::node_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 395 · function

```
std::size_t boost::lockfree::detail::runtime_sized_freelist_storage::node_count(void) const
```

AST · строки 395–398

```
397 Возвращает node_count_
```

<a id="sym-1683017"></a>

## boost::lockfree::detail::fixed_size_freelist::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 411 · function

```
void boost::lockfree::detail::fixed_size_freelist::initialize(void)
```

AST · строки 411–424

```
413 Объявляет — T* nodes = NodeStorage::nodes();
414 Цикл — for ( std::size_t i = 0; i != NodeStorage::node_count(); ++i )
415   Объявляет — tagged_index* next_index = reinterpret_cast< tagged_index* >( nodes + i );
416   Вызывает next_index->set_index( null_handle() )
418   Ветка препроцессора — #ifdef BOOST_LOCKFREE_FREELIST_INIT_RUNS_DTOR
419     Вызывает destruct< false >( nodes + i )
420     Ветка препроцессора — #else
421       Вызывает deallocate< false >( static_cast< index_t >( i ) )
```

<a id="sym-1683018"></a>

## boost::lockfree::detail::fixed_size_freelist::fixed_size_freelist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 431 · function

```
boost::lockfree::detail::fixed_size_freelist::fixed_size_freelist(Allocator const & alloc,std::size_t count)
```

AST · строки 431–436

```
431 Инициализирует — : NodeStorage( alloc, count ), pool_( tagged_index( static_cast< index_t >( count ), 0 ) )
435 Вызывает initialize()
```

<a id="sym-1683019"></a>

## boost::lockfree::detail::fixed_size_freelist::fixed_size_freelist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 438 · function

```
boost::lockfree::detail::fixed_size_freelist::fixed_size_freelist(void)
```

AST · строки 438–442

```
438 Инициализирует — : pool_( tagged_index( NodeStorage::node_count(), 0 ) )
441 Вызывает initialize()
```

<a id="sym-1683020"></a>

## boost::lockfree::detail::fixed_size_freelist::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 445 · function

```
T * boost::lockfree::detail::fixed_size_freelist::construct(void)
```

AST · строки 445–454

```
447 Объявляет — index_t node_index = allocate< ThreadSafe >();
448 Если ( node_index == null_handle() )
449   Возвращает NULL
451 Объявляет — T* node = NodeStorage::nodes() + node_index;
452 Операция — new ( node ) T()
453 Возвращает node
```

<a id="sym-1683021"></a>

## boost::lockfree::detail::fixed_size_freelist::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 457 · function

```
T * boost::lockfree::detail::fixed_size_freelist::construct(const ArgumentType & arg)
```

AST · строки 457–466

```
459 Объявляет — index_t node_index = allocate< ThreadSafe >();
460 Если ( node_index == null_handle() )
461   Возвращает NULL
463 Объявляет — T* node = NodeStorage::nodes() + node_index;
464 Операция — new ( node ) T( arg )
465 Возвращает node
```

<a id="sym-1683022"></a>

## boost::lockfree::detail::fixed_size_freelist::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 469 · function

```
T * boost::lockfree::detail::fixed_size_freelist::construct(ArgumentType && arg)
```

AST · строки 469–478

```
471 Объявляет — index_t node_index = allocate< ThreadSafe >();
472 Если ( node_index == null_handle() )
473   Возвращает NULL
475 Объявляет — T* node = NodeStorage::nodes() + node_index;
476 Операция — new ( node ) T( std::forward< ArgumentType >( arg ) )
477 Возвращает node
```

<a id="sym-1683023"></a>

## boost::lockfree::detail::fixed_size_freelist::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 481 · function

```
T * boost::lockfree::detail::fixed_size_freelist::construct(const ArgumentType1 & arg1,const ArgumentType2 & arg2)
```

AST · строки 481–490

```
483 Объявляет — index_t node_index = allocate< ThreadSafe >();
484 Если ( node_index == null_handle() )
485   Возвращает NULL
487 Объявляет — T* node = NodeStorage::nodes() + node_index;
488 Операция — new ( node ) T( arg1, arg2 )
489 Возвращает node
```

<a id="sym-1683024"></a>

## boost::lockfree::detail::fixed_size_freelist::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 493 · function

```
void boost::lockfree::detail::fixed_size_freelist::destruct(tagged_node_handle tagged_index)
```

AST · строки 493–500

```
495 Объявляет — index_t index = tagged_index.get_index();
496 Объявляет — T* n = NodeStorage::nodes() + index;
497 Операция — (void)n
498 Вызывает n->~T()
499 Вызывает deallocate< ThreadSafe >( index )
```

<a id="sym-1683025"></a>

## boost::lockfree::detail::fixed_size_freelist::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 503 · function

```
void boost::lockfree::detail::fixed_size_freelist::destruct(T * n)
```

AST · строки 503–507

```
505 Вызывает n->~T()
506 Вызывает deallocate< ThreadSafe >( static_cast< index_t >( n - NodeStorage::nodes() ) )
```

<a id="sym-1683026"></a>

## boost::lockfree::detail::fixed_size_freelist::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 509 · function

```
bool boost::lockfree::detail::fixed_size_freelist::is_lock_free(void) const
```

Возвращает результат pool_.is_lock_free без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает pool_.is_lock_free()
```

<a id="sym-1683027"></a>

## boost::lockfree::detail::fixed_size_freelist::null_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 514 · function

```
index_t boost::lockfree::detail::fixed_size_freelist::null_handle(void) const
```

AST · строки 514–517

```
516 Возвращает static_cast< index_t >( NodeStorage::node_count() )
```

<a id="sym-1683028"></a>

## boost::lockfree::detail::fixed_size_freelist::get_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 519 · function

```
index_t boost::lockfree::detail::fixed_size_freelist::get_handle(T * pointer) const
```

AST · строки 519–525

```
521 Если ( pointer == NULL )
522   Возвращает null_handle()
523 Иначе
524   Возвращает static_cast< index_t >( pointer - NodeStorage::nodes() )
```

<a id="sym-1683029"></a>

## boost::lockfree::detail::fixed_size_freelist::get_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 527 · function

```
index_t boost::lockfree::detail::fixed_size_freelist::get_handle(tagged_node_handle const & handle) const
```

Возвращает результат handle.get_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает handle.get_index()
```

<a id="sym-1683030"></a>

## boost::lockfree::detail::fixed_size_freelist::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 532 · function

```
T * boost::lockfree::detail::fixed_size_freelist::get_pointer(tagged_node_handle const & tptr) const
```

AST · строки 532–535

```
534 Возвращает get_pointer( tptr.get_index() )
```

<a id="sym-1683031"></a>

## boost::lockfree::detail::fixed_size_freelist::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 537 · function

```
T * boost::lockfree::detail::fixed_size_freelist::get_pointer(index_t index) const
```

AST · строки 537–543

```
539 Если ( index == null_handle() )
540   Возвращает 0
541 Иначе
542   Возвращает NodeStorage::nodes() + index
```

<a id="sym-1683032"></a>

## boost::lockfree::detail::fixed_size_freelist::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 545 · function

```
T * boost::lockfree::detail::fixed_size_freelist::get_pointer(T * ptr) const
```

AST · строки 545–548

```
547 Возвращает ptr
```

<a id="sym-1683033"></a>

## boost::lockfree::detail::fixed_size_freelist::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 552 · function

```
index_t boost::lockfree::detail::fixed_size_freelist::allocate(void)
```

AST · строки 552–558

```
554 Если ( ThreadSafe )
555   Возвращает allocate_impl()
556 Иначе
557   Возвращает allocate_impl_unsafe()
```

<a id="sym-1683034"></a>

## boost::lockfree::detail::fixed_size_freelist::allocate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 561 · function

```
index_t boost::lockfree::detail::fixed_size_freelist::allocate_impl(void)
```

AST · строки 561–578

```
563 Объявляет — tagged_index old_pool = pool_.load( memory_order_consume );
565 Цикл — for ( ;; )
566   Объявляет — index_t index = old_pool.get_index();
567   Если ( index == null_handle() )
568     Возвращает index
570   Объявляет — T* old_node = NodeStorage::nodes() + index;
571   Объявляет — tagged_index* next_index = reinterpret_cast< tagged_index* >( old_node );
573   Объявляет — tagged_index new_pool( next_index->get_index(), old_pool.get_next_tag() );
575   Если ( pool_.compare_exchange_weak( old_pool, new_pool ) )
576     Возвращает old_pool.get_index()
```

<a id="sym-1683035"></a>

## boost::lockfree::detail::fixed_size_freelist::allocate_impl_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 580 · function

```
index_t boost::lockfree::detail::fixed_size_freelist::allocate_impl_unsafe(void)
```

AST · строки 580–595

```
582 Объявляет — tagged_index old_pool = pool_.load( memory_order_consume );
584 Объявляет — index_t index = old_pool.get_index();
585 Если ( index == null_handle() )
586   Возвращает index
588 Объявляет — T* old_node = NodeStorage::nodes() + index;
589 Объявляет — tagged_index* next_index = reinterpret_cast< tagged_index* >( old_node );
591 Объявляет — tagged_index new_pool( next_index->get_index(), old_pool.get_next_tag() );
593 Вызывает pool_.store( new_pool, memory_order_relaxed )
594 Возвращает old_pool.get_index()
```

<a id="sym-1683036"></a>

## boost::lockfree::detail::fixed_size_freelist::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 598 · function

```
void boost::lockfree::detail::fixed_size_freelist::deallocate(index_t index)
```

AST · строки 598–604

```
600 Если ( ThreadSafe )
601   Вызывает deallocate_impl( index )
602 Иначе
603   Вызывает deallocate_impl_unsafe( index )
```

<a id="sym-1683037"></a>

## boost::lockfree::detail::fixed_size_freelist::deallocate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 606 · function

```
void boost::lockfree::detail::fixed_size_freelist::deallocate_impl(index_t index)
```

AST · строки 606–618

```
608 Объявляет — freelist_node* new_pool_node = reinterpret_cast< freelist_node* >( NodeStorage::nodes() + index );
609 Объявляет — tagged_index old_pool = pool_.load( memory_order_consume );
611 Цикл — for ( ;; )
612   Объявляет — tagged_index new_pool( index, old_pool.get_tag() );
613   Вызывает new_pool_node->next.set_index( old_pool.get_index() )
615   Если ( pool_.compare_exchange_weak( old_pool, new_pool ) )
616     Завершает вызов без значения
```

<a id="sym-1683038"></a>

## boost::lockfree::detail::fixed_size_freelist::deallocate_impl_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/freelist.hpp, строка 620 · function

```
void boost::lockfree::detail::fixed_size_freelist::deallocate_impl_unsafe(index_t index)
```

AST · строки 620–629

```
622 Объявляет — freelist_node* new_pool_node = reinterpret_cast< freelist_node* >( NodeStorage::nodes() + index );
623 Объявляет — tagged_index old_pool = pool_.load( memory_order_consume );
625 Объявляет — tagged_index new_pool( index, old_pool.get_tag() );
626 Вызывает new_pool_node->next.set_index( old_pool.get_index() )
628 Вызывает pool_.store( new_pool )
```

<a id="sym-1683039"></a>

## boost::lockfree::detail::tagged_ptr::tagged_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 28 · function

```
boost::lockfree::detail::tagged_ptr::tagged_ptr(void)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-1683040"></a>

## boost::lockfree::detail::tagged_ptr::tagged_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 31 · prototype

```
boost::lockfree::detail::tagged_ptr::tagged_ptr(tagged_ptr const & p)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1683041"></a>

## boost::lockfree::detail::tagged_ptr::tagged_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 33 · function

```
boost::lockfree::detail::tagged_ptr::tagged_ptr(T * p,tag_t t=0)
```

AST · строки 33–36

```
33 Инициализирует — : ptr( p ), tag( t )
36 Пустое тело функции.
```

<a id="sym-1683042"></a>

## boost::lockfree::detail::tagged_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 40 · prototype

```
tagged_ptr & boost::lockfree::detail::tagged_ptr::operator =(tagged_ptr const & p)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1683043"></a>

## boost::lockfree::detail::tagged_ptr::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 42 · function

```
void boost::lockfree::detail::tagged_ptr::set(T * p,tag_t t)
```

AST · строки 42–46

```
44 Записывает в ptr значение p
45 Записывает в tag значение t
```

<a id="sym-1683044"></a>

## boost::lockfree::detail::tagged_ptr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 51 · function

```
bool boost::lockfree::detail::tagged_ptr::operator ==(volatile tagged_ptr const & p) const
```

AST · строки 51–54

```
53 Возвращает ( ptr == p.ptr ) && ( tag == p.tag )
```

<a id="sym-1683045"></a>

## boost::lockfree::detail::tagged_ptr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 56 · function

```
bool boost::lockfree::detail::tagged_ptr::operator !=(volatile tagged_ptr const & p) const
```

AST · строки 56–59

```
58 Возвращает !operator==( p )
```

<a id="sym-1683046"></a>

## boost::lockfree::detail::tagged_ptr::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 64 · function

```
T * boost::lockfree::detail::tagged_ptr::get_ptr(void) const
```

AST · строки 64–67

```
66 Возвращает ptr
```

<a id="sym-1683047"></a>

## boost::lockfree::detail::tagged_ptr::set_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 69 · function

```
void boost::lockfree::detail::tagged_ptr::set_ptr(T * p)
```

Выполняет присваивание ptr из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в ptr значение p
```

<a id="sym-1683048"></a>

## boost::lockfree::detail::tagged_ptr::get_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 77 · function

```
tag_t boost::lockfree::detail::tagged_ptr::get_tag() const
```

AST · строки 77–80

```
79 Возвращает tag
```

<a id="sym-1683049"></a>

## boost::lockfree::detail::tagged_ptr::get_next_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 82 · function

```
tag_t boost::lockfree::detail::tagged_ptr::get_next_tag() const
```

AST · строки 82–86

```
84 Объявляет — tag_t next = ( get_tag() + 1 ) & ( std::numeric_limits< tag_t >::max )();
85 Возвращает next
```

<a id="sym-1683050"></a>

## boost::lockfree::detail::tagged_ptr::set_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 88 · function

```
void boost::lockfree::detail::tagged_ptr::set_tag(tag_t t)
```

Выполняет присваивание tag из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в tag значение t
```

<a id="sym-1683051"></a>

## boost::lockfree::detail::tagged_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 96 · function

```
T & boost::lockfree::detail::tagged_ptr::operator *() const
```

Границы Ctags · строки 96–99

```
98 Возвращает *ptr
```

<a id="sym-1683052"></a>

## boost::lockfree::detail::tagged_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 101 · function

```
T * boost::lockfree::detail::tagged_ptr::operator ->() const
```

AST · строки 101–104

```
103 Возвращает ptr
```

<a id="sym-1683053"></a>

## boost::lockfree::detail::tagged_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_dcas.hpp, строка 106 · function

```
boost::lockfree::detail::tagged_ptr::operator bool(void) const
```

Результат определяет оператор != для левого операнда ptr и правого операнда 0.

Границы Ctags · строки 106–109

```
108 Возвращает ptr != 0
```

<a id="sym-1683054"></a>

## boost::lockfree::detail::tagged_ptr::extract_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 39 · function

```
T * boost::lockfree::detail::tagged_ptr::extract_ptr(volatile compressed_ptr_t const & i)
```

AST · строки 39–42

```
41 Возвращает (T*)( i & ptr_mask )
```

<a id="sym-1683055"></a>

## boost::lockfree::detail::tagged_ptr::extract_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 44 · function

```
tag_t boost::lockfree::detail::tagged_ptr::extract_tag(volatile compressed_ptr_t const & i)
```

AST · строки 44–49

```
46 Объявляет — cast_unit cu;
47 Записывает в cu.value значение i
48 Возвращает cu.tag[ tag_index ]
```

<a id="sym-1683056"></a>

## boost::lockfree::detail::tagged_ptr::pack_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 51 · function

```
compressed_ptr_t boost::lockfree::detail::tagged_ptr::pack_ptr(T * ptr,tag_t tag)
```

AST · строки 51–57

```
53 Объявляет — cast_unit ret;
54 Записывает в ret.value значение compressed_ptr_t( ptr )
55 Записывает в ret.tag[ tag_index ] значение tag
56 Возвращает ret.value
```

<a id="sym-1683057"></a>

## boost::lockfree::detail::tagged_ptr::tagged_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 61 · function

```
boost::lockfree::detail::tagged_ptr::tagged_ptr(void)
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1683058"></a>

## boost::lockfree::detail::tagged_ptr::tagged_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 65 · prototype

```
boost::lockfree::detail::tagged_ptr::tagged_ptr(tagged_ptr const & p)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1683059"></a>

## boost::lockfree::detail::tagged_ptr::tagged_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 67 · function

```
boost::lockfree::detail::tagged_ptr::tagged_ptr(T * p,tag_t t=0)
```

AST · строки 67–69

```
67 Инициализирует — : ptr( pack_ptr( p, t ) )
69 Пустое тело функции.
```

<a id="sym-1683060"></a>

## boost::lockfree::detail::tagged_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 73 · prototype

```
tagged_ptr & boost::lockfree::detail::tagged_ptr::operator =(tagged_ptr const & p)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1683061"></a>

## boost::lockfree::detail::tagged_ptr::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 75 · function

```
void boost::lockfree::detail::tagged_ptr::set(T * p,tag_t t)
```

AST · строки 75–78

```
77 Записывает в ptr значение pack_ptr( p, t )
```

<a id="sym-1683062"></a>

## boost::lockfree::detail::tagged_ptr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 83 · function

```
bool boost::lockfree::detail::tagged_ptr::operator ==(volatile tagged_ptr const & p)
```

AST · строки 83–86

```
85 Возвращает ( ptr == p.ptr )
```

<a id="sym-1683063"></a>

## boost::lockfree::detail::tagged_ptr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 88 · function

```
bool boost::lockfree::detail::tagged_ptr::operator !=(volatile tagged_ptr const & p)
```

AST · строки 88–91

```
90 Возвращает !operator==( p )
```

<a id="sym-1683064"></a>

## boost::lockfree::detail::tagged_ptr::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 96 · function

```
T * boost::lockfree::detail::tagged_ptr::get_ptr() const
```

Возвращает результат extract_ptr с аргументами  ptr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает extract_ptr( ptr )
```

<a id="sym-1683065"></a>

## boost::lockfree::detail::tagged_ptr::set_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 101 · function

```
void boost::lockfree::detail::tagged_ptr::set_ptr(T * p)
```

AST · строки 101–105

```
103 Объявляет — tag_t tag = get_tag();
104 Записывает в ptr значение pack_ptr( p, tag )
```

<a id="sym-1683066"></a>

## boost::lockfree::detail::tagged_ptr::get_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 110 · function

```
tag_t boost::lockfree::detail::tagged_ptr::get_tag() const
```

Возвращает результат extract_tag с аргументами  ptr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает extract_tag( ptr )
```

<a id="sym-1683067"></a>

## boost::lockfree::detail::tagged_ptr::get_next_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 115 · function

```
tag_t boost::lockfree::detail::tagged_ptr::get_next_tag() const
```

AST · строки 115–119

```
117 Объявляет — tag_t next = ( get_tag() + 1u ) & ( std::numeric_limits< tag_t >::max )();
118 Возвращает next
```

<a id="sym-1683068"></a>

## boost::lockfree::detail::tagged_ptr::set_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 121 · function

```
void boost::lockfree::detail::tagged_ptr::set_tag(tag_t t)
```

AST · строки 121–125

```
123 Объявляет — T* p = get_ptr();
124 Записывает в ptr значение pack_ptr( p, t )
```

<a id="sym-1683069"></a>

## boost::lockfree::detail::tagged_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 130 · function

```
T & boost::lockfree::detail::tagged_ptr::operator *() const
```

Границы Ctags · строки 130–133

```
132 Возвращает *get_ptr()
```

<a id="sym-1683070"></a>

## boost::lockfree::detail::tagged_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 135 · function

```
T * boost::lockfree::detail::tagged_ptr::operator ->() const
```

Возвращает результат get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает get_ptr()
```

<a id="sym-1683071"></a>

## boost::lockfree::detail::tagged_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/detail/tagged_ptr_ptrcompression.hpp, строка 140 · function

```
boost::lockfree::detail::tagged_ptr::operator bool(void) const
```

Границы Ctags · строки 140–143

```
142 Возвращает get_ptr() != 0
```

<a id="sym-1683072"></a>

## boost::lockfree::queue::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 112 · function

```
boost::lockfree::queue::node::node(T const & v,handle_type null_handle)
```

AST · строки 112–119

```
112 Инициализирует — : data( v )
116 Объявляет — tagged_node_handle old_next = next.load( memory_order_relaxed );
117 Объявляет — tagged_node_handle new_next( null_handle, old_next.get_next_tag() );
118 Вызывает next.store( new_next, memory_order_release )
```

<a id="sym-1683073"></a>

## boost::lockfree::queue::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 121 · function

```
boost::lockfree::queue::node::node(handle_type null_handle)
```

AST · строки 121–123

```
121 Инициализирует — : next( tagged_node_handle( null_handle, 0 ) )
123 Пустое тело функции.
```

<a id="sym-1683074"></a>

## boost::lockfree::queue::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 125 · function

```
boost::lockfree::queue::node::node(void)
```

AST · строки 125–126

```
126 Пустое тело функции.
```

<a id="sym-1683075"></a>

## boost::lockfree::queue::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 137 · function

```
void boost::lockfree::queue::initialize(void)
```

AST · строки 137–143

```
139 Объявляет — node* n = pool.template construct< true, false >( pool.null_handle() );
140 Объявляет — tagged_node_handle dummy_node( pool.get_handle( n ), 0 );
141 Вызывает head_.store( dummy_node, memory_order_relaxed )
142 Вызывает tail_.store( dummy_node, memory_order_release )
```

<a id="sym-1683076"></a>

## boost::lockfree::queue::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 166 · function

```
bool boost::lockfree::queue::is_lock_free(void) const
```

AST · строки 166–169

```
168 Возвращает head_.is_lock_free() && tail_.is_lock_free() && pool.is_lock_free()
```

<a id="sym-1683077"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 175 · function

```
boost::lockfree::queue::queue(void)
```

Границы Ctags · строки 175–188

```
186 Вызывает BOOST_ASSERT( has_capacity )
187 Вызывает initialize()
```

<a id="sym-1683078"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 195 · function

```
boost::lockfree::queue::queue(typename boost::allocator_rebind<node_allocator,U>::type const & alloc)
```

AST · строки 195–201

```
195 Инициализирует — : head_( tagged_node_handle( 0, 0 ) ), tail_( tagged_node_handle( 0, 0 ) ), pool( alloc, capacity )
200 Вызывает initialize()
```

<a id="sym-1683079"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 208 · function

```
boost::lockfree::queue::queue(allocator const & alloc)
```

AST · строки 208–214

```
208 Инициализирует — : head_( tagged_node_handle( 0, 0 ) ), tail_( tagged_node_handle( 0, 0 ) ), pool( alloc, capacity )
213 Вызывает initialize()
```

<a id="sym-1683080"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 223 · function

```
boost::lockfree::queue::queue(size_type n)
```

AST · строки 223–229

```
223 Инициализирует — : head_( tagged_node_handle( 0, 0 ) ), tail_( tagged_node_handle( 0, 0 ) ), pool( node_allocator(), n + 1 )
228 Вызывает initialize()
```

<a id="sym-1683081"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 238 · function

```
boost::lockfree::queue::queue(size_type n,typename boost::allocator_rebind<node_allocator,U>::type const & alloc)
```

AST · строки 238–244

```
238 Инициализирует — : head_( tagged_node_handle( 0, 0 ) ), tail_( tagged_node_handle( 0, 0 ) ), pool( alloc, n + 1 )
243 Вызывает initialize()
```

<a id="sym-1683082"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 253 · function

```
boost::lockfree::queue::queue(size_type n,allocator const & alloc)
```

AST · строки 253–259

```
253 Инициализирует — : head_( tagged_node_handle( 0, 0 ) ), tail_( tagged_node_handle( 0, 0 ) ), pool( alloc, n + 1 )
258 Вызывает initialize()
```

<a id="sym-1683083"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 261 · prototype

```
boost::lockfree::queue::queue(const queue &)
```

Явное объявление · строки 261–261

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1683084"></a>

## boost::lockfree::queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 262 · prototype

```
queue & boost::lockfree::queue::operator =(const queue &)
```

Явное объявление · строки 262–262

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1683085"></a>

## boost::lockfree::queue::queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 263 · prototype

```
boost::lockfree::queue::queue(queue &&)
```

Явное объявление · строки 263–263

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1683086"></a>

## boost::lockfree::queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 264 · prototype

```
queue & boost::lockfree::queue::operator =(queue &&)
```

Явное объявление · строки 264–264

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1683087"></a>

## boost::lockfree::queue::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 268 · function

```
void boost::lockfree::queue::reserve(size_type n)
```

AST · строки 268–271

```
270 Вызывает pool.template reserve< true >( n )
```

<a id="sym-1683088"></a>

## boost::lockfree::queue::reserve_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 275 · function

```
void boost::lockfree::queue::reserve_unsafe(size_type n)
```

AST · строки 275–278

```
277 Вызывает pool.template reserve< false >( n )
```

<a id="sym-1683089"></a>

## boost::lockfree::queue::~queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 282 · function

```
boost::lockfree::queue::~queue(void)
```

AST · строки 282–287

```
284 Вызывает consume_all( []( const T& ) {} )
286 Вызывает pool.template destruct< false >( head_.load( memory_order_relaxed ) )
```

<a id="sym-1683090"></a>

## boost::lockfree::queue::~queue::__anon2fd117ff0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 284 · function

```
boost::lockfree::queue::~queue::__anon2fd117ff0102( const T& )
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — []
284 Пустое тело функции.
```

<a id="sym-1683091"></a>

## boost::lockfree::queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 295 · function

```
bool boost::lockfree::queue::empty(void) const
```

AST · строки 295–298

```
297 Возвращает pool.get_handle( head_.load() ) == pool.get_handle( tail_.load() )
```

<a id="sym-1683092"></a>

## boost::lockfree::queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 308 · function

```
bool boost::lockfree::queue::push(const T & t)
```

AST · строки 308–311

```
310 Возвращает do_push< false >( t )
```

<a id="sym-1683093"></a>

## boost::lockfree::queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 314 · function

```
bool boost::lockfree::queue::push(T && t)
```

AST · строки 314–317

```
316 Возвращает do_push< false >( std::forward< T >( t ) )
```

<a id="sym-1683094"></a>

## boost::lockfree::queue::bounded_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 327 · function

```
bool boost::lockfree::queue::bounded_push(const T & t)
```

AST · строки 327–330

```
329 Возвращает do_push< true >( t )
```

<a id="sym-1683095"></a>

## boost::lockfree::queue::bounded_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 333 · function

```
bool boost::lockfree::queue::bounded_push(T && t)
```

AST · строки 333–336

```
335 Возвращает do_push< true >( std::forward< T >( t ) )
```

<a id="sym-1683096"></a>

## boost::lockfree::queue::do_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 342 · function

```
bool boost::lockfree::queue::do_push(T && t)
```

AST · строки 342–346

```
344 Объявляет — node* n = pool.template construct< true, Bounded >( std::forward< T >( t ), pool.null_handle() );
345 Возвращает do_push_node( n )
```

<a id="sym-1683097"></a>

## boost::lockfree::queue::do_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 349 · function

```
bool boost::lockfree::queue::do_push(T const & t)
```

AST · строки 349–353

```
351 Объявляет — node* n = pool.template construct< true, Bounded >( t, pool.null_handle() );
352 Возвращает do_push_node( n )
```

<a id="sym-1683098"></a>

## boost::lockfree::queue::do_push_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 355 · function

```
bool boost::lockfree::queue::do_push_node(node * n)
```

AST · строки 355–383

```
357 Объявляет — handle_type node_handle = pool.get_handle( n );
359 Если ( n == NULL )
360   Возвращает false
362 Цикл — for ( ;; )
363   Объявляет — tagged_node_handle tail = tail_.load( memory_order_acquire );
364   Объявляет — node* tail_node = pool.get_pointer( tail );
365   Объявляет — tagged_node_handle next = tail_node->next.load( memory_order_acquire );
366   Объявляет — node* next_ptr = pool.get_pointer( next );
368   Объявляет — tagged_node_handle tail2 = tail_.load( memory_order_acquire );
369   Если ( BOOST_LIKELY( tail == tail2 ) )
370     Если ( next_ptr == 0 )
371       Объявляет — tagged_node_handle new_tail_next( node_handle, next.get_next_tag() );
372       Если ( tail_node->next.compare_exchange_weak( next, new_tail_next ) )
373         Объявляет — tagged_node_handle new_tail( node_handle, tail.get_next_tag() );
374         Вызывает tail_.compare_exchange_strong( tail, new_tail )
375         Возвращает true
377     Иначе
378       Объявляет — tagged_node_handle new_tail( pool.get_handle( next_ptr ), tail.get_next_tag() );
379       Вызывает tail_.compare_exchange_strong( tail, new_tail )
```

<a id="sym-1683099"></a>

## boost::lockfree::queue::unsynchronized_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 396 · function

```
bool boost::lockfree::queue::unsynchronized_push(T && t)
```

AST · строки 396–415

```
398 Объявляет — node* n = pool.template construct< false, false >( std::forward< T >( t ), pool.null_handle() );
400 Если ( n == NULL )
401   Возвращает false
403 Цикл — for ( ;; )
404   Объявляет — tagged_node_handle tail = tail_.load( memory_order_relaxed );
405   Объявляет — tagged_node_handle next = tail->next.load( memory_order_relaxed );
406   Объявляет — node* next_ptr = next.get_ptr();
408   Если ( next_ptr == 0 )
409     Вызывает tail->next.store( tagged_node_handle( n, next.get_next_tag() ), memory_order_relaxed )
410     Вызывает tail_.store( tagged_node_handle( n, tail.get_next_tag() ), memory_order_relaxed )
411     Возвращает true
412   Иначе
413     Вызывает tail_.store( tagged_node_handle( next_ptr, tail.get_next_tag() ), memory_order_relaxed )
```

<a id="sym-1683100"></a>

## boost::lockfree::queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 424 · function

```
bool boost::lockfree::queue::pop(T & ret)
```

AST · строки 424–427

```
426 Возвращает pop< T >( ret )
```

<a id="sym-1683101"></a>

## boost::lockfree::queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 438 · function

```
bool boost::lockfree::queue::pop(U & ret)
```

AST · строки 438–475

```
440 Цикл — for ( ;; )
441   Объявляет — tagged_node_handle head = head_.load( memory_order_acquire );
442   Объявляет — node* head_ptr = pool.get_pointer( head );
444   Объявляет — tagged_node_handle tail = tail_.load( memory_order_acquire );
445   Объявляет — tagged_node_handle next = head_ptr->next.load( memory_order_acquire );
446   Объявляет — node* next_ptr = pool.get_pointer( next );
448   Объявляет — tagged_node_handle head2 = head_.load( memory_order_acquire );
449   Если ( BOOST_LIKELY( head == head2 ) )
450     Если ( pool.get_handle( head ) == pool.get_handle( tail ) )
451       Если ( next_ptr == 0 )
452         Возвращает false
454       Объявляет — tagged_node_handle new_tail( pool.get_handle( next ), tail.get_next_tag() );
455       Вызывает tail_.compare_exchange_strong( tail, new_tail )
457     Иначе
458       Если ( next_ptr == 0 )
464         Переходит к следующей итерации — continue;
465       Вызывает detail::copy_payload( next_ptr->data, ret )
467       Объявляет — tagged_node_handle new_head( pool.get_handle( next ), head.get_next_tag() );
468       Если ( head_.compare_exchange_weak( head, new_head ) )
469         Вызывает pool.template destruct< true >( head )
470         Возвращает true
```

<a id="sym-1683102"></a>

## boost::lockfree::queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 485 · function

```
std::optional<T> boost::lockfree::queue::pop(uses_optional_t)
```

AST · строки 485–492

```
487 Объявляет — T to_dequeue;
488 Если ( pop( to_dequeue ) )
489   Возвращает to_dequeue
490 Иначе
491   Возвращает std::nullopt
```

<a id="sym-1683103"></a>

## boost::lockfree::queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 503 · function

```
std::optional<U> boost::lockfree::queue::pop(uses_optional_t)
```

AST · строки 503–510

```
505 Объявляет — U to_dequeue;
506 Если ( pop( to_dequeue ) )
507   Возвращает to_dequeue
508 Иначе
509   Возвращает std::nullopt
```

<a id="sym-1683104"></a>

## boost::lockfree::queue::unsynchronized_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 521 · function

```
bool boost::lockfree::queue::unsynchronized_pop(T & ret)
```

AST · строки 521–524

```
523 Возвращает unsynchronized_pop< T >( ret )
```

<a id="sym-1683105"></a>

## boost::lockfree::queue::unsynchronized_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 537 · function

```
bool boost::lockfree::queue::unsynchronized_pop(U & ret)
```

AST · строки 537–567

```
539 Цикл — for ( ;; )
540   Объявляет — tagged_node_handle head = head_.load( memory_order_relaxed );
541   Объявляет — node* head_ptr = pool.get_pointer( head );
542   Объявляет — tagged_node_handle tail = tail_.load( memory_order_relaxed );
543   Объявляет — tagged_node_handle next = head_ptr->next.load( memory_order_relaxed );
544   Объявляет — node* next_ptr = pool.get_pointer( next );
546   Если ( pool.get_handle( head ) == pool.get_handle( tail ) )
547     Если ( next_ptr == 0 )
548       Возвращает false
550     Объявляет — tagged_node_handle new_tail( pool.get_handle( next ), tail.get_next_tag() );
551     Вызывает tail_.store( new_tail )
552   Иначе
553     Если ( next_ptr == 0 )
559       Переходит к следующей итерации — continue;
560     Вызывает detail::copy_payload( next_ptr->data, ret )
561     Объявляет — tagged_node_handle new_head( pool.get_handle( next ), head.get_next_tag() );
562     Вызывает head_.store( new_head )
563     Вызывает pool.template destruct< false >( head )
564     Возвращает true
```

<a id="sym-1683106"></a>

## boost::lockfree::queue::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 578 · function

```
bool boost::lockfree::queue::consume_one(Functor && f)
```

AST · строки 578–586

```
580 Объявляет — T element;
581 Объявляет — bool success = pop( element );
582 Если ( success )
583   Вызывает f( std::move( element ) )
585 Возвращает success
```

<a id="sym-1683107"></a>

## boost::lockfree::queue::consume_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/queue.hpp, строка 597 · function

```
size_t boost::lockfree::queue::consume_all(Functor && f)
```

AST · строки 597–604

```
599 Объявляет — size_t element_count = 0;
600 Цикл с условием — while ( consume_one( f ) )
601   Обновляет element_count операцией += с 1
603 Возвращает element_count
```

<a id="sym-1683108"></a>

## boost::lockfree::detail::ringbuffer_base::ringbuffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 52 · function

```
boost::lockfree::detail::ringbuffer_base::ringbuffer_base(void)
```

AST · строки 52–55

```
52 Инициализирует — : write_index_( 0 ), read_index_( 0 )
55 Пустое тело функции.
```

<a id="sym-1683109"></a>

## boost::lockfree::detail::ringbuffer_base::next_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 57 · function

```
size_t boost::lockfree::detail::ringbuffer_base::next_index(size_t arg,size_t max_size)
```

AST · строки 57–63

```
59 Объявляет — size_t ret = arg + 1;
60 Цикл с условием — while ( BOOST_UNLIKELY( ret >= max_size ) )
61   Обновляет ret операцией -= с max_size
62 Возвращает ret
```

<a id="sym-1683110"></a>

## boost::lockfree::detail::ringbuffer_base::read_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 65 · function

```
size_t boost::lockfree::detail::ringbuffer_base::read_available(size_t write_index,size_t read_index,size_t max_size)
```

AST · строки 65–72

```
67 Если ( write_index >= read_index )
68   Возвращает write_index - read_index
70 Объявляет — const size_t ret = write_index + max_size - read_index;
71 Возвращает ret
```

<a id="sym-1683111"></a>

## boost::lockfree::detail::ringbuffer_base::write_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 74 · function

```
size_t boost::lockfree::detail::ringbuffer_base::write_available(size_t write_index,size_t read_index,size_t max_size)
```

AST · строки 74–80

```
76 Объявляет — size_t ret = read_index - write_index - 1;
77 Если ( write_index >= read_index )
78   Обновляет ret операцией += с max_size
79 Возвращает ret
```

<a id="sym-1683112"></a>

## boost::lockfree::detail::ringbuffer_base::read_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 82 · function

```
size_t boost::lockfree::detail::ringbuffer_base::read_available(size_t max_size) const
```

AST · строки 82–87

```
84 Объявляет — size_t write_index = write_index_.load( memory_order_acquire );
85 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
86 Возвращает read_available( write_index, read_index, max_size )
```

<a id="sym-1683113"></a>

## boost::lockfree::detail::ringbuffer_base::write_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 89 · function

```
size_t boost::lockfree::detail::ringbuffer_base::write_available(size_t max_size) const
```

AST · строки 89–94

```
91 Объявляет — size_t write_index = write_index_.load( memory_order_relaxed );
92 Объявляет — const size_t read_index = read_index_.load( memory_order_acquire );
93 Возвращает write_available( write_index, read_index, max_size )
```

<a id="sym-1683114"></a>

## boost::lockfree::detail::ringbuffer_base::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 97 · function

```
bool boost::lockfree::detail::ringbuffer_base::push(const T & t,T * buffer,size_t max_size)
```

AST · строки 97–110

```
99 Объявляет — const size_t write_index = write_index_.load( memory_order_relaxed );
100 Объявляет — const size_t next = next_index( write_index, max_size );
102 Если ( next == read_index_.load( memory_order_acquire ) )
103   Возвращает false
105 Операция — new ( buffer + write_index ) T( t )
107 Вызывает write_index_.store( next, memory_order_release )
109 Возвращает true
```

<a id="sym-1683115"></a>

## boost::lockfree::detail::ringbuffer_base::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 112 · function

```
bool boost::lockfree::detail::ringbuffer_base::push(T && t,T * buffer,size_t max_size)
```

AST · строки 112–125

```
114 Объявляет — const size_t write_index = write_index_.load( memory_order_relaxed );
115 Объявляет — const size_t next = next_index( write_index, max_size );
117 Если ( next == read_index_.load( memory_order_acquire ) )
118   Возвращает false
120 Операция — new ( buffer + write_index ) T( std::forward< T >( t ) )
122 Вызывает write_index_.store( next, memory_order_release )
124 Возвращает true
```

<a id="sym-1683116"></a>

## boost::lockfree::detail::ringbuffer_base::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 127 · function

```
size_t boost::lockfree::detail::ringbuffer_base::push(const T * input_buffer,size_t input_count,T * internal_buffer,size_t max_size)
```

AST · строки 127–130

```
129 Возвращает push( input_buffer, input_buffer + input_count, internal_buffer, max_size ) - input_buffer
```

<a id="sym-1683117"></a>

## boost::lockfree::detail::ringbuffer_base::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 133 · function

```
ConstIterator boost::lockfree::detail::ringbuffer_base::push(ConstIterator begin,ConstIterator end,T * internal_buffer,size_t max_size)
```

AST · строки 133–168

```
137 Объявляет — const size_t write_index = write_index_.load( memory_order_relaxed );
138 Объявляет — const size_t read_index = read_index_.load( memory_order_acquire );
139 Объявляет — const size_t avail = write_available( write_index, read_index, max_size );
141 Если ( avail == 0 )
142   Возвращает begin
144 Объявляет — size_t input_count = std::distance( begin, end );
145 Записывает в input_count значение ( std::min )( input_count, avail )
147 Объявляет — size_t new_write_index = write_index + input_count;
149 Объявляет — const ConstIterator last = std::next( begin, input_count );
151 Если ( write_index + input_count > max_size )
153   Объявляет — const size_t count0 = max_size - write_index;
154   Объявляет — const ConstIterator midpoint = std::next( begin, count0 );
156   Вызывает std::uninitialized_copy( begin, midpoint, internal_buffer + write_index )
157   Вызывает std::uninitialized_copy( midpoint, last, internal_buffer )
158   Обновляет new_write_index операцией -= с max_size
159 Иначе
160   Вызывает std::uninitialized_copy( begin, last, internal_buffer + write_index )
162   Если ( new_write_index == max_size )
163     Записывает в new_write_index значение 0
166 Вызывает write_index_.store( new_write_index, memory_order_release )
167 Возвращает last
```

<a id="sym-1683118"></a>

## boost::lockfree::detail::ringbuffer_base::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 171 · function

```
bool boost::lockfree::detail::ringbuffer_base::consume_one(Functor && functor,T * buffer,size_t max_size)
```

AST · строки 171–185

```
173 Объявляет — const size_t write_index = write_index_.load( memory_order_acquire );
174 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
175 Если ( empty( write_index, read_index ) )
176   Возвращает false
178 Объявляет — T& object_to_consume = buffer[ read_index ];
179 Вызывает functor( std::move( object_to_consume ) )
180 Вызывает object_to_consume.~T()
182 Объявляет — size_t next = next_index( read_index, max_size );
183 Вызывает read_index_.store( next, memory_order_release )
184 Возвращает true
```

<a id="sym-1683119"></a>

## boost::lockfree::detail::ringbuffer_base::consume_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 188 · function

```
size_t boost::lockfree::detail::ringbuffer_base::consume_all(Functor && functor,T * internal_buffer,size_t max_size)
```

AST · строки 188–220

```
190 Объявляет — const size_t write_index = write_index_.load( memory_order_acquire );
191 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
193 Объявляет — const size_t avail = read_available( write_index, read_index, max_size );
195 Если ( avail == 0 )
196   Возвращает 0
198 Объявляет — const size_t output_count = avail;
200 Объявляет — size_t new_read_index = read_index + output_count;
202 Если ( read_index + output_count > max_size )
204   Объявляет — const size_t count0 = max_size - read_index;
205   Объявляет — const size_t count1 = output_count - count0;
207   Вызывает run_functor_and_delete( internal_buffer + read_index, internal_buffer + max_size, functor )
208   Вызывает run_functor_and_delete( internal_buffer, internal_buffer + count1, functor )
210   Обновляет new_read_index операцией -= с max_size
211 Иначе
212   Вызывает run_functor_and_delete( internal_buffer + read_index, internal_buffer + read_index + output_count, functor )
214   Если ( new_read_index == max_size )
215     Записывает в new_read_index значение 0
218 Вызывает read_index_.store( new_read_index, memory_order_release )
219 Возвращает output_count
```

<a id="sym-1683120"></a>

## boost::lockfree::detail::ringbuffer_base::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 222 · function

```
size_t boost::lockfree::detail::ringbuffer_base::pop(T * output_buffer,size_t output_count,T * internal_buffer,size_t max_size)
```

AST · строки 222–253

```
224 Объявляет — const size_t write_index = write_index_.load( memory_order_acquire );
225 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
227 Объявляет — const size_t avail = read_available( write_index, read_index, max_size );
229 Если ( avail == 0 )
230   Возвращает 0
232 Записывает в output_count значение ( std::min )( output_count, avail )
234 Объявляет — size_t new_read_index = read_index + output_count;
236 Если ( read_index + output_count > max_size )
238   Объявляет — const size_t count0 = max_size - read_index;
239   Объявляет — const size_t count1 = output_count - count0;
241   Вызывает move_and_delete( internal_buffer + read_index, internal_buffer + max_size, output_buffer )
242   Вызывает move_and_delete( internal_buffer, internal_buffer + count1, output_buffer + count0 )
244   Обновляет new_read_index операцией -= с max_size
245 Иначе
246   Вызывает move_and_delete( internal_buffer + read_index, internal_buffer + read_index + output_count, output_buffer )
247   Если ( new_read_index == max_size )
248     Записывает в new_read_index значение 0
251 Вызывает read_index_.store( new_read_index, memory_order_release )
252 Возвращает output_count
```

<a id="sym-1683121"></a>

## boost::lockfree::detail::ringbuffer_base::pop_to_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 256 · function

```
size_t boost::lockfree::detail::ringbuffer_base::pop_to_output_iterator(OutputIterator it,T * internal_buffer,size_t max_size)
```

AST · строки 256–284

```
258 Объявляет — const size_t write_index = write_index_.load( memory_order_acquire );
259 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
261 Объявляет — const size_t avail = read_available( write_index, read_index, max_size );
262 Если ( avail == 0 )
263   Возвращает 0
265 Объявляет — size_t new_read_index = read_index + avail;
267 Если ( read_index + avail > max_size )
269   Объявляет — const size_t count0 = max_size - read_index;
270   Объявляет — const size_t count1 = avail - count0;
272   Записывает в it значение move_and_delete( internal_buffer + read_index, internal_buffer + max_size, it )
273   Вызывает move_and_delete( internal_buffer, internal_buffer + count1, it )
275   Обновляет new_read_index операцией -= с max_size
276 Иначе
277   Вызывает move_and_delete( internal_buffer + read_index, internal_buffer + read_index + avail, it )
278   Если ( new_read_index == max_size )
279     Записывает в new_read_index значение 0
282 Вызывает read_index_.store( new_read_index, memory_order_release )
283 Возвращает avail
```

<a id="sym-1683122"></a>

## boost::lockfree::detail::ringbuffer_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 286 · function

```
const T & boost::lockfree::detail::ringbuffer_base::front(const T * internal_buffer) const
```

Границы Ctags · строки 286–290

```
288 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
289 Возвращает *( internal_buffer + read_index )
```

<a id="sym-1683123"></a>

## boost::lockfree::detail::ringbuffer_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 292 · function

```
T & boost::lockfree::detail::ringbuffer_base::front(T * internal_buffer)
```

Границы Ctags · строки 292–296

```
294 Объявляет — const size_t read_index = read_index_.load( memory_order_relaxed );
295 Возвращает *( internal_buffer + read_index )
```

<a id="sym-1683124"></a>

## boost::lockfree::detail::ringbuffer_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 305 · function

```
void boost::lockfree::detail::ringbuffer_base::reset(void)
```

AST · строки 305–314

```
307 Если ( !std::is_trivially_destructible< T >::value )
309   Вызывает consume_all( []( const T& ) {} )
310 Иначе
311   Вызывает write_index_.store( 0, memory_order_relaxed )
312   Вызывает read_index_.store( 0, memory_order_release )
```

<a id="sym-1683125"></a>

## boost::lockfree::detail::ringbuffer_base::reset::__anon122c68370102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 309 · function

```
boost::lockfree::detail::ringbuffer_base::reset::__anon122c68370102( const T& )
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — []
309 Пустое тело функции.
```

<a id="sym-1683126"></a>

## boost::lockfree::detail::ringbuffer_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 321 · function

```
bool boost::lockfree::detail::ringbuffer_base::empty(void)
```

AST · строки 321–324

```
323 Возвращает empty( write_index_.load( memory_order_relaxed ), read_index_.load( memory_order_relaxed ) )
```

<a id="sym-1683127"></a>

## boost::lockfree::detail::ringbuffer_base::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 330 · function

```
bool boost::lockfree::detail::ringbuffer_base::is_lock_free(void) const
```

AST · строки 330–333

```
332 Возвращает write_index_.is_lock_free() && read_index_.is_lock_free()
```

<a id="sym-1683128"></a>

## boost::lockfree::detail::ringbuffer_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 336 · function

```
bool boost::lockfree::detail::ringbuffer_base::empty(size_t write_index,size_t read_index)
```

Результат определяет оператор == для левого операнда write_index и правого операнда read_index.

AST · строки 336–339

```
338 Возвращает write_index == read_index
```

<a id="sym-1683129"></a>

## boost::lockfree::detail::ringbuffer_base::move_and_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 342 · function

```
OutputIterator boost::lockfree::detail::ringbuffer_base::move_and_delete(T * first,T * last,OutputIterator out)
```

AST · строки 342–353

```
344 Если ( std::is_trivially_destructible< T >::value )
345   Возвращает std::copy( first, last, out )
346 Иначе
347   Цикл — for ( ; first != last; ++first, ++out )
348     Записывает в *out значение std::move( *first )
349     Вызывает first->~T()
351   Возвращает out
```

<a id="sym-1683130"></a>

## boost::lockfree::detail::ringbuffer_base::run_functor_and_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 356 · function

```
void boost::lockfree::detail::ringbuffer_base::run_functor_and_delete(T * first,T * last,Functor && functor)
```

AST · строки 356–362

```
358 Цикл — for ( ; first != last; ++first )
359   Вызывает functor( std::move( *first ) )
360   Вызывает first->~T()
```

<a id="sym-1683131"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 376 · function

```
T * boost::lockfree::detail::compile_time_sized_ringbuffer::data()
```

AST · строки 376–379

```
378 Возвращает static_cast< T* >( storage_.address() )
```

<a id="sym-1683132"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 381 · function

```
const T * boost::lockfree::detail::compile_time_sized_ringbuffer::data() const
```

AST · строки 381–384

```
383 Возвращает static_cast< const T* >( storage_.address() )
```

<a id="sym-1683133"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::max_number_of_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 387 · function

```
size_type boost::lockfree::detail::compile_time_sized_ringbuffer::max_number_of_elements() const
```

AST · строки 387–390

```
389 Возвращает max_size
```

<a id="sym-1683134"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::~compile_time_sized_ringbuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 392 · function

```
boost::lockfree::detail::compile_time_sized_ringbuffer::~compile_time_sized_ringbuffer(void)
```

AST · строки 392–396

```
395 Вызывает consume_all( []( const T& ) {} )
```

<a id="sym-1683135"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::~compile_time_sized_ringbuffer::__anon122c68370202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 395 · function

```
boost::lockfree::detail::compile_time_sized_ringbuffer::~compile_time_sized_ringbuffer::__anon122c68370202( const T& )
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — []
395 Пустое тело функции.
```

<a id="sym-1683136"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 399 · function

```
bool boost::lockfree::detail::compile_time_sized_ringbuffer::push(const T & t)
```

AST · строки 399–402

```
401 Возвращает ringbuffer_base< T >::push( t, data(), max_size )
```

<a id="sym-1683137"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 404 · function

```
bool boost::lockfree::detail::compile_time_sized_ringbuffer::push(T && t)
```

AST · строки 404–407

```
406 Возвращает ringbuffer_base< T >::push( std::forward< T >( t ), data(), max_size )
```

<a id="sym-1683138"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 410 · function

```
bool boost::lockfree::detail::compile_time_sized_ringbuffer::consume_one(Functor && f)
```

AST · строки 410–413

```
412 Возвращает ringbuffer_base< T >::consume_one( f, data(), max_size )
```

<a id="sym-1683139"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::consume_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 416 · function

```
size_type boost::lockfree::detail::compile_time_sized_ringbuffer::consume_all(Functor && f)
```

AST · строки 416–419

```
418 Возвращает ringbuffer_base< T >::consume_all( f, data(), max_size )
```

<a id="sym-1683140"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 421 · function

```
size_type boost::lockfree::detail::compile_time_sized_ringbuffer::push(T const * t,size_type size)
```

AST · строки 421–424

```
423 Возвращает ringbuffer_base< T >::push( t, size, data(), max_size )
```

<a id="sym-1683141"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 427 · function

```
size_type boost::lockfree::detail::compile_time_sized_ringbuffer::push(T const (& t)[size])
```

Возвращает результат push с аргументами  t, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает push( t, size )
```

<a id="sym-1683142"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 433 · function

```
ConstIterator boost::lockfree::detail::compile_time_sized_ringbuffer::push(ConstIterator begin,ConstIterator end)
```

AST · строки 433–436

```
435 Возвращает ringbuffer_base< T >::push( begin, end, data(), max_size )
```

<a id="sym-1683143"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 438 · function

```
size_type boost::lockfree::detail::compile_time_sized_ringbuffer::pop(T * ret,size_type size)
```

AST · строки 438–441

```
440 Возвращает ringbuffer_base< T >::pop( ret, size, data(), max_size )
```

<a id="sym-1683144"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::pop_to_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 444 · function

```
size_type boost::lockfree::detail::compile_time_sized_ringbuffer::pop_to_output_iterator(OutputIterator it)
```

AST · строки 444–447

```
446 Возвращает ringbuffer_base< T >::pop_to_output_iterator( it, data(), max_size )
```

<a id="sym-1683145"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 449 · function

```
const T & boost::lockfree::detail::compile_time_sized_ringbuffer::front(void) const
```

Границы Ctags · строки 449–452

```
451 Возвращает ringbuffer_base< T >::front( data() )
```

<a id="sym-1683146"></a>

## boost::lockfree::detail::compile_time_sized_ringbuffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 454 · function

```
T & boost::lockfree::detail::compile_time_sized_ringbuffer::front(void)
```

Границы Ctags · строки 454–457

```
456 Возвращает ringbuffer_base< T >::front( data() )
```

<a id="sym-1683147"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::max_number_of_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 470 · function

```
size_type boost::lockfree::detail::runtime_sized_ringbuffer::max_number_of_elements() const
```

AST · строки 470–473

```
472 Возвращает max_elements_
```

<a id="sym-1683148"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::runtime_sized_ringbuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 476 · function

```
boost::lockfree::detail::runtime_sized_ringbuffer::runtime_sized_ringbuffer(size_type max_elements)
```

AST · строки 476–481

```
476 Инициализирует — : max_elements_( max_elements + 1 )
479 Объявляет — Alloc& alloc = *this;
480 Записывает в array_ значение allocator_traits::allocate( alloc, max_elements_ )
```

<a id="sym-1683149"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::runtime_sized_ringbuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 484 · function

```
boost::lockfree::detail::runtime_sized_ringbuffer::runtime_sized_ringbuffer(typename boost::allocator_rebind<Alloc,U>::type const & alloc,size_type max_elements)
```

AST · строки 484–490

```
484 Инициализирует — : Alloc( alloc ), max_elements_( max_elements + 1 )
488 Объявляет — Alloc& allocator = *this;
489 Записывает в array_ значение allocator_traits::allocate( allocator, max_elements_ )
```

<a id="sym-1683150"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::runtime_sized_ringbuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 492 · function

```
boost::lockfree::detail::runtime_sized_ringbuffer::runtime_sized_ringbuffer(Alloc const & alloc,size_type max_elements)
```

AST · строки 492–498

```
492 Инициализирует — : Alloc( alloc ), max_elements_( max_elements + 1 )
496 Объявляет — Alloc& allocator = *this;
497 Записывает в array_ значение allocator_traits::allocate( allocator, max_elements_ )
```

<a id="sym-1683151"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::~runtime_sized_ringbuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 500 · function

```
boost::lockfree::detail::runtime_sized_ringbuffer::~runtime_sized_ringbuffer(void)
```

AST · строки 500–507

```
503 Вызывает consume_all( []( const T& ) {} )
505 Объявляет — Alloc& allocator = *this;
506 Вызывает allocator_traits::deallocate( allocator, array_, max_elements_ )
```

<a id="sym-1683152"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::~runtime_sized_ringbuffer::__anon122c68370302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 503 · function

```
boost::lockfree::detail::runtime_sized_ringbuffer::~runtime_sized_ringbuffer::__anon122c68370302( const T& )
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — []
503 Пустое тело функции.
```

<a id="sym-1683153"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 509 · function

```
bool boost::lockfree::detail::runtime_sized_ringbuffer::push(const T & t)
```

AST · строки 509–512

```
511 Возвращает ringbuffer_base< T >::push( t, &*array_, max_elements_ )
```

<a id="sym-1683154"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 514 · function

```
bool boost::lockfree::detail::runtime_sized_ringbuffer::push(T && t)
```

AST · строки 514–517

```
516 Возвращает ringbuffer_base< T >::push( std::forward< T >( t ), &*array_, max_elements_ )
```

<a id="sym-1683155"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 520 · function

```
bool boost::lockfree::detail::runtime_sized_ringbuffer::consume_one(Functor && f)
```

AST · строки 520–523

```
522 Возвращает ringbuffer_base< T >::consume_one( f, &*array_, max_elements_ )
```

<a id="sym-1683156"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::consume_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 526 · function

```
size_type boost::lockfree::detail::runtime_sized_ringbuffer::consume_all(Functor && f)
```

AST · строки 526–529

```
528 Возвращает ringbuffer_base< T >::consume_all( f, &*array_, max_elements_ )
```

<a id="sym-1683157"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 531 · function

```
size_type boost::lockfree::detail::runtime_sized_ringbuffer::push(T const * t,size_type size)
```

AST · строки 531–534

```
533 Возвращает ringbuffer_base< T >::push( t, size, &*array_, max_elements_ )
```

<a id="sym-1683158"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 537 · function

```
size_type boost::lockfree::detail::runtime_sized_ringbuffer::push(T const (& t)[size])
```

Возвращает результат push с аргументами  t, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает push( t, size )
```

<a id="sym-1683159"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 543 · function

```
ConstIterator boost::lockfree::detail::runtime_sized_ringbuffer::push(ConstIterator begin,ConstIterator end)
```

AST · строки 543–546

```
545 Возвращает ringbuffer_base< T >::push( begin, end, &*array_, max_elements_ )
```

<a id="sym-1683160"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 548 · function

```
size_type boost::lockfree::detail::runtime_sized_ringbuffer::pop(T * ret,size_type size)
```

AST · строки 548–551

```
550 Возвращает ringbuffer_base< T >::pop( ret, size, &*array_, max_elements_ )
```

<a id="sym-1683161"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::pop_to_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 554 · function

```
size_type boost::lockfree::detail::runtime_sized_ringbuffer::pop_to_output_iterator(OutputIterator it)
```

AST · строки 554–557

```
556 Возвращает ringbuffer_base< T >::pop_to_output_iterator( it, &*array_, max_elements_ )
```

<a id="sym-1683162"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 559 · function

```
const T & boost::lockfree::detail::runtime_sized_ringbuffer::front(void) const
```

Границы Ctags · строки 559–562

```
561 Возвращает ringbuffer_base< T >::front( &*array_ )
```

<a id="sym-1683163"></a>

## boost::lockfree::detail::runtime_sized_ringbuffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 564 · function

```
T & boost::lockfree::detail::runtime_sized_ringbuffer::front(void)
```

Границы Ctags · строки 564–567

```
566 Возвращает ringbuffer_base< T >::front( &*array_ )
```

<a id="sym-1683164"></a>

## boost::lockfree::detail::make_ringbuffer::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 588 · prototype

```
boost::lockfree::detail::make_ringbuffer::BOOST_STATIC_ASSERT(signature_is_valid)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1683165"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 642 · function

```
boost::lockfree::spsc_queue::spsc_queue(void)
```

Передаёт управление BOOST_ASSERT с аргументами  !runtime_sized . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 642–650

```
649 Вызывает BOOST_ASSERT( !runtime_sized )
```

<a id="sym-1683166"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 659 · function

```
boost::lockfree::spsc_queue::spsc_queue(typename boost::allocator_rebind<allocator,U>::type const &)
```

AST · строки 659–660

```
660 Пустое тело функции.
```

<a id="sym-1683167"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 669 · function

```
boost::lockfree::spsc_queue::spsc_queue(allocator const &)
```

AST · строки 669–670

```
670 Пустое тело функции.
```

<a id="sym-1683168"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 677 · function

```
boost::lockfree::spsc_queue::spsc_queue(size_type element_count)
```

AST · строки 677–679

```
677 Инициализирует — : base_type( element_count )
679 Пустое тело функции.
```

<a id="sym-1683169"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 686 · function

```
boost::lockfree::spsc_queue::spsc_queue(size_type element_count,typename boost::allocator_rebind<allocator,U>::type const & alloc)
```

AST · строки 686–688

```
686 Инициализирует — : base_type( alloc, element_count )
688 Пустое тело функции.
```

<a id="sym-1683170"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 695 · function

```
boost::lockfree::spsc_queue::spsc_queue(size_type element_count,allocator_arg const & alloc)
```

AST · строки 695–697

```
695 Инициализирует — : base_type( alloc, element_count )
697 Пустое тело функции.
```

<a id="sym-1683171"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 699 · prototype

```
boost::lockfree::spsc_queue::spsc_queue(const spsc_queue &)
```

Явное объявление · строки 699–699

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1683172"></a>

## boost::lockfree::spsc_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 700 · prototype

```
spsc_queue & boost::lockfree::spsc_queue::operator =(const spsc_queue &)
```

Явное объявление · строки 700–700

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1683173"></a>

## boost::lockfree::spsc_queue::spsc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 701 · prototype

```
boost::lockfree::spsc_queue::spsc_queue(spsc_queue &&)
```

Явное объявление · строки 701–701

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1683174"></a>

## boost::lockfree::spsc_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 702 · prototype

```
spsc_queue & boost::lockfree::spsc_queue::operator =(spsc_queue &&)
```

Явное объявление · строки 702–702

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1683175"></a>

## boost::lockfree::spsc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 712 · function

```
bool boost::lockfree::spsc_queue::push(const T & t)
```

Возвращает результат base_type::push с аргументами  t . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает base_type::push( t )
```

<a id="sym-1683176"></a>

## boost::lockfree::spsc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 718 · function

```
bool boost::lockfree::spsc_queue::push(T && t)
```

AST · строки 718–721

```
720 Возвращает base_type::push( std::forward< T >( t ) )
```

<a id="sym-1683177"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 731 · function

```
bool boost::lockfree::spsc_queue::pop()
```

AST · строки 731–734

```
733 Возвращает consume_one( []( const T& ) {} )
```

<a id="sym-1683178"></a>

## boost::lockfree::spsc_queue::pop::__anon122c68370402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 733 · function

```
boost::lockfree::spsc_queue::pop::__anon122c68370402( const T& )
```

Лямбда AST · строки 733–733

```
733 Захват лямбды — []
733 Пустое тело функции.
```

<a id="sym-1683179"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 745 · function

```
bool boost::lockfree::spsc_queue::pop(U & ret)
```

AST · строки 745–750

```
747 Возвращает consume_one( [ & ]( T&& t ) { ret = std::forward< T >( t ); } )
```

<a id="sym-1683180"></a>

## boost::lockfree::spsc_queue::pop::__anon122c68370502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 747 · function

```
boost::lockfree::spsc_queue::pop::__anon122c68370502( T&& t )
```

Лямбда AST · строки 747–749

```
747 Захват лямбды — [ & ]
748 Записывает в ret значение std::forward< T >( t )
```

<a id="sym-1683181"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 760 · function

```
std::optional<T> boost::lockfree::spsc_queue::pop(uses_optional_t)
```

AST · строки 760–767

```
762 Объявляет — T to_dequeue;
763 Если ( pop( to_dequeue ) )
764   Возвращает to_dequeue
765 Иначе
766   Возвращает std::nullopt
```

<a id="sym-1683182"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 778 · function

```
std::optional<U> boost::lockfree::spsc_queue::pop(uses_optional_t)
```

AST · строки 778–785

```
780 Объявляет — U to_dequeue;
781 Если ( pop( to_dequeue ) )
782   Возвращает to_dequeue
783 Иначе
784   Возвращает std::nullopt
```

<a id="sym-1683183"></a>

## boost::lockfree::spsc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 795 · function

```
size_type boost::lockfree::spsc_queue::push(T const * t,size_type size)
```

Возвращает результат base_type::push с аргументами  t, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает base_type::push( t, size )
```

<a id="sym-1683184"></a>

## boost::lockfree::spsc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 808 · function

```
size_type boost::lockfree::spsc_queue::push(T const (& t)[size])
```

Возвращает результат push с аргументами  t, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает push( t, size )
```

<a id="sym-1683185"></a>

## boost::lockfree::spsc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 821 · function

```
size_type boost::lockfree::spsc_queue::push(boost::span<const T,Extent> t)
```

AST · строки 821–824

```
823 Возвращает push( t.data(), t.size() )
```

<a id="sym-1683186"></a>

## boost::lockfree::spsc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 834 · function

```
ConstIterator boost::lockfree::spsc_queue::push(ConstIterator begin,ConstIterator end)
```

Возвращает результат base_type::push с аргументами  begin, end . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает base_type::push( begin, end )
```

<a id="sym-1683187"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 846 · function

```
size_type boost::lockfree::spsc_queue::pop(T * ret,size_type size)
```

Возвращает результат base_type::pop с аргументами  ret, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает base_type::pop( ret, size )
```

<a id="sym-1683188"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 859 · function

```
size_type boost::lockfree::spsc_queue::pop(T (& ret)[size])
```

Возвращает результат pop с аргументами  ret, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает pop( ret, size )
```

<a id="sym-1683189"></a>

## boost::lockfree::spsc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 872 · function

```
std::enable_if<!std::is_convertible<T,OutputIterator>::value,size_type>::type boost::lockfree::spsc_queue::pop(OutputIterator it)
```

Возвращает результат base_type::pop_to_output_iterator с аргументами  it . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–875

```
874 Возвращает base_type::pop_to_output_iterator( it )
```

<a id="sym-1683190"></a>

## boost::lockfree::spsc_queue::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 886 · function

```
bool boost::lockfree::spsc_queue::consume_one(Functor && f)
```

Возвращает результат base_type::consume_one с аргументами  f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает base_type::consume_one( f )
```

<a id="sym-1683191"></a>

## boost::lockfree::spsc_queue::consume_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 900 · function

```
size_type boost::lockfree::spsc_queue::consume_all(Functor && f)
```

Возвращает результат base_type::consume_all с аргументами  f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–903

```
902 Возвращает base_type::consume_all( f )
```

<a id="sym-1683192"></a>

## boost::lockfree::spsc_queue::read_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 911 · function

```
size_type boost::lockfree::spsc_queue::read_available() const
```

AST · строки 911–914

```
913 Возвращает base_type::read_available( base_type::max_number_of_elements() )
```

<a id="sym-1683193"></a>

## boost::lockfree::spsc_queue::write_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 922 · function

```
size_type boost::lockfree::spsc_queue::write_available() const
```

AST · строки 922–925

```
924 Возвращает base_type::write_available( base_type::max_number_of_elements() )
```

<a id="sym-1683194"></a>

## boost::lockfree::spsc_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 937 · function

```
const T & boost::lockfree::spsc_queue::front() const
```

Границы Ctags · строки 937–941

```
939 Вызывает BOOST_ASSERT( read_available() > 0 )
940 Возвращает base_type::front()
```

<a id="sym-1683195"></a>

## boost::lockfree::spsc_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 944 · function

```
T & boost::lockfree::spsc_queue::front()
```

Границы Ctags · строки 944–948

```
946 Вызывает BOOST_ASSERT( read_available() > 0 )
947 Возвращает base_type::front()
```

<a id="sym-1683196"></a>

## boost::lockfree::spsc_queue::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 954 · function

```
void boost::lockfree::spsc_queue::reset(void)
```

AST · строки 954–963

```
956 Если ( !std::is_trivially_destructible< T >::value )
958   Вызывает consume_all( []( const T& ) {} )
959 Иначе
960   Вызывает base_type::write_index_.store( 0, memory_order_relaxed )
961   Вызывает base_type::read_index_.store( 0, memory_order_release )
```

<a id="sym-1683197"></a>

## boost::lockfree::spsc_queue::reset::__anon122c68370602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_queue.hpp, строка 958 · function

```
boost::lockfree::spsc_queue::reset::__anon122c68370602( const T& )
```

Лямбда AST · строки 958–958

```
958 Захват лямбды — []
958 Пустое тело функции.
```

<a id="sym-1683198"></a>

## boost::lockfree::spsc_value::spsc_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 72 · function

```
boost::lockfree::spsc_value::spsc_value()
```

AST с фрагментами · строки 72–87

```
74 Фрагмент с неоднозначным синтаксисом — if
74 Вложенное определение — ifconstexpr ( allow_multiple_reads ) {
```

<a id="sym-1683199"></a>

## boost::lockfree::spsc_value::spsc_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 91 · function

```
boost::lockfree::spsc_value::spsc_value(T value)
```

AST · строки 91–103

```
91 Инициализирует — : m_write_index { 1, }, m_available_index { tagged_index { 0, true, }, }
102 Записывает в m_buffer[ 0 ].value значение std::move( value )
```

<a id="sym-1683200"></a>

## boost::lockfree::spsc_value::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 112 · function

```
void boost::lockfree::spsc_value::write(T && value)
```

AST · строки 112–116

```
114 Записывает в m_buffer[ m_write_index.index() ].value значение std::forward< T >( value )
115 Вызывает swap_write_buffer()
```

<a id="sym-1683201"></a>

## boost::lockfree::spsc_value::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 119 · function

```
void boost::lockfree::spsc_value::write(const T & value)
```

AST · строки 119–123

```
121 Записывает в m_buffer[ m_write_index.index() ].value значение value
122 Вызывает swap_write_buffer()
```

<a id="sym-1683202"></a>

## boost::lockfree::spsc_value::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 135 · function

```
bool boost::lockfree::spsc_value::read(T & ret)
```

AST · строки 135–152

```
137 Ветка препроцессора — #ifndef BOOST_NO_CXX17_IF_CONSTEXPR
138   Объявляет — bool read_index_updated = swap_read_buffer();
140   Если ( allow_multiple_reads )
141     Записывает в ret значение m_buffer[ m_read_index.index() ].value
142   Иначе
143     Если ( !read_index_updated )
144       Возвращает false
145     Записывает в ret значение std::move( m_buffer[ m_read_index.index() ].value )
148   Возвращает true
149   Ветка препроцессора — #else
150     Возвращает read_helper( ret, std::integral_constant< bool, allow_multiple_reads > {} )
```

<a id="sym-1683203"></a>

## boost::lockfree::spsc_value::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 164 · function

```
std::optional<T> boost::lockfree::spsc_value::read(uses_optional_t)
```

AST · строки 164–171

```
166 Объявляет — T to_dequeue;
167 Если ( read( to_dequeue ) )
168   Возвращает to_dequeue
169 Иначе
170   Возвращает std::nullopt
```

<a id="sym-1683204"></a>

## boost::lockfree::spsc_value::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 184 · function

```
bool boost::lockfree::spsc_value::consume(Functor && f)
```

AST · строки 184–201

```
186 Ветка препроцессора — #ifndef BOOST_NO_CXX17_IF_CONSTEXPR
187   Объявляет — bool read_index_updated = swap_read_buffer();
189   Если ( allow_multiple_reads )
190     Вызывает f( m_buffer[ m_read_index.index() ].value )
191   Иначе
192     Если ( !read_index_updated )
193       Возвращает false
194     Вызывает f( std::move( m_buffer[ m_read_index.index() ].value ) )
197   Возвращает true
198   Ветка препроцессора — #else
199     Возвращает consume_helper( f, std::integral_constant< bool, allow_multiple_reads > {} )
```

<a id="sym-1683205"></a>

## boost::lockfree::spsc_value::consume_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 210 · function

```
bool boost::lockfree::spsc_value::consume_helper(Functor && f,allow_multiple_reads_true={} )
```

Границы Ctags · строки 210–215

```
212 Вызывает swap_read_buffer()
213 Вызывает f( m_buffer[ m_read_index.index() ].value )
214 Возвращает true
```

<a id="sym-1683206"></a>

## boost::lockfree::spsc_value::consume_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 218 · function

```
bool boost::lockfree::spsc_value::consume_helper(Functor && f,allow_multiple_reads_false={} )
```

Границы Ctags · строки 218–225

```
220 Объявляет — bool read_index_updated = swap_read_buffer();
221 Если ( !read_index_updated )
222   Возвращает false
223 Вызывает f( std::move( m_buffer[ m_read_index.index() ].value ) )
224 Возвращает true
```

<a id="sym-1683207"></a>

## boost::lockfree::spsc_value::read_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 228 · function

```
bool boost::lockfree::spsc_value::read_helper(TT & ret,allow_multiple_reads_true={} )
```

Границы Ctags · строки 228–233

```
230 Вызывает swap_read_buffer()
231 Записывает в ret значение m_buffer[ m_read_index.index() ].value
232 Возвращает true
```

<a id="sym-1683208"></a>

## boost::lockfree::spsc_value::read_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 236 · function

```
bool boost::lockfree::spsc_value::read_helper(TT & ret,allow_multiple_reads_false={} )
```

Границы Ctags · строки 236–243

```
238 Объявляет — bool read_index_updated = swap_read_buffer();
239 Если ( !read_index_updated )
240   Возвращает false
241 Записывает в ret значение std::move( m_buffer[ m_read_index.index() ].value )
242 Возвращает true
```

<a id="sym-1683209"></a>

## boost::lockfree::spsc_value::swap_write_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 246 · function

```
void boost::lockfree::spsc_value::swap_write_buffer()
```

AST · строки 246–255

```
248 Объявляет — tagged_index old_avail_index = m_available_index.exchange( tagged_index { m_write_index.index(), true, }, std::memory_order_release );
254 Вызывает m_write_index.set_tag_and_index( old_avail_index.index(), false )
```

<a id="sym-1683210"></a>

## boost::lockfree::spsc_value::swap_read_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 257 · function

```
bool boost::lockfree::spsc_value::swap_read_buffer()
```

AST с фрагментами · строки 257–290

```
259 Объявляет — constexpr bool use_compare_exchange = false;
261 Если ( use_compare_exchange )
262   Объявляет — tagged_index new_avail_index = m_read_index;
264   Объявляет — tagged_index current_avail_index_with_tag = tagged_index { m_available_index.load( std::memory_order_acquire ).index(), true, };
269   Если ( m_available_index.compare_exchange_strong( current_avail_index_with_tag, new_avail_index, std::memory_order_acquire ) )
272     Записывает в m_read_index значение tagged_index( current_avail_index_with_tag.index(), false )
273     Возвращает true
274   Иначе
275     Возвращает false
276 Иначе
277   Объявляет — tagged_index new_avail_index = m_read_index;
279   Объявляет — tagged_index current_avail_index = m_available_index.load( std::memory_order_acquire );
280   Если ( !current_avail_index.is_consumable() )
281     Возвращает false
283   Записывает в current_avail_index значение m_available_index.exchange( new_avail_index, std::memory_order_acquire )
284   Записывает в m_read_index значение tagged_index { current_avail_index.index(), false, }
288   Возвращает true
```

<a id="sym-1683211"></a>

## boost::lockfree::spsc_value::tagged_index::tagged_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 294 · function

```
boost::lockfree::spsc_value::tagged_index::tagged_index(uint8_t index,bool tag=false)
```

Передаёт управление set_tag_and_index с аргументами  index, tag . Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает set_tag_and_index( index, tag )
```

<a id="sym-1683212"></a>

## boost::lockfree::spsc_value::tagged_index::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 299 · function

```
uint8_t boost::lockfree::spsc_value::tagged_index::index() const
```

AST · строки 299–302

```
301 Возвращает byte & 0x07
```

<a id="sym-1683213"></a>

## boost::lockfree::spsc_value::tagged_index::is_consumable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 304 · function

```
bool boost::lockfree::spsc_value::tagged_index::is_consumable() const
```

AST · строки 304–307

```
306 Возвращает byte & 0x08
```

<a id="sym-1683214"></a>

## boost::lockfree::spsc_value::tagged_index::set_tag_and_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/spsc_value.hpp, строка 309 · function

```
void boost::lockfree::spsc_value::tagged_index::set_tag_and_index(uint8_t index,bool tag)
```

AST · строки 309–312

```
311 Записывает в byte значение index | ( tag ? 0x08 : 0x00 )
```

<a id="sym-1683215"></a>

## boost::lockfree::stack::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 86 · function

```
boost::lockfree::stack::node::node(const T & val)
```

AST · строки 86–88

```
86 Инициализирует — : v( val )
88 Пустое тело функции.
```

<a id="sym-1683216"></a>

## boost::lockfree::stack::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 90 · function

```
boost::lockfree::stack::node::node(T && val)
```

AST · строки 90–92

```
90 Инициализирует — : v( std::forward< T >( val ) )
92 Пустое тело функции.
```

<a id="sym-1683217"></a>

## boost::lockfree::stack::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 108 · prototype

```
boost::lockfree::stack::BOOST_STATIC_ASSERT(capacity_is_valid)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1683218"></a>

## boost::lockfree::stack::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 131 · function

```
bool boost::lockfree::stack::is_lock_free(void) const
```

AST · строки 131–134

```
133 Возвращает tos.is_lock_free() && pool.is_lock_free()
```

<a id="sym-1683219"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 140 · function

```
boost::lockfree::stack::stack(void)
```

Границы Ctags · строки 140–151

```
149 Вызывает BOOST_ASSERT( has_capacity )
150 Вызывает initialize()
```

<a id="sym-1683220"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 158 · function

```
boost::lockfree::stack::stack(typename boost::allocator_rebind<node_allocator,U>::type const & alloc)
```

AST · строки 158–162

```
158 Инициализирует — : pool( alloc, capacity )
161 Вызывает initialize()
```

<a id="sym-1683221"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 169 · function

```
boost::lockfree::stack::stack(allocator const & alloc)
```

AST · строки 169–173

```
169 Инициализирует — : pool( alloc, capacity )
172 Вызывает initialize()
```

<a id="sym-1683222"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 182 · function

```
boost::lockfree::stack::stack(size_type n)
```

AST · строки 182–186

```
182 Инициализирует — : pool( node_allocator(), n )
185 Вызывает initialize()
```

<a id="sym-1683223"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 188 · prototype

```
boost::lockfree::stack::stack(const stack &)
```

Явное объявление · строки 188–188

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1683224"></a>

## boost::lockfree::stack::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 189 · prototype

```
stack & boost::lockfree::stack::operator =(const stack &)
```

Явное объявление · строки 189–189

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1683225"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 190 · prototype

```
boost::lockfree::stack::stack(stack &&)
```

Явное объявление · строки 190–190

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1683226"></a>

## boost::lockfree::stack::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 191 · prototype

```
stack & boost::lockfree::stack::operator =(stack &&)
```

Явное объявление · строки 191–191

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1683227"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 201 · function

```
boost::lockfree::stack::stack(size_type n,typename boost::allocator_rebind<node_allocator,U>::type const & alloc)
```

AST · строки 201–205

```
201 Инициализирует — : pool( alloc, n )
204 Вызывает initialize()
```

<a id="sym-1683228"></a>

## boost::lockfree::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 214 · function

```
boost::lockfree::stack::stack(size_type n,node_allocator const & alloc)
```

AST · строки 214–218

```
214 Инициализирует — : pool( alloc, n )
217 Вызывает initialize()
```

<a id="sym-1683229"></a>

## boost::lockfree::stack::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 227 · function

```
void boost::lockfree::stack::reserve(size_type n)
```

AST · строки 227–230

```
229 Вызывает pool.template reserve< true >( n )
```

<a id="sym-1683230"></a>

## boost::lockfree::stack::reserve_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 239 · function

```
void boost::lockfree::stack::reserve_unsafe(size_type n)
```

AST · строки 239–242

```
241 Вызывает pool.template reserve< false >( n )
```

<a id="sym-1683231"></a>

## boost::lockfree::stack::~stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 249 · function

```
boost::lockfree::stack::~stack(void)
```

AST · строки 249–252

```
251 Вызывает consume_all( []( const T& ) {} )
```

<a id="sym-1683232"></a>

## boost::lockfree::stack::~stack::__anoncf0ee9d00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 251 · function

```
boost::lockfree::stack::~stack::__anoncf0ee9d00102( const T& )
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — []
251 Пустое тело функции.
```

<a id="sym-1683233"></a>

## boost::lockfree::stack::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 256 · function

```
void boost::lockfree::stack::initialize(void)
```

AST · строки 256–259

```
258 Вызывает tos.store( tagged_node_handle( pool.null_handle(), 0 ) )
```

<a id="sym-1683234"></a>

## boost::lockfree::stack::link_nodes_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 261 · function

```
void boost::lockfree::stack::link_nodes_atomic(node * new_top_node,node * end_node)
```

AST · строки 261–271

```
263 Объявляет — tagged_node_handle old_tos = tos.load( detail::memory_order_relaxed );
264 Цикл — for ( ;; )
265   Объявляет — tagged_node_handle new_tos( pool.get_handle( new_top_node ), old_tos.get_tag() );
266   Записывает в end_node->next значение pool.get_handle( old_tos )
268   Если ( tos.compare_exchange_weak( old_tos, new_tos ) )
269     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1683235"></a>

## boost::lockfree::stack::link_nodes_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 273 · function

```
void boost::lockfree::stack::link_nodes_unsafe(node * new_top_node,node * end_node)
```

AST · строки 273–281

```
275 Объявляет — tagged_node_handle old_tos = tos.load( detail::memory_order_relaxed );
277 Объявляет — tagged_node_handle new_tos( pool.get_handle( new_top_node ), old_tos.get_tag() );
278 Записывает в end_node->next значение pool.get_handle( old_tos )
280 Вызывает tos.store( new_tos, memory_order_relaxed )
```

<a id="sym-1683236"></a>

## boost::lockfree::stack::prepare_node_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 284 · function

```
std::tuple<node *,node * > boost::lockfree::stack::prepare_node_list(ConstIterator begin,ConstIterator end,ConstIterator & ret)
```

AST с фрагментами · строки 284–320

```
286 Объявляет — ConstIterator it = begin;
287 Объявляет — node* end_node = pool.template construct< Threadsafe, Bounded >( *it++ );
288 Если ( end_node == NULL )
289   Записывает в ret значение begin
290   Возвращает std::make_tuple< node*, node* >( NULL, NULL )
293 Объявляет — node* new_top_node = end_node;
294 Записывает в end_node->next значение NULL
296 Операция — BOOST_TRY { /* link nodes */ for ( ; it != end; ++it ) { node* newnode = pool.template construct< Threadsafe, Bounded >( *it ); if ( newnode == NULL ) break; newnode->next = new_top_node; new_top_node = newnode; } }
307 Вложенное определение — BOOST_CATCH( ... )
316 Объявляет — BOOST_CATCH_END ret = it;
319 Возвращает std::make_tuple( new_top_node, end_node )
```

<a id="sym-1683237"></a>

## boost::lockfree::stack::do_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 323 · function

```
bool boost::lockfree::stack::do_push(T && v)
```

AST · строки 323–331

```
325 Объявляет — node* newnode = pool.template construct< true, Bounded >( std::forward< T >( v ) );
326 Если ( newnode == 0 )
327   Возвращает false
329 Вызывает link_nodes_atomic( newnode, newnode )
330 Возвращает true
```

<a id="sym-1683238"></a>

## boost::lockfree::stack::do_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 334 · function

```
bool boost::lockfree::stack::do_push(T const & v)
```

AST · строки 334–342

```
336 Объявляет — node* newnode = pool.template construct< true, Bounded >( v );
337 Если ( newnode == 0 )
338   Возвращает false
340 Вызывает link_nodes_atomic( newnode, newnode )
341 Возвращает true
```

<a id="sym-1683239"></a>

## boost::lockfree::stack::do_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 345 · function

```
ConstIterator boost::lockfree::stack::do_push(ConstIterator begin,ConstIterator end)
```

AST · строки 345–356

```
347 Объявляет — node* new_top_node;
348 Объявляет — node* end_node;
349 Объявляет — ConstIterator ret;
351 Записывает в std::tie( new_top_node, end_node ) значение prepare_node_list< true, Bounded >( begin, end, ret )
352 Если ( new_top_node )
353   Вызывает link_nodes_atomic( new_top_node, end_node )
355 Возвращает ret
```

<a id="sym-1683240"></a>

## boost::lockfree::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 368 · function

```
bool boost::lockfree::stack::push(const T & v)
```

AST · строки 368–371

```
370 Возвращает do_push< false >( v )
```

<a id="sym-1683241"></a>

## boost::lockfree::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 374 · function

```
bool boost::lockfree::stack::push(T && v)
```

AST · строки 374–377

```
376 Возвращает do_push< false >( std::forward< T >( v ) )
```

<a id="sym-1683242"></a>

## boost::lockfree::stack::bounded_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 386 · function

```
bool boost::lockfree::stack::bounded_push(const T & v)
```

AST · строки 386–389

```
388 Возвращает do_push< true >( v )
```

<a id="sym-1683243"></a>

## boost::lockfree::stack::bounded_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 392 · function

```
bool boost::lockfree::stack::bounded_push(T && v)
```

AST · строки 392–395

```
394 Возвращает do_push< true >( std::forward< T >( v ) )
```

<a id="sym-1683244"></a>

## boost::lockfree::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 409 · function

```
ConstIterator boost::lockfree::stack::push(ConstIterator begin,ConstIterator end)
```

AST · строки 409–412

```
411 Возвращает do_push< false, ConstIterator >( begin, end )
```

<a id="sym-1683245"></a>

## boost::lockfree::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 425 · function

```
size_type boost::lockfree::stack::push(boost::span<const T,Extent> t)
```

AST · строки 425–429

```
427 Объявляет — const T* end_pushed = push( t.begin(), t.end() );
428 Возвращает std::distance( t.begin(), end_pushed )
```

<a id="sym-1683246"></a>

## boost::lockfree::stack::bounded_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 440 · function

```
ConstIterator boost::lockfree::stack::bounded_push(ConstIterator begin,ConstIterator end)
```

AST · строки 440–443

```
442 Возвращает do_push< true, ConstIterator >( begin, end )
```

<a id="sym-1683247"></a>

## boost::lockfree::stack::bounded_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 454 · function

```
size_type boost::lockfree::stack::bounded_push(boost::span<const T,Extent> t)
```

AST · строки 454–458

```
456 Объявляет — const T* end_pushed = bounded_push( t.begin(), t.end() );
457 Возвращает std::distance( t.begin(), end_pushed )
```

<a id="sym-1683248"></a>

## boost::lockfree::stack::unsynchronized_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 470 · function

```
bool boost::lockfree::stack::unsynchronized_push(const T & v)
```

AST · строки 470–478

```
472 Объявляет — node* newnode = pool.template construct< false, false >( v );
473 Если ( newnode == 0 )
474   Возвращает false
476 Вызывает link_nodes_unsafe( newnode, newnode )
477 Возвращает true
```

<a id="sym-1683249"></a>

## boost::lockfree::stack::unsynchronized_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 481 · function

```
bool boost::lockfree::stack::unsynchronized_push(T && v)
```

AST · строки 481–489

```
483 Объявляет — node* newnode = pool.template construct< false, false >( std::forward< T >( v ) );
484 Если ( newnode == 0 )
485   Возвращает false
487 Вызывает link_nodes_unsafe( newnode, newnode )
488 Возвращает true
```

<a id="sym-1683250"></a>

## boost::lockfree::stack::unsynchronized_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 500 · function

```
ConstIterator boost::lockfree::stack::unsynchronized_push(ConstIterator begin,ConstIterator end)
```

AST · строки 500–511

```
502 Объявляет — node* new_top_node;
503 Объявляет — node* end_node;
504 Объявляет — ConstIterator ret;
506 Записывает в std::tie( new_top_node, end_node ) значение prepare_node_list< false, false >( begin, end, ret )
507 Если ( new_top_node )
508   Вызывает link_nodes_unsafe( new_top_node, end_node )
510 Возвращает ret
```

<a id="sym-1683251"></a>

## boost::lockfree::stack::unsynchronized_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 521 · function

```
size_type boost::lockfree::stack::unsynchronized_push(boost::span<const T,Extent> t)
```

AST · строки 521–525

```
523 Объявляет — const T* end_pushed = unsynchronized_push( t.begin(), t.end() );
524 Возвращает std::distance( t.begin(), end_pushed )
```

<a id="sym-1683252"></a>

## boost::lockfree::stack::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 535 · function

```
bool boost::lockfree::stack::pop(T & ret)
```

AST · строки 535–538

```
537 Возвращает pop< T >( ret )
```

<a id="sym-1683253"></a>

## boost::lockfree::stack::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 550 · function

```
bool boost::lockfree::stack::pop(U & ret)
```

AST · строки 550–555

```
552 Возвращает consume_one( [ & ]( T&& arg ) { ret = std::forward< T >( arg ); } )
```

<a id="sym-1683254"></a>

## boost::lockfree::stack::pop::__anoncf0ee9d00202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 552 · function

```
boost::lockfree::stack::pop::__anoncf0ee9d00202( T&& arg )
```

Лямбда AST · строки 552–554

```
552 Захват лямбды — [ & ]
553 Записывает в ret значение std::forward< T >( arg )
```

<a id="sym-1683255"></a>

## boost::lockfree::stack::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 565 · function

```
std::optional<T> boost::lockfree::stack::pop(uses_optional_t)
```

AST · строки 565–572

```
567 Объявляет — T to_dequeue;
568 Если ( pop( to_dequeue ) )
569   Возвращает to_dequeue
570 Иначе
571   Возвращает std::nullopt
```

<a id="sym-1683256"></a>

## boost::lockfree::stack::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 583 · function

```
std::optional<U> boost::lockfree::stack::pop(uses_optional_t)
```

AST · строки 583–590

```
585 Объявляет — U to_dequeue;
586 Если ( pop( to_dequeue ) )
587   Возвращает to_dequeue
588 Иначе
589   Возвращает std::nullopt
```

<a id="sym-1683257"></a>

## boost::lockfree::stack::unsynchronized_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 601 · function

```
bool boost::lockfree::stack::unsynchronized_pop(T & ret)
```

AST · строки 601–604

```
603 Возвращает unsynchronized_pop< T >( ret )
```

<a id="sym-1683258"></a>

## boost::lockfree::stack::unsynchronized_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 616 · function

```
bool boost::lockfree::stack::unsynchronized_pop(U & ret)
```

AST · строки 616–631

```
618 Объявляет — tagged_node_handle old_tos = tos.load( detail::memory_order_relaxed );
619 Объявляет — node* old_tos_pointer = pool.get_pointer( old_tos );
621 Если ( !pool.get_pointer( old_tos ) )
622   Возвращает false
624 Объявляет — node* new_tos_ptr = pool.get_pointer( old_tos_pointer->next );
625 Объявляет — tagged_node_handle new_tos( pool.get_handle( new_tos_ptr ), old_tos.get_next_tag() );
627 Вызывает tos.store( new_tos, memory_order_relaxed )
628 Записывает в ret значение std::move( old_tos_pointer->v )
629 Вызывает pool.template destruct< false >( old_tos )
630 Возвращает true
```

<a id="sym-1683259"></a>

## boost::lockfree::stack::consume_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 642 · function

```
bool boost::lockfree::stack::consume_one(Functor && f)
```

AST · строки 642–659

```
644 Объявляет — tagged_node_handle old_tos = tos.load( detail::memory_order_consume );
646 Цикл — for ( ;; )
647   Объявляет — node* old_tos_pointer = pool.get_pointer( old_tos );
648   Если ( !old_tos_pointer )
649     Возвращает false
651   Объявляет — tagged_node_handle new_tos( old_tos_pointer->next, old_tos.get_next_tag() );
653   Если ( tos.compare_exchange_weak( old_tos, new_tos ) )
654     Вызывает f( std::move( old_tos_pointer->v ) )
655     Вызывает pool.template destruct< true >( old_tos )
656     Возвращает true
```

<a id="sym-1683260"></a>

## boost::lockfree::stack::consume_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 670 · function

```
size_t boost::lockfree::stack::consume_all(Functor && f)
```

AST · строки 670–677

```
672 Объявляет — size_t element_count = 0;
673 Цикл с условием — while ( consume_one( f ) )
674   Обновляет element_count операцией += с 1
676 Возвращает element_count
```

<a id="sym-1683261"></a>

## boost::lockfree::stack::consume_all_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 688 · function

```
size_t boost::lockfree::stack::consume_all_atomic(Functor && f)
```

AST · строки 688–724

```
690 Объявляет — size_t element_count = 0;
691 Объявляет — tagged_node_handle old_tos = tos.load( detail::memory_order_consume );
693 Цикл — for ( ;; )
694   Объявляет — node* old_tos_pointer = pool.get_pointer( old_tos );
695   Если ( !old_tos_pointer )
696     Возвращает 0
698   Объявляет — tagged_node_handle new_tos( pool.null_handle(), old_tos.get_next_tag() );
700   Если ( tos.compare_exchange_weak( old_tos, new_tos ) )
701     Выходит из ближайшего цикла или switch — break;
704 Объявляет — tagged_node_handle nodes_to_consume = old_tos;
706 Цикл — for ( ;; )
707   Объявляет — node* node_pointer = pool.get_pointer( nodes_to_consume );
708   Вызывает f( std::move( node_pointer->v ) )
709   Обновляет element_count операцией += с 1
711   Объявляет — node* next_node = pool.get_pointer( node_pointer->next );
713   Если ( !next_node )
714     Вызывает pool.template destruct< true >( nodes_to_consume )
715     Выходит из ближайшего цикла или switch — break;
718   Объявляет — tagged_node_handle next( pool.get_handle( next_node ), nodes_to_consume.get_next_tag() );
719   Вызывает pool.template destruct< true >( nodes_to_consume )
720   Записывает в nodes_to_consume значение next
723 Возвращает element_count
```

<a id="sym-1683262"></a>

## boost::lockfree::stack::consume_all_atomic_reversed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 735 · function

```
size_t boost::lockfree::stack::consume_all_atomic_reversed(Functor && f)
```

AST · строки 735–789

```
737 Объявляет — size_t element_count = 0;
738 Объявляет — tagged_node_handle old_tos = tos.load( detail::memory_order_consume );
740 Цикл — for ( ;; )
741   Объявляет — node* old_tos_pointer = pool.get_pointer( old_tos );
742   Если ( !old_tos_pointer )
743     Возвращает 0
745   Объявляет — tagged_node_handle new_tos( pool.null_handle(), old_tos.get_next_tag() );
747   Если ( tos.compare_exchange_weak( old_tos, new_tos ) )
748     Выходит из ближайшего цикла или switch — break;
751 Объявляет — tagged_node_handle nodes_to_consume = old_tos;
753 Объявляет — node* last_node_pointer = NULL;
754 Объявляет — tagged_node_handle nodes_in_reversed_order;
755 Цикл — for ( ;; )
756   Объявляет — node* node_pointer = pool.get_pointer( nodes_to_consume );
757   Объявляет — node* next_node = pool.get_pointer( node_pointer->next );
759   Записывает в node_pointer->next значение pool.get_handle( last_node_pointer )
760   Записывает в last_node_pointer значение node_pointer
762   Если ( !next_node )
763     Записывает в nodes_in_reversed_order значение nodes_to_consume
764     Выходит из ближайшего цикла или switch — break;
767   Объявляет — tagged_node_handle next( pool.get_handle( next_node ), nodes_to_consume.get_next_tag() );
768   Записывает в nodes_to_consume значение next
771 Цикл — for ( ;; )
772   Объявляет — node* node_pointer = pool.get_pointer( nodes_in_reversed_order );
773   Вызывает f( std::move( node_pointer->v ) )
774   Обновляет element_count операцией += с 1
776   Объявляет — node* next_node = pool.get_pointer( node_pointer->next );
778   Если ( !next_node )
779     Вызывает pool.template destruct< true >( nodes_in_reversed_order )
780     Выходит из ближайшего цикла или switch — break;
783   Объявляет — tagged_node_handle next( pool.get_handle( next_node ), nodes_in_reversed_order.get_next_tag() );
784   Вызывает pool.template destruct< true >( nodes_in_reversed_order )
785   Записывает в nodes_in_reversed_order значение next
788 Возвращает element_count
```

<a id="sym-1683263"></a>

## boost::lockfree::stack::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lockfree/stack.hpp, строка 796 · function

```
bool boost::lockfree::stack::empty(void) const
```

AST · строки 796–799

```
798 Возвращает pool.get_pointer( tos.load() ) == NULL
```

<a id="sym-1683264"></a>

## boost::attribute::impl::~impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 75 · function

```
boost::attribute::impl::~impl()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1683265"></a>

## boost::attribute::impl::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 81 · prototype

```
attribute_value boost::attribute::impl::get_value()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1683266"></a>

## boost::attribute::impl::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 83 · prototype

```
BOOST_LOG_API void * boost::attribute::impl::operator new(std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683267"></a>

## boost::attribute::impl::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 84 · prototype

```
BOOST_LOG_API void boost::attribute::impl::operator delete(void * p,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683268"></a>

## boost::attribute::attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 96 · function

```
boost::attribute::attribute()
```

AST · строки 96–101

```
101 Инициализирует — : m_pImpl(that.m_pImpl)
101 Пустое тело функции.
```

<a id="sym-1683269"></a>

## boost::attribute::attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 106 · function

```
boost::attribute::attribute(BOOST_RV_REF (attribute)that)
```

Передаёт управление m_pImpl.swap с аргументами that.m_pImpl. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 106–106

```
106 Вызывает m_pImpl.swap(that.m_pImpl)
```

<a id="sym-1683270"></a>

## boost::attribute::attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 113 · function

```
boost::attribute::attribute(intrusive_ptr<impl> p)
```

Передаёт управление m_pImpl.swap с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает m_pImpl.swap(p)
```

<a id="sym-1683271"></a>

## boost::attribute::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 118 · function

```
attribute & boost::attribute::operator =(BOOST_COPY_ASSIGN_REF (attribute)that)
```

Границы Ctags · строки 118–122

```
120 Записывает в m_pImpl значение that.m_pImpl
121 Возвращает *this
```

<a id="sym-1683272"></a>

## boost::attribute::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 127 · function

```
attribute & boost::attribute::operator =(BOOST_RV_REF (attribute)that)
```

Границы Ctags · строки 127–131

```
129 Вызывает m_pImpl.swap(that.m_pImpl)
130 Возвращает *this
```

<a id="sym-1683273"></a>

## boost::attribute::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 134 · prototype

```
attribute & boost::attribute::operator =(aux::attribute_set_reference_proxy const & that)
```

[Разбор связанной реализации](symbols-1684.md#sym-1683344)

<a id="sym-1683274"></a>

## boost::attribute::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 151 · prototype

```
attribute_value boost::attribute::get_value() const
```

Комментарий исходника

```
!
\return The actual attribute value. It shall not return empty values (exceptions
        shall be used to indicate errors).
```

<a id="sym-1683275"></a>

## boost::attribute::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 156 · function

```
void boost::attribute::swap(attribute & that)
```

Передаёт управление m_pImpl.swap с аргументами that.m_pImpl. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает m_pImpl.swap(that.m_pImpl)
```

<a id="sym-1683276"></a>

## boost::attribute::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 162 · function

```
impl * boost::attribute::get_impl() const
```

Возвращает результат m_pImpl.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает m_pImpl.get()
```

<a id="sym-1683277"></a>

## boost::attribute::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 168 · function

```
void boost::attribute::set_impl(intrusive_ptr<impl> p)
```

Передаёт управление m_pImpl.swap с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает m_pImpl.swap(p)
```

<a id="sym-1683278"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute.hpp, строка 177 · function

```
void boost::swap(attribute & left,attribute & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает left.swap(right)
```

<a id="sym-1683279"></a>

## boost::attributes::cast_source::cast_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_cast.hpp, строка 44 · function

```
boost::attributes::cast_source::cast_source(attribute::impl * p)
```

AST · строки 44–46

```
44 Инициализирует — : m_pImpl(p)
45 Пустое тело функции.
```

<a id="sym-1683280"></a>

## boost::attributes::cast_source::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_cast.hpp, строка 54 · function

```
T * boost::attributes::cast_source::as() const
```

AST · строки 54–54

```
54 Возвращает dynamic_cast< T* >(m_pImpl)
```

<a id="sym-1683281"></a>

## boost::attribute_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_cast.hpp, строка 63 · function

```
T boost::attribute_cast(attribute const & attr)
```

AST · строки 63–66

```
65 Возвращает T(attributes::cast_source(attr.get_impl()))
```

<a id="sym-1683282"></a>

## boost::attribute_name::attribute_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 70 · function

```
BOOST_CONSTEXPR boost::attribute_name::attribute_name()
```

Границы Ctags · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1683283"></a>

## boost::attribute_name::attribute_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 79 · function

```
boost::attribute_name::attribute_name(const char * name)
```

AST · строки 79–82

```
79 Инициализирует — : m_id(get_id_from_string(name))
81 Пустое тело функции.
```

<a id="sym-1683284"></a>

## boost::attribute_name::attribute_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 88 · function

```
boost::attribute_name::attribute_name(string_type const & name)
```

AST · строки 88–91

```
88 Инициализирует — : m_id(get_id_from_string(name.c_str()))
90 Пустое тело функции.
```

<a id="sym-1683285"></a>

## boost::attribute_name::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 99 · function

```
bool boost::attribute_name::operator ==(attribute_name const & that) const
```

Результат определяет оператор == для левого операнда m_id и правого операнда that.m_id.

AST · строки 99–99

```
99 Возвращает m_id == that.m_id
```

<a id="sym-1683286"></a>

## boost::attribute_name::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 106 · function

```
bool boost::attribute_name::operator !=(attribute_name const & that) const
```

Результат определяет оператор != для левого операнда m_id и правого операнда that.m_id.

AST · строки 106–106

```
106 Возвращает m_id != that.m_id
```

<a id="sym-1683287"></a>

## boost::attribute_name::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 114 · function

```
bool boost::attribute_name::operator ==(const char * that) const
```

AST · строки 114–114

```
114 Возвращает (m_id != uninitialized) && (this->string() == that)
```

<a id="sym-1683288"></a>

## boost::attribute_name::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 121 · function

```
bool boost::attribute_name::operator !=(const char * that) const
```

AST · строки 121–121

```
121 Возвращает !operator== (that)
```

<a id="sym-1683289"></a>

## boost::attribute_name::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 129 · function

```
bool boost::attribute_name::operator ==(string_type const & that) const
```

AST · строки 129–129

```
129 Возвращает (m_id != uninitialized) && (this->string() == that)
```

<a id="sym-1683290"></a>

## boost::attribute_name::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 136 · function

```
bool boost::attribute_name::operator !=(string_type const & that) const
```

AST · строки 136–136

```
136 Возвращает !operator== (that)
```

<a id="sym-1683291"></a>

## boost::attribute_name::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 156 · function

```
id_type boost::attribute_name::id() const
```

Границы Ctags · строки 156–160

```
158 Вызывает BOOST_ASSERT(m_id != uninitialized)
159 Возвращает m_id
```

<a id="sym-1683292"></a>

## boost::attribute_name::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 165 · function

```
string_type const & boost::attribute_name::string() const
```

Возвращает результат get_string_from_id с аргументами m_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–165

```
165 Возвращает get_string_from_id(m_id)
```

<a id="sym-1683293"></a>

## boost::attribute_name::get_id_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 169 · prototype

```
BOOST_LOG_API id_type boost::attribute_name::get_id_from_string(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683294"></a>

## boost::attribute_name::get_string_from_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 170 · prototype

```
BOOST_LOG_API string_type const & boost::attribute_name::get_string_from_id(id_type id)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1684.md#sym-1683292)

<a id="sym-1683295"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_name.hpp, строка 175 · prototype

```
BOOST_LOG_API std::basic_ostream<CharT,TraitsT> & boost::operator <<(std::basic_ostream<CharT,TraitsT> & strm,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683296"></a>

## boost::aux::attribute_set_reference_proxy::attribute_set_reference_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 58 · function

```
boost::aux::attribute_set_reference_proxy::attribute_set_reference_proxy(attribute_set * pContainer,key_type const & key)
```

AST · строки 58–62

```
58 Инициализирует — : m_pContainer(pContainer), m_key(key)
61 Пустое тело функции.
```

<a id="sym-1683297"></a>

## boost::aux::attribute_set_reference_proxy::operator mapped_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 65 · function

```
BOOST_FORCEINLINE boost::aux::attribute_set_reference_proxy::operator mapped_type() const
```

Возвращает результат read_mapped_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–68

```
67 Возвращает read_mapped_value()
```

<a id="sym-1683298"></a>

## boost::aux::attribute_set_reference_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 70 · prototype

```
mapped_type & boost::aux::attribute_set_reference_proxy::operator =(mapped_type const & val) const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683343)

Комментарий исходника

```
! Assignment operator (would be invoked in case of writing to the container)
```

<a id="sym-1683299"></a>

## boost::aux::attribute_set_reference_proxy::read_mapped_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 74 · prototype

```
mapped_type boost::aux::attribute_set_reference_proxy::read_mapped_value() const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683342)

Комментарий исходника

```
! Reads the referenced mapped value from the container
```

<a id="sym-1683300"></a>

## boost::attribute_set::node_base::node_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 130 · prototype

```
boost::attribute_set::node_base::node_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683301"></a>

## boost::attribute_set::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 144 · prototype

```
boost::attribute_set::node::node(key_type const & key,mapped_type const & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683302"></a>

## boost::attribute_set::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 176 · function

```
BOOST_CONSTEXPR boost::attribute_set::iter::iter()
```

Границы Ctags · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1683303"></a>

## boost::attribute_set::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 177 · function

```
boost::attribute_set::iter::iter(node_base * pNode)
```

AST · строки 177–177

```
177 Инициализирует — : m_pNode(pNode)
177 Пустое тело функции.
```

<a id="sym-1683304"></a>

## boost::attribute_set::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 180 · function

```
boost::attribute_set::iter::iter(iter<fOtherConstV> const & that)
```

AST · строки 180–180

```
180 Инициализирует — : m_pNode(that.m_pNode)
180 Пустое тело функции.
```

<a id="sym-1683305"></a>

## boost::attribute_set::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 183 · function

```
boost::attribute_set::iter::iter(iter<fOtherConstV> const & that,typename boost::enable_if_c<!fOtherConstV && fOtherConstV!=fConstV,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 183–186

```
183 Инициализирует — : m_pNode(that.m_pNode)
185 Пустое тело функции.
```

<a id="sym-1683306"></a>

## boost::attribute_set::iter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 191 · function

```
boost::enable_if_c<!fOtherConstV && fOtherConstV!=fConstV,iter &>::type boost::attribute_set::iter::operator =(iter<fOtherConstV> const & that)
```

AST · строки 191–195

```
193 Записывает в m_pNode значение that.m_pNode
194 Возвращает *this
```

<a id="sym-1683307"></a>

## boost::attribute_set::iter::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 199 · function

```
boost::enable_if_c<!fOtherConstV||fOtherConstV==fConstV,bool>::type boost::attribute_set::iter::operator ==(iter<fOtherConstV> const & that) const
```

AST · строки 199–199

```
199 Возвращает (m_pNode == that.m_pNode)
```

<a id="sym-1683308"></a>

## boost::attribute_set::iter::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 201 · function

```
boost::enable_if_c<!fOtherConstV||fOtherConstV==fConstV,bool>::type boost::attribute_set::iter::operator !=(iter<fOtherConstV> const & that) const
```

AST · строки 201–201

```
201 Возвращает (m_pNode != that.m_pNode)
```

<a id="sym-1683309"></a>

## boost::attribute_set::iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 204 · function

```
iter & boost::attribute_set::iter::operator ++()
```

Границы Ctags · строки 204–208

```
206 Записывает в m_pNode значение m_pNode->m_pNext
207 Возвращает *this
```

<a id="sym-1683310"></a>

## boost::attribute_set::iter::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 209 · function

```
iter & boost::attribute_set::iter::operator --()
```

Границы Ctags · строки 209–213

```
211 Записывает в m_pNode значение m_pNode->m_pPrev
212 Возвращает *this
```

<a id="sym-1683311"></a>

## boost::attribute_set::iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 214 · function

```
iter boost::attribute_set::iter::operator ++(int)
```

AST · строки 214–219

```
216 Объявляет — iter tmp(*this);
217 Записывает в m_pNode значение m_pNode->m_pNext
218 Возвращает tmp
```

<a id="sym-1683312"></a>

## boost::attribute_set::iter::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 220 · function

```
iter boost::attribute_set::iter::operator --(int)
```

AST · строки 220–225

```
222 Объявляет — iter tmp(*this);
223 Записывает в m_pNode значение m_pNode->m_pPrev
224 Возвращает tmp
```

<a id="sym-1683313"></a>

## boost::attribute_set::iter::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 228 · function

```
pointer boost::attribute_set::iter::operator ->() const
```

AST · строки 228–228

```
228 Возвращает &(static_cast< node* >(m_pNode)->m_Value)
```

<a id="sym-1683314"></a>

## boost::attribute_set::iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 229 · function

```
reference boost::attribute_set::iter::operator *() const
```

AST · строки 229–229

```
229 Возвращает static_cast< node* >(m_pNode)->m_Value
```

<a id="sym-1683315"></a>

## boost::attribute_set::iter::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 231 · function

```
node_base * boost::attribute_set::iter::base() const
```

Границы Ctags · строки 231–231

```
231 Возвращает m_pNode
```

<a id="sym-1683316"></a>

## boost::attribute_set::attribute_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 266 · prototype

```
BOOST_LOG_API boost::attribute_set::attribute_set()
```

Комментарий исходника

```
!
Default constructor.

\post <tt>empty() == true</tt>
```

<a id="sym-1683317"></a>

## boost::attribute_set::attribute_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 273 · prototype

```
BOOST_LOG_API boost::attribute_set::attribute_set(attribute_set const & that)
```

Комментарий исходника

```
!
Copy constructor.

\post <tt>size() == that.size() && std::equal(begin(), end(), that.begin()) == true</tt>
```

<a id="sym-1683318"></a>

## boost::attribute_set::attribute_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 278 · function

```
boost::attribute_set::attribute_set(BOOST_RV_REF (attribute_set)that)
```

Выполняет присваивание that.m_pImpl из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 278–281

```
280 Записывает в that.m_pImpl значение NULL
```

<a id="sym-1683319"></a>

## boost::attribute_set::~attribute_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 286 · prototype

```
BOOST_LOG_API boost::attribute_set::~attribute_set()
```

Комментарий исходника

```
!
Destructor. All stored references to attributes are released.
```

<a id="sym-1683320"></a>

## boost::attribute_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 293 · function

```
attribute_set & boost::attribute_set::operator =(attribute_set that)
```

Границы Ctags · строки 293–297

```
295 Вызывает this->swap(that)
296 Возвращает *this
```

<a id="sym-1683321"></a>

## boost::attribute_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 304 · function

```
void boost::attribute_set::swap(attribute_set & that)
```

AST · строки 304–309

```
306 Объявляет — implementation* const p = m_pImpl;
307 Записывает в m_pImpl значение that.m_pImpl
308 Записывает в that.m_pImpl значение p
```

<a id="sym-1683322"></a>

## boost::attribute_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 314 · prototype

```
BOOST_LOG_API iterator boost::attribute_set::begin()
```

Комментарий исходника

```
!
\return Iterator to the first element of the container.
```

<a id="sym-1683323"></a>

## boost::attribute_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 318 · prototype

```
BOOST_LOG_API iterator boost::attribute_set::end()
```

Комментарий исходника

```
!
\return Iterator to the after-the-last element of the container.
```

<a id="sym-1683324"></a>

## boost::attribute_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 322 · prototype

```
BOOST_LOG_API const_iterator boost::attribute_set::begin() const
```

Комментарий исходника

```
!
\return Constant iterator to the first element of the container.
```

<a id="sym-1683325"></a>

## boost::attribute_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 326 · prototype

```
BOOST_LOG_API const_iterator boost::attribute_set::end() const
```

Комментарий исходника

```
!
\return Constant iterator to the after-the-last element of the container.
```

<a id="sym-1683326"></a>

## boost::attribute_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 331 · prototype

```
BOOST_LOG_API size_type boost::attribute_set::size() const
```

Комментарий исходника

```
!
\return Number of elements in the container.
```

<a id="sym-1683327"></a>

## boost::attribute_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 335 · function

```
bool boost::attribute_set::empty() const
```

Границы Ctags · строки 335–335

```
335 Возвращает (this->size() == 0)
```

<a id="sym-1683328"></a>

## boost::attribute_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 343 · prototype

```
BOOST_LOG_API iterator boost::attribute_set::find(key_type key)
```

Комментарий исходника

```
!
The method finds the attribute by name.

\param key Attribute name.
\return Iterator to the found element or end() if the attribute with such name is not found.
```

<a id="sym-1683329"></a>

## boost::attribute_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 350 · function

```
const_iterator boost::attribute_set::find(key_type key) const
```

AST · строки 350–353

```
352 Возвращает const_iterator(const_cast< attribute_set* >(this)->find(key))
```

<a id="sym-1683330"></a>

## boost::attribute_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 361 · function

```
size_type boost::attribute_set::count(key_type key) const
```

AST · строки 361–361

```
361 Возвращает size_type(this->find(key) != this->end())
```

<a id="sym-1683331"></a>

## boost::attribute_set::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 376 · function

```
aux::attribute_set_reference_proxy boost::attribute_set::operator [] (key_type key)
```

Возвращает результат aux::attribute_set_reference_proxy с аргументами this, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает aux::attribute_set_reference_proxy(this, key)
```

<a id="sym-1683332"></a>

## boost::attribute_set::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 387 · function

```
mapped_type boost::attribute_set::operator [] (key_type key) const
```

AST · строки 387–394

```
389 Объявляет — const_iterator it = this->find(key);
390 Если (it != end())
391   Возвращает it->second
392 Иначе
393   Возвращает mapped_type()
```

<a id="sym-1683333"></a>

## boost::attribute_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 404 · prototype

```
BOOST_LOG_API std::pair<iterator,bool> boost::attribute_set::insert(key_type key,mapped_type const & data)
```

Комментарий исходника

```
!
Insertion method

\param key Attribute name.
\param data Pointer to the attribute. Must not be NULL.
\returns A pair of values. If second is true, the insertion succeeded and the first component points to the
         inserted element. Otherwise the first component points to the element that prevents insertion.
```

<a id="sym-1683334"></a>

## boost::attribute_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 413 · function

```
std::pair<iterator,bool> boost::attribute_set::insert(const_reference value)
```

Возвращает результат this->insert с аргументами value.first, value.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает this->insert(value.first, value.second)
```

<a id="sym-1683335"></a>

## boost::attribute_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 425 · function

```
void boost::attribute_set::insert(FwdIteratorT begin,FwdIteratorT end)
```

AST · строки 425–429

```
427 Цикл — for (; begin != end; ++begin)
428   Вызывает this->insert(*begin)
```

<a id="sym-1683336"></a>

## boost::attribute_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 439 · function

```
void boost::attribute_set::insert(FwdIteratorT begin,FwdIteratorT end,OutputIteratorT out)
```

AST · строки 439–443

```
441 Цикл — for (; begin != end; ++begin, ++out)
442   Записывает в *out значение this->insert(*begin)
```

<a id="sym-1683337"></a>

## boost::attribute_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 452 · prototype

```
BOOST_LOG_API size_type boost::attribute_set::erase(key_type key)
```

Комментарий исходника

```
!
The method erases all attributes with the specified name

\post All iterators to the erased elements become invalid.
\param key Attribute name.
\return Tne number of erased elements
```

<a id="sym-1683338"></a>

## boost::attribute_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 460 · prototype

```
BOOST_LOG_API void boost::attribute_set::erase(iterator it)
```

Комментарий исходника

```
!
The method erases the specified attribute

\post All iterators to the erased element become invalid.
\param it A valid iterator to the element to be erased.
\return Tne number of erased elements
```

<a id="sym-1683339"></a>

## boost::attribute_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 469 · prototype

```
BOOST_LOG_API void boost::attribute_set::erase(iterator begin,iterator end)
```

Комментарий исходника

```
!
The method erases all attributes within the specified range

\pre \a end is reachable from \a begin with a finite number of increments.
\post All iterators to the erased elements become invalid.
\param begin An iterator that points to the first element to be erased.
\param end An iterator that points to the after-the-last element to be erased.
```

<a id="sym-1683340"></a>

## boost::attribute_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 476 · prototype

```
BOOST_LOG_API void boost::attribute_set::clear()
```

Комментарий исходника

```
!
The method removes all elements from the container

\post <tt>empty() == true</tt>
```

<a id="sym-1683341"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 482 · function

```
void boost::swap(attribute_set & left,attribute_set & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает left.swap(right)
```

<a id="sym-1683342"></a>

## boost::aux::attribute_set_reference_proxy::read_mapped_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 490 · function

```
attribute_set_reference_proxy::mapped_type boost::aux::attribute_set_reference_proxy::read_mapped_value() const
```

AST · строки 490–497

```
492 Объявляет — attribute_set::iterator it = m_pContainer->find(m_key);
493 Если (it != m_pContainer->end())
494   Возвращает it->second
495 Иначе
496   Возвращает mapped_type()
```

<a id="sym-1683343"></a>

## boost::aux::attribute_set_reference_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 500 · function

```
attribute_set_reference_proxy::mapped_type & boost::aux::attribute_set_reference_proxy::operator =(mapped_type const & val) const
```

Границы Ctags · строки 500–506

```
502 Объявляет — std::pair< attribute_set::iterator, bool > res = m_pContainer->insert(m_key, val);
503 Если (!res.second)
504   Записывает в res.first->second значение val
505 Возвращает res.first->second
```

<a id="sym-1683344"></a>

## boost::attribute::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_set.hpp, строка 511 · function

```
attribute & boost::attribute::operator =(aux::attribute_set_reference_proxy const & that)
```

Границы Ctags · строки 511–516

```
513 Объявляет — attribute attr = that;
514 Вызывает this->swap(attr)
515 Возвращает *this
```

<a id="sym-1683345"></a>

## boost::attribute_value::impl::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 83 · prototype

```
bool boost::attribute_value::impl::dispatch(type_dispatcher & dispatcher)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1683346"></a>

## boost::attribute_value::impl::detach_from_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 93 · function

```
intrusive_ptr<impl> boost::attribute_value::impl::detach_from_thread()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 93–96

```
95 Возвращает this
```

<a id="sym-1683347"></a>

## boost::attribute_value::impl::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 101 · function

```
attribute_value boost::attribute_value::impl::get_value()
```

Возвращает результат attribute_value с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает attribute_value(this)
```

<a id="sym-1683348"></a>

## boost::attribute_value::impl::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 106 · function

```
typeindex::type_index boost::attribute_value::impl::get_type() const
```

Возвращает результат typeindex::type_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает typeindex::type_index()
```

<a id="sym-1683349"></a>

## boost::attribute_value::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 117 · function

```
boost::attribute_value::BOOST_DEFAULTED_FUNCTION(attribute_value (),BOOST_NOEXCEPT{})
```

Границы Ctags · строки 117–122

```
122 Пустое тело функции.
```

<a id="sym-1683350"></a>

## boost::attribute_value::attribute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 127 · function

```
boost::attribute_value::attribute_value(BOOST_RV_REF (attribute_value)that)
```

Передаёт управление m_pImpl.swap с аргументами that.m_pImpl. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 127–127

```
127 Вызывает m_pImpl.swap(that.m_pImpl)
```

<a id="sym-1683351"></a>

## boost::attribute_value::attribute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 134 · function

```
boost::attribute_value::attribute_value(intrusive_ptr<impl> p)
```

Передаёт управление m_pImpl.swap с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает m_pImpl.swap(p)
```

<a id="sym-1683352"></a>

## boost::attribute_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 139 · function

```
attribute_value & boost::attribute_value::operator =(BOOST_COPY_ASSIGN_REF (attribute_value)that)
```

Границы Ctags · строки 139–143

```
141 Записывает в m_pImpl значение that.m_pImpl
142 Возвращает *this
```

<a id="sym-1683353"></a>

## boost::attribute_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 148 · function

```
attribute_value & boost::attribute_value::operator =(BOOST_RV_REF (attribute_value)that)
```

Границы Ctags · строки 148–152

```
150 Вызывает m_pImpl.swap(that.m_pImpl)
151 Возвращает *this
```

<a id="sym-1683354"></a>

## boost::attribute_value::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 169 · function

```
typeindex::type_index boost::attribute_value::get_type() const
```

AST · строки 169–175

```
171 Если (m_pImpl.get())
172   Возвращает m_pImpl->get_type()
173 Иначе
174   Возвращает typeindex::type_index()
```

<a id="sym-1683355"></a>

## boost::attribute_value::detach_from_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 183 · function

```
void boost::attribute_value::detach_from_thread()
```

AST · строки 183–187

```
185 Если (m_pImpl.get())
186   Вызывает m_pImpl->detach_from_thread().swap(m_pImpl)
```

<a id="sym-1683356"></a>

## boost::attribute_value::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 197 · function

```
bool boost::attribute_value::dispatch(type_dispatcher & dispatcher) const
```

AST · строки 197–203

```
199 Если (m_pImpl.get())
200   Возвращает m_pImpl->dispatch(dispatcher)
201 Иначе
202   Возвращает false
```

<a id="sym-1683357"></a>

## boost::attribute_value::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 225 · prototype

```
result_of::extract<T,TagT>::type boost::attribute_value::extract() const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683573)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise returns an empty value. See description of the \c result_of::extract
        metafunction for information on the nature of the result value.
```

<a id="sym-1683358"></a>

## boost::attribute_value::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 239 · prototype

```
result_of::extract_or_throw<T,TagT>::type boost::attribute_value::extract_or_throw() const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683574)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise an exception is thrown. See description of the \c result_of::extract_or_throw
        metafunction for information on the nature of the result value.
```

<a id="sym-1683359"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 255 · prototype

```
result_of::extract_or_default<T,T,TagT>::type boost::attribute_value::extract_or_default(T const & def_value) const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683575)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence. If extraction fails, the default value is returned.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\param def_value Default value.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise returns the default value. See description of the \c result_of::extract_or_default
        metafunction for information on the nature of the result value.
```

<a id="sym-1683360"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 271 · prototype

```
result_of::extract_or_default<T,DefaultT,TagT>::type boost::attribute_value::extract_or_default(DefaultT const & def_value) const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683576)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence. If extraction fails, the default value is returned.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\param def_value Default value.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise returns the default value. See description of the \c result_of::extract_or_default
        metafunction for information on the nature of the result value.
```

<a id="sym-1683361"></a>

## boost::attribute_value::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 286 · prototype

```
result_of::extract<T>::type boost::attribute_value::extract() const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683577)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise returns an empty value. See description of the \c result_of::extract
        metafunction for information on the nature of the result value.
```

<a id="sym-1683362"></a>

## boost::attribute_value::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 300 · prototype

```
result_of::extract_or_throw<T>::type boost::attribute_value::extract_or_throw() const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683578)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise an exception is thrown. See description of the \c result_of::extract_or_throw
        metafunction for information on the nature of the result value.
```

<a id="sym-1683363"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 316 · prototype

```
result_of::extract_or_default<T,T>::type boost::attribute_value::extract_or_default(T const & def_value) const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683579)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence. If extraction fails, the default value is returned.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\param def_value Default value.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise returns the default value. See description of the \c result_of::extract_or_default
        metafunction for information on the nature of the result value.
```

<a id="sym-1683364"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 332 · prototype

```
result_of::extract_or_default<T,DefaultT>::type boost::attribute_value::extract_or_default(DefaultT const & def_value) const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683580)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence. If extraction fails, the default value is returned.

\note Include <tt>value_extraction.hpp</tt> prior to using this method.

\param def_value Default value.

\return The extracted value, if the attribute value is not empty and the value is the same
        as specified. Otherwise returns the default value. See description of the \c result_of::extract_or_default
        metafunction for information on the nature of the result value.
```

<a id="sym-1683365"></a>

## boost::attribute_value::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 352 · prototype

```
visitation_result boost::attribute_value::visit(VisitorT visitor) const
```

[Разбор связанной реализации](symbols-1684.md#sym-1683597)

Комментарий исходника

```
!
The method attempts to extract the stored value, assuming the value has the specified type,
and pass it to the \a visitor function object.
One can specify either a single type or an MPL type sequence, in which case the stored value
is checked against every type in the sequence.

\note Include <tt>value_visitation.hpp</tt> prior to using this method.

\param visitor A function object that will be invoked on the extracted attribute value.
               The visitor should be capable to be called with a single argument of
               any type of the specified types in \c T.

\return The result of visitation.
```

<a id="sym-1683366"></a>

## boost::attribute_value::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 357 · function

```
void boost::attribute_value::swap(attribute_value & that)
```

Передаёт управление m_pImpl.swap с аргументами that.m_pImpl. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает m_pImpl.swap(that.m_pImpl)
```

<a id="sym-1683367"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value.hpp, строка 366 · function

```
void boost::swap(attribute_value & left,attribute_value & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает left.swap(right)
```

<a id="sym-1683368"></a>

## boost::attributes::attribute_value_impl::attribute_value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 64 · function

```
boost::attributes::attribute_value_impl::attribute_value_impl(value_type const & v)
```

AST · строки 64–64

```
64 Инициализирует — : m_value(v)
64 Пустое тело функции.
```

<a id="sym-1683369"></a>

## boost::attributes::attribute_value_impl::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 68 · function

```
boost::attributes::attribute_value_impl::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<value_type>::value)
```

AST · строки 68–71

```
68 Инициализирует — : m_value(boost::move(v))
70 Пустое тело функции.
```

<a id="sym-1683370"></a>

## boost::attributes::attribute_value_impl::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 80 · function

```
bool boost::attributes::attribute_value_impl::dispatch(type_dispatcher & dispatcher)
```

AST · строки 80–90

```
82 Объявляет — type_dispatcher::callback< value_type > callback = dispatcher.get_callback< value_type >();
83 Если (callback)
85   Вызывает callback(m_value)
86   Возвращает true
88 Иначе
89   Возвращает false
```

<a id="sym-1683371"></a>

## boost::attributes::attribute_value_impl::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 95 · function

```
typeindex::type_index boost::attributes::attribute_value_impl::get_type() const
```

AST · строки 95–95

```
95 Возвращает typeindex::type_id< value_type >()
```

<a id="sym-1683372"></a>

## boost::attributes::attribute_value_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 100 · function

```
value_type const & boost::attributes::attribute_value_impl::get() const
```

Границы Ctags · строки 100–100

```
100 Возвращает m_value
```

<a id="sym-1683373"></a>

## boost::attributes::make_attribute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 109 · function

```
attribute_value boost::attributes::make_attribute_value(T && v)
```

AST · строки 109–113

```
111 Операция — typedef typename remove_cv< typename remove_reference< T >::type >::type value_type;
112 Возвращает attribute_value(new attribute_value_impl< value_type >(boost::forward< T >(v)))
```

<a id="sym-1683374"></a>

## boost::attributes::make_attribute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 118 · function

```
attribute_value boost::attributes::make_attribute_value(T const & v)
```

AST · строки 118–122

```
120 Операция — typedef typename remove_cv< T >::type value_type;
121 Возвращает attribute_value(new attribute_value_impl< value_type >(v))
```

<a id="sym-1683375"></a>

## boost::attributes::make_attribute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_impl.hpp, строка 125 · function

```
attribute_value boost::attributes::make_attribute_value(rv<T> const & v)
```

AST · строки 125–129

```
127 Операция — typedef typename remove_cv< T >::type value_type;
128 Возвращает attribute_value(new attribute_value_impl< value_type >(v))
```

<a id="sym-1683376"></a>

## boost::attribute_value_set::node_base::node_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 106 · prototype

```
boost::attribute_value_set::node_base::node_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683377"></a>

## boost::attribute_value_set::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 121 · prototype

```
boost::attribute_value_set::node::node(key_type const & key,mapped_type & data,bool dynamic)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683378"></a>

## boost::attribute_value_set::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 139 · function

```
BOOST_CONSTEXPR boost::attribute_value_set::const_iterator::const_iterator()
```

Границы Ctags · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1683379"></a>

## boost::attribute_value_set::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 140 · function

```
boost::attribute_value_set::const_iterator::const_iterator(node_base * n,attribute_value_set * cont)
```

AST · строки 140–144

```
140 Инициализирует — : m_pNode(n), m_pContainer(cont)
143 Пустое тело функции.
```

<a id="sym-1683380"></a>

## boost::attribute_value_set::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 147 · function

```
bool boost::attribute_value_set::const_iterator::operator ==(const_iterator const & that) const
```

AST · строки 147–150

```
149 Возвращает (m_pNode == that.m_pNode)
```

<a id="sym-1683381"></a>

## boost::attribute_value_set::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 151 · function

```
bool boost::attribute_value_set::const_iterator::operator !=(const_iterator const & that) const
```

AST · строки 151–154

```
153 Возвращает (m_pNode != that.m_pNode)
```

<a id="sym-1683382"></a>

## boost::attribute_value_set::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 157 · function

```
const_iterator & boost::attribute_value_set::const_iterator::operator ++()
```

Границы Ctags · строки 157–162

```
159 Вызывает m_pContainer->freeze()
160 Записывает в m_pNode значение m_pNode->m_pNext
161 Возвращает *this
```

<a id="sym-1683383"></a>

## boost::attribute_value_set::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 163 · function

```
const_iterator & boost::attribute_value_set::const_iterator::operator --()
```

Границы Ctags · строки 163–168

```
165 Вызывает m_pContainer->freeze()
166 Записывает в m_pNode значение m_pNode->m_pPrev
167 Возвращает *this
```

<a id="sym-1683384"></a>

## boost::attribute_value_set::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 169 · function

```
const_iterator boost::attribute_value_set::const_iterator::operator ++(int)
```

AST · строки 169–175

```
171 Объявляет — const_iterator tmp(*this);
172 Вызывает m_pContainer->freeze()
173 Записывает в m_pNode значение m_pNode->m_pNext
174 Возвращает tmp
```

<a id="sym-1683385"></a>

## boost::attribute_value_set::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 176 · function

```
const_iterator boost::attribute_value_set::const_iterator::operator --(int)
```

AST · строки 176–182

```
178 Объявляет — const_iterator tmp(*this);
179 Вызывает m_pContainer->freeze()
180 Записывает в m_pNode значение m_pNode->m_pPrev
181 Возвращает tmp
```

<a id="sym-1683386"></a>

## boost::attribute_value_set::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 185 · function

```
pointer boost::attribute_value_set::const_iterator::operator ->() const
```

AST · строки 185–185

```
185 Возвращает &(static_cast< node* >(m_pNode)->m_Value)
```

<a id="sym-1683387"></a>

## boost::attribute_value_set::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 186 · function

```
reference boost::attribute_value_set::const_iterator::operator *() const
```

AST · строки 186–186

```
186 Возвращает static_cast< node* >(m_pNode)->m_Value
```

<a id="sym-1683388"></a>

## boost::attribute_value_set::attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 217 · prototype

```
BOOST_LOG_API boost::attribute_value_set::attribute_value_set(size_type reserve_count=8)
```

Комментарий исходника

```
!
Default constructor

The constructor creates an empty set which can be filled later by subsequent
calls of \c insert method. Optionally, the amount of storage reserved for elements
to be inserted may be passed to the constructor.
The constructed set is frozen.

\param reserve_count Number of elements to reserve space for.
```

<a id="sym-1683389"></a>

## boost::attribute_value_set::attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 222 · function

```
boost::attribute_value_set::attribute_value_set(BOOST_RV_REF (attribute_value_set)that)
```

Выполняет присваивание that.m_pImpl из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 222–225

```
224 Записывает в that.m_pImpl значение NULL
```

<a id="sym-1683390"></a>

## boost::attribute_value_set::attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 238 · prototype

```
BOOST_LOG_API boost::attribute_value_set::attribute_value_set(attribute_set const & source_attrs,attribute_set const & thread_attrs,attribute_set const & global_attrs,size_type reserve_count=8)
```

Комментарий исходника

```
!
The constructor adopts three attribute sets into the value set.
The \a source_attrs attributes have the greatest preference when a same-named
attribute is found in several sets, \a global_attrs has the least.
The constructed set is not frozen.

\param source_attrs A set of source-specific attributes.
\param thread_attrs A set of thread-specific attributes.
\param global_attrs A set of global attributes.
\param reserve_count Amount of elements to reserve space for, in addition to the elements in the three attribute sets provided.
```

<a id="sym-1683391"></a>

## boost::attribute_value_set::attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 257 · prototype

```
BOOST_LOG_API boost::attribute_value_set::attribute_value_set(attribute_value_set const & source_attrs,attribute_set const & thread_attrs,attribute_set const & global_attrs,size_type reserve_count=8)
```

Комментарий исходника

```
!
The constructor adopts three attribute sets into the value set.
The \a source_attrs attributes have the greatest preference when a same-named
attribute is found in several sets, \a global_attrs has the least.
The constructed set is not frozen.

\pre The \a source_attrs set is frozen.

\param source_attrs A set of source-specific attributes.
\param thread_attrs A set of thread-specific attributes.
\param global_attrs A set of global attributes.
\param reserve_count Amount of elements to reserve space for, in addition to the elements in the three attribute sets provided.
```

<a id="sym-1683392"></a>

## boost::attribute_value_set::attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 276 · function

```
boost::attribute_value_set::attribute_value_set(BOOST_RV_REF (attribute_value_set)source_attrs,attribute_set const & thread_attrs,attribute_set const & global_attrs,size_type reserve_count=8)
```

Границы Ctags · строки 276–283

```
282 Вызывает construct(static_cast< attribute_value_set& >(source_attrs), thread_attrs, global_attrs, reserve_count)
```

<a id="sym-1683393"></a>

## boost::attribute_value_set::attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 291 · prototype

```
BOOST_LOG_API boost::attribute_value_set::attribute_value_set(attribute_value_set const & that)
```

Комментарий исходника

```
!
Copy constructor.

\pre The original set is frozen.
\post The constructed set is frozen, <tt>std::equal(begin(), end(), that.begin()) == true</tt>
```

<a id="sym-1683394"></a>

## boost::attribute_value_set::~attribute_value_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 296 · prototype

```
BOOST_LOG_API boost::attribute_value_set::~attribute_value_set()
```

Комментарий исходника

```
!
Destructor. Releases all referenced attribute values.
```

<a id="sym-1683395"></a>

## boost::attribute_value_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 301 · function

```
attribute_value_set & boost::attribute_value_set::operator =(attribute_value_set that)
```

Границы Ctags · строки 301–305

```
303 Вызывает this->swap(that)
304 Возвращает *this
```

<a id="sym-1683396"></a>

## boost::attribute_value_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 312 · function

```
void boost::attribute_value_set::swap(attribute_value_set & that)
```

AST · строки 312–317

```
314 Объявляет — implementation* const p = m_pImpl;
315 Записывает в m_pImpl значение that.m_pImpl
316 Записывает в that.m_pImpl значение p
```

<a id="sym-1683397"></a>

## boost::attribute_value_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 322 · prototype

```
BOOST_LOG_API const_iterator boost::attribute_value_set::begin() const
```

Комментарий исходника

```
!
\return Iterator to the first element of the set.
```

<a id="sym-1683398"></a>

## boost::attribute_value_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 326 · prototype

```
BOOST_LOG_API const_iterator boost::attribute_value_set::end() const
```

Комментарий исходника

```
!
\return Iterator to the after-the-last element of the set.
```

<a id="sym-1683399"></a>

## boost::attribute_value_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 331 · prototype

```
BOOST_LOG_API size_type boost::attribute_value_set::size() const
```

Комментарий исходника

```
!
\return Number of elements in the set.
```

<a id="sym-1683400"></a>

## boost::attribute_value_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 335 · function

```
bool boost::attribute_value_set::empty() const
```

AST · строки 335–335

```
335 Возвращает (this->size() == 0)
```

<a id="sym-1683401"></a>

## boost::attribute_value_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 343 · prototype

```
BOOST_LOG_API const_iterator boost::attribute_value_set::find(key_type key) const
```

Комментарий исходника

```
!
The method finds the attribute value by name.

\param key Attribute name.
\return Iterator to the found element or \c end() if the attribute with such name is not found.
```

<a id="sym-1683402"></a>

## boost::attribute_value_set::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 351 · function

```
mapped_type boost::attribute_value_set::operator [] (key_type key) const
```

AST · строки 351–358

```
353 Объявляет — const_iterator it = this->find(key);
354 Если (it != this->end())
355   Возвращает it->second
356 Иначе
357   Возвращает mapped_type()
```

<a id="sym-1683403"></a>

## boost::attribute_value_set::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 368 · function

```
result_of::extract<typename expressions::attribute_keyword<DescriptorT,ActorT>::value_type,DescriptorT>::type boost::attribute_value_set::operator [] (expressions::attribute_keyword<DescriptorT,ActorT> const & keyword) const
```

AST · строки 368–377

```
370 Операция — typedef typename expressions::attribute_keyword< DescriptorT, ActorT >::value_type attr_value_type;
371 Операция — typedef typename result_of::extract< attr_value_type, DescriptorT >::type result_type;
372 Объявляет — const_iterator it = this->find(keyword.get_name());
373 Если (it != this->end())
374   Возвращает it->second.extract< attr_value_type, DescriptorT >()
375 Иначе
376   Возвращает result_type()
```

<a id="sym-1683404"></a>

## boost::attribute_value_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 386 · function

```
size_type boost::attribute_value_set::count(key_type key) const
```

AST · строки 386–386

```
386 Возвращает size_type(this->find(key) != this->end())
```

<a id="sym-1683405"></a>

## boost::attribute_value_set::freeze

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 393 · prototype

```
BOOST_LOG_API void boost::attribute_value_set::freeze()
```

Комментарий исходника

```
!
The method acquires values of all adopted attributes.

\post The set is frozen.
```

<a id="sym-1683406"></a>

## boost::attribute_value_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 407 · prototype

```
BOOST_LOG_API std::pair<const_iterator,bool> boost::attribute_value_set::insert(key_type key,mapped_type const & mapped)
```

Комментарий исходника

```
!
Inserts an element into the set. The complexity of the operation is amortized constant.

\pre The set is frozen.

\param key The attribute name.
\param mapped The attribute value.

\returns An iterator to the inserted element and \c true if insertion succeeded. Otherwise,
         if the set already contains a same-named attribute value, iterator to the
         existing element and \c false.
```

<a id="sym-1683407"></a>

## boost::attribute_value_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 420 · function

```
std::pair<const_iterator,bool> boost::attribute_value_set::insert(const_reference value)
```

Возвращает результат this->insert с аргументами value.first, value.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает this->insert(value.first, value.second)
```

<a id="sym-1683408"></a>

## boost::attribute_value_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 431 · function

```
void boost::attribute_value_set::insert(FwdIteratorT begin,FwdIteratorT end)
```

AST · строки 431–435

```
433 Цикл — for (; begin != end; ++begin)
434   Вызывает this->insert(*begin)
```

<a id="sym-1683409"></a>

## boost::attribute_value_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 449 · function

```
void boost::attribute_value_set::insert(FwdIteratorT begin,FwdIteratorT end,OutputIteratorT out)
```

AST · строки 449–453

```
451 Цикл — for (; begin != end; ++begin, ++out)
452   Записывает в *out значение this->insert(*begin)
```

<a id="sym-1683410"></a>

## boost::attribute_value_set::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 458 · prototype

```
BOOST_LOG_API void boost::attribute_value_set::construct(attribute_value_set & source_attrs,attribute_set const & thread_attrs,attribute_set const & global_attrs,size_type reserve_count)
```

Комментарий исходника

```
! Constructs the object by moving from \a source_attrs. This function is mostly needed to maintain ABI stable between C++03 and C++11.
```

<a id="sym-1683411"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/attribute_value_set.hpp, строка 469 · function

```
void boost::swap(attribute_value_set & left,attribute_value_set & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает left.swap(right)
```

<a id="sym-1683412"></a>

## boost::attributes::basic_clock::impl::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/clock.hpp, строка 60 · function

```
attribute_value boost::attributes::basic_clock::impl::get_value()
```

AST · строки 60–64

```
62 Операция — typedef attribute_value_impl< value_type > result_value;
63 Возвращает attribute_value(new result_value(TimeTraitsT::get_clock()))
```

<a id="sym-1683413"></a>

## boost::attributes::basic_clock::basic_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/clock.hpp, строка 71 · function

```
boost::attributes::basic_clock::basic_clock()
```

AST · строки 71–73

```
71 Инициализирует — : attribute(new impl())
72 Пустое тело функции.
```

<a id="sym-1683414"></a>

## boost::attributes::basic_clock::basic_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/clock.hpp, строка 77 · function

```
boost::attributes::basic_clock::basic_clock(cast_source const & source)
```

AST · строки 77–79

```
77 Инициализирует — : attribute(source.as< impl >())
78 Пустое тело функции.
```

<a id="sym-1683415"></a>

## boost::attributes::constant::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 66 · function

```
boost::attributes::constant::impl::impl(value_type const & value)
```

AST · строки 66–66

```
66 Инициализирует — : base_type(value)
66 Пустое тело функции.
```

<a id="sym-1683416"></a>

## boost::attributes::constant::impl::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 70 · function

```
boost::attributes::constant::impl::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<value_type>::value)
```

AST · строки 70–73

```
70 Инициализирует — : base_type(boost::move(value))
72 Пустое тело функции.
```

<a id="sym-1683417"></a>

## boost::attributes::constant::constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 80 · function

```
boost::attributes::constant::constant(value_type const & value)
```

AST · строки 80–80

```
80 Инициализирует — : attribute(new impl(value))
80 Пустое тело функции.
```

<a id="sym-1683418"></a>

## boost::attributes::constant::constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 84 · function

```
boost::attributes::constant::constant(BOOST_RV_REF (value_type)value)
```

AST · строки 84–84

```
84 Инициализирует — : attribute(new impl(boost::move(value)))
84 Пустое тело функции.
```

<a id="sym-1683419"></a>

## boost::attributes::constant::constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 88 · function

```
boost::attributes::constant::constant(cast_source const & source)
```

AST · строки 88–90

```
88 Инициализирует — : attribute(source.as< impl >())
89 Пустое тело функции.
```

<a id="sym-1683420"></a>

## boost::attributes::constant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 95 · function

```
value_type const & boost::attributes::constant::get() const
```

Границы Ctags · строки 95–98

```
97 Возвращает static_cast< impl* >(this->get_impl())->get()
```

<a id="sym-1683421"></a>

## boost::attributes::make_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/constant.hpp, строка 110 · function

```
constant<typename boost::log::aux::make_embedded_string_type<typename remove_reference<T>::type>::type> boost::attributes::make_constant(BOOST_FWD_REF (T)val)
```

Границы Ctags · строки 110–116

```
112 Операция — typedef typename boost::log::aux::make_embedded_string_type< typename remove_reference< T >::type >::type value_type;
115 Возвращает constant< value_type >(boost::forward< T >(val))
```

<a id="sym-1683422"></a>

## boost::attributes::counter::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/counter.hpp, строка 70 · function

```
boost::attributes::counter::impl::impl(value_type initial,value_type step)
```

AST · строки 70–73

```
70 Инициализирует — : m_counter(initial), m_step(step)
72 Пустое тело функции.
```

<a id="sym-1683423"></a>

## boost::attributes::counter::impl::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/counter.hpp, строка 75 · function

```
attribute_value boost::attributes::counter::impl::get_value()
```

AST · строки 75–84

```
77 Ветка препроцессора — #ifndef BOOST_LOG_NO_THREADS
78   Объявляет — value_type value = m_counter.fetch_add(m_step, boost::memory_order_relaxed);
79   Ветка препроцессора — #else
80     Объявляет — value_type value = m_counter;
81     Обновляет m_counter операцией += с m_step
83 Возвращает make_attribute_value(value)
```

<a id="sym-1683424"></a>

## boost::attributes::counter::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/counter.hpp, строка 95 · function

```
boost::attributes::counter::counter(value_type initial=(value_type)0,value_type step=(value_type)1)
```

AST · строки 95–98

```
95 Инициализирует — : attribute(new impl(initial, step))
97 Пустое тело функции.
```

<a id="sym-1683425"></a>

## boost::attributes::counter::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/counter.hpp, строка 103 · function

```
boost::attributes::counter::counter(cast_source const & source)
```

AST · строки 103–106

```
103 Инициализирует — : attribute(source.as< impl >())
105 Пустое тело функции.
```

<a id="sym-1683426"></a>

## boost::attributes::current_process_id::current_process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_process_id.hpp, строка 49 · function

```
boost::attributes::current_process_id::current_process_id()
```

AST · строки 49–49

```
49 Инициализирует — : base_type(boost::log::aux::this_process::get_id())
49 Пустое тело функции.
```

<a id="sym-1683427"></a>

## boost::attributes::current_process_id::current_process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_process_id.hpp, строка 53 · function

```
boost::attributes::current_process_id::current_process_id(cast_source const & source)
```

AST · строки 53–56

```
53 Инициализирует — : base_type(source)
55 Пустое тело функции.
```

<a id="sym-1683428"></a>

## boost::aux::get_process_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_process_name.hpp, строка 35 · prototype

```
BOOST_LOG_API std::string boost::aux::get_process_name()
```

Комментарий исходника

```
! The function returns the current process name
```

<a id="sym-1683429"></a>

## boost::attributes::current_process_name::current_process_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_process_name.hpp, строка 53 · function

```
boost::attributes::current_process_name::current_process_name()
```

AST · строки 53–53

```
53 Инициализирует — : base_type(boost::log::aux::get_process_name())
53 Пустое тело функции.
```

<a id="sym-1683430"></a>

## boost::attributes::current_process_name::current_process_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_process_name.hpp, строка 57 · function

```
boost::attributes::current_process_name::current_process_name(cast_source const & source)
```

AST · строки 57–60

```
57 Инициализирует — : base_type(source)
59 Пустое тело функции.
```

<a id="sym-1683431"></a>

## boost::attributes::current_thread_id::impl::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_thread_id.hpp, строка 63 · function

```
bool boost::attributes::current_thread_id::impl::dispatch(type_dispatcher & dispatcher)
```

AST · строки 63–74

```
65 Объявляет — type_dispatcher::callback< value_type > callback = dispatcher.get_callback< value_type >();
67 Если (callback)
69   Вызывает callback(boost::log::aux::this_thread::get_id())
70   Возвращает true
72 Иначе
73   Возвращает false
```

<a id="sym-1683432"></a>

## boost::attributes::current_thread_id::impl::detach_from_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_thread_id.hpp, строка 76 · function

```
intrusive_ptr<attribute_value::impl> boost::attributes::current_thread_id::impl::detach_from_thread()
```

AST · строки 76–80

```
78 Операция — typedef attribute_value_impl< value_type > detached_value;
79 Возвращает new detached_value(boost::log::aux::this_thread::get_id())
```

<a id="sym-1683433"></a>

## boost::attributes::current_thread_id::impl::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_thread_id.hpp, строка 82 · function

```
typeindex::type_index boost::attributes::current_thread_id::impl::get_type() const
```

AST · строки 82–82

```
82 Возвращает typeindex::type_id< value_type >()
```

<a id="sym-1683434"></a>

## boost::attributes::current_thread_id::current_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_thread_id.hpp, строка 89 · function

```
boost::attributes::current_thread_id::current_thread_id()
```

AST · строки 89–91

```
89 Инициализирует — : attribute(new impl())
90 Пустое тело функции.
```

<a id="sym-1683435"></a>

## boost::attributes::current_thread_id::current_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/current_thread_id.hpp, строка 95 · function

```
boost::attributes::current_thread_id::current_thread_id(cast_source const & source)
```

AST · строки 95–98

```
95 Инициализирует — : attribute(source.as< impl >())
97 Пустое тело функции.
```

<a id="sym-1683436"></a>

## boost::fallback_to_none::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 45 · function

```
bool boost::fallback_to_none::apply_default(FunT &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-1683437"></a>

## boost::fallback_to_none::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 54 · function

```
bool boost::fallback_to_none::apply_default(FunT const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1683438"></a>

## boost::fallback_to_none::on_invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 62 · function

```
void boost::fallback_to_none::on_invalid_type(typeindex::type_index const &)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1683439"></a>

## boost::fallback_to_none::on_missing_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 69 · function

```
void boost::fallback_to_none::on_missing_value()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1683440"></a>

## boost::fallback_to_throw::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 85 · function

```
bool boost::fallback_to_throw::apply_default(FunT &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1683441"></a>

## boost::fallback_to_throw::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 94 · function

```
bool boost::fallback_to_throw::apply_default(FunT const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-1683442"></a>

## boost::fallback_to_throw::on_invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 102 · function

```
void boost::fallback_to_throw::on_invalid_type(typeindex::type_index const & t)
```

AST · строки 102–105

```
104 Вызывает BOOST_LOG_THROW_DESCR_PARAMS(invalid_type, "Attribute value has incompatible type", (t))
```

<a id="sym-1683443"></a>

## boost::fallback_to_throw::on_missing_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 110 · function

```
void boost::fallback_to_throw::on_missing_value()
```

Передаёт управление BOOST_LOG_THROW_DESCR с аргументами missing_value, "Attribute value not found". Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает BOOST_LOG_THROW_DESCR(missing_value, "Attribute value not found")
```

<a id="sym-1683444"></a>

## boost::fallback_to_default::fallback_to_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 130 · function

```
boost::fallback_to_default::fallback_to_default()
```

AST · строки 130–132

```
130 Инициализирует — : m_default()
131 Пустое тело функции.
```

<a id="sym-1683445"></a>

## boost::fallback_to_default::fallback_to_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 137 · function

```
boost::fallback_to_default::fallback_to_default(default_type const & def_val)
```

AST · строки 137–139

```
137 Инициализирует — : m_default(def_val)
138 Пустое тело функции.
```

<a id="sym-1683446"></a>

## boost::fallback_to_default::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 145 · function

```
bool boost::fallback_to_default::apply_default(FunT & fun) const
```

AST · строки 145–149

```
147 Вызывает fun(m_default)
148 Возвращает true
```

<a id="sym-1683447"></a>

## boost::fallback_to_default::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 155 · function

```
bool boost::fallback_to_default::apply_default(FunT const & fun) const
```

AST · строки 155–159

```
157 Вызывает fun(m_default)
158 Возвращает true
```

<a id="sym-1683448"></a>

## boost::fallback_to_default::on_invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 164 · function

```
void boost::fallback_to_default::on_invalid_type(typeindex::type_index const &)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1683449"></a>

## boost::fallback_to_default::on_missing_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/fallback_policy.hpp, строка 171 · function

```
void boost::fallback_to_default::on_missing_value()
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-1683450"></a>

## boost::attributes::function::impl_template::impl_template

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/function.hpp, строка 81 · function

```
boost::attributes::function::impl_template::impl_template(T const & fun)
```

AST · строки 81–81

```
81 Инициализирует — : m_Functor(fun)
81 Пустое тело функции.
```

<a id="sym-1683451"></a>

## boost::attributes::function::impl_template::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/function.hpp, строка 83 · function

```
attribute_value boost::attributes::function::impl_template::get_value()
```

AST · строки 83–86

```
85 Возвращает attributes::make_attribute_value(m_Functor())
```

<a id="sym-1683452"></a>

## boost::attributes::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/function.hpp, строка 94 · function

```
boost::attributes::function::function(T const & fun)
```

AST · строки 94–96

```
94 Инициализирует — : attribute(new impl_template< T >(fun))
95 Пустое тело функции.
```

<a id="sym-1683453"></a>

## boost::attributes::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/function.hpp, строка 100 · function

```
boost::attributes::function::function(cast_source const & source)
```

AST · строки 100–103

```
100 Инициализирует — : attribute(source.as< impl >())
102 Пустое тело функции.
```

<a id="sym-1683454"></a>

## boost::attributes::make_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/function.hpp, строка 121 · function

```
function<typename remove_cv<typename remove_reference<typename boost::result_of<T ()>::type>::type>::type> boost::attributes::make_function(T const & fun)
```

AST · строки 121–131

```
123 Операция — typedef typename remove_cv< typename remove_reference< typename boost::result_of< T() >::type >::type >::type result_type;
129 Операция — typedef function< result_type > function_type;
130 Возвращает function_type(fun)
```

<a id="sym-1683455"></a>

## boost::attributes::make_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/function.hpp, строка 149 · function

```
function<typename remove_cv<typename remove_reference<R>::type>::type> boost::attributes::make_function(T const & fun)
```

AST · строки 149–157

```
151 Операция — typedef typename remove_cv< typename remove_reference< R >::type >::type result_type;
155 Операция — typedef function< result_type > function_type;
156 Возвращает function_type(fun)
```

<a id="sym-1683456"></a>

## boost::attributes::mutable_constant::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 115 · function

```
boost::attributes::mutable_constant::impl::impl(value_type const & value)
```

AST · строки 115–117

```
115 Инициализирует — : m_Value(new attr_value(value))
116 Пустое тело функции.
```

<a id="sym-1683457"></a>

## boost::attributes::mutable_constant::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 121 · function

```
boost::attributes::mutable_constant::impl::impl(BOOST_RV_REF (value_type)value)
```

AST · строки 121–123

```
121 Инициализирует — : m_Value(new attr_value(boost::move(value)))
122 Пустое тело функции.
```

<a id="sym-1683458"></a>

## boost::attributes::mutable_constant::impl::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 125 · function

```
attribute_value boost::attributes::mutable_constant::impl::get_value()
```

AST · строки 125–129

```
127 Объявляет — scoped_read_lock lock(m_Mutex);
128 Возвращает attribute_value(m_Value)
```

<a id="sym-1683459"></a>

## boost::attributes::mutable_constant::impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 131 · function

```
void boost::attributes::mutable_constant::impl::set(value_type const & value)
```

AST · строки 131–136

```
133 Объявляет — intrusive_ptr< attr_value > p = new attr_value(value);
134 Объявляет — scoped_write_lock lock(m_Mutex);
135 Вызывает m_Value.swap(p)
```

<a id="sym-1683460"></a>

## boost::attributes::mutable_constant::impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 138 · function

```
void boost::attributes::mutable_constant::impl::set(BOOST_RV_REF (value_type)value)
```

AST · строки 138–143

```
140 Объявляет — intrusive_ptr< attr_value > p = new attr_value(boost::move(value));
141 Объявляет — scoped_write_lock lock(m_Mutex);
142 Вызывает m_Value.swap(p)
```

<a id="sym-1683461"></a>

## boost::attributes::mutable_constant::impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 145 · function

```
value_type boost::attributes::mutable_constant::impl::get() const
```

AST · строки 145–149

```
147 Объявляет — scoped_read_lock lock(m_Mutex);
148 Возвращает m_Value->get()
```

<a id="sym-1683462"></a>

## boost::attributes::mutable_constant::mutable_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 156 · function

```
boost::attributes::mutable_constant::mutable_constant(value_type const & value)
```

AST · строки 156–158

```
156 Инициализирует — : attribute(new impl(value))
157 Пустое тело функции.
```

<a id="sym-1683463"></a>

## boost::attributes::mutable_constant::mutable_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 162 · function

```
boost::attributes::mutable_constant::mutable_constant(BOOST_RV_REF (value_type)value)
```

AST · строки 162–164

```
162 Инициализирует — : attribute(new impl(boost::move(value)))
163 Пустое тело функции.
```

<a id="sym-1683464"></a>

## boost::attributes::mutable_constant::mutable_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 168 · function

```
boost::attributes::mutable_constant::mutable_constant(cast_source const & source)
```

AST · строки 168–170

```
168 Инициализирует — : attribute(source.as< impl >())
169 Пустое тело функции.
```

<a id="sym-1683465"></a>

## boost::attributes::mutable_constant::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 176 · function

```
void boost::attributes::mutable_constant::set(value_type const & value)
```

AST · строки 176–179

```
178 Вызывает get_impl()->set(value)
```

<a id="sym-1683466"></a>

## boost::attributes::mutable_constant::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 184 · function

```
void boost::attributes::mutable_constant::set(BOOST_RV_REF (value_type)value)
```

AST · строки 184–187

```
186 Вызывает get_impl()->set(boost::move(value))
```

<a id="sym-1683467"></a>

## boost::attributes::mutable_constant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 193 · function

```
value_type boost::attributes::mutable_constant::get() const
```

AST · строки 193–196

```
195 Возвращает get_impl()->get()
```

<a id="sym-1683468"></a>

## boost::attributes::mutable_constant::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 202 · function

```
impl * boost::attributes::mutable_constant::get_impl() const
```

AST · строки 202–205

```
204 Возвращает static_cast< impl* >(attribute::get_impl())
```

<a id="sym-1683469"></a>

## boost::attributes::mutable_constant::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 239 · function

```
boost::attributes::mutable_constant::impl::impl(value_type const & value)
```

AST · строки 239–241

```
239 Инициализирует — : m_Value(new attr_value(value))
240 Пустое тело функции.
```

<a id="sym-1683470"></a>

## boost::attributes::mutable_constant::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 245 · function

```
boost::attributes::mutable_constant::impl::impl(BOOST_RV_REF (value_type)value)
```

AST · строки 245–247

```
245 Инициализирует — : m_Value(new attr_value(boost::move(value)))
246 Пустое тело функции.
```

<a id="sym-1683471"></a>

## boost::attributes::mutable_constant::impl::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 249 · function

```
attribute_value boost::attributes::mutable_constant::impl::get_value()
```

Возвращает результат attribute_value с аргументами m_Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает attribute_value(m_Value)
```

<a id="sym-1683472"></a>

## boost::attributes::mutable_constant::impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 254 · function

```
void boost::attributes::mutable_constant::impl::set(value_type const & value)
```

AST · строки 254–257

```
256 Записывает в m_Value значение new attr_value(value)
```

<a id="sym-1683473"></a>

## boost::attributes::mutable_constant::impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 258 · function

```
void boost::attributes::mutable_constant::impl::set(BOOST_RV_REF (value_type)value)
```

AST · строки 258–261

```
260 Записывает в m_Value значение new attr_value(boost::move(value))
```

<a id="sym-1683474"></a>

## boost::attributes::mutable_constant::impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 263 · function

```
value_type boost::attributes::mutable_constant::impl::get() const
```

Возвращает результат m_Value->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает m_Value->get()
```

<a id="sym-1683475"></a>

## boost::attributes::mutable_constant::mutable_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 273 · function

```
boost::attributes::mutable_constant::mutable_constant(value_type const & value)
```

AST · строки 273–275

```
273 Инициализирует — : attribute(new impl(value))
274 Пустое тело функции.
```

<a id="sym-1683476"></a>

## boost::attributes::mutable_constant::mutable_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 279 · function

```
boost::attributes::mutable_constant::mutable_constant(BOOST_RV_REF (value_type)value)
```

AST · строки 279–281

```
279 Инициализирует — : attribute(new impl(boost::move(value)))
280 Пустое тело функции.
```

<a id="sym-1683477"></a>

## boost::attributes::mutable_constant::mutable_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 285 · function

```
boost::attributes::mutable_constant::mutable_constant(cast_source const & source)
```

AST · строки 285–287

```
285 Инициализирует — : attribute(source.as< impl >())
286 Пустое тело функции.
```

<a id="sym-1683478"></a>

## boost::attributes::mutable_constant::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 292 · function

```
void boost::attributes::mutable_constant::set(value_type const & value)
```

AST · строки 292–295

```
294 Вызывает get_impl()->set(value)
```

<a id="sym-1683479"></a>

## boost::attributes::mutable_constant::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 300 · function

```
void boost::attributes::mutable_constant::set(BOOST_RV_REF (value_type)value)
```

AST · строки 300–303

```
302 Вызывает get_impl()->set(boost::move(value))
```

<a id="sym-1683480"></a>

## boost::attributes::mutable_constant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 308 · function

```
value_type boost::attributes::mutable_constant::get() const
```

AST · строки 308–311

```
310 Возвращает get_impl()->get()
```

<a id="sym-1683481"></a>

## boost::attributes::mutable_constant::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/mutable_constant.hpp, строка 317 · function

```
impl * boost::attributes::mutable_constant::get_impl() const
```

AST · строки 317–320

```
319 Возвращает static_cast< impl* >(attribute::get_impl())
```

<a id="sym-1683482"></a>

## boost::attributes::aux::named_scope_list_node::named_scope_list_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 52 · function

```
boost::attributes::aux::named_scope_list_node::named_scope_list_node()
```

Границы Ctags · строки 52–52

```
52 Записывает в _m_pPrev значение _m_pNext = this
```

<a id="sym-1683483"></a>

## boost::attributes::named_scope_entry::named_scope_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 104 · function

```
boost::attributes::named_scope_entry::named_scope_entry(string_literal const & sn,string_literal const & fn,unsigned int ln,scope_name_type t=general)
```

AST · строки 104–110

```
104 Инициализирует — : scope_name(sn), file_name(fn), line(ln), type(t)
109 Пустое тело функции.
```

<a id="sym-1683484"></a>

## boost::attributes::named_scope_list::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 167 · function

```
boost::attributes::named_scope_list::iter::iter()
```

AST · строки 167–167

```
167 Инициализирует — : m_pNode(NULL)
167 Пустое тело функции.
```

<a id="sym-1683485"></a>

## boost::attributes::named_scope_list::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 168 · function

```
boost::attributes::named_scope_list::iter::iter(aux::named_scope_list_node * pNode)
```

AST · строки 168–168

```
168 Инициализирует — : m_pNode(pNode)
168 Пустое тело функции.
```

<a id="sym-1683486"></a>

## boost::attributes::named_scope_list::iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 169 · function

```
boost::attributes::named_scope_list::iter::iter(iter<false> const & that)
```

AST · строки 169–169

```
169 Инициализирует — : m_pNode(that.m_pNode)
169 Пустое тело функции.
```

<a id="sym-1683487"></a>

## boost::attributes::named_scope_list::iter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 173 · function

```
iter & boost::attributes::named_scope_list::iter::operator =(iter<f> const & that)
```

Границы Ctags · строки 173–177

```
175 Записывает в m_pNode значение that.m_pNode
176 Возвращает *this
```

<a id="sym-1683488"></a>

## boost::attributes::named_scope_list::iter::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 181 · function

```
bool boost::attributes::named_scope_list::iter::operator ==(iter<f> const & that) const
```

AST · строки 181–181

```
181 Возвращает (m_pNode == that.m_pNode)
```

<a id="sym-1683489"></a>

## boost::attributes::named_scope_list::iter::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 183 · function

```
bool boost::attributes::named_scope_list::iter::operator !=(iter<f> const & that) const
```

AST · строки 183–183

```
183 Возвращает (m_pNode != that.m_pNode)
```

<a id="sym-1683490"></a>

## boost::attributes::named_scope_list::iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 186 · function

```
iter & boost::attributes::named_scope_list::iter::operator ++()
```

Границы Ctags · строки 186–190

```
188 Записывает в m_pNode значение m_pNode->_m_pNext
189 Возвращает *this
```

<a id="sym-1683491"></a>

## boost::attributes::named_scope_list::iter::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 191 · function

```
iter & boost::attributes::named_scope_list::iter::operator --()
```

Границы Ctags · строки 191–195

```
193 Записывает в m_pNode значение m_pNode->_m_pPrev
194 Возвращает *this
```

<a id="sym-1683492"></a>

## boost::attributes::named_scope_list::iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 196 · function

```
iter boost::attributes::named_scope_list::iter::operator ++(int)
```

AST · строки 196–201

```
198 Объявляет — iter tmp(*this);
199 Записывает в m_pNode значение m_pNode->_m_pNext
200 Возвращает tmp
```

<a id="sym-1683493"></a>

## boost::attributes::named_scope_list::iter::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 202 · function

```
iter boost::attributes::named_scope_list::iter::operator --(int)
```

AST · строки 202–207

```
204 Объявляет — iter tmp(*this);
205 Записывает в m_pNode значение m_pNode->_m_pPrev
206 Возвращает tmp
```

<a id="sym-1683494"></a>

## boost::attributes::named_scope_list::iter::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 210 · function

```
pointer boost::attributes::named_scope_list::iter::operator ->() const
```

AST · строки 210–210

```
210 Возвращает static_cast< pointer >(m_pNode)
```

<a id="sym-1683495"></a>

## boost::attributes::named_scope_list::iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 211 · function

```
reference boost::attributes::named_scope_list::iter::operator *() const
```

AST · строки 211–211

```
211 Возвращает *static_cast< pointer >(m_pNode)
```

<a id="sym-1683496"></a>

## boost::attributes::named_scope_list::named_scope_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 258 · function

```
boost::attributes::named_scope_list::named_scope_list()
```

AST · строки 258–258

```
258 Инициализирует — : m_Size(0), m_fNeedToDeallocate(false)
258 Пустое тело функции.
```

<a id="sym-1683497"></a>

## boost::attributes::named_scope_list::named_scope_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 264 · prototype

```
BOOST_LOG_API boost::attributes::named_scope_list::named_scope_list(named_scope_list const & that)
```

Комментарий исходника

```
!
Copy constructor

\post <tt>std::equal(begin(), end(), that.begin()) == true</tt>
```

<a id="sym-1683498"></a>

## boost::attributes::named_scope_list::~named_scope_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 268 · prototype

```
BOOST_LOG_API boost::attributes::named_scope_list::~named_scope_list()
```

Комментарий исходника

```
!
Destructor. Destroys the stored entries.
```

<a id="sym-1683499"></a>

## boost::attributes::named_scope_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 275 · function

```
named_scope_list & boost::attributes::named_scope_list::operator =(named_scope_list const & that)
```

Границы Ctags · строки 275–283

```
277 Если (this != &that)
279   Объявляет — named_scope_list tmp(that);
280   Вызывает swap(tmp)
282 Возвращает *this
```

<a id="sym-1683500"></a>

## boost::attributes::named_scope_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 288 · function

```
const_iterator boost::attributes::named_scope_list::begin() const
```

Возвращает результат const_iterator с аргументами m_RootNode._m_pNext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает const_iterator(m_RootNode._m_pNext)
```

<a id="sym-1683501"></a>

## boost::attributes::named_scope_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 292 · function

```
const_iterator boost::attributes::named_scope_list::end() const
```

AST · строки 292–292

```
292 Возвращает const_iterator(const_cast< aux::named_scope_list_node* >(&m_RootNode))
```

<a id="sym-1683502"></a>

## boost::attributes::named_scope_list::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 296 · function

```
const_reverse_iterator boost::attributes::named_scope_list::rbegin() const
```

AST · строки 296–296

```
296 Возвращает const_reverse_iterator(end())
```

<a id="sym-1683503"></a>

## boost::attributes::named_scope_list::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 300 · function

```
const_reverse_iterator boost::attributes::named_scope_list::rend() const
```

AST · строки 300–300

```
300 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1683504"></a>

## boost::attributes::named_scope_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 305 · function

```
size_type boost::attributes::named_scope_list::size() const
```

AST · строки 305–305

```
305 Возвращает m_Size
```

<a id="sym-1683505"></a>

## boost::attributes::named_scope_list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 309 · function

```
bool boost::attributes::named_scope_list::empty() const
```

AST · строки 309–309

```
309 Возвращает (m_Size == 0)
```

<a id="sym-1683506"></a>

## boost::attributes::named_scope_list::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 314 · prototype

```
BOOST_LOG_API void boost::attributes::named_scope_list::swap(named_scope_list & that)
```

Комментарий исходника

```
!
Swaps two instances of the container
```

<a id="sym-1683507"></a>

## boost::attributes::named_scope_list::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 319 · function

```
const_reference boost::attributes::named_scope_list::back() const
```

AST · строки 319–319

```
319 Возвращает *rbegin()
```

<a id="sym-1683508"></a>

## boost::attributes::named_scope_list::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 323 · function

```
const_reference boost::attributes::named_scope_list::front() const
```

AST · строки 323–323

```
323 Возвращает *begin()
```

<a id="sym-1683509"></a>

## boost::attributes::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 328 · function

```
std::basic_ostream<CharT,TraitsT> & boost::attributes::operator <<(std::basic_ostream<CharT,TraitsT> & strm,named_scope_list const & sl)
```

Границы Ctags · строки 328–341

```
330 Если (strm.good())
332   Объявляет — named_scope_list::const_iterator it = sl.begin(), end = sl.end();
333   Если (it != end)
335     Операция — strm << it->scope_name.c_str()
336     Цикл — for (++it; it != end; ++it)
337       Операция — strm << "->" << it->scope_name.c_str()
340 Возвращает strm
```

<a id="sym-1683510"></a>

## boost::attributes::named_scope::sentry::sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 375 · function

```
boost::attributes::named_scope::sentry::sentry(string_literal const & sn,string_literal const & fn,unsigned int ln,scope_entry::scope_name_type t=scope_entry::general)
```

AST · строки 375–379

```
375 Инициализирует — : m_Entry(sn, fn, ln, t)
378 Вызывает named_scope::push_scope(m_Entry)
```

<a id="sym-1683511"></a>

## boost::attributes::named_scope::sentry::~sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 384 · function

```
boost::attributes::named_scope::sentry::~sentry()
```

Передаёт управление named_scope::pop_scope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает named_scope::pop_scope()
```

<a id="sym-1683512"></a>

## boost::attributes::named_scope::named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 404 · prototype

```
boost::attributes::named_scope::named_scope()
```

Комментарий исходника

```
!
Constructor. Creates an attribute.
```

<a id="sym-1683513"></a>

## boost::attributes::named_scope::named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 408 · prototype

```
boost::attributes::named_scope::named_scope(cast_source const & source)
```

Комментарий исходника

```
!
Constructor for casting support
```

<a id="sym-1683514"></a>

## boost::attributes::named_scope::push_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 415 · prototype

```
void boost::attributes::named_scope::push_scope(scope_entry const & entry)
```

Комментарий исходника

```
!
The method pushes the scope to the back of the current thread's scope list

\b Throws: Nothing.
```

<a id="sym-1683515"></a>

## boost::attributes::named_scope::pop_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 421 · prototype

```
void boost::attributes::named_scope::pop_scope()
```

Комментарий исходника

```
!
The method pops the last pushed scope from the current thread's scope list

\b Throws: Nothing.
```

<a id="sym-1683516"></a>

## boost::attributes::named_scope::get_scopes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/named_scope.hpp, строка 431 · prototype

```
value_type const & boost::attributes::named_scope::get_scopes()
```

Комментарий исходника

```
!
 \return The current thread's list of scopes

 \note The returned reference is only valid until the current thread ends. The scopes in the
       returned container may change if the execution scope is changed (i.e. either \c push_scope
       or \c pop_scope is called). User has to copy the stack if he wants to keep it intact regardless
       of the execution scope.
```

<a id="sym-1683517"></a>

## boost::aux::scoped_logger_attribute::scoped_logger_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 75 · function

```
boost::aux::scoped_logger_attribute::scoped_logger_attribute(logger_type & l,attribute_name const & name,attribute const & attr)
```

AST · строки 75–86

```
75 Инициализирует — : m_pLogger(boost::addressof(l))
78 Объявляет — std::pair< attribute_set::iterator, bool > res = l.add_attribute(name, attr);
82 Если (res.second)
83   Записывает в m_itAttribute значение res.first
84 Иначе
85   Записывает в m_pLogger значение NULL
```

<a id="sym-1683518"></a>

## boost::aux::scoped_logger_attribute::scoped_logger_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 88 · function

```
boost::aux::scoped_logger_attribute::scoped_logger_attribute(BOOST_RV_REF (scoped_logger_attribute)that)
```

Выполняет присваивание that.m_pLogger из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 88–93

```
92 Записывает в that.m_pLogger значение NULL
```

<a id="sym-1683519"></a>

## boost::aux::scoped_logger_attribute::~scoped_logger_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 96 · function

```
boost::aux::scoped_logger_attribute::~scoped_logger_attribute()
```

AST · строки 96–100

```
98 Если (m_pLogger)
99   Вызывает m_pLogger->remove_attribute(m_itAttribute)
```

<a id="sym-1683520"></a>

## boost::add_scoped_logger_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 126 · function

```
BOOST_FORCEINLINE aux::scoped_logger_attribute<LoggerT> boost::add_scoped_logger_attribute(LoggerT & l,attribute_name const & name,attribute const & attr)
```

Границы Ctags · строки 126–134

```
128 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
129   Возвращает aux::scoped_logger_attribute< LoggerT >(l, name, attr)
130   Ветка препроцессора — #else
131     Объявляет — aux::scoped_logger_attribute< LoggerT > guard(l, name, attr);
132     Возвращает boost::move(guard)
```

<a id="sym-1683521"></a>

## boost::aux::scoped_thread_attribute::scoped_thread_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 172 · function

```
boost::aux::scoped_thread_attribute::scoped_thread_attribute(attribute_name const & name,attribute const & attr)
```

AST · строки 172–183

```
172 Инициализирует — : m_pCore(core::get())
175 Объявляет — std::pair< attribute_set::iterator, bool > res = m_pCore->add_thread_attribute(name, attr);
179 Если (res.second)
180   Записывает в m_itAttribute значение res.first
181 Иначе
182   Вызывает m_pCore.reset()
```

<a id="sym-1683522"></a>

## boost::aux::scoped_thread_attribute::scoped_thread_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 185 · function

```
boost::aux::scoped_thread_attribute::scoped_thread_attribute(BOOST_RV_REF (scoped_thread_attribute)that)
```

Передаёт управление m_pCore.swap с аргументами that.m_pCore. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 185–188

```
187 Вызывает m_pCore.swap(that.m_pCore)
```

<a id="sym-1683523"></a>

## boost::aux::scoped_thread_attribute::~scoped_thread_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 191 · function

```
boost::aux::scoped_thread_attribute::~scoped_thread_attribute()
```

AST · строки 191–195

```
193 Если (!!m_pCore)
194   Вызывает m_pCore->remove_thread_attribute(m_itAttribute)
```

<a id="sym-1683524"></a>

## boost::add_scoped_thread_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/scoped_attribute.hpp, строка 219 · function

```
BOOST_FORCEINLINE aux::scoped_thread_attribute boost::add_scoped_thread_attribute(attribute_name const & name,attribute const & attr)
```

Границы Ctags · строки 219–227

```
221 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
222   Возвращает aux::scoped_thread_attribute(name, attr)
223   Ветка препроцессора — #else
224     Объявляет — aux::scoped_thread_attribute guard(name, attr);
225     Возвращает boost::move(guard)
```

<a id="sym-1683525"></a>

## boost::attributes::utc_time_traits::get_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/time_traits.hpp, строка 54 · function

```
time_type boost::attributes::utc_time_traits::get_clock()
```

Возвращает результат clock_source::universal_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает clock_source::universal_time()
```

<a id="sym-1683526"></a>

## boost::attributes::local_time_traits::get_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/time_traits.hpp, строка 67 · function

```
time_type boost::attributes::local_time_traits::get_clock()
```

Возвращает результат clock_source::local_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает clock_source::local_time()
```

<a id="sym-1683527"></a>

## boost::attributes::timer::timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/timer.hpp, строка 68 · prototype

```
boost::attributes::timer::timer()
```

Комментарий исходника

```
!
Constructor. Starts time counting.
```

<a id="sym-1683528"></a>

## boost::attributes::timer::timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/timer.hpp, строка 72 · prototype

```
boost::attributes::timer::timer(cast_source const & source)
```

Комментарий исходника

```
!
Constructor for casting support
```

<a id="sym-1683529"></a>

## boost::aux::value_ref_initializer::value_ref_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 124 · function

```
boost::aux::value_ref_initializer::value_ref_initializer(RefT & ref)
```

AST · строки 124–126

```
124 Инициализирует — : m_ref(ref)
125 Пустое тело функции.
```

<a id="sym-1683530"></a>

## boost::aux::value_ref_initializer::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 129 · function

```
result_type boost::aux::value_ref_initializer::operator () (ArgT const & arg) const
```

AST · строки 129–132

```
131 Записывает в m_ref значение RefT(arg)
```

<a id="sym-1683531"></a>

## boost::aux::unwrap_value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 141 · function

```
BOOST_FORCEINLINE typename boost::enable_if_c<mpl::is_sequence<T>::value,value_ref<T,TagT>>::type boost::aux::unwrap_value_ref(value_ref<T,TagT> const & r)
```

AST · строки 141–144

```
143 Возвращает r
```

<a id="sym-1683532"></a>

## boost::aux::unwrap_value_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 148 · function

```
BOOST_FORCEINLINE typename boost::disable_if_c<mpl::is_sequence<T>::value,T const &>::type boost::aux::unwrap_value_ref(value_ref<T,TagT> const & r)
```

Возвращает результат r.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает r.get()
```

<a id="sym-1683533"></a>

## boost::value_extractor::value_extractor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 178 · function

```
boost::value_extractor::value_extractor()
```

AST · строки 178–185

```
183 Инициализирует — : fallback_policy(static_cast< fallback_policy const& >(that))
184 Пустое тело функции.
```

<a id="sym-1683534"></a>

## boost::value_extractor::value_extractor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 193 · function

```
boost::value_extractor::value_extractor(U const & arg)
```

AST · строки 193–193

```
193 Инициализирует — : fallback_policy(arg)
193 Пустое тело функции.
```

<a id="sym-1683535"></a>

## boost::value_extractor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 202 · function

```
result_type boost::value_extractor::operator () (attribute_value const & attr) const
```

AST · строки 202–217

```
204 Объявляет — result_type res;
205 Объявляет — aux::value_ref_initializer< result_type > initializer(res);
206 Если (!!attr)
208   Объявляет — static_type_dispatcher< value_type > disp(initializer);
209   Если (!attr.dispatch(disp) && !fallback_policy::apply_default(initializer))
210     Вызывает fallback_policy::on_invalid_type(attr.get_type())
212 Иначе
212   Если (!fallback_policy::apply_default(initializer))
214     Вызывает fallback_policy::on_missing_value()
216 Возвращает res
```

<a id="sym-1683536"></a>

## boost::value_extractor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 228 · function

```
result_type boost::value_extractor::operator () (attribute_name const & name,attribute_value_set const & attrs) const
```

AST · строки 228–244

```
230 Защищённый блок — try
232   Объявляет — attribute_value_set::const_iterator it = attrs.find(name);
233   Если (it != attrs.end())
234     Возвращает operator() (it->second)
235   Иначе
236     Возвращает operator() (attribute_value())
238   Обработчик исключения — catch (exception& e)
241     Вызывает boost::log::aux::attach_attribute_name_info(e, name)
242     Выбрасывает исключение — throw;
```

<a id="sym-1683537"></a>

## boost::value_extractor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 255 · function

```
result_type boost::value_extractor::operator () (attribute_name const & name,record const & rec) const
```

AST · строки 255–258

```
257 Возвращает operator() (name, rec.attribute_values())
```

<a id="sym-1683538"></a>

## boost::value_extractor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 269 · function

```
result_type boost::value_extractor::operator () (attribute_name const & name,record_view const & rec) const
```

AST · строки 269–272

```
271 Возвращает operator() (name, rec.attribute_values())
```

<a id="sym-1683539"></a>

## boost::value_extractor::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 277 · function

```
fallback_policy const & boost::value_extractor::get_fallback_policy() const
```

Границы Ctags · строки 277–280

```
279 Возвращает *static_cast< fallback_policy const* >(this)
```

<a id="sym-1683540"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 300 · function

```
result_of::extract<T,TagT>::type boost::extract(attribute_name const & name,attribute_value_set const & attrs)
```

AST · строки 300–304

```
302 Объявляет — value_extractor< T, fallback_to_none, TagT > extractor;
303 Возвращает extractor(name, attrs)
```

<a id="sym-1683541"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 315 · function

```
result_of::extract<T,TagT>::type boost::extract(attribute_name const & name,record const & rec)
```

AST · строки 315–319

```
317 Объявляет — value_extractor< T, fallback_to_none, TagT > extractor;
318 Возвращает extractor(name, rec)
```

<a id="sym-1683542"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 330 · function

```
result_of::extract<T,TagT>::type boost::extract(attribute_name const & name,record_view const & rec)
```

AST · строки 330–334

```
332 Объявляет — value_extractor< T, fallback_to_none, TagT > extractor;
333 Возвращает extractor(name, rec)
```

<a id="sym-1683543"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 344 · function

```
result_of::extract<T,TagT>::type boost::extract(attribute_value const & value)
```

AST · строки 344–348

```
346 Объявляет — value_extractor< T, fallback_to_none, TagT > extractor;
347 Возвращает extractor(value)
```

<a id="sym-1683544"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 360 · function

```
result_of::extract_or_throw<T,TagT>::type boost::extract_or_throw(attribute_name const & name,attribute_value_set const & attrs)
```

AST · строки 360–364

```
362 Объявляет — value_extractor< T, fallback_to_throw, TagT > extractor;
363 Возвращает aux::unwrap_value_ref(extractor(name, attrs))
```

<a id="sym-1683545"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 376 · function

```
result_of::extract_or_throw<T,TagT>::type boost::extract_or_throw(attribute_name const & name,record const & rec)
```

AST · строки 376–380

```
378 Объявляет — value_extractor< T, fallback_to_throw, TagT > extractor;
379 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683546"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 392 · function

```
result_of::extract_or_throw<T,TagT>::type boost::extract_or_throw(attribute_name const & name,record_view const & rec)
```

AST · строки 392–396

```
394 Объявляет — value_extractor< T, fallback_to_throw, TagT > extractor;
395 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683547"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 407 · function

```
result_of::extract_or_throw<T,TagT>::type boost::extract_or_throw(attribute_value const & value)
```

AST · строки 407–411

```
409 Объявляет — value_extractor< T, fallback_to_throw, TagT > extractor;
410 Возвращает aux::unwrap_value_ref(extractor(value))
```

<a id="sym-1683548"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 427 · function

```
result_of::extract_or_default<T,DefaultT,TagT>::type boost::extract_or_default(attribute_name const & name,attribute_value_set const & attrs,DefaultT const & def_val)
```

AST · строки 427–432

```
429 Операция — typedef typename result_of::extract_or_default< T, DefaultT, TagT >::extracted_type extracted_type;
430 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, TagT > extractor(def_val);
431 Возвращает aux::unwrap_value_ref(extractor(name, attrs))
```

<a id="sym-1683549"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 448 · function

```
result_of::extract_or_default<T,DefaultT,TagT>::type boost::extract_or_default(attribute_name const & name,record const & rec,DefaultT const & def_val)
```

AST · строки 448–453

```
450 Операция — typedef typename result_of::extract_or_default< T, DefaultT, TagT >::extracted_type extracted_type;
451 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, TagT > extractor(def_val);
452 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683550"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 469 · function

```
result_of::extract_or_default<T,DefaultT,TagT>::type boost::extract_or_default(attribute_name const & name,record_view const & rec,DefaultT const & def_val)
```

AST · строки 469–474

```
471 Операция — typedef typename result_of::extract_or_default< T, DefaultT, TagT >::extracted_type extracted_type;
472 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, TagT > extractor(def_val);
473 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683551"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 488 · function

```
result_of::extract_or_default<T,DefaultT,TagT>::type boost::extract_or_default(attribute_value const & value,DefaultT const & def_val)
```

AST · строки 488–493

```
490 Операция — typedef typename result_of::extract_or_default< T, DefaultT, TagT >::extracted_type extracted_type;
491 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, TagT > extractor(def_val);
492 Возвращает aux::unwrap_value_ref(extractor(value))
```

<a id="sym-1683552"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 498 · function

```
result_of::extract<T>::type boost::extract(attribute_name const & name,attribute_value_set const & attrs)
```

AST · строки 498–502

```
500 Объявляет — value_extractor< T, fallback_to_none > extractor;
501 Возвращает extractor(name, attrs)
```

<a id="sym-1683553"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 505 · function

```
result_of::extract<T>::type boost::extract(attribute_name const & name,record const & rec)
```

AST · строки 505–509

```
507 Объявляет — value_extractor< T, fallback_to_none > extractor;
508 Возвращает extractor(name, rec)
```

<a id="sym-1683554"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 512 · function

```
result_of::extract<T>::type boost::extract(attribute_name const & name,record_view const & rec)
```

AST · строки 512–516

```
514 Объявляет — value_extractor< T, fallback_to_none > extractor;
515 Возвращает extractor(name, rec)
```

<a id="sym-1683555"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 519 · function

```
result_of::extract<T>::type boost::extract(attribute_value const & value)
```

AST · строки 519–523

```
521 Объявляет — value_extractor< T, fallback_to_none > extractor;
522 Возвращает extractor(value)
```

<a id="sym-1683556"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 526 · function

```
result_of::extract_or_throw<T>::type boost::extract_or_throw(attribute_name const & name,attribute_value_set const & attrs)
```

AST · строки 526–530

```
528 Объявляет — value_extractor< T, fallback_to_throw > extractor;
529 Возвращает aux::unwrap_value_ref(extractor(name, attrs))
```

<a id="sym-1683557"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 533 · function

```
result_of::extract_or_throw<T>::type boost::extract_or_throw(attribute_name const & name,record const & rec)
```

AST · строки 533–537

```
535 Объявляет — value_extractor< T, fallback_to_throw > extractor;
536 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683558"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 540 · function

```
result_of::extract_or_throw<T>::type boost::extract_or_throw(attribute_name const & name,record_view const & rec)
```

AST · строки 540–544

```
542 Объявляет — value_extractor< T, fallback_to_throw > extractor;
543 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683559"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 547 · function

```
result_of::extract_or_throw<T>::type boost::extract_or_throw(attribute_value const & value)
```

AST · строки 547–551

```
549 Объявляет — value_extractor< T, fallback_to_throw > extractor;
550 Возвращает aux::unwrap_value_ref(extractor(value))
```

<a id="sym-1683560"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 554 · function

```
result_of::extract_or_default<T,DefaultT>::type boost::extract_or_default(attribute_name const & name,attribute_value_set const & attrs,DefaultT const & def_val)
```

AST · строки 554–560

```
557 Операция — typedef typename result_of::extract_or_default< T, DefaultT >::extracted_type extracted_type;
558 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& > > extractor(def_val);
559 Возвращает aux::unwrap_value_ref(extractor(name, attrs))
```

<a id="sym-1683561"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 563 · function

```
result_of::extract_or_default<T,DefaultT>::type boost::extract_or_default(attribute_name const & name,record const & rec,DefaultT const & def_val)
```

AST · строки 563–569

```
566 Операция — typedef typename result_of::extract_or_default< T, DefaultT >::extracted_type extracted_type;
567 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& > > extractor(def_val);
568 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683562"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 572 · function

```
result_of::extract_or_default<T,DefaultT>::type boost::extract_or_default(attribute_name const & name,record_view const & rec,DefaultT const & def_val)
```

AST · строки 572–578

```
575 Операция — typedef typename result_of::extract_or_default< T, DefaultT >::extracted_type extracted_type;
576 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& > > extractor(def_val);
577 Возвращает aux::unwrap_value_ref(extractor(name, rec))
```

<a id="sym-1683563"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 581 · function

```
result_of::extract_or_default<T,DefaultT>::type boost::extract_or_default(attribute_value const & value,DefaultT const & def_val)
```

AST · строки 581–586

```
583 Операция — typedef typename result_of::extract_or_default< T, DefaultT >::extracted_type extracted_type;
584 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& > > extractor(def_val);
585 Возвращает aux::unwrap_value_ref(extractor(value))
```

<a id="sym-1683564"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 600 · function

```
result_of::extract<typename DescriptorT::value_type,DescriptorT>::type boost::extract(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,attribute_value_set const & attrs)
```

AST · строки 600–604

```
602 Объявляет — value_extractor< typename DescriptorT::value_type, fallback_to_none, DescriptorT > extractor;
603 Возвращает extractor(keyword.get_name(), attrs)
```

<a id="sym-1683565"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 616 · function

```
result_of::extract<typename DescriptorT::value_type,DescriptorT>::type boost::extract(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record const & rec)
```

AST · строки 616–620

```
618 Объявляет — value_extractor< typename DescriptorT::value_type, fallback_to_none, DescriptorT > extractor;
619 Возвращает extractor(keyword.get_name(), rec)
```

<a id="sym-1683566"></a>

## boost::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 632 · function

```
result_of::extract<typename DescriptorT::value_type,DescriptorT>::type boost::extract(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record_view const & rec)
```

AST · строки 632–636

```
634 Объявляет — value_extractor< typename DescriptorT::value_type, fallback_to_none, DescriptorT > extractor;
635 Возвращает extractor(keyword.get_name(), rec)
```

<a id="sym-1683567"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 649 · function

```
result_of::extract_or_throw<typename DescriptorT::value_type,DescriptorT>::type boost::extract_or_throw(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,attribute_value_set const & attrs)
```

AST · строки 649–653

```
651 Объявляет — value_extractor< typename DescriptorT::value_type, fallback_to_throw, DescriptorT > extractor;
652 Возвращает aux::unwrap_value_ref(extractor(keyword.get_name(), attrs))
```

<a id="sym-1683568"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 666 · function

```
result_of::extract_or_throw<typename DescriptorT::value_type,DescriptorT>::type boost::extract_or_throw(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record const & rec)
```

AST · строки 666–670

```
668 Объявляет — value_extractor< typename DescriptorT::value_type, fallback_to_throw, DescriptorT > extractor;
669 Возвращает aux::unwrap_value_ref(extractor(keyword.get_name(), rec))
```

<a id="sym-1683569"></a>

## boost::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 683 · function

```
result_of::extract_or_throw<typename DescriptorT::value_type,DescriptorT>::type boost::extract_or_throw(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record_view const & rec)
```

AST · строки 683–687

```
685 Объявляет — value_extractor< typename DescriptorT::value_type, fallback_to_throw, DescriptorT > extractor;
686 Возвращает aux::unwrap_value_ref(extractor(keyword.get_name(), rec))
```

<a id="sym-1683570"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 703 · function

```
result_of::extract_or_default<typename DescriptorT::value_type,DefaultT,DescriptorT>::type boost::extract_or_default(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,attribute_value_set const & attrs,DefaultT const & def_val)
```

AST · строки 703–708

```
705 Операция — typedef typename result_of::extract_or_default< typename DescriptorT::value_type, DefaultT, DescriptorT >::extracted_type extracted_type;
706 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, DescriptorT > extractor(def_val);
707 Возвращает aux::unwrap_value_ref(extractor(keyword.get_name(), attrs))
```

<a id="sym-1683571"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 724 · function

```
result_of::extract_or_default<typename DescriptorT::value_type,DefaultT,DescriptorT>::type boost::extract_or_default(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record const & rec,DefaultT const & def_val)
```

AST · строки 724–729

```
726 Операция — typedef typename result_of::extract_or_default< typename DescriptorT::value_type, DefaultT, DescriptorT >::extracted_type extracted_type;
727 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, DescriptorT > extractor(def_val);
728 Возвращает aux::unwrap_value_ref(extractor(keyword.get_name(), rec))
```

<a id="sym-1683572"></a>

## boost::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 745 · function

```
result_of::extract_or_default<typename DescriptorT::value_type,DefaultT,DescriptorT>::type boost::extract_or_default(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record_view const & rec,DefaultT const & def_val)
```

AST · строки 745–750

```
747 Операция — typedef typename result_of::extract_or_default< typename DescriptorT::value_type, DefaultT, DescriptorT >::extracted_type extracted_type;
748 Объявляет — value_extractor< extracted_type, fallback_to_default< DefaultT const& >, DescriptorT > extractor(def_val);
749 Возвращает aux::unwrap_value_ref(extractor(keyword.get_name(), rec))
```

<a id="sym-1683573"></a>

## boost::attribute_value::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 755 · function

```
result_of::extract<T,TagT>::type boost::attribute_value::extract() const
```

AST · строки 755–758

```
757 Возвращает boost::log::extract< T, TagT >(*this)
```

<a id="sym-1683574"></a>

## boost::attribute_value::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 761 · function

```
result_of::extract_or_throw<T,TagT>::type boost::attribute_value::extract_or_throw() const
```

AST · строки 761–764

```
763 Возвращает boost::log::extract_or_throw< T, TagT >(*this)
```

<a id="sym-1683575"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 767 · function

```
result_of::extract_or_default<T,T,TagT>::type boost::attribute_value::extract_or_default(T const & def_value) const
```

AST · строки 767–770

```
769 Возвращает boost::log::extract_or_default< T, TagT >(*this, def_value)
```

<a id="sym-1683576"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 773 · function

```
result_of::extract_or_default<T,DefaultT,TagT>::type boost::attribute_value::extract_or_default(DefaultT const & def_value) const
```

AST · строки 773–776

```
775 Возвращает boost::log::extract_or_default< T, TagT >(*this, def_value)
```

<a id="sym-1683577"></a>

## boost::attribute_value::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 781 · function

```
result_of::extract<T>::type boost::attribute_value::extract() const
```

AST · строки 781–784

```
783 Возвращает boost::log::extract< T >(*this)
```

<a id="sym-1683578"></a>

## boost::attribute_value::extract_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 787 · function

```
result_of::extract_or_throw<T>::type boost::attribute_value::extract_or_throw() const
```

AST · строки 787–790

```
789 Возвращает boost::log::extract_or_throw< T >(*this)
```

<a id="sym-1683579"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 793 · function

```
result_of::extract_or_default<T,T>::type boost::attribute_value::extract_or_default(T const & def_value) const
```

AST · строки 793–796

```
795 Возвращает boost::log::extract_or_default< T >(*this, def_value)
```

<a id="sym-1683580"></a>

## boost::attribute_value::extract_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_extraction.hpp, строка 799 · function

```
result_of::extract_or_default<T,DefaultT>::type boost::attribute_value::extract_or_default(DefaultT const & def_value) const
```

AST · строки 799–802

```
801 Возвращает boost::log::extract_or_default< T >(*this, def_value)
```

<a id="sym-1683581"></a>

## boost::visitation_result::visitation_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 67 · function

```
BOOST_CONSTEXPR boost::visitation_result::visitation_result(error_code code=ok)
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1683582"></a>

## boost::visitation_result::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 85 · function

```
error_code boost::visitation_result::code() const
```

Границы Ctags · строки 85–85

```
85 Возвращает m_code
```

<a id="sym-1683583"></a>

## boost::value_visitor_invoker::value_visitor_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 118 · function

```
boost::value_visitor_invoker::value_visitor_invoker()
```

AST · строки 118–125

```
123 Инициализирует — : fallback_policy(static_cast< fallback_policy const& >(that))
124 Пустое тело функции.
```

<a id="sym-1683584"></a>

## boost::value_visitor_invoker::value_visitor_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 133 · function

```
boost::value_visitor_invoker::value_visitor_invoker(U const & arg)
```

AST · строки 133–133

```
133 Инициализирует — : fallback_policy(arg)
133 Пустое тело функции.
```

<a id="sym-1683585"></a>

## boost::value_visitor_invoker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 144 · function

```
result_type boost::value_visitor_invoker::operator () (attribute_value const & attr,VisitorT visitor) const
```

AST · строки 144–165

```
146 Если (!!attr)
148   Объявляет — static_type_dispatcher< value_type > disp(visitor);
149   Если (attr.dispatch(disp) || fallback_policy::apply_default(visitor))
151     Возвращает visitation_result::ok
153   Иначе
155     Вызывает fallback_policy::on_invalid_type(attr.get_type())
156     Возвращает visitation_result::value_has_invalid_type
160 Если (fallback_policy::apply_default(visitor))
161   Возвращает visitation_result::ok
163 Вызывает fallback_policy::on_missing_value()
164 Возвращает visitation_result::value_not_found
```

<a id="sym-1683586"></a>

## boost::value_visitor_invoker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 178 · function

```
result_type boost::value_visitor_invoker::operator () (attribute_name const & name,attribute_value_set const & attrs,VisitorT visitor) const
```

AST · строки 178–194

```
180 Защищённый блок — try
182   Объявляет — attribute_value_set::const_iterator it = attrs.find(name);
183   Если (it != attrs.end())
184     Возвращает operator() (it->second, visitor)
185   Иначе
186     Возвращает operator() (attribute_value(), visitor)
188   Обработчик исключения — catch (exception& e)
191     Вызывает boost::log::aux::attach_attribute_name_info(e, name)
192     Выбрасывает исключение — throw;
```

<a id="sym-1683587"></a>

## boost::value_visitor_invoker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 207 · function

```
result_type boost::value_visitor_invoker::operator () (attribute_name const & name,record const & rec,VisitorT visitor) const
```

AST · строки 207–210

```
209 Возвращает operator() (name, rec.attribute_values(), visitor)
```

<a id="sym-1683588"></a>

## boost::value_visitor_invoker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 223 · function

```
result_type boost::value_visitor_invoker::operator () (attribute_name const & name,record_view const & rec,VisitorT visitor) const
```

AST · строки 223–226

```
225 Возвращает operator() (name, rec.attribute_values(), visitor)
```

<a id="sym-1683589"></a>

## boost::value_visitor_invoker::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 231 · function

```
fallback_policy const & boost::value_visitor_invoker::get_fallback_policy() const
```

Границы Ctags · строки 231–234

```
233 Возвращает *static_cast< fallback_policy const* >(this)
```

<a id="sym-1683590"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 248 · function

```
visitation_result boost::visit(attribute_name const & name,attribute_value_set const & attrs,VisitorT visitor)
```

AST · строки 248–252

```
250 Объявляет — value_visitor_invoker< T > invoker;
251 Возвращает invoker(name, attrs, visitor)
```

<a id="sym-1683591"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 265 · function

```
visitation_result boost::visit(attribute_name const & name,record const & rec,VisitorT visitor)
```

AST · строки 265–269

```
267 Объявляет — value_visitor_invoker< T > invoker;
268 Возвращает invoker(name, rec, visitor)
```

<a id="sym-1683592"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 282 · function

```
visitation_result boost::visit(attribute_name const & name,record_view const & rec,VisitorT visitor)
```

AST · строки 282–286

```
284 Объявляет — value_visitor_invoker< T > invoker;
285 Возвращает invoker(name, rec, visitor)
```

<a id="sym-1683593"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 298 · function

```
visitation_result boost::visit(attribute_value const & value,VisitorT visitor)
```

AST · строки 298–302

```
300 Объявляет — value_visitor_invoker< T > invoker;
301 Возвращает invoker(value, visitor)
```

<a id="sym-1683594"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 315 · function

```
visitation_result boost::visit(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,attribute_value_set const & attrs,VisitorT visitor)
```

AST · строки 315–319

```
317 Объявляет — value_visitor_invoker< typename DescriptorT::value_type > invoker;
318 Возвращает invoker(keyword.get_name(), attrs, visitor)
```

<a id="sym-1683595"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 332 · function

```
visitation_result boost::visit(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record const & rec,VisitorT visitor)
```

AST · строки 332–336

```
334 Объявляет — value_visitor_invoker< typename DescriptorT::value_type > invoker;
335 Возвращает invoker(keyword.get_name(), rec, visitor)
```

<a id="sym-1683596"></a>

## boost::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 349 · function

```
visitation_result boost::visit(expressions::attribute_keyword<DescriptorT,ActorT> const & keyword,record_view const & rec,VisitorT visitor)
```

AST · строки 349–353

```
351 Объявляет — value_visitor_invoker< typename DescriptorT::value_type > invoker;
352 Возвращает invoker(keyword.get_name(), rec, visitor)
```

<a id="sym-1683597"></a>

## boost::attribute_value::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/attributes/value_visitation.hpp, строка 359 · function

```
visitation_result boost::attribute_value::visit(VisitorT visitor) const
```

AST · строки 359–362

```
361 Возвращает boost::log::visit< T >(*this, visitor)
```

<a id="sym-1683598"></a>

## boost::core::core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 78 · prototype

```
boost::core::core()
```

Комментарий исходника

```
! \cond
```

<a id="sym-1683599"></a>

## boost::core::~core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 85 · prototype

```
boost::core::~core()
```

Комментарий исходника

```
!
Destructor. Destroys the core, releases any sinks and attributes that were registered.
```

<a id="sym-1683600"></a>

## boost::core::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 90 · prototype

```
BOOST_LOG_API core_ptr boost::core::get()
```

Комментарий исходника

```
!
\return The method returns a pointer to the logging core singleton instance.
```

<a id="sym-1683601"></a>

## boost::core::set_logging_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 108 · prototype

```
BOOST_LOG_API bool boost::core::set_logging_enabled(bool enabled=true)
```

Комментарий исходника

```
!
The method enables or disables logging.

Setting this status to \c false allows you to completely wipe out any logging activity, including
filtering and generation of attribute values. It is useful if you want to completely disable logging
in a running application. The state of logging does not alter any other properties of the logging
library, such as filters or sinks, so you can enable logging with the very same settings that you had
when the logging was disabled.
This feature may also be useful if you want to perform major changes to logging configuration and
don't want your application to block on opening or pushing a log record.

By default logging is enabled.

\param enabled The actual flag of logging activity.
\return The previous value of enabled/disabled logging flag
```

<a id="sym-1683602"></a>

## boost::core::get_logging_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 112 · prototype

```
BOOST_LOG_API bool boost::core::get_logging_enabled() const
```

Комментарий исходника

```
!
The method allows to detect if logging is enabled. See the comment for \c set_logging_enabled.
```

<a id="sym-1683603"></a>

## boost::core::set_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 119 · prototype

```
BOOST_LOG_API void boost::core::set_filter(filter const & filter)
```

Комментарий исходника

```
!
The method sets the global logging filter. The filter is applied to every log record that is processed.

\param filter The filter function object to be installed.
```

<a id="sym-1683604"></a>

## boost::core::reset_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 123 · prototype

```
BOOST_LOG_API void boost::core::reset_filter()
```

Комментарий исходника

```
!
The method removes the global logging filter. All log records are passed to sinks without global filtering applied.
```

<a id="sym-1683605"></a>

## boost::core::add_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 131 · prototype

```
BOOST_LOG_API void boost::core::add_sink(shared_ptr<sinks::sink> const & s)
```

Комментарий исходника

```
!
The method adds a new sink. The sink is included into logging process immediately after being added and until being removed.
No sink can be added more than once at the same time. If the sink is already registered, the call is ignored.

\param s The sink to be registered.
```

<a id="sym-1683606"></a>

## boost::core::remove_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 138 · prototype

```
BOOST_LOG_API void boost::core::remove_sink(shared_ptr<sinks::sink> const & s)
```

Комментарий исходника

```
!
The method removes the sink from the output. The sink will not receive any log records after removal.
The call has no effect if the sink is not registered.

\param s The sink to be unregistered.
```

<a id="sym-1683607"></a>

## boost::core::remove_all_sinks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 142 · prototype

```
BOOST_LOG_API void boost::core::remove_all_sinks()
```

Комментарий исходника

```
!
The method removes all registered sinks from the output. The sinks will not receive any log records after removal.
```

<a id="sym-1683608"></a>

## boost::core::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 150 · prototype

```
BOOST_LOG_API void boost::core::flush()
```

Комментарий исходника

```
!
The method performs flush on all registered sinks.

\note This method may take long time to complete as it may block until all sinks manage to process all buffered log records.
      The call will also block all logging attempts until the operation completes.
```

<a id="sym-1683609"></a>

## boost::core::add_global_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 161 · prototype

```
BOOST_LOG_API std::pair<attribute_set::iterator,bool> boost::core::add_global_attribute(attribute_name const & name,attribute const & attr)
```

Комментарий исходника

```
!
The method adds an attribute to the global attribute set. The attribute will be implicitly added to every log record.

\param name The attribute name.
\param attr The attribute factory.
\return A pair of values. If the second member is \c true, then the attribute is added and the first member points to the
        attribute. Otherwise the attribute was not added and the first member points to the attribute that prevents
        addition.
```

<a id="sym-1683610"></a>

## boost::core::remove_global_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 170 · prototype

```
BOOST_LOG_API void boost::core::remove_global_attribute(attribute_set::iterator it)
```

Комментарий исходника

```
!
The method removes an attribute from the global attribute set.

\pre The attribute was added with the \c add_global_attribute call.
\post The attribute is no longer registered as a global attribute. The iterator is invalidated after removal.

\param it Iterator to the previously added attribute.
```

<a id="sym-1683611"></a>

## boost::core::get_global_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 175 · prototype

```
BOOST_LOG_API attribute_set boost::core::get_global_attributes() const
```

Комментарий исходника

```
!
The method returns a copy of the complete set of currently registered global attributes.
```

<a id="sym-1683612"></a>

## boost::core::set_global_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 184 · prototype

```
BOOST_LOG_API void boost::core::set_global_attributes(attribute_set const & attrs)
```

Комментарий исходника

```
!
The method replaces the complete set of currently registered global attributes with the provided set.

\note The method invalidates all iterators and references that may have been returned
      from the \c add_global_attribute method.

\param attrs The set of attributes to be installed.
```

<a id="sym-1683613"></a>

## boost::core::add_thread_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 199 · prototype

```
BOOST_LOG_API std::pair<attribute_set::iterator,bool> boost::core::add_thread_attribute(attribute_name const & name,attribute const & attr)
```

Комментарий исходника

```
!
The method adds an attribute to the thread-specific attribute set. The attribute will be implicitly added to
every log record made in the current thread.

\note In single-threaded build the effect is the same as adding the attribute globally. This, however, does
      not imply that iterators to thread-specific and global attributes are interchangeable.

\param name The attribute name.
\param attr The attribute factory.
\return A pair of values. If the second member is \c true, then the attribute is added and the first member points to the
        attribute. Otherwise the attribute was not added and the first member points to the attribute that prevents
        addition.
```

<a id="sym-1683614"></a>

## boost::core::remove_thread_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 208 · prototype

```
BOOST_LOG_API void boost::core::remove_thread_attribute(attribute_set::iterator it)
```

Комментарий исходника

```
!
The method removes an attribute from the thread-specific attribute set.

\pre The attribute was added with the \c add_thread_attribute call.
\post The attribute is no longer registered as a thread-specific attribute. The iterator is invalidated after removal.

\param it Iterator to the previously added attribute.
```

<a id="sym-1683615"></a>

## boost::core::get_thread_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 213 · prototype

```
BOOST_LOG_API attribute_set boost::core::get_thread_attributes() const
```

Комментарий исходника

```
!
The method returns a copy of the complete set of currently registered thread-specific attributes.
```

<a id="sym-1683616"></a>

## boost::core::set_thread_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 222 · prototype

```
BOOST_LOG_API void boost::core::set_thread_attributes(attribute_set const & attrs)
```

Комментарий исходника

```
!
The method replaces the complete set of currently registered thread-specific attributes with the provided set.

\note The method invalidates all iterators and references that may have been returned
      from the \c add_thread_attribute method.

\param attrs The set of attributes to be installed.
```

<a id="sym-1683617"></a>

## boost::core::set_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 238 · prototype

```
BOOST_LOG_API void boost::core::set_exception_handler(exception_handler_type const & handler)
```

Комментарий исходника

```
!
The method sets exception handler function. The function will be called with no arguments
in case if an exception occurs during either \c open_record or \c push_record method
execution. Since exception handler is called from a \c catch statement, the exception
can be rethrown in order to determine its type.

By default no handler is installed, thus any exception is propagated as usual.

\sa See also: <tt>utility/exception_handler.hpp</tt>
\param handler Exception handling function

\note The exception handler can be invoked in several threads concurrently.
      Thread interruptions are not affected by exception handlers.
```

<a id="sym-1683618"></a>

## boost::core::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 256 · prototype

```
BOOST_LOG_API record boost::core::open_record(attribute_set const & source_attributes)
```

Комментарий исходника

```
!
The method attempts to open a new record to be written. While attempting to open a log record all filtering is applied.
A successfully opened record can be pushed further to sinks by calling the \c push_record method or simply destroyed by
destroying the returned object.

More than one open records are allowed, such records exist independently. All attribute values are acquired during opening
the record and do not interact between records.

The returned records can be copied, however, they must not be passed between different threads.

\param source_attributes The set of source-specific attributes to be attached to the record to be opened.
\return A valid log record if the record is opened, an invalid record object if not (e.g. because it didn't pass filtering).

\b Throws: If an exception handler is installed, only throws if the handler throws. Otherwise may
           throw if one of the sinks throws, or some system resource limitation is reached.
```

<a id="sym-1683619"></a>

## boost::core::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 273 · prototype

```
BOOST_LOG_API record boost::core::open_record(attribute_value_set const & source_attributes)
```

Комментарий исходника

```
!
The method attempts to open a new record to be written. While attempting to open a log record all filtering is applied.
A successfully opened record can be pushed further to sinks by calling the \c push_record method or simply destroyed by
destroying the returned object.

More than one open records are allowed, such records exist independently. All attribute values are acquired during opening
the record and do not interact between records.

The returned records can be copied, however, they must not be passed between different threads.

\param source_attributes The set of source-specific attribute values to be attached to the record to be opened.
\return A valid log record if the record is opened, an invalid record object if not (e.g. because it didn't pass filtering).

\b Throws: If an exception handler is installed, only throws if the handler throws. Otherwise may
           throw if one of the sinks throws, or some system resource limitation is reached.
```

<a id="sym-1683620"></a>

## boost::core::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 291 · function

```
BOOST_FORCEINLINE record boost::core::open_record(BOOST_RV_REF (attribute_value_set)source_attributes)
```

AST · строки 291–294

```
293 Возвращает open_record_move(static_cast< attribute_value_set& >(source_attributes))
```

<a id="sym-1683621"></a>

## boost::core::push_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 306 · function

```
BOOST_FORCEINLINE void boost::core::push_record(BOOST_RV_REF (record)rec)
```

AST · строки 306–309

```
308 Вызывает push_record_move(static_cast< record& >(rec))
```

<a id="sym-1683622"></a>

## boost::core::open_record_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 317 · prototype

```
BOOST_LOG_API record boost::core::open_record_move(attribute_value_set & source_attributes)
```

Комментарий исходника

```
! Opens log record. This function is mostly needed to maintain ABI stable between C++03 and C++11.
```

<a id="sym-1683623"></a>

## boost::core::push_record_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/core.hpp, строка 319 · prototype

```
BOOST_LOG_API void boost::core::push_record_move(record & rec)
```

Комментарий исходника

```
! The method pushes the record to sinks.
```

<a id="sym-1683624"></a>

## boost::record::record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 60 · function

```
BOOST_CONSTEXPR boost::record::record(public_data * impl)
```

Границы Ctags · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1683625"></a>

## boost::record::record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 70 · function

```
BOOST_CONSTEXPR boost::record::record()
```

Границы Ctags · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1683626"></a>

## boost::record::record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 75 · function

```
boost::record::record(BOOST_RV_REF (record)that)
```

Выполняет присваивание that.m_impl из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 75–78

```
77 Записывает в that.m_impl значение NULL
```

<a id="sym-1683627"></a>

## boost::record::~record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 83 · function

```
boost::record::~record()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает reset()
```

<a id="sym-1683628"></a>

## boost::record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 91 · function

```
record & boost::record::operator =(BOOST_RV_REF (record)that)
```

Границы Ctags · строки 91–95

```
93 Вызывает swap(static_cast< record& >(that))
94 Возвращает *this
```

<a id="sym-1683629"></a>

## boost::record::attribute_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 102 · function

```
attribute_value_set & boost::record::attribute_values()
```

Границы Ctags · строки 102–105

```
104 Возвращает m_impl->m_attribute_values
```

<a id="sym-1683630"></a>

## boost::record::attribute_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 112 · function

```
attribute_value_set const & boost::record::attribute_values() const
```

Границы Ctags · строки 112–115

```
114 Возвращает m_impl->m_attribute_values
```

<a id="sym-1683631"></a>

## boost::record::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 140 · function

```
void boost::record::swap(record & that)
```

AST · строки 140–145

```
142 Объявляет — public_data* p = m_impl;
143 Записывает в m_impl значение that.m_impl
144 Записывает в that.m_impl значение p
```

<a id="sym-1683632"></a>

## boost::record::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 153 · function

```
void boost::record::reset()
```

Границы Ctags · строки 153–160

```
155 Если (m_impl)
157   Вызывает public_data::destroy(m_impl)
158   Записывает в m_impl значение NULL
```

<a id="sym-1683633"></a>

## boost::record::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 168 · function

```
attribute_value_set::mapped_type boost::record::operator [] (attribute_value_set::key_type name) const
```

Возвращает результат индексирования m_impl->m_attribute_values значением name. Проверка допустимости индекса внутри оператора [] зависит от типа m_impl->m_attribute_values.

AST · строки 168–171

```
170 Возвращает m_impl->m_attribute_values[name]
```

<a id="sym-1683634"></a>

## boost::record::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 181 · function

```
result_of::extract<typename expressions::attribute_keyword<DescriptorT,ActorT>::value_type,DescriptorT>::type boost::record::operator [] (expressions::attribute_keyword<DescriptorT,ActorT> const & keyword) const
```

Возвращает результат индексирования m_impl->m_attribute_values значением keyword. Проверка допустимости индекса внутри оператора [] зависит от типа m_impl->m_attribute_values.

AST · строки 181–184

```
183 Возвращает m_impl->m_attribute_values[keyword]
```

<a id="sym-1683635"></a>

## boost::record::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 194 · prototype

```
BOOST_LOG_API record_view boost::record::lock()
```

Комментарий исходника

```
!
The function ensures that the log record does not depend on any thread-specific data. Then the record contents
are used to construct a \c record_view which is returned from the function. The record is no longer valid after the call.

\pre <tt>!!*this</tt>
\post <tt>!*this</tt>
\returns The record view that contains all attribute values from the original record.
```

<a id="sym-1683636"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record.hpp, строка 200 · function

```
void boost::swap(record & left,record & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает left.swap(right)
```

<a id="sym-1683637"></a>

## boost::record_view::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 72 · function

```
void boost::record_view::intrusive_ptr_add_ref(const public_data * p)
```

Передаёт управление p->m_ref_counter.opaque_add с аргументами 1u, boost::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 72–75

```
74 Вызывает p->m_ref_counter.opaque_add(1u, boost::memory_order_relaxed)
```

<a id="sym-1683638"></a>

## boost::record_view::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 76 · function

```
void boost::record_view::intrusive_ptr_release(const public_data * p)
```

Границы Ctags · строки 76–80

```
78 Если (!p->m_ref_counter.sub_and_test(1u, boost::memory_order_acq_rel))
79   Вызывает public_data::destroy(p)
```

<a id="sym-1683639"></a>

## boost::record_view::public_data::public_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 93 · function

```
boost::record_view::public_data::public_data(BOOST_RV_REF (attribute_value_set)values)
```

AST · строки 93–97

```
93 Инициализирует — : m_ref_counter(1u), m_attribute_values(boost::move(values))
96 Пустое тело функции.
```

<a id="sym-1683640"></a>

## boost::record_view::public_data::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 100 · prototype

```
BOOST_LOG_API void boost::record_view::public_data::destroy(const public_data * p)
```

Комментарий исходника

```
! Destructor
```

<a id="sym-1683641"></a>

## boost::record_view::public_data::~public_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 103 · function

```
boost::record_view::public_data::~public_data()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1683642"></a>

## boost::record_view::record_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 115 · function

```
boost::record_view::record_view(public_data * impl)
```

AST · строки 115–115

```
115 Инициализирует — : m_impl(impl, false)
115 Пустое тело функции.
```

<a id="sym-1683643"></a>

## boost::record_view::record_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 125 · prototype

```
BOOST_CONSTEXPR boost::record_view::record_view()
```

Комментарий исходника

```
!
Default constructor. Creates an empty record view that is equivalent to the invalid record handle.

\post <tt>!*this == true</tt>
```

<a id="sym-1683644"></a>

## boost::record_view::record_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 135 · function

```
boost::record_view::record_view(record_view const & that)
```

AST · строки 135–135

```
135 Инициализирует — : m_impl(that.m_impl)
135 Пустое тело функции.
```

<a id="sym-1683645"></a>

## boost::record_view::record_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 140 · function

```
boost::record_view::record_view(BOOST_RV_REF (record_view)that)
```

Передаёт управление m_impl.swap с аргументами that.m_impl. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 140–143

```
142 Вызывает m_impl.swap(that.m_impl)
```

<a id="sym-1683646"></a>

## boost::record_view::~record_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 148 · function

```
boost::record_view::~record_view()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1683647"></a>

## boost::record_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 153 · function

```
record_view & boost::record_view::operator =(BOOST_COPY_ASSIGN_REF (record_view)that)
```

Границы Ctags · строки 153–157

```
155 Записывает в m_impl значение that.m_impl
156 Возвращает *this
```

<a id="sym-1683648"></a>

## boost::record_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 162 · function

```
record_view & boost::record_view::operator =(BOOST_RV_REF (record_view)that)
```

Границы Ctags · строки 162–166

```
164 Вызывает m_impl.swap(that.m_impl)
165 Возвращает *this
```

<a id="sym-1683649"></a>

## boost::record_view::attribute_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 173 · function

```
attribute_value_set const & boost::record_view::attribute_values() const
```

Границы Ctags · строки 173–176

```
175 Возвращает m_impl->m_attribute_values
```

<a id="sym-1683650"></a>

## boost::record_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 185 · function

```
bool boost::record_view::operator ==(record_view const & that) const
```

Результат определяет оператор == для левого операнда m_impl и правого операнда that.m_impl.

AST · строки 185–188

```
187 Возвращает m_impl == that.m_impl
```

<a id="sym-1683651"></a>

## boost::record_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 196 · function

```
bool boost::record_view::operator !=(record_view const & that) const
```

AST · строки 196–199

```
198 Возвращает !operator== (that)
```

<a id="sym-1683652"></a>

## boost::record_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 224 · function

```
void boost::record_view::swap(record_view & that)
```

Передаёт управление m_impl.swap с аргументами that.m_impl. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает m_impl.swap(that.m_impl)
```

<a id="sym-1683653"></a>

## boost::record_view::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 235 · function

```
void boost::record_view::reset()
```

Передаёт управление m_impl.reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 235–238

```
237 Вызывает m_impl.reset()
```

<a id="sym-1683654"></a>

## boost::record_view::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 246 · function

```
attribute_value_set::mapped_type boost::record_view::operator [] (attribute_value_set::key_type name) const
```

Возвращает результат индексирования m_impl->m_attribute_values значением name. Проверка допустимости индекса внутри оператора [] зависит от типа m_impl->m_attribute_values.

AST · строки 246–249

```
248 Возвращает m_impl->m_attribute_values[name]
```

<a id="sym-1683655"></a>

## boost::record_view::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 259 · function

```
result_of::extract<typename expressions::attribute_keyword<DescriptorT,ActorT>::value_type,DescriptorT>::type boost::record_view::operator [] (expressions::attribute_keyword<DescriptorT,ActorT> const & keyword) const
```

Возвращает результат индексирования m_impl->m_attribute_values значением keyword. Проверка допустимости индекса внутри оператора [] зависит от типа m_impl->m_attribute_values.

AST · строки 259–262

```
261 Возвращает m_impl->m_attribute_values[keyword]
```

<a id="sym-1683656"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/core/record_view.hpp, строка 268 · function

```
void boost::swap(record_view & left,record_view & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает left.swap(right)
```

<a id="sym-1683657"></a>

## _ReadWriteBarrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 47 · prototype

```
void _ReadWriteBarrier(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683658"></a>

## boost::aux::adaptive_mutex::adaptive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 78 · function

```
boost::aux::adaptive_mutex::adaptive_mutex()
```

AST · строки 78–78

```
78 Инициализирует — : m_State(0)
78 Пустое тело функции.
```

<a id="sym-1683659"></a>

## boost::aux::adaptive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 80 · function

```
bool boost::aux::adaptive_mutex::try_lock()
```

AST · строки 80–83

```
82 Возвращает (BOOST_INTERLOCKED_COMPARE_EXCHANGE(&m_State, 1L, 0L) == 0L)
```

<a id="sym-1683660"></a>

## boost::aux::adaptive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 85 · function

```
void boost::aux::adaptive_mutex::lock()
```

AST · строки 85–111

```
87 Ветка препроцессора — #if defined(BOOST_LOG_AUX_PAUSE)
88   Объявляет — unsigned int pause_count = initial_pause;
90 Цикл с условием — while (!try_lock())
92   Ветка препроцессора — #if defined(BOOST_LOG_AUX_PAUSE)
93     Если (pause_count < max_pause)
95       Цикл — for (unsigned int i = 0; i < pause_count; ++i)
97         Операция — BOOST_LOG_AUX_PAUSE
99       Обновляет pause_count операцией += с pause_count
101     Иначе
104       Записывает в pause_count значение initial_pause
105       Вызывает boost::winapi::SwitchToThread()
107     Ветка препроцессора — #else
108       Вызывает boost::winapi::SwitchToThread()
```

<a id="sym-1683661"></a>

## boost::aux::adaptive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 113 · function

```
void boost::aux::adaptive_mutex::unlock()
```

AST · строки 113–122

```
115 Ветка препроцессора — #if (defined(_M_IX86) || defined(_M_AMD64)) && defined(BOOST_LOG_COMPILER_BARRIER)
116   Операция — BOOST_LOG_COMPILER_BARRIER
117   Записывает в m_State значение 0L
118   Операция — BOOST_LOG_COMPILER_BARRIER
119   Ветка препроцессора — #else
120     Вызывает BOOST_INTERLOCKED_EXCHANGE(&m_State, 0L)
```

<a id="sym-1683662"></a>

## boost::aux::adaptive_mutex::adaptive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 166 · function

```
boost::aux::adaptive_mutex::adaptive_mutex()
```

AST · строки 166–180

```
168 Ветка препроцессора — #if defined(BOOST_LOG_ADAPTIVE_MUTEX_USE_PTHREAD_MUTEX_ADAPTIVE_NP)
169   Объявляет — pthread_mutexattr_t attrs;
170   Вызывает pthread_mutexattr_init(&attrs)
171   Вызывает pthread_mutexattr_settype(&attrs, PTHREAD_MUTEX_ADAPTIVE_NP)
173   Объявляет — const int err = pthread_mutex_init(&m_State, &attrs);
174   Вызывает pthread_mutexattr_destroy(&attrs)
175   Ветка препроцессора — #else
176     Объявляет — const int err = pthread_mutex_init(&m_State, NULL);
178 Если (BOOST_UNLIKELY(err != 0))
179   Вызывает throw_system_error(err, "Failed to initialize an adaptive mutex", "adaptive_mutex::adaptive_mutex()", __FILE__, __LINE__)
```

<a id="sym-1683663"></a>

## boost::aux::adaptive_mutex::~adaptive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 182 · function

```
boost::aux::adaptive_mutex::~adaptive_mutex()
```

AST · строки 182–185

```
184 Вызывает BOOST_VERIFY(pthread_mutex_destroy(&m_State) == 0)
```

<a id="sym-1683664"></a>

## boost::aux::adaptive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 187 · function

```
bool boost::aux::adaptive_mutex::try_lock()
```

AST · строки 187–195

```
189 Объявляет — const int err = pthread_mutex_trylock(&m_State);
190 Если (err == 0)
191   Возвращает true
192 Если (BOOST_UNLIKELY(err != EBUSY))
193   Вызывает throw_system_error(err, "Failed to lock an adaptive mutex", "adaptive_mutex::try_lock()", __FILE__, __LINE__)
194 Возвращает false
```

<a id="sym-1683665"></a>

## boost::aux::adaptive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 197 · function

```
void boost::aux::adaptive_mutex::lock()
```

AST · строки 197–202

```
199 Объявляет — const int err = pthread_mutex_lock(&m_State);
200 Если (BOOST_UNLIKELY(err != 0))
201   Вызывает throw_system_error(err, "Failed to lock an adaptive mutex", "adaptive_mutex::lock()", __FILE__, __LINE__)
```

<a id="sym-1683666"></a>

## boost::aux::adaptive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 204 · function

```
void boost::aux::adaptive_mutex::unlock()
```

AST · строки 204–207

```
206 Вызывает BOOST_VERIFY(pthread_mutex_unlock(&m_State) == 0)
```

<a id="sym-1683667"></a>

## boost::aux::adaptive_mutex::throw_system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/adaptive_mutex.hpp, строка 214 · function

```
BOOST_NOINLINE BOOST_LOG_NORETURN void boost::aux::adaptive_mutex::throw_system_error(int err,const char * descr,const char * func,const char * file,int line)
```

AST · строки 214–217

```
216 Вызывает boost::throw_exception(std::system_error(std::error_code(err, std::system_category()), descr), boost::source_location(file, line, func))
```

<a id="sym-1683668"></a>

## boost::aux::basic_ostringstreambuf::storage_state::storage_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 78 · function

```
BOOST_CONSTEXPR boost::aux::basic_ostringstreambuf::storage_state::storage_state()
```

Границы Ctags · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1683669"></a>

## boost::aux::basic_ostringstreambuf::basic_ostringstreambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 91 · function

```
boost::aux::basic_ostringstreambuf::basic_ostringstreambuf()
```

Границы Ctags · строки 91–94

```
93 Вызывает base_type::setp(m_buffer, m_buffer + (sizeof(m_buffer) / sizeof(*m_buffer)))
```

<a id="sym-1683670"></a>

## boost::aux::basic_ostringstreambuf::basic_ostringstreambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 96 · function

```
boost::aux::basic_ostringstreambuf::basic_ostringstreambuf(string_type & storage)
```

AST · строки 96–100

```
98 Вызывает base_type::setp(m_buffer, m_buffer + (sizeof(m_buffer) / sizeof(*m_buffer)))
99 Вызывает attach(storage)
```

<a id="sym-1683671"></a>

## boost::aux::basic_ostringstreambuf::get_storage_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 102 · function

```
storage_state const & boost::aux::basic_ostringstreambuf::get_storage_state() const
```

Границы Ctags · строки 102–102

```
102 Возвращает m_storage_state
```

<a id="sym-1683672"></a>

## boost::aux::basic_ostringstreambuf::set_storage_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 103 · function

```
void boost::aux::basic_ostringstreambuf::set_storage_state(storage_state const & st)
```

Выполняет присваивание m_storage_state из st. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в m_storage_state значение st
```

<a id="sym-1683673"></a>

## boost::aux::basic_ostringstreambuf::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 106 · function

```
void boost::aux::basic_ostringstreambuf::detach()
```

AST · строки 106–115

```
108 Если (m_storage_state.storage)
110   Вызывает this_type::sync()
111   Записывает в m_storage_state.storage значение NULL
112   Записывает в m_storage_state.max_size значение 0u
113   Записывает в m_storage_state.overflow значение false
```

<a id="sym-1683674"></a>

## boost::aux::basic_ostringstreambuf::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 118 · function

```
void boost::aux::basic_ostringstreambuf::attach(string_type & storage)
```

AST · строки 118–121

```
120 Вызывает attach(storage, storage.max_size())
```

<a id="sym-1683675"></a>

## boost::aux::basic_ostringstreambuf::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 124 · function

```
void boost::aux::basic_ostringstreambuf::attach(string_type & storage,size_type max_size)
```

AST · строки 124–129

```
126 Вызывает detach()
127 Записывает в m_storage_state.storage значение &storage
128 Вызывает this->max_size(max_size)
```

<a id="sym-1683676"></a>

## boost::aux::basic_ostringstreambuf::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 132 · function

```
string_type * boost::aux::basic_ostringstreambuf::storage() const
```

AST · строки 132–132

```
132 Возвращает m_storage_state.storage
```

<a id="sym-1683677"></a>

## boost::aux::basic_ostringstreambuf::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 135 · function

```
size_type boost::aux::basic_ostringstreambuf::max_size() const
```

AST · строки 135–135

```
135 Возвращает m_storage_state.max_size
```

<a id="sym-1683678"></a>

## boost::aux::basic_ostringstreambuf::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 137 · function

```
void boost::aux::basic_ostringstreambuf::max_size(size_type size)
```

AST · строки 137–147

```
139 Если (m_storage_state.storage)
141   Объявляет — const size_type storage_max_size = m_storage_state.storage->max_size();
142   Записывает в size значение size > storage_max_size ? storage_max_size : size
145 Записывает в m_storage_state.max_size значение size
146 Вызывает ensure_max_size()
```

<a id="sym-1683679"></a>

## boost::aux::basic_ostringstreambuf::ensure_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 149 · function

```
void boost::aux::basic_ostringstreambuf::ensure_max_size()
```

AST · строки 149–157

```
151 Если (m_storage_state.storage && m_storage_state.storage->size() > m_storage_state.max_size)
153   Объявляет — const size_type len = length_until_boundary(m_storage_state.storage->c_str(), m_storage_state.storage->size(), m_storage_state.max_size);
154   Вызывает m_storage_state.storage->resize(len)
155   Записывает в m_storage_state.overflow значение true
```

<a id="sym-1683680"></a>

## boost::aux::basic_ostringstreambuf::storage_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 160 · function

```
bool boost::aux::basic_ostringstreambuf::storage_overflow() const
```

AST · строки 160–160

```
160 Возвращает m_storage_state.overflow
```

<a id="sym-1683681"></a>

## boost::aux::basic_ostringstreambuf::storage_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 162 · function

```
void boost::aux::basic_ostringstreambuf::storage_overflow(bool f)
```

Выполняет присваивание m_storage_state.overflow из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в m_storage_state.overflow значение f
```

<a id="sym-1683682"></a>

## boost::aux::basic_ostringstreambuf::size_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 165 · function

```
size_type boost::aux::basic_ostringstreambuf::size_left() const
```

AST · строки 165–171

```
167 Вызывает BOOST_ASSERT(m_storage_state.storage != NULL)
169 Объявляет — const size_type size = m_storage_state.storage->size();
170 Возвращает size < m_storage_state.max_size ? m_storage_state.max_size - size : static_cast< size_type >(0u)
```

<a id="sym-1683683"></a>

## boost::aux::basic_ostringstreambuf::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 174 · function

```
size_type boost::aux::basic_ostringstreambuf::append(const char_type * s,size_type n)
```

AST · строки 174–197

```
176 Если (!m_storage_state.overflow)
178   Вызывает BOOST_ASSERT(m_storage_state.storage != NULL)
180   Объявляет — size_type left = size_left();
181   Вызывает BOOST_LOG_ASSUME(left <= m_storage_state.storage->max_size())
182   Если (BOOST_LIKELY(n <= left))
184     Вызывает m_storage_state.storage->append(s, n)
185     Возвращает n
187   Иначе
190     Записывает в left значение length_until_boundary(s, n, left)
191     Вызывает m_storage_state.storage->append(s, left)
192     Записывает в m_storage_state.overflow значение true
193     Возвращает left
196 Возвращает 0u
```

<a id="sym-1683684"></a>

## boost::aux::basic_ostringstreambuf::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 200 · function

```
size_type boost::aux::basic_ostringstreambuf::append(size_type n,char_type c)
```

AST · строки 200–221

```
202 Если (!m_storage_state.overflow)
204   Вызывает BOOST_ASSERT(m_storage_state.storage != NULL)
206   Объявляет — const size_type left = size_left();
207   Вызывает BOOST_LOG_ASSUME(left <= m_storage_state.storage->max_size())
208   Если (BOOST_LIKELY(n <= left))
210     Вызывает m_storage_state.storage->append(n, c)
211     Возвращает n
213   Иначе
215     Вызывает m_storage_state.storage->append(left, c)
216     Записывает в m_storage_state.overflow значение true
217     Возвращает left
220 Возвращает 0u
```

<a id="sym-1683685"></a>

## boost::aux::basic_ostringstreambuf::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 224 · function

```
size_type boost::aux::basic_ostringstreambuf::push_back(char_type c)
```

AST · строки 224–243

```
226 Если (!m_storage_state.overflow)
228   Вызывает BOOST_ASSERT(m_storage_state.storage != NULL)
230   Вызывает BOOST_LOG_ASSUME(m_storage_state.max_size <= m_storage_state.storage->max_size())
231   Если (BOOST_LIKELY(m_storage_state.storage->size() < m_storage_state.max_size))
233     Вызывает m_storage_state.storage->push_back(c)
234     Возвращает 1u
236   Иначе
238     Записывает в m_storage_state.overflow значение true
239     Возвращает 0u
242 Возвращает 0u
```

<a id="sym-1683686"></a>

## boost::aux::basic_ostringstreambuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 247 · function

```
int boost::aux::basic_ostringstreambuf::sync()
```

Границы Ctags · строки 247–257

```
249 Объявляет — char_type* pBase = this->pbase();
250 Объявляет — char_type* pPtr = this->pptr();
251 Если (pBase != pPtr)
253   Вызывает this->append(pBase, static_cast< size_type >(pPtr - pBase))
254   Вызывает this->pbump(static_cast< int >(pBase - pPtr))
256 Возвращает 0
```

<a id="sym-1683687"></a>

## boost::aux::basic_ostringstreambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 259 · function

```
int_type boost::aux::basic_ostringstreambuf::overflow(int_type c)
```

AST · строки 259–269

```
261 Вызывает this_type::sync()
262 Если (!traits_type::eq_int_type(c, traits_type::eof()))
264   Вызывает this->push_back(traits_type::to_char_type(c))
265   Возвращает c
267 Иначе
268   Возвращает traits_type::not_eof(c)
```

<a id="sym-1683688"></a>

## boost::aux::basic_ostringstreambuf::xsputn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 271 · function

```
std::streamsize boost::aux::basic_ostringstreambuf::xsputn(const char_type * s,std::streamsize n)
```

AST · строки 271–275

```
273 Вызывает this_type::sync()
274 Возвращает static_cast< std::streamsize >(this->append(s, static_cast< size_type >(n)))
```

<a id="sym-1683689"></a>

## boost::aux::basic_ostringstreambuf::length_until_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 278 · function

```
size_type boost::aux::basic_ostringstreambuf::length_until_boundary(const char_type * s,size_type n,size_type max_size) const
```

AST · строки 278–282

```
280 Вызывает BOOST_ASSERT(max_size <= n)
281 Возвращает length_until_boundary(s, n, max_size, boost::integral_constant< std::size_t, sizeof(char_type) >())
```

<a id="sym-1683690"></a>

## boost::aux::basic_ostringstreambuf::length_until_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 286 · function

```
size_type boost::aux::basic_ostringstreambuf::length_until_boundary(const char_type * s,size_type n,size_type max_size,boost::integral_constant<std::size_t,1u>) const
```

AST · строки 286–292

```
288 Объявляет — std::locale loc = this->getloc();
289 Объявляет — std::codecvt< wchar_t, char, std::mbstate_t > const& fac = std::use_facet< std::codecvt< wchar_t, char, std::mbstate_t > >(loc);
290 Объявляет — std::mbstate_t mbs = std::mbstate_t();
291 Возвращает static_cast< size_type >(fac.length(mbs, s, s + max_size, n))
```

<a id="sym-1683691"></a>

## boost::aux::basic_ostringstreambuf::length_until_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 295 · function

```
size_type boost::aux::basic_ostringstreambuf::length_until_boundary(const char_type * s,size_type n,size_type max_size,boost::integral_constant<std::size_t,2u>)
```

AST · строки 295–311

```
300 Объявляет — size_type pos = max_size;
301 Цикл с условием — while (pos > 0u)
303   Операция — --pos
304   Объявляет — uint_fast16_t c = static_cast< uint_fast16_t >(s[pos]);
306   Если ((c & 0xFC00u) != 0xD800u)
307     Возвращает pos + 1u
310 Возвращает 0u
```

<a id="sym-1683692"></a>

## boost::aux::basic_ostringstreambuf::length_until_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attachable_sstream_buf.hpp, строка 314 · function

```
size_type boost::aux::basic_ostringstreambuf::length_until_boundary(const char_type * s,size_type n,size_type max_size,boost::integral_constant<std::size_t,4u>)
```

AST · строки 314–318

```
317 Возвращает max_size
```

<a id="sym-1683693"></a>

## boost::expressions::aux::make_output_expression::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_impl.hpp, строка 47 · function

```
BOOST_FORCEINLINE type boost::expressions::aux::make_output_expression::make(LeftT const & left,RightT const & right)
```

AST · строки 47–50

```
49 Возвращает type(left, right.get_name(), to_log_fun< TagT >(), right.get_fallback_policy())
```

<a id="sym-1683694"></a>

## boost::expressions::aux::make_output_actor::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_impl.hpp, строка 68 · function

```
BOOST_FORCEINLINE type boost::expressions::aux::make_output_actor::make(ActorT<LeftExprT> const & left,RightT const & right)
```

AST · строки 68–72

```
70 Объявляет — type res = {{ make_expression::make(left, right) }};
71 Возвращает res
```

<a id="sym-1683695"></a>

## boost::expressions::aux::make_output_actor::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_impl.hpp, строка 82 · function

```
BOOST_FORCEINLINE type boost::expressions::aux::make_output_actor::make(ActorT<LeftExprT> const & left,RightT const & right)
```

AST · строки 82–86

```
84 Объявляет — type res = {{ expression_type(left, right.get_name(), to_log_fun< typename RightT::tag_type >(), right.get_fallback_policy()) }};
85 Возвращает res
```

<a id="sym-1683696"></a>

## boost::expressions::aux::attribute_output_terminal::attribute_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_terminal.hpp, строка 89 · function

```
boost::expressions::aux::attribute_output_terminal::attribute_output_terminal(LeftT const & left,attribute_name const & name)
```

AST · строки 89–91

```
89 Инициализирует — : m_left(left), m_name(name)
90 Пустое тело функции.
```

<a id="sym-1683697"></a>

## boost::expressions::aux::attribute_output_terminal::attribute_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_terminal.hpp, строка 94 · function

```
boost::expressions::aux::attribute_output_terminal::attribute_output_terminal(LeftT const & left,attribute_name const & name,impl_type const & impl)
```

AST · строки 94–96

```
94 Инициализирует — : m_left(left), m_name(name), m_impl(impl)
95 Пустое тело функции.
```

<a id="sym-1683698"></a>

## boost::expressions::aux::attribute_output_terminal::attribute_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_terminal.hpp, строка 100 · function

```
boost::expressions::aux::attribute_output_terminal::attribute_output_terminal(LeftT const & left,attribute_name const & name,impl_type const & impl,U const & arg)
```

AST · строки 100–103

```
100 Инициализирует — : m_left(left), m_name(name), m_visitor_invoker(arg), m_impl(impl)
102 Пустое тело функции.
```

<a id="sym-1683699"></a>

## boost::expressions::aux::attribute_output_terminal::attribute_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_terminal.hpp, строка 106 · function

```
boost::expressions::aux::attribute_output_terminal::attribute_output_terminal(attribute_output_terminal const & that)
```

AST · строки 106–109

```
106 Инициализирует — : m_left(that.m_left), m_name(that.m_name), m_visitor_invoker(that.m_visitor_invoker), m_impl(that.m_impl)
108 Пустое тело функции.
```

<a id="sym-1683700"></a>

## boost::expressions::aux::attribute_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_terminal.hpp, строка 113 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::attribute_output_terminal::operator () (ContextT const & ctx)
```

AST · строки 113–119

```
115 Операция — typedef typename result< this_type(ContextT const&) >::type result_type;
116 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
117 Вызывает m_visitor_invoker(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()), binder1st< impl_type&, result_type >(m_impl, strm))
118 Возвращает strm
```

<a id="sym-1683701"></a>

## boost::expressions::aux::attribute_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attr_output_terminal.hpp, строка 123 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::attribute_output_terminal::operator () (ContextT const & ctx) const
```

AST · строки 123–129

```
125 Операция — typedef typename result< const this_type(ContextT const&) >::type result_type;
126 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
127 Вызывает m_visitor_invoker(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()), binder1st< impl_type const&, result_type >(m_impl, strm))
128 Возвращает strm
```

<a id="sym-1683702"></a>

## boost::attribute::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attribute_get_value_impl.hpp, строка 32 · function

```
BOOST_LOG_OPEN_NAMESPACE attribute_value boost::attribute::get_value() const
```

Возвращает результат m_pImpl->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает m_pImpl->get_value()
```

<a id="sym-1683703"></a>

## boost::expressions::aux::attribute_predicate::attribute_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attribute_predicate.hpp, строка 73 · function

```
boost::expressions::aux::attribute_predicate::attribute_predicate(attribute_name const & name,argument_type const & pred_arg)
```

AST · строки 73–75

```
73 Инициализирует — : m_arg(pred_arg), m_name(name)
74 Пустое тело функции.
```

<a id="sym-1683704"></a>

## boost::expressions::aux::attribute_predicate::attribute_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attribute_predicate.hpp, строка 85 · function

```
boost::expressions::aux::attribute_predicate::attribute_predicate(attribute_name const & name,argument_type const & pred_arg,U const & arg)
```

AST · строки 85–87

```
85 Инициализирует — : m_arg(pred_arg), m_name(name), m_visitor_invoker(arg)
86 Пустое тело функции.
```

<a id="sym-1683705"></a>

## boost::expressions::aux::attribute_predicate::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/attribute_predicate.hpp, строка 96 · function

```
result_type boost::expressions::aux::attribute_predicate::operator () (ArgumentT const & arg) const
```

AST · строки 96–103

```
98 Операция — typedef binder2nd< predicate_type, argument_type const& > visitor_type;
100 Объявляет — bool res = false;
101 Вызывает m_visitor_invoker(m_name, arg, boost::log::save_result(visitor_type(predicate_type(), m_arg), res))
102 Возвращает res
```

<a id="sym-1683706"></a>

## boost::aux::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/c_str.hpp, строка 36 · function

```
boost::enable_if_c<is_character_type<T>::value,const T * >::type boost::aux::c_str(const T * str)
```

AST · строки 36–39

```
38 Возвращает str
```

<a id="sym-1683707"></a>

## boost::aux::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/c_str.hpp, строка 42 · function

```
boost::enable_if_c<is_character_type<T>::value,const T * >::type boost::aux::c_str(std::basic_string<T,TraitsT,AllocatorT> const & str)
```

Возвращает результат str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает str.c_str()
```

<a id="sym-1683708"></a>

## boost::aux::cleanup_guard::cleanup_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/cleanup_scope_guard.hpp, строка 36 · function

```
boost::aux::cleanup_guard::cleanup_guard(T & obj)
```

AST · строки 36–36

```
36 Инициализирует — : m_Obj(obj)
36 Пустое тело функции.
```

<a id="sym-1683709"></a>

## boost::aux::cleanup_guard::~cleanup_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/cleanup_scope_guard.hpp, строка 37 · function

```
boost::aux::cleanup_guard::~cleanup_guard()
```

Передаёт управление m_Obj.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает m_Obj.clear()
```

<a id="sym-1683710"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 41 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const wchar_t * str1,std::size_t len,std::string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683711"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 43 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char * str1,std::size_t len,std::wstring & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683712"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 48 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char16_t * str1,std::size_t len,std::string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683713"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 50 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char * str1,std::size_t len,std::u16string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683714"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 52 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char16_t * str1,std::size_t len,std::wstring & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683715"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 56 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char32_t * str1,std::size_t len,std::string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683716"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 58 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char * str1,std::size_t len,std::u32string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683717"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 60 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char32_t * str1,std::size_t len,std::wstring & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683718"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 64 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char16_t * str1,std::size_t len,std::u32string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683719"></a>

## boost::aux::code_convert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 66 · prototype

```
BOOST_LOG_API bool boost::aux::code_convert_impl(const char32_t * str1,std::size_t len,std::u16string & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Комментарий исходника

```
! The function converts one string to the character type of another
```

<a id="sym-1683720"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 73 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)==sizeof (TargetCharT),bool>::type boost::aux::code_convert(const SourceCharT * str1,std::size_t len,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::size_t max_size,std::locale const &=std::locale ())
```

AST · строки 73–79

```
75 Объявляет — std::size_t size_left = str2.size() < max_size ? max_size - str2.size() : static_cast< std::size_t >(0u);
76 Объявляет — const bool overflow = len > size_left;
77 Вызывает str2.append(reinterpret_cast< const TargetCharT* >(str1), overflow ? size_left : len)
78 Возвращает !overflow
```

<a id="sym-1683721"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 84 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)==sizeof (TargetCharT),bool>::type boost::aux::code_convert(std::basic_string<SourceCharT,SourceTraitsT,SourceAllocatorT> const & str1,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

AST · строки 84–87

```
86 Возвращает aux::code_convert(str1.data(), str1.size(), str2, max_size, loc)
```

<a id="sym-1683722"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 92 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)==sizeof (TargetCharT),bool>::type boost::aux::code_convert(std::basic_string<SourceCharT,SourceTraitsT,SourceAllocatorT> const & str1,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::locale const & loc=std::locale ())
```

AST · строки 92–95

```
94 Возвращает aux::code_convert(str1.data(), str1.size(), str2, str2.max_size(), loc)
```

<a id="sym-1683723"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 99 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)==sizeof (TargetCharT),bool>::type boost::aux::code_convert(const SourceCharT * str1,std::size_t len,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::locale const & loc=std::locale ())
```

AST · строки 99–102

```
101 Возвращает aux::code_convert(str1, len, str2, str2.max_size(), loc)
```

<a id="sym-1683724"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 107 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)!=sizeof (TargetCharT),bool>::type boost::aux::code_convert(std::basic_string<SourceCharT,SourceTraitsT,SourceAllocatorT> const & str1,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::locale const & loc=std::locale ())
```

AST · строки 107–110

```
109 Возвращает aux::code_convert_impl(str1.c_str(), str1.size(), str2, str2.max_size(), loc)
```

<a id="sym-1683725"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 115 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)!=sizeof (TargetCharT),bool>::type boost::aux::code_convert(const SourceCharT * str1,std::size_t len,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::locale const & loc=std::locale ())
```

AST · строки 115–118

```
117 Возвращает aux::code_convert_impl(str1, len, str2, str2.max_size(), loc)
```

<a id="sym-1683726"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 123 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)!=sizeof (TargetCharT),bool>::type boost::aux::code_convert(std::basic_string<SourceCharT,SourceTraitsT,SourceAllocatorT> const & str1,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

AST · строки 123–126

```
125 Возвращает aux::code_convert_impl(str1.c_str(), str1.size(), str2, max_size, loc)
```

<a id="sym-1683727"></a>

## boost::aux::code_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 131 · function

```
boost::enable_if_c<is_character_type<SourceCharT>::value && is_character_type<TargetCharT>::value && sizeof (SourceCharT)!=sizeof (TargetCharT),bool>::type boost::aux::code_convert(const SourceCharT * str1,std::size_t len,std::basic_string<TargetCharT,TargetTraitsT,TargetAllocatorT> & str2,std::size_t max_size,std::locale const & loc=std::locale ())
```

Возвращает результат aux::code_convert_impl с аргументами str1, len, str2, max_size, loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает aux::code_convert_impl(str1, len, str2, max_size, loc)
```

<a id="sym-1683728"></a>

## boost::aux::to_narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 137 · function

```
std::string const & boost::aux::to_narrow(std::string const & str)
```

Границы Ctags · строки 137–140

```
139 Возвращает str
```

<a id="sym-1683729"></a>

## boost::aux::to_narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 143 · function

```
std::string const & boost::aux::to_narrow(std::string const & str,std::locale const &)
```

Границы Ctags · строки 143–146

```
145 Возвращает str
```

<a id="sym-1683730"></a>

## boost::aux::to_narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 149 · function

```
std::string boost::aux::to_narrow(std::wstring const & str,std::locale const & loc=std::locale ())
```

AST · строки 149–158

```
151 Объявляет — std::string res;
152 Вызывает aux::code_convert_impl(str.c_str(), str.size(), res, res.max_size(), loc)
153 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) && !defined(BOOST_HAS_NRVO)
154   Возвращает static_cast< std::string&& >(res)
155   Ветка препроцессора — #else
156     Возвращает res
```

<a id="sym-1683731"></a>

## boost::aux::to_wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 161 · function

```
std::wstring const & boost::aux::to_wide(std::wstring const & str)
```

Границы Ctags · строки 161–164

```
163 Возвращает str
```

<a id="sym-1683732"></a>

## boost::aux::to_wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 167 · function

```
std::wstring const & boost::aux::to_wide(std::wstring const & str,std::locale const &)
```

Границы Ctags · строки 167–170

```
169 Возвращает str
```

<a id="sym-1683733"></a>

## boost::aux::to_wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/code_conversion.hpp, строка 173 · function

```
std::wstring boost::aux::to_wide(std::string const & str,std::locale const & loc=std::locale ())
```

AST · строки 173–182

```
175 Объявляет — std::wstring res;
176 Вызывает aux::code_convert_impl(str.c_str(), str.size(), res, res.max_size(), loc)
177 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) && !defined(BOOST_HAS_NRVO)
178   Возвращает static_cast< std::wstring&& >(res)
179   Ветка препроцессора — #else
180     Возвращает res
```

<a id="sym-1683734"></a>

## boost::phoenix::custom_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/custom_terminal_spec.hpp, строка 58 · function

```
result<const this_type (T const &,ContextT &)>::type boost::phoenix::custom_terminal::operator () (T const & term,ContextT & ctx) const
```

Возвращает результат term с аргументами ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает term(ctx)
```

<a id="sym-1683735"></a>

## boost::aux::date_format_parser_callback::~date_format_parser_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 44 · function

```
boost::aux::date_format_parser_callback::~date_format_parser_callback()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1683736"></a>

## boost::aux::date_format_parser_callback::on_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 51 · prototype

```
void boost::aux::date_format_parser_callback::on_literal(iterator_range<const char_type * > const & lit)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1683737"></a>

## boost::aux::date_format_parser_callback::on_placeholder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 58 · function

```
void boost::aux::date_format_parser_callback::on_placeholder(iterator_range<const char_type * > const & ph)
```

Передаёт управление on_literal с аргументами ph. Сам вызов записан как отдельная инструкция.

AST · строки 58–62

```
61 Вызывает on_literal(ph)
```

<a id="sym-1683738"></a>

## boost::aux::date_format_parser_callback::on_short_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 67 · function

```
void boost::aux::date_format_parser_callback::on_short_year()
```

AST · строки 67–71

```
69 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('y'), static_cast< char_type >('\0') };
70 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683739"></a>

## boost::aux::date_format_parser_callback::on_full_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 76 · function

```
void boost::aux::date_format_parser_callback::on_full_year()
```

AST · строки 76–80

```
78 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('Y'), static_cast< char_type >('\0') };
79 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683740"></a>

## boost::aux::date_format_parser_callback::on_numeric_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 85 · function

```
void boost::aux::date_format_parser_callback::on_numeric_month()
```

AST · строки 85–89

```
87 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('m'), static_cast< char_type >('\0') };
88 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683741"></a>

## boost::aux::date_format_parser_callback::on_short_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 94 · function

```
void boost::aux::date_format_parser_callback::on_short_month()
```

AST · строки 94–98

```
96 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('b'), static_cast< char_type >('\0') };
97 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683742"></a>

## boost::aux::date_format_parser_callback::on_full_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 103 · function

```
void boost::aux::date_format_parser_callback::on_full_month()
```

AST · строки 103–107

```
105 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('B'), static_cast< char_type >('\0') };
106 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683743"></a>

## boost::aux::date_format_parser_callback::on_month_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 114 · function

```
void boost::aux::date_format_parser_callback::on_month_day(bool leading_zero)
```

AST · строки 114–118

```
116 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), (leading_zero ? static_cast< char_type >('d') : static_cast< char_type >('e')), static_cast< char_type >('\0') };
117 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683744"></a>

## boost::aux::date_format_parser_callback::on_numeric_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 123 · function

```
void boost::aux::date_format_parser_callback::on_numeric_week_day()
```

AST · строки 123–127

```
125 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('w'), static_cast< char_type >('\0') };
126 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683745"></a>

## boost::aux::date_format_parser_callback::on_short_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 132 · function

```
void boost::aux::date_format_parser_callback::on_short_week_day()
```

AST · строки 132–136

```
134 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('a'), static_cast< char_type >('\0') };
135 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683746"></a>

## boost::aux::date_format_parser_callback::on_full_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 141 · function

```
void boost::aux::date_format_parser_callback::on_full_week_day()
```

AST · строки 141–145

```
143 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('A'), static_cast< char_type >('\0') };
144 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683747"></a>

## boost::aux::date_format_parser_callback::on_iso_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 150 · function

```
void boost::aux::date_format_parser_callback::on_iso_date()
```

AST · строки 150–155

```
152 Вызывает on_full_year()
153 Вызывает on_numeric_month()
154 Вызывает on_month_day(true)
```

<a id="sym-1683748"></a>

## boost::aux::date_format_parser_callback::on_extended_iso_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 160 · function

```
void boost::aux::date_format_parser_callback::on_extended_iso_date()
```

AST · строки 160–168

```
162 Объявляет — const char_type delimiter[2] = { static_cast< char_type >('-'), static_cast< char_type >('\0') };
163 Вызывает on_full_year()
164 Вызывает on_literal(boost::as_literal(delimiter))
165 Вызывает on_numeric_month()
166 Вызывает on_literal(boost::as_literal(delimiter))
167 Вызывает on_month_day(true)
```

<a id="sym-1683749"></a>

## boost::aux::time_format_parser_callback::~time_format_parser_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 181 · function

```
boost::aux::time_format_parser_callback::~time_format_parser_callback()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1683750"></a>

## boost::aux::time_format_parser_callback::on_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 188 · prototype

```
void boost::aux::time_format_parser_callback::on_literal(iterator_range<const char_type * > const & lit)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1683751"></a>

## boost::aux::time_format_parser_callback::on_placeholder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 195 · function

```
void boost::aux::time_format_parser_callback::on_placeholder(iterator_range<const char_type * > const & ph)
```

Передаёт управление on_literal с аргументами ph. Сам вызов записан как отдельная инструкция.

AST · строки 195–199

```
198 Вызывает on_literal(ph)
```

<a id="sym-1683752"></a>

## boost::aux::time_format_parser_callback::on_hours

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 208 · function

```
void boost::aux::time_format_parser_callback::on_hours(bool leading_zero)
```

AST · строки 208–212

```
210 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), (leading_zero ? static_cast< char_type >('O') : static_cast< char_type >('k')), static_cast< char_type >('\0') };
211 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683753"></a>

## boost::aux::time_format_parser_callback::on_hours_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 221 · function

```
void boost::aux::time_format_parser_callback::on_hours_12(bool leading_zero)
```

AST · строки 221–225

```
223 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), (leading_zero ? static_cast< char_type >('I') : static_cast< char_type >('l')), static_cast< char_type >('\0') };
224 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683754"></a>

## boost::aux::time_format_parser_callback::on_minutes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 230 · function

```
void boost::aux::time_format_parser_callback::on_minutes()
```

AST · строки 230–234

```
232 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('M'), static_cast< char_type >('\0') };
233 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683755"></a>

## boost::aux::time_format_parser_callback::on_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 239 · function

```
void boost::aux::time_format_parser_callback::on_seconds()
```

AST · строки 239–243

```
241 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('S'), static_cast< char_type >('\0') };
242 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683756"></a>

## boost::aux::time_format_parser_callback::on_fractional_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 248 · function

```
void boost::aux::time_format_parser_callback::on_fractional_seconds()
```

AST · строки 248–252

```
250 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('f'), static_cast< char_type >('\0') };
251 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683757"></a>

## boost::aux::time_format_parser_callback::on_am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 261 · function

```
void boost::aux::time_format_parser_callback::on_am_pm(bool upper_case)
```

AST · строки 261–265

```
263 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), (upper_case ? static_cast< char_type >('p') : static_cast< char_type >('P')), static_cast< char_type >('\0') };
264 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683758"></a>

## boost::aux::time_format_parser_callback::on_duration_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 274 · function

```
void boost::aux::time_format_parser_callback::on_duration_sign(bool display_positive)
```

AST · строки 274–278

```
276 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), (display_positive ? static_cast< char_type >('+') : static_cast< char_type >('-')), static_cast< char_type >('\0') };
277 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683759"></a>

## boost::aux::time_format_parser_callback::on_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 283 · function

```
void boost::aux::time_format_parser_callback::on_iso_time_zone()
```

AST · строки 283–287

```
285 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('q'), static_cast< char_type >('\0') };
286 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683760"></a>

## boost::aux::time_format_parser_callback::on_extended_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 292 · function

```
void boost::aux::time_format_parser_callback::on_extended_iso_time_zone()
```

AST · строки 292–296

```
294 Объявляет — const char_type placeholder[3] = { static_cast< char_type >('%'), static_cast< char_type >('Q'), static_cast< char_type >('\0') };
295 Вызывает on_placeholder(boost::as_literal(placeholder))
```

<a id="sym-1683761"></a>

## boost::aux::time_format_parser_callback::on_iso_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 301 · function

```
void boost::aux::time_format_parser_callback::on_iso_time()
```

AST · строки 301–306

```
303 Вызывает on_hours(true)
304 Вызывает on_minutes()
305 Вызывает on_seconds()
```

<a id="sym-1683762"></a>

## boost::aux::time_format_parser_callback::on_extended_iso_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 311 · function

```
void boost::aux::time_format_parser_callback::on_extended_iso_time()
```

AST · строки 311–319

```
313 Объявляет — const char_type delimiter[2] = { static_cast< char_type >(':'), static_cast< char_type >('\0') };
314 Вызывает on_hours(true)
315 Вызывает on_literal(boost::as_literal(delimiter))
316 Вызывает on_minutes()
317 Вызывает on_literal(boost::as_literal(delimiter))
318 Вызывает on_seconds()
```

<a id="sym-1683763"></a>

## boost::aux::time_format_parser_callback::on_default_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 324 · function

```
void boost::aux::time_format_parser_callback::on_default_time()
```

AST · строки 324–331

```
326 Вызывает on_extended_iso_time()
328 Объявляет — const char_type delimiter[2] = { static_cast< char_type >('.'), static_cast< char_type >('\0') };
329 Вызывает on_literal(boost::as_literal(delimiter))
330 Вызывает on_fractional_seconds()
```

<a id="sym-1683764"></a>

## boost::aux::date_time_format_parser_callback::~date_time_format_parser_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 346 · function

```
boost::aux::date_time_format_parser_callback::~date_time_format_parser_callback()
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1683765"></a>

## boost::aux::date_time_format_parser_callback::on_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 353 · prototype

```
void boost::aux::date_time_format_parser_callback::on_literal(iterator_range<const char_type * > const & lit)
```

Комментарий исходника

```
!
\brief The function is called when the parser discovers a string literal in the format string

\param lit The string of characters not interpreted as a placeholder
```

<a id="sym-1683766"></a>

## boost::aux::date_time_format_parser_callback::on_placeholder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 360 · function

```
void boost::aux::date_time_format_parser_callback::on_placeholder(iterator_range<const char_type * > const & ph)
```

Передаёт управление on_literal с аргументами ph. Сам вызов записан как отдельная инструкция.

AST · строки 360–364

```
363 Вызывает on_literal(ph)
```

<a id="sym-1683767"></a>

## boost::aux::parse_date_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 376 · prototype

```
BOOST_LOG_API void boost::aux::parse_date_format(const CharT * begin,const CharT * end,date_format_parser_callback<CharT> & callback)
```

Комментарий исходника

```
!
\brief Parses the date format string and invokes the callback object

\pre <tt>begin <= end</tt>, both pointers must not be \c NULL
\param begin Pointer to the first character of the sequence
\param end Pointer to the after-the-last character of the sequence
\param callback Reference to the callback object that will be invoked by the parser as it processes the input
```

<a id="sym-1683768"></a>

## boost::aux::parse_date_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 385 · function

```
void boost::aux::parse_date_format(std::basic_string<CharT,TraitsT,AllocatorT> const & str,date_format_parser_callback<CharT> & callback)
```

AST · строки 385–389

```
387 Объявляет — const CharT* p = str.c_str();
388 Возвращает parse_date_format(p, p + str.size(), callback)
```

<a id="sym-1683769"></a>

## boost::aux::parse_date_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 399 · function

```
void boost::aux::parse_date_format(const CharT * str,date_format_parser_callback<CharT> & callback)
```

AST · строки 399–402

```
401 Возвращает parse_date_format(str, str + std::char_traits< CharT >::length(str), callback)
```

<a id="sym-1683770"></a>

## boost::aux::parse_time_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 413 · prototype

```
BOOST_LOG_API void boost::aux::parse_time_format(const CharT * begin,const CharT * end,time_format_parser_callback<CharT> & callback)
```

Комментарий исходника

```
!
\brief Parses the time format string and invokes the callback object

\pre <tt>begin <= end</tt>, both pointers must not be \c NULL
\param begin Pointer to the first character of the sequence
\param end Pointer to the after-the-last character of the sequence
\param callback Reference to the callback object that will be invoked by the parser as it processes the input
```

<a id="sym-1683771"></a>

## boost::aux::parse_time_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 422 · function

```
void boost::aux::parse_time_format(std::basic_string<CharT,TraitsT,AllocatorT> const & str,time_format_parser_callback<CharT> & callback)
```

AST · строки 422–426

```
424 Объявляет — const CharT* p = str.c_str();
425 Возвращает parse_time_format(p, p + str.size(), callback)
```

<a id="sym-1683772"></a>

## boost::aux::parse_time_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 436 · function

```
void boost::aux::parse_time_format(const CharT * str,time_format_parser_callback<CharT> & callback)
```

AST · строки 436–439

```
438 Возвращает parse_time_format(str, str + std::char_traits< CharT >::length(str), callback)
```

<a id="sym-1683773"></a>

## boost::aux::parse_date_time_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 450 · prototype

```
BOOST_LOG_API void boost::aux::parse_date_time_format(const CharT * begin,const CharT * end,date_time_format_parser_callback<CharT> & callback)
```

Комментарий исходника

```
!
\brief Parses the date and time format string and invokes the callback object

\pre <tt>begin <= end</tt>, both pointers must not be \c NULL
\param begin Pointer to the first character of the sequence
\param end Pointer to the after-the-last character of the sequence
\param callback Reference to the callback object that will be invoked by the parser as it processes the input
```

<a id="sym-1683774"></a>

## boost::aux::parse_date_time_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 459 · function

```
void boost::aux::parse_date_time_format(std::basic_string<CharT,TraitsT,AllocatorT> const & str,date_time_format_parser_callback<CharT> & callback)
```

AST · строки 459–463

```
461 Объявляет — const CharT* p = str.c_str();
462 Возвращает parse_date_time_format(p, p + str.size(), callback)
```

<a id="sym-1683775"></a>

## boost::aux::parse_date_time_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/date_time_format_parser.hpp, строка 473 · function

```
void boost::aux::parse_date_time_format(const CharT * str,date_time_format_parser_callback<CharT> & callback)
```

AST · строки 473–476

```
475 Возвращает parse_date_time_format(str, str + std::char_traits< CharT >::length(str), callback)
```

<a id="sym-1683776"></a>

## boost::aux::decomposed_time::decomposed_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 55 · function

```
boost::aux::decomposed_time::decomposed_time()
```

AST · строки 55–57

```
55 Инициализирует — : year(0), month(1), day(1), hours(0), minutes(0), seconds(0), subseconds(0), negative(false)
56 Пустое тело функции.
```

<a id="sym-1683777"></a>

## boost::aux::decomposed_time::decomposed_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 59 · function

```
boost::aux::decomposed_time::decomposed_time(uint32_t y,uint32_t mo,uint32_t d,uint32_t h,uint32_t mi,uint32_t s,uint32_t ss=0,bool neg=false)
```

AST · строки 59–62

```
59 Инициализирует — : year(y), month(mo), day(d), hours(h), minutes(mi), seconds(s), subseconds(ss), negative(neg)
61 Пустое тело функции.
```

<a id="sym-1683778"></a>

## boost::aux::decomposed_time::week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 64 · function

```
unsigned int boost::aux::decomposed_time::week_day() const
```

AST · строки 64–70

```
66 Объявляет — unsigned int a = (14u - month) / 12u;
67 Объявляет — unsigned int y = year - a;
68 Объявляет — unsigned int m = month + 12u * a - 2u;
69 Возвращает (day + y + (y / 4u) - (y / 100u) + (y / 400u) + (31u * m) / 12u) % 7u
```

<a id="sym-1683779"></a>

## boost::aux::decomposed_time::year_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 72 · function

```
unsigned int boost::aux::decomposed_time::year_day() const
```

AST · строки 72–77

```
74 Объявляет — bool is_leap_year = (!(year % 4u)) && ((year % 100u) || (!(year % 400u)));
75 Объявляет — static const unsigned int first_day_offset[] = { 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334 };
76 Возвращает first_day_offset[month - 1] + day + (month > 2 && is_leap_year)
```

<a id="sym-1683780"></a>

## boost::aux::to_tm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 80 · function

```
std::tm boost::aux::to_tm(decomposed_time const & t)
```

AST · строки 80–94

```
82 Объявляет — std::tm res = {};
83 Записывает в res.tm_year значение static_cast< int >(t.year) - 1900
84 Записывает в res.tm_mon значение t.month - 1
85 Записывает в res.tm_mday значение t.day
86 Записывает в res.tm_hour значение t.hours
87 Записывает в res.tm_min значение t.minutes
88 Записывает в res.tm_sec значение t.seconds
89 Записывает в res.tm_wday значение t.week_day()
90 Записывает в res.tm_yday значение t.year_day()
91 Записывает в res.tm_isdst значение -1
93 Возвращает res
```

<a id="sym-1683781"></a>

## boost::aux::decomposed_time_wrapper::decomposed_time_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 104 · function

```
boost::aux::decomposed_time_wrapper::decomposed_time_wrapper()
```

AST · строки 104–108

```
106 Инициализирует — : m_time(time)
107 Пустое тело функции.
```

<a id="sym-1683782"></a>

## boost::aux::put_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 112 · prototype

```
BOOST_LOG_API void boost::aux::put_integer(boost::log::aux::basic_ostringstreambuf<CharT> & strbuf,uint32_t value,unsigned int width,CharT fill_char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683783"></a>

## boost::aux::date_time_formatter::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 137 · function

```
boost::aux::date_time_formatter::context::context(date_time_formatter const & self_,stream_type & strm_,value_type const & value_)
```

AST · строки 137–144

```
137 Инициализирует — : self(self_), strm(strm_), value(value_), literal_index(0), literal_pos(0)
143 Пустое тело функции.
```

<a id="sym-1683784"></a>

## boost::aux::date_time_formatter::date_time_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 161 · function

```
boost::aux::date_time_formatter::date_time_formatter()
```

AST · строки 161–167

```
162 Инициализирует — : m_formatters(that.m_formatters), m_literal_lens(that.m_literal_lens), m_literal_chars(that.m_literal_chars)
166 Пустое тело функции.
```

<a id="sym-1683785"></a>

## boost::aux::date_time_formatter::date_time_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 168 · function

```
boost::aux::date_time_formatter::date_time_formatter(BOOST_RV_REF (date_time_formatter)that)
```

Границы Ctags · строки 168–171

```
170 Вызывает this->swap(static_cast< date_time_formatter& >(that))
```

<a id="sym-1683786"></a>

## boost::aux::date_time_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 173 · function

```
date_time_formatter & boost::aux::date_time_formatter::operator =(date_time_formatter that)
```

Границы Ctags · строки 173–177

```
175 Вызывает this->swap(that)
176 Возвращает *this
```

<a id="sym-1683787"></a>

## boost::aux::date_time_formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 179 · function

```
result_type boost::aux::date_time_formatter::operator () (stream_type & strm,value_type const & value) const
```

AST · строки 179–188

```
182 Вызывает strm.flush()
183 Объявляет — context ctx(*this, strm, value);
184 Цикл — for (typename formatters::const_iterator it = m_formatters.begin(), end = m_formatters.end(); strm.good() && it != end; ++it)
186   Вызывает (*it)(ctx)
```

<a id="sym-1683788"></a>

## boost::aux::date_time_formatter::add_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 190 · function

```
void boost::aux::date_time_formatter::add_formatter(formatter_type fun)
```

Передаёт управление m_formatters.push_back с аргументами fun. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает m_formatters.push_back(fun)
```

<a id="sym-1683789"></a>

## boost::aux::date_time_formatter::add_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 195 · function

```
void boost::aux::date_time_formatter::add_literal(iterator_range<const char_type * > const & lit)
```

AST · строки 195–200

```
197 Вызывает m_literal_chars.append(lit.begin(), lit.end())
198 Вызывает m_literal_lens.push_back(static_cast< unsigned int >(lit.size()))
199 Вызывает m_formatters.push_back(&date_time_formatter_::format_literal)
```

<a id="sym-1683790"></a>

## boost::aux::date_time_formatter::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 202 · function

```
void boost::aux::date_time_formatter::swap(date_time_formatter & that)
```

AST · строки 202–207

```
204 Вызывает m_formatters.swap(that.m_formatters)
205 Вызывает m_literal_lens.swap(that.m_literal_lens)
206 Вызывает m_literal_chars.swap(that.m_literal_chars)
```

<a id="sym-1683791"></a>

## boost::aux::date_time_formatter::format_through_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 211 · function

```
void boost::aux::date_time_formatter::format_through_locale(context & ctx)
```

AST · строки 211–218

```
213 Операция — typedef std::time_put< char_type > facet_type;
214 Операция — typedef typename facet_type::iter_type iter_type;
215 Объявляет — std::tm t = to_tm(static_cast< decomposed_time const& >(ctx.value));
216 Вызывает std::use_facet< facet_type >(ctx.strm.getloc()).put(iter_type(ctx.strm.stream()), ctx.strm.stream(), ' ', &t, FormatCharV)
217 Вызывает ctx.strm.flush()
```

<a id="sym-1683792"></a>

## boost::aux::date_time_formatter::format_full_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 220 · function

```
void boost::aux::date_time_formatter::format_full_year(context & ctx)
```

AST · строки 220–223

```
222 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.year, 4, static_cast< char_type >('0'))
```

<a id="sym-1683793"></a>

## boost::aux::date_time_formatter::format_short_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 225 · function

```
void boost::aux::date_time_formatter::format_short_year(context & ctx)
```

AST · строки 225–228

```
227 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.year % 100u, 2, static_cast< char_type >('0'))
```

<a id="sym-1683794"></a>

## boost::aux::date_time_formatter::format_numeric_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 230 · function

```
void boost::aux::date_time_formatter::format_numeric_month(context & ctx)
```

AST · строки 230–233

```
232 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.month, 2, static_cast< char_type >('0'))
```

<a id="sym-1683795"></a>

## boost::aux::date_time_formatter::format_month_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 236 · function

```
void boost::aux::date_time_formatter::format_month_day(context & ctx)
```

AST · строки 236–239

```
238 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.day, 2, static_cast< char_type >(FillCharV))
```

<a id="sym-1683796"></a>

## boost::aux::date_time_formatter::format_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 241 · function

```
void boost::aux::date_time_formatter::format_week_day(context & ctx)
```

AST · строки 241–244

```
243 Вызывает (put_integer)(*ctx.strm.rdbuf(), static_cast< decomposed_time const& >(ctx.value).week_day(), 1, static_cast< char_type >('0'))
```

<a id="sym-1683797"></a>

## boost::aux::date_time_formatter::format_hours

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 247 · function

```
void boost::aux::date_time_formatter::format_hours(context & ctx)
```

AST · строки 247–250

```
249 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.hours, 2, static_cast< char_type >(FillCharV))
```

<a id="sym-1683798"></a>

## boost::aux::date_time_formatter::format_hours_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 253 · function

```
void boost::aux::date_time_formatter::format_hours_12(context & ctx)
```

AST · строки 253–256

```
255 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.hours % 12u + 1u, 2, static_cast< char_type >(FillCharV))
```

<a id="sym-1683799"></a>

## boost::aux::date_time_formatter::format_minutes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 258 · function

```
void boost::aux::date_time_formatter::format_minutes(context & ctx)
```

AST · строки 258–261

```
260 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.minutes, 2, static_cast< char_type >('0'))
```

<a id="sym-1683800"></a>

## boost::aux::date_time_formatter::format_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 263 · function

```
void boost::aux::date_time_formatter::format_seconds(context & ctx)
```

AST · строки 263–266

```
265 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.seconds, 2, static_cast< char_type >('0'))
```

<a id="sym-1683801"></a>

## boost::aux::date_time_formatter::format_fractional_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 268 · function

```
void boost::aux::date_time_formatter::format_fractional_seconds(context & ctx)
```

AST · строки 268–271

```
270 Вызывает (put_integer)(*ctx.strm.rdbuf(), ctx.value.subseconds, decomposed_time::subseconds_digits10, static_cast< char_type >('0'))
```

<a id="sym-1683802"></a>

## boost::aux::date_time_formatter::format_am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 274 · function

```
void boost::aux::date_time_formatter::format_am_pm(context & ctx)
```

AST · строки 274–280

```
276 Объявляет — static const char_type am[] = { static_cast< char_type >(UpperCaseV ? 'A' : 'a'), static_cast< char_type >(UpperCaseV ? 'M' : 'm'), static_cast< char_type >(0) };
277 Объявляет — static const char_type pm[] = { static_cast< char_type >(UpperCaseV ? 'P' : 'p'), static_cast< char_type >(UpperCaseV ? 'M' : 'm'), static_cast< char_type >(0) };
279 Вызывает ctx.strm.rdbuf()->append(((static_cast< decomposed_time const& >(ctx.value).hours > 11) ? pm : am), 2u)
```

<a id="sym-1683803"></a>

## boost::aux::date_time_formatter::format_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 283 · function

```
void boost::aux::date_time_formatter::format_sign(context & ctx)
```

AST · строки 283–289

```
285 Если (static_cast< decomposed_time const& >(ctx.value).negative)
286   Вызывает ctx.strm.rdbuf()->push_back('-')
287 Иначе
287   Если (DisplayPositiveV)
288     Вызывает ctx.strm.rdbuf()->push_back('+')
```

<a id="sym-1683804"></a>

## boost::aux::date_time_formatter::format_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 292 · function

```
void boost::aux::date_time_formatter::format_literal(context & ctx)
```

AST · строки 292–299

```
294 Объявляет — unsigned int len = ctx.self.m_literal_lens[ctx.literal_index], pos = ctx.literal_pos;
295 Операция — ++ctx.literal_index
296 Обновляет ctx.literal_pos операцией += с len
297 Объявляет — const char_type* lit = ctx.self.m_literal_chars.c_str();
298 Вызывает ctx.strm.rdbuf()->append(lit + pos, len)
```

<a id="sym-1683805"></a>

## boost::aux::decomposed_time_formatter_builder::decomposed_time_formatter_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 318 · function

```
boost::aux::decomposed_time_formatter_builder::decomposed_time_formatter_builder(formatter_type & fmt)
```

AST · строки 318–320

```
318 Инициализирует — : m_formatter(fmt)
319 Пустое тело функции.
```

<a id="sym-1683806"></a>

## boost::aux::decomposed_time_formatter_builder::on_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 322 · function

```
void boost::aux::decomposed_time_formatter_builder::on_literal(iterator_range<const char_type * > const & lit)
```

Передаёт управление m_formatter.add_literal с аргументами lit. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает m_formatter.add_literal(lit)
```

<a id="sym-1683807"></a>

## boost::aux::decomposed_time_formatter_builder::on_short_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 327 · function

```
void boost::aux::decomposed_time_formatter_builder::on_short_year()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_short_year. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает m_formatter.add_formatter(&formatter_type::format_short_year)
```

<a id="sym-1683808"></a>

## boost::aux::decomposed_time_formatter_builder::on_full_year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 332 · function

```
void boost::aux::decomposed_time_formatter_builder::on_full_year()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_full_year. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает m_formatter.add_formatter(&formatter_type::format_full_year)
```

<a id="sym-1683809"></a>

## boost::aux::decomposed_time_formatter_builder::on_numeric_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 337 · function

```
void boost::aux::decomposed_time_formatter_builder::on_numeric_month()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_numeric_month. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает m_formatter.add_formatter(&formatter_type::format_numeric_month)
```

<a id="sym-1683810"></a>

## boost::aux::decomposed_time_formatter_builder::on_short_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 342 · function

```
void boost::aux::decomposed_time_formatter_builder::on_short_month()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'b' >. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 342–345

```
344 Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'b' >)
```

<a id="sym-1683811"></a>

## boost::aux::decomposed_time_formatter_builder::on_full_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 347 · function

```
void boost::aux::decomposed_time_formatter_builder::on_full_month()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'B' >. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 347–350

```
349 Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'B' >)
```

<a id="sym-1683812"></a>

## boost::aux::decomposed_time_formatter_builder::on_month_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 352 · function

```
void boost::aux::decomposed_time_formatter_builder::on_month_day(bool leading_zero)
```

AST с фрагментами · строки 352–358

```
354 Если (leading_zero)
355   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_month_day< '0' >)
356 Иначе
357   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_month_day< ' ' >)
```

<a id="sym-1683813"></a>

## boost::aux::decomposed_time_formatter_builder::on_numeric_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 360 · function

```
void boost::aux::decomposed_time_formatter_builder::on_numeric_week_day()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_week_day. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает m_formatter.add_formatter(&formatter_type::format_week_day)
```

<a id="sym-1683814"></a>

## boost::aux::decomposed_time_formatter_builder::on_short_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 365 · function

```
void boost::aux::decomposed_time_formatter_builder::on_short_week_day()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'a' >. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 365–368

```
367 Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'a' >)
```

<a id="sym-1683815"></a>

## boost::aux::decomposed_time_formatter_builder::on_full_week_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 370 · function

```
void boost::aux::decomposed_time_formatter_builder::on_full_week_day()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'A' >. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 370–373

```
372 Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_through_locale< 'A' >)
```

<a id="sym-1683816"></a>

## boost::aux::decomposed_time_formatter_builder::on_hours

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 375 · function

```
void boost::aux::decomposed_time_formatter_builder::on_hours(bool leading_zero)
```

AST с фрагментами · строки 375–381

```
377 Если (leading_zero)
378   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_hours< '0' >)
379 Иначе
380   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_hours< ' ' >)
```

<a id="sym-1683817"></a>

## boost::aux::decomposed_time_formatter_builder::on_hours_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 383 · function

```
void boost::aux::decomposed_time_formatter_builder::on_hours_12(bool leading_zero)
```

AST с фрагментами · строки 383–389

```
385 Если (leading_zero)
386   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_hours_12< '0' >)
387 Иначе
388   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_hours_12< ' ' >)
```

<a id="sym-1683818"></a>

## boost::aux::decomposed_time_formatter_builder::on_minutes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 391 · function

```
void boost::aux::decomposed_time_formatter_builder::on_minutes()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_minutes. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает m_formatter.add_formatter(&formatter_type::format_minutes)
```

<a id="sym-1683819"></a>

## boost::aux::decomposed_time_formatter_builder::on_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 396 · function

```
void boost::aux::decomposed_time_formatter_builder::on_seconds()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_seconds. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает m_formatter.add_formatter(&formatter_type::format_seconds)
```

<a id="sym-1683820"></a>

## boost::aux::decomposed_time_formatter_builder::on_fractional_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 401 · function

```
void boost::aux::decomposed_time_formatter_builder::on_fractional_seconds()
```

Передаёт управление m_formatter.add_formatter с аргументами &formatter_type::format_fractional_seconds. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает m_formatter.add_formatter(&formatter_type::format_fractional_seconds)
```

<a id="sym-1683821"></a>

## boost::aux::decomposed_time_formatter_builder::on_am_pm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 406 · function

```
void boost::aux::decomposed_time_formatter_builder::on_am_pm(bool upper_case)
```

AST с фрагментами · строки 406–412

```
408 Если (upper_case)
409   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_am_pm< true >)
410 Иначе
411   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_am_pm< false >)
```

<a id="sym-1683822"></a>

## boost::aux::decomposed_time_formatter_builder::on_duration_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 414 · function

```
void boost::aux::decomposed_time_formatter_builder::on_duration_sign(bool display_positive)
```

AST с фрагментами · строки 414–420

```
416 Если (display_positive)
417   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_sign< true >)
418 Иначе
419   Вызывает m_formatter.add_formatter(&formatter_type::BOOST_NESTED_TEMPLATE format_sign< false >)
```

<a id="sym-1683823"></a>

## boost::aux::decomposed_time_formatter_builder::on_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 422 · function

```
void boost::aux::decomposed_time_formatter_builder::on_iso_time_zone()
```

AST · строки 422–424

```
423 Пустое тело функции.
```

<a id="sym-1683824"></a>

## boost::aux::decomposed_time_formatter_builder::on_extended_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/decomposed_time.hpp, строка 426 · function

```
void boost::aux::decomposed_time_formatter_builder::on_extended_iso_time_zone()
```

AST · строки 426–428

```
427 Пустое тело функции.
```

<a id="sym-1683825"></a>

## boost::aux::default_attribute_names::severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 35 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::severity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683826"></a>

## boost::aux::default_attribute_names::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 36 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::channel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683827"></a>

## boost::aux::default_attribute_names::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 37 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::message()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683828"></a>

## boost::aux::default_attribute_names::line_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 38 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::line_id()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683829"></a>

## boost::aux::default_attribute_names::timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 39 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::timestamp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683830"></a>

## boost::aux::default_attribute_names::process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 40 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::process_id()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683831"></a>

## boost::aux::default_attribute_names::thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/default_attribute_names.hpp, строка 41 · prototype

```
BOOST_LOG_API attribute_name boost::aux::default_attribute_names::thread_id()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683832"></a>

## boost::sinks::aux::enqueued_record::order::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 52 · function

```
boost::sinks::aux::enqueued_record::order::order()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1683833"></a>

## boost::sinks::aux::enqueued_record::order::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 53 · function

```
boost::sinks::aux::enqueued_record::order::order(order const & that)
```

AST · строки 53–53

```
53 Инициализирует — : OrderT(static_cast< OrderT const& >(that))
53 Пустое тело функции.
```

<a id="sym-1683834"></a>

## boost::sinks::aux::enqueued_record::order::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 54 · function

```
boost::sinks::aux::enqueued_record::order::order(OrderT const & that)
```

AST · строки 54–54

```
54 Инициализирует — : OrderT(that)
54 Пустое тело функции.
```

<a id="sym-1683835"></a>

## boost::sinks::aux::enqueued_record::order::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 56 · function

```
result_type boost::sinks::aux::enqueued_record::order::operator () (enqueued_record const & left,enqueued_record const & right) const
```

AST · строки 56–60

```
59 Возвращает OrderT::operator() (right.m_record, left.m_record)
```

<a id="sym-1683836"></a>

## boost::sinks::aux::enqueued_record::enqueued_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 66 · function

```
boost::sinks::aux::enqueued_record::enqueued_record(enqueued_record const & that)
```

AST · строки 66–68

```
66 Инициализирует — : m_timestamp(that.m_timestamp), m_record(that.m_record)
67 Пустое тело функции.
```

<a id="sym-1683837"></a>

## boost::sinks::aux::enqueued_record::enqueued_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 69 · function

```
boost::sinks::aux::enqueued_record::enqueued_record(BOOST_RV_REF (enqueued_record)that)
```

Границы Ctags · строки 69–73

```
72 Пустое тело функции.
```

<a id="sym-1683838"></a>

## boost::sinks::aux::enqueued_record::enqueued_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 74 · function

```
boost::sinks::aux::enqueued_record::enqueued_record(record_view const & rec)
```

AST · строки 74–78

```
74 Инициализирует — : m_timestamp(std::chrono::steady_clock::now()), m_record(rec)
77 Пустое тело функции.
```

<a id="sym-1683839"></a>

## boost::sinks::aux::enqueued_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 79 · function

```
enqueued_record & boost::sinks::aux::enqueued_record::operator =(BOOST_COPY_ASSIGN_REF (enqueued_record)that)
```

Границы Ctags · строки 79–84

```
81 Записывает в m_timestamp значение that.m_timestamp
82 Записывает в m_record значение that.m_record
83 Возвращает *this
```

<a id="sym-1683840"></a>

## boost::sinks::aux::enqueued_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/enqueued_record.hpp, строка 85 · function

```
enqueued_record & boost::sinks::aux::enqueued_record::operator =(BOOST_RV_REF (enqueued_record)that)
```

Границы Ctags · строки 85–90

```
87 Записывает в m_timestamp значение that.m_timestamp
88 Записывает в m_record значение boost::move(that.m_record)
89 Возвращает *this
```

<a id="sym-1683841"></a>

## boost::aux::atomic_based_event::atomic_based_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/event.hpp, строка 62 · function

```
boost::aux::atomic_based_event::atomic_based_event()
```

AST · строки 62–62

```
62 Инициализирует — : m_state(0u)
62 Пустое тело функции.
```

<a id="sym-1683842"></a>

## boost::aux::atomic_based_event::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/event.hpp, строка 65 · prototype

```
BOOST_LOG_API void boost::aux::atomic_based_event::wait()
```

Комментарий исходника

```
! Waits for the object to become signalled
```

<a id="sym-1683843"></a>

## boost::aux::atomic_based_event::set_signalled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/event.hpp, строка 67 · prototype

```
BOOST_LOG_API void boost::aux::atomic_based_event::set_signalled()
```

Комментарий исходника

```
! Sets the object to a signalled state
```

<a id="sym-1683844"></a>

## boost::aux::fake_mutex::fake_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/fake_mutex.hpp, строка 36 · function

```
BOOST_DEFAULTED_FUNCTION (,{})void lock () boost::aux::fake_mutex::fake_mutex()
```

Границы Ctags · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-1683845"></a>

## boost::aux::fake_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/fake_mutex.hpp, строка 38 · function

```
bool boost::aux::fake_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1683846"></a>

## boost::aux::fake_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/fake_mutex.hpp, строка 40 · function

```
bool boost::aux::fake_mutex::timed_lock(T const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1683847"></a>

## boost::aux::fake_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/fake_mutex.hpp, строка 41 · function

```
void boost::aux::fake_mutex::unlock()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1683848"></a>

## boost::aux::format_element::format_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 50 · function

```
boost::aux::format_element::format_element()
```

AST · строки 50–52

```
50 Инициализирует — : arg_number(0), literal_start_pos(0), literal_len(0)
51 Пустое тело функции.
```

<a id="sym-1683849"></a>

## boost::aux::format_element::literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 54 · function

```
format_element boost::aux::format_element::literal(unsigned int start_pos,unsigned int len)
```

AST · строки 54–61

```
56 Объявляет — format_element el;
57 Записывает в el.arg_number значение -1
58 Записывает в el.literal_start_pos значение start_pos
59 Записывает в el.literal_len значение len
60 Возвращает el
```

<a id="sym-1683850"></a>

## boost::aux::format_element::positional_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 63 · function

```
format_element boost::aux::format_element::positional_argument(unsigned int arg_n)
```

AST · строки 63–68

```
65 Объявляет — format_element el;
66 Записывает в el.arg_number значение arg_n
67 Возвращает el
```

<a id="sym-1683851"></a>

## boost::aux::format_description::format_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 91 · function

```
boost::aux::format_description::format_description()
```

AST · строки 91–95

```
93 Инициализирует — : literal_chars(that.literal_chars), format_elements(that.format_elements)
94 Пустое тело функции.
```

<a id="sym-1683852"></a>

## boost::aux::format_description::format_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 97 · function

```
boost::aux::format_description::format_description(BOOST_RV_REF (format_description)that)
```

Границы Ctags · строки 97–101

```
99 Вызывает literal_chars.swap(that.literal_chars)
100 Вызывает format_elements.swap(that.format_elements)
```

<a id="sym-1683853"></a>

## boost::aux::format_description::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 103 · function

```
format_description & boost::aux::format_description::operator =(format_description that)
```

Границы Ctags · строки 103–108

```
105 Вызывает literal_chars.swap(that.literal_chars)
106 Вызывает format_elements.swap(that.format_elements)
107 Возвращает *this
```

<a id="sym-1683854"></a>

## boost::aux::parse_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 113 · prototype

```
BOOST_LOG_API format_description<CharT> boost::aux::parse_format(const CharT * begin,const CharT * end)
```

Комментарий исходника

```
! Parses format string
```

<a id="sym-1683855"></a>

## boost::aux::parse_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 117 · function

```
BOOST_FORCEINLINE format_description<CharT> boost::aux::parse_format(const CharT * begin)
```

AST · строки 117–120

```
119 Возвращает parse_format(begin, begin + std::char_traits< CharT >::length(begin))
```

<a id="sym-1683856"></a>

## boost::aux::parse_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 124 · function

```
BOOST_FORCEINLINE format_description<CharT> boost::aux::parse_format(std::basic_string<CharT,TraitsT,AllocatorT> const & fmt)
```

AST · строки 124–128

```
126 Объявляет — const CharT* begin = fmt.c_str();
127 Возвращает parse_format(begin, begin + fmt.size())
```

<a id="sym-1683857"></a>

## boost::aux::basic_format::formatting_params::formatting_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 157 · function

```
boost::aux::basic_format::formatting_params::formatting_params()
```

AST · строки 157–157

```
157 Инициализирует — : element_idx(~0u)
157 Пустое тело функции.
```

<a id="sym-1683858"></a>

## boost::aux::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 171 · function

```
boost::aux::basic_format::basic_format(string_type const & fmt)
```

AST · строки 171–174

```
171 Инициализирует — : m_format(aux::parse_format(fmt)), m_current_idx(0)
173 Вызывает init_params()
```

<a id="sym-1683859"></a>

## boost::aux::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 176 · function

```
boost::aux::basic_format::basic_format(const char_type * fmt)
```

AST · строки 176–179

```
176 Инициализирует — : m_format(aux::parse_format(fmt)), m_current_idx(0)
178 Вызывает init_params()
```

<a id="sym-1683860"></a>

## boost::aux::basic_format::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 182 · function

```
void boost::aux::basic_format::clear()
```

Границы Ctags · строки 182–189

```
184 Цикл — for (typename formatting_params_list::iterator it = m_formatting_params.begin(), end = m_formatting_params.end(); it != end; ++it)
186   Вызывает it->target.clear()
188 Записывает в m_current_idx значение 0
```

<a id="sym-1683861"></a>

## boost::aux::basic_format::make_pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 192 · function

```
pump boost::aux::basic_format::make_pump(stream_type & strm)
```

AST · строки 192–197

```
195 Вызывает strm.flush()
196 Возвращает pump(*this, strm)
```

<a id="sym-1683862"></a>

## boost::aux::basic_format::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 200 · function

```
string_type boost::aux::basic_format::str() const
```

AST · строки 200–205

```
202 Объявляет — string_type result;
203 Вызывает compose(result)
204 Возвращает BOOST_LOG_NRVO_RESULT(result)
```

<a id="sym-1683863"></a>

## boost::aux::basic_format::init_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 209 · function

```
void boost::aux::basic_format::init_params()
```

AST · строки 209–221

```
211 Объявляет — typename format_description_type::format_element_list::const_iterator it = m_format.format_elements.begin(), end = m_format.format_elements.end();
212 Цикл — for (; it != end; ++it)
214   Если (it->arg_number >= 0)
216     Если (static_cast< unsigned int >(it->arg_number) >= m_formatting_params.size())
217       Вызывает m_formatting_params.resize(it->arg_number + 1)
218     Записывает в m_formatting_params[it->arg_number].element_idx значение static_cast< unsigned int >(it - m_format.format_elements.begin())
```

<a id="sym-1683864"></a>

## boost::aux::basic_format::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 225 · function

```
void boost::aux::basic_format::compose(T & str) const
```

AST · строки 225–243

```
227 Объявляет — typename format_description_type::format_element_list::const_iterator it = m_format.format_elements.begin(), end = m_format.format_elements.end();
228 Цикл — for (; it != end; ++it)
230   Если (it->arg_number >= 0)
233     Объявляет — string_type const& target = m_formatting_params[it->arg_number].target;
234     Вызывает str.append(target.data(), target.size())
236   Иначе
239     Объявляет — const char_type* p = m_format.literal_chars.c_str() + it->literal_start_pos;
240     Вызывает str.append(p, it->literal_len)
```

<a id="sym-1683865"></a>

## boost::aux::basic_format::pump::scoped_storage::scoped_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 256 · function

```
boost::aux::basic_format::pump::scoped_storage::scoped_storage(stream_type & strm,string_type & storage)
```

AST · строки 256–259

```
256 Инициализирует — : m_stream(strm), m_storage_state_backup(strm.rdbuf()->get_storage_state())
258 Вызывает strm.attach(storage)
```

<a id="sym-1683866"></a>

## boost::aux::basic_format::pump::scoped_storage::~scoped_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 260 · function

```
boost::aux::basic_format::pump::scoped_storage::~scoped_storage()
```

AST · строки 260–263

```
262 Вызывает m_stream.rdbuf()->set_storage_state(m_storage_state_backup)
```

<a id="sym-1683867"></a>

## boost::aux::basic_format::pump::pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 280 · function

```
boost::aux::basic_format::pump::pump(basic_format & owner,stream_type & strm)
```

AST · строки 280–282

```
280 Инициализирует — : m_owner(&owner), m_stream(&strm), m_exception_count(boost::core::uncaught_exceptions())
281 Пустое тело функции.
```

<a id="sym-1683868"></a>

## boost::aux::basic_format::pump::pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 285 · function

```
boost::aux::basic_format::pump::pump(BOOST_RV_REF (pump)that)
```

Границы Ctags · строки 285–289

```
287 Записывает в that.m_owner значение NULL
288 Записывает в that.m_stream значение NULL
```

<a id="sym-1683869"></a>

## boost::aux::basic_format::pump::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 292 · function

```
~pump () boost::aux::basic_format::pump::BOOST_NOEXCEPT_IF(false)
```

AST · строки 292–307

```
294 Если (m_owner)
297   Объявляет — boost::log::aux::cleanup_guard< basic_format< char_type > > cleanup1(*m_owner);
299   Вызывает BOOST_ASSERT(m_stream != NULL)
300   Если (m_exception_count >= boost::core::uncaught_exceptions())
303     Вызывает m_stream->flush()
304     Вызывает m_owner->compose(*m_stream->rdbuf())
```

<a id="sym-1683870"></a>

## boost::aux::basic_format::pump::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/format.hpp, строка 315 · function

```
pump boost::aux::basic_format::pump::operator %(T const & val)
```

AST · строки 315–330

```
317 Вызывает BOOST_ASSERT_MSG(m_owner != NULL && m_stream != NULL, "Boost.Log: This basic_format::pump has already been moved from")
319 Если (m_owner->m_current_idx < m_owner->m_formatting_params.size())
321   Объявляет — scoped_storage storage_guard(*m_stream, m_owner->m_formatting_params[m_owner->m_current_idx].target);
323   Операция — *m_stream << val
324   Вызывает m_stream->flush()
326   Операция — ++m_owner->m_current_idx
329 Возвращает boost::move(*this)
```

<a id="sym-1683871"></a>

## boost::aux::has_arity_no_adl::has_arity_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/function_traits.hpp, строка 69 · prototype

```
yes_type boost::aux::has_arity_no_adl::has_arity_impl(FunT const &,checker<FunT> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683872"></a>

## boost::aux::has_arity_no_adl::has_arity_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/function_traits.hpp, строка 71 · prototype

```
no_type boost::aux::has_arity_no_adl::has_arity_impl(FunT const &,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1683873"></a>

## boost::aux::has_arity::get_FunT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/function_traits.hpp, строка 79 · prototype

```
FunT const & boost::aux::has_arity::get_FunT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1683874"></a>

## boost::aux::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 44 · function

```
BOOST_CONSTEXPR boost::aux::id::id()
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1683875"></a>

## boost::aux::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 46 · function

```
boost::aux::id::id(native_type native)
```

AST · строки 46–46

```
46 Инициализирует — : m_NativeID(native)
46 Пустое тело функции.
```

<a id="sym-1683876"></a>

## boost::aux::id::native_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 48 · function

```
native_type boost::aux::id::native_id() const
```

AST · строки 48–48

```
48 Возвращает m_NativeID
```

<a id="sym-1683877"></a>

## boost::aux::id::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 50 · function

```
bool boost::aux::id::operator ==(id const & that) const
```

AST · строки 50–53

```
52 Возвращает (m_NativeID == that.m_NativeID)
```

<a id="sym-1683878"></a>

## boost::aux::id::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 54 · function

```
bool boost::aux::id::operator !=(id const & that) const
```

AST · строки 54–57

```
56 Возвращает (m_NativeID != that.m_NativeID)
```

<a id="sym-1683879"></a>

## boost::aux::id::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 58 · function

```
bool boost::aux::id::operator <(id const & that) const
```

AST · строки 58–61

```
60 Возвращает (m_NativeID < that.m_NativeID)
```

<a id="sym-1683880"></a>

## boost::aux::id::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 62 · function

```
bool boost::aux::id::operator >(id const & that) const
```

AST · строки 62–65

```
64 Возвращает (m_NativeID > that.m_NativeID)
```

<a id="sym-1683881"></a>

## boost::aux::id::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 66 · function

```
bool boost::aux::id::operator <=(id const & that) const
```

AST · строки 66–69

```
68 Возвращает (m_NativeID <= that.m_NativeID)
```

<a id="sym-1683882"></a>

## boost::aux::id::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/id.hpp, строка 70 · function

```
bool boost::aux::id::operator >=(id const & that) const
```

AST · строки 70–73

```
72 Возвращает (m_NativeID >= that.m_NativeID)
```

<a id="sym-1683883"></a>

## boost::aux::light_function::impl_base::impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 107 · function

```
boost::aux::light_function::impl_base::impl_base(invoke_type inv,clone_type cl,destroy_type dstr)
```

AST · строки 107–109

```
107 Инициализирует — : invoke(inv), clone(cl), destroy(dstr)
108 Пустое тело функции.
```

<a id="sym-1683884"></a>

## boost::aux::light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 131 · function

```
boost::aux::light_function::impl::impl(FunT const & fun)
```

AST · строки 131–135

```
131 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(fun)
134 Пустое тело функции.
```

<a id="sym-1683885"></a>

## boost::aux::light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 138 · function

```
boost::aux::light_function::impl::impl(FunT && fun)
```

AST · строки 138–142

```
138 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(boost::move(fun))
141 Пустое тело функции.
```

<a id="sym-1683886"></a>

## boost::aux::light_function::impl::destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 145 · function

```
void boost::aux::light_function::impl::destroy_impl(void * self)
```

AST · строки 145–148

```
147 Операция — delete static_cast< impl* >(static_cast< impl_base* >(self))
```

<a id="sym-1683887"></a>

## boost::aux::light_function::impl::clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 149 · function

```
impl_base * boost::aux::light_function::impl::clone_impl(const void * self)
```

AST · строки 149–152

```
151 Возвращает new impl(static_cast< const impl* >(static_cast< const impl_base* >(self))->m_Function)
```

<a id="sym-1683888"></a>

## boost::aux::light_function::impl::invoke_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 153 · function

```
result_type boost::aux::light_function::impl::invoke_impl(void * self,ArgsT...args)
```

AST · строки 153–156

```
155 Возвращает static_cast< impl* >(static_cast< impl_base* >(self))->m_Function(args...)
```

<a id="sym-1683889"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 166 · function

```
BOOST_CONSTEXPR boost::aux::light_function::light_function()
```

Границы Ctags · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-1683890"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 169 · function

```
boost::aux::light_function::light_function(this_type const & that)
```

AST · строки 169–175

```
171 Если (that.m_pImpl)
172   Записывает в m_pImpl значение that.m_pImpl->clone(that.m_pImpl)
173 Иначе
174   Записывает в m_pImpl значение NULL
```

<a id="sym-1683891"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 177 · function

```
boost::aux::light_function::light_function(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 177–181

```
179 Записывает в m_pImpl значение that.m_pImpl
180 Записывает в that.m_pImpl значение NULL
```

<a id="sym-1683892"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 183 · function

```
boost::aux::light_function::light_function(BOOST_RV_REF (const this_type)that)
```

AST · строки 183–187

```
185 Записывает в m_pImpl значение that.m_pImpl
186 Записывает в ((this_type&)that).m_pImpl значение NULL
```

<a id="sym-1683893"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 191 · function

```
boost::aux::light_function::light_function(FunT && fun)
```

AST · строки 191–194

```
191 Инициализирует — : m_pImpl(new impl< typename remove_cv< typename remove_reference< FunT >::type >::type >(boost::forward< FunT >(fun)))
193 Пустое тело функции.
```

<a id="sym-1683894"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 197 · function

```
boost::aux::light_function::light_function(FunT const & fun,typename boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 197–200

```
197 Инициализирует — : m_pImpl(new impl< FunT >(fun))
199 Пустое тело функции.
```

<a id="sym-1683895"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 202 · function

```
boost::aux::light_function::light_function(BOOST_RV_REF (FunT)fun,typename boost::disable_if_c<is_cv_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

Границы Ctags · строки 202–205

```
204 Пустое тело функции.
```

<a id="sym-1683896"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 210 · function

```
BOOST_CONSTEXPR boost::aux::light_function::light_function(std::nullptr_t)
```

Границы Ctags · строки 210–219

```
216 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
217   Вызывает BOOST_ASSERT(p == 0)
```

<a id="sym-1683897"></a>

## boost::aux::light_function::~light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 220 · function

```
boost::aux::light_function::~light_function()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает clear()
```

<a id="sym-1683898"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 225 · function

```
light_function & boost::aux::light_function::operator =(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 225–229

```
227 Вызывает this->swap(that)
228 Возвращает *this
```

<a id="sym-1683899"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 230 · function

```
light_function & boost::aux::light_function::operator =(BOOST_COPY_ASSIGN_REF (this_type)that)
```

Границы Ctags · строки 230–235

```
232 Объявляет — light_function tmp = static_cast< this_type const& >(that);
233 Вызывает this->swap(tmp)
234 Возвращает *this
```

<a id="sym-1683900"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 238 · function

```
light_function & boost::aux::light_function::operator =(std::nullptr_t)
```

Границы Ctags · строки 238–248

```
243 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
244   Вызывает BOOST_ASSERT(p == 0)
246 Вызывает clear()
247 Возвращает *this
```

<a id="sym-1683901"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 251 · function

```
light_function & boost::aux::light_function::operator =(FunT && fun)
```

Границы Ctags · строки 251–256

```
253 Объявляет — light_function tmp(boost::forward< FunT >(fun));
254 Вызывает this->swap(tmp)
255 Возвращает *this
```

<a id="sym-1683902"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 260 · function

```
boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,this_type &>::type boost::aux::light_function::operator =(FunT const & fun)
```

AST · строки 260–265

```
262 Объявляет — light_function tmp(fun);
263 Вызывает this->swap(tmp)
264 Возвращает *this
```

<a id="sym-1683903"></a>

## boost::aux::light_function::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 268 · function

```
result_type boost::aux::light_function::operator () (ArgsT...args) const
```

Возвращает результат m_pImpl->invoke с аргументами m_pImpl, args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает m_pImpl->invoke(m_pImpl, args...)
```

<a id="sym-1683904"></a>

## boost::aux::light_function::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 275 · function

```
bool boost::aux::light_function::empty() const
```

Границы Ctags · строки 275–275

```
275 Возвращает (m_pImpl == NULL)
```

<a id="sym-1683905"></a>

## boost::aux::light_function::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 276 · function

```
void boost::aux::light_function::clear()
```

Границы Ctags · строки 276–283

```
278 Если (m_pImpl)
280   Вызывает m_pImpl->destroy(m_pImpl)
281   Записывает в m_pImpl значение NULL
```

<a id="sym-1683906"></a>

## boost::aux::light_function::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 285 · function

```
void boost::aux::light_function::swap(this_type & that)
```

AST · строки 285–290

```
287 Объявляет — impl_base* p = m_pImpl;
288 Записывает в m_pImpl значение that.m_pImpl
289 Записывает в that.m_pImpl значение p
```

<a id="sym-1683907"></a>

## boost::aux::light_function::impl_base::impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 314 · function

```
boost::aux::light_function::impl_base::impl_base(invoke_type inv,clone_type cl,destroy_type dstr)
```

AST · строки 314–316

```
314 Инициализирует — : invoke(inv), clone(cl), destroy(dstr)
315 Пустое тело функции.
```

<a id="sym-1683908"></a>

## boost::aux::light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 338 · function

```
boost::aux::light_function::impl::impl(FunT const & fun)
```

AST · строки 338–342

```
338 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(fun)
341 Пустое тело функции.
```

<a id="sym-1683909"></a>

## boost::aux::light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 345 · function

```
boost::aux::light_function::impl::impl(FunT && fun)
```

AST · строки 345–349

```
345 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(boost::move(fun))
348 Пустое тело функции.
```

<a id="sym-1683910"></a>

## boost::aux::light_function::impl::destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 352 · function

```
void boost::aux::light_function::impl::destroy_impl(void * self)
```

AST · строки 352–355

```
354 Операция — delete static_cast< impl* >(static_cast< impl_base* >(self))
```

<a id="sym-1683911"></a>

## boost::aux::light_function::impl::clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 356 · function

```
impl_base * boost::aux::light_function::impl::clone_impl(const void * self)
```

AST · строки 356–359

```
358 Возвращает new impl(static_cast< const impl* >(static_cast< const impl_base* >(self))->m_Function)
```

<a id="sym-1683912"></a>

## boost::aux::light_function::impl::invoke_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 360 · function

```
result_type boost::aux::light_function::impl::invoke_impl(void * self,ArgsT...args)
```

AST · строки 360–363

```
362 Вызывает static_cast< impl* >(static_cast< impl_base* >(self))->m_Function(args...)
```

<a id="sym-1683913"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 373 · function

```
BOOST_CONSTEXPR boost::aux::light_function::light_function()
```

Границы Ctags · строки 373–375

```
374 Пустое тело функции.
```

<a id="sym-1683914"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 376 · function

```
boost::aux::light_function::light_function(this_type const & that)
```

AST · строки 376–382

```
378 Если (that.m_pImpl)
379   Записывает в m_pImpl значение that.m_pImpl->clone(that.m_pImpl)
380 Иначе
381   Записывает в m_pImpl значение NULL
```

<a id="sym-1683915"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 383 · function

```
boost::aux::light_function::light_function(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 383–387

```
385 Записывает в m_pImpl значение that.m_pImpl
386 Записывает в that.m_pImpl значение NULL
```

<a id="sym-1683916"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 389 · function

```
boost::aux::light_function::light_function(BOOST_RV_REF (const this_type)that)
```

AST · строки 389–393

```
391 Записывает в m_pImpl значение that.m_pImpl
392 Записывает в ((this_type&)that).m_pImpl значение NULL
```

<a id="sym-1683917"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 397 · function

```
boost::aux::light_function::light_function(FunT && fun)
```

AST · строки 397–400

```
397 Инициализирует — : m_pImpl(new impl< typename remove_cv< typename remove_reference< FunT >::type >::type >(boost::forward< FunT >(fun)))
399 Пустое тело функции.
```

<a id="sym-1683918"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 403 · function

```
boost::aux::light_function::light_function(FunT const & fun,typename boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 403–406

```
403 Инициализирует — : m_pImpl(new impl< FunT >(fun))
405 Пустое тело функции.
```

<a id="sym-1683919"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 408 · function

```
boost::aux::light_function::light_function(BOOST_RV_REF (FunT)fun,typename boost::disable_if_c<is_cv_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

Границы Ctags · строки 408–411

```
410 Пустое тело функции.
```

<a id="sym-1683920"></a>

## boost::aux::light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 416 · function

```
BOOST_CONSTEXPR boost::aux::light_function::light_function(std::nullptr_t)
```

Границы Ctags · строки 416–425

```
422 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
423   Вызывает BOOST_ASSERT(p == 0)
```

<a id="sym-1683921"></a>

## boost::aux::light_function::~light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 426 · function

```
boost::aux::light_function::~light_function()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает clear()
```

<a id="sym-1683922"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 431 · function

```
light_function & boost::aux::light_function::operator =(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 431–435

```
433 Вызывает this->swap(that)
434 Возвращает *this
```

<a id="sym-1683923"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 436 · function

```
light_function & boost::aux::light_function::operator =(BOOST_COPY_ASSIGN_REF (this_type)that)
```

Границы Ctags · строки 436–441

```
438 Объявляет — light_function tmp = static_cast< this_type const& >(that);
439 Вызывает this->swap(tmp)
440 Возвращает *this
```

<a id="sym-1683924"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 444 · function

```
light_function & boost::aux::light_function::operator =(std::nullptr_t)
```

Границы Ctags · строки 444–454

```
449 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
450   Вызывает BOOST_ASSERT(p == 0)
452 Вызывает clear()
453 Возвращает *this
```

<a id="sym-1683925"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 457 · function

```
light_function & boost::aux::light_function::operator =(FunT && fun)
```

Границы Ctags · строки 457–462

```
459 Объявляет — light_function tmp(boost::forward< FunT >(fun));
460 Вызывает this->swap(tmp)
461 Возвращает *this
```

<a id="sym-1683926"></a>

## boost::aux::light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 466 · function

```
boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,this_type &>::type boost::aux::light_function::operator =(FunT const & fun)
```

AST · строки 466–471

```
468 Объявляет — light_function tmp(fun);
469 Вызывает this->swap(tmp)
470 Возвращает *this
```

<a id="sym-1683927"></a>

## boost::aux::light_function::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 474 · function

```
result_type boost::aux::light_function::operator () (ArgsT...args) const
```

Передаёт управление m_pImpl->invoke с аргументами m_pImpl, args.... Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает m_pImpl->invoke(m_pImpl, args...)
```

<a id="sym-1683928"></a>

## boost::aux::light_function::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 481 · function

```
bool boost::aux::light_function::empty() const
```

Границы Ctags · строки 481–481

```
481 Возвращает (m_pImpl == NULL)
```

<a id="sym-1683929"></a>

## boost::aux::light_function::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 482 · function

```
void boost::aux::light_function::clear()
```

Границы Ctags · строки 482–489

```
484 Если (m_pImpl)
486   Вызывает m_pImpl->destroy(m_pImpl)
487   Записывает в m_pImpl значение NULL
```

<a id="sym-1683930"></a>

## boost::aux::light_function::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 491 · function

```
void boost::aux::light_function::swap(this_type & that)
```

AST · строки 491–496

```
493 Объявляет — impl_base* p = m_pImpl;
494 Записывает в m_pImpl значение that.m_pImpl
495 Записывает в that.m_pImpl значение p
```

<a id="sym-1683931"></a>

## boost::aux::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function.hpp, строка 508 · function

```
void boost::aux::swap(light_function<SignatureT> & left,light_function<SignatureT> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 508–511

```
510 Вызывает left.swap(right)
```

<a id="sym-1683932"></a>

## light_function::impl_base::impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 32 · function

```
light_function::impl_base::impl_base(invoke_type inv,clone_type cl,destroy_type dstr)
```

AST · строки 32–34

```
32 Инициализирует — : invoke(inv), clone(cl), destroy(dstr)
33 Пустое тело функции.
```

<a id="sym-1683933"></a>

## light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 56 · function

```
light_function::impl::impl(FunT const & fun)
```

AST · строки 56–60

```
56 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(fun)
59 Пустое тело функции.
```

<a id="sym-1683934"></a>

## light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 63 · function

```
light_function::impl::impl(FunT && fun)
```

AST · строки 63–67

```
63 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(boost::move(fun))
66 Пустое тело функции.
```

<a id="sym-1683935"></a>

## light_function::impl::destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 70 · function

```
void light_function::impl::destroy_impl(void * self)
```

AST · строки 70–73

```
72 Операция — delete static_cast< impl* >(static_cast< impl_base* >(self))
```

<a id="sym-1683936"></a>

## light_function::impl::clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 74 · function

```
impl_base * light_function::impl::clone_impl(const void * self)
```

AST · строки 74–77

```
76 Возвращает new impl(static_cast< const impl* >(static_cast< const impl_base* >(self))->m_Function)
```

<a id="sym-1683937"></a>

## light_function::impl::invoke_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 78 · function

```
result_type light_function::impl::invoke_impl(void * self BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,arg))
```

AST · строки 78–81

```
80 Возвращает static_cast< impl* >(static_cast< impl_base* >(self))->m_Function(BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), arg))
```

<a id="sym-1683938"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 91 · function

```
BOOST_CONSTEXPR light_function::light_function()
```

Границы Ctags · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1683939"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 94 · function

```
light_function::light_function(this_type const & that)
```

AST · строки 94–100

```
96 Если (that.m_pImpl)
97   Записывает в m_pImpl значение that.m_pImpl->clone(that.m_pImpl)
98 Иначе
99   Записывает в m_pImpl значение NULL
```

<a id="sym-1683940"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 102 · function

```
light_function::light_function(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 102–106

```
104 Записывает в m_pImpl значение that.m_pImpl
105 Записывает в that.m_pImpl значение NULL
```

<a id="sym-1683941"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 108 · function

```
light_function::light_function(BOOST_RV_REF (const this_type)that)
```

AST · строки 108–112

```
110 Записывает в m_pImpl значение that.m_pImpl
111 Записывает в ((this_type&)that).m_pImpl значение NULL
```

<a id="sym-1683942"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 116 · function

```
light_function::light_function(FunT && fun)
```

AST · строки 116–119

```
116 Инициализирует — : m_pImpl(new impl< typename remove_cv< typename remove_reference< FunT >::type >::type >(boost::forward< FunT >(fun)))
118 Пустое тело функции.
```

<a id="sym-1683943"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 122 · function

```
light_function::light_function(FunT const & fun,typename boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 122–125

```
122 Инициализирует — : m_pImpl(new impl< FunT >(fun))
124 Пустое тело функции.
```

<a id="sym-1683944"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 127 · function

```
light_function::light_function(BOOST_RV_REF (FunT)fun,typename boost::disable_if_c<is_cv_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

Границы Ctags · строки 127–130

```
129 Пустое тело функции.
```

<a id="sym-1683945"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 135 · function

```
BOOST_CONSTEXPR light_function::light_function(std::nullptr_t)
```

Границы Ctags · строки 135–144

```
141 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
142   Вызывает BOOST_ASSERT(p == 0)
```

<a id="sym-1683946"></a>

## light_function::~light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 145 · function

```
light_function::~light_function()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает clear()
```

<a id="sym-1683947"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 150 · function

```
light_function & light_function::operator =(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 150–154

```
152 Вызывает this->swap(that)
153 Возвращает *this
```

<a id="sym-1683948"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 155 · function

```
light_function & light_function::operator =(BOOST_COPY_ASSIGN_REF (this_type)that)
```

Границы Ctags · строки 155–160

```
157 Объявляет — light_function tmp = static_cast< this_type const& >(that);
158 Вызывает this->swap(tmp)
159 Возвращает *this
```

<a id="sym-1683949"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 163 · function

```
light_function & light_function::operator =(std::nullptr_t)
```

Границы Ctags · строки 163–173

```
168 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
169   Вызывает BOOST_ASSERT(p == 0)
171 Вызывает clear()
172 Возвращает *this
```

<a id="sym-1683950"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 176 · function

```
light_function & light_function::operator =(FunT && fun)
```

Границы Ctags · строки 176–181

```
178 Объявляет — light_function tmp(boost::forward< FunT >(fun));
179 Вызывает this->swap(tmp)
180 Возвращает *this
```

<a id="sym-1683951"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 185 · function

```
boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,this_type &>::type light_function::operator =(FunT const & fun)
```

AST · строки 185–190

```
187 Объявляет — light_function tmp(fun);
188 Вызывает this->swap(tmp)
189 Возвращает *this
```

<a id="sym-1683952"></a>

## light_function::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 193 · function

```
result_type light_function::operator () (BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,arg)) const
```

AST с фрагментами · строки 193–196

```
195 Возвращает m_pImpl->invoke(m_pImpl BOOST_PP_ENUM_TRAILING_PARAMS(BOOST_PP_ITERATION(), arg))
```

<a id="sym-1683953"></a>

## light_function::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 200 · function

```
bool light_function::empty() const
```

Границы Ctags · строки 200–200

```
200 Возвращает (m_pImpl == NULL)
```

<a id="sym-1683954"></a>

## light_function::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 201 · function

```
void light_function::clear()
```

Границы Ctags · строки 201–208

```
203 Если (m_pImpl)
205   Вызывает m_pImpl->destroy(m_pImpl)
206   Записывает в m_pImpl значение NULL
```

<a id="sym-1683955"></a>

## light_function::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 210 · function

```
void light_function::swap(this_type & that)
```

AST · строки 210–215

```
212 Объявляет — impl_base* p = m_pImpl;
213 Записывает в m_pImpl значение that.m_pImpl
214 Записывает в that.m_pImpl значение p
```

<a id="sym-1683956"></a>

## light_function::impl_base::impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 241 · function

```
light_function::impl_base::impl_base(invoke_type inv,clone_type cl,destroy_type dstr)
```

AST · строки 241–243

```
241 Инициализирует — : invoke(inv), clone(cl), destroy(dstr)
242 Пустое тело функции.
```

<a id="sym-1683957"></a>

## light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 265 · function

```
light_function::impl::impl(FunT const & fun)
```

AST · строки 265–269

```
265 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(fun)
268 Пустое тело функции.
```

<a id="sym-1683958"></a>

## light_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 272 · function

```
light_function::impl::impl(FunT && fun)
```

AST · строки 272–276

```
272 Инициализирует — : impl_base(&this_type::invoke_impl, &this_type::clone_impl, &this_type::destroy_impl), m_Function(boost::move(fun))
275 Пустое тело функции.
```

<a id="sym-1683959"></a>

## light_function::impl::destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 279 · function

```
void light_function::impl::destroy_impl(void * self)
```

AST · строки 279–282

```
281 Операция — delete static_cast< impl* >(static_cast< impl_base* >(self))
```

<a id="sym-1683960"></a>

## light_function::impl::clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 283 · function

```
impl_base * light_function::impl::clone_impl(const void * self)
```

AST · строки 283–286

```
285 Возвращает new impl(static_cast< const impl* >(static_cast< const impl_base* >(self))->m_Function)
```

<a id="sym-1683961"></a>

## light_function::impl::invoke_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 287 · function

```
result_type light_function::impl::invoke_impl(void * self BOOST_PP_ENUM_TRAILING_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,arg))
```

AST · строки 287–290

```
289 Вызывает static_cast< impl* >(static_cast< impl_base* >(self))->m_Function(BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), arg))
```

<a id="sym-1683962"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 300 · function

```
BOOST_CONSTEXPR light_function::light_function()
```

Границы Ctags · строки 300–302

```
301 Пустое тело функции.
```

<a id="sym-1683963"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 303 · function

```
light_function::light_function(this_type const & that)
```

AST · строки 303–309

```
305 Если (that.m_pImpl)
306   Записывает в m_pImpl значение that.m_pImpl->clone(that.m_pImpl)
307 Иначе
308   Записывает в m_pImpl значение NULL
```

<a id="sym-1683964"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 310 · function

```
light_function::light_function(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 310–314

```
312 Записывает в m_pImpl значение that.m_pImpl
313 Записывает в that.m_pImpl значение NULL
```

<a id="sym-1683965"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 316 · function

```
light_function::light_function(BOOST_RV_REF (const this_type)that)
```

AST · строки 316–320

```
318 Записывает в m_pImpl значение that.m_pImpl
319 Записывает в ((this_type&)that).m_pImpl значение NULL
```

<a id="sym-1683966"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 324 · function

```
light_function::light_function(FunT && fun)
```

AST · строки 324–327

```
324 Инициализирует — : m_pImpl(new impl< typename remove_cv< typename remove_reference< FunT >::type >::type >(boost::forward< FunT >(fun)))
326 Пустое тело функции.
```

<a id="sym-1683967"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 330 · function

```
light_function::light_function(FunT const & fun,typename boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 330–333

```
330 Инициализирует — : m_pImpl(new impl< FunT >(fun))
332 Пустое тело функции.
```

<a id="sym-1683968"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 335 · function

```
light_function::light_function(BOOST_RV_REF (FunT)fun,typename boost::disable_if_c<is_cv_same<FunT,this_type>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

Границы Ctags · строки 335–338

```
337 Пустое тело функции.
```

<a id="sym-1683969"></a>

## light_function::light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 343 · function

```
BOOST_CONSTEXPR light_function::light_function(std::nullptr_t)
```

Границы Ctags · строки 343–352

```
349 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
350   Вызывает BOOST_ASSERT(p == 0)
```

<a id="sym-1683970"></a>

## light_function::~light_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 353 · function

```
light_function::~light_function()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает clear()
```

<a id="sym-1683971"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 358 · function

```
light_function & light_function::operator =(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 358–362

```
360 Вызывает this->swap(that)
361 Возвращает *this
```

<a id="sym-1683972"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 363 · function

```
light_function & light_function::operator =(BOOST_COPY_ASSIGN_REF (this_type)that)
```

Границы Ctags · строки 363–368

```
365 Объявляет — light_function tmp = static_cast< this_type const& >(that);
366 Вызывает this->swap(tmp)
367 Возвращает *this
```

<a id="sym-1683973"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 371 · function

```
light_function & light_function::operator =(std::nullptr_t)
```

Границы Ctags · строки 371–381

```
376 Ветка препроцессора — #if defined(BOOST_NO_CXX11_NULLPTR)
377   Вызывает BOOST_ASSERT(p == 0)
379 Вызывает clear()
380 Возвращает *this
```

<a id="sym-1683974"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 384 · function

```
light_function & light_function::operator =(FunT && fun)
```

Границы Ctags · строки 384–389

```
386 Объявляет — light_function tmp(boost::forward< FunT >(fun));
387 Вызывает this->swap(tmp)
388 Возвращает *this
```

<a id="sym-1683975"></a>

## light_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 393 · function

```
boost::disable_if_c<is_rv_or_same<FunT,this_type>::value,this_type &>::type light_function::operator =(FunT const & fun)
```

AST · строки 393–398

```
395 Объявляет — light_function tmp(fun);
396 Вызывает this->swap(tmp)
397 Возвращает *this
```

<a id="sym-1683976"></a>

## light_function::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 401 · function

```
result_type light_function::operator () (BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,arg)) const
```

AST с фрагментами · строки 401–404

```
403 Вызывает m_pImpl->invoke(m_pImpl BOOST_PP_ENUM_TRAILING_PARAMS(BOOST_PP_ITERATION(), arg))
```

<a id="sym-1683977"></a>

## light_function::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 408 · function

```
bool light_function::empty() const
```

Границы Ctags · строки 408–408

```
408 Возвращает (m_pImpl == NULL)
```

<a id="sym-1683978"></a>

## light_function::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 409 · function

```
void light_function::clear()
```

Границы Ctags · строки 409–416

```
411 Если (m_pImpl)
413   Вызывает m_pImpl->destroy(m_pImpl)
414   Записывает в m_pImpl значение NULL
```

<a id="sym-1683979"></a>

## light_function::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_function_pp.hpp, строка 418 · function

```
void light_function::swap(this_type & that)
```

AST · строки 418–423

```
420 Объявляет — impl_base* p = m_pImpl;
421 Записывает в m_pImpl значение that.m_pImpl
422 Записывает в that.m_pImpl значение p
```

<a id="sym-1683980"></a>

## boost::aux::light_rw_mutex::light_rw_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 53 · function

```
boost::aux::light_rw_mutex::light_rw_mutex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK)
```

Передаёт управление boost::winapi::InitializeSRWLock с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает boost::winapi::InitializeSRWLock(&m_Mutex)
```

<a id="sym-1683981"></a>

## boost::aux::light_rw_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 57 · function

```
void boost::aux::light_rw_mutex::lock_shared()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK)
```

Передаёт управление boost::winapi::AcquireSRWLockShared с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает boost::winapi::AcquireSRWLockShared(&m_Mutex)
```

<a id="sym-1683982"></a>

## boost::aux::light_rw_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 61 · function

```
void boost::aux::light_rw_mutex::unlock_shared()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK)
```

Передаёт управление boost::winapi::ReleaseSRWLockShared с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает boost::winapi::ReleaseSRWLockShared(&m_Mutex)
```

<a id="sym-1683983"></a>

## boost::aux::light_rw_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 65 · function

```
void boost::aux::light_rw_mutex::lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK)
```

Передаёт управление boost::winapi::AcquireSRWLockExclusive с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает boost::winapi::AcquireSRWLockExclusive(&m_Mutex)
```

<a id="sym-1683984"></a>

## boost::aux::light_rw_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 69 · function

```
void boost::aux::light_rw_mutex::unlock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK)
```

Передаёт управление boost::winapi::ReleaseSRWLockExclusive с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает boost::winapi::ReleaseSRWLockExclusive(&m_Mutex)
```

<a id="sym-1683985"></a>

## boost::aux::light_rw_mutex::light_rw_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 101 · function

```
boost::aux::light_rw_mutex::light_rw_mutex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK) → #elif defined(BOOST_LOG_LWRWMUTEX_USE_PTHREAD)
```

Передаёт управление pthread_rwlock_init с аргументами &m_Mutex, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает pthread_rwlock_init(&m_Mutex, NULL)
```

<a id="sym-1683986"></a>

## boost::aux::light_rw_mutex::~light_rw_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 105 · function

```
boost::aux::light_rw_mutex::~light_rw_mutex()
```

Передаёт управление pthread_rwlock_destroy с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает pthread_rwlock_destroy(&m_Mutex)
```

<a id="sym-1683987"></a>

## boost::aux::light_rw_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 109 · function

```
void boost::aux::light_rw_mutex::lock_shared()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK) → #elif defined(BOOST_LOG_LWRWMUTEX_USE_PTHREAD)
```

Передаёт управление pthread_rwlock_rdlock с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает pthread_rwlock_rdlock(&m_Mutex)
```

<a id="sym-1683988"></a>

## boost::aux::light_rw_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 113 · function

```
void boost::aux::light_rw_mutex::unlock_shared()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK) → #elif defined(BOOST_LOG_LWRWMUTEX_USE_PTHREAD)
```

Передаёт управление pthread_rwlock_unlock с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает pthread_rwlock_unlock(&m_Mutex)
```

<a id="sym-1683989"></a>

## boost::aux::light_rw_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 117 · function

```
void boost::aux::light_rw_mutex::lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK) → #elif defined(BOOST_LOG_LWRWMUTEX_USE_PTHREAD)
```

Передаёт управление pthread_rwlock_wrlock с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает pthread_rwlock_wrlock(&m_Mutex)
```

<a id="sym-1683990"></a>

## boost::aux::light_rw_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 121 · function

```
void boost::aux::light_rw_mutex::unlock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LOG_DETAIL_LIGHT_RW_MUTEX_HPP_INCLUDED_
#ifndef BOOST_LOG_NO_THREADS
#if defined(BOOST_LOG_LWRWMUTEX_USE_SRWLOCK) → #elif defined(BOOST_LOG_LWRWMUTEX_USE_PTHREAD)
```

Передаёт управление pthread_rwlock_unlock с аргументами &m_Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает pthread_rwlock_unlock(&m_Mutex)
```

<a id="sym-1683991"></a>

## boost::aux::light_rw_mutex::light_rw_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 151 · prototype

```
BOOST_LOG_API boost::aux::light_rw_mutex::light_rw_mutex()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1684.md#sym-1683980) · [вариант 2](symbols-1684.md#sym-1683985)

<a id="sym-1683992"></a>

## boost::aux::light_rw_mutex::~light_rw_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 152 · prototype

```
BOOST_LOG_API boost::aux::light_rw_mutex::~light_rw_mutex()
```

[Разбор связанной реализации](symbols-1684.md#sym-1683986)

<a id="sym-1683993"></a>

## boost::aux::light_rw_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 153 · prototype

```
BOOST_LOG_API void boost::aux::light_rw_mutex::lock_shared()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1684.md#sym-1683981) · [вариант 2](symbols-1684.md#sym-1683987)

<a id="sym-1683994"></a>

## boost::aux::light_rw_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 154 · prototype

```
BOOST_LOG_API void boost::aux::light_rw_mutex::unlock_shared()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1684.md#sym-1683982) · [вариант 2](symbols-1684.md#sym-1683988)

<a id="sym-1683995"></a>

## boost::aux::light_rw_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 155 · prototype

```
BOOST_LOG_API void boost::aux::light_rw_mutex::lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1684.md#sym-1683983) · [вариант 2](symbols-1684.md#sym-1683989)

<a id="sym-1683996"></a>

## boost::aux::light_rw_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/light_rw_mutex.hpp, строка 156 · prototype

```
BOOST_LOG_API void boost::aux::light_rw_mutex::unlock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1684.md#sym-1683984) · [вариант 2](symbols-1684.md#sym-1683990)

<a id="sym-1683997"></a>

## boost::aux::locking_ptr::locking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 60 · function

```
boost::aux::locking_ptr::locking_ptr()
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1683998"></a>

## boost::aux::locking_ptr::locking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 64 · function

```
boost::aux::locking_ptr::locking_ptr(shared_ptr<element_type> const & p,lockable_type & l)
```

AST · строки 64–67

```
64 Инициализирует — : m_pElement(p), m_pLock(&l)
66 Вызывает m_pLock->lock()
```

<a id="sym-1683999"></a>

## boost::aux::locking_ptr::locking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 69 · function

```
boost::aux::locking_ptr::locking_ptr(shared_ptr<element_type> const & p,lockable_type & l,std::try_to_lock_t)
```

AST · строки 69–76

```
69 Инициализирует — : m_pElement(p), m_pLock(&l)
71 Если (!m_pLock->try_lock())
73   Вызывает m_pElement.reset()
74   Записывает в m_pLock значение NULL
```

<a id="sym-1684000"></a>

## boost::aux::locking_ptr::locking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 78 · function

```
boost::aux::locking_ptr::locking_ptr(locking_ptr const & that)
```

AST · строки 78–82

```
78 Инициализирует — : m_pElement(that.m_pElement), m_pLock(that.m_pLock)
80 Если (m_pLock)
81   Вызывает m_pLock->lock()
```

