# Записи 1757001–1758000

[По модулям](README.md) · [Предыдущий том](symbols-1757.md) · [Следующий том](symbols-1759.md)

<a id="sym-1757001"></a>

## boost::concurrent::queue_back_view::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 51 · function

```
queue_op_status boost::concurrent::queue_back_view::wait_push(const value_type & x)
```

Возвращает результат queue->wait_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает queue->wait_push(x)
```

<a id="sym-1757002"></a>

## boost::concurrent::queue_back_view::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 53 · function

```
void boost::concurrent::queue_back_view::push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 53–53

```
53 Вызывает queue->push(boost::move(x))
```

<a id="sym-1757003"></a>

## boost::concurrent::queue_back_view::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 54 · function

```
queue_op_status boost::concurrent::queue_back_view::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 54–54

```
54 Возвращает queue->try_push(boost::move(x))
```

<a id="sym-1757004"></a>

## boost::concurrent::queue_back_view::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 55 · function

```
queue_op_status boost::concurrent::queue_back_view::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 55–55

```
55 Возвращает queue->nonblocking_push(boost::move(x))
```

<a id="sym-1757005"></a>

## boost::concurrent::queue_back_view::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 56 · function

```
queue_op_status boost::concurrent::queue_back_view::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 56–56

```
56 Возвращает queue->wait_push(boost::move(x))
```

<a id="sym-1757006"></a>

## boost::concurrent::queue_front_view::queue_front_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 68 · function

```
boost::concurrent::queue_front_view::queue_front_view(Queue & q)
```

AST · строки 68–68

```
68 Инициализирует — : queue(&q)
68 Пустое тело функции.
```

<a id="sym-1757007"></a>

## boost::concurrent::queue_front_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 71 · function

```
bool boost::concurrent::queue_front_view::empty() const
```

Возвращает результат queue->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает queue->empty()
```

<a id="sym-1757008"></a>

## boost::concurrent::queue_front_view::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 72 · function

```
bool boost::concurrent::queue_front_view::full() const
```

Возвращает результат queue->full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает queue->full()
```

<a id="sym-1757009"></a>

## boost::concurrent::queue_front_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 73 · function

```
size_type boost::concurrent::queue_front_view::size() const
```

Возвращает результат queue->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает queue->size()
```

<a id="sym-1757010"></a>

## boost::concurrent::queue_front_view::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 74 · function

```
bool boost::concurrent::queue_front_view::closed() const
```

Возвращает результат queue->closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает queue->closed()
```

<a id="sym-1757011"></a>

## boost::concurrent::queue_front_view::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 77 · function

```
void boost::concurrent::queue_front_view::close()
```

Передаёт управление queue->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает queue->close()
```

<a id="sym-1757012"></a>

## boost::concurrent::queue_front_view::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 79 · function

```
void boost::concurrent::queue_front_view::pull(value_type & x)
```

Передаёт управление queue->pull с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает queue->pull(x)
```

<a id="sym-1757013"></a>

## boost::concurrent::queue_front_view::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 81 · function

```
value_type boost::concurrent::queue_front_view::pull()
```

Возвращает результат queue->pull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает queue->pull()
```

<a id="sym-1757014"></a>

## boost::concurrent::queue_front_view::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 83 · function

```
queue_op_status boost::concurrent::queue_front_view::try_pull(value_type & x)
```

Возвращает результат queue->try_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает queue->try_pull(x)
```

<a id="sym-1757015"></a>

## boost::concurrent::queue_front_view::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 85 · function

```
queue_op_status boost::concurrent::queue_front_view::nonblocking_pull(value_type & x)
```

Возвращает результат queue->nonblocking_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает queue->nonblocking_pull(x)
```

<a id="sym-1757016"></a>

## boost::concurrent::queue_front_view::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 87 · function

```
queue_op_status boost::concurrent::queue_front_view::wait_pull(value_type & x)
```

Возвращает результат queue->wait_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает queue->wait_pull(x)
```

<a id="sym-1757017"></a>

## boost::concurrent::queue_back::queue_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 104 · function

```
boost::concurrent::queue_back::queue_back(queue_base<T> & q)
```

AST · строки 104–104

```
104 Инициализирует — : base_type(q)
104 Пустое тело функции.
```

<a id="sym-1757018"></a>

## boost::concurrent::queue_front::queue_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 110 · function

```
boost::concurrent::queue_front::queue_front(queue_base<T> & q)
```

AST · строки 110–110

```
110 Инициализирует — : base_type(q)
110 Пустое тело функции.
```

<a id="sym-1757019"></a>

## boost::concurrent::sync_bounded_queue::sync_bounded_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 40 · prototype

```
sync_bounded_queue boost::concurrent::sync_bounded_queue::sync_bounded_queue(size_type max_elems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757020"></a>

## boost::concurrent::sync_bounded_queue::sync_bounded_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 42 · prototype

```
boost::concurrent::sync_bounded_queue::sync_bounded_queue(size_type max_elems,Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757021"></a>

## boost::concurrent::sync_bounded_queue::~sync_bounded_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 43 · prototype

```
boost::concurrent::sync_bounded_queue::~sync_bounded_queue()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757087)

<a id="sym-1757022"></a>

## boost::concurrent::sync_bounded_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 46 · prototype

```
bool boost::concurrent::sync_bounded_queue::empty() const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757091)

Комментарий исходника

```
Observers
```

<a id="sym-1757023"></a>

## boost::concurrent::sync_bounded_queue::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 47 · prototype

```
bool boost::concurrent::sync_bounded_queue::full() const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757092)

<a id="sym-1757024"></a>

## boost::concurrent::sync_bounded_queue::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 48 · prototype

```
size_type boost::concurrent::sync_bounded_queue::capacity() const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757093)

<a id="sym-1757025"></a>

## boost::concurrent::sync_bounded_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 49 · prototype

```
size_type boost::concurrent::sync_bounded_queue::size() const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757094)

<a id="sym-1757026"></a>

## boost::concurrent::sync_bounded_queue::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 50 · prototype

```
bool boost::concurrent::sync_bounded_queue::closed() const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757089)

<a id="sym-1757027"></a>

## boost::concurrent::sync_bounded_queue::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 53 · prototype

```
void boost::concurrent::sync_bounded_queue::close()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757088)

Комментарий исходника

```
Modifiers
```

<a id="sym-1757028"></a>

## boost::concurrent::sync_bounded_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 56 · prototype

```
void boost::concurrent::sync_bounded_queue::push(const value_type & x)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1757029"></a>

## boost::concurrent::sync_bounded_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 57 · prototype

```
void boost::concurrent::sync_bounded_queue::push(BOOST_THREAD_RV_REF (value_type)x)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1757030"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 58 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_push(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757031"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 59 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757032"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 60 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_push(no_block_tag,const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757033"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 61 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_push(no_block_tag,BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757034"></a>

## boost::concurrent::sync_bounded_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 63 · prototype

```
void boost::concurrent::sync_bounded_queue::push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757035"></a>

## boost::concurrent::sync_bounded_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 64 · prototype

```
void boost::concurrent::sync_bounded_queue::push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757036"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 65 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1758.md#sym-1757120) · [строка 682](symbols-1758.md#sym-1757131)

<a id="sym-1757037"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 66 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1758.md#sym-1757120) · [строка 682](symbols-1758.md#sym-1757131)

<a id="sym-1757038"></a>

## boost::concurrent::sync_bounded_queue::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 67 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::nonblocking_push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757039"></a>

## boost::concurrent::sync_bounded_queue::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 68 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::nonblocking_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757040"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 69 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757041"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 70 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757042"></a>

## boost::concurrent::sync_bounded_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 74 · prototype

```
void boost::concurrent::sync_bounded_queue::pull(value_type &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 329](symbols-1758.md#sym-1757095)

<a id="sym-1757043"></a>

## boost::concurrent::sync_bounded_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 76 · prototype

```
value_type boost::concurrent::sync_bounded_queue::pull()
```

Употребления имени в той же области · [строка 329](symbols-1758.md#sym-1757095)

Комментарий исходника

```
enable_if is_nothrow_copy_movable<value_type>
```

<a id="sym-1757044"></a>

## boost::concurrent::sync_bounded_queue::ptr_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 77 · prototype

```
shared_ptr<ValueType> boost::concurrent::sync_bounded_queue::ptr_pull()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757108)

<a id="sym-1757045"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 78 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_pull(value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757046"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 79 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_pull(no_block_tag,value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757047"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 80 · prototype

```
shared_ptr<ValueType> boost::concurrent::sync_bounded_queue::try_pull()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757101)

<a id="sym-1757048"></a>

## boost::concurrent::sync_bounded_queue::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 82 · prototype

```
void boost::concurrent::sync_bounded_queue::pull_front(value_type &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 358](symbols-1758.md#sym-1757098) · [строка 490](symbols-1758.md#sym-1757111)

<a id="sym-1757049"></a>

## boost::concurrent::sync_bounded_queue::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 84 · prototype

```
value_type boost::concurrent::sync_bounded_queue::pull_front()
```

Употребления имени в той же области · [строка 358](symbols-1758.md#sym-1757098) · [строка 490](symbols-1758.md#sym-1757111)

Комментарий исходника

```
enable_if is_nothrow_copy_movable<value_type>
```

<a id="sym-1757050"></a>

## boost::concurrent::sync_bounded_queue::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 85 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::try_pull_front(value_type &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 396](symbols-1758.md#sym-1757102)

<a id="sym-1757051"></a>

## boost::concurrent::sync_bounded_queue::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 86 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::nonblocking_pull_front(value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757052"></a>

## boost::concurrent::sync_bounded_queue::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 88 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_pull_front(ValueType & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757112)

<a id="sym-1757053"></a>

## boost::concurrent::sync_bounded_queue::inc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 102 · function

```
size_type boost::concurrent::sync_bounded_queue::inc(size_type idx) const
```

AST · строки 102–105

```
104 Возвращает (idx + 1) % capacity_
```

<a id="sym-1757054"></a>

## boost::concurrent::sync_bounded_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 107 · function

```
bool boost::concurrent::sync_bounded_queue::empty(unique_lock<mutex> &) const
```

Результат определяет оператор == для левого операнда in_ и правого операнда out_.

AST · строки 107–110

```
109 Возвращает in_ == out_
```

<a id="sym-1757055"></a>

## boost::concurrent::sync_bounded_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 111 · function

```
bool boost::concurrent::sync_bounded_queue::empty(lock_guard<mutex> &) const
```

Результат определяет оператор == для левого операнда in_ и правого операнда out_.

AST · строки 111–114

```
113 Возвращает in_ == out_
```

<a id="sym-1757056"></a>

## boost::concurrent::sync_bounded_queue::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 115 · function

```
bool boost::concurrent::sync_bounded_queue::full(unique_lock<mutex> &) const
```

AST · строки 115–118

```
117 Возвращает (inc(in_) == out_)
```

<a id="sym-1757057"></a>

## boost::concurrent::sync_bounded_queue::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 119 · function

```
bool boost::concurrent::sync_bounded_queue::full(lock_guard<mutex> &) const
```

AST · строки 119–122

```
121 Возвращает (inc(in_) == out_)
```

<a id="sym-1757058"></a>

## boost::concurrent::sync_bounded_queue::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 123 · function

```
size_type boost::concurrent::sync_bounded_queue::capacity(lock_guard<mutex> &) const
```

AST · строки 123–126

```
125 Возвращает capacity_-1
```

<a id="sym-1757059"></a>

## boost::concurrent::sync_bounded_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 127 · function

```
size_type boost::concurrent::sync_bounded_queue::size(lock_guard<mutex> & lk) const
```

AST · строки 127–131

```
129 Если (full(lk))
129   Возвращает capacity(lk)
130 Возвращает ((in_+capacity(lk)-out_) % capacity(lk))
```

<a id="sym-1757060"></a>

## boost::concurrent::sync_bounded_queue::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 133 · prototype

```
void boost::concurrent::sync_bounded_queue::throw_if_closed(unique_lock<mutex> &)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757103)

<a id="sym-1757061"></a>

## boost::concurrent::sync_bounded_queue::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 134 · prototype

```
bool boost::concurrent::sync_bounded_queue::closed(unique_lock<mutex> &) const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757090)

<a id="sym-1757062"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 137 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_pull(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757063"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 138 · prototype

```
shared_ptr<value_type> boost::concurrent::sync_bounded_queue::try_pull(unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757064"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 139 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_push(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757065"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 140 · prototype

```
bool boost::concurrent::sync_bounded_queue::try_push(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757066"></a>

## boost::concurrent::sync_bounded_queue::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 142 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::try_pull_front(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 396](symbols-1758.md#sym-1757102)

<a id="sym-1757067"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 143 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1758.md#sym-1757120) · [строка 682](symbols-1758.md#sym-1757131)

<a id="sym-1757068"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 144 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1758.md#sym-1757120) · [строка 682](symbols-1758.md#sym-1757131)

<a id="sym-1757069"></a>

## boost::concurrent::sync_bounded_queue::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 146 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_pull_front(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757070"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 147 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757071"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 148 · prototype

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757072"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 150 · prototype

```
void boost::concurrent::sync_bounded_queue::wait_until_not_empty(unique_lock<mutex> & lk)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757104)

<a id="sym-1757073"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 151 · prototype

```
void boost::concurrent::sync_bounded_queue::wait_until_not_empty(unique_lock<mutex> & lk,bool &)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757105)

<a id="sym-1757074"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 152 · prototype

```
size_type boost::concurrent::sync_bounded_queue::wait_until_not_full(unique_lock<mutex> & lk)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757121)

<a id="sym-1757075"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 153 · prototype

```
size_type boost::concurrent::sync_bounded_queue::wait_until_not_full(unique_lock<mutex> & lk,bool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757076"></a>

## boost::concurrent::sync_bounded_queue::notify_not_empty_if_needed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 156 · function

```
void boost::concurrent::sync_bounded_queue::notify_not_empty_if_needed(unique_lock<mutex> & lk)
```

AST · строки 156–164

```
158 Если (waiting_empty_ > 0)
160   Операция — --waiting_empty_
161   Вызывает lk.unlock()
162   Вызывает not_empty_.notify_one()
```

<a id="sym-1757077"></a>

## boost::concurrent::sync_bounded_queue::notify_not_full_if_needed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 165 · function

```
void boost::concurrent::sync_bounded_queue::notify_not_full_if_needed(unique_lock<mutex> & lk)
```

AST · строки 165–173

```
167 Если (waiting_full_ > 0)
169   Операция — --waiting_full_
170   Вызывает lk.unlock()
171   Вызывает not_full_.notify_one()
```

<a id="sym-1757078"></a>

## boost::concurrent::sync_bounded_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 176 · function

```
void boost::concurrent::sync_bounded_queue::pull(value_type & elem,unique_lock<mutex> & lk)
```

AST · строки 176–181

```
178 Записывает в elem значение boost::move(data_[out_])
179 Записывает в out_ значение inc(out_)
180 Вызывает notify_not_full_if_needed(lk)
```

<a id="sym-1757079"></a>

## boost::concurrent::sync_bounded_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 182 · function

```
value_type boost::concurrent::sync_bounded_queue::pull(unique_lock<mutex> & lk)
```

AST · строки 182–188

```
184 Объявляет — value_type elem = boost::move(data_[out_]);
185 Записывает в out_ значение inc(out_)
186 Вызывает notify_not_full_if_needed(lk)
187 Возвращает boost::move(elem)
```

<a id="sym-1757080"></a>

## boost::concurrent::sync_bounded_queue::ptr_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 189 · function

```
boost::shared_ptr<value_type> boost::concurrent::sync_bounded_queue::ptr_pull(unique_lock<mutex> & lk)
```

AST · строки 189–195

```
191 Объявляет — shared_ptr<value_type> res = make_shared<value_type>(boost::move(data_[out_]));
192 Записывает в out_ значение inc(out_)
193 Вызывает notify_not_full_if_needed(lk)
194 Возвращает res
```

<a id="sym-1757081"></a>

## boost::concurrent::sync_bounded_queue::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 197 · function

```
void boost::concurrent::sync_bounded_queue::pull_front(value_type & elem,unique_lock<mutex> & lk)
```

AST · строки 197–202

```
199 Записывает в elem значение boost::move(data_[out_])
200 Записывает в out_ значение inc(out_)
201 Вызывает notify_not_full_if_needed(lk)
```

<a id="sym-1757082"></a>

## boost::concurrent::sync_bounded_queue::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 203 · function

```
value_type boost::concurrent::sync_bounded_queue::pull_front(unique_lock<mutex> & lk)
```

AST · строки 203–209

```
205 Объявляет — value_type elem = boost::move(data_[out_]);
206 Записывает в out_ значение inc(out_)
207 Вызывает notify_not_full_if_needed(lk)
208 Возвращает boost::move(elem)
```

<a id="sym-1757083"></a>

## boost::concurrent::sync_bounded_queue::set_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 211 · function

```
void boost::concurrent::sync_bounded_queue::set_in(size_type in,unique_lock<mutex> & lk)
```

AST · строки 211–215

```
213 Записывает в in_ значение in
214 Вызывает notify_not_empty_if_needed(lk)
```

<a id="sym-1757084"></a>

## boost::concurrent::sync_bounded_queue::push_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 217 · function

```
void boost::concurrent::sync_bounded_queue::push_at(const value_type & elem,size_type in_p_1,unique_lock<mutex> & lk)
```

AST · строки 217–221

```
219 Записывает в data_[in_] значение elem
220 Вызывает set_in(in_p_1, lk)
```

<a id="sym-1757085"></a>

## boost::concurrent::sync_bounded_queue::push_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 223 · function

```
void boost::concurrent::sync_bounded_queue::push_at(BOOST_THREAD_RV_REF (value_type)elem,size_type in_p_1,unique_lock<mutex> & lk)
```

AST · строки 223–227

```
225 Записывает в data_[in_] значение boost::move(elem)
226 Вызывает set_in(in_p_1, lk)
```

<a id="sym-1757086"></a>

## boost::concurrent::sync_bounded_queue::sync_bounded_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 231 · function

```
boost::concurrent::sync_bounded_queue::sync_bounded_queue(typename sync_bounded_queue<ValueType>::size_type max_elems)
```

AST · строки 231–236

```
231 Инициализирует — : waiting_full_(0), waiting_empty_(0), data_(new value_type[max_elems + 1]), in_(0), out_(0), capacity_(max_elems + 1), closed_(false)
235 Вызывает BOOST_ASSERT_MSG(max_elems >= 1, "number of elements must be > 1")
```

<a id="sym-1757087"></a>

## boost::concurrent::sync_bounded_queue::~sync_bounded_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 265 · function

```
boost::concurrent::sync_bounded_queue::~sync_bounded_queue()
```

AST · строки 265–268

```
267 Операция — delete[] data_
```

<a id="sym-1757088"></a>

## boost::concurrent::sync_bounded_queue::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 271 · function

```
void boost::concurrent::sync_bounded_queue::close()
```

AST · строки 271–279

```
274 Объявляет — lock_guard<mutex> lk(mtx_);
275 Записывает в closed_ значение true
277 Вызывает not_empty_.notify_all()
278 Вызывает not_full_.notify_all()
```

<a id="sym-1757089"></a>

## boost::concurrent::sync_bounded_queue::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 282 · function

```
bool boost::concurrent::sync_bounded_queue::closed() const
```

AST · строки 282–286

```
284 Объявляет — lock_guard<mutex> lk(mtx_);
285 Возвращает closed_
```

<a id="sym-1757090"></a>

## boost::concurrent::sync_bounded_queue::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 288 · function

```
bool boost::concurrent::sync_bounded_queue::closed(unique_lock<mutex> &) const
```

AST · строки 288–291

```
290 Возвращает closed_
```

<a id="sym-1757091"></a>

## boost::concurrent::sync_bounded_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 294 · function

```
bool boost::concurrent::sync_bounded_queue::empty() const
```

AST · строки 294–298

```
296 Объявляет — lock_guard<mutex> lk(mtx_);
297 Возвращает empty(lk)
```

<a id="sym-1757092"></a>

## boost::concurrent::sync_bounded_queue::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 300 · function

```
bool boost::concurrent::sync_bounded_queue::full() const
```

AST · строки 300–304

```
302 Объявляет — lock_guard<mutex> lk(mtx_);
303 Возвращает full(lk)
```

<a id="sym-1757093"></a>

## boost::concurrent::sync_bounded_queue::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 307 · function

```
sync_bounded_queue<ValueType>::size_type boost::concurrent::sync_bounded_queue::capacity() const
```

AST · строки 307–311

```
309 Объявляет — lock_guard<mutex> lk(mtx_);
310 Возвращает capacity(lk)
```

<a id="sym-1757094"></a>

## boost::concurrent::sync_bounded_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 314 · function

```
sync_bounded_queue<ValueType>::size_type boost::concurrent::sync_bounded_queue::size() const
```

AST · строки 314–318

```
316 Объявляет — lock_guard<mutex> lk(mtx_);
317 Возвращает size(lk)
```

<a id="sym-1757095"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 322 · function

```
bool boost::concurrent::sync_bounded_queue::try_pull(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 322–331

```
324 Если (empty(lk))
326   Вызывает throw_if_closed(lk)
327   Возвращает false
329 Вызывает pull(elem, lk)
330 Возвращает true
```

<a id="sym-1757096"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 333 · function

```
shared_ptr<ValueType> boost::concurrent::sync_bounded_queue::try_pull(unique_lock<mutex> & lk)
```

AST · строки 333–341

```
335 Если (empty(lk))
337   Вызывает throw_if_closed(lk)
338   Возвращает shared_ptr<ValueType>()
340 Возвращает ptr_pull(lk)
```

<a id="sym-1757097"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 343 · function

```
bool boost::concurrent::sync_bounded_queue::try_pull(ValueType & elem)
```

AST · строки 343–347

```
345 Объявляет — unique_lock<mutex> lk(mtx_);
346 Возвращает try_pull(elem, lk)
```

<a id="sym-1757098"></a>

## boost::concurrent::sync_bounded_queue::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 351 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::try_pull_front(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 351–360

```
353 Если (empty(lk))
355   Если (closed(lk))
355     Возвращает queue_op_status::closed
356   Возвращает queue_op_status::empty
358 Вызывает pull_front(elem, lk)
359 Возвращает queue_op_status::success
```

<a id="sym-1757099"></a>

## boost::concurrent::sync_bounded_queue::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 363 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::try_pull_front(ValueType & elem)
```

AST · строки 363–367

```
365 Объявляет — unique_lock<mutex> lk(mtx_);
366 Возвращает try_pull_front(elem, lk)
```

<a id="sym-1757100"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 371 · function

```
bool boost::concurrent::sync_bounded_queue::try_pull(no_block_tag,ValueType & elem)
```

AST · строки 371–379

```
373 Объявляет — unique_lock<mutex> lk(mtx_, try_to_lock);
374 Если (!lk.owns_lock())
376   Возвращает false
378 Возвращает try_pull(elem, lk)
```

<a id="sym-1757101"></a>

## boost::concurrent::sync_bounded_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 381 · function

```
boost::shared_ptr<ValueType> boost::concurrent::sync_bounded_queue::try_pull()
```

AST · строки 381–385

```
383 Объявляет — unique_lock<mutex> lk(mtx_);
384 Возвращает try_pull(lk)
```

<a id="sym-1757102"></a>

## boost::concurrent::sync_bounded_queue::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 389 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::nonblocking_pull_front(ValueType & elem)
```

AST · строки 389–397

```
391 Объявляет — unique_lock<mutex> lk(mtx_, try_to_lock);
392 Если (!lk.owns_lock())
394   Возвращает queue_op_status::busy
396 Возвращает try_pull_front(elem, lk)
```

<a id="sym-1757103"></a>

## boost::concurrent::sync_bounded_queue::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 400 · function

```
void boost::concurrent::sync_bounded_queue::throw_if_closed(unique_lock<mutex> &)
```

AST · строки 400–406

```
402 Если (closed_)
404   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
```

<a id="sym-1757104"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 409 · function

```
void boost::concurrent::sync_bounded_queue::wait_until_not_empty(unique_lock<mutex> & lk)
```

AST · строки 409–418

```
411 Цикл — for (;;)
413   Если (out_ != in_)
413     Выходит из ближайшего цикла или switch — break;
414   Вызывает throw_if_closed(lk)
415   Операция — ++waiting_empty_
416   Вызывает not_empty_.wait(lk)
```

<a id="sym-1757105"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 420 · function

```
void boost::concurrent::sync_bounded_queue::wait_until_not_empty(unique_lock<mutex> & lk,bool & closed)
```

AST · строки 420–429

```
422 Цикл — for (;;)
424   Если (out_ != in_)
424     Выходит из ближайшего цикла или switch — break;
425   Если (closed_)
425     Записывает в closed значение true
425     Завершает вызов без значения
426   Операция — ++waiting_empty_
427   Вызывает not_empty_.wait(lk)
```

<a id="sym-1757106"></a>

## boost::concurrent::sync_bounded_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 433 · function

```
void boost::concurrent::sync_bounded_queue::pull(ValueType & elem)
```

AST · строки 433–438

```
435 Объявляет — unique_lock<mutex> lk(mtx_);
436 Вызывает wait_until_not_empty(lk)
437 Вызывает pull(elem, lk)
```

<a id="sym-1757107"></a>

## boost::concurrent::sync_bounded_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 450 · function

```
ValueType boost::concurrent::sync_bounded_queue::pull()
```

AST · строки 450–455

```
452 Объявляет — unique_lock<mutex> lk(mtx_);
453 Вызывает wait_until_not_empty(lk)
454 Возвращает pull(lk)
```

<a id="sym-1757108"></a>

## boost::concurrent::sync_bounded_queue::ptr_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 457 · function

```
boost::shared_ptr<ValueType> boost::concurrent::sync_bounded_queue::ptr_pull()
```

AST · строки 457–462

```
459 Объявляет — unique_lock<mutex> lk(mtx_);
460 Вызывает wait_until_not_empty(lk)
461 Возвращает ptr_pull(lk)
```

<a id="sym-1757109"></a>

## boost::concurrent::sync_bounded_queue::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 467 · function

```
void boost::concurrent::sync_bounded_queue::pull_front(ValueType & elem)
```

AST · строки 467–472

```
469 Объявляет — unique_lock<mutex> lk(mtx_);
470 Вызывает wait_until_not_empty(lk)
471 Вызывает pull_front(elem, lk)
```

<a id="sym-1757110"></a>

## boost::concurrent::sync_bounded_queue::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 476 · function

```
ValueType boost::concurrent::sync_bounded_queue::pull_front()
```

AST · строки 476–481

```
478 Объявляет — unique_lock<mutex> lk(mtx_);
479 Вызывает wait_until_not_empty(lk)
480 Возвращает pull_front(lk)
```

<a id="sym-1757111"></a>

## boost::concurrent::sync_bounded_queue::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 484 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_pull_front(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 484–492

```
486 Если (empty(lk) && closed(lk))
486   Возвращает queue_op_status::closed
487 Объявляет — bool is_closed = false;
488 Вызывает wait_until_not_empty(lk, is_closed)
489 Если (is_closed)
489   Возвращает queue_op_status::closed
490 Вызывает pull_front(elem, lk)
491 Возвращает queue_op_status::success
```

<a id="sym-1757112"></a>

## boost::concurrent::sync_bounded_queue::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 494 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_pull_front(ValueType & elem)
```

AST · строки 494–498

```
496 Объявляет — unique_lock<mutex> lk(mtx_);
497 Возвращает wait_pull_front(elem, lk)
```

<a id="sym-1757113"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 502 · function

```
bool boost::concurrent::sync_bounded_queue::try_push(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 502–512

```
504 Вызывает throw_if_closed(lk)
505 Объявляет — size_type in_p_1 = inc(in_);
506 Если (in_p_1 == out_)
508   Возвращает false
510 Вызывает push_at(elem, in_p_1, lk)
511 Возвращает true
```

<a id="sym-1757114"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 514 · function

```
bool boost::concurrent::sync_bounded_queue::try_push(const ValueType & elem)
```

AST · строки 514–518

```
516 Объявляет — unique_lock<mutex> lk(mtx_);
517 Возвращает try_push(elem, lk)
```

<a id="sym-1757115"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 523 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 523–533

```
525 Если (closed(lk))
525   Возвращает queue_op_status::closed
526 Объявляет — size_type in_p_1 = inc(in_);
527 Если (in_p_1 == out_)
529   Возвращает queue_op_status::full
531 Вызывает push_at(elem, in_p_1, lk)
532 Возвращает queue_op_status::success
```

<a id="sym-1757116"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 536 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(const ValueType & elem)
```

AST · строки 536–540

```
538 Объявляет — unique_lock<mutex> lk(mtx_);
539 Возвращает try_push_back(elem, lk)
```

<a id="sym-1757117"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 543 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 543–548

```
545 Если (closed(lk))
545   Возвращает queue_op_status::closed
546 Вызывает push_at(elem, wait_until_not_full(lk), lk)
547 Возвращает queue_op_status::success
```

<a id="sym-1757118"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 550 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(const ValueType & elem)
```

AST · строки 550–554

```
552 Объявляет — unique_lock<mutex> lk(mtx_);
553 Возвращает wait_push_back(elem, lk)
```

<a id="sym-1757119"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 559 · function

```
bool boost::concurrent::sync_bounded_queue::try_push(no_block_tag,const ValueType & elem)
```

AST · строки 559–564

```
561 Объявляет — unique_lock<mutex> lk(mtx_, try_to_lock);
562 Если (!lk.owns_lock())
562   Возвращает false
563 Возвращает try_push(elem, lk)
```

<a id="sym-1757120"></a>

## boost::concurrent::sync_bounded_queue::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 568 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::nonblocking_push_back(const ValueType & elem)
```

AST · строки 568–573

```
570 Объявляет — unique_lock<mutex> lk(mtx_, try_to_lock);
571 Если (!lk.owns_lock())
571   Возвращает queue_op_status::busy
572 Возвращает try_push_back(elem, lk)
```

<a id="sym-1757121"></a>

## boost::concurrent::sync_bounded_queue::wait_until_not_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 576 · function

```
sync_bounded_queue<ValueType>::size_type boost::concurrent::sync_bounded_queue::wait_until_not_full(unique_lock<mutex> & lk)
```

AST · строки 576–589

```
578 Цикл — for (;;)
580   Вызывает throw_if_closed(lk)
581   Объявляет — size_type in_p_1 = inc(in_);
582   Если (in_p_1 != out_)
584     Возвращает in_p_1
586   Операция — ++waiting_full_
587   Вызывает not_full_.wait(lk)
```

<a id="sym-1757122"></a>

## boost::concurrent::sync_bounded_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 593 · function

```
void boost::concurrent::sync_bounded_queue::push(const ValueType & elem)
```

AST · строки 593–597

```
595 Объявляет — unique_lock<mutex> lk(mtx_);
596 Вызывает push_at(elem, wait_until_not_full(lk), lk)
```

<a id="sym-1757123"></a>

## boost::concurrent::sync_bounded_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 600 · function

```
void boost::concurrent::sync_bounded_queue::push_back(const ValueType & elem)
```

AST · строки 600–604

```
602 Объявляет — unique_lock<mutex> lk(mtx_);
603 Вызывает push_at(elem, wait_until_not_full(lk), lk)
```

<a id="sym-1757124"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 608 · function

```
bool boost::concurrent::sync_bounded_queue::try_push(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 608–618

```
610 Вызывает throw_if_closed(lk)
611 Объявляет — size_type in_p_1 = inc(in_);
612 Если (in_p_1 == out_)
614   Возвращает false
616 Вызывает push_at(boost::move(elem), in_p_1, lk)
617 Возвращает true
```

<a id="sym-1757125"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 621 · function

```
bool boost::concurrent::sync_bounded_queue::try_push(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 621–625

```
623 Объявляет — unique_lock<mutex> lk(mtx_);
624 Возвращает try_push(boost::move(elem), lk)
```

<a id="sym-1757126"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 629 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 629–639

```
631 Если (closed(lk))
631   Возвращает queue_op_status::closed
632 Объявляет — size_type in_p_1 = inc(in_);
633 Если (in_p_1 == out_)
635   Возвращает queue_op_status::full
637 Вызывает push_at(boost::move(elem), in_p_1, lk)
638 Возвращает queue_op_status::success
```

<a id="sym-1757127"></a>

## boost::concurrent::sync_bounded_queue::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 641 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::try_push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 641–645

```
643 Объявляет — unique_lock<mutex> lk(mtx_);
644 Возвращает try_push_back(boost::move(elem), lk)
```

<a id="sym-1757128"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 648 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 648–653

```
650 Если (closed(lk))
650   Возвращает queue_op_status::closed
651 Вызывает push_at(boost::move(elem), wait_until_not_full(lk), lk)
652 Возвращает queue_op_status::success
```

<a id="sym-1757129"></a>

## boost::concurrent::sync_bounded_queue::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 655 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::wait_push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 655–659

```
657 Объявляет — unique_lock<mutex> lk(mtx_);
658 Возвращает wait_push_back(boost::move(elem), lk)
```

<a id="sym-1757130"></a>

## boost::concurrent::sync_bounded_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 664 · function

```
bool boost::concurrent::sync_bounded_queue::try_push(no_block_tag,BOOST_THREAD_RV_REF (ValueType)elem)
```

Границы Ctags · строки 664–672

```
666 Объявляет — unique_lock<mutex> lk(mtx_, try_to_lock);
667 Если (!lk.owns_lock())
669   Возвращает false
671 Возвращает try_push(boost::move(elem), lk)
```

<a id="sym-1757131"></a>

## boost::concurrent::sync_bounded_queue::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 675 · function

```
queue_op_status boost::concurrent::sync_bounded_queue::nonblocking_push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 675–683

```
677 Объявляет — unique_lock<mutex> lk(mtx_, try_to_lock);
678 Если (!lk.owns_lock())
680   Возвращает queue_op_status::busy
682 Возвращает try_push_back(boost::move(elem), lk)
```

<a id="sym-1757132"></a>

## boost::concurrent::sync_bounded_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 687 · function

```
void boost::concurrent::sync_bounded_queue::push(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 687–691

```
689 Объявляет — unique_lock<mutex> lk(mtx_);
690 Вызывает push_at(boost::move(elem), wait_until_not_full(lk), lk)
```

<a id="sym-1757133"></a>

## boost::concurrent::sync_bounded_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 694 · function

```
void boost::concurrent::sync_bounded_queue::push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 694–698

```
696 Объявляет — unique_lock<mutex> lk(mtx_);
697 Вызывает push_at(boost::move(elem), wait_until_not_full(lk), lk)
```

<a id="sym-1757134"></a>

## boost::concurrent::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 701 · function

```
sync_bounded_queue<ValueType> & boost::concurrent::operator <<(sync_bounded_queue<ValueType> & sbq,BOOST_THREAD_RV_REF (ValueType)elem)
```

Границы Ctags · строки 701–705

```
703 Вызывает sbq.push_back(boost::move(elem))
704 Возвращает sbq
```

<a id="sym-1757135"></a>

## boost::concurrent::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 708 · function

```
sync_bounded_queue<ValueType> & boost::concurrent::operator <<(sync_bounded_queue<ValueType> & sbq,ValueType const & elem)
```

Границы Ctags · строки 708–712

```
710 Вызывает sbq.push_back(elem)
711 Возвращает sbq
```

<a id="sym-1757136"></a>

## boost::concurrent::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_bounded_queue.hpp, строка 715 · function

```
sync_bounded_queue<ValueType> & boost::concurrent::operator >>(sync_bounded_queue<ValueType> & sbq,ValueType & elem)
```

Границы Ctags · строки 715–719

```
717 Вызывает sbq.pull_front(elem)
718 Возвращает sbq
```

<a id="sym-1757137"></a>

## boost::concurrent::sync_deque::sync_deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 47 · prototype

```
sync_deque boost::concurrent::sync_deque::sync_deque()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757138"></a>

## boost::concurrent::sync_deque::~sync_deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 50 · prototype

```
boost::concurrent::sync_deque::~sync_deque()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757163)

Комментарий исходника

```
template <typename Range>
inline explicit sync_deque(Range range);
```

<a id="sym-1757139"></a>

## boost::concurrent::sync_deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 53 · prototype

```
void boost::concurrent::sync_deque::push_back(const value_type & x)
```

Употребления имени в той же области · [строка 206](symbols-1758.md#sym-1757171) · [строка 221](symbols-1758.md#sym-1757173) · [строка 252](symbols-1758.md#sym-1757177) · [строка 267](symbols-1758.md#sym-1757179)

Комментарий исходника

```
Modifiers
```

<a id="sym-1757140"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 54 · prototype

```
queue_op_status boost::concurrent::sync_deque::try_push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757175) · [строка 286](symbols-1758.md#sym-1757181)

<a id="sym-1757141"></a>

## boost::concurrent::sync_deque::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 55 · prototype

```
queue_op_status boost::concurrent::sync_deque::nonblocking_push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757142"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 56 · prototype

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757143"></a>

## boost::concurrent::sync_deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 57 · prototype

```
void boost::concurrent::sync_deque::push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 206](symbols-1758.md#sym-1757171) · [строка 221](symbols-1758.md#sym-1757173) · [строка 252](symbols-1758.md#sym-1757177) · [строка 267](symbols-1758.md#sym-1757179)

<a id="sym-1757144"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 58 · prototype

```
queue_op_status boost::concurrent::sync_deque::try_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757175) · [строка 286](symbols-1758.md#sym-1757181)

<a id="sym-1757145"></a>

## boost::concurrent::sync_deque::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 59 · prototype

```
queue_op_status boost::concurrent::sync_deque::nonblocking_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757146"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 60 · prototype

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757147"></a>

## boost::concurrent::sync_deque::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 63 · prototype

```
void boost::concurrent::sync_deque::pull_front(value_type &)
```

Комментарий исходника

```
Observers/Modifiers
```

<a id="sym-1757148"></a>

## boost::concurrent::sync_deque::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 65 · prototype

```
value_type boost::concurrent::sync_deque::pull_front()
```

Комментарий исходника

```
enable_if is_nothrow_copy_movable<value_type>
```

<a id="sym-1757149"></a>

## boost::concurrent::sync_deque::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 67 · prototype

```
queue_op_status boost::concurrent::sync_deque::try_pull_front(value_type &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180](symbols-1758.md#sym-1757168)

<a id="sym-1757150"></a>

## boost::concurrent::sync_deque::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 68 · prototype

```
queue_op_status boost::concurrent::sync_deque::nonblocking_pull_front(value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757151"></a>

## boost::concurrent::sync_deque::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 69 · prototype

```
queue_op_status boost::concurrent::sync_deque::wait_pull_front(ValueType & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757167)

<a id="sym-1757152"></a>

## boost::concurrent::sync_deque::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 73 · prototype

```
queue_op_status boost::concurrent::sync_deque::try_pull_front(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180](symbols-1758.md#sym-1757168)

<a id="sym-1757153"></a>

## boost::concurrent::sync_deque::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 74 · prototype

```
queue_op_status boost::concurrent::sync_deque::wait_pull_front(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757154"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 75 · prototype

```
queue_op_status boost::concurrent::sync_deque::try_push_back(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757175) · [строка 286](symbols-1758.md#sym-1757181)

<a id="sym-1757155"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 76 · prototype

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757156"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 77 · prototype

```
queue_op_status boost::concurrent::sync_deque::try_push_back(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757175) · [строка 286](symbols-1758.md#sym-1757181)

<a id="sym-1757157"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 78 · prototype

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757158"></a>

## boost::concurrent::sync_deque::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 80 · function

```
void boost::concurrent::sync_deque::pull_front(value_type & elem,unique_lock<mutex> &)
```

AST · строки 80–84

```
82 Записывает в elem значение boost::move(super::data_.front())
83 Вызывает super::data_.pop_front()
```

<a id="sym-1757159"></a>

## boost::concurrent::sync_deque::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 85 · function

```
value_type boost::concurrent::sync_deque::pull_front(unique_lock<mutex> &)
```

AST · строки 85–90

```
87 Объявляет — value_type e = boost::move(super::data_.front());
88 Вызывает super::data_.pop_front()
89 Возвращает boost::move(e)
```

<a id="sym-1757160"></a>

## boost::concurrent::sync_deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 92 · function

```
void boost::concurrent::sync_deque::push_back(const value_type & elem,unique_lock<mutex> & lk)
```

AST · строки 92–96

```
94 Вызывает super::data_.push_back(elem)
95 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757161"></a>

## boost::concurrent::sync_deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 98 · function

```
void boost::concurrent::sync_deque::push_back(BOOST_THREAD_RV_REF (value_type)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 98–102

```
100 Вызывает super::data_.push_back(boost::move(elem))
101 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757162"></a>

## boost::concurrent::sync_deque::sync_deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 106 · function

```
boost::concurrent::sync_deque::sync_deque()
```

AST · строки 106–109

```
106 Инициализирует — : super()
108 Пустое тело функции.
```

<a id="sym-1757163"></a>

## boost::concurrent::sync_deque::~sync_deque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 134 · function

```
boost::concurrent::sync_deque::~sync_deque()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1757164"></a>

## boost::concurrent::sync_deque::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 139 · function

```
queue_op_status boost::concurrent::sync_deque::try_pull_front(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 139–148

```
141 Если (super::empty(lk))
143   Если (super::closed(lk))
143     Возвращает queue_op_status::closed
144   Возвращает queue_op_status::empty
146 Вызывает pull_front(elem, lk)
147 Возвращает queue_op_status::success
```

<a id="sym-1757165"></a>

## boost::concurrent::sync_deque::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 150 · function

```
queue_op_status boost::concurrent::sync_deque::wait_pull_front(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 150–156

```
152 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
153 Если (has_been_closed)
153   Возвращает queue_op_status::closed
154 Вызывает pull_front(elem, lk)
155 Возвращает queue_op_status::success
```

<a id="sym-1757166"></a>

## boost::concurrent::sync_deque::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 159 · function

```
queue_op_status boost::concurrent::sync_deque::try_pull_front(ValueType & elem)
```

AST · строки 159–163

```
161 Объявляет — unique_lock<mutex> lk(super::mtx_);
162 Возвращает try_pull_front(elem, lk)
```

<a id="sym-1757167"></a>

## boost::concurrent::sync_deque::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 166 · function

```
queue_op_status boost::concurrent::sync_deque::wait_pull_front(ValueType & elem)
```

AST · строки 166–170

```
168 Объявляет — unique_lock<mutex> lk(super::mtx_);
169 Возвращает wait_pull_front(elem, lk)
```

<a id="sym-1757168"></a>

## boost::concurrent::sync_deque::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 173 · function

```
queue_op_status boost::concurrent::sync_deque::nonblocking_pull_front(ValueType & elem)
```

AST · строки 173–181

```
175 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
176 Если (!lk.owns_lock())
178   Возвращает queue_op_status::busy
180 Возвращает try_pull_front(elem, lk)
```

<a id="sym-1757169"></a>

## boost::concurrent::sync_deque::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 184 · function

```
void boost::concurrent::sync_deque::pull_front(ValueType & elem)
```

AST · строки 184–190

```
186 Объявляет — unique_lock<mutex> lk(super::mtx_);
187 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
188 Если (has_been_closed)
188   Вызывает super::throw_if_closed(lk)
189 Вызывает pull_front(elem, lk)
```

<a id="sym-1757170"></a>

## boost::concurrent::sync_deque::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 194 · function

```
ValueType boost::concurrent::sync_deque::pull_front()
```

AST · строки 194–200

```
196 Объявляет — unique_lock<mutex> lk(super::mtx_);
197 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
198 Если (has_been_closed)
198   Вызывает super::throw_if_closed(lk)
199 Возвращает pull_front(lk)
```

<a id="sym-1757171"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 203 · function

```
queue_op_status boost::concurrent::sync_deque::try_push_back(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 203–208

```
205 Если (super::closed(lk))
205   Возвращает queue_op_status::closed
206 Вызывает push_back(elem, lk)
207 Возвращает queue_op_status::success
```

<a id="sym-1757172"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 211 · function

```
queue_op_status boost::concurrent::sync_deque::try_push_back(const ValueType & elem)
```

AST · строки 211–215

```
213 Объявляет — unique_lock<mutex> lk(super::mtx_);
214 Возвращает try_push_back(elem, lk)
```

<a id="sym-1757173"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 218 · function

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 218–223

```
220 Если (super::closed(lk))
220   Возвращает queue_op_status::closed
221 Вызывает push_back(elem, lk)
222 Возвращает queue_op_status::success
```

<a id="sym-1757174"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 226 · function

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(const ValueType & elem)
```

AST · строки 226–230

```
228 Объявляет — unique_lock<mutex> lk(super::mtx_);
229 Возвращает wait_push_back(elem, lk)
```

<a id="sym-1757175"></a>

## boost::concurrent::sync_deque::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 233 · function

```
queue_op_status boost::concurrent::sync_deque::nonblocking_push_back(const ValueType & elem)
```

AST · строки 233–238

```
235 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
236 Если (!lk.owns_lock())
236   Возвращает queue_op_status::busy
237 Возвращает try_push_back(elem, lk)
```

<a id="sym-1757176"></a>

## boost::concurrent::sync_deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 241 · function

```
void boost::concurrent::sync_deque::push_back(const ValueType & elem)
```

AST · строки 241–246

```
243 Объявляет — unique_lock<mutex> lk(super::mtx_);
244 Вызывает super::throw_if_closed(lk)
245 Вызывает push_back(elem, lk)
```

<a id="sym-1757177"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 249 · function

```
queue_op_status boost::concurrent::sync_deque::try_push_back(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 249–254

```
251 Если (super::closed(lk))
251   Возвращает queue_op_status::closed
252 Вызывает push_back(boost::move(elem), lk)
253 Возвращает queue_op_status::success
```

<a id="sym-1757178"></a>

## boost::concurrent::sync_deque::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 257 · function

```
queue_op_status boost::concurrent::sync_deque::try_push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 257–261

```
259 Объявляет — unique_lock<mutex> lk(super::mtx_);
260 Возвращает try_push_back(boost::move(elem), lk)
```

<a id="sym-1757179"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 264 · function

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 264–269

```
266 Если (super::closed(lk))
266   Возвращает queue_op_status::closed
267 Вызывает push_back(boost::move(elem), lk)
268 Возвращает queue_op_status::success
```

<a id="sym-1757180"></a>

## boost::concurrent::sync_deque::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 272 · function

```
queue_op_status boost::concurrent::sync_deque::wait_push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 272–276

```
274 Объявляет — unique_lock<mutex> lk(super::mtx_);
275 Возвращает wait_push_back(boost::move(elem), lk)
```

<a id="sym-1757181"></a>

## boost::concurrent::sync_deque::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 279 · function

```
queue_op_status boost::concurrent::sync_deque::nonblocking_push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 279–287

```
281 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
282 Если (!lk.owns_lock())
284   Возвращает queue_op_status::busy
286 Возвращает try_push_back(boost::move(elem), lk)
```

<a id="sym-1757182"></a>

## boost::concurrent::sync_deque::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 290 · function

```
void boost::concurrent::sync_deque::push_back(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 290–295

```
292 Объявляет — unique_lock<mutex> lk(super::mtx_);
293 Вызывает super::throw_if_closed(lk)
294 Вызывает push_back(boost::move(elem), lk)
```

<a id="sym-1757183"></a>

## boost::concurrent::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 298 · function

```
sync_deque<ValueType,Container> & boost::concurrent::operator <<(sync_deque<ValueType,Container> & sbq,BOOST_THREAD_RV_REF (ValueType)elem)
```

Границы Ctags · строки 298–302

```
300 Вызывает sbq.push_back(boost::move(elem))
301 Возвращает sbq
```

<a id="sym-1757184"></a>

## boost::concurrent::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 305 · function

```
sync_deque<ValueType,Container> & boost::concurrent::operator <<(sync_deque<ValueType,Container> & sbq,ValueType const & elem)
```

Границы Ctags · строки 305–309

```
307 Вызывает sbq.push_back(elem)
308 Возвращает sbq
```

<a id="sym-1757185"></a>

## boost::concurrent::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_deque.hpp, строка 312 · function

```
sync_deque<ValueType,Container> & boost::concurrent::operator >>(sync_deque<ValueType,Container> & sbq,ValueType & elem)
```

Границы Ctags · строки 312–316

```
314 Вызывает sbq.pull_front(elem)
315 Возвращает sbq
```

<a id="sym-1757186"></a>

## boost::detail::priority_queue::priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 48 · function

```
boost::detail::priority_queue::priority_queue(const Compare & compare=Compare ())
```

AST · строки 48–50

```
49 Инициализирует — : _elements(), _compare(compare)
50 Пустое тело функции.
```

<a id="sym-1757187"></a>

## boost::detail::priority_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 52 · function

```
size_type boost::detail::priority_queue::size() const
```

Возвращает результат _elements.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает _elements.size()
```

<a id="sym-1757188"></a>

## boost::detail::priority_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 57 · function

```
bool boost::detail::priority_queue::empty() const
```

Возвращает результат _elements.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает _elements.empty()
```

<a id="sym-1757189"></a>

## boost::detail::priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 62 · function

```
void boost::detail::priority_queue::push(Type const & element)
```

AST · строки 62–66

```
64 Вызывает _elements.push_back(element)
65 Вызывает std::push_heap(_elements.begin(), _elements.end(), _compare)
```

<a id="sym-1757190"></a>

## boost::detail::priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 67 · function

```
void boost::detail::priority_queue::push(BOOST_RV_REF (Type)element)
```

AST · строки 67–71

```
69 Вызывает _elements.push_back(boost::move(element))
70 Вызывает std::push_heap(_elements.begin(), _elements.end(), _compare)
```

<a id="sym-1757191"></a>

## boost::detail::priority_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 73 · function

```
void boost::detail::priority_queue::pop()
```

AST · строки 73–77

```
75 Вызывает std::pop_heap(_elements.begin(), _elements.end(), _compare)
76 Вызывает _elements.pop_back()
```

<a id="sym-1757192"></a>

## boost::detail::priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 78 · function

```
Type boost::detail::priority_queue::pull()
```

AST · строки 78–83

```
80 Объявляет — Type result = boost::move(_elements.front());
81 Вызывает pop()
82 Возвращает boost::move(result)
```

<a id="sym-1757193"></a>

## boost::detail::priority_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 85 · function

```
Type const & boost::detail::priority_queue::top() const
```

Возвращает результат _elements.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–88

```
87 Возвращает _elements.front()
```

<a id="sym-1757194"></a>

## boost::concurrent::sync_priority_queue::sync_priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 113 · function

```
boost::concurrent::sync_priority_queue::sync_priority_queue()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1757195"></a>

## boost::concurrent::sync_priority_queue::~sync_priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 115 · function

```
boost::concurrent::sync_priority_queue::~sync_priority_queue()
```

AST · строки 115–121

```
117 Если (!super::closed())
119   Вызывает super::close()
```

<a id="sym-1757196"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 123 · prototype

```
void boost::concurrent::sync_priority_queue::push(const ValueType & elem)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 221](symbols-1758.md#sym-1757231) · [строка 231](symbols-1758.md#sym-1757232)

<a id="sym-1757197"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 124 · prototype

```
void boost::concurrent::sync_priority_queue::push(BOOST_THREAD_RV_REF (ValueType)elem)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 221](symbols-1758.md#sym-1757231) · [строка 231](symbols-1758.md#sym-1757232)

<a id="sym-1757198"></a>

## boost::concurrent::sync_priority_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 126 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_push(const ValueType & elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757199"></a>

## boost::concurrent::sync_priority_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 127 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_push(BOOST_THREAD_RV_REF (ValueType)elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757200"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 129 · prototype

```
ValueType boost::concurrent::sync_priority_queue::pull()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-1758.md#sym-1757239) · [строка 309](symbols-1758.md#sym-1757241) · [строка 322](symbols-1758.md#sym-1757242) · [строка 340](symbols-1758.md#sym-1757244)

<a id="sym-1757201"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 131 · prototype

```
void boost::concurrent::sync_priority_queue::pull(ValueType &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-1758.md#sym-1757239) · [строка 309](symbols-1758.md#sym-1757241) · [строка 322](symbols-1758.md#sym-1757242) · [строка 340](symbols-1758.md#sym-1757244)

<a id="sym-1757202"></a>

## boost::concurrent::sync_priority_queue::pull_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 134 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::pull_until(const chrono::time_point<WClock,Duration> &,ValueType &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 296](symbols-1758.md#sym-1757240)

<a id="sym-1757203"></a>

## boost::concurrent::sync_priority_queue::pull_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 136 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::pull_for(const chrono::duration<Rep,Period> &,ValueType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757204"></a>

## boost::concurrent::sync_priority_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 138 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_pull(ValueType & elem)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-1758.md#sym-1757246)

<a id="sym-1757205"></a>

## boost::concurrent::sync_priority_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 139 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::wait_pull(ValueType & elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757206"></a>

## boost::concurrent::sync_priority_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 140 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::nonblocking_pull(ValueType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757207"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 143 · prototype

```
void boost::concurrent::sync_priority_queue::push(unique_lock<mutex> &,const ValueType & elem)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 221](symbols-1758.md#sym-1757231) · [строка 231](symbols-1758.md#sym-1757232)

<a id="sym-1757208"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 144 · prototype

```
void boost::concurrent::sync_priority_queue::push(lock_guard<mutex> &,const ValueType & elem)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 221](symbols-1758.md#sym-1757231) · [строка 231](symbols-1758.md#sym-1757232)

<a id="sym-1757209"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 145 · prototype

```
void boost::concurrent::sync_priority_queue::push(unique_lock<mutex> &,BOOST_THREAD_RV_REF (ValueType)elem)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 221](symbols-1758.md#sym-1757231) · [строка 231](symbols-1758.md#sym-1757232)

<a id="sym-1757210"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 146 · prototype

```
void boost::concurrent::sync_priority_queue::push(lock_guard<mutex> &,BOOST_THREAD_RV_REF (ValueType)elem)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 221](symbols-1758.md#sym-1757231) · [строка 231](symbols-1758.md#sym-1757232)

<a id="sym-1757211"></a>

## boost::concurrent::sync_priority_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 148 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_push(unique_lock<mutex> &,const ValueType & elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757212"></a>

## boost::concurrent::sync_priority_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 149 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_push(unique_lock<mutex> &,BOOST_THREAD_RV_REF (ValueType)elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757213"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 151 · prototype

```
ValueType boost::concurrent::sync_priority_queue::pull(unique_lock<mutex> &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-1758.md#sym-1757239) · [строка 309](symbols-1758.md#sym-1757241) · [строка 322](symbols-1758.md#sym-1757242) · [строка 340](symbols-1758.md#sym-1757244)

<a id="sym-1757214"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 152 · prototype

```
ValueType boost::concurrent::sync_priority_queue::pull(lock_guard<mutex> &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-1758.md#sym-1757239) · [строка 309](symbols-1758.md#sym-1757241) · [строка 322](symbols-1758.md#sym-1757242) · [строка 340](symbols-1758.md#sym-1757244)

<a id="sym-1757215"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 154 · prototype

```
void boost::concurrent::sync_priority_queue::pull(unique_lock<mutex> &,ValueType &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-1758.md#sym-1757239) · [строка 309](symbols-1758.md#sym-1757241) · [строка 322](symbols-1758.md#sym-1757242) · [строка 340](symbols-1758.md#sym-1757244)

<a id="sym-1757216"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 155 · prototype

```
void boost::concurrent::sync_priority_queue::pull(lock_guard<mutex> &,ValueType &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-1758.md#sym-1757239) · [строка 309](symbols-1758.md#sym-1757241) · [строка 322](symbols-1758.md#sym-1757242) · [строка 340](symbols-1758.md#sym-1757244)

<a id="sym-1757217"></a>

## boost::concurrent::sync_priority_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 157 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_pull(lock_guard<mutex> & lk,ValueType & elem)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-1758.md#sym-1757246)

<a id="sym-1757218"></a>

## boost::concurrent::sync_priority_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 158 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::try_pull(unique_lock<mutex> & lk,ValueType & elem)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-1758.md#sym-1757246)

<a id="sym-1757219"></a>

## boost::concurrent::sync_priority_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 160 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::wait_pull(unique_lock<mutex> & lk,ValueType & elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757220"></a>

## boost::concurrent::sync_priority_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 162 · prototype

```
queue_op_status boost::concurrent::sync_priority_queue::nonblocking_pull(unique_lock<mutex> & lk,ValueType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757221"></a>

## boost::concurrent::sync_priority_queue::sync_priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 164 · prototype

```
boost::concurrent::sync_priority_queue::sync_priority_queue(const sync_priority_queue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757222"></a>

## boost::concurrent::sync_priority_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 165 · prototype

```
sync_priority_queue & boost::concurrent::sync_priority_queue::operator =(const sync_priority_queue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757223"></a>

## boost::concurrent::sync_priority_queue::sync_priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 166 · prototype

```
boost::concurrent::sync_priority_queue::sync_priority_queue(BOOST_THREAD_RV_REF (sync_priority_queue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1757224"></a>

## boost::concurrent::sync_priority_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 167 · prototype

```
sync_priority_queue & boost::concurrent::sync_priority_queue::operator =(BOOST_THREAD_RV_REF (sync_priority_queue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1757225"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 173 · function

```
void boost::concurrent::sync_priority_queue::push(unique_lock<mutex> & lk,const T & elem)
```

AST · строки 173–178

```
175 Вызывает super::throw_if_closed(lk)
176 Вызывает super::data_.push(elem)
177 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757226"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 180 · function

```
void boost::concurrent::sync_priority_queue::push(lock_guard<mutex> & lk,const T & elem)
```

AST · строки 180–185

```
182 Вызывает super::throw_if_closed(lk)
183 Вызывает super::data_.push(elem)
184 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757227"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 187 · function

```
void boost::concurrent::sync_priority_queue::push(const T & elem)
```

AST · строки 187–191

```
189 Объявляет — lock_guard<mutex> lk(super::mtx_);
190 Вызывает push(lk, elem)
```

<a id="sym-1757228"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 195 · function

```
void boost::concurrent::sync_priority_queue::push(unique_lock<mutex> & lk,BOOST_THREAD_RV_REF (T)elem)
```

AST · строки 195–200

```
197 Вызывает super::throw_if_closed(lk)
198 Вызывает super::data_.push(boost::move(elem))
199 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757229"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 202 · function

```
void boost::concurrent::sync_priority_queue::push(lock_guard<mutex> & lk,BOOST_THREAD_RV_REF (T)elem)
```

AST · строки 202–207

```
204 Вызывает super::throw_if_closed(lk)
205 Вызывает super::data_.push(boost::move(elem))
206 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757230"></a>

## boost::concurrent::sync_priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 209 · function

```
void boost::concurrent::sync_priority_queue::push(BOOST_THREAD_RV_REF (T)elem)
```

AST · строки 209–213

```
211 Объявляет — lock_guard<mutex> lk(super::mtx_);
212 Вызывает push(lk, boost::move(elem))
```

<a id="sym-1757231"></a>

## boost::concurrent::sync_priority_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 217 · function

```
queue_op_status boost::concurrent::sync_priority_queue::try_push(const T & elem)
```

AST · строки 217–223

```
219 Объявляет — lock_guard<mutex> lk(super::mtx_);
220 Если (super::closed(lk))
220   Возвращает queue_op_status::closed
221 Вызывает push(lk, elem)
222 Возвращает queue_op_status::success
```

<a id="sym-1757232"></a>

## boost::concurrent::sync_priority_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 227 · function

```
queue_op_status boost::concurrent::sync_priority_queue::try_push(BOOST_THREAD_RV_REF (T)elem)
```

AST · строки 227–234

```
229 Объявляет — lock_guard<mutex> lk(super::mtx_);
230 Если (super::closed(lk))
230   Возвращает queue_op_status::closed
231 Вызывает push(lk, boost::move(elem))
233 Возвращает queue_op_status::success
```

<a id="sym-1757233"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 238 · function

```
T boost::concurrent::sync_priority_queue::pull(unique_lock<mutex> &)
```

Возвращает результат super::data_.pull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает super::data_.pull()
```

<a id="sym-1757234"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 243 · function

```
T boost::concurrent::sync_priority_queue::pull(lock_guard<mutex> &)
```

Возвращает результат super::data_.pull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает super::data_.pull()
```

<a id="sym-1757235"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 249 · function

```
T boost::concurrent::sync_priority_queue::pull()
```

AST · строки 249–255

```
251 Объявляет — unique_lock<mutex> lk(super::mtx_);
252 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
253 Если (has_been_closed)
253   Вызывает super::throw_if_closed(lk)
254 Возвращает pull(lk)
```

<a id="sym-1757236"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 259 · function

```
void boost::concurrent::sync_priority_queue::pull(unique_lock<mutex> &,T & elem)
```

AST · строки 259–262

```
261 Записывает в elem значение super::data_.pull()
```

<a id="sym-1757237"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 264 · function

```
void boost::concurrent::sync_priority_queue::pull(lock_guard<mutex> &,T & elem)
```

AST · строки 264–267

```
266 Записывает в elem значение super::data_.pull()
```

<a id="sym-1757238"></a>

## boost::concurrent::sync_priority_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 270 · function

```
void boost::concurrent::sync_priority_queue::pull(T & elem)
```

AST · строки 270–276

```
272 Объявляет — unique_lock<mutex> lk(super::mtx_);
273 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
274 Если (has_been_closed)
274   Вызывает super::throw_if_closed(lk)
275 Вызывает pull(lk, elem)
```

<a id="sym-1757239"></a>

## boost::concurrent::sync_priority_queue::pull_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 282 · function

```
queue_op_status boost::concurrent::sync_priority_queue::pull_until(const chrono::time_point<WClock,Duration> & tp,T & elem)
```

AST · строки 282–288

```
284 Объявляет — unique_lock<mutex> lk(super::mtx_);
285 Объявляет — const queue_op_status rc = super::wait_until_not_empty_or_closed_until(lk, tp);
286 Если (rc == queue_op_status::success)
286   Вызывает pull(lk, elem)
287 Возвращает rc
```

<a id="sym-1757240"></a>

## boost::concurrent::sync_priority_queue::pull_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 294 · function

```
queue_op_status boost::concurrent::sync_priority_queue::pull_for(const chrono::duration<Rep,Period> & dura,T & elem)
```

AST · строки 294–297

```
296 Возвращает pull_until(chrono::steady_clock::now() + dura, elem)
```

<a id="sym-1757241"></a>

## boost::concurrent::sync_priority_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 302 · function

```
queue_op_status boost::concurrent::sync_priority_queue::try_pull(unique_lock<mutex> & lk,T & elem)
```

AST · строки 302–311

```
304 Если (super::empty(lk))
306   Если (super::closed(lk))
306     Возвращает queue_op_status::closed
307   Возвращает queue_op_status::empty
309 Вызывает pull(lk, elem)
310 Возвращает queue_op_status::success
```

<a id="sym-1757242"></a>

## boost::concurrent::sync_priority_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 315 · function

```
queue_op_status boost::concurrent::sync_priority_queue::try_pull(lock_guard<mutex> & lk,T & elem)
```

AST · строки 315–324

```
317 Если (super::empty(lk))
319   Если (super::closed(lk))
319     Возвращает queue_op_status::closed
320   Возвращает queue_op_status::empty
322 Вызывает pull(lk, elem)
323 Возвращает queue_op_status::success
```

<a id="sym-1757243"></a>

## boost::concurrent::sync_priority_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 328 · function

```
queue_op_status boost::concurrent::sync_priority_queue::try_pull(T & elem)
```

AST · строки 328–332

```
330 Объявляет — lock_guard<mutex> lk(super::mtx_);
331 Возвращает try_pull(lk, elem)
```

<a id="sym-1757244"></a>

## boost::concurrent::sync_priority_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 336 · function

```
queue_op_status boost::concurrent::sync_priority_queue::wait_pull(unique_lock<mutex> & lk,T & elem)
```

AST · строки 336–342

```
338 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
339 Если (has_been_closed)
339   Возвращает queue_op_status::closed
340 Вызывает pull(lk, elem)
341 Возвращает queue_op_status::success
```

<a id="sym-1757245"></a>

## boost::concurrent::sync_priority_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 345 · function

```
queue_op_status boost::concurrent::sync_priority_queue::wait_pull(T & elem)
```

AST · строки 345–349

```
347 Объявляет — unique_lock<mutex> lk(super::mtx_);
348 Возвращает wait_pull(lk, elem)
```

<a id="sym-1757246"></a>

## boost::concurrent::sync_priority_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_priority_queue.hpp, строка 353 · function

```
queue_op_status boost::concurrent::sync_priority_queue::nonblocking_pull(T & elem)
```

AST · строки 353–358

```
355 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
356 Если (!lk.owns_lock())
356   Возвращает queue_op_status::busy
357 Возвращает try_pull(lk, elem)
```

<a id="sym-1757247"></a>

## boost::concurrent::sync_queue::sync_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 47 · prototype

```
sync_queue boost::concurrent::sync_queue::sync_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757248"></a>

## boost::concurrent::sync_queue::~sync_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 50 · prototype

```
boost::concurrent::sync_queue::~sync_queue()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757273)

Комментарий исходника

```
template <class Range>
inline explicit sync_queue(Range range);
```

<a id="sym-1757249"></a>

## boost::concurrent::sync_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 53 · prototype

```
void boost::concurrent::sync_queue::push(const value_type & x)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 206](symbols-1758.md#sym-1757281) · [строка 221](symbols-1758.md#sym-1757283) · [строка 252](symbols-1758.md#sym-1757287) · [строка 267](symbols-1758.md#sym-1757289)

Комментарий исходника

```
Modifiers
```

<a id="sym-1757250"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 54 · prototype

```
queue_op_status boost::concurrent::sync_queue::try_push(const value_type & x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757285) · [строка 286](symbols-1758.md#sym-1757291)

<a id="sym-1757251"></a>

## boost::concurrent::sync_queue::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 55 · prototype

```
queue_op_status boost::concurrent::sync_queue::nonblocking_push(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757252"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 56 · prototype

```
queue_op_status boost::concurrent::sync_queue::wait_push(const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757253"></a>

## boost::concurrent::sync_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 57 · prototype

```
void boost::concurrent::sync_queue::push(BOOST_THREAD_RV_REF (value_type)x)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Употребления имени в той же области · [строка 206](symbols-1758.md#sym-1757281) · [строка 221](symbols-1758.md#sym-1757283) · [строка 252](symbols-1758.md#sym-1757287) · [строка 267](symbols-1758.md#sym-1757289)

<a id="sym-1757254"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 58 · prototype

```
queue_op_status boost::concurrent::sync_queue::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757285) · [строка 286](symbols-1758.md#sym-1757291)

<a id="sym-1757255"></a>

## boost::concurrent::sync_queue::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 59 · prototype

```
queue_op_status boost::concurrent::sync_queue::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757256"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 60 · prototype

```
queue_op_status boost::concurrent::sync_queue::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757257"></a>

## boost::concurrent::sync_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 63 · prototype

```
void boost::concurrent::sync_queue::pull(value_type &)
```

Комментарий исходника

```
Observers/Modifiers
```

<a id="sym-1757258"></a>

## boost::concurrent::sync_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 65 · prototype

```
value_type boost::concurrent::sync_queue::pull()
```

Комментарий исходника

```
enable_if is_nothrow_copy_movable<value_type>
```

<a id="sym-1757259"></a>

## boost::concurrent::sync_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 67 · prototype

```
queue_op_status boost::concurrent::sync_queue::try_pull(value_type &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180](symbols-1758.md#sym-1757278)

<a id="sym-1757260"></a>

## boost::concurrent::sync_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 68 · prototype

```
queue_op_status boost::concurrent::sync_queue::nonblocking_pull(value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757261"></a>

## boost::concurrent::sync_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 69 · prototype

```
queue_op_status boost::concurrent::sync_queue::wait_pull(ValueType & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757277)

<a id="sym-1757262"></a>

## boost::concurrent::sync_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 73 · prototype

```
queue_op_status boost::concurrent::sync_queue::try_pull(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180](symbols-1758.md#sym-1757278)

<a id="sym-1757263"></a>

## boost::concurrent::sync_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 74 · prototype

```
queue_op_status boost::concurrent::sync_queue::wait_pull(value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757264"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 75 · prototype

```
queue_op_status boost::concurrent::sync_queue::try_push(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757285) · [строка 286](symbols-1758.md#sym-1757291)

<a id="sym-1757265"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 76 · prototype

```
queue_op_status boost::concurrent::sync_queue::wait_push(const value_type & x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757266"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 77 · prototype

```
queue_op_status boost::concurrent::sync_queue::try_push(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1758.md#sym-1757285) · [строка 286](symbols-1758.md#sym-1757291)

<a id="sym-1757267"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 78 · prototype

```
queue_op_status boost::concurrent::sync_queue::wait_push(BOOST_THREAD_RV_REF (value_type)x,unique_lock<mutex> & lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757268"></a>

## boost::concurrent::sync_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 80 · function

```
void boost::concurrent::sync_queue::pull(value_type & elem,unique_lock<mutex> &)
```

AST · строки 80–84

```
82 Записывает в elem значение boost::move(super::data_.front())
83 Вызывает super::data_.pop_front()
```

<a id="sym-1757269"></a>

## boost::concurrent::sync_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 85 · function

```
value_type boost::concurrent::sync_queue::pull(unique_lock<mutex> &)
```

AST · строки 85–90

```
87 Объявляет — value_type e = boost::move(super::data_.front());
88 Вызывает super::data_.pop_front()
89 Возвращает boost::move(e)
```

<a id="sym-1757270"></a>

## boost::concurrent::sync_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 92 · function

```
void boost::concurrent::sync_queue::push(const value_type & elem,unique_lock<mutex> & lk)
```

AST · строки 92–96

```
94 Вызывает super::data_.push_back(elem)
95 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757271"></a>

## boost::concurrent::sync_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 98 · function

```
void boost::concurrent::sync_queue::push(BOOST_THREAD_RV_REF (value_type)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 98–102

```
100 Вызывает super::data_.push_back(boost::move(elem))
101 Вызывает super::notify_elem_added(lk)
```

<a id="sym-1757272"></a>

## boost::concurrent::sync_queue::sync_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 106 · function

```
boost::concurrent::sync_queue::sync_queue()
```

AST · строки 106–109

```
106 Инициализирует — : super()
108 Пустое тело функции.
```

<a id="sym-1757273"></a>

## boost::concurrent::sync_queue::~sync_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 134 · function

```
boost::concurrent::sync_queue::~sync_queue()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1757274"></a>

## boost::concurrent::sync_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 139 · function

```
queue_op_status boost::concurrent::sync_queue::try_pull(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 139–148

```
141 Если (super::empty(lk))
143   Если (super::closed(lk))
143     Возвращает queue_op_status::closed
144   Возвращает queue_op_status::empty
146 Вызывает pull(elem, lk)
147 Возвращает queue_op_status::success
```

<a id="sym-1757275"></a>

## boost::concurrent::sync_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 150 · function

```
queue_op_status boost::concurrent::sync_queue::wait_pull(ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 150–156

```
152 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
153 Если (has_been_closed)
153   Возвращает queue_op_status::closed
154 Вызывает pull(elem, lk)
155 Возвращает queue_op_status::success
```

<a id="sym-1757276"></a>

## boost::concurrent::sync_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 159 · function

```
queue_op_status boost::concurrent::sync_queue::try_pull(ValueType & elem)
```

AST · строки 159–163

```
161 Объявляет — unique_lock<mutex> lk(super::mtx_);
162 Возвращает try_pull(elem, lk)
```

<a id="sym-1757277"></a>

## boost::concurrent::sync_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 166 · function

```
queue_op_status boost::concurrent::sync_queue::wait_pull(ValueType & elem)
```

AST · строки 166–170

```
168 Объявляет — unique_lock<mutex> lk(super::mtx_);
169 Возвращает wait_pull(elem, lk)
```

<a id="sym-1757278"></a>

## boost::concurrent::sync_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 173 · function

```
queue_op_status boost::concurrent::sync_queue::nonblocking_pull(ValueType & elem)
```

AST · строки 173–181

```
175 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
176 Если (!lk.owns_lock())
178   Возвращает queue_op_status::busy
180 Возвращает try_pull(elem, lk)
```

<a id="sym-1757279"></a>

## boost::concurrent::sync_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 184 · function

```
void boost::concurrent::sync_queue::pull(ValueType & elem)
```

AST · строки 184–190

```
186 Объявляет — unique_lock<mutex> lk(super::mtx_);
187 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
188 Если (has_been_closed)
188   Вызывает super::throw_if_closed(lk)
189 Вызывает pull(elem, lk)
```

<a id="sym-1757280"></a>

## boost::concurrent::sync_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 194 · function

```
ValueType boost::concurrent::sync_queue::pull()
```

AST · строки 194–200

```
196 Объявляет — unique_lock<mutex> lk(super::mtx_);
197 Объявляет — const bool has_been_closed = super::wait_until_not_empty_or_closed(lk);
198 Если (has_been_closed)
198   Вызывает super::throw_if_closed(lk)
199 Возвращает pull(lk)
```

<a id="sym-1757281"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 203 · function

```
queue_op_status boost::concurrent::sync_queue::try_push(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 203–208

```
205 Если (super::closed(lk))
205   Возвращает queue_op_status::closed
206 Вызывает push(elem, lk)
207 Возвращает queue_op_status::success
```

<a id="sym-1757282"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 211 · function

```
queue_op_status boost::concurrent::sync_queue::try_push(const ValueType & elem)
```

AST · строки 211–215

```
213 Объявляет — unique_lock<mutex> lk(super::mtx_);
214 Возвращает try_push(elem, lk)
```

<a id="sym-1757283"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 218 · function

```
queue_op_status boost::concurrent::sync_queue::wait_push(const ValueType & elem,unique_lock<mutex> & lk)
```

AST · строки 218–223

```
220 Если (super::closed(lk))
220   Возвращает queue_op_status::closed
221 Вызывает push(elem, lk)
222 Возвращает queue_op_status::success
```

<a id="sym-1757284"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 226 · function

```
queue_op_status boost::concurrent::sync_queue::wait_push(const ValueType & elem)
```

AST · строки 226–230

```
228 Объявляет — unique_lock<mutex> lk(super::mtx_);
229 Возвращает wait_push(elem, lk)
```

<a id="sym-1757285"></a>

## boost::concurrent::sync_queue::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 233 · function

```
queue_op_status boost::concurrent::sync_queue::nonblocking_push(const ValueType & elem)
```

AST · строки 233–238

```
235 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
236 Если (!lk.owns_lock())
236   Возвращает queue_op_status::busy
237 Возвращает try_push(elem, lk)
```

<a id="sym-1757286"></a>

## boost::concurrent::sync_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 241 · function

```
void boost::concurrent::sync_queue::push(const ValueType & elem)
```

AST · строки 241–246

```
243 Объявляет — unique_lock<mutex> lk(super::mtx_);
244 Вызывает super::throw_if_closed(lk)
245 Вызывает push(elem, lk)
```

<a id="sym-1757287"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 249 · function

```
queue_op_status boost::concurrent::sync_queue::try_push(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 249–254

```
251 Если (super::closed(lk))
251   Возвращает queue_op_status::closed
252 Вызывает push(boost::move(elem), lk)
253 Возвращает queue_op_status::success
```

<a id="sym-1757288"></a>

## boost::concurrent::sync_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 257 · function

```
queue_op_status boost::concurrent::sync_queue::try_push(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 257–261

```
259 Объявляет — unique_lock<mutex> lk(super::mtx_);
260 Возвращает try_push(boost::move(elem), lk)
```

<a id="sym-1757289"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 264 · function

```
queue_op_status boost::concurrent::sync_queue::wait_push(BOOST_THREAD_RV_REF (ValueType)elem,unique_lock<mutex> & lk)
```

Границы Ctags · строки 264–269

```
266 Если (super::closed(lk))
266   Возвращает queue_op_status::closed
267 Вызывает push(boost::move(elem), lk)
268 Возвращает queue_op_status::success
```

<a id="sym-1757290"></a>

## boost::concurrent::sync_queue::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 272 · function

```
queue_op_status boost::concurrent::sync_queue::wait_push(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 272–276

```
274 Объявляет — unique_lock<mutex> lk(super::mtx_);
275 Возвращает wait_push(boost::move(elem), lk)
```

<a id="sym-1757291"></a>

## boost::concurrent::sync_queue::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 279 · function

```
queue_op_status boost::concurrent::sync_queue::nonblocking_push(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 279–287

```
281 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
282 Если (!lk.owns_lock())
284   Возвращает queue_op_status::busy
286 Возвращает try_push(boost::move(elem), lk)
```

<a id="sym-1757292"></a>

## boost::concurrent::sync_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 290 · function

```
void boost::concurrent::sync_queue::push(BOOST_THREAD_RV_REF (ValueType)elem)
```

AST · строки 290–295

```
292 Объявляет — unique_lock<mutex> lk(super::mtx_);
293 Вызывает super::throw_if_closed(lk)
294 Вызывает push(boost::move(elem), lk)
```

<a id="sym-1757293"></a>

## boost::concurrent::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 298 · function

```
sync_queue<ValueType,Container> & boost::concurrent::operator <<(sync_queue<ValueType,Container> & sbq,BOOST_THREAD_RV_REF (ValueType)elem)
```

Границы Ctags · строки 298–302

```
300 Вызывает sbq.push(boost::move(elem))
301 Возвращает sbq
```

<a id="sym-1757294"></a>

## boost::concurrent::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 305 · function

```
sync_queue<ValueType,Container> & boost::concurrent::operator <<(sync_queue<ValueType,Container> & sbq,ValueType const & elem)
```

Границы Ctags · строки 305–309

```
307 Вызывает sbq.push(elem)
308 Возвращает sbq
```

<a id="sym-1757295"></a>

## boost::concurrent::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_queue.hpp, строка 312 · function

```
sync_queue<ValueType,Container> & boost::concurrent::operator >>(sync_queue<ValueType,Container> & sbq,ValueType & elem)
```

Границы Ctags · строки 312–316

```
314 Вызывает sbq.pull(elem)
315 Возвращает sbq
```

<a id="sym-1757296"></a>

## boost::concurrent::detail::scheduled_type::scheduled_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 41 · function

```
scheduled_type boost::concurrent::detail::scheduled_type::scheduled_type(T const & pdata,time_point tp)
```

AST · строки 41–41

```
41 Инициализирует — : data(pdata), time(tp)
41 Пустое тело функции.
```

<a id="sym-1757297"></a>

## boost::concurrent::detail::scheduled_type::scheduled_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 42 · function

```
boost::concurrent::detail::scheduled_type::scheduled_type(BOOST_THREAD_RV_REF (T)pdata,time_point tp)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1757298"></a>

## boost::concurrent::detail::scheduled_type::scheduled_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 44 · function

```
boost::concurrent::detail::scheduled_type::scheduled_type(scheduled_type const & other)
```

AST · строки 44–44

```
44 Инициализирует — : data(other.data), time(other.time)
44 Пустое тело функции.
```

<a id="sym-1757299"></a>

## boost::concurrent::detail::scheduled_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 45 · function

```
scheduled_type & boost::concurrent::detail::scheduled_type::operator =(BOOST_THREAD_COPY_ASSIGN_REF (scheduled_type)other)
```

Границы Ctags · строки 45–49

```
46 Записывает в data значение other.data
47 Записывает в time значение other.time
48 Возвращает *this
```

<a id="sym-1757300"></a>

## boost::concurrent::detail::scheduled_type::scheduled_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 51 · function

```
boost::concurrent::detail::scheduled_type::scheduled_type(BOOST_THREAD_RV_REF (scheduled_type)other)
```

Границы Ctags · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1757301"></a>

## boost::concurrent::detail::scheduled_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 52 · function

```
scheduled_type & boost::concurrent::detail::scheduled_type::operator =(BOOST_THREAD_RV_REF (scheduled_type)other)
```

Границы Ctags · строки 52–56

```
53 Записывает в data значение boost::move(other.data)
54 Записывает в time значение other.time
55 Возвращает *this
```

<a id="sym-1757302"></a>

## boost::concurrent::detail::scheduled_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 58 · function

```
bool boost::concurrent::detail::scheduled_type::operator <(const scheduled_type & other) const
```

Результат определяет оператор > для левого операнда this->time и правого операнда other.time.

AST · строки 58–61

```
60 Возвращает this->time > other.time
```

<a id="sym-1757303"></a>

## boost::concurrent::detail::limit_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 66 · function

```
chrono::time_point<chrono::steady_clock,Duration> boost::concurrent::detail::limit_timepoint(chrono::time_point<chrono::steady_clock,Duration> const & tp)
```

AST · строки 66–70

```
69 Возвращает tp
```

<a id="sym-1757304"></a>

## boost::concurrent::detail::limit_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 74 · function

```
chrono::time_point<Clock,Duration> boost::concurrent::detail::limit_timepoint(chrono::time_point<Clock,Duration> const & tp)
```

AST · строки 74–81

```
79 Объявляет — const chrono::time_point<Clock,Duration> tpmax(chrono::time_point_cast<Duration>(Clock::now() + chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)));
80 Возвращает (std::min)(tp, tpmax)
```

<a id="sym-1757305"></a>

## boost::concurrent::detail::convert_to_steady_clock_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 85 · function

```
chrono::steady_clock::time_point boost::concurrent::detail::convert_to_steady_clock_timepoint(chrono::time_point<chrono::steady_clock,Duration> const & tp)
```

AST · строки 85–89

```
88 Возвращает chrono::time_point_cast<chrono::steady_clock::duration>(tp)
```

<a id="sym-1757306"></a>

## boost::concurrent::detail::convert_to_steady_clock_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 93 · function

```
chrono::steady_clock::time_point boost::concurrent::detail::convert_to_steady_clock_timepoint(chrono::time_point<Clock,Duration> const & tp)
```

AST · строки 93–101

```
98 Объявляет — const chrono::steady_clock::duration dura(chrono::duration_cast<chrono::steady_clock::duration>(tp - Clock::now()));
99 Объявляет — const chrono::steady_clock::duration duramax(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS));
100 Возвращает chrono::steady_clock::now() + (std::min)(dura, duramax)
```

<a id="sym-1757307"></a>

## boost::concurrent::sync_timed_queue::sync_timed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 120 · function

```
boost::concurrent::sync_timed_queue::sync_timed_queue()
```

AST · строки 120–120

```
120 Инициализирует — : super()
120 Пустое тело функции.
```

<a id="sym-1757308"></a>

## boost::concurrent::sync_timed_queue::~sync_timed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 121 · function

```
boost::concurrent::sync_timed_queue::~sync_timed_queue()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1757309"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 129 · prototype

```
T boost::concurrent::sync_timed_queue::pull()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757355)

<a id="sym-1757310"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 130 · prototype

```
void boost::concurrent::sync_timed_queue::pull(T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757358)

<a id="sym-1757311"></a>

## boost::concurrent::sync_timed_queue::pull_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 133 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::pull_until(chrono::time_point<clock,Duration> const & tp,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757359)

<a id="sym-1757312"></a>

## boost::concurrent::sync_timed_queue::pull_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 135 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::pull_for(chrono::duration<Rep,Period> const & dura,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757360)

<a id="sym-1757313"></a>

## boost::concurrent::sync_timed_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 137 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_pull(T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757363)

<a id="sym-1757314"></a>

## boost::concurrent::sync_timed_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 138 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::wait_pull(T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757365)

<a id="sym-1757315"></a>

## boost::concurrent::sync_timed_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 139 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::nonblocking_pull(T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757366)

<a id="sym-1757316"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 142 · prototype

```
void boost::concurrent::sync_timed_queue::push(const T & elem,chrono::time_point<clock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757340)

<a id="sym-1757317"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 144 · prototype

```
void boost::concurrent::sync_timed_queue::push(const T & elem,chrono::duration<Rep,Period> const & dura)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757341)

<a id="sym-1757318"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 147 · prototype

```
void boost::concurrent::sync_timed_queue::push(BOOST_THREAD_RV_REF (T)elem,chrono::time_point<clock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757342)

<a id="sym-1757319"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 149 · prototype

```
void boost::concurrent::sync_timed_queue::push(BOOST_THREAD_RV_REF (T)elem,chrono::duration<Rep,Period> const & dura)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757343)

<a id="sym-1757320"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 152 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(const T & elem,chrono::time_point<clock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757344)

<a id="sym-1757321"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 154 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(const T & elem,chrono::duration<Rep,Period> const & dura)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757345)

<a id="sym-1757322"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 157 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(BOOST_THREAD_RV_REF (T)elem,chrono::time_point<clock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757346)

<a id="sym-1757323"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 159 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(BOOST_THREAD_RV_REF (T)elem,chrono::duration<Rep,Period> const & dura)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757347)

<a id="sym-1757324"></a>

## boost::concurrent::sync_timed_queue::not_empty_and_time_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 162 · prototype

```
bool boost::concurrent::sync_timed_queue::not_empty_and_time_reached(unique_lock<mutex> & lk) const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757348)

<a id="sym-1757325"></a>

## boost::concurrent::sync_timed_queue::not_empty_and_time_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 163 · prototype

```
bool boost::concurrent::sync_timed_queue::not_empty_and_time_reached(lock_guard<mutex> & lk) const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757349)

<a id="sym-1757326"></a>

## boost::concurrent::sync_timed_queue::wait_to_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 165 · prototype

```
bool boost::concurrent::sync_timed_queue::wait_to_pull(unique_lock<mutex> &)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757350)

<a id="sym-1757327"></a>

## boost::concurrent::sync_timed_queue::wait_to_pull_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 166 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::wait_to_pull_until(unique_lock<mutex> &,TimePoint const & tp)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757351)

<a id="sym-1757328"></a>

## boost::concurrent::sync_timed_queue::wait_to_pull_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 168 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::wait_to_pull_for(unique_lock<mutex> & lk,chrono::duration<Rep,Period> const & dura)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757352)

<a id="sym-1757329"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 170 · prototype

```
T boost::concurrent::sync_timed_queue::pull(unique_lock<mutex> &)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757353)

<a id="sym-1757330"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 171 · prototype

```
T boost::concurrent::sync_timed_queue::pull(lock_guard<mutex> &)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757354)

<a id="sym-1757331"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 173 · prototype

```
void boost::concurrent::sync_timed_queue::pull(unique_lock<mutex> &,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757356)

<a id="sym-1757332"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 174 · prototype

```
void boost::concurrent::sync_timed_queue::pull(lock_guard<mutex> &,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757357)

<a id="sym-1757333"></a>

## boost::concurrent::sync_timed_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 176 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_pull(unique_lock<mutex> &,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757361)

<a id="sym-1757334"></a>

## boost::concurrent::sync_timed_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 177 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::try_pull(lock_guard<mutex> &,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757362)

<a id="sym-1757335"></a>

## boost::concurrent::sync_timed_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 179 · prototype

```
queue_op_status boost::concurrent::sync_timed_queue::wait_pull(unique_lock<mutex> & lk,T & elem)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757364)

<a id="sym-1757336"></a>

## boost::concurrent::sync_timed_queue::sync_timed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 181 · prototype

```
boost::concurrent::sync_timed_queue::sync_timed_queue(const sync_timed_queue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757337"></a>

## boost::concurrent::sync_timed_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 182 · prototype

```
sync_timed_queue & boost::concurrent::sync_timed_queue::operator =(const sync_timed_queue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757338"></a>

## boost::concurrent::sync_timed_queue::sync_timed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 183 · prototype

```
boost::concurrent::sync_timed_queue::sync_timed_queue(BOOST_THREAD_RV_REF (sync_timed_queue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1757339"></a>

## boost::concurrent::sync_timed_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 184 · prototype

```
sync_timed_queue & boost::concurrent::sync_timed_queue::operator =(BOOST_THREAD_RV_REF (sync_timed_queue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1757340"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 190 · function

```
void boost::concurrent::sync_timed_queue::push(const T & elem,chrono::time_point<clock,Duration> const & tp)
```

AST · строки 190–193

```
192 Вызывает super::push(stype(elem,tp))
```

<a id="sym-1757341"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 197 · function

```
void boost::concurrent::sync_timed_queue::push(const T & elem,chrono::duration<Rep,Period> const & dura)
```

AST · строки 197–200

```
199 Вызывает push(elem, clock::now() + dura)
```

<a id="sym-1757342"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 204 · function

```
void boost::concurrent::sync_timed_queue::push(BOOST_THREAD_RV_REF (T)elem,chrono::time_point<clock,Duration> const & tp)
```

AST · строки 204–207

```
206 Вызывает super::push(stype(boost::move(elem),tp))
```

<a id="sym-1757343"></a>

## boost::concurrent::sync_timed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 211 · function

```
void boost::concurrent::sync_timed_queue::push(BOOST_THREAD_RV_REF (T)elem,chrono::duration<Rep,Period> const & dura)
```

AST · строки 211–214

```
213 Вызывает push(boost::move(elem), clock::now() + dura)
```

<a id="sym-1757344"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 220 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(const T & elem,chrono::time_point<clock,Duration> const & tp)
```

AST · строки 220–223

```
222 Возвращает super::try_push(stype(elem,tp))
```

<a id="sym-1757345"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 227 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(const T & elem,chrono::duration<Rep,Period> const & dura)
```

AST · строки 227–230

```
229 Возвращает try_push(elem,clock::now() + dura)
```

<a id="sym-1757346"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 234 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(BOOST_THREAD_RV_REF (T)elem,chrono::time_point<clock,Duration> const & tp)
```

AST · строки 234–237

```
236 Возвращает super::try_push(stype(boost::move(elem), tp))
```

<a id="sym-1757347"></a>

## boost::concurrent::sync_timed_queue::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 241 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_push(BOOST_THREAD_RV_REF (T)elem,chrono::duration<Rep,Period> const & dura)
```

AST · строки 241–244

```
243 Возвращает try_push(boost::move(elem), clock::now() + dura)
```

<a id="sym-1757348"></a>

## boost::concurrent::sync_timed_queue::not_empty_and_time_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 248 · function

```
bool boost::concurrent::sync_timed_queue::not_empty_and_time_reached(unique_lock<mutex> & lk) const
```

AST · строки 248–251

```
250 Возвращает ! super::empty(lk) && clock::now() >= super::data_.top().time
```

<a id="sym-1757349"></a>

## boost::concurrent::sync_timed_queue::not_empty_and_time_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 254 · function

```
bool boost::concurrent::sync_timed_queue::not_empty_and_time_reached(lock_guard<mutex> & lk) const
```

AST · строки 254–257

```
256 Возвращает ! super::empty(lk) && clock::now() >= super::data_.top().time
```

<a id="sym-1757350"></a>

## boost::concurrent::sync_timed_queue::wait_to_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 261 · function

```
bool boost::concurrent::sync_timed_queue::wait_to_pull(unique_lock<mutex> & lk)
```

AST · строки 261–276

```
263 Цикл — for (;;)
265   Если (not_empty_and_time_reached(lk))
265     Возвращает false
266   Если (super::closed(lk))
266     Возвращает true
268   Вызывает super::wait_until_not_empty_or_closed(lk)
270   Если (not_empty_and_time_reached(lk))
270     Возвращает false
271   Если (super::closed(lk))
271     Возвращает true
273   Объявляет — const time_point tpmin(detail::limit_timepoint(super::data_.top().time));
274   Вызывает super::cond_.wait_until(lk, tpmin)
```

<a id="sym-1757351"></a>

## boost::concurrent::sync_timed_queue::wait_to_pull_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 279 · function

```
queue_op_status boost::concurrent::sync_timed_queue::wait_to_pull_until(unique_lock<mutex> & lk,TimePoint const & tp)
```

AST · строки 279–296

```
281 Цикл — for (;;)
283   Если (not_empty_and_time_reached(lk))
283     Возвращает queue_op_status::success
284   Если (super::closed(lk))
284     Возвращает queue_op_status::closed
285   Если (clock::now() >= tp)
285     Возвращает super::empty(lk) ? queue_op_status::timeout : queue_op_status::not_ready
287   Вызывает super::wait_until_not_empty_or_closed_until(lk, tp)
289   Если (not_empty_and_time_reached(lk))
289     Возвращает queue_op_status::success
290   Если (super::closed(lk))
290     Возвращает queue_op_status::closed
291   Если (clock::now() >= tp)
291     Возвращает super::empty(lk) ? queue_op_status::timeout : queue_op_status::not_ready
293   Объявляет — const time_point tpmin((std::min)(tp, detail::limit_timepoint(super::data_.top().time)));
294   Вызывает super::cond_.wait_until(lk, tpmin)
```

<a id="sym-1757352"></a>

## boost::concurrent::sync_timed_queue::wait_to_pull_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 300 · function

```
queue_op_status boost::concurrent::sync_timed_queue::wait_to_pull_for(unique_lock<mutex> & lk,chrono::duration<Rep,Period> const & dura)
```

AST · строки 300–318

```
302 Объявляет — const chrono::steady_clock::time_point tp(chrono::steady_clock::now() + chrono::duration_cast<chrono::steady_clock::duration>(dura));
303 Цикл — for (;;)
305   Если (not_empty_and_time_reached(lk))
305     Возвращает queue_op_status::success
306   Если (super::closed(lk))
306     Возвращает queue_op_status::closed
307   Если (chrono::steady_clock::now() >= tp)
307     Возвращает super::empty(lk) ? queue_op_status::timeout : queue_op_status::not_ready
309   Вызывает super::wait_until_not_empty_or_closed_until(lk, tp)
311   Если (not_empty_and_time_reached(lk))
311     Возвращает queue_op_status::success
312   Если (super::closed(lk))
312     Возвращает queue_op_status::closed
313   Если (chrono::steady_clock::now() >= tp)
313     Возвращает super::empty(lk) ? queue_op_status::timeout : queue_op_status::not_ready
315   Объявляет — const chrono::steady_clock::time_point tpmin((std::min)(tp, detail::convert_to_steady_clock_timepoint(super::data_.top().time)));
316   Вызывает super::cond_.wait_until(lk, tpmin)
```

<a id="sym-1757353"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 322 · function

```
T boost::concurrent::sync_timed_queue::pull(unique_lock<mutex> &)
```

AST · строки 322–329

```
324 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
325   Возвращает boost::move(super::data_.pull().data)
326   Ветка препроцессора — #else
327     Возвращает super::data_.pull().data
```

<a id="sym-1757354"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 332 · function

```
T boost::concurrent::sync_timed_queue::pull(lock_guard<mutex> &)
```

AST · строки 332–339

```
334 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
335   Возвращает boost::move(super::data_.pull().data)
336   Ветка препроцессора — #else
337     Возвращает super::data_.pull().data
```

<a id="sym-1757355"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 341 · function

```
T boost::concurrent::sync_timed_queue::pull()
```

AST · строки 341–347

```
343 Объявляет — unique_lock<mutex> lk(super::mtx_);
344 Объявляет — const bool has_been_closed = wait_to_pull(lk);
345 Если (has_been_closed)
345   Вызывает super::throw_if_closed(lk)
346 Возвращает pull(lk)
```

<a id="sym-1757356"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 351 · function

```
void boost::concurrent::sync_timed_queue::pull(unique_lock<mutex> &,T & elem)
```

AST · строки 351–358

```
353 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
354   Записывает в elem значение boost::move(super::data_.pull().data)
355   Ветка препроцессора — #else
356     Записывает в elem значение super::data_.pull().data
```

<a id="sym-1757357"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 361 · function

```
void boost::concurrent::sync_timed_queue::pull(lock_guard<mutex> &,T & elem)
```

AST · строки 361–368

```
363 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
364   Записывает в elem значение boost::move(super::data_.pull().data)
365   Ветка препроцессора — #else
366     Записывает в elem значение super::data_.pull().data
```

<a id="sym-1757358"></a>

## boost::concurrent::sync_timed_queue::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 371 · function

```
void boost::concurrent::sync_timed_queue::pull(T & elem)
```

AST · строки 371–377

```
373 Объявляет — unique_lock<mutex> lk(super::mtx_);
374 Объявляет — const bool has_been_closed = wait_to_pull(lk);
375 Если (has_been_closed)
375   Вызывает super::throw_if_closed(lk)
376 Вызывает pull(lk, elem)
```

<a id="sym-1757359"></a>

## boost::concurrent::sync_timed_queue::pull_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 383 · function

```
queue_op_status boost::concurrent::sync_timed_queue::pull_until(chrono::time_point<clock,Duration> const & tp,T & elem)
```

AST · строки 383–389

```
385 Объявляет — unique_lock<mutex> lk(super::mtx_);
386 Объявляет — const queue_op_status rc = wait_to_pull_until(lk, chrono::time_point_cast<typename time_point::duration>(tp));
387 Если (rc == queue_op_status::success)
387   Вызывает pull(lk, elem)
388 Возвращает rc
```

<a id="sym-1757360"></a>

## boost::concurrent::sync_timed_queue::pull_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 395 · function

```
queue_op_status boost::concurrent::sync_timed_queue::pull_for(chrono::duration<Rep,Period> const & dura,T & elem)
```

AST · строки 395–401

```
397 Объявляет — unique_lock<mutex> lk(super::mtx_);
398 Объявляет — const queue_op_status rc = wait_to_pull_for(lk, dura);
399 Если (rc == queue_op_status::success)
399   Вызывает pull(lk, elem)
400 Возвращает rc
```

<a id="sym-1757361"></a>

## boost::concurrent::sync_timed_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 405 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_pull(unique_lock<mutex> & lk,T & elem)
```

AST · строки 405–415

```
407 Если (not_empty_and_time_reached(lk))
409   Вызывает pull(lk, elem)
410   Возвращает queue_op_status::success
412 Если (super::closed(lk))
412   Возвращает queue_op_status::closed
413 Если (super::empty(lk))
413   Возвращает queue_op_status::empty
414 Возвращает queue_op_status::not_ready
```

<a id="sym-1757362"></a>

## boost::concurrent::sync_timed_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 417 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_pull(lock_guard<mutex> & lk,T & elem)
```

AST · строки 417–427

```
419 Если (not_empty_and_time_reached(lk))
421   Вызывает pull(lk, elem)
422   Возвращает queue_op_status::success
424 Если (super::closed(lk))
424   Возвращает queue_op_status::closed
425 Если (super::empty(lk))
425   Возвращает queue_op_status::empty
426 Возвращает queue_op_status::not_ready
```

<a id="sym-1757363"></a>

## boost::concurrent::sync_timed_queue::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 430 · function

```
queue_op_status boost::concurrent::sync_timed_queue::try_pull(T & elem)
```

AST · строки 430–434

```
432 Объявляет — lock_guard<mutex> lk(super::mtx_);
433 Возвращает try_pull(lk, elem)
```

<a id="sym-1757364"></a>

## boost::concurrent::sync_timed_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 438 · function

```
queue_op_status boost::concurrent::sync_timed_queue::wait_pull(unique_lock<mutex> & lk,T & elem)
```

AST · строки 438–444

```
440 Объявляет — const bool has_been_closed = wait_to_pull(lk);
441 Если (has_been_closed)
441   Возвращает queue_op_status::closed
442 Вызывает pull(lk, elem)
443 Возвращает queue_op_status::success
```

<a id="sym-1757365"></a>

## boost::concurrent::sync_timed_queue::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 447 · function

```
queue_op_status boost::concurrent::sync_timed_queue::wait_pull(T & elem)
```

AST · строки 447–451

```
449 Объявляет — unique_lock<mutex> lk(super::mtx_);
450 Возвращает wait_pull(lk, elem)
```

<a id="sym-1757366"></a>

## boost::concurrent::sync_timed_queue::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/sync_timed_queue.hpp, строка 455 · function

```
queue_op_status boost::concurrent::sync_timed_queue::nonblocking_pull(T & elem)
```

AST · строки 455–460

```
457 Объявляет — unique_lock<mutex> lk(super::mtx_, try_to_lock);
458 Если (! lk.owns_lock())
458   Возвращает queue_op_status::busy
459 Возвращает try_pull(lk, elem)
```

<a id="sym-1757367"></a>

## boost::csbl::devector::BOOST_COPYABLE_AND_MOVABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 28 · function

```
boost::csbl::devector::BOOST_COPYABLE_AND_MOVABLE(devector)
```

Границы Ctags · строки 28–32

```
32 Вызывает data_.push_back(boost::forward<U>(x))
```

<a id="sym-1757368"></a>

## boost::csbl::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 40 · function

```
boost::csbl::devector::devector()
```

AST · строки 40–40

```
40 Инициализирует — : front_index_(0)
40 Пустое тело функции.
```

<a id="sym-1757369"></a>

## boost::csbl::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 41 · function

```
boost::csbl::devector::devector(devector const & x)
```

AST · строки 41–44

```
42 Инициализирует — : data_(x.data_), front_index_(x.front_index_)
44 Пустое тело функции.
```

<a id="sym-1757370"></a>

## boost::csbl::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 45 · function

```
boost::csbl::devector::devector(BOOST_RV_REF (devector)x)
```

Границы Ctags · строки 45–48

```
48 Пустое тело функции.
```

<a id="sym-1757371"></a>

## boost::csbl::devector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 50 · function

```
devector & boost::csbl::devector::operator =(BOOST_COPY_ASSIGN_REF (devector)x)
```

Границы Ctags · строки 50–58

```
52 Если (&x != this)
54   Записывает в data_ значение x.data_
55   Записывает в front_index_ значение x.front_index_
57 Возвращает *this
```

<a id="sym-1757372"></a>

## boost::csbl::devector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 60 · function

```
devector & boost::csbl::devector::operator =(BOOST_RV_REF (devector)x)
```

Границы Ctags · строки 60–68

```
65 Записывает в data_ значение boost::move(x.data_)
66 Записывает в front_index_ значение x.front_index_
67 Возвращает *this
```

<a id="sym-1757373"></a>

## boost::csbl::devector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 70 · function

```
bool boost::csbl::devector::empty() const
```

Границы Ctags · строки 70–71

```
71 Возвращает data_.size() == front_index_
```

<a id="sym-1757374"></a>

## boost::csbl::devector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 73 · function

```
size_type boost::csbl::devector::size() const
```

Границы Ctags · строки 73–74

```
74 Возвращает data_.size() - front_index_
```

<a id="sym-1757375"></a>

## boost::csbl::devector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 76 · function

```
reference boost::csbl::devector::front()
```

Возвращает результат индексирования data_ значением front_index_. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

Границы Ctags · строки 76–77

```
77 Возвращает data_[front_index_]
```

<a id="sym-1757376"></a>

## boost::csbl::devector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 79 · function

```
const_reference boost::csbl::devector::front() const
```

Возвращает результат индексирования data_ значением front_index_. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

Границы Ctags · строки 79–80

```
80 Возвращает data_[front_index_]
```

<a id="sym-1757377"></a>

## boost::csbl::devector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 82 · function

```
reference boost::csbl::devector::back()
```

Возвращает результат data_.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–83

```
83 Возвращает data_.back()
```

<a id="sym-1757378"></a>

## boost::csbl::devector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 85 · function

```
const_reference boost::csbl::devector::back() const
```

Возвращает результат data_.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–86

```
86 Возвращает data_.back()
```

<a id="sym-1757379"></a>

## boost::csbl::devector::BOOST_MOVE_CONVERSION_AWARE_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/csbl/devector.hpp, строка 88 · function

```
boost::csbl::devector::BOOST_MOVE_CONVERSION_AWARE_CATCH(push_back,T,void,priv_push_back)
```

Границы Ctags · строки 88–97

```
92 Операция — ++front_index_
93 Если (empty())
94   Вызывает data_.clear()
95   Записывает в front_index_ значение 0
```

<a id="sym-1757380"></a>

## boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/cv_status.hpp, строка 18 · function

```
boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN(cv_status)
```

Текст тела в диапазоне Ctags · строки 18–22

```
20 Строка реализации — no_timeout,
21 Строка реализации — timeout
```

<a id="sym-1757381"></a>

## boost::detail::counter::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 29 · function

```
boost::detail::counter::counter(std::size_t value)
```

AST · строки 29–33

```
30 Инициализирует — : value_(value)
31 Пустое тело функции.
```

<a id="sym-1757382"></a>

## boost::detail::counter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 34 · function

```
counter & boost::detail::counter::operator =(counter const & rhs)
```

Границы Ctags · строки 34–38

```
36 Записывает в value_ значение rhs.value_
37 Возвращает *this
```

<a id="sym-1757383"></a>

## boost::detail::counter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 39 · function

```
counter & boost::detail::counter::operator =(std::size_t value)
```

Границы Ctags · строки 39–43

```
41 Записывает в value_ значение value
42 Возвращает *this
```

<a id="sym-1757384"></a>

## boost::detail::counter::operator std::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 45 · function

```
boost::detail::counter::operator std::size_t() const
```

Границы Ctags · строки 45–48

```
47 Возвращает value_
```

<a id="sym-1757385"></a>

## boost::detail::counter::operator std::size_t&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 49 · function

```
boost::detail::counter::operator std::size_t&()
```

Границы Ctags · строки 49–52

```
51 Возвращает value_
```

<a id="sym-1757386"></a>

## boost::detail::counter::inc_and_notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 54 · function

```
void boost::detail::counter::inc_and_notify_all()
```

AST · строки 54–58

```
56 Операция — ++value_
57 Вызывает cond_.notify_all()
```

<a id="sym-1757387"></a>

## boost::detail::counter::dec_and_notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 60 · function

```
void boost::detail::counter::dec_and_notify_all()
```

AST · строки 60–64

```
62 Операция — --value_
63 Вызывает cond_.notify_all()
```

<a id="sym-1757388"></a>

## boost::detail::counter::assign_and_notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 65 · function

```
void boost::detail::counter::assign_and_notify_all(counter const & rhs)
```

AST · строки 65–69

```
67 Записывает в value_ значение rhs.value_
68 Вызывает cond_.notify_all()
```

<a id="sym-1757389"></a>

## boost::detail::counter::assign_and_notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 70 · function

```
void boost::detail::counter::assign_and_notify_all(std::size_t value)
```

AST · строки 70–74

```
72 Записывает в value_ значение value
73 Вызывает cond_.notify_all()
```

<a id="sym-1757390"></a>

## boost::detail::counter_is_not_zero::counter_is_not_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 78 · function

```
boost::detail::counter_is_not_zero::counter_is_not_zero(counter const & count)
```

AST · строки 78–78

```
78 Инициализирует — : count_(count)
78 Пустое тело функции.
```

<a id="sym-1757391"></a>

## boost::detail::counter_is_not_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 79 · function

```
bool boost::detail::counter_is_not_zero::operator ()() const
```

Результат определяет оператор != для левого операнда count_ и правого операнда 0.

AST · строки 79–79

```
79 Возвращает count_ != 0
```

<a id="sym-1757392"></a>

## boost::detail::counter_is_zero::counter_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 84 · function

```
boost::detail::counter_is_zero::counter_is_zero(counter const & count)
```

AST · строки 84–84

```
84 Инициализирует — : count_(count)
84 Пустое тело функции.
```

<a id="sym-1757393"></a>

## boost::detail::counter_is_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 85 · function

```
bool boost::detail::counter_is_zero::operator ()() const
```

Результат определяет оператор == для левого операнда count_ и правого операнда 0.

AST · строки 85–85

```
85 Возвращает count_ == 0
```

<a id="sym-1757394"></a>

## boost::detail::is_zero::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 90 · function

```
boost::detail::is_zero::is_zero(std::size_t & count)
```

AST · строки 90–90

```
90 Инициализирует — : count_(count)
90 Пустое тело функции.
```

<a id="sym-1757395"></a>

## boost::detail::is_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 91 · function

```
bool boost::detail::is_zero::operator ()() const
```

Результат определяет оператор == для левого операнда count_ и правого операнда 0.

AST · строки 91–91

```
91 Возвращает count_ == 0
```

<a id="sym-1757396"></a>

## boost::detail::not_equal::not_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 96 · function

```
boost::detail::not_equal::not_equal(std::size_t & x,std::size_t & y)
```

AST · строки 96–96

```
96 Инициализирует — : x_(x), y_(y)
96 Пустое тело функции.
```

<a id="sym-1757397"></a>

## boost::detail::not_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/counter.hpp, строка 97 · function

```
bool boost::detail::not_equal::operator ()() const
```

Результат определяет оператор != для левого операнда x_ и правого операнда y_.

AST · строки 97–97

```
97 Возвращает x_ != y_
```

<a id="sym-1757398"></a>

## boost::detail::thread::force_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/force_cast.hpp, строка 23 · function

```
Return_Type & boost::detail::thread::force_cast(Argument_Type & rSrc)
```

Границы Ctags · строки 23–26

```
25 Возвращает (*reinterpret_cast<Return_Type *>(&rSrc))
```

<a id="sym-1757399"></a>

## boost::detail::thread::force_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/force_cast.hpp, строка 30 · function

```
const Return_Type & boost::detail::thread::force_cast(const Argument_Type & rSrc)
```

Границы Ctags · строки 30–33

```
32 Возвращает (*reinterpret_cast<const Return_Type *>(&rSrc))
```

<a id="sym-1757400"></a>

## boost::detail::function_wrapper::impl_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 30 · prototype

```
void boost::detail::function_wrapper::impl_base::call()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757401"></a>

## boost::detail::function_wrapper::impl_base::~impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 31 · function

```
boost::detail::function_wrapper::impl_base::~impl_base()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1757402"></a>

## boost::detail::function_wrapper::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 41 · function

```
boost::detail::function_wrapper::impl_type::impl_type(F const & f_)
```

AST · строки 41–43

```
42 Инициализирует — : f(f_)
43 Пустое тело функции.
```

<a id="sym-1757403"></a>

## boost::detail::function_wrapper::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 44 · function

```
boost::detail::function_wrapper::impl_type::impl_type(BOOST_THREAD_RV_REF (F)f_)
```

Границы Ctags · строки 44–46

```
46 Пустое тело функции.
```

<a id="sym-1757404"></a>

## boost::detail::function_wrapper::impl_type::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 48 · function

```
void boost::detail::function_wrapper::impl_type::call()
```

AST · строки 48–51

```
50 Если (impl)
50   Вызывает f()
```

<a id="sym-1757405"></a>

## boost::detail::function_wrapper::function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 58 · function

```
function_wrapper boost::detail::function_wrapper::function_wrapper(F const & f)
```

AST · строки 58–60

```
58 Инициализирует — : impl(new impl_type<F>(f))
60 Пустое тело функции.
```

<a id="sym-1757406"></a>

## boost::detail::function_wrapper::function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 63 · function

```
boost::detail::function_wrapper::function_wrapper(BOOST_THREAD_RV_REF (F)f)
```

Границы Ctags · строки 63–65

```
65 Пустое тело функции.
```

<a id="sym-1757407"></a>

## boost::detail::function_wrapper::function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 66 · function

```
boost::detail::function_wrapper::function_wrapper(BOOST_THREAD_RV_REF (function_wrapper)other)
```

Выполняет присваивание other.impl из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 66–70

```
69 Записывает в other.impl значение 0
```

<a id="sym-1757408"></a>

## boost::detail::function_wrapper::function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 71 · function

```
boost::detail::function_wrapper::function_wrapper()
```

AST · строки 71–74

```
72 Инициализирует — : impl(0)
73 Пустое тело функции.
```

<a id="sym-1757409"></a>

## boost::detail::function_wrapper::~function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 75 · function

```
boost::detail::function_wrapper::~function_wrapper()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1757410"></a>

## boost::detail::function_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 79 · function

```
function_wrapper & boost::detail::function_wrapper::operator =(BOOST_THREAD_RV_REF (function_wrapper)other)
```

Границы Ctags · строки 79–84

```
81 Записывает в impl значение other.impl
82 Записывает в other.impl значение 0
83 Возвращает *this
```

<a id="sym-1757411"></a>

## boost::detail::function_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/function_wrapper.hpp, строка 86 · function

```
void boost::detail::function_wrapper::operator ()()
```

Передаёт управление impl->call без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–87

```
87 Вызывает impl->call()
```

<a id="sym-1757412"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 59 · function

```
decltype((boost::forward<A0> (a0).* f)(boost::forward<Args> (args)...)) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0,BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 59–63

```
62 Возвращает (boost::forward<A0>(a0).*f)(boost::forward<Args>(args)...)
```

<a id="sym-1757413"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 66 · function

```
decltype((boost::forward<A0> (a0).* f)(boost::forward<Args> (args)...)) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0,BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 66–70

```
69 Возвращает (boost::forward<A0>(a0).*f)(boost::forward<Args>(args)...)
```

<a id="sym-1757414"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 74 · function

```
decltype(((* boost::forward<A0> (a0)).* f)(boost::forward<Args> (args)...)) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0,BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 74–78

```
77 Возвращает ((*boost::forward<A0>(a0)).*f)(boost::forward<Args>(args)...)
```

<a id="sym-1757415"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 81 · function

```
decltype(((* boost::forward<A0> (a0)).* f)(boost::forward<Args> (args)...)) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0,BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 81–85

```
84 Возвращает ((*boost::forward<A0>(a0)).*f)(boost::forward<Args>(args)...)
```

<a id="sym-1757416"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 97 · function

```
decltype(boost::forward<A0> (a0).* f) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0)
```

Границы Ctags · строки 97–101

```
100 Возвращает boost::forward<A0>(a0).*f
```

<a id="sym-1757417"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 105 · function

```
decltype((* boost::forward<A0> (a0)).* f) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0)
```

Границы Ctags · строки 105–109

```
108 Возвращает (*boost::forward<A0>(a0)).*f
```

<a id="sym-1757418"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 113 · function

```
decltype(boost::forward<A0> (a0).* f) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0)
```

Границы Ctags · строки 113–117

```
116 Возвращает boost::forward<A0>(a0).*f
```

<a id="sym-1757419"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 121 · function

```
decltype((* boost::forward<A0> (a0)).* f) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (A0)a0)
```

Границы Ctags · строки 121–125

```
124 Возвращает (*boost::forward<A0>(a0)).*f
```

<a id="sym-1757420"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 131 · function

```
decltype(boost::forward<Fp> (f)(boost::forward<Args> (args)...)) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 131–135

```
134 Возвращает boost::forward<Fp>(f)(boost::forward<Args>(args)...)
```

<a id="sym-1757421"></a>

## boost::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoke.hpp, строка 137 · function

```
decltype(boost::forward<Fp> (f)(boost::forward<Args> (args)...)) boost::detail::invoke(BOOST_THREAD_RV_REF (Fp)f,BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 137–141

```
140 Возвращает boost::forward<Fp>(f)(boost::forward<Args>(args)...)
```

<a id="sym-1757422"></a>

## boost::detail::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 60 · function

```
BOOST_SYMBOL_VISIBLE boost::detail::invoker::invoker(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (As)...args)
```

AST · строки 60–62

```
61 Инициализирует — : f_(boost::forward<F>(f), boost::forward<As>(args)...)
62 Пустое тело функции.
```

<a id="sym-1757423"></a>

## boost::detail::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 65 · function

```
BOOST_SYMBOL_VISIBLE boost::detail::invoker::invoker(BOOST_THREAD_RV_REF (invoker)f)
```

Границы Ctags · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-1757424"></a>

## boost::detail::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 69 · function

```
BOOST_SYMBOL_VISIBLE boost::detail::invoker::invoker(const invoker & f)
```

AST · строки 69–70

```
69 Инициализирует — : f_(f.f_)
70 Пустое тело функции.
```

<a id="sym-1757425"></a>

## boost::detail::invoker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 73 · function

```
BOOST_SYMBOL_VISIBLE invoker & boost::detail::invoker::operator =(BOOST_THREAD_RV_REF (invoker)f)
```

Границы Ctags · строки 73–80

```
75 Если (this != &f)
77   Записывает в f_ значение boost::move(BOOST_THREAD_RV(f).f_)
79 Возвращает *this
```

<a id="sym-1757426"></a>

## boost::detail::invoker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 83 · function

```
BOOST_SYMBOL_VISIBLE invoker & boost::detail::invoker::operator =(BOOST_THREAD_COPY_ASSIGN_REF (invoker)f)
```

Границы Ctags · строки 83–90

```
85 Если (this != &f)
87   Записывает в f_ значение f.f_
89 Возвращает *this
```

<a id="sym-1757427"></a>

## boost::detail::invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 92 · function

```
result_type boost::detail::invoker::operator ()()
```

AST · строки 92–96

```
94 Операция — typedef typename make_tuple_indices<1+sizeof...(Args), 1>::type Index;
95 Возвращает execute(Index())
```

<a id="sym-1757428"></a>

## boost::detail::invoker::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 100 · function

```
result_type boost::detail::invoker::execute(tuple_indices<Indices...>)
```

AST · строки 100–103

```
102 Возвращает detail::invoke(boost::move(csbl::get<0>(f_)), boost::move(csbl::get<Indices>(f_))...)
```

<a id="sym-1757429"></a>

## boost::detail::invoker_ret::invoker_ret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 121 · function

```
BOOST_SYMBOL_VISIBLE boost::detail::invoker_ret::invoker_ret(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (As)...args)
```

AST · строки 121–123

```
122 Инициализирует — : f_(boost::forward<F>(f), boost::forward<As>(args)...)
123 Пустое тело функции.
```

<a id="sym-1757430"></a>

## boost::detail::invoker_ret::invoker_ret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 126 · function

```
BOOST_SYMBOL_VISIBLE boost::detail::invoker_ret::invoker_ret(BOOST_THREAD_RV_REF (invoker_ret)f)
```

Границы Ctags · строки 126–127

```
127 Пустое тело функции.
```

<a id="sym-1757431"></a>

## boost::detail::invoker_ret::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 129 · function

```
result_type boost::detail::invoker_ret::operator ()()
```

AST · строки 129–133

```
131 Операция — typedef typename make_tuple_indices<1+sizeof...(Args), 1>::type Index;
132 Возвращает execute(Index())
```

<a id="sym-1757432"></a>

## boost::detail::invoker_ret::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/invoker.hpp, строка 137 · function

```
result_type boost::detail::invoker_ret::execute(tuple_indices<Indices...>)
```

AST · строки 137–140

```
139 Возвращает detail::invoke<R>(boost::move(csbl::get<0>(f_)), boost::move(csbl::get<Indices>(f_))...)
```

<a id="sym-1757433"></a>

## boost::thread_detail::lockable_wrapper::lockable_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/lockable_wrapper.hpp, строка 26 · function

```
boost::thread_detail::lockable_wrapper::lockable_wrapper(Mutex & m_)
```

AST · строки 26–28

```
26 Инициализирует — : m(&m_)
28 Пустое тело функции.
```

<a id="sym-1757434"></a>

## boost::thread_detail::lockable_adopt_wrapper::lockable_adopt_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/lockable_wrapper.hpp, строка 34 · function

```
boost::thread_detail::lockable_adopt_wrapper::lockable_adopt_wrapper(Mutex & m_)
```

AST · строки 34–36

```
34 Инициализирует — : m(&m_)
36 Пустое тело функции.
```

<a id="sym-1757435"></a>

## boost::thread_detail::terminal_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/log.hpp, строка 22 · function

```
boost::recursive_mutex & boost::thread_detail::terminal_mutex()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static boost::recursive_mutex mtx;
25 Возвращает mtx
```

<a id="sym-1757436"></a>

## boost::thread_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/log.hpp, строка 59 · function

```
dummy_stream_t const & boost::thread_detail::operator <<(dummy_stream_t const & os,T)
```

Границы Ctags · строки 59–62

```
61 Возвращает os
```

<a id="sym-1757437"></a>

## boost::thread_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/log.hpp, строка 64 · function

```
dummy_stream_t const & boost::thread_detail::operator <<(dummy_stream_t const & os,dummy_stream_t const &)
```

Границы Ctags · строки 64–67

```
66 Возвращает os
```

<a id="sym-1757438"></a>

## boost::thread_detail::allocator_destructor::allocator_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/memory.hpp, строка 37 · function

```
boost::thread_detail::allocator_destructor::allocator_destructor(_Alloc & a,size_type s)
```

AST · строки 37–39

```
38 Инициализирует — : alloc_(a), s_(s)
39 Пустое тело функции.
```

<a id="sym-1757439"></a>

## boost::thread_detail::allocator_destructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/memory.hpp, строка 40 · function

```
void boost::thread_detail::allocator_destructor::operator ()(pointer p)
```

AST · строки 40–44

```
42 Вызывает alloc_traits::destroy(alloc_, p)
43 Вызывает alloc_traits::deallocate(alloc_, p, s_)
```

<a id="sym-1757440"></a>

## boost::detail::thread_move_t::thread_move_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 42 · function

```
boost::detail::thread_move_t::thread_move_t(T & t_)
```

AST · строки 42–44

```
42 Инициализирует — : t(t_)
44 Пустое тело функции.
```

<a id="sym-1757441"></a>

## boost::detail::thread_move_t::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 46 · function

```
T & boost::detail::thread_move_t::operator *() const
```

Границы Ctags · строки 46–49

```
48 Возвращает t
```

<a id="sym-1757442"></a>

## boost::detail::thread_move_t::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 51 · function

```
T * boost::detail::thread_move_t::operator ->() const
```

Применяет унарный оператор & к t и возвращает результат.

AST · строки 51–54

```
53 Возвращает &t
```

<a id="sym-1757443"></a>

## boost::detail::thread_move_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 56 · prototype

```
void boost::detail::thread_move_t::operator =(thread_move_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757444"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 64 · function

```
enable_if<boost::is_convertible<T &,boost::detail::thread_move_t<T>>,boost::detail::thread_move_t<T>>::type boost::move(T & t)
```

AST · строки 64–67

```
66 Возвращает boost::detail::thread_move_t<T>(t)
```

<a id="sym-1757445"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 71 · function

```
boost::detail::thread_move_t<T> boost::move(boost::detail::thread_move_t<T> t)
```

AST · строки 71–74

```
73 Возвращает t
```

<a id="sym-1757446"></a>

## boost::detail::make_rv_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 194 · function

```
::boost::remove_cv<typename::boost::remove_reference<T>::type>::type boost::detail::make_rv_ref(T v)
```

AST · строки 194–197

```
196 Возвращает (BOOST_THREAD_RV_REF(typename ::boost::remove_cv<typename ::boost::remove_reference<T>::type>::type))(v)
```

<a id="sym-1757447"></a>

## boost::thread_detail::decay_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 355 · function

```
decay<T>::type boost::thread_detail::decay_copy(T && t)
```

AST · строки 355–358

```
357 Возвращает boost::forward<T>(t)
```

<a id="sym-1757448"></a>

## boost::thread_detail::decay_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/move.hpp, строка 369 · function

```
decay<T>::type boost::thread_detail::decay_copy(BOOST_THREAD_FWD_REF (T)t)
```

Границы Ctags · строки 369–372

```
371 Возвращает boost::forward<T>(t)
```

<a id="sym-1757449"></a>

## boost::detail::nullary_function::impl_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 32 · prototype

```
void boost::detail::nullary_function::impl_base::call()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757450"></a>

## boost::detail::nullary_function::impl_base::~impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 33 · function

```
boost::detail::nullary_function::impl_base::~impl_base()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1757451"></a>

## boost::detail::nullary_function::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 43 · function

```
boost::detail::nullary_function::impl_type::impl_type(F & f_)
```

AST · строки 43–45

```
44 Инициализирует — : f(f_)
45 Пустое тело функции.
```

<a id="sym-1757452"></a>

## boost::detail::nullary_function::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 47 · function

```
boost::detail::nullary_function::impl_type::impl_type(BOOST_THREAD_RV_REF (F)f_)
```

Границы Ctags · строки 47–49

```
49 Пустое тело функции.
```

<a id="sym-1757453"></a>

## boost::detail::nullary_function::impl_type::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 51 · function

```
void boost::detail::nullary_function::impl_type::call()
```

Передаёт управление f без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает f()
```

<a id="sym-1757454"></a>

## boost::detail::nullary_function::impl_type_ptr::impl_type_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 59 · function

```
boost::detail::nullary_function::impl_type_ptr::impl_type_ptr(void (* f_)())
```

AST · строки 59–61

```
60 Инициализирует — : f(f_)
61 Пустое тело функции.
```

<a id="sym-1757455"></a>

## boost::detail::nullary_function::impl_type_ptr::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 62 · function

```
void boost::detail::nullary_function::impl_type_ptr::call()
```

Передаёт управление f без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает f()
```

<a id="sym-1757456"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 70 · function

```
nullary_function boost::detail::nullary_function::nullary_function(void (* f)())
```

AST · строки 70–72

```
70 Инициализирует — : impl(new impl_type_ptr(f))
72 Пустое тело функции.
```

<a id="sym-1757457"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 76 · function

```
boost::detail::nullary_function::nullary_function(F & f,typename disable_if<is_same<typename decay<F>::type,nullary_function>,int * >::type=0)
```

AST · строки 76–80

```
78 Инициализирует — : impl(new impl_type<F>(f))
80 Пустое тело функции.
```

<a id="sym-1757458"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 83 · function

```
boost::detail::nullary_function::nullary_function(BOOST_THREAD_RV_REF (F)f,typename disable_if<is_same<typename decay<F>::type,nullary_function>,int * >::type=0)
```

Границы Ctags · строки 83–87

```
87 Пустое тело функции.
```

<a id="sym-1757459"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 89 · function

```
boost::detail::nullary_function::nullary_function()
```

AST · строки 89–92

```
90 Инициализирует — : impl()
91 Пустое тело функции.
```

<a id="sym-1757460"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 93 · function

```
boost::detail::nullary_function::nullary_function(nullary_function const & other)
```

AST · строки 93–96

```
93 Инициализирует — : impl(other.impl)
95 Пустое тело функции.
```

<a id="sym-1757461"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 97 · function

```
boost::detail::nullary_function::nullary_function(BOOST_THREAD_RV_REF (nullary_function)other)
```

Границы Ctags · строки 97–102

```
101 Вызывает BOOST_THREAD_RV(other).impl.reset()
```

<a id="sym-1757462"></a>

## boost::detail::nullary_function::~nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 108 · function

```
boost::detail::nullary_function::~nullary_function()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1757463"></a>

## boost::detail::nullary_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 112 · function

```
nullary_function & boost::detail::nullary_function::operator =(BOOST_THREAD_COPY_ASSIGN_REF (nullary_function)other)
```

Границы Ctags · строки 112–116

```
114 Записывает в impl значение other.impl
115 Возвращает *this
```

<a id="sym-1757464"></a>

## boost::detail::nullary_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 117 · function

```
nullary_function & boost::detail::nullary_function::operator =(BOOST_THREAD_RV_REF (nullary_function)other)
```

Границы Ctags · строки 117–126

```
119 Ветка препроцессора — #if defined BOOST_NO_CXX11_SMART_PTR
120   Записывает в impl значение BOOST_THREAD_RV(other).impl
121   Вызывает BOOST_THREAD_RV(other).impl.reset()
122   Ветка препроцессора — #else
123     Записывает в impl значение boost::move(other.impl)
125 Возвращает *this
```

<a id="sym-1757465"></a>

## boost::detail::nullary_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 129 · function

```
void boost::detail::nullary_function::operator ()()
```

AST · строки 129–130

```
130 Если (impl)
130   Вызывает impl->call()
```

<a id="sym-1757466"></a>

## boost::detail::nullary_function::impl_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 139 · prototype

```
R boost::detail::nullary_function::impl_base::call()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757467"></a>

## boost::detail::nullary_function::impl_base::~impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 140 · function

```
boost::detail::nullary_function::impl_base::~impl_base()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-1757468"></a>

## boost::detail::nullary_function::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 150 · function

```
boost::detail::nullary_function::impl_type::impl_type(F & f_)
```

AST · строки 150–152

```
151 Инициализирует — : f(f_)
152 Пустое тело функции.
```

<a id="sym-1757469"></a>

## boost::detail::nullary_function::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 154 · function

```
boost::detail::nullary_function::impl_type::impl_type(BOOST_THREAD_RV_REF (F)f_)
```

Границы Ctags · строки 154–156

```
156 Пустое тело функции.
```

<a id="sym-1757470"></a>

## boost::detail::nullary_function::impl_type::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 158 · function

```
R boost::detail::nullary_function::impl_type::call()
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает f()
```

<a id="sym-1757471"></a>

## boost::detail::nullary_function::impl_type_ptr::impl_type_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 166 · function

```
boost::detail::nullary_function::impl_type_ptr::impl_type_ptr(R (* f_)())
```

AST · строки 166–168

```
167 Инициализирует — : f(f_)
168 Пустое тело функции.
```

<a id="sym-1757472"></a>

## boost::detail::nullary_function::impl_type_ptr::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 170 · function

```
R boost::detail::nullary_function::impl_type_ptr::call()
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает f()
```

<a id="sym-1757473"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 178 · function

```
nullary_function boost::detail::nullary_function::nullary_function(R (* f)())
```

AST · строки 178–180

```
178 Инициализирует — : impl(new impl_type_ptr(f))
180 Пустое тело функции.
```

<a id="sym-1757474"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 183 · function

```
boost::detail::nullary_function::nullary_function(F & f)
```

AST · строки 183–185

```
183 Инициализирует — : impl(new impl_type<F>(f))
185 Пустое тело функции.
```

<a id="sym-1757475"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 188 · function

```
boost::detail::nullary_function::nullary_function(BOOST_THREAD_RV_REF (F)f)
```

Границы Ctags · строки 188–190

```
190 Пустое тело функции.
```

<a id="sym-1757476"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 192 · function

```
boost::detail::nullary_function::nullary_function(nullary_function const & other)
```

AST · строки 192–195

```
192 Инициализирует — : impl(other.impl)
194 Пустое тело функции.
```

<a id="sym-1757477"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 196 · function

```
boost::detail::nullary_function::nullary_function(BOOST_THREAD_RV_REF (nullary_function)other)
```

Границы Ctags · строки 196–201

```
200 Вызывает BOOST_THREAD_RV(other).impl.reset()
```

<a id="sym-1757478"></a>

## boost::detail::nullary_function::nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 207 · function

```
boost::detail::nullary_function::nullary_function()
```

AST · строки 207–210

```
208 Инициализирует — : impl()
209 Пустое тело функции.
```

<a id="sym-1757479"></a>

## boost::detail::nullary_function::~nullary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 211 · function

```
boost::detail::nullary_function::~nullary_function()
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-1757480"></a>

## boost::detail::nullary_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 215 · function

```
nullary_function & boost::detail::nullary_function::operator =(BOOST_THREAD_COPY_ASSIGN_REF (nullary_function)other)
```

Границы Ctags · строки 215–219

```
217 Записывает в impl значение other.impl
218 Возвращает *this
```

<a id="sym-1757481"></a>

## boost::detail::nullary_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 220 · function

```
nullary_function & boost::detail::nullary_function::operator =(BOOST_THREAD_RV_REF (nullary_function)other)
```

Границы Ctags · строки 220–229

```
222 Ветка препроцессора — #if defined BOOST_NO_CXX11_SMART_PTR
223   Записывает в impl значение BOOST_THREAD_RV(other).impl
224   Вызывает BOOST_THREAD_RV(other).impl.reset()
225   Ветка препроцессора — #else
226     Записывает в impl значение boost::move(other.impl)
228 Возвращает *this
```

<a id="sym-1757482"></a>

## boost::detail::nullary_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/nullary_function.hpp, строка 231 · function

```
R boost::detail::nullary_function::operator ()()
```

AST · строки 231–232

```
232 Если (impl)
232   Возвращает impl->call()
232 Иначе
232   Возвращает R()
```

<a id="sym-1757483"></a>

## boost::threads::chrono_details::steady_simplified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 65 · function

```
time_max_t boost::threads::chrono_details::steady_simplified()
```

Возвращает результат mach_absolute_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает mach_absolute_time()
```

<a id="sym-1757484"></a>

## boost::threads::chrono_details::compute_steady_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 70 · function

```
double boost::threads::chrono_details::compute_steady_factor(kern_return_t & err)
```

AST · строки 70–78

```
72 Объявляет — mach_timebase_info_data_t MachInfo;
73 Записывает в err значение mach_timebase_info(&MachInfo)
74 Если ( err != 0 )
75   Возвращает 0
77 Возвращает static_cast<double>(MachInfo.numer) / MachInfo.denom
```

<a id="sym-1757485"></a>

## boost::threads::chrono_details::steady_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 80 · function

```
time_max_t boost::threads::chrono_details::steady_full()
```

AST · строки 80–89

```
82 Объявляет — kern_return_t err;
83 Объявляет — const double factor = chrono_details::compute_steady_factor(err);
84 Если (err != 0)
86   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
88 Возвращает static_cast<time_max_t>(mach_absolute_time() * factor)
```

<a id="sym-1757486"></a>

## boost::threads::chrono_details::init_steady_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 94 · function

```
FP boost::threads::chrono_details::init_steady_clock(kern_return_t & err)
```

AST · строки 94–108

```
96 Объявляет — mach_timebase_info_data_t MachInfo;
97 Записывает в err значение mach_timebase_info(&MachInfo)
98 Если ( err != 0 )
100   Возвращает 0
103 Если (MachInfo.numer == MachInfo.denom)
105   Возвращает &chrono_details::steady_simplified
107 Возвращает &chrono_details::steady_full
```

<a id="sym-1757487"></a>

## boost::detail::ns_to_timespec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 117 · function

```
timespec boost::detail::ns_to_timespec(boost::time_max_t const & ns)
```

AST · строки 117–124

```
119 Объявляет — boost::time_max_t s = ns / 1000000000l;
120 Объявляет — timespec ts;
121 Записывает в ts.tv_sec значение static_cast<long> (s)
122 Записывает в ts.tv_nsec значение static_cast<long> (ns - s * 1000000000l)
123 Возвращает ts
```

<a id="sym-1757488"></a>

## boost::detail::timespec_to_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 125 · function

```
boost::time_max_t boost::detail::timespec_to_ns(timespec const & ts)
```

AST · строки 125–128

```
127 Возвращает static_cast<boost::time_max_t>(ts.tv_sec) * 1000000000l + ts.tv_nsec
```

<a id="sym-1757489"></a>

## boost::detail::platform_duration::platform_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 134 · function

```
boost::detail::platform_duration::platform_duration(timespec const & v)
```

AST · строки 134–134

```
134 Инициализирует — : ts_val(v)
134 Пустое тело функции.
```

<a id="sym-1757490"></a>

## boost::detail::platform_duration::getTs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 135 · function

```
timespec const & boost::detail::platform_duration::getTs() const
```

Границы Ctags · строки 135–135

```
135 Возвращает ts_val
```

<a id="sym-1757491"></a>

## boost::detail::platform_duration::platform_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 137 · function

```
boost::detail::platform_duration::platform_duration(boost::time_max_t const & ns=0)
```

AST · строки 137–137

```
137 Инициализирует — : ts_val(ns_to_timespec(ns))
137 Пустое тело функции.
```

<a id="sym-1757492"></a>

## boost::detail::platform_duration::getNs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 138 · function

```
boost::time_max_t boost::detail::platform_duration::getNs() const
```

Возвращает результат timespec_to_ns с аргументами ts_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает timespec_to_ns(ts_val)
```

<a id="sym-1757493"></a>

## boost::detail::platform_duration::platform_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 145 · function

```
boost::detail::platform_duration::platform_duration(boost::posix_time::time_duration const & rel_time)
```

AST · строки 145–154

```
147 Ветка препроцессора — #if defined BOOST_THREAD_CHRONO_POSIX_API || defined BOOST_THREAD_CHRONO_MAC_API
148   Записывает в ts_val.tv_sec значение rel_time.total_seconds()
149   Записывает в ts_val.tv_nsec значение static_cast<long>(rel_time.fractional_seconds() * (1000000000l / rel_time.ticks_per_second()))
150   Ветка препроцессора — #else
151     Записывает в ns_val значение static_cast<boost::time_max_t>(rel_time.total_seconds()) * 1000000000l
152     Обновляет ns_val операцией += с rel_time.fractional_seconds() * (1000000000l / rel_time.ticks_per_second())
```

<a id="sym-1757494"></a>

## boost::detail::platform_duration::platform_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 159 · function

```
boost::detail::platform_duration::platform_duration(chrono::duration<Rep,Period> const & d)
```

AST · строки 159–166

```
161 Ветка препроцессора — #if defined BOOST_THREAD_CHRONO_POSIX_API || defined BOOST_THREAD_CHRONO_MAC_API
162   Записывает в ts_val значение ns_to_timespec(chrono::ceil<chrono::nanoseconds>(d).count())
163   Ветка препроцессора — #else
164     Записывает в ns_val значение chrono::ceil<chrono::nanoseconds>(d).count()
```

<a id="sym-1757495"></a>

## boost::detail::platform_duration::getMs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 169 · function

```
boost::time_max_t boost::detail::platform_duration::getMs() const
```

AST · строки 169–183

```
171 Объявляет — const boost::time_max_t ns = getNs();
173 Если (ns >= 0)
176   Возвращает (ns + 999999) / 1000000
178 Иначе
181   Возвращает (ns - 999999) / 1000000
```

<a id="sym-1757496"></a>

## boost::detail::platform_duration::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 185 · function

```
platform_duration boost::detail::platform_duration::zero()
```

Возвращает результат platform_duration с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает platform_duration(0)
```

<a id="sym-1757497"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 198 · function

```
bool boost::detail::operator ==(platform_duration const & lhs,platform_duration const & rhs)
```

AST · строки 198–201

```
200 Возвращает lhs.getNs() == rhs.getNs()
```

<a id="sym-1757498"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 202 · function

```
bool boost::detail::operator !=(platform_duration const & lhs,platform_duration const & rhs)
```

AST · строки 202–205

```
204 Возвращает lhs.getNs() != rhs.getNs()
```

<a id="sym-1757499"></a>

## boost::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 206 · function

```
bool boost::detail::operator <(platform_duration const & lhs,platform_duration const & rhs)
```

AST · строки 206–209

```
208 Возвращает lhs.getNs() < rhs.getNs()
```

<a id="sym-1757500"></a>

## boost::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 210 · function

```
bool boost::detail::operator <=(platform_duration const & lhs,platform_duration const & rhs)
```

AST · строки 210–213

```
212 Возвращает lhs.getNs() <= rhs.getNs()
```

<a id="sym-1757501"></a>

## boost::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 214 · function

```
bool boost::detail::operator >(platform_duration const & lhs,platform_duration const & rhs)
```

AST · строки 214–217

```
216 Возвращает lhs.getNs() > rhs.getNs()
```

<a id="sym-1757502"></a>

## boost::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 218 · function

```
bool boost::detail::operator >=(platform_duration const & lhs,platform_duration const & rhs)
```

AST · строки 218–221

```
220 Возвращает lhs.getNs() >= rhs.getNs()
```

<a id="sym-1757503"></a>

## boost::detail::platform_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 223 · function

```
platform_duration boost::detail::platform_milliseconds(long const & ms)
```

Возвращает результат platform_duration с аргументами ms * 1000000l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает platform_duration(ms * 1000000l)
```

<a id="sym-1757504"></a>

## boost::detail::real_platform_timepoint::real_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 231 · function

```
boost::detail::real_platform_timepoint::real_platform_timepoint(timespec const & v)
```

AST · строки 231–231

```
231 Инициализирует — : dur(v)
231 Пустое тело функции.
```

<a id="sym-1757505"></a>

## boost::detail::real_platform_timepoint::getTs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 232 · function

```
timespec const & boost::detail::real_platform_timepoint::getTs() const
```

Возвращает результат dur.getTs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–232

```
232 Возвращает dur.getTs()
```

<a id="sym-1757506"></a>

## boost::detail::real_platform_timepoint::real_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 235 · function

```
boost::detail::real_platform_timepoint::real_platform_timepoint(boost::time_max_t const & ns)
```

AST · строки 235–235

```
235 Инициализирует — : dur(ns)
235 Пустое тело функции.
```

<a id="sym-1757507"></a>

## boost::detail::real_platform_timepoint::getNs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 236 · function

```
boost::time_max_t boost::detail::real_platform_timepoint::getNs() const
```

Возвращает результат dur.getNs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает dur.getNs()
```

<a id="sym-1757508"></a>

## boost::detail::real_platform_timepoint::real_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 239 · function

```
boost::detail::real_platform_timepoint::real_platform_timepoint(boost::system_time const & abs_time)
```

AST · строки 239–240

```
240 Инициализирует — : dur(abs_time - boost::posix_time::from_time_t(0))
240 Пустое тело функции.
```

<a id="sym-1757509"></a>

## boost::detail::real_platform_timepoint::real_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 245 · function

```
boost::detail::real_platform_timepoint::real_platform_timepoint(chrono::time_point<chrono::system_clock,Duration> const & abs_time)
```

AST · строки 245–246

```
246 Инициализирует — : dur(abs_time.time_since_epoch())
246 Пустое тело функции.
```

<a id="sym-1757510"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 253 · function

```
bool boost::detail::operator ==(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 253–256

```
255 Возвращает lhs.getNs() == rhs.getNs()
```

<a id="sym-1757511"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 257 · function

```
bool boost::detail::operator !=(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 257–260

```
259 Возвращает lhs.getNs() != rhs.getNs()
```

<a id="sym-1757512"></a>

## boost::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 261 · function

```
bool boost::detail::operator <(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 261–264

```
263 Возвращает lhs.getNs() < rhs.getNs()
```

<a id="sym-1757513"></a>

## boost::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 265 · function

```
bool boost::detail::operator <=(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 265–268

```
267 Возвращает lhs.getNs() <= rhs.getNs()
```

<a id="sym-1757514"></a>

## boost::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 269 · function

```
bool boost::detail::operator >(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 269–272

```
271 Возвращает lhs.getNs() > rhs.getNs()
```

<a id="sym-1757515"></a>

## boost::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 273 · function

```
bool boost::detail::operator >=(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 273–276

```
275 Возвращает lhs.getNs() >= rhs.getNs()
```

<a id="sym-1757516"></a>

## boost::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 278 · function

```
real_platform_timepoint boost::detail::operator +(real_platform_timepoint const & lhs,platform_duration const & rhs)
```

AST · строки 278–281

```
280 Возвращает real_platform_timepoint(lhs.getNs() + rhs.getNs())
```

<a id="sym-1757517"></a>

## boost::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 282 · function

```
real_platform_timepoint boost::detail::operator +(platform_duration const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 282–285

```
284 Возвращает real_platform_timepoint(lhs.getNs() + rhs.getNs())
```

<a id="sym-1757518"></a>

## boost::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 286 · function

```
platform_duration boost::detail::operator -(real_platform_timepoint const & lhs,real_platform_timepoint const & rhs)
```

AST · строки 286–289

```
288 Возвращает platform_duration(lhs.getNs() - rhs.getNs())
```

<a id="sym-1757519"></a>

## boost::detail::real_platform_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 293 · function

```
real_platform_timepoint boost::detail::real_platform_clock::now()
```

AST · строки 293–316

```
295 Ветка препроцессора — #if defined(BOOST_THREAD_CHRONO_WINDOWS_API)
296   Объявляет — boost::winapi::FILETIME_ ft;
297   Вызывает boost::winapi::GetSystemTimeAsFileTime(&ft)
298   Объявляет — boost::time_max_t ns = ((((static_cast<boost::time_max_t>(ft.dwHighDateTime) << 32) | ft.dwLowDateTime) - 116444736000000000LL) * 100LL);
299   Возвращает real_platform_timepoint(ns)
300   Ветка препроцессора — #elif defined(BOOST_THREAD_CHRONO_MAC_API)
301     Объявляет — timeval tv;
302     Вызывает ::gettimeofday(&tv, 0)
303     Объявляет — timespec ts;
304     Записывает в ts.tv_sec значение tv.tv_sec
305     Записывает в ts.tv_nsec значение tv.tv_usec * 1000
306     Возвращает real_platform_timepoint(ts)
307     Ветка препроцессора — #else
308       Объявляет — timespec ts;
309       Если ( ::clock_gettime( CLOCK_REALTIME, &ts ) )
311         Вызывает BOOST_ASSERT(0 && "Boost::Thread - clock_gettime(CLOCK_REALTIME) Internal Error")
312         Возвращает real_platform_timepoint(0)
314       Возвращает real_platform_timepoint(ts)
```

<a id="sym-1757520"></a>

## boost::detail::mono_platform_timepoint::mono_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 325 · function

```
boost::detail::mono_platform_timepoint::mono_platform_timepoint(timespec const & v)
```

AST · строки 325–325

```
325 Инициализирует — : dur(v)
325 Пустое тело функции.
```

<a id="sym-1757521"></a>

## boost::detail::mono_platform_timepoint::getTs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 326 · function

```
timespec const & boost::detail::mono_platform_timepoint::getTs() const
```

Возвращает результат dur.getTs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 326–326

```
326 Возвращает dur.getTs()
```

<a id="sym-1757522"></a>

## boost::detail::mono_platform_timepoint::mono_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 329 · function

```
boost::detail::mono_platform_timepoint::mono_platform_timepoint(boost::time_max_t const & ns)
```

AST · строки 329–329

```
329 Инициализирует — : dur(ns)
329 Пустое тело функции.
```

<a id="sym-1757523"></a>

## boost::detail::mono_platform_timepoint::getNs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 330 · function

```
boost::time_max_t boost::detail::mono_platform_timepoint::getNs() const
```

Возвращает результат dur.getNs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает dur.getNs()
```

<a id="sym-1757524"></a>

## boost::detail::mono_platform_timepoint::mono_platform_timepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 335 · function

```
boost::detail::mono_platform_timepoint::mono_platform_timepoint(chrono::time_point<chrono::steady_clock,Duration> const & abs_time)
```

AST · строки 335–336

```
336 Инициализирует — : dur(abs_time.time_since_epoch())
336 Пустое тело функции.
```

<a id="sym-1757525"></a>

## boost::detail::mono_platform_timepoint::getMax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 340 · function

```
mono_platform_timepoint boost::detail::mono_platform_timepoint::getMax()
```

AST · строки 340–351

```
342 Ветка препроцессора — #if defined BOOST_THREAD_CHRONO_POSIX_API || defined BOOST_THREAD_CHRONO_MAC_API
343   Объявляет — timespec ts;
344   Записывает в ts.tv_sec значение (std::numeric_limits<time_t>::max)()
345   Записывает в ts.tv_nsec значение 999999999
346   Возвращает mono_platform_timepoint(ts)
347   Ветка препроцессора — #else
348     Объявляет — boost::time_max_t ns = (std::numeric_limits<boost::time_max_t>::max)();
349     Возвращает mono_platform_timepoint(ns)
```

<a id="sym-1757526"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 357 · function

```
bool boost::detail::operator ==(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 357–360

```
359 Возвращает lhs.getNs() == rhs.getNs()
```

<a id="sym-1757527"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 361 · function

```
bool boost::detail::operator !=(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 361–364

```
363 Возвращает lhs.getNs() != rhs.getNs()
```

<a id="sym-1757528"></a>

## boost::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 365 · function

```
bool boost::detail::operator <(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 365–368

```
367 Возвращает lhs.getNs() < rhs.getNs()
```

<a id="sym-1757529"></a>

## boost::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 369 · function

```
bool boost::detail::operator <=(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 369–372

```
371 Возвращает lhs.getNs() <= rhs.getNs()
```

<a id="sym-1757530"></a>

## boost::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 373 · function

```
bool boost::detail::operator >(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 373–376

```
375 Возвращает lhs.getNs() > rhs.getNs()
```

<a id="sym-1757531"></a>

## boost::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 377 · function

```
bool boost::detail::operator >=(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 377–380

```
379 Возвращает lhs.getNs() >= rhs.getNs()
```

<a id="sym-1757532"></a>

## boost::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 382 · function

```
mono_platform_timepoint boost::detail::operator +(mono_platform_timepoint const & lhs,platform_duration const & rhs)
```

AST · строки 382–385

```
384 Возвращает mono_platform_timepoint(lhs.getNs() + rhs.getNs())
```

<a id="sym-1757533"></a>

## boost::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 386 · function

```
mono_platform_timepoint boost::detail::operator +(platform_duration const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 386–389

```
388 Возвращает mono_platform_timepoint(lhs.getNs() + rhs.getNs())
```

<a id="sym-1757534"></a>

## boost::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 390 · function

```
platform_duration boost::detail::operator -(mono_platform_timepoint const & lhs,mono_platform_timepoint const & rhs)
```

AST · строки 390–393

```
392 Возвращает platform_duration(lhs.getNs() - rhs.getNs())
```

<a id="sym-1757535"></a>

## boost::detail::mono_platform_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/platform_time.hpp, строка 397 · function

```
mono_platform_timepoint boost::detail::mono_platform_clock::now()
```

AST · строки 397–452

```
399 Ветка препроцессора — #if defined(BOOST_THREAD_CHRONO_WINDOWS_API)
400   Ветка препроцессора — #if defined(BOOST_THREAD_USES_CHRONO)
404     Объявляет — boost::winapi::LARGE_INTEGER_ freq;
405     Если ( !boost::winapi::QueryPerformanceFrequency( &freq ) )
407       Вызывает BOOST_ASSERT(0 && "Boost::Thread - QueryPerformanceFrequency Internal Error")
408       Возвращает mono_platform_timepoint(0)
410     Если ( freq.QuadPart <= 0 )
412       Вызывает BOOST_ASSERT(0 && "Boost::Thread - QueryPerformanceFrequency Internal Error")
413       Возвращает mono_platform_timepoint(0)
416     Объявляет — boost::winapi::LARGE_INTEGER_ pcount;
417     Объявляет — unsigned times=0;
418     Цикл с условием — while ( ! boost::winapi::QueryPerformanceCounter( &pcount ) )
420       Если ( ++times > 3 )
422         Вызывает BOOST_ASSERT(0 && "Boost::Thread - QueryPerformanceCounter Internal Error")
423         Возвращает mono_platform_timepoint(0)
427     Объявляет — long double ns = 1000000000.0L * pcount.QuadPart / freq.QuadPart;
428     Возвращает mono_platform_timepoint(static_cast<boost::time_max_t>(ns))
429     Ветка препроцессора — #else
432       Объявляет — win32::ticks_type msec = win32::gettickcount64();
433       Возвращает mono_platform_timepoint(msec * 1000000)
435   Ветка препроцессора — #elif defined(BOOST_THREAD_CHRONO_MAC_API)
436     Объявляет — kern_return_t err;
437     Объявляет — threads::chrono_details::FP fp = threads::chrono_details::init_steady_clock(err);
438     Если ( err != 0 )
440       Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
442     Возвращает mono_platform_timepoint(fp())
443     Ветка препроцессора — #else
444       Объявляет — timespec ts;
445       Если ( ::clock_gettime( CLOCK_MONOTONIC, &ts ) )
447         Вызывает BOOST_ASSERT(0 && "Boost::Thread - clock_gettime(CLOCK_MONOTONIC) Internal Error")
448         Возвращает mono_platform_timepoint(0)
450       Возвращает mono_platform_timepoint(ts)
```

<a id="sym-1757536"></a>

## boost::detail::thread::singleton::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/singleton.hpp, строка 26 · prototype

```
boost::detail::thread::singleton::singleton()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757539)

<a id="sym-1757537"></a>

## boost::detail::thread::singleton::~singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/singleton.hpp, строка 27 · prototype

```
boost::detail::thread::singleton::~singleton()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757540)

<a id="sym-1757538"></a>

## boost::detail::thread::singleton::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/singleton.hpp, строка 30 · prototype

```
T & boost::detail::thread::singleton::instance()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757541)

<a id="sym-1757539"></a>

## boost::detail::thread::singleton::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/singleton.hpp, строка 35 · function

```
boost::detail::thread::singleton::singleton()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-1757540"></a>

## boost::detail::thread::singleton::~singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/singleton.hpp, строка 41 · function

```
boost::detail::thread::singleton::~singleton()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1757541"></a>

## boost::detail::thread::singleton::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/singleton.hpp, строка 47 · function

```
T & boost::detail::thread::singleton::instance()
```

Границы Ctags · строки 47–53

```
51 Объявляет — static singleton<T> s_oT;
52 Возвращает (s_oT)
```

<a id="sym-1757542"></a>

## boost::thread_detail::string_to_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/string_to_unsigned.hpp, строка 16 · function

```
bool boost::thread_detail::string_to_unsigned(std::string const & s,unsigned & v)
```

AST · строки 16–50

```
18 Записывает в v значение 0
20 Если ( s.empty() )
22   Возвращает false
25 Цикл — for( char const* p = s.c_str(); *p; ++p )
27   Объявляет — unsigned char ch = static_cast<unsigned char>( *p );
29   Если ( ch < '0' || ch > '9' )
31     Возвращает false
34   Если ( v > UINT_MAX / 10 )
36     Возвращает false
39   Объявляет — unsigned q = static_cast<unsigned>( ch - '0' );
41   Если ( v == UINT_MAX / 10 && q > UINT_MAX % 10 )
43     Возвращает false
46   Записывает в v значение v * 10 + q
49 Возвращает true
```

<a id="sym-1757543"></a>

## boost::thread_detail::string_trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/string_trim.hpp, строка 15 · function

```
std::string boost::thread_detail::string_trim(std::string const & s)
```

AST · строки 15–24

```
17 Объявляет — std::size_t i = s.find_first_not_of( " \t\r\n" );
19 Если ( i == std::string::npos )
19   Возвращает std::string()
21 Объявляет — std::size_t j = s.find_last_not_of( " \t\r\n" );
23 Возвращает s.substr( i, j + 1 - i )
```

<a id="sym-1757544"></a>

## boost::detail::thread_data::thread_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 72 · function

```
thread_data boost::detail::thread_data::thread_data(BOOST_THREAD_RV_REF (F)f_,BOOST_THREAD_RV_REF (ArgTypes)...args_)
```

Границы Ctags · строки 72–74

```
74 Пустое тело функции.
```

<a id="sym-1757545"></a>

## boost::detail::thread_data::run2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 76 · function

```
void boost::detail::thread_data::run2(tuple_indices<Indices...>)
```

AST · строки 76–80

```
79 Вызывает detail::invoke(std::move(std::get<0>(fp)), std::move(std::get<Indices>(fp))...)
```

<a id="sym-1757546"></a>

## boost::detail::thread_data::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 81 · function

```
void boost::detail::thread_data::run()
```

AST · строки 81–86

```
83 Операция — typedef typename make_tuple_indices<std::tuple_size<std::tuple<F, ArgTypes...> >::value, 1>::type index_type;
85 Вызывает run2(index_type())
```

<a id="sym-1757547"></a>

## boost::thread::release_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 173 · prototype

```
void boost::thread::release_handle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757548"></a>

## boost::thread::start_thread_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 178 · prototype

```
bool boost::thread::start_thread_noexcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757549"></a>

## boost::thread::start_thread_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 179 · prototype

```
bool boost::thread::start_thread_noexcept(const attributes & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757550"></a>

## boost::thread::start_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 180 · function

```
void boost::thread::start_thread()
```

AST · строки 180–186

```
182 Если (!start_thread_noexcept())
184   Вызывает boost::throw_exception(thread_resource_error())
```

<a id="sym-1757551"></a>

## boost::thread::start_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 187 · function

```
void boost::thread::start_thread(const attributes & attr)
```

AST · строки 187–193

```
189 Если (!start_thread_noexcept(attr))
191   Вызывает boost::throw_exception(thread_resource_error())
```

<a id="sym-1757552"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 195 · prototype

```
boost::thread::thread(detail::thread_data_ptr data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757553"></a>

## boost::thread::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 197 · prototype

```
detail::thread_data_ptr get_thread_info boost::thread::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1757554"></a>

## boost::thread::make_thread_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 202 · function

```
detail::thread_data_ptr boost::thread::make_thread_info(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_RV_REF (ArgTypes)...args)
```

Границы Ctags · строки 202–210

```
204 Возвращает detail::thread_data_ptr(detail::heap_new< detail::thread_data<typename boost::remove_reference<F>::type, ArgTypes...> >( boost::forward<F>(f), boost::forward<ArgTypes>(args)... ) )
```

<a id="sym-1757555"></a>

## boost::thread::make_thread_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 213 · function

```
detail::thread_data_ptr boost::thread::make_thread_info(BOOST_THREAD_RV_REF (F)f)
```

AST · строки 213–217

```
215 Возвращает detail::thread_data_ptr(detail::heap_new<detail::thread_data<typename boost::remove_reference<F>::type> >( boost::forward<F>(f)))
```

<a id="sym-1757556"></a>

## boost::thread::make_thread_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 219 · function

```
detail::thread_data_ptr boost::thread::make_thread_info(void (* f)())
```

AST · строки 219–223

```
221 Возвращает detail::thread_data_ptr(detail::heap_new<detail::thread_data<void(*)()> >( boost::forward<void(*)()>(f)))
```

<a id="sym-1757557"></a>

## boost::thread::make_thread_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 226 · function

```
detail::thread_data_ptr boost::thread::make_thread_info(F f,typename disable_if_c<is_same<typename decay<F>::type,thread>::value,dummy * >::type=0)
```

AST · строки 226–234

```
233 Возвращает detail::thread_data_ptr(detail::heap_new<detail::thread_data<F> >(f))
```

<a id="sym-1757558"></a>

## boost::thread::make_thread_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 236 · function

```
detail::thread_data_ptr boost::thread::make_thread_info(BOOST_THREAD_RV_REF (F)f)
```

AST · строки 236–239

```
238 Возвращает detail::thread_data_ptr(detail::heap_new<detail::thread_data<F> >(f))
```

<a id="sym-1757559"></a>

## boost::thread::~thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 249 · function

```
boost::thread::~thread()
```

AST · строки 249–259

```
252 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_THREAD_DESTRUCTOR_CALLS_TERMINATE_IF_JOINABLE
253   Если (joinable())
254     Вызывает std::terminate()
256   Ветка препроцессора — #else
257     Вызывает detach()
```

<a id="sym-1757560"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 264 · function

```
boost::thread::thread(BOOST_THREAD_RV_REF (F)f)
```

AST · строки 264–270

```
266 Инициализирует — : thread_info(make_thread_info(thread_detail::decay_copy(boost::forward<F>(f))))
269 Вызывает start_thread()
```

<a id="sym-1757561"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 274 · function

```
boost::thread::thread(attributes const & attrs,BOOST_THREAD_RV_REF (F)f)
```

AST · строки 274–278

```
274 Инициализирует — : thread_info(make_thread_info(thread_detail::decay_copy(boost::forward<F>(f))))
277 Вызывает start_thread(attrs)
```

<a id="sym-1757562"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 283 · function

```
boost::thread::thread(F f)
```

AST · строки 283–287

```
283 Инициализирует — : thread_info(make_thread_info(f))
286 Вызывает start_thread()
```

<a id="sym-1757563"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 289 · function

```
boost::thread::thread(attributes const & attrs,F f)
```

AST · строки 289–293

```
289 Инициализирует — : thread_info(make_thread_info(f))
292 Вызывает start_thread(attrs)
```

<a id="sym-1757564"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 296 · function

```
boost::thread::thread(F f,typename disable_if_c<boost::thread_detail::is_rv<F>::value,dummy * >::type=0)
```

AST · строки 296–306

```
302 Инициализирует — : thread_info(make_thread_info(f))
305 Вызывает start_thread()
```

<a id="sym-1757565"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 308 · function

```
boost::thread::thread(attributes const & attrs,F f,typename disable_if<boost::thread_detail::is_rv<F>,dummy * >::type=0)
```

AST · строки 308–315

```
311 Инициализирует — : thread_info(make_thread_info(f))
314 Вызывает start_thread(attrs)
```

<a id="sym-1757566"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 318 · function

```
boost::thread::thread(BOOST_THREAD_RV_REF (F)f,typename disable_if<is_same<typename decay<F>::type,thread>,dummy * >::type=0)
```

Передаёт управление start_thread без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 318–328

```
327 Вызывает start_thread()
```

<a id="sym-1757567"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 331 · function

```
boost::thread::thread(attributes const & attrs,BOOST_THREAD_RV_REF (F)f)
```

Передаёт управление start_thread с аргументами attrs. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 331–339

```
338 Вызывает start_thread(attrs)
```

<a id="sym-1757568"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 341 · function

```
boost::thread::thread(BOOST_THREAD_RV_REF (thread)x)
```

Границы Ctags · строки 341–345

```
343 Записывает в thread_info значение BOOST_THREAD_RV(x).thread_info
344 Вызывает BOOST_THREAD_RV(x).thread_info.reset()
```

<a id="sym-1757569"></a>

## boost::thread::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 356 · function

```
thread & boost::thread::operator =(BOOST_THREAD_RV_REF (thread)other)
```

Границы Ctags · строки 356–367

```
359 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_THREAD_MOVE_ASSIGN_CALLS_TERMINATE_IF_JOINABLE
360   Если (joinable())
360     Вызывает std::terminate()
361   Ветка препроцессора — #else
362     Вызывает detach()
364 Записывает в thread_info значение BOOST_THREAD_RV(other).thread_info
365 Вызывает BOOST_THREAD_RV(other).thread_info.reset()
366 Возвращает *this
```

<a id="sym-1757570"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 371 · function

```
boost::thread::thread(F && f,Arg && arg,Args &&...args)
```

AST · строки 371–380

```
371 Инициализирует — : thread_info(make_thread_info( thread_detail::decay_copy(boost::forward<F>(f)), thread_detail::decay_copy(boost::forward<Arg>(arg)), thread_detail::decay_copy(boost::forward<Args>(args))...) )
379 Вызывает start_thread()
```

<a id="sym-1757571"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 382 · function

```
boost::thread::thread(attributes const & attrs,F && f,Arg && arg,Args &&...args)
```

AST · строки 382–391

```
382 Инициализирует — : thread_info(make_thread_info( thread_detail::decay_copy(boost::forward<F>(f)), thread_detail::decay_copy(boost::forward<Arg>(arg)), thread_detail::decay_copy(boost::forward<Args>(args))...) )
390 Вызывает start_thread(attrs)
```

<a id="sym-1757572"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 394 · function

```
boost::thread::thread(F f,A1 a1,typename disable_if<boost::thread_detail::is_convertible<F &,thread_attributes>,dummy * >::type=0)
```

AST · строки 394–398

```
394 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1)))
397 Вызывает start_thread()
```

<a id="sym-1757573"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 400 · function

```
boost::thread::thread(F f,A1 a1,A2 a2)
```

AST · строки 400–404

```
400 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2)))
403 Вызывает start_thread()
```

<a id="sym-1757574"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 407 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3)
```

AST · строки 407–411

```
407 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3)))
410 Вызывает start_thread()
```

<a id="sym-1757575"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 414 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 414–418

```
414 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3,a4)))
417 Вызывает start_thread()
```

<a id="sym-1757576"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 421 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 421–425

```
421 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3,a4,a5)))
424 Вызывает start_thread()
```

<a id="sym-1757577"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 428 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 428–432

```
428 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3,a4,a5,a6)))
431 Вызывает start_thread()
```

<a id="sym-1757578"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 435 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 435–439

```
435 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3,a4,a5,a6,a7)))
438 Вызывает start_thread()
```

<a id="sym-1757579"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 442 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 442–446

```
442 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3,a4,a5,a6,a7,a8)))
445 Вызывает start_thread()
```

<a id="sym-1757580"></a>

## boost::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 449 · function

```
boost::thread::thread(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 449–453

```
449 Инициализирует — : thread_info(make_thread_info(boost::bind(boost::type<void>(),f,a1,a2,a3,a4,a5,a6,a7,a8,a9)))
452 Вызывает start_thread()
```

<a id="sym-1757581"></a>

## boost::thread::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 455 · function

```
void boost::thread::swap(thread & x)
```

Передаёт управление thread_info.swap с аргументами x.thread_info. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает thread_info.swap(x.thread_info)
```

<a id="sym-1757582"></a>

## boost::thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 461 · prototype

```
id boost::thread::get_id() const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757619)

<a id="sym-1757583"></a>

## boost::thread::joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 463 · prototype

```
bool boost::thread::joinable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1757584"></a>

## boost::thread::join_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 465 · prototype

```
bool boost::thread::join_noexcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757585"></a>

## boost::thread::do_try_join_until_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 466 · prototype

```
bool boost::thread::do_try_join_until_noexcept(detail::internal_platform_timepoint const & timeout,bool & res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757586"></a>

## boost::thread::do_try_join_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 467 · prototype

```
bool boost::thread::do_try_join_until(detail::internal_platform_timepoint const & timeout)
```

[Разбор связанной реализации](symbols-1758.md#sym-1757622)

<a id="sym-1757587"></a>

## boost::thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 469 · prototype

```
void boost::thread::join()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757621)

<a id="sym-1757588"></a>

## boost::thread::try_join_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 473 · function

```
bool boost::thread::try_join_until(const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 473–476

```
475 Возвращает do_try_join_until(boost::detail::internal_platform_timepoint(t))
```

<a id="sym-1757589"></a>

## boost::thread::try_join_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 479 · function

```
bool boost::thread::try_join_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 479–491

```
481 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
482 Объявляет — common_duration d(t - Clock::now());
483 Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
484 Цикл с условием — while ( ! try_join_until(detail::internal_chrono_clock::now() + d) )
486   Записывает в d значение t - Clock::now()
487   Если ( d <= common_duration::zero() )
487     Возвращает false
488   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
490 Возвращает true
```

<a id="sym-1757590"></a>

## boost::thread::try_join_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 494 · function

```
bool boost::thread::try_join_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 494–497

```
496 Возвращает try_join_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1757591"></a>

## boost::thread::timed_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 500 · function

```
bool boost::thread::timed_join(const system_time & abs_time)
```

AST · строки 500–516

```
502 Объявляет — const detail::real_platform_timepoint ts(abs_time);
503 Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
504   Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
505   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
506   Цикл с условием — while ( ! do_try_join_until(detail::internal_platform_clock::now() + d) )
508     Записывает в d значение ts - detail::real_platform_clock::now()
509     Если ( d <= detail::platform_duration::zero() )
509       Возвращает false
510     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
512   Возвращает true
513   Ветка препроцессора — #else
514     Возвращает do_try_join_until(ts)
```

<a id="sym-1757592"></a>

## boost::thread::timed_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 519 · function

```
bool boost::thread::timed_join(TimeDuration const & rel_time)
```

AST · строки 519–535

```
521 Объявляет — detail::platform_duration d(rel_time);
522 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
523   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
524   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
525   Цикл с условием — while ( ! do_try_join_until(detail::internal_platform_clock::now() + d) )
527     Записывает в d значение ts - detail::mono_platform_clock::now()
528     Если ( d <= detail::platform_duration::zero() )
528       Возвращает false
529     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
531   Возвращает true
532   Ветка препроцессора — #else
533     Возвращает do_try_join_until(detail::internal_platform_clock::now() + d)
```

<a id="sym-1757593"></a>

## boost::thread::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 537 · prototype

```
void boost::thread::detach()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 257](symbols-1758.md#sym-1757559) · [строка 362](symbols-1758.md#sym-1757569)

<a id="sym-1757594"></a>

## boost::thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 539 · prototype

```
unsigned boost::thread::hardware_concurrency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757595"></a>

## boost::thread::physical_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 540 · prototype

```
unsigned boost::thread::physical_concurrency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757596"></a>

## boost::thread::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 544 · prototype

```
native_handle_type boost::thread::native_handle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757597"></a>

## boost::thread::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 549 · prototype

```
bool boost::thread::operator ==(const thread & other) const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757624)

Комментарий исходника

```
Use thread::id when comparisions are needed
backwards compatibility
```

<a id="sym-1757598"></a>

## boost::thread::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 550 · prototype

```
bool boost::thread::operator !=(const thread & other) const
```

[Разбор связанной реализации](symbols-1758.md#sym-1757625)

<a id="sym-1757599"></a>

## boost::thread::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 553 · function

```
void boost::thread::yield()
```

Передаёт управление this_thread::yield без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 553–556

```
555 Вызывает this_thread::yield()
```

<a id="sym-1757600"></a>

## boost::thread::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 558 · function

```
void boost::thread::sleep(const system_time & xt)
```

Передаёт управление this_thread::sleep с аргументами xt. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает this_thread::sleep(xt)
```

<a id="sym-1757601"></a>

## boost::thread::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 566 · prototype

```
void boost::thread::interrupt()
```

Комментарий исходника

```
extensions
```

<a id="sym-1757602"></a>

## boost::thread::interruption_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 567 · prototype

```
bool boost::thread::interruption_requested() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1757603"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 571 · function

```
void boost::swap(thread & lhs,thread & rhs)
```

Возвращает результат lhs.swap с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает lhs.swap(rhs)
```

<a id="sym-1757604"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 577 · function

```
thread && boost::move(thread & t)
```

Границы Ctags · строки 577–580

```
579 Возвращает static_cast<thread&&>(t)
```

<a id="sym-1757605"></a>

## boost::this_thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 588 · prototype

```
thread::id boost::this_thread::get_id()
```

[Разбор связанной реализации](symbols-1758.md#sym-1757620)

<a id="sym-1757606"></a>

## boost::this_thread::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 594 · function

```
BOOST_SYMBOL_VISIBLE void boost::this_thread::sleep(::boost::xtime const & abs_time)
```

AST · строки 594–597

```
596 Вызывает sleep(system_time(abs_time))
```

<a id="sym-1757607"></a>

## boost::thread::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 609 · function

```
std::size_t boost::thread::hash_value(const thread::id & v)
```

AST · строки 609–616

```
611 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_BASIC_THREAD_ID
612   Возвращает hash_value(v.thread_data)
613   Ветка препроцессора — #else
614     Возвращает hash_value(v.thread_data.get())
```

<a id="sym-1757608"></a>

## boost::thread::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 637 · function

```
boost::thread::id::id(data thread_data_)
```

AST · строки 637–639

```
637 Инициализирует — : thread_data(thread_data_)
639 Пустое тело функции.
```

<a id="sym-1757609"></a>

## boost::thread::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 643 · function

```
boost::thread::id::id()
```

Границы Ctags · строки 643–649

```
649 Пустое тело функции.
```

<a id="sym-1757610"></a>

## boost::thread::id::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 651 · function

```
bool boost::thread::id::operator ==(const id & y) const
```

Результат определяет оператор == для левого операнда thread_data и правого операнда y.thread_data.

AST · строки 651–654

```
653 Возвращает thread_data==y.thread_data
```

<a id="sym-1757611"></a>

## boost::thread::id::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 656 · function

```
bool boost::thread::id::operator !=(const id & y) const
```

Результат определяет оператор != для левого операнда thread_data и правого операнда y.thread_data.

AST · строки 656–659

```
658 Возвращает thread_data!=y.thread_data
```

<a id="sym-1757612"></a>

## boost::thread::id::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 661 · function

```
bool boost::thread::id::operator <(const id & y) const
```

Результат определяет оператор < для левого операнда thread_data и правого операнда y.thread_data.

AST · строки 661–664

```
663 Возвращает thread_data<y.thread_data
```

<a id="sym-1757613"></a>

## boost::thread::id::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 666 · function

```
bool boost::thread::id::operator >(const id & y) const
```

Результат определяет оператор < для левого операнда y.thread_data и правого операнда thread_data.

AST · строки 666–669

```
668 Возвращает y.thread_data<thread_data
```

<a id="sym-1757614"></a>

## boost::thread::id::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 671 · function

```
bool boost::thread::id::operator <=(const id & y) const
```

AST · строки 671–674

```
673 Возвращает !(y.thread_data<thread_data)
```

<a id="sym-1757615"></a>

## boost::thread::id::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 676 · function

```
bool boost::thread::id::operator >=(const id & y) const
```

AST · строки 676–679

```
678 Возвращает !(thread_data<y.thread_data)
```

<a id="sym-1757616"></a>

## boost::thread::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 686 · function

```
BOOST_SYMBOL_VISIBLE std::basic_ostream<charT,traits> & boost::thread::operator <<(std::basic_ostream<charT,traits> & os,const id & x)
```

AST · строки 686–697

```
688 Если (x.thread_data)
690   Объявляет — io::ios_flags_saver ifs( os );
691   Возвращает os<< std::hex << x.thread_data
693 Иначе
695   Возвращает os<<"{Not-any-thread}"
```

<a id="sym-1757617"></a>

## boost::thread::id::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 702 · function

```
BOOST_SYMBOL_VISIBLE std::basic_ostream<charT,traits> & boost::thread::id::print(std::basic_ostream<charT,traits> & os) const
```

AST · строки 702–713

```
704 Если (thread_data)
706   Объявляет — io::ios_flags_saver ifs( os );
707   Возвращает os<< std::hex << thread_data
709 Иначе
711   Возвращает os<<"{Not-any-thread}"
```

<a id="sym-1757618"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 723 · function

```
std::size_t boost::hash_value(const thread::id & v)
```

AST · строки 723–730

```
725 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_BASIC_THREAD_ID
726   Возвращает hash_value(v.thread_data)
727   Ветка препроцессора — #else
728     Возвращает hash_value(v.thread_data.get())
```

<a id="sym-1757619"></a>

## boost::thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 735 · function

```
thread::id boost::thread::get_id() const
```

AST · строки 735–743

```
737 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_BASIC_THREAD_ID
738   Возвращает const_cast<thread*>(this)->native_handle()
739   Ветка препроцессора — #else
740     Объявляет — detail::thread_data_ptr const local_thread_info=(get_thread_info)();
741     Возвращает (local_thread_info? id(local_thread_info) : id())
```

<a id="sym-1757620"></a>

## boost::this_thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 747 · function

```
thread::id boost::this_thread::get_id()
```

Границы Ctags · строки 747–755

```
749 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_BASIC_THREAD_ID
750   Возвращает pthread_self()
751   Ветка препроцессора — #else
752     Объявляет — boost::detail::thread_data_base* const thread_info=get_or_make_current_thread_data();
753     Возвращает (thread_info?thread::id(thread_info->shared_from_this()):thread::id())
```

<a id="sym-1757621"></a>

## boost::thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 758 · function

```
void boost::thread::join()
```

AST · строки 758–765

```
759 Если (this_thread::get_id() == get_id())
760   Вызывает boost::throw_exception(thread_resource_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost thread: trying joining itself"))
762 Вызывает BOOST_THREAD_VERIFY_PRECONDITION( join_noexcept(), thread_resource_error(static_cast<int>(system::errc::invalid_argument), "boost thread: thread not joinable") )
```

<a id="sym-1757622"></a>

## boost::thread::do_try_join_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 767 · function

```
bool boost::thread::do_try_join_until(detail::internal_platform_timepoint const & timeout)
```

AST · строки 767–783

```
769 Если (this_thread::get_id() == get_id())
770   Вызывает boost::throw_exception(thread_resource_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost thread: trying joining itself"))
771 Объявляет — bool res;
772 Если (do_try_join_until_noexcept(timeout, res))
774   Возвращает res
776 Иначе
778   Вызывает BOOST_THREAD_THROW_ELSE_RETURN( (thread_resource_error(static_cast<int>(system::errc::invalid_argument), "boost thread: thread not joinable")), false )
```

<a id="sym-1757623"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 789 · function

```
BOOST_SYMBOL_VISIBLE std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const thread::id & x)
```

Возвращает результат x.print с аргументами os. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает x.print(os)
```

<a id="sym-1757624"></a>

## boost::thread::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 796 · function

```
bool boost::thread::operator ==(const thread & other) const
```

AST · строки 796–799

```
798 Возвращает get_id()==other.get_id()
```

<a id="sym-1757625"></a>

## boost::thread::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 801 · function

```
bool boost::thread::operator !=(const thread & other) const
```

AST · строки 801–804

```
803 Возвращает get_id()!=other.get_id()
```

<a id="sym-1757626"></a>

## boost::detail::thread_exit_function_base::~thread_exit_function_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 811 · function

```
boost::detail::thread_exit_function_base::~thread_exit_function_base()
```

AST · строки 811–812

```
812 Пустое тело функции.
```

<a id="sym-1757627"></a>

## boost::detail::thread_exit_function_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 813 · prototype

```
void boost::detail::thread_exit_function_base::operator ()()
```

Явное объявление · строки 813–813

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1757628"></a>

## boost::detail::thread_exit_function::thread_exit_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 822 · function

```
boost::detail::thread_exit_function::thread_exit_function(F f_)
```

AST · строки 822–824

```
822 Инициализирует — : f(f_)
824 Пустое тело функции.
```

<a id="sym-1757629"></a>

## boost::detail::thread_exit_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 826 · function

```
void boost::detail::thread_exit_function::operator ()()
```

Передаёт управление f без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает f()
```

<a id="sym-1757630"></a>

## boost::detail::add_thread_exit_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 832 · prototype

```
void BOOST_THREAD_DECL boost::detail::add_thread_exit_function(thread_exit_function_base *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757631"></a>

## boost::detail::make_ready_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 836 · function

```
void boost::detail::make_ready_at_thread_exit(shared_ptr<shared_state_base> as)
```

AST · строки 836–843

```
838 Объявляет — detail::thread_data_base* const current_thread_data(detail::get_current_thread_data());
839 Если (current_thread_data)
841   Вызывает current_thread_data->make_ready_at_thread_exit(as)
```

<a id="sym-1757632"></a>

## boost::detail::make_ready_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 845 · prototype

```
void BOOST_THREAD_DECL boost::detail::make_ready_at_thread_exit(shared_ptr<shared_state_base> as)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757633"></a>

## boost::this_thread::at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread.hpp, строка 853 · function

```
void boost::this_thread::at_thread_exit(F f)
```

AST · строки 853–857

```
855 Объявляет — detail::thread_exit_function_base* const thread_exit_func=detail::heap_new<detail::thread_exit_function<F> >(f);
856 Вызывает detail::add_thread_exit_function(thread_exit_func)
```

<a id="sym-1757634"></a>

## boost::thread_group::thread_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 26 · prototype

```
boost::thread_group::thread_group(thread_group const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757635"></a>

## boost::thread_group::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 27 · prototype

```
thread_group & boost::thread_group::operator =(thread_group const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757636"></a>

## boost::thread_group::thread_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 29 · function

```
boost::thread_group::thread_group()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1757637"></a>

## boost::thread_group::~thread_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 30 · function

```
boost::thread_group::~thread_group()
```

AST · строки 30–38

```
32 Цикл — for(std::list<thread*>::iterator it=threads.begin(),end=threads.end(); it!=end; ++it)
36   Операция — delete *it
```

<a id="sym-1757638"></a>

## boost::thread_group::is_this_thread_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 40 · function

```
bool boost::thread_group::is_this_thread_in()
```

AST · строки 40–52

```
42 Объявляет — thread::id id = this_thread::get_id();
43 Объявляет — boost::shared_lock<shared_mutex> guard(m);
44 Цикл — for(std::list<thread*>::iterator it=threads.begin(),end=threads.end(); it!=end; ++it)
48   Если ((*it)->get_id() == id)
49     Возвращает true
51 Возвращает false
```

<a id="sym-1757639"></a>

## boost::thread_group::is_thread_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 54 · function

```
bool boost::thread_group::is_thread_in(thread * thrd)
```

AST · строки 54–73

```
56 Если (thrd)
58   Объявляет — thread::id id = thrd->get_id();
59   Объявляет — boost::shared_lock<shared_mutex> guard(m);
60   Цикл — for(std::list<thread*>::iterator it=threads.begin(),end=threads.end(); it!=end; ++it)
64     Если ((*it)->get_id() == id)
65       Возвращает true
67   Возвращает false
69 Иначе
71   Возвращает false
```

<a id="sym-1757640"></a>

## boost::thread_group::create_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 76 · function

```
thread * boost::thread_group::create_thread(F threadfunc)
```

AST · строки 76–82

```
78 Объявляет — boost::lock_guard<shared_mutex> guard(m);
79 Объявляет — boost::csbl::unique_ptr<thread> new_thread(new thread(threadfunc));
80 Вызывает threads.push_back(new_thread.get())
81 Возвращает new_thread.release()
```

<a id="sym-1757641"></a>

## boost::thread_group::add_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 84 · function

```
void boost::thread_group::add_thread(thread * thrd)
```

AST · строки 84–95

```
86 Если (thrd)
88   Вызывает BOOST_THREAD_ASSERT_PRECONDITION( ! is_thread_in(thrd) , thread_resource_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost::thread_group: trying to add a duplicated thread") )
92   Объявляет — boost::lock_guard<shared_mutex> guard(m);
93   Вызывает threads.push_back(thrd)
```

<a id="sym-1757642"></a>

## boost::thread_group::remove_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 97 · function

```
void boost::thread_group::remove_thread(thread * thrd)
```

AST · строки 97–105

```
99 Объявляет — boost::lock_guard<shared_mutex> guard(m);
100 Объявляет — std::list<thread*>::iterator const it=std::find(threads.begin(),threads.end(),thrd);
101 Если (it!=threads.end())
103   Вызывает threads.erase(it)
```

<a id="sym-1757643"></a>

## boost::thread_group::join_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 107 · function

```
void boost::thread_group::join_all()
```

AST · строки 107–121

```
109 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( ! is_this_thread_in() , thread_resource_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost::thread_group: trying joining itself") )
112 Объявляет — boost::shared_lock<shared_mutex> guard(m);
114 Цикл — for(std::list<thread*>::iterator it=threads.begin(),end=threads.end(); it!=end; ++it)
118   Если ((*it)->joinable())
119     Вызывает (*it)->join()
```

<a id="sym-1757644"></a>

## boost::thread_group::interrupt_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 124 · function

```
void boost::thread_group::interrupt_all()
```

AST · строки 124–134

```
126 Объявляет — boost::shared_lock<shared_mutex> guard(m);
128 Цикл — for(std::list<thread*>::iterator it=threads.begin(),end=threads.end(); it!=end; ++it)
132   Вызывает (*it)->interrupt()
```

<a id="sym-1757645"></a>

## boost::thread_group::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_group.hpp, строка 137 · function

```
size_t boost::thread_group::size() const
```

AST · строки 137–141

```
139 Объявляет — boost::shared_lock<shared_mutex> guard(m);
140 Возвращает threads.size()
```

<a id="sym-1757646"></a>

## boost::this_thread::disable_interruption::disable_interruption

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_interruption.hpp, строка 24 · prototype

```
disable_interruption boost::this_thread::disable_interruption::disable_interruption()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается disable_interruption(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1757647"></a>

## boost::this_thread::restore_interruption::restore_interruption

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/thread_interruption.hpp, строка 32 · prototype

```
restore_interruption boost::this_thread::restore_interruption::restore_interruption(disable_interruption & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757648"></a>

## boost::on_process_enter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/tss_hooks.hpp, строка 17 · prototype

```
BOOST_THREAD_DECL void __cdecl boost::on_process_enter(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757649"></a>

## boost::on_process_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/tss_hooks.hpp, строка 27 · prototype

```
BOOST_THREAD_DECL void __cdecl boost::on_process_exit(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757650"></a>

## boost::on_thread_enter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/tss_hooks.hpp, строка 37 · prototype

```
BOOST_THREAD_DECL void __cdecl boost::on_thread_enter(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757651"></a>

## boost::on_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/tss_hooks.hpp, строка 46 · prototype

```
BOOST_THREAD_DECL void __cdecl boost::on_thread_exit(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757652"></a>

## boost::tss_cleanup_implemented

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/detail/tss_hooks.hpp, строка 55 · prototype

```
void boost::tss_cleanup_implemented()
```

Реализация для этой записи пока не установлена.

<a id="sym-1757653"></a>

## boost::exceptional_ptr::exceptional_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptional_ptr.hpp, строка 19 · function

```
boost::exceptional_ptr::exceptional_ptr()
```

AST · строки 19–19

```
19 Инициализирует — : ptr_()
19 Пустое тело функции.
```

<a id="sym-1757654"></a>

## boost::exceptional_ptr::exceptional_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptional_ptr.hpp, строка 20 · function

```
boost::exceptional_ptr::exceptional_ptr(exception_ptr ex)
```

AST · строки 20–20

```
20 Инициализирует — : ptr_(ex)
20 Пустое тело функции.
```

<a id="sym-1757655"></a>

## boost::exceptional_ptr::exceptional_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptional_ptr.hpp, строка 22 · function

```
boost::exceptional_ptr::exceptional_ptr(BOOST_FWD_REF (E)ex)
```

AST · строки 22–22

```
22 Инициализирует — : ptr_(boost::copy_exception(boost::forward<E>(ex)))
22 Пустое тело функции.
```

<a id="sym-1757656"></a>

## boost::make_exceptional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptional_ptr.hpp, строка 26 · function

```
exceptional_ptr boost::make_exceptional(BOOST_FWD_REF (E)ex)
```

AST · строки 26–28

```
27 Возвращает exceptional_ptr(boost::forward<E>(ex))
```

<a id="sym-1757657"></a>

## boost::make_exceptional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptional_ptr.hpp, строка 30 · function

```
exceptional_ptr boost::make_exceptional(exception_ptr ex)
```

Возвращает результат exceptional_ptr с аргументами ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает exceptional_ptr(ex)
```

<a id="sym-1757658"></a>

## boost::make_exceptional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptional_ptr.hpp, строка 35 · function

```
exceptional_ptr boost::make_exceptional()
```

Возвращает результат exceptional_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает exceptional_ptr()
```

<a id="sym-1757659"></a>

## boost::thread_exception::thread_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 42 · function

```
boost::thread_exception::thread_exception()
```

AST · строки 42–44

```
43 Инициализирует — : base_type(0,system::generic_category())
44 Пустое тело функции.
```

<a id="sym-1757660"></a>

## boost::thread_exception::thread_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 46 · function

```
boost::thread_exception::thread_exception(int sys_error_code)
```

AST · строки 46–48

```
47 Инициализирует — : base_type(sys_error_code, system::generic_category())
48 Пустое тело функции.
```

<a id="sym-1757661"></a>

## boost::thread_exception::thread_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 50 · function

```
boost::thread_exception::thread_exception(int ev,const char * what_arg)
```

AST · строки 50–53

```
51 Инициализирует — : base_type(system::error_code(ev, system::generic_category()), what_arg)
52 Пустое тело функции.
```

<a id="sym-1757662"></a>

## boost::thread_exception::thread_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 54 · function

```
boost::thread_exception::thread_exception(int ev,const std::string & what_arg)
```

AST · строки 54–57

```
55 Инициализирует — : base_type(system::error_code(ev, system::generic_category()), what_arg)
56 Пустое тело функции.
```

<a id="sym-1757663"></a>

## boost::thread_exception::~thread_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 59 · function

```
boost::thread_exception::~thread_exception()
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-1757664"></a>

## boost::thread_exception::native_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 63 · function

```
int boost::thread_exception::native_error() const
```

AST · строки 63–66

```
65 Возвращает code().value()
```

<a id="sym-1757665"></a>

## boost::condition_error::condition_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 76 · function

```
boost::condition_error::condition_error()
```

AST · строки 76–78

```
77 Инициализирует — : base_type(system::error_code(0, system::generic_category()), "Condition error")
78 Пустое тело функции.
```

<a id="sym-1757666"></a>

## boost::condition_error::condition_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 79 · function

```
boost::condition_error::condition_error(int ev)
```

AST · строки 79–82

```
80 Инициализирует — : base_type(system::error_code(ev, system::generic_category()), "Condition error")
81 Пустое тело функции.
```

<a id="sym-1757667"></a>

## boost::condition_error::condition_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 83 · function

```
boost::condition_error::condition_error(int ev,const char * what_arg)
```

AST · строки 83–86

```
84 Инициализирует — : base_type(system::error_code(ev, system::generic_category()), what_arg)
85 Пустое тело функции.
```

<a id="sym-1757668"></a>

## boost::condition_error::condition_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 87 · function

```
boost::condition_error::condition_error(int ev,const std::string & what_arg)
```

AST · строки 87–90

```
88 Инициализирует — : base_type(system::error_code(ev, system::generic_category()), what_arg)
89 Пустое тело функции.
```

<a id="sym-1757669"></a>

## boost::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 99 · function

```
boost::lock_error::lock_error()
```

AST · строки 99–101

```
100 Инициализирует — : base_type(0, "boost::lock_error")
101 Пустое тело функции.
```

<a id="sym-1757670"></a>

## boost::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 103 · function

```
boost::lock_error::lock_error(int ev)
```

AST · строки 103–106

```
104 Инициализирует — : base_type(ev, "boost::lock_error")
105 Пустое тело функции.
```

<a id="sym-1757671"></a>

## boost::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 107 · function

```
boost::lock_error::lock_error(int ev,const char * what_arg)
```

AST · строки 107–110

```
108 Инициализирует — : base_type(ev, what_arg)
109 Пустое тело функции.
```

<a id="sym-1757672"></a>

## boost::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 111 · function

```
boost::lock_error::lock_error(int ev,const std::string & what_arg)
```

AST · строки 111–114

```
112 Инициализирует — : base_type(ev, what_arg)
113 Пустое тело функции.
```

<a id="sym-1757673"></a>

## boost::lock_error::~lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 116 · function

```
boost::lock_error::~lock_error()
```

AST · строки 116–117

```
117 Пустое тело функции.
```

<a id="sym-1757674"></a>

## boost::thread_resource_error::thread_resource_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 126 · function

```
boost::thread_resource_error::thread_resource_error()
```

AST · строки 126–128

```
127 Инициализирует — : base_type(static_cast<int>(system::errc::resource_unavailable_try_again), "boost::thread_resource_error")
128 Пустое тело функции.
```

<a id="sym-1757675"></a>

## boost::thread_resource_error::thread_resource_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 130 · function

```
boost::thread_resource_error::thread_resource_error(int ev)
```

AST · строки 130–133

```
131 Инициализирует — : base_type(ev, "boost::thread_resource_error")
132 Пустое тело функции.
```

<a id="sym-1757676"></a>

## boost::thread_resource_error::thread_resource_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 134 · function

```
boost::thread_resource_error::thread_resource_error(int ev,const char * what_arg)
```

AST · строки 134–137

```
135 Инициализирует — : base_type(ev, what_arg)
136 Пустое тело функции.
```

<a id="sym-1757677"></a>

## boost::thread_resource_error::thread_resource_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 138 · function

```
boost::thread_resource_error::thread_resource_error(int ev,const std::string & what_arg)
```

AST · строки 138–141

```
139 Инициализирует — : base_type(ev, what_arg)
140 Пустое тело функции.
```

<a id="sym-1757678"></a>

## boost::thread_resource_error::~thread_resource_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 144 · function

```
boost::thread_resource_error::~thread_resource_error()
```

AST · строки 144–145

```
145 Пустое тело функции.
```

<a id="sym-1757679"></a>

## boost::unsupported_thread_option::unsupported_thread_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 154 · function

```
boost::unsupported_thread_option::unsupported_thread_option()
```

AST · строки 154–156

```
155 Инициализирует — : base_type(static_cast<int>(system::errc::invalid_argument), "boost::unsupported_thread_option")
156 Пустое тело функции.
```

<a id="sym-1757680"></a>

## boost::unsupported_thread_option::unsupported_thread_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 158 · function

```
boost::unsupported_thread_option::unsupported_thread_option(int ev)
```

AST · строки 158–161

```
159 Инициализирует — : base_type(ev, "boost::unsupported_thread_option")
160 Пустое тело функции.
```

<a id="sym-1757681"></a>

## boost::unsupported_thread_option::unsupported_thread_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 162 · function

```
boost::unsupported_thread_option::unsupported_thread_option(int ev,const char * what_arg)
```

AST · строки 162–165

```
163 Инициализирует — : base_type(ev, what_arg)
164 Пустое тело функции.
```

<a id="sym-1757682"></a>

## boost::unsupported_thread_option::unsupported_thread_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 166 · function

```
boost::unsupported_thread_option::unsupported_thread_option(int ev,const std::string & what_arg)
```

AST · строки 166–169

```
167 Инициализирует — : base_type(ev, what_arg)
168 Пустое тело функции.
```

<a id="sym-1757683"></a>

## boost::invalid_thread_argument::invalid_thread_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 178 · function

```
boost::invalid_thread_argument::invalid_thread_argument()
```

AST · строки 178–180

```
179 Инициализирует — : base_type(static_cast<int>(system::errc::invalid_argument), "boost::invalid_thread_argument")
180 Пустое тело функции.
```

<a id="sym-1757684"></a>

## boost::invalid_thread_argument::invalid_thread_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 182 · function

```
boost::invalid_thread_argument::invalid_thread_argument(int ev)
```

AST · строки 182–185

```
183 Инициализирует — : base_type(ev, "boost::invalid_thread_argument")
184 Пустое тело функции.
```

<a id="sym-1757685"></a>

## boost::invalid_thread_argument::invalid_thread_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 186 · function

```
boost::invalid_thread_argument::invalid_thread_argument(int ev,const char * what_arg)
```

AST · строки 186–189

```
187 Инициализирует — : base_type(ev, what_arg)
188 Пустое тело функции.
```

<a id="sym-1757686"></a>

## boost::invalid_thread_argument::invalid_thread_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 190 · function

```
boost::invalid_thread_argument::invalid_thread_argument(int ev,const std::string & what_arg)
```

AST · строки 190–193

```
191 Инициализирует — : base_type(ev, what_arg)
192 Пустое тело функции.
```

<a id="sym-1757687"></a>

## boost::thread_permission_error::thread_permission_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 202 · function

```
boost::thread_permission_error::thread_permission_error()
```

AST · строки 202–204

```
203 Инициализирует — : base_type(static_cast<int>(system::errc::permission_denied), "boost::thread_permission_error")
204 Пустое тело функции.
```

<a id="sym-1757688"></a>

## boost::thread_permission_error::thread_permission_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 206 · function

```
boost::thread_permission_error::thread_permission_error(int ev)
```

AST · строки 206–209

```
207 Инициализирует — : base_type(ev, "boost::thread_permission_error")
208 Пустое тело функции.
```

<a id="sym-1757689"></a>

## boost::thread_permission_error::thread_permission_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 210 · function

```
boost::thread_permission_error::thread_permission_error(int ev,const char * what_arg)
```

AST · строки 210–213

```
211 Инициализирует — : base_type(ev, what_arg)
212 Пустое тело функции.
```

<a id="sym-1757690"></a>

## boost::thread_permission_error::thread_permission_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/exceptions.hpp, строка 214 · function

```
boost::thread_permission_error::thread_permission_error(int ev,const std::string & what_arg)
```

AST · строки 214–217

```
215 Инициализирует — : base_type(ev, what_arg)
216 Пустое тело функции.
```

<a id="sym-1757691"></a>

## boost::executors::basic_thread_pool::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 50 · function

```
bool boost::executors::basic_thread_pool::try_executing_one()
```

AST · строки 50–67

```
52 Защищённый блок — try
54   Объявляет — work task;
55   Если (work_queue.try_pull(task) == queue_op_status::success)
57     Вызывает task()
58     Возвращает true
60   Возвращает false
62   Обработчик исключения — catch (...)
64     Вызывает std::terminate()
```

<a id="sym-1757692"></a>

## boost::executors::basic_thread_pool::schedule_one_or_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 72 · function

```
void boost::executors::basic_thread_pool::schedule_one_or_yield()
```

AST · строки 72–78

```
74 Если ( ! try_executing_one())
76   Вызывает this_thread::yield()
```

<a id="sym-1757693"></a>

## boost::executors::basic_thread_pool::worker_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 84 · function

```
void boost::executors::basic_thread_pool::worker_thread()
```

AST · строки 84–110

```
86 Защищённый блок — try
88   Цикл — for(;;)
90     Объявляет — work task;
91     Защищённый блок — try
93       Объявляет — queue_op_status st = work_queue.wait_pull(task);
94       Если (st == queue_op_status::closed)
95         Завершает вызов без значения
97       Вызывает task()
99       Обработчик исключения — catch (boost::thread_interrupted&)
101         Завершает вызов без значения
105   Обработчик исключения — catch (...)
107     Вызывает std::terminate()
108     Завершает вызов без значения
```

<a id="sym-1757694"></a>

## boost::executors::basic_thread_pool::worker_thread1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 113 · function

```
void boost::executors::basic_thread_pool::worker_thread1(AtThreadEntry & at_thread_entry)
```

AST · строки 113–117

```
115 Вызывает at_thread_entry(*this)
116 Вызывает worker_thread()
```

<a id="sym-1757695"></a>

## boost::executors::basic_thread_pool::worker_thread2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 119 · function

```
void boost::executors::basic_thread_pool::worker_thread2(void (* at_thread_entry)(basic_thread_pool &))
```

AST · строки 119–123

```
121 Вызывает at_thread_entry(*this)
122 Вызывает worker_thread()
```

<a id="sym-1757696"></a>

## boost::executors::basic_thread_pool::worker_thread3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 125 · function

```
void boost::executors::basic_thread_pool::worker_thread3(BOOST_THREAD_FWD_REF (AtThreadEntry)at_thread_entry)
```

AST · строки 125–129

```
127 Вызывает at_thread_entry(*this)
128 Вызывает worker_thread()
```

<a id="sym-1757697"></a>

## boost::executors::basic_thread_pool::do_nothing_at_thread_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 130 · function

```
void boost::executors::basic_thread_pool::do_nothing_at_thread_entry(basic_thread_pool &)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1757698"></a>

## boost::executors::basic_thread_pool::basic_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 141 · function

```
basic_thread_pool boost::executors::basic_thread_pool::basic_thread_pool(unsigned const thread_count=thread::hardware_concurrency ()+1)
```

AST · строки 141–161

```
143 Защищённый блок — try
145   Вызывает threads.reserve(thread_count)
146   Цикл — for (unsigned i = 0; i < thread_count; ++i)
148     Ветка препроцессора — #if 1
149       Объявляет — thread th (&basic_thread_pool::worker_thread, this);
150       Вызывает threads.push_back(thread_t(boost::move(th)))
151       Ветка препроцессора — #else
152         Вызывает threads.push_back(thread_t(&basic_thread_pool::worker_thread, this))
156   Обработчик исключения — catch (...)
158     Вызывает close()
159     Выбрасывает исключение — throw;
```

<a id="sym-1757699"></a>

## boost::executors::basic_thread_pool::basic_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 170 · function

```
boost::executors::basic_thread_pool::basic_thread_pool(unsigned const thread_count,AtThreadEntry & at_thread_entry)
```

AST · строки 170–187

```
172 Защищённый блок — try
174   Вызывает threads.reserve(thread_count)
175   Цикл — for (unsigned i = 0; i < thread_count; ++i)
177     Объявляет — thread th (&basic_thread_pool::worker_thread1<AtThreadEntry>, this, at_thread_entry);
178     Вызывает threads.push_back(thread_t(boost::move(th)))
182   Обработчик исключения — catch (...)
184     Вызывает close()
185     Выбрасывает исключение — throw;
```

<a id="sym-1757700"></a>

## boost::executors::basic_thread_pool::basic_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 189 · function

```
boost::executors::basic_thread_pool::basic_thread_pool(unsigned const thread_count,void (* at_thread_entry)(basic_thread_pool &))
```

AST · строки 189–206

```
191 Защищённый блок — try
193   Вызывает threads.reserve(thread_count)
194   Цикл — for (unsigned i = 0; i < thread_count; ++i)
196     Объявляет — thread th (&basic_thread_pool::worker_thread2, this, at_thread_entry);
197     Вызывает threads.push_back(thread_t(boost::move(th)))
201   Обработчик исключения — catch (...)
203     Вызывает close()
204     Выбрасывает исключение — throw;
```

<a id="sym-1757701"></a>

## boost::executors::basic_thread_pool::basic_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 208 · function

```
boost::executors::basic_thread_pool::basic_thread_pool(unsigned const thread_count,BOOST_THREAD_FWD_REF (AtThreadEntry)at_thread_entry)
```

AST · строки 208–225

```
210 Защищённый блок — try
212   Вызывает threads.reserve(thread_count)
213   Цикл — for (unsigned i = 0; i < thread_count; ++i)
215     Объявляет — thread th (&basic_thread_pool::worker_thread3<AtThreadEntry>, this, boost::forward<AtThreadEntry>(at_thread_entry));
216     Вызывает threads.push_back(thread_t(boost::move(th)))
220   Обработчик исключения — catch (...)
222     Вызывает close()
223     Выбрасывает исключение — throw;
```

<a id="sym-1757702"></a>

## boost::executors::basic_thread_pool::~basic_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 231 · function

```
boost::executors::basic_thread_pool::~basic_thread_pool()
```

AST · строки 231–237

```
234 Вызывает close()
236 Вызывает interrupt_and_join()
```

<a id="sym-1757703"></a>

## boost::executors::basic_thread_pool::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 242 · function

```
void boost::executors::basic_thread_pool::join()
```

AST · строки 242–249

```
244 Цикл — for (unsigned i = 0; i < threads.size(); ++i)
247   Вызывает threads[i].join()
```

<a id="sym-1757704"></a>

## boost::executors::basic_thread_pool::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 254 · function

```
void boost::executors::basic_thread_pool::interrupt()
```

AST · строки 254–260

```
256 Цикл — for (unsigned i = 0; i < threads.size(); ++i)
258   Вызывает threads[i].interrupt()
```

<a id="sym-1757705"></a>

## boost::executors::basic_thread_pool::interrupt_and_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 265 · function

```
void boost::executors::basic_thread_pool::interrupt_and_join()
```

AST · строки 265–272

```
267 Цикл — for (unsigned i = 0; i < threads.size(); ++i)
269   Вызывает threads[i].interrupt()
270   Вызывает threads[i].join()
```

<a id="sym-1757706"></a>

## boost::executors::basic_thread_pool::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 278 · function

```
void boost::executors::basic_thread_pool::close()
```

Передаёт управление work_queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает work_queue.close()
```

<a id="sym-1757707"></a>

## boost::executors::basic_thread_pool::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 286 · function

```
bool boost::executors::basic_thread_pool::closed()
```

Возвращает результат work_queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает work_queue.closed()
```

<a id="sym-1757708"></a>

## boost::executors::basic_thread_pool::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 302 · function

```
void boost::executors::basic_thread_pool::submit(BOOST_THREAD_RV_REF (work)closure)
```

AST · строки 302–304

```
303 Вызывает work_queue.push(boost::move(closure))
```

<a id="sym-1757709"></a>

## boost::executors::basic_thread_pool::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 308 · function

```
void boost::executors::basic_thread_pool::submit(Closure & closure)
```

AST · строки 308–311

```
310 Вызывает submit(work(closure))
```

<a id="sym-1757710"></a>

## boost::executors::basic_thread_pool::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 313 · function

```
void boost::executors::basic_thread_pool::submit(void (* closure)())
```

AST · строки 313–316

```
315 Вызывает submit(work(closure))
```

<a id="sym-1757711"></a>

## boost::executors::basic_thread_pool::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 319 · function

```
void boost::executors::basic_thread_pool::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 319–324

```
322 Объявляет — work w((boost::forward<Closure>(closure)));
323 Вызывает submit(boost::move(w))
```

<a id="sym-1757712"></a>

## boost::executors::basic_thread_pool::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/basic_thread_pool.hpp, строка 332 · function

```
bool boost::executors::basic_thread_pool::reschedule_until(Pred const & pred)
```

AST · строки 332–341

```
334 Тело цикла — do
335   Если ( ! try_executing_one())
337     Возвращает false
334 Условие продолжения — (! pred())
340 Возвращает true
```

<a id="sym-1757713"></a>

## boost::executors::detail::priority_executor_base::priority_executor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/priority_executor_base.hpp, строка 33 · function

```
boost::executors::detail::priority_executor_base::priority_executor_base()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1757714"></a>

## boost::executors::detail::priority_executor_base::~priority_executor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/priority_executor_base.hpp, строка 36 · function

```
boost::executors::detail::priority_executor_base::~priority_executor_base()
```

AST · строки 36–42

```
38 Если (!closed())
40   Вызывает this->close()
```

<a id="sym-1757715"></a>

## boost::executors::detail::priority_executor_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/priority_executor_base.hpp, строка 44 · function

```
void boost::executors::detail::priority_executor_base::close()
```

Передаёт управление _workq.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает _workq.close()
```

<a id="sym-1757716"></a>

## boost::executors::detail::priority_executor_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/priority_executor_base.hpp, строка 49 · function

```
bool boost::executors::detail::priority_executor_base::closed()
```

Возвращает результат _workq.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает _workq.closed()
```

<a id="sym-1757717"></a>

## boost::executors::detail::priority_executor_base::loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/priority_executor_base.hpp, строка 54 · function

```
void boost::executors::detail::priority_executor_base::loop()
```

AST · строки 54–77

```
56 Защищённый блок — try
58   Цикл — for(;;)
60     Защищённый блок — try
61       Объявляет — work task;
62       Объявляет — queue_op_status st = _workq.wait_pull(task);
63       Если (st == queue_op_status::closed)
63         Завершает вызов без значения
64       Вызывает task()
66       Обработчик исключения — catch (boost::thread_interrupted&)
68         Завершает вызов без значения
72   Обработчик исключения — catch (...)
74     Вызывает std::terminate()
75     Завершает вызов без значения
```

<a id="sym-1757718"></a>

## boost::executors::detail::scheduled_executor_base::scheduled_executor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/scheduled_executor_base.hpp, строка 37 · function

```
boost::executors::detail::scheduled_executor_base::scheduled_executor_base()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1757719"></a>

## boost::executors::detail::scheduled_executor_base::~scheduled_executor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/scheduled_executor_base.hpp, строка 40 · function

```
boost::executors::detail::scheduled_executor_base::~scheduled_executor_base()
```

AST · строки 40–46

```
42 Если (! this->closed())
44   Вызывает this->close()
```

<a id="sym-1757720"></a>

## boost::executors::detail::scheduled_executor_base::submit_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/scheduled_executor_base.hpp, строка 48 · function

```
void boost::executors::detail::scheduled_executor_base::submit_at(work w,const time_point & tp)
```

AST · строки 48–51

```
50 Вызывает this->_workq.push(boost::move(w), tp)
```

<a id="sym-1757721"></a>

## boost::executors::detail::scheduled_executor_base::submit_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/detail/scheduled_executor_base.hpp, строка 53 · function

```
void boost::executors::detail::scheduled_executor_base::submit_after(work w,const duration & dura)
```

AST · строки 53–56

```
55 Вызывает this->_workq.push(boost::move(w), dura+clock::now())
```

<a id="sym-1757722"></a>

## boost::executors::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 33 · function

```
executor boost::executors::executor::executor()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1757723"></a>

## boost::executors::executor::~executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 42 · function

```
boost::executors::executor::~executor()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1757724"></a>

## boost::executors::executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 49 · prototype

```
void boost::executors::executor::close()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757725"></a>

## boost::executors::executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 55 · prototype

```
bool boost::executors::executor::closed()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757726"></a>

## boost::executors::executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 69 · prototype

```
void boost::executors::executor::submit(BOOST_THREAD_RV_REF (work)closure)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757727"></a>

## boost::executors::executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 90 · function

```
void boost::executors::executor::submit(Closure & closure)
```

AST · строки 90–94

```
92 Объявляет — work w ((closure));
93 Вызывает submit(boost::move(w))
```

<a id="sym-1757728"></a>

## boost::executors::executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 96 · function

```
void boost::executors::executor::submit(void (* closure)())
```

AST · строки 96–100

```
98 Объявляет — work w ((closure));
99 Вызывает submit(boost::move(w))
```

<a id="sym-1757729"></a>

## boost::executors::executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 103 · function

```
void boost::executors::executor::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 103–108

```
106 Объявляет — work w((boost::forward<Closure>(closure)));
107 Вызывает submit(boost::move(w))
```

<a id="sym-1757730"></a>

## boost::executors::executor::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 120 · prototype

```
bool boost::executors::executor::try_executing_one()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757731"></a>

## boost::executors::executor::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor.hpp, строка 130 · function

```
bool boost::executors::executor::reschedule_until(Pred const & pred)
```

AST · строки 130–140

```
132 Тело цикла — do
134   Если ( ! try_executing_one())
136     Возвращает false
132 Условие продолжения — (! pred())
139 Возвращает true
```

<a id="sym-1757732"></a>

## boost::executors::executor_adaptor::executor_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 42 · function

```
executor_adaptor boost::executors::executor_adaptor::executor_adaptor(BOOST_THREAD_RV_REF (Args)...args)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1757733"></a>

## boost::executors::executor_adaptor::underlying_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 77 · function

```
Executor & boost::executors::executor_adaptor::underlying_executor()
```

Границы Ctags · строки 77–77

```
77 Возвращает ex
```

<a id="sym-1757734"></a>

## boost::executors::executor_adaptor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 83 · function

```
void boost::executors::executor_adaptor::close()
```

Передаёт управление ex.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает ex.close()
```

<a id="sym-1757735"></a>

## boost::executors::executor_adaptor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 88 · function

```
bool boost::executors::executor_adaptor::closed()
```

Возвращает результат ex.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает ex.closed()
```

<a id="sym-1757736"></a>

## boost::executors::executor_adaptor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 99 · function

```
void boost::executors::executor_adaptor::submit(BOOST_THREAD_RV_REF (work)closure)
```

AST · строки 99–101

```
100 Возвращает ex.submit(boost::move(closure))
```

<a id="sym-1757737"></a>

## boost::executors::executor_adaptor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 105 · function

```
void boost::executors::executor_adaptor::submit(Closure & closure)
```

AST · строки 105–108

```
107 Вызывает submit(work(closure))
```

<a id="sym-1757738"></a>

## boost::executors::executor_adaptor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 110 · function

```
void boost::executors::executor_adaptor::submit(void (* closure)())
```

AST · строки 110–113

```
112 Вызывает submit(work(closure))
```

<a id="sym-1757739"></a>

## boost::executors::executor_adaptor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 116 · function

```
void boost::executors::executor_adaptor::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 116–121

```
119 Объявляет — work w((boost::forward<Closure>(closure)));
120 Вызывает submit(boost::move(w))
```

<a id="sym-1757740"></a>

## boost::executors::executor_adaptor::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/executor_adaptor.hpp, строка 128 · function

```
bool boost::executors::executor_adaptor::try_executing_one()
```

Возвращает результат ex.try_executing_one без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает ex.try_executing_one()
```

<a id="sym-1757741"></a>

## boost::executors::executor_ref::executor_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 36 · function

```
executor_ref boost::executors::executor_ref::executor_ref(Executor & ex_)
```

AST · строки 36–36

```
36 Инициализирует — : ex(ex_)
36 Пустое тело функции.
```

<a id="sym-1757742"></a>

## boost::executors::executor_ref::~executor_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 45 · function

```
boost::executors::executor_ref::~executor_ref()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1757743"></a>

## boost::executors::executor_ref::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 52 · function

```
void boost::executors::executor_ref::close()
```

Передаёт управление ex.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает ex.close()
```

<a id="sym-1757744"></a>

## boost::executors::executor_ref::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 58 · function

```
bool boost::executors::executor_ref::closed()
```

Возвращает результат ex.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает ex.closed()
```

<a id="sym-1757745"></a>

## boost::executors::executor_ref::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 72 · function

```
void boost::executors::executor_ref::submit(BOOST_THREAD_RV_REF (work)closure)
```

AST · строки 72–74

```
73 Вызывает ex.submit(boost::move(closure))
```

<a id="sym-1757746"></a>

## boost::executors::executor_ref::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 90 · function

```
bool boost::executors::executor_ref::try_executing_one()
```

Возвращает результат ex.try_executing_one без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает ex.try_executing_one()
```

<a id="sym-1757747"></a>

## boost::executors::generic_executor_ref::generic_executor_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 102 · function

```
boost::executors::generic_executor_ref::generic_executor_ref(Executor & ex_)
```

AST · строки 102–106

```
104 Инициализирует — : ex( new executor_ref<Executor>(ex_) )
105 Пустое тело функции.
```

<a id="sym-1757748"></a>

## boost::executors::generic_executor_ref::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 117 · function

```
void boost::executors::generic_executor_ref::close()
```

Передаёт управление ex->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает ex->close()
```

<a id="sym-1757749"></a>

## boost::executors::generic_executor_ref::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 123 · function

```
bool boost::executors::generic_executor_ref::closed()
```

Возвращает результат ex->closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает ex->closed()
```

<a id="sym-1757750"></a>

## boost::executors::generic_executor_ref::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 141 · function

```
void boost::executors::generic_executor_ref::submit(BOOST_THREAD_RV_REF (work)closure)
```

AST · строки 141–144

```
143 Вызывает ex->submit(boost::move(closure))
```

<a id="sym-1757751"></a>

## boost::executors::generic_executor_ref::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 148 · function

```
void boost::executors::generic_executor_ref::submit(Closure & closure)
```

AST · строки 148–153

```
152 Вызывает submit(work(closure))
```

<a id="sym-1757752"></a>

## boost::executors::generic_executor_ref::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 155 · function

```
void boost::executors::generic_executor_ref::submit(void (* closure)())
```

AST · строки 155–160

```
157 Объявляет — work w ((closure));
158 Вызывает submit(boost::move(w))
```

<a id="sym-1757753"></a>

## boost::executors::generic_executor_ref::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 163 · function

```
void boost::executors::generic_executor_ref::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 163–167

```
165 Объявляет — work w((boost::forward<Closure>(closure)));
166 Вызывает submit(boost::move(w))
```

<a id="sym-1757754"></a>

## boost::executors::generic_executor_ref::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 184 · function

```
bool boost::executors::generic_executor_ref::try_executing_one()
```

Возвращает результат ex->try_executing_one без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает ex->try_executing_one()
```

<a id="sym-1757755"></a>

## boost::executors::generic_executor_ref::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/generic_executor_ref.hpp, строка 194 · function

```
bool boost::executors::generic_executor_ref::reschedule_until(Pred const & pred)
```

AST · строки 194–204

```
196 Тело цикла — do
198   Если ( ! try_executing_one())
200     Возвращает false
196 Условие продолжения — (! pred())
203 Возвращает true
```

<a id="sym-1757756"></a>

## boost::executors::inline_executor::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 42 · function

```
bool boost::executors::inline_executor::try_executing_one()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1757757"></a>

## boost::executors::inline_executor::inline_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 56 · function

```
inline_executor boost::executors::inline_executor::inline_executor()
```

AST · строки 56–59

```
57 Инициализирует — : closed_(false)
58 Пустое тело функции.
```

<a id="sym-1757758"></a>

## boost::executors::inline_executor::~inline_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 65 · function

```
boost::executors::inline_executor::~inline_executor()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–69

```
68 Вызывает close()
```

<a id="sym-1757759"></a>

## boost::executors::inline_executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 75 · function

```
void boost::executors::inline_executor::close()
```

AST · строки 75–79

```
77 Объявляет — lock_guard<mutex> lk(mtx_);
78 Записывает в closed_ значение true
```

<a id="sym-1757760"></a>

## boost::executors::inline_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 84 · function

```
bool boost::executors::inline_executor::closed(lock_guard<mutex> &)
```

AST · строки 84–87

```
86 Возвращает closed_
```

<a id="sym-1757761"></a>

## boost::executors::inline_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 88 · function

```
bool boost::executors::inline_executor::closed()
```

AST · строки 88–92

```
90 Объявляет — lock_guard<mutex> lk(mtx_);
91 Возвращает closed(lk)
```

<a id="sym-1757762"></a>

## boost::executors::inline_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 108 · function

```
void boost::executors::inline_executor::submit(Closure & closure)
```

AST · строки 108–123

```
111 Объявляет — lock_guard<mutex> lk(mtx_);
112 Если (closed(lk))
112   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
114 Защищённый блок — try
116   Вызывает closure()
118   Обработчик исключения — catch (...)
120     Вызывает std::terminate()
121     Завершает вызов без значения
```

<a id="sym-1757763"></a>

## boost::executors::inline_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 125 · function

```
void boost::executors::inline_executor::submit(void (* closure)())
```

AST · строки 125–140

```
128 Объявляет — lock_guard<mutex> lk(mtx_);
129 Если (closed(lk))
129   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
131 Защищённый блок — try
133   Вызывает closure()
135   Обработчик исключения — catch (...)
137     Вызывает std::terminate()
138     Завершает вызов без значения
```

<a id="sym-1757764"></a>

## boost::executors::inline_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 143 · function

```
void boost::executors::inline_executor::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 143–158

```
146 Объявляет — lock_guard<mutex> lk(mtx_);
147 Если (closed(lk))
147   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
149 Защищённый блок — try
151   Вызывает closure()
153   Обработчик исключения — catch (...)
155     Вызывает std::terminate()
156     Завершает вызов без значения
```

<a id="sym-1757765"></a>

## boost::executors::inline_executor::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/inline_executor.hpp, строка 166 · function

```
bool boost::executors::inline_executor::reschedule_until(Pred const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–169

```
168 Возвращает false
```

<a id="sym-1757766"></a>

## boost::executors::loop_executor::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 46 · function

```
bool boost::executors::loop_executor::try_executing_one()
```

Возвращает результат execute_one с аргументами /*wait:*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает execute_one(/*wait:*/false)
```

<a id="sym-1757767"></a>

## boost::executors::loop_executor::execute_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 60 · function

```
bool boost::executors::loop_executor::execute_one(bool wait)
```

AST · строки 60–81

```
62 Объявляет — work task;
63 Защищённый блок — try
65   Объявляет — queue_op_status status = wait ? work_queue.wait_pull(task) : work_queue.try_pull(task);
68   Если (status == queue_op_status::success)
70     Вызывает task()
71     Возвращает true
73   Вызывает BOOST_ASSERT(!wait || status == queue_op_status::closed)
74   Возвращает false
76   Обработчик исключения — catch (...)
78     Вызывает std::terminate()
```

<a id="sym-1757768"></a>

## boost::executors::loop_executor::loop_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 92 · function

```
loop_executor boost::executors::loop_executor::loop_executor()
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-1757769"></a>

## boost::executors::loop_executor::~loop_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 100 · function

```
boost::executors::loop_executor::~loop_executor()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–104

```
103 Вызывает close()
```

<a id="sym-1757770"></a>

## boost::executors::loop_executor::loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 109 · function

```
void boost::executors::loop_executor::loop()
```

AST · строки 109–118

```
111 Цикл с условием — while (execute_one(/*wait:*/true))
114 Вызывает BOOST_ASSERT(closed())
115 Цикл с условием — while (try_executing_one())
```

<a id="sym-1757771"></a>

## boost::executors::loop_executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 124 · function

```
void boost::executors::loop_executor::close()
```

Передаёт управление work_queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает work_queue.close()
```

<a id="sym-1757772"></a>

## boost::executors::loop_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 132 · function

```
bool boost::executors::loop_executor::closed()
```

Возвращает результат work_queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает work_queue.closed()
```

<a id="sym-1757773"></a>

## boost::executors::loop_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 148 · function

```
void boost::executors::loop_executor::submit(BOOST_THREAD_RV_REF (work)closure)
```

AST · строки 148–150

```
149 Вызывает work_queue.push(boost::move(closure))
```

<a id="sym-1757774"></a>

## boost::executors::loop_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 154 · function

```
void boost::executors::loop_executor::submit(Closure & closure)
```

AST · строки 154–157

```
156 Вызывает submit(work(closure))
```

<a id="sym-1757775"></a>

## boost::executors::loop_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 160 · function

```
void boost::executors::loop_executor::submit(void (* closure)())
```

AST · строки 160–163

```
162 Вызывает submit(work(closure))
```

<a id="sym-1757776"></a>

## boost::executors::loop_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 166 · function

```
void boost::executors::loop_executor::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 166–171

```
169 Объявляет — work w((boost::forward<Closure>(closure)));
170 Вызывает submit(boost::move(w))
```

<a id="sym-1757777"></a>

## boost::executors::loop_executor::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 179 · function

```
bool boost::executors::loop_executor::reschedule_until(Pred const & pred)
```

AST · строки 179–188

```
181 Тело цикла — do
182   Если ( ! try_executing_one())
184     Возвращает false
181 Условие продолжения — (! pred())
187 Возвращает true
```

<a id="sym-1757778"></a>

## boost::executors::loop_executor::run_queued_closures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/loop_executor.hpp, строка 193 · function

```
void boost::executors::loop_executor::run_queued_closures()
```

AST · строки 193–202

```
195 Объявляет — sync_queue<work>::underlying_queue_type q = work_queue.underlying_queue();
196 Цикл с условием — while (! q.empty())
198   Объявляет — work& task = q.front();
199   Вызывает task()
200   Вызывает q.pop_front()
```

<a id="sym-1757779"></a>

## boost::executors::scheduled_thread_pool::scheduled_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduled_thread_pool.hpp, строка 27 · function

```
boost::executors::scheduled_thread_pool::scheduled_thread_pool(size_t num_threads)
```

AST · строки 27–33

```
27 Инициализирует — : super()
29 Цикл — for(size_t i = 0; i < num_threads; i++)
31   Вызывает _workers.create_thread(bind(&super::loop, this))
```

<a id="sym-1757780"></a>

## boost::executors::scheduled_thread_pool::~scheduled_thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduled_thread_pool.hpp, строка 35 · function

```
boost::executors::scheduled_thread_pool::~scheduled_thread_pool()
```

AST · строки 35–40

```
37 Вызывает this->close()
38 Вызывает _workers.interrupt_all()
39 Вызывает _workers.join_all()
```

<a id="sym-1757781"></a>

## boost::executors::resubmitter::resubmitter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 34 · function

```
boost::executors::resubmitter::resubmitter(Executor & ex,Function funct)
```

AST · строки 34–37

```
34 Инициализирует — : ex(ex), funct(boost::move(funct))
37 Пустое тело функции.
```

<a id="sym-1757782"></a>

## boost::executors::resubmitter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 39 · function

```
void boost::executors::resubmitter::operator ()()
```

Передаёт управление ex.submit с аргументами funct. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ex.submit(funct)
```

<a id="sym-1757783"></a>

## boost::executors::resubmit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 52 · function

```
resubmitter<Executor,typename decay<Function>::type> boost::executors::resubmit(Executor & ex,BOOST_THREAD_FWD_REF (Function)funct)
```

AST · строки 52–54

```
53 Возвращает resubmitter<Executor, typename decay<Function>::type >(ex, boost::move(funct))
```

<a id="sym-1757784"></a>

## boost::executors::resubmit_at_executor::resubmit_at_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 66 · function

```
boost::executors::resubmit_at_executor::resubmit_at_executor(Scheduler & sch,Executor & ex,chrono::time_point<clock,Duration> const & tp)
```

AST · строки 66–72

```
66 Инициализирует — : sch(sch), ex(ex), tp(tp), is_closed(false)
71 Пустое тело функции.
```

<a id="sym-1757785"></a>

## boost::executors::resubmit_at_executor::~resubmit_at_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 74 · function

```
boost::executors::resubmit_at_executor::~resubmit_at_executor()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает close()
```

<a id="sym-1757786"></a>

## boost::executors::resubmit_at_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 80 · function

```
void boost::executors::resubmit_at_executor::submit(BOOST_THREAD_FWD_REF (Work)w)
```

AST · строки 80–87

```
82 Если (closed())
84   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
86 Вызывает sch.submit_at(resubmit(ex,boost::forward<Work>(w)), tp)
```

<a id="sym-1757787"></a>

## boost::executors::resubmit_at_executor::underlying_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 89 · function

```
Executor & boost::executors::resubmit_at_executor::underlying_executor()
```

Границы Ctags · строки 89–92

```
91 Возвращает ex
```

<a id="sym-1757788"></a>

## boost::executors::resubmit_at_executor::underlying_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 93 · function

```
Scheduler & boost::executors::resubmit_at_executor::underlying_scheduler()
```

Границы Ctags · строки 93–96

```
95 Возвращает sch
```

<a id="sym-1757789"></a>

## boost::executors::resubmit_at_executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 98 · function

```
void boost::executors::resubmit_at_executor::close()
```

Выполняет присваивание is_closed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в is_closed значение true
```

<a id="sym-1757790"></a>

## boost::executors::resubmit_at_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 103 · function

```
bool boost::executors::resubmit_at_executor::closed()
```

AST · строки 103–106

```
105 Возвращает is_closed || sch.closed() || ex.closed()
```

<a id="sym-1757791"></a>

## boost::executors::scheduler_executor_wrapper::scheduler_executor_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 128 · function

```
boost::executors::scheduler_executor_wrapper::scheduler_executor_wrapper(Scheduler & sch,Executor & ex)
```

AST · строки 128–131

```
128 Инициализирует — : sch(sch), ex(ex)
131 Пустое тело функции.
```

<a id="sym-1757792"></a>

## boost::executors::scheduler_executor_wrapper::~scheduler_executor_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 133 · function

```
boost::executors::scheduler_executor_wrapper::~scheduler_executor_wrapper()
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-1757793"></a>

## boost::executors::scheduler_executor_wrapper::underlying_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 137 · function

```
Executor & boost::executors::scheduler_executor_wrapper::underlying_executor()
```

Границы Ctags · строки 137–140

```
139 Возвращает ex
```

<a id="sym-1757794"></a>

## boost::executors::scheduler_executor_wrapper::underlying_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 141 · function

```
Scheduler & boost::executors::scheduler_executor_wrapper::underlying_scheduler()
```

Границы Ctags · строки 141–144

```
143 Возвращает sch
```

<a id="sym-1757795"></a>

## boost::executors::scheduler_executor_wrapper::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 147 · function

```
the_executor boost::executors::scheduler_executor_wrapper::after(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 147–150

```
149 Возвращает at(clock::now() + rel_time )
```

<a id="sym-1757796"></a>

## boost::executors::scheduler_executor_wrapper::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 153 · function

```
the_executor boost::executors::scheduler_executor_wrapper::at(chrono::time_point<clock,Duration> const & abs_time)
```

Возвращает результат the_executor с аргументами sch, ex, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает the_executor(sch, ex, abs_time)
```

<a id="sym-1757797"></a>

## boost::executors::at_executor::at_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 174 · function

```
boost::executors::at_executor::at_executor(Scheduler & sch,chrono::time_point<clock,Duration> const & tp)
```

AST · строки 174–178

```
174 Инициализирует — : sch(sch), tp(tp), is_closed(false)
178 Пустое тело функции.
```

<a id="sym-1757798"></a>

## boost::executors::at_executor::~at_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 180 · function

```
boost::executors::at_executor::~at_executor()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает close()
```

<a id="sym-1757799"></a>

## boost::executors::at_executor::underlying_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 185 · function

```
Scheduler & boost::executors::at_executor::underlying_scheduler()
```

Границы Ctags · строки 185–188

```
187 Возвращает sch
```

<a id="sym-1757800"></a>

## boost::executors::at_executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 190 · function

```
void boost::executors::at_executor::close()
```

Выполняет присваивание is_closed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в is_closed значение true
```

<a id="sym-1757801"></a>

## boost::executors::at_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 195 · function

```
bool boost::executors::at_executor::closed()
```

AST · строки 195–198

```
197 Возвращает is_closed || sch.closed()
```

<a id="sym-1757802"></a>

## boost::executors::at_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 201 · function

```
void boost::executors::at_executor::submit(BOOST_THREAD_FWD_REF (Work)w)
```

AST · строки 201–208

```
203 Если (closed())
205   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
207 Вызывает sch.submit_at(boost::forward<Work>(w), tp)
```

<a id="sym-1757803"></a>

## boost::executors::at_executor::on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 211 · function

```
resubmit_at_executor<Scheduler,Executor> boost::executors::at_executor::on(Executor & ex)
```

AST · строки 211–214

```
213 Возвращает resubmit_at_executor<Scheduler, Executor>(sch, ex, tp)
```

<a id="sym-1757804"></a>

## boost::executors::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 233 · function

```
boost::executors::scheduler::scheduler()
```

AST · строки 233–235

```
234 Инициализирует — : super(), thr(&super::loop, this)
235 Пустое тело функции.
```

<a id="sym-1757805"></a>

## boost::executors::scheduler::~scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 237 · function

```
boost::executors::scheduler::~scheduler()
```

AST · строки 237–242

```
239 Вызывает this->close()
240 Вызывает thr.interrupt()
241 Вызывает thr.join()
```

<a id="sym-1757806"></a>

## boost::executors::scheduler::on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 244 · function

```
scheduler_executor_wrapper<scheduler,Ex> boost::executors::scheduler::on(Ex & ex)
```

AST · строки 244–247

```
246 Возвращает scheduler_executor_wrapper<scheduler, Ex>(*this, ex)
```

<a id="sym-1757807"></a>

## boost::executors::scheduler::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 250 · function

```
at_executor<scheduler> boost::executors::scheduler::after(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 250–253

```
252 Возвращает at(rel_time + clock::now())
```

<a id="sym-1757808"></a>

## boost::executors::scheduler::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduler.hpp, строка 256 · function

```
at_executor<scheduler> boost::executors::scheduler::at(chrono::time_point<clock,Duration> const & tp)
```

AST · строки 256–259

```
258 Возвращает at_executor<scheduler>(*this, tp)
```

<a id="sym-1757809"></a>

## boost::executors::scheduling_adaptor::scheduling_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduling_adaptor.hpp, строка 33 · function

```
boost::executors::scheduling_adaptor::scheduling_adaptor(Executor & ex)
```

AST · строки 33–36

```
34 Инициализирует — : super(), _exec(ex), _scheduler(&super::loop, this)
36 Пустое тело функции.
```

<a id="sym-1757810"></a>

## boost::executors::scheduling_adaptor::~scheduling_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduling_adaptor.hpp, строка 38 · function

```
boost::executors::scheduling_adaptor::~scheduling_adaptor()
```

AST · строки 38–43

```
40 Вызывает this->close()
41 Вызывает _scheduler.interrupt()
42 Вызывает _scheduler.join()
```

<a id="sym-1757811"></a>

## boost::executors::scheduling_adaptor::underlying_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/scheduling_adaptor.hpp, строка 45 · function

```
Executor & boost::executors::scheduling_adaptor::underlying_executor()
```

Границы Ctags · строки 45–48

```
47 Возвращает _exec
```

<a id="sym-1757812"></a>

## boost::executors::serial_executor::try_executing_one_task::try_executing_one_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 51 · function

```
boost::executors::serial_executor::try_executing_one_task::try_executing_one_task(work & task,boost::promise<void> & p)
```

AST · строки 51–52

```
52 Инициализирует — : task(task), p(p)
52 Пустое тело функции.
```

<a id="sym-1757813"></a>

## boost::executors::serial_executor::try_executing_one_task::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 53 · function

```
void boost::executors::serial_executor::try_executing_one_task::operator ()()
```

AST · строки 53–61

```
54 Защищённый блок — try
55   Вызывает task()
56   Вызывает p.set_value()
57   Обработчик исключения — catch (...)
59     Вызывает p.set_exception(current_exception())
```

<a id="sym-1757814"></a>

## boost::executors::serial_executor::underlying_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 68 · function

```
generic_executor_ref & boost::executors::serial_executor::underlying_executor()
```

Границы Ctags · строки 68–68

```
68 Возвращает ex
```

<a id="sym-1757815"></a>

## boost::executors::serial_executor::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 75 · function

```
bool boost::executors::serial_executor::try_executing_one()
```

AST · строки 75–95

```
77 Объявляет — work task;
78 Защищённый блок — try
80   Если (work_queue.try_pull(task) == queue_op_status::success)
82     Объявляет — boost::promise<void> p;
83     Объявляет — try_executing_one_task tmp(task,p);
84     Вызывает ex.submit(tmp)
85     Вызывает p.get_future().wait()
86     Возвращает true
88   Возвращает false
90   Обработчик исключения — catch (...)
92     Вызывает std::terminate()
```

<a id="sym-1757816"></a>

## boost::executors::serial_executor::schedule_one_or_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 101 · function

```
void boost::executors::serial_executor::schedule_one_or_yield()
```

AST · строки 101–107

```
103 Если ( ! try_executing_one())
105   Вызывает this_thread::yield()
```

<a id="sym-1757817"></a>

## boost::executors::serial_executor::worker_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 112 · function

```
void boost::executors::serial_executor::worker_thread()
```

AST · строки 112–121

```
114 Цикл с условием — while (!closed())
116   Вызывает schedule_one_or_yield()
118 Цикл с условием — while (try_executing_one())
```

<a id="sym-1757818"></a>

## boost::executors::serial_executor::serial_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 133 · function

```
serial_executor boost::executors::serial_executor::serial_executor(Executor & ex)
```

AST · строки 133–136

```
134 Инициализирует — : ex(ex), thr(&serial_executor::worker_thread, this)
135 Пустое тело функции.
```

<a id="sym-1757819"></a>

## boost::executors::serial_executor::~serial_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 142 · function

```
boost::executors::serial_executor::~serial_executor()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–146

```
145 Вызывает close()
```

<a id="sym-1757820"></a>

## boost::executors::serial_executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 152 · function

```
void boost::executors::serial_executor::close()
```

Передаёт управление work_queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает work_queue.close()
```

<a id="sym-1757821"></a>

## boost::executors::serial_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 160 · function

```
bool boost::executors::serial_executor::closed()
```

Возвращает результат work_queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает work_queue.closed()
```

<a id="sym-1757822"></a>

## boost::executors::serial_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 176 · function

```
void boost::executors::serial_executor::submit(BOOST_THREAD_RV_REF (work)closure)
```

AST · строки 176–179

```
178 Вызывает work_queue.push(boost::move(closure))
```

<a id="sym-1757823"></a>

## boost::executors::serial_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 183 · function

```
void boost::executors::serial_executor::submit(Closure & closure)
```

AST · строки 183–186

```
185 Вызывает submit(work(closure))
```

<a id="sym-1757824"></a>

## boost::executors::serial_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 188 · function

```
void boost::executors::serial_executor::submit(void (* closure)())
```

AST · строки 188–191

```
190 Вызывает submit(work(closure))
```

<a id="sym-1757825"></a>

## boost::executors::serial_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 194 · function

```
void boost::executors::serial_executor::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 194–198

```
196 Объявляет — work w((boost::forward<Closure>(closure)));
197 Вызывает submit(boost::move(w))
```

<a id="sym-1757826"></a>

## boost::executors::serial_executor::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor.hpp, строка 206 · function

```
bool boost::executors::serial_executor::reschedule_until(Pred const & pred)
```

AST · строки 206–215

```
208 Тело цикла — do
209   Если ( ! try_executing_one())
211     Возвращает false
208 Условие продолжения — (! pred())
214 Возвращает true
```

<a id="sym-1757827"></a>

## boost::executors::serial_executor_cont::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 51 · function

```
boost::executors::serial_executor_cont::continuation::continuation(BOOST_THREAD_RV_REF (work)tsk)
```

Границы Ctags · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-1757828"></a>

## boost::executors::serial_executor_cont::continuation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 53 · function

```
void boost::executors::serial_executor_cont::continuation::operator ()(BOOST_THREAD_FUTURE<void> f)
```

AST · строки 53–60

```
55 Защищённый блок — try
56   Вызывает task()
57   Обработчик исключения — catch (...)
58     Вызывает std::terminate()
```

<a id="sym-1757829"></a>

## boost::executors::serial_executor_cont::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 63 · function

```
bool boost::executors::serial_executor_cont::closed(lock_guard<mutex> &) const
```

AST · строки 63–66

```
65 Возвращает closed_
```

<a id="sym-1757830"></a>

## boost::executors::serial_executor_cont::underlying_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 72 · function

```
generic_executor_ref & boost::executors::serial_executor_cont::underlying_executor()
```

Границы Ctags · строки 72–72

```
72 Возвращает ex_
```

<a id="sym-1757831"></a>

## boost::executors::serial_executor_cont::serial_executor_cont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 89 · function

```
serial_executor_cont boost::executors::serial_executor_cont::serial_executor_cont(Executor & ex)
```

AST · строки 89–92

```
90 Инициализирует — : ex_(ex), fut_(make_ready_future()), closed_(false)
91 Пустое тело функции.
```

<a id="sym-1757832"></a>

## boost::executors::serial_executor_cont::~serial_executor_cont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 98 · function

```
boost::executors::serial_executor_cont::~serial_executor_cont()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–102

```
101 Вызывает close()
```

<a id="sym-1757833"></a>

## boost::executors::serial_executor_cont::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 108 · function

```
void boost::executors::serial_executor_cont::close()
```

AST · строки 108–112

```
110 Объявляет — lock_guard<mutex> lk(mtx_);
111 Записывает в closed_ значение true
111 Операция — ;
```

<a id="sym-1757834"></a>

## boost::executors::serial_executor_cont::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 117 · function

```
bool boost::executors::serial_executor_cont::closed()
```

AST · строки 117–121

```
119 Объявляет — lock_guard<mutex> lk(mtx_);
120 Возвращает closed(lk)
```

<a id="sym-1757835"></a>

## boost::executors::serial_executor_cont::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 129 · function

```
bool boost::executors::serial_executor_cont::try_executing_one()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-1757836"></a>

## boost::executors::serial_executor_cont::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 147 · function

```
void boost::executors::serial_executor_cont::submit(Closure & closure)
```

AST · строки 147–152

```
149 Объявляет — lock_guard<mutex> lk(mtx_);
150 Если (closed(lk))
150   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
151 Записывает в fut_ значение fut_.then(ex_, continuation(work(closure)))
```

<a id="sym-1757837"></a>

## boost::executors::serial_executor_cont::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 154 · function

```
void boost::executors::serial_executor_cont::submit(void (* closure)())
```

AST · строки 154–159

```
156 Объявляет — lock_guard<mutex> lk(mtx_);
157 Если (closed(lk))
157   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
158 Записывает в fut_ значение fut_.then(ex_, continuation(work(closure)))
```

<a id="sym-1757838"></a>

## boost::executors::serial_executor_cont::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/serial_executor_cont.hpp, строка 162 · function

```
void boost::executors::serial_executor_cont::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 162–167

```
164 Объявляет — lock_guard<mutex> lk(mtx_);
165 Если (closed(lk))
165   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
166 Записывает в fut_ значение fut_.then(ex_, continuation(work(boost::forward<Closure>(closure))))
```

<a id="sym-1757839"></a>

## boost::executors::thread_executor::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 49 · function

```
bool boost::executors::thread_executor::try_executing_one()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-1757840"></a>

## boost::executors::thread_executor::thread_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 63 · function

```
thread_executor boost::executors::thread_executor::thread_executor()
```

AST · строки 63–66

```
64 Инициализирует — : closed_(false)
65 Пустое тело функции.
```

<a id="sym-1757841"></a>

## boost::executors::thread_executor::~thread_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 72 · function

```
boost::executors::thread_executor::~thread_executor()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–77

```
75 Вызывает close()
```

<a id="sym-1757842"></a>

## boost::executors::thread_executor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 83 · function

```
void boost::executors::thread_executor::close()
```

AST · строки 83–87

```
85 Объявляет — lock_guard<mutex> lk(mtx_);
86 Записывает в closed_ значение true
```

<a id="sym-1757843"></a>

## boost::executors::thread_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 92 · function

```
bool boost::executors::thread_executor::closed(lock_guard<mutex> &)
```

AST · строки 92–95

```
94 Возвращает closed_
```

<a id="sym-1757844"></a>

## boost::executors::thread_executor::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 96 · function

```
bool boost::executors::thread_executor::closed()
```

AST · строки 96–100

```
98 Объявляет — lock_guard<mutex> lk(mtx_);
99 Возвращает closed(lk)
```

<a id="sym-1757845"></a>

## boost::executors::thread_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 116 · function

```
void boost::executors::thread_executor::submit(Closure & closure)
```

AST · строки 116–123

```
118 Объявляет — lock_guard<mutex> lk(mtx_);
119 Если (closed(lk))
119   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
120 Вызывает threads_.reserve(threads_.size() + 1)
121 Объявляет — thread th(closure);
122 Вызывает threads_.push_back(thread_t(boost::move(th)))
```

<a id="sym-1757846"></a>

## boost::executors::thread_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 125 · function

```
void boost::executors::thread_executor::submit(void (* closure)())
```

AST · строки 125–132

```
127 Объявляет — lock_guard<mutex> lk(mtx_);
128 Если (closed(lk))
128   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
129 Вызывает threads_.reserve(threads_.size() + 1)
130 Объявляет — thread th(closure);
131 Вызывает threads_.push_back(thread_t(boost::move(th)))
```

<a id="sym-1757847"></a>

## boost::executors::thread_executor::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 135 · function

```
void boost::executors::thread_executor::submit(BOOST_THREAD_FWD_REF (Closure)closure)
```

AST · строки 135–142

```
137 Объявляет — lock_guard<mutex> lk(mtx_);
138 Если (closed(lk))
138   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
139 Вызывает threads_.reserve(threads_.size() + 1)
140 Объявляет — thread th(boost::forward<Closure>(closure));
141 Вызывает threads_.push_back(thread_t(boost::move(th)))
```

<a id="sym-1757848"></a>

## boost::executors::thread_executor::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/executors/thread_executor.hpp, строка 150 · function

```
bool boost::executors::thread_executor::reschedule_until(Pred const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–153

```
152 Возвращает false
```

<a id="sym-1757849"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 29 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE(v1)
```

AST с фрагментами · строки 29–63

```
32 Вложенное определение — class BOOST_SYMBOL_VISIBLE exception_list: public std::exception
62 Операция — ;
```

<a id="sym-1757850"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::~exception_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 39 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::~exception_list()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1757851"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 41 · function

```
void boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::add(exception_ptr const & e)
```

Передаёт управление list_.push_back с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает list_.push_back(e)
```

<a id="sym-1757852"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 45 · function

```
size_t boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::size() const
```

Возвращает результат list_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает list_.size()
```

<a id="sym-1757853"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 49 · function

```
const_iterator boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::begin() const
```

Возвращает результат list_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает list_.begin()
```

<a id="sym-1757854"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 53 · function

```
const_iterator boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::end() const
```

Возвращает результат list_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–56

```
55 Возвращает list_.end()
```

<a id="sym-1757855"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/exception_list.hpp, строка 57 · function

```
const char * boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::exception_list::what() const
```

Границы Ctags · строки 57–60

```
59 Возвращает "exception_list"
```

<a id="sym-1757856"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v1/inline_namespace.hpp, строка 19 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE(v1)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1757857"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/inline_namespace.hpp, строка 20 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE(v2)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1757858"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 37 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE(v2)
```

AST с фрагментами · строки 37–313

```
39 Вложенное определение — class BOOST_SYMBOL_VISIBLE task_canceled_exception: public std::exception
```

<a id="sym-1757859"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_canceled_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 45 · function

```
const char * boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_canceled_exception::what() const
```

Границы Ctags · строки 45–46

```
46 Возвращает "task_canceled_exception"
```

<a id="sym-1757860"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::detail::handle_task_region_exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 54 · function

```
void boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::detail::handle_task_region_exceptions(exception_list & errors)
```

AST с фрагментами · строки 54–82

```
56 Фрагмент с неоднозначным синтаксисом — try { throw; }
59 Ветка препроцессора — #if defined BOOST_THREAD_TASK_REGION_HAS_SHARED_CANCELED
60   Вложенное определение — catch (task_canceled_exception&)
64 Вложенное определение — catch (exception_list const& el)
78 Вложенное определение — catch (...)
```

<a id="sym-1757861"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::detail::wrapped::wrapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 90 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::detail::wrapped::wrapped(TRH & tr,BOOST_THREAD_RV_REF (F)f)
```

AST · строки 90–91

```
90 Инициализирует — : tr(tr), f(move(f))
91 Пустое тело функции.
```

<a id="sym-1757862"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::detail::wrapped::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 92 · function

```
void boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::detail::wrapped::operator ()()
```

AST · строки 92–104

```
94 Защищённый блок — try
96   Вызывает f()
98   Обработчик исключения — catch (...)
100     Объявляет — lock_guard<mutex> lk(tr.mtx);
101     Записывает в tr.canceled значение true
102     Выбрасывает исключение — throw;
```

<a id="sym-1757863"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::wait_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 127 · function

```
void boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::wait_all()
```

AST · строки 127–150

```
129 Вызывает wait_for_all(group.begin(), group.end())
131 Цикл — for (group_type::iterator it = group.begin(); it != group.end(); ++it)
133   Объявляет — BOOST_THREAD_FUTURE<void>& f = *it;
134   Если (f.has_exception())
136     Защищённый блок — try
138       Вызывает boost::rethrow_exception(f.get_exception_ptr())
140       Обработчик исключения — catch (...)
142         Вызывает detail::handle_task_region_exceptions(exs)
146 Если (exs.size() != 0)
148   Вызывает boost::throw_exception(exs)
```

<a id="sym-1757864"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 153 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen()
```

AST · строки 153–154

```
154 Пустое тело функции.
```

<a id="sym-1757865"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 158 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen()
```

AST · строки 158–161

```
159 Инициализирует — : canceled(false) , ex(0)
161 Пустое тело функции.
```

<a id="sym-1757866"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 162 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen(Executor & ex)
```

AST · строки 162–165

```
163 Инициализирует — : canceled(false) , ex(&ex)
165 Пустое тело функции.
```

<a id="sym-1757867"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 170 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen()
```

AST · строки 170–172

```
171 Инициализирует — : ex(0)
172 Пустое тело функции.
```

<a id="sym-1757868"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 173 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen(Executor & ex)
```

AST · строки 173–175

```
174 Инициализирует — : ex(&ex)
175 Пустое тело функции.
```

<a id="sym-1757869"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 179 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::task_region_handle_gen()
```

AST · строки 179–182

```
180 Инициализирует — : canceled(false)
181 Пустое тело функции.
```

<a id="sym-1757870"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::~task_region_handle_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 185 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::~task_region_handle_gen()
```

AST · строки 185–188

```
186 Пустое тело функции.
```

<a id="sym-1757871"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 208 · function

```
void boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::run(BOOST_THREAD_FWD_REF (F)f)
```

AST · строки 208–229

```
210 Ветка препроцессора — #if defined BOOST_THREAD_TASK_REGION_HAS_SHARED_CANCELED
212   Объявляет — lock_guard<mutex> lk(mtx);
213   Если (canceled)
214     Вызывает boost::throw_exception(task_canceled_exception())
217   Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_EXECUTORS
218     Вызывает group.push_back(async(*ex, detail::wrapped<task_region_handle_gen<Executor>, F>(*this, forward<F>(f))))
219     Ветка препроцессора — #else
220       Вызывает group.push_back(async(detail::wrapped<task_region_handle_gen<Executor>, F>(*this, forward<F>(f))))
222   Ветка препроцессора — #else
223     Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_EXECUTORS
224       Вызывает group.push_back(async(*ex, forward<F>(f)))
225       Ветка препроцессора — #else
226         Вызывает group.push_back(async(forward<F>(f)))
```

<a id="sym-1757872"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 231 · function

```
void boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle_gen::wait()
```

AST · строки 231–242

```
233 Ветка препроцессора — #if defined BOOST_THREAD_TASK_REGION_HAS_SHARED_CANCELED
235   Объявляет — lock_guard<mutex> lk(mtx);
236   Если (canceled)
237     Вызывает boost::throw_exception(task_canceled_exception())
241 Вызывает wait_all()
```

<a id="sym-1757873"></a>

## boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle::task_region_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/experimental/parallel/v2/task_region.hpp, строка 259 · function

```
boost::experimental::parallel::BOOST_THREAD_INLINE_NAMESPACE::task_region_handle::task_region_handle()
```

AST · строки 259–264

```
259 Инициализирует — : task_region_handle_gen<default_executor>()
261 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_EXECUTORS
262   Записывает в ex значение &tp
```

<a id="sym-1757874"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 52 · function

```
externally_locked boost::externally_locked::externally_locked(mutex_type & mtx,const T & obj)
```

AST · строки 52–55

```
52 Инициализирует — : obj_(obj), mtx_(&mtx)
54 Пустое тело функции.
```

<a id="sym-1757875"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 61 · function

```
boost::externally_locked::externally_locked(mutex_type & mtx,BOOST_THREAD_RV_REF (T)obj)
```

AST · строки 61–64

```
61 Инициализирует — : obj_(move(obj)), mtx_(&mtx)
63 Пустое тело функции.
```

<a id="sym-1757876"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 70 · function

```
boost::externally_locked::externally_locked(mutex_type & mtx)
```

AST · строки 70–73

```
71 Инициализирует — : obj_(), mtx_(&mtx)
72 Пустое тело функции.
```

<a id="sym-1757877"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 78 · function

```
boost::externally_locked::externally_locked(externally_locked const & rhs)
```

AST · строки 78–81

```
79 Инициализирует — : obj_(rhs.obj_), mtx_(rhs.mtx_)
80 Пустое тело функции.
```

<a id="sym-1757878"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 85 · function

```
boost::externally_locked::externally_locked(BOOST_THREAD_RV_REF (externally_locked)rhs)
```

Границы Ctags · строки 85–88

```
87 Пустое тело функции.
```

<a id="sym-1757879"></a>

## boost::externally_locked::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 91 · function

```
externally_locked & boost::externally_locked::operator =(externally_locked const & rhs)
```

Границы Ctags · строки 91–96

```
93 Записывает в obj_ значение rhs.obj_
94 Записывает в mtx_ значение rhs.mtx_
95 Возвращает *this
```

<a id="sym-1757880"></a>

## boost::externally_locked::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 99 · function

```
externally_locked & boost::externally_locked::operator =(BOOST_THREAD_RV_REF (externally_locked)rhs)
```

Границы Ctags · строки 99–104

```
101 Записывает в obj_ значение move(BOOST_THREAD_RV(rhs).obj_)
102 Записывает в mtx_ значение rhs.mtx_
103 Возвращает *this
```

<a id="sym-1757881"></a>

## boost::externally_locked::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 106 · function

```
void boost::externally_locked::swap(externally_locked & rhs)
```

AST · строки 106–110

```
108 Вызывает boost::core::invoke_swap(obj_, rhs.obj_)
109 Вызывает boost::core::invoke_swap(mtx_, rhs.mtx_)
```

<a id="sym-1757882"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 119 · function

```
T & boost::externally_locked::get(strict_lock<mutex_type> & lk)
```

Границы Ctags · строки 119–123

```
121 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
122 Возвращает obj_
```

<a id="sym-1757883"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 125 · function

```
const T & boost::externally_locked::get(strict_lock<mutex_type> & lk) const
```

Границы Ctags · строки 125–129

```
127 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
128 Возвращает obj_
```

<a id="sym-1757884"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 132 · function

```
T & boost::externally_locked::get(nested_strict_lock<Lock> & lk)
```

Границы Ctags · строки 132–137

```
134 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
135 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
136 Возвращает obj_
```

<a id="sym-1757885"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 140 · function

```
const T & boost::externally_locked::get(nested_strict_lock<Lock> & lk) const
```

Границы Ctags · строки 140–145

```
142 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
143 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
144 Возвращает obj_
```

<a id="sym-1757886"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 154 · function

```
T & boost::externally_locked::get(Lock & lk)
```

Границы Ctags · строки 154–163

```
156 Вызывает BOOST_CONCEPT_ASSERT(( StrictLock<Lock> ))
157 Вызывает BOOST_STATIC_ASSERT( (is_strict_lock<Lock>::value))
158 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
160 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
162 Возвращает obj_
```

<a id="sym-1757887"></a>

## boost::externally_locked::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 165 · function

```
mutex_type * boost::externally_locked::mutex() const
```

Границы Ctags · строки 165–168

```
167 Возвращает mtx_
```

<a id="sym-1757888"></a>

## boost::externally_locked::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 172 · function

```
void boost::externally_locked::lock()
```

Передаёт управление mtx_->lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает mtx_->lock()
```

<a id="sym-1757889"></a>

## boost::externally_locked::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 176 · function

```
void boost::externally_locked::unlock()
```

Передаёт управление mtx_->unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает mtx_->unlock()
```

<a id="sym-1757890"></a>

## boost::externally_locked::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 180 · function

```
bool boost::externally_locked::try_lock()
```

Возвращает результат mtx_->try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает mtx_->try_lock()
```

<a id="sym-1757891"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 213 · function

```
externally_locked boost::externally_locked::externally_locked(T & obj,mutex_type & mtx)
```

AST · строки 213–216

```
213 Инициализирует — : obj_(&obj), mtx_(&mtx)
215 Пустое тело функции.
```

<a id="sym-1757892"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 219 · function

```
boost::externally_locked::externally_locked(externally_locked const & rhs)
```

AST · строки 219–222

```
219 Инициализирует — : obj_(rhs.obj_), mtx_(rhs.mtx_)
221 Пустое тело функции.
```

<a id="sym-1757893"></a>

## boost::externally_locked::externally_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 225 · function

```
boost::externally_locked::externally_locked(BOOST_THREAD_RV_REF (externally_locked)rhs)
```

Границы Ctags · строки 225–228

```
227 Пустое тело функции.
```

<a id="sym-1757894"></a>

## boost::externally_locked::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 231 · function

```
externally_locked & boost::externally_locked::operator =(externally_locked const & rhs)
```

Границы Ctags · строки 231–236

```
233 Записывает в obj_ значение rhs.obj_
234 Записывает в mtx_ значение rhs.mtx_
235 Возвращает *this
```

<a id="sym-1757895"></a>

## boost::externally_locked::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 239 · function

```
externally_locked & boost::externally_locked::operator =(BOOST_THREAD_RV_REF (externally_locked)rhs)
```

Границы Ctags · строки 239–244

```
241 Записывает в obj_ значение rhs.obj_
242 Записывает в mtx_ значение rhs.mtx_
243 Возвращает *this
```

<a id="sym-1757896"></a>

## boost::externally_locked::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 246 · function

```
void boost::externally_locked::swap(externally_locked & rhs)
```

AST · строки 246–250

```
248 Вызывает boost::core::invoke_swap(obj_, rhs.obj_)
249 Вызывает boost::core::invoke_swap(mtx_, rhs.mtx_)
```

<a id="sym-1757897"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 258 · function

```
T & boost::externally_locked::get(strict_lock<mutex_type> const & lk)
```

Границы Ctags · строки 258–262

```
260 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
261 Возвращает *obj_
```

<a id="sym-1757898"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 264 · function

```
const T & boost::externally_locked::get(strict_lock<mutex_type> const & lk) const
```

Границы Ctags · строки 264–268

```
266 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
267 Возвращает *obj_
```

<a id="sym-1757899"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 271 · function

```
T & boost::externally_locked::get(nested_strict_lock<Lock> const & lk)
```

Границы Ctags · строки 271–276

```
273 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
274 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
275 Возвращает *obj_
```

<a id="sym-1757900"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 279 · function

```
const T & boost::externally_locked::get(nested_strict_lock<Lock> const & lk) const
```

Границы Ctags · строки 279–284

```
281 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
282 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
283 Возвращает *obj_
```

<a id="sym-1757901"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 293 · function

```
T & boost::externally_locked::get(Lock const & lk)
```

Границы Ctags · строки 293–300

```
295 Вызывает BOOST_CONCEPT_ASSERT(( StrictLock<Lock> ))
296 Вызывает BOOST_STATIC_ASSERT( (is_strict_lock<Lock>::value))
297 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
298 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
299 Возвращает *obj_
```

<a id="sym-1757902"></a>

## boost::externally_locked::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 309 · function

```
T const & boost::externally_locked::get(Lock const & lk) const
```

Границы Ctags · строки 309–316

```
311 Вызывает BOOST_CONCEPT_ASSERT(( StrictLock<Lock> ))
312 Вызывает BOOST_STATIC_ASSERT( (is_strict_lock<Lock>::value))
313 Вызывает BOOST_STATIC_ASSERT( (is_same<mutex_type, typename Lock::mutex_type>::value))
314 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.owns_lock(mtx_), lock_error() )
315 Возвращает *obj_
```

<a id="sym-1757903"></a>

## boost::externally_locked::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 317 · function

```
mutex_type * boost::externally_locked::mutex() const
```

Границы Ctags · строки 317–320

```
319 Возвращает mtx_
```

<a id="sym-1757904"></a>

## boost::externally_locked::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 322 · function

```
void boost::externally_locked::lock()
```

Передаёт управление mtx_->lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает mtx_->lock()
```

<a id="sym-1757905"></a>

## boost::externally_locked::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 326 · function

```
void boost::externally_locked::unlock()
```

Передаёт управление mtx_->unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает mtx_->unlock()
```

<a id="sym-1757906"></a>

## boost::externally_locked::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 330 · function

```
bool boost::externally_locked::try_lock()
```

Возвращает результат mtx_->try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает mtx_->try_lock()
```

<a id="sym-1757907"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked.hpp, строка 343 · function

```
void boost::swap(externally_locked<T,MutexType> & lhs,externally_locked<T,MutexType> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает lhs.swap(rhs)
```

<a id="sym-1757908"></a>

## boost::stream_guard::stream_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 37 · function

```
stream_guard boost::stream_guard::stream_guard(externally_locked_stream<Stream,RecursiveMutex> & mtx)
```

AST · строки 37–41

```
37 Инициализирует — : mtx_(&mtx)
40 Вызывает mtx.lock()
```

<a id="sym-1757909"></a>

## boost::stream_guard::stream_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 43 · function

```
boost::stream_guard::stream_guard(externally_locked_stream<Stream,RecursiveMutex> & mtx,adopt_lock_t)
```

AST · строки 43–46

```
43 Инициализирует — : mtx_(&mtx)
45 Пустое тело функции.
```

<a id="sym-1757910"></a>

## boost::stream_guard::stream_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 48 · function

```
boost::stream_guard::stream_guard(BOOST_THREAD_RV_REF (stream_guard)rhs)
```

Выполняет присваивание rhs.mtx_ из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 48–52

```
51 Записывает в rhs.mtx_ значение 0
```

<a id="sym-1757911"></a>

## boost::stream_guard::~stream_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 54 · function

```
boost::stream_guard::~stream_guard()
```

AST · строки 54–57

```
56 Если (mtx_ != 0)
56   Вызывает mtx_->unlock()
```

<a id="sym-1757912"></a>

## boost::stream_guard::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 59 · function

```
bool boost::stream_guard::owns_lock(const mutex_type * l) const
```

AST · строки 59–62

```
61 Возвращает l == mtx_->mutex()
```

<a id="sym-1757913"></a>

## boost::stream_guard::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 67 · function

```
Stream & boost::stream_guard::get() const
```

Границы Ctags · строки 67–71

```
69 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( mtx_, lock_error() )
70 Возвращает mtx_->get(*this)
```

<a id="sym-1757914"></a>

## boost::stream_guard::bypass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 72 · function

```
Stream & boost::stream_guard::bypass() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает get()
```

<a id="sym-1757915"></a>

## boost::externally_locked_stream::externally_locked_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 104 · function

```
externally_locked_stream boost::externally_locked_stream::externally_locked_stream(Stream & stream,RecursiveMutex & mtx)
```

AST · строки 104–107

```
104 Инициализирует — : base_type(stream, mtx)
106 Пустое тело функции.
```

<a id="sym-1757916"></a>

## boost::externally_locked_stream::hold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 109 · function

```
stream_guard<Stream,RecursiveMutex> boost::externally_locked_stream::hold()
```

Границы Ctags · строки 109–112

```
111 Возвращает stream_guard<Stream, RecursiveMutex> (*this)
```

<a id="sym-1757917"></a>

## boost::externally_locked_stream::bypass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 113 · function

```
Stream & boost::externally_locked_stream::bypass() const
```

Границы Ctags · строки 113–117

```
115 Объявляет — stream_guard<Stream, RecursiveMutex> lk(*this);
116 Возвращает get(lk)
```

<a id="sym-1757918"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 122 · function

```
const stream_guard<Stream,RecursiveMutex> & boost::operator <<(const stream_guard<Stream,RecursiveMutex> & lck,T arg)
```

Границы Ctags · строки 122–126

```
124 Операция — lck.get() << arg
125 Возвращает lck
```

<a id="sym-1757919"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 129 · function

```
const stream_guard<Stream,RecursiveMutex> & boost::operator <<(const stream_guard<Stream,RecursiveMutex> & lck,Stream & (* arg)(Stream &))
```

Границы Ctags · строки 129–133

```
131 Операция — lck.get() << arg
132 Возвращает lck
```

<a id="sym-1757920"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 136 · function

```
const stream_guard<Stream,RecursiveMutex> & boost::operator >>(const stream_guard<Stream,RecursiveMutex> & lck,T & arg)
```

Границы Ctags · строки 136–140

```
138 Операция — lck.get() >> arg
139 Возвращает lck
```

<a id="sym-1757921"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 143 · function

```
stream_guard<Stream,RecursiveMutex> boost::operator <<(externally_locked_stream<Stream,RecursiveMutex> & mtx,T arg)
```

AST · строки 143–148

```
145 Объявляет — stream_guard<Stream, RecursiveMutex> lk(mtx);
146 Операция — mtx.get(lk) << arg
147 Возвращает boost::move(lk)
```

<a id="sym-1757922"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 151 · function

```
stream_guard<Stream,RecursiveMutex> boost::operator <<(externally_locked_stream<Stream,RecursiveMutex> & mtx,Stream & (* arg)(Stream &))
```

AST · строки 151–156

```
153 Объявляет — stream_guard<Stream, RecursiveMutex> lk(mtx);
154 Операция — mtx.get(lk) << arg
155 Возвращает boost::move(lk)
```

<a id="sym-1757923"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/externally_locked_stream.hpp, строка 159 · function

```
stream_guard<Stream,RecursiveMutex> boost::operator >>(externally_locked_stream<Stream,RecursiveMutex> & mtx,T & arg)
```

AST · строки 159–164

```
161 Объявляет — stream_guard<Stream, RecursiveMutex> lk(mtx);
162 Операция — mtx.get(lk) >> arg
163 Возвращает boost::move(lk)
```

<a id="sym-1757924"></a>

## boost::detail::shared_state_base::notify_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 23 · function

```
void boost::detail::shared_state_base::notify_deferred()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1757925"></a>

## boost::static_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 105 · function

```
shared_ptr<T> boost::static_shared_from_this(T * that)
```

AST · строки 105–108

```
107 Возвращает static_pointer_cast<T>(that->shared_from_this())
```

<a id="sym-1757926"></a>

## boost::static_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 110 · function

```
shared_ptr<T const> boost::static_shared_from_this(T const * that)
```

AST · строки 110–113

```
112 Возвращает static_pointer_cast<T const>(that->shared_from_this())
```

<a id="sym-1757927"></a>

## boost::detail::relocker::relocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 131 · function

```
boost::detail::relocker::relocker(boost::unique_lock<boost::mutex> & lk)
```

AST · строки 131–135

```
131 Инициализирует — : lock_(lk)
134 Вызывает lock_.unlock()
```

<a id="sym-1757928"></a>

## boost::detail::relocker::~relocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 136 · function

```
boost::detail::relocker::~relocker()
```

AST · строки 136–141

```
138 Если (! lock_.owns_lock())
139   Вызывает lock_.lock()
```

<a id="sym-1757929"></a>

## boost::detail::relocker::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 142 · function

```
void boost::detail::relocker::lock()
```

AST · строки 142–146

```
143 Если (! lock_.owns_lock())
144   Вызывает lock_.lock()
```

<a id="sym-1757930"></a>

## boost::detail::relocker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 148 · prototype

```
relocker & boost::detail::relocker::operator =(relocker const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757931"></a>

## boost::detail::shared_state_base::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 174 · function

```
void boost::detail::shared_state_base::launch_continuation()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-1757932"></a>

## boost::detail::shared_state_base::shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 178 · function

```
boost::detail::shared_state_base::shared_state_base()
```

AST · строки 178–186

```
178 Инициализирует — : done(false), is_valid_(true), is_deferred_(false), is_constructed(false), policy_(launch::none), continuations(), ex_()
186 Пустое тело функции.
```

<a id="sym-1757933"></a>

## boost::detail::shared_state_base::shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 188 · function

```
boost::detail::shared_state_base::shared_state_base(exceptional_ptr const & ex)
```

AST · строки 188–197

```
188 Инициализирует — : exception(ex.ptr_), done(true), is_valid_(true), is_deferred_(false), is_constructed(false), policy_(launch::none), continuations(), ex_()
197 Пустое тело функции.
```

<a id="sym-1757934"></a>

## boost::detail::shared_state_base::~shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 200 · function

```
boost::detail::shared_state_base::~shared_state_base()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-1757935"></a>

## boost::detail::shared_state_base::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 204 · function

```
bool boost::detail::shared_state_base::is_done()
```

AST · строки 204–207

```
206 Возвращает done
```

<a id="sym-1757936"></a>

## boost::detail::shared_state_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 209 · function

```
executor_ptr_type boost::detail::shared_state_base::get_executor()
```

AST · строки 209–212

```
211 Возвращает ex_
```

<a id="sym-1757937"></a>

## boost::detail::shared_state_base::set_executor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 214 · function

```
void boost::detail::shared_state_base::set_executor_policy(executor_ptr_type aex)
```

AST · строки 214–218

```
216 Вызывает set_executor()
217 Записывает в ex_ значение aex
```

<a id="sym-1757938"></a>

## boost::detail::shared_state_base::set_executor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 219 · function

```
void boost::detail::shared_state_base::set_executor_policy(executor_ptr_type aex,boost::lock_guard<boost::mutex> &)
```

AST · строки 219–223

```
221 Вызывает set_executor()
222 Записывает в ex_ значение aex
```

<a id="sym-1757939"></a>

## boost::detail::shared_state_base::set_executor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 224 · function

```
void boost::detail::shared_state_base::set_executor_policy(executor_ptr_type aex,boost::unique_lock<boost::mutex> &)
```

AST · строки 224–228

```
226 Вызывает set_executor()
227 Записывает в ex_ значение aex
```

<a id="sym-1757940"></a>

## boost::detail::shared_state_base::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 230 · function

```
bool boost::detail::shared_state_base::valid(boost::unique_lock<boost::mutex> &)
```

AST · строки 230–230

```
230 Возвращает is_valid_
```

<a id="sym-1757941"></a>

## boost::detail::shared_state_base::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 231 · function

```
bool boost::detail::shared_state_base::valid()
```

AST · строки 231–234

```
232 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
233 Возвращает valid(lk)
```

<a id="sym-1757942"></a>

## boost::detail::shared_state_base::invalidate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 235 · function

```
void boost::detail::shared_state_base::invalidate(boost::unique_lock<boost::mutex> &)
```

Выполняет присваивание is_valid_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–235

```
235 Записывает в is_valid_ значение false
```

<a id="sym-1757943"></a>

## boost::detail::shared_state_base::invalidate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 236 · function

```
void boost::detail::shared_state_base::invalidate()
```

AST · строки 236–239

```
237 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
238 Вызывает invalidate(lk)
```

<a id="sym-1757944"></a>

## boost::detail::shared_state_base::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 240 · function

```
void boost::detail::shared_state_base::validate(boost::unique_lock<boost::mutex> &)
```

Выполняет присваивание is_valid_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–240

```
240 Записывает в is_valid_ значение true
```

<a id="sym-1757945"></a>

## boost::detail::shared_state_base::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 241 · function

```
void boost::detail::shared_state_base::validate()
```

AST · строки 241–244

```
242 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
243 Вызывает validate(lk)
```

<a id="sym-1757946"></a>

## boost::detail::shared_state_base::set_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 246 · function

```
void boost::detail::shared_state_base::set_deferred()
```

AST · строки 246–250

```
248 Записывает в is_deferred_ значение true
249 Записывает в policy_ значение launch::deferred
```

<a id="sym-1757947"></a>

## boost::detail::shared_state_base::set_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 251 · function

```
void boost::detail::shared_state_base::set_async()
```

AST · строки 251–255

```
253 Записывает в is_deferred_ значение false
254 Записывает в policy_ значение launch::async
```

<a id="sym-1757948"></a>

## boost::detail::shared_state_base::set_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 257 · function

```
void boost::detail::shared_state_base::set_executor()
```

AST · строки 257–261

```
259 Записывает в is_deferred_ значение false
260 Записывает в policy_ значение launch::executor
```

<a id="sym-1757949"></a>

## boost::detail::shared_state_base::set_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 263 · function

```
void boost::detail::shared_state_base::set_executor()
```

AST · строки 263–265

```
264 Пустое тело функции.
```

<a id="sym-1757950"></a>

## boost::detail::shared_state_base::notify_when_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 267 · function

```
notify_when_ready_handle boost::detail::shared_state_base::notify_when_ready(boost::condition_variable_any & cv)
```

AST · строки 267–272

```
269 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
270 Вызывает do_callback(lock)
271 Возвращает external_waiters.insert(external_waiters.end(),&cv)
```

<a id="sym-1757951"></a>

## boost::detail::shared_state_base::unnotify_when_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 274 · function

```
void boost::detail::shared_state_base::unnotify_when_ready(notify_when_ready_handle it)
```

AST · строки 274–278

```
276 Объявляет — boost::lock_guard<boost::mutex> lock(this->mutex);
277 Вызывает external_waiters.erase(it)
```

<a id="sym-1757952"></a>

## boost::detail::shared_state_base::do_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 323 · prototype

```
void boost::detail::shared_state_base::do_continuation(boost::unique_lock<boost::mutex> &)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1757953"></a>

## boost::detail::shared_state_base::set_continuation_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 327 · function

```
void boost::detail::shared_state_base::set_continuation_ptr(continuation_ptr_type continuation,boost::unique_lock<boost::mutex> & lock)
```

AST · строки 327–333

```
329 Вызывает continuations.push_back(continuation)
330 Если (done)
331   Вызывает do_continuation(lock)
```

<a id="sym-1757954"></a>

## boost::detail::shared_state_base::mark_finished_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 335 · function

```
void boost::detail::shared_state_base::mark_finished_internal(boost::unique_lock<boost::mutex> & lock)
```

AST · строки 335–345

```
337 Записывает в done значение true
338 Вызывает waiters.notify_all()
339 Цикл — for(waiter_list::const_iterator it=external_waiters.begin(), end=external_waiters.end();it!=end;++it)
342   Вызывает (*it)->notify_all()
344 Вызывает do_continuation(lock)
```

<a id="sym-1757955"></a>

## boost::detail::shared_state_base::notify_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 346 · function

```
void boost::detail::shared_state_base::notify_deferred()
```

AST · строки 346–350

```
348 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
349 Вызывает mark_finished_internal(lock)
```

<a id="sym-1757956"></a>

## boost::detail::shared_state_base::do_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 352 · function

```
void boost::detail::shared_state_base::do_callback(boost::unique_lock<boost::mutex> & lock)
```

AST · строки 352–360

```
354 Если (callback && !done)
356   Объявляет — boost::function<void()> local_callback=callback;
357   Объявляет — relocker relock(lock);
358   Вызывает local_callback()
```

<a id="sym-1757957"></a>

## boost::detail::shared_state_base::run_if_is_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 362 · function

```
bool boost::detail::shared_state_base::run_if_is_deferred()
```

AST · строки 362–373

```
364 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
365 Если (is_deferred_)
367   Записывает в is_deferred_ значение false
368   Вызывает execute(lk)
369   Возвращает true
371 Иначе
372   Возвращает false
```

<a id="sym-1757958"></a>

## boost::detail::shared_state_base::run_if_is_deferred_or_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 374 · function

```
bool boost::detail::shared_state_base::run_if_is_deferred_or_ready()
```

AST · строки 374–386

```
376 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
377 Если (is_deferred_)
379   Записывает в is_deferred_ значение false
380   Вызывает execute(lk)
382   Возвращает true
384 Иначе
385   Возвращает done
```

<a id="sym-1757959"></a>

## boost::detail::shared_state_base::wait_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 387 · function

```
void boost::detail::shared_state_base::wait_internal(boost::unique_lock<boost::mutex> & lk,bool rethrow=true)
```

AST · строки 387–400

```
389 Вызывает do_callback(lk)
390 Если (is_deferred_)
392   Записывает в is_deferred_ значение false
393   Вызывает execute(lk)
395 Вызывает waiters.wait(lk, boost::bind(&shared_state_base::is_done, boost::ref(*this)))
396 Если (rethrow && exception)
398   Вызывает boost::rethrow_exception(exception)
```

<a id="sym-1757960"></a>

## boost::detail::shared_state_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 402 · function

```
void boost::detail::shared_state_base::wait(boost::unique_lock<boost::mutex> & lock,bool rethrow=true)
```

Передаёт управление wait_internal с аргументами lock, rethrow. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает wait_internal(lock, rethrow)
```

<a id="sym-1757961"></a>

## boost::detail::shared_state_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 407 · function

```
void boost::detail::shared_state_base::wait(bool rethrow=true)
```

AST · строки 407–411

```
409 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
410 Вызывает wait(lock, rethrow)
```

<a id="sym-1757962"></a>

## boost::detail::shared_state_base::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 415 · function

```
bool boost::detail::shared_state_base::timed_wait(Duration const & rel_time)
```

AST · строки 415–423

```
417 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
418 Если (is_deferred_)
419   Возвращает false
421 Вызывает do_callback(lock)
422 Возвращает waiters.timed_wait(lock, rel_time, boost::bind(&shared_state_base::is_done, boost::ref(*this)))
```

<a id="sym-1757963"></a>

## boost::detail::shared_state_base::timed_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 425 · function

```
bool boost::detail::shared_state_base::timed_wait_until(boost::system_time const & target_time)
```

AST · строки 425–433

```
427 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
428 Если (is_deferred_)
429   Возвращает false
431 Вызывает do_callback(lock)
432 Возвращает waiters.timed_wait(lock, target_time, boost::bind(&shared_state_base::is_done, boost::ref(*this)))
```

<a id="sym-1757964"></a>

## boost::detail::shared_state_base::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 439 · function

```
future_status boost::detail::shared_state_base::wait_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 439–450

```
441 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
442 Если (is_deferred_)
443   Возвращает future_status::deferred
444 Вызывает do_callback(lock)
445 Если (!waiters.wait_until(lock, abs_time, boost::bind(&shared_state_base::is_done, boost::ref(*this))))
447   Возвращает future_status::timeout
449 Возвращает future_status::ready
```

<a id="sym-1757965"></a>

## boost::detail::shared_state_base::mark_exceptional_finish_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 452 · function

```
void boost::detail::shared_state_base::mark_exceptional_finish_internal(boost::exception_ptr const & e,boost::unique_lock<boost::mutex> & lock)
```

AST · строки 452–456

```
454 Записывает в exception значение e
455 Вызывает mark_finished_internal(lock)
```

<a id="sym-1757966"></a>

## boost::detail::shared_state_base::mark_exceptional_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 458 · function

```
void boost::detail::shared_state_base::mark_exceptional_finish()
```

AST · строки 458–462

```
460 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
461 Вызывает mark_exceptional_finish_internal(boost::current_exception(), lock)
```

<a id="sym-1757967"></a>

## boost::detail::shared_state_base::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 464 · function

```
void boost::detail::shared_state_base::set_exception_deferred(exception_ptr e)
```

AST · строки 464–473

```
466 Объявляет — unique_lock<boost::mutex> lk(this->mutex);
467 Если (has_value(lk))
469   Вызывает throw_exception(promise_already_satisfied())
471 Записывает в exception значение e
472 Записывает в this->is_constructed значение true
```

<a id="sym-1757968"></a>

## boost::detail::shared_state_base::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 474 · function

```
void boost::detail::shared_state_base::set_exception_at_thread_exit(exception_ptr e)
```

AST · строки 474–485

```
476 Вызывает set_exception_deferred(e)
484 Вызывает detail::make_ready_at_thread_exit(shared_from_this())
```

<a id="sym-1757969"></a>

## boost::detail::shared_state_base::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 487 · function

```
bool boost::detail::shared_state_base::has_value() const
```

AST · строки 487–491

```
489 Объявляет — boost::lock_guard<boost::mutex> lock(this->mutex);
490 Возвращает done && ! exception
```

<a id="sym-1757970"></a>

## boost::detail::shared_state_base::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 493 · function

```
bool boost::detail::shared_state_base::has_value(unique_lock<boost::mutex> &) const
```

AST · строки 493–496

```
495 Возвращает done && ! exception
```

<a id="sym-1757971"></a>

## boost::detail::shared_state_base::has_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 498 · function

```
bool boost::detail::shared_state_base::has_exception() const
```

AST · строки 498–502

```
500 Объявляет — boost::lock_guard<boost::mutex> lock(this->mutex);
501 Возвращает done && exception
```

<a id="sym-1757972"></a>

## boost::detail::shared_state_base::launch_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 504 · function

```
launch boost::detail::shared_state_base::launch_policy(boost::unique_lock<boost::mutex> &) const
```

AST · строки 504–507

```
506 Возвращает policy_
```

<a id="sym-1757973"></a>

## boost::detail::shared_state_base::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 509 · function

```
future_state::state boost::detail::shared_state_base::get_state(boost::unique_lock<boost::mutex> &) const
```

AST · строки 509–519

```
511 Если (!done)
513   Возвращает future_state::waiting
515 Иначе
517   Возвращает future_state::ready
```

<a id="sym-1757974"></a>

## boost::detail::shared_state_base::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 520 · function

```
future_state::state boost::detail::shared_state_base::get_state() const
```

AST · строки 520–531

```
522 Объявляет — boost::lock_guard<boost::mutex> guard(this->mutex);
523 Если (!done)
525   Возвращает future_state::waiting
527 Иначе
529   Возвращает future_state::ready
```

<a id="sym-1757975"></a>

## boost::detail::shared_state_base::get_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 533 · function

```
exception_ptr boost::detail::shared_state_base::get_exception_ptr()
```

AST · строки 533–538

```
535 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
536 Вызывает wait_internal(lock, false)
537 Возвращает exception
```

<a id="sym-1757976"></a>

## boost::detail::shared_state_base::set_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 541 · function

```
void boost::detail::shared_state_base::set_wait_callback(F f,U * u)
```

AST · строки 541–545

```
543 Объявляет — boost::lock_guard<boost::mutex> lock(this->mutex);
544 Записывает в callback значение boost::bind(f,boost::ref(*u))
```

<a id="sym-1757977"></a>

## boost::detail::shared_state_base::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 547 · function

```
void boost::detail::shared_state_base::execute(boost::unique_lock<boost::mutex> &)
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-1757978"></a>

## boost::detail::shared_state_base::shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 550 · prototype

```
boost::detail::shared_state_base::shared_state_base(shared_state_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757979"></a>

## boost::detail::shared_state_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 551 · prototype

```
shared_state_base & boost::detail::shared_state_base::operator =(shared_state_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757980"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 582 · function

```
boost::detail::shared_state::shared_state()
```

AST · строки 582–584

```
582 Инициализирует — : result()
584 Пустое тело функции.
```

<a id="sym-1757981"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 585 · function

```
boost::detail::shared_state::shared_state(exceptional_ptr const & ex)
```

AST · строки 585–587

```
585 Инициализирует — : detail::shared_state_base(ex), result()
587 Пустое тело функции.
```

<a id="sym-1757982"></a>

## boost::detail::shared_state::mark_finished_with_result_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 592 · function

```
BOOST_THREAD_DO_CONTINUATION void boost::detail::shared_state::mark_finished_with_result_internal(source_reference_type result_,boost::unique_lock<boost::mutex> & lock)
```

AST · строки 592–600

```
594 Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_USES_OPTIONAL
595   Записывает в result значение result_
596   Ветка препроцессора — #else
597     Вызывает result.reset(new T(result_))
599 Вызывает this->mark_finished_internal(lock)
```

<a id="sym-1757983"></a>

## boost::detail::shared_state::mark_finished_with_result_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 602 · function

```
void boost::detail::shared_state::mark_finished_with_result_internal(rvalue_source_type result_,boost::unique_lock<boost::mutex> & lock)
```

AST · строки 602–612

```
604 Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_USES_OPTIONAL
605   Записывает в result значение boost::move(result_)
606   Ветка препроцессора — #elif ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
607     Вызывает result.reset(new T(boost::move(result_)))
608     Ветка препроцессора — #else
609       Вызывает result.reset(new T(static_cast<rvalue_source_type>(result_)))
611 Вызывает this->mark_finished_internal(lock)
```

<a id="sym-1757984"></a>

## boost::detail::shared_state::mark_finished_with_result_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 617 · function

```
void boost::detail::shared_state::mark_finished_with_result_internal(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_FWD_REF (Args)...args)
```

Границы Ctags · строки 617–625

```
619 Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_USES_OPTIONAL
620   Вызывает result.emplace(boost::forward<Args>(args)...)
621   Ветка препроцессора — #else
622     Вызывает result.reset(new T(boost::forward<Args>(args)...))
624 Вызывает this->mark_finished_internal(lock)
```

<a id="sym-1757985"></a>

## boost::detail::shared_state::mark_finished_with_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 628 · function

```
void boost::detail::shared_state::mark_finished_with_result(source_reference_type result_)
```

AST · строки 628–632

```
630 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
631 Вызывает this->mark_finished_with_result_internal(result_, lock)
```

<a id="sym-1757986"></a>

## boost::detail::shared_state::mark_finished_with_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 634 · function

```
void boost::detail::shared_state::mark_finished_with_result(rvalue_source_type result_)
```

AST · строки 634–643

```
636 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
638 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
639   Вызывает mark_finished_with_result_internal(boost::move(result_), lock)
640   Ветка препроцессора — #else
641     Вызывает mark_finished_with_result_internal(static_cast<rvalue_source_type>(result_), lock)
```

<a id="sym-1757987"></a>

## boost::detail::shared_state::get_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 645 · function

```
storage_type & boost::detail::shared_state::get_storage(boost::unique_lock<boost::mutex> & lk)
```

Границы Ctags · строки 645–649

```
647 Вызывает wait_internal(lk)
648 Возвращает result
```

<a id="sym-1757988"></a>

## boost::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 650 · function

```
move_dest_type boost::detail::shared_state::get(boost::unique_lock<boost::mutex> & lk)
```

AST · строки 650–653

```
652 Возвращает boost::move(*get_storage(lk))
```

<a id="sym-1757989"></a>

## boost::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 654 · function

```
move_dest_type boost::detail::shared_state::get()
```

AST · строки 654–658

```
656 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
657 Возвращает this->get(lk)
```

<a id="sym-1757990"></a>

## boost::detail::shared_state::get_sh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 660 · function

```
shared_future_get_result_type boost::detail::shared_state::get_sh(boost::unique_lock<boost::mutex> & lk)
```

AST · строки 660–663

```
662 Возвращает *get_storage(lk)
```

<a id="sym-1757991"></a>

## boost::detail::shared_state::get_sh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 664 · function

```
shared_future_get_result_type boost::detail::shared_state::get_sh()
```

AST · строки 664–668

```
666 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
667 Возвращает this->get_sh(lk)
```

<a id="sym-1757992"></a>

## boost::detail::shared_state::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 669 · function

```
void boost::detail::shared_state::set_value_deferred(source_reference_type result_)
```

AST · строки 669–683

```
671 Объявляет — unique_lock<boost::mutex> lk(this->mutex);
672 Если (this->has_value(lk))
674   Вызывает throw_exception(promise_already_satisfied())
676 Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_USES_OPTIONAL
677   Записывает в result значение result_
678   Ветка препроцессора — #else
679     Вызывает result.reset(new T(result_))
682 Записывает в this->is_constructed значение true
```

<a id="sym-1757993"></a>

## boost::detail::shared_state::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 684 · function

```
void boost::detail::shared_state::set_value_deferred(rvalue_source_type result_)
```

AST · строки 684–706

```
686 Объявляет — unique_lock<boost::mutex> lk(this->mutex);
687 Если (this->has_value(lk))
689   Вызывает throw_exception(promise_already_satisfied())
692 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
693   Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_USES_OPTIONAL
694     Записывает в result значение boost::move(result_)
695     Ветка препроцессора — #else
696       Вызывает result.reset(new T(boost::move(result_)))
698   Ветка препроцессора — #else
699     Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_USES_OPTIONAL
700       Записывает в result значение boost::move(result_)
701       Ветка препроцессора — #else
702         Вызывает result.reset(new T(static_cast<rvalue_source_type>(result_)))
705 Записывает в this->is_constructed значение true
```

<a id="sym-1757994"></a>

## boost::detail::shared_state::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 708 · function

```
void boost::detail::shared_state::set_value_at_thread_exit(source_reference_type result_)
```

AST · строки 708–724

```
710 Вызывает set_value_deferred(result_)
723 Вызывает detail::make_ready_at_thread_exit(shared_from_this())
```

<a id="sym-1757995"></a>

## boost::detail::shared_state::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 725 · function

```
void boost::detail::shared_state::set_value_at_thread_exit(rvalue_source_type result_)
```

AST · строки 725–747

```
727 Вызывает set_value_deferred(boost::move(result_))
746 Вызывает detail::make_ready_at_thread_exit(shared_from_this())
```

<a id="sym-1757996"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 750 · prototype

```
boost::detail::shared_state::shared_state(shared_state const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757997"></a>

## boost::detail::shared_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 751 · prototype

```
shared_state & boost::detail::shared_state::operator =(shared_state const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1757998"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 765 · function

```
boost::detail::shared_state::shared_state()
```

AST · строки 765–767

```
765 Инициализирует — : result(0)
767 Пустое тело функции.
```

<a id="sym-1757999"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 769 · function

```
boost::detail::shared_state::shared_state(exceptional_ptr const & ex)
```

AST · строки 769–771

```
769 Инициализирует — : detail::shared_state_base(ex), result(0)
771 Пустое тело функции.
```

<a id="sym-1758000"></a>

## boost::detail::shared_state::mark_finished_with_result_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 776 · function

```
BOOST_THREAD_DO_CONTINUATION void boost::detail::shared_state::mark_finished_with_result_internal(source_reference_type result_,boost::unique_lock<boost::mutex> & lock)
```

AST · строки 776–780

```
778 Записывает в result значение &result_
779 Вызывает mark_finished_internal(lock)
```

