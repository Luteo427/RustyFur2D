# Записи 1832001–1833000

[По модулям](README.md) · [Предыдущий том](symbols-1832.md) · [Следующий том](symbols-1834.md)

<a id="sym-1832001"></a>

## tbb::detail::d1::operator >

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1106 · function

```
bool tbb::detail::d1::operator >(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 1106–1110

```
1109 Возвращает rhs < lhs
```

<a id="sym-1832002"></a>

## tbb::detail::d1::operator >=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1113 · function

```
bool tbb::detail::d1::operator >=(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

AST · строки 1113–1117

```
1116 Возвращает !(lhs < rhs)
```

<a id="sym-1832003"></a>

## tbb::detail::d1::aggregated_operation::aggregated_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 41 · function

```
tbb::detail::d1::aggregated_operation::aggregated_operation()
```

AST · строки 41–41

```
41 Инициализирует — : status{}, next(nullptr)
41 Пустое тело функции.
```

<a id="sym-1832004"></a>

## tbb::detail::d1::aggregator_generic::aggregator_generic

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 53 · function

```
tbb::detail::d1::aggregator_generic::aggregator_generic()
```

AST · строки 53–53

```
53 Инициализирует — : pending_operations(nullptr), handler_busy(false)
53 Пустое тело функции.
```

<a id="sym-1832005"></a>

## tbb::detail::d1::aggregator_generic::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 65 · function

```
void tbb::detail::d1::aggregator_generic::execute(OperationType * op,HandlerType & handle_operations,bool long_life_time=true)
```

AST · строки 65–98

```
69 Объявляет — const uintptr_t status = op->status.load(std::memory_order_relaxed);
76 Вызывает call_itt_notify(releasing, &(op->status))
78 Объявляет — OperationType* res = pending_operations.load(std::memory_order_relaxed);
79 Тело цикла — do
80   Вызывает op->next.store(res, std::memory_order_relaxed)
79 Условие продолжения — (!pending_operations.compare_exchange_strong(res, op))
82 Если (!res)
86   Вызывает call_itt_notify(acquired, &pending_operations)
87   Вызывает start_handle_operations(handle_operations)
89   Если (long_life_time)
90     Вызывает __TBB_ASSERT(op->status.load(std::memory_order_relaxed), nullptr)
93 Иначе
93   Если (!status)
94     Вызывает __TBB_ASSERT(long_life_time, "Waiting for an operation object that might be destroyed during processing")
95     Вызывает call_itt_notify(prepare, &(op->status))
96     Вызывает spin_wait_while_eq(op->status, uintptr_t(0))
```

<a id="sym-1832006"></a>

## tbb::detail::d1::aggregator_generic::start_handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 103 · function

```
void tbb::detail::d1::aggregator_generic::start_handle_operations(HandlerType & handle_operations)
```

AST · строки 103–133

```
104 Объявляет — OperationType* op_list;
112 Вызывает call_itt_notify(prepare, &handler_busy)
115 Вызывает spin_wait_until_eq(handler_busy, uintptr_t(0))
116 Вызывает call_itt_notify(acquired, &handler_busy)
118 Вызывает handler_busy.store(1, std::memory_order_relaxed)
124 Вызывает call_itt_notify(releasing, &pending_operations)
126 Записывает в op_list значение pending_operations.exchange(nullptr)
129 Вызывает handle_operations(op_list)
132 Вызывает handler_busy.store(0, std::memory_order_release)
```

<a id="sym-1832007"></a>

## tbb::detail::d1::aggregator::aggregator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 145 · prototype

```
tbb::detail::d1::aggregator::aggregator()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832008"></a>

## tbb::detail::d1::aggregator::initialize_handler

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 147 · function

```
void tbb::detail::d1::aggregator::initialize_handler(HandlerType h)
```

Выполняет присваивание handle_operations из h. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в handle_operations значение h
```

<a id="sym-1832009"></a>

## tbb::detail::d1::aggregator::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 149 · function

```
void tbb::detail::d1::aggregator::execute(OperationType * op)
```

AST · строки 149–151

```
150 Вызывает aggregator_generic<OperationType>::execute(op, handle_operations)
```

<a id="sym-1832010"></a>

## tbb::detail::d1::aggregating_functor::aggregating_functor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 160 · prototype

```
tbb::detail::d1::aggregating_functor::aggregating_functor()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832011"></a>

## tbb::detail::d1::aggregating_functor::aggregating_functor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 161 · function

```
tbb::detail::d1::aggregating_functor::aggregating_functor(AggregatingClass * object)
```

AST · строки 161–163

```
161 Инициализирует — : my_object(object)
162 Вызывает __TBB_ASSERT(my_object, nullptr)
```

<a id="sym-1832012"></a>

## tbb::detail::d1::aggregating_functor::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aggregator.h, строка 165 · function

```
void tbb::detail::d1::aggregating_functor::operator ()(OperationList * op_list)
```

AST · строки 165–168

```
166 Вызывает __TBB_ASSERT(my_object, nullptr)
167 Вызывает my_object->handle_operations(op_list)
```

<a id="sym-1832013"></a>

## tbb::detail::d0::aligned_space::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aligned_space.h, строка 36 · function

```
T * tbb::detail::d0::aligned_space::begin() const
```

AST · строки 36–36

```
36 Возвращает punned_cast<T*>(&aligned_array)
```

<a id="sym-1832014"></a>

## tbb::detail::d0::aligned_space::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_aligned_space.h, строка 39 · function

```
T * tbb::detail::d0::aligned_space::end() const
```

AST · строки 39–39

```
39 Возвращает begin() + N
```

<a id="sym-1832015"></a>

## tbb::detail::d0::copy_assign_allocators_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 58 · function

```
void tbb::detail::d0::copy_assign_allocators_impl(Allocator & lhs,const Allocator & rhs,std::true_type)
```

Выполняет присваивание lhs из rhs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–60

```
59 Записывает в lhs значение rhs
```

<a id="sym-1832016"></a>

## tbb::detail::d0::copy_assign_allocators_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 63 · function

```
void tbb::detail::d0::copy_assign_allocators_impl(Allocator &,const Allocator &,std::false_type)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1832017"></a>

## tbb::detail::d0::copy_assign_allocators

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 67 · function

```
void tbb::detail::d0::copy_assign_allocators(Allocator & lhs,const Allocator & rhs)
```

AST · строки 67–70

```
68 Операция — using pocca_type = typename allocator_traits<Allocator>::propagate_on_container_copy_assignment;
69 Вызывает copy_assign_allocators_impl(lhs, rhs, pocca_type())
```

<a id="sym-1832018"></a>

## tbb::detail::d0::move_assign_allocators_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 73 · function

```
void tbb::detail::d0::move_assign_allocators_impl(Allocator & lhs,Allocator & rhs,std::true_type)
```

AST · строки 73–75

```
74 Записывает в lhs значение std::move(rhs)
```

<a id="sym-1832019"></a>

## tbb::detail::d0::move_assign_allocators_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 78 · function

```
void tbb::detail::d0::move_assign_allocators_impl(Allocator &,Allocator &,std::false_type)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1832020"></a>

## tbb::detail::d0::move_assign_allocators

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 82 · function

```
void tbb::detail::d0::move_assign_allocators(Allocator & lhs,Allocator & rhs)
```

AST · строки 82–85

```
83 Операция — using pocma_type = typename allocator_traits<Allocator>::propagate_on_container_move_assignment;
84 Вызывает move_assign_allocators_impl(lhs, rhs, pocma_type())
```

<a id="sym-1832021"></a>

## tbb::detail::d0::swap_allocators_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 88 · function

```
void tbb::detail::d0::swap_allocators_impl(Allocator & lhs,Allocator & rhs,std::true_type)
```

AST · строки 88–91

```
89 Объявляет — using std::swap;
90 Вызывает swap(lhs, rhs)
```

<a id="sym-1832022"></a>

## tbb::detail::d0::swap_allocators_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 94 · function

```
void tbb::detail::d0::swap_allocators_impl(Allocator &,Allocator &,std::false_type)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1832023"></a>

## tbb::detail::d0::swap_allocators

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_allocator_traits.h, строка 98 · function

```
void tbb::detail::d0::swap_allocators(Allocator & lhs,Allocator & rhs)
```

AST · строки 98–101

```
99 Операция — using pocs_type = typename allocator_traits<Allocator>::propagate_on_container_swap;
100 Вызывает swap_allocators_impl(lhs, rhs, pocs_type())
```

<a id="sym-1832024"></a>

## rml::internal::assertion_failure

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_assert.h, строка 35 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC rml::internal::assertion_failure(const char * location,int line,const char * expression,const char * comment)
```

Комментарий исходника

```
Normally called from __TBB_ASSERT macro.
If assertion handler is not set, the default one is used, which prints the message for assertion
failure and aborts. The setting of an assertion handler is available as part of oneTBB
specification extension.
```

<a id="sym-1832025"></a>

## tbb::detail::d2::is_valid_page

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 38 · function

```
bool tbb::detail::d2::is_valid_page(const Page p)
```

AST · строки 38–40

```
39 Возвращает reinterpret_cast<std::uintptr_t>(p) > 1
```

<a id="sym-1832026"></a>

## tbb::detail::d2::micro_queue::padded_page::padded_page

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 80 · function

```
tbb::detail::d2::micro_queue::padded_page::padded_page()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1832027"></a>

## tbb::detail::d2::micro_queue::padded_page::~padded_page

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 81 · function

```
tbb::detail::d2::micro_queue::padded_page::~padded_page()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1832028"></a>

## tbb::detail::d2::micro_queue::padded_page::operator [] 

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 83 · function

```
reference tbb::detail::d2::micro_queue::padded_page::operator [] (std::size_t index)
```

AST · строки 83–86

```
84 Вызывает __TBB_ASSERT(index < items_per_page, "Index out of range")
85 Возвращает items[index]
```

<a id="sym-1832029"></a>

## tbb::detail::d2::micro_queue::padded_page::operator [] 

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 88 · function

```
const_reference tbb::detail::d2::micro_queue::padded_page::operator [] (std::size_t index) const
```

AST · строки 88–91

```
89 Вызывает __TBB_ASSERT(index < items_per_page, "Index out of range")
90 Возвращает items[index]
```

<a id="sym-1832030"></a>

## tbb::detail::d2::micro_queue::micro_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 107 · prototype

```
tbb::detail::d2::micro_queue::micro_queue()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832031"></a>

## tbb::detail::d2::micro_queue::micro_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 108 · prototype

```
tbb::detail::d2::micro_queue::micro_queue(const micro_queue &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832032"></a>

## tbb::detail::d2::micro_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 109 · prototype

```
micro_queue & tbb::detail::d2::micro_queue::operator =(const micro_queue &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1832033"></a>

## tbb::detail::d2::micro_queue::prepare_page

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 111 · function

```
size_type tbb::detail::d2::micro_queue::prepare_page(ticket_type k,queue_rep_type & base,page_allocator_type page_allocator,padded_page * & p)
```

AST · строки 111–142

```
113 Вызывает __TBB_ASSERT(p == nullptr, "Invalid page argument for prepare_page")
114 Обновляет k операцией &= с -queue_rep_type::n_queue
115 Объявляет — size_type index = modulo_power_of_two(k / queue_rep_type::n_queue, items_per_page);
116 Если (!index)
117   Вызывает try_call( [&] { p = page_allocator_traits::allocate(page_allocator, 1); }).on_exception( [&] { ++base.n_invalid_entries; invalidate_page( k ); })
123   Вызывает page_allocator_traits::construct(page_allocator, p)
126 Вызывает spin_wait_until_my_turn(tail_counter, k, base)
127 Вызывает d1::call_itt_notify(d1::acquired, &tail_counter)
129 Если (p)
130   Объявляет — spin_mutex::scoped_lock lock( page_mutex );
131   Объявляет — padded_page* q = tail_page.load(std::memory_order_relaxed);
132   Если (is_valid_page(q))
133     Записывает в q->next значение p
134   Иначе
135     Вызывает head_page.store(p, std::memory_order_relaxed)
137   Вызывает tail_page.store(p, std::memory_order_relaxed)
138 Иначе
139   Записывает в p значение tail_page.load(std::memory_order_relaxed)
141 Возвращает index
```

<a id="sym-1832034"></a>

## tbb::detail::d2::micro_queue::prepare_page::__anon839282c50202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 117 · function

```
tbb::detail::d2::micro_queue::prepare_page::__anon839282c50202
```

Лямбда AST · строки 117–119

```
117 Захват лямбды — [&]
118 Записывает в p значение page_allocator_traits::allocate(page_allocator, 1)
```

<a id="sym-1832035"></a>

## tbb::detail::d2::micro_queue::prepare_page::__anon839282c50302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 119 · function

```
tbb::detail::d2::micro_queue::prepare_page::__anon839282c50302
```

Лямбда AST · строки 119–122

```
119 Захват лямбды — [&]
120 Операция — ++base.n_invalid_entries
121 Вызывает invalidate_page( k )
```

<a id="sym-1832036"></a>

## tbb::detail::d2::micro_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 145 · function

```
void tbb::detail::d2::micro_queue::push(ticket_type k,queue_rep_type & base,queue_allocator_type & allocator,Args &&...args)
```

AST · строки 145–167

```
147 Объявляет — padded_page* p = nullptr;
148 Объявляет — page_allocator_type page_allocator(allocator);
149 Объявляет — size_type index = prepare_page(k, base, page_allocator, p);
150 Вызывает __TBB_ASSERT(p != nullptr, "Page was not prepared")
154 Объявляет — auto value_guard = make_raii_guard([&] { ++base.n_invalid_entries; d1::call_itt_notify(d1::releasing, &tail_counter); tail_counter.fetch_add(queue_rep_type::n_queue); });
160 Вызывает page_allocator_traits::construct(page_allocator, &(*p)[index], std::forward<Args>(args)...)
162 Вызывает p->mask.store(p->mask.load(std::memory_order_relaxed) | uintptr_t(1) << index, std::memory_order_relaxed)
163 Вызывает d1::call_itt_notify(d1::releasing, &tail_counter)
165 Вызывает value_guard.dismiss()
166 Вызывает tail_counter.fetch_add(queue_rep_type::n_queue)
```

<a id="sym-1832037"></a>

## tbb::detail::d2::micro_queue::push::__anon839282c50402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 154 · function

```
tbb::detail::d2::micro_queue::push::__anon839282c50402
```

Лямбда AST · строки 154–158

```
154 Захват лямбды — [&]
155 Операция — ++base.n_invalid_entries
156 Вызывает d1::call_itt_notify(d1::releasing, &tail_counter)
157 Вызывает tail_counter.fetch_add(queue_rep_type::n_queue)
```

<a id="sym-1832038"></a>

## tbb::detail::d2::micro_queue::abort_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 169 · function

```
void tbb::detail::d2::micro_queue::abort_push(ticket_type k,queue_rep_type & base,queue_allocator_type & allocator)
```

AST · строки 169–174

```
170 Объявляет — padded_page* p = nullptr;
171 Вызывает prepare_page(k, base, allocator, p)
172 Операция — ++base.n_invalid_entries
173 Вызывает tail_counter.fetch_add(queue_rep_type::n_queue)
```

<a id="sym-1832039"></a>

## tbb::detail::d2::micro_queue::pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 176 · function

```
bool tbb::detail::d2::micro_queue::pop(void * dst,ticket_type k,queue_rep_type & base,queue_allocator_type & allocator)
```

AST · строки 176–198

```
177 Обновляет k операцией &= с -queue_rep_type::n_queue
178 Вызывает spin_wait_until_eq(head_counter, k)
179 Вызывает d1::call_itt_notify(d1::acquired, &head_counter)
180 Вызывает spin_wait_while_eq(tail_counter, k)
181 Вызывает d1::call_itt_notify(d1::acquired, &tail_counter)
182 Объявляет — padded_page *p = head_page.load(std::memory_order_relaxed);
183 Вызывает __TBB_ASSERT( p, nullptr )
184 Объявляет — size_type index = modulo_power_of_two( k/queue_rep_type::n_queue, items_per_page );
185 Объявляет — bool success = false;
187 Объявляет — page_allocator_type page_allocator(allocator);
188 Объявляет — micro_queue_pop_finalizer<self_type, value_type, page_allocator_type> finalizer(*this, page_allocator, k + queue_rep_type::n_queue, index == items_per_page - 1 ? p : nullptr );
190 Если (p->mask.load(std::memory_order_relaxed) & (std::uintptr_t(1) << index))
191   Записывает в success значение true
192   Вызывает assign_and_destroy_item(dst, *p, index)
193 Иначе
194   Операция — --base.n_invalid_entries
197 Возвращает success
```

<a id="sym-1832040"></a>

## tbb::detail::d2::micro_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 200 · function

```
micro_queue & tbb::detail::d2::micro_queue::assign(const micro_queue & src,queue_allocator_type & allocator,item_constructor_type construct_item)
```

Границы Ctags · строки 200–246

```
203 Вызывает head_counter.store(src.head_counter.load(std::memory_order_relaxed), std::memory_order_relaxed)
204 Вызывает tail_counter.store(src.tail_counter.load(std::memory_order_relaxed), std::memory_order_relaxed)
206 Объявляет — const padded_page* srcp = src.head_page.load(std::memory_order_relaxed);
207 Если ( is_valid_page(srcp) )
208   Объявляет — ticket_type g_index = head_counter.load(std::memory_order_relaxed);
209   Объявляет — size_type n_items = (tail_counter.load(std::memory_order_relaxed) - head_counter.load(std::memory_order_relaxed)) / queue_rep_type::n_queue;
211   Объявляет — size_type index = modulo_power_of_two(head_counter.load(std::memory_order_relaxed) / queue_rep_type::n_queue, items_per_page);
212   Объявляет — size_type end_in_first_page = (index+n_items < items_per_page) ? (index + n_items) : items_per_page;
214   Вызывает try_call( [&] { head_page.store(make_copy(allocator, srcp, index, end_in_first_page, g_index, construct_item), std::memory_order_relaxed); }).on_exception( [&] { head_counter.store(0, std::memory_order_relaxed); tail_counter.store(0, std::memory_order_relaxed); })
220   Объявляет — padded_page* cur_page = head_page.load(std::memory_order_relaxed);
222   Вызывает try_call( [&] { if (srcp != src.tail_page.load(std::memory_order_relaxed)) { for (srcp = srcp->next; srcp != src.tail_page.load(std::memory_order_relaxed); srcp=srcp->next ) { cur_page->next = make_copy( allocator, srcp, 0, items_per_page, g_index, construct_item ); cur_page = cur_page->next; } __TBB_ASSERT(srcp == src.tail_page.load(std::memory_order_relaxed), nullptr ); size_type last_index = modulo_power_of_two(tail_counter.load(std::memory_order_relaxed) / queue_rep_type::n_queue, items_per_page); if( last_index==0 ) last_index = items_per_page; cur_page->next = make_copy( allocator, srcp, 0, last_index, g_index, construct_item ); cur_page = cur_page->next; } tail_page.store(cur_page, std::memory_order_relaxed); }).on_exception( [&] { padded_page* invalid_page = reinterpret_cast<padded_page*>(std::uintptr_t(1)); tail_page.store(invalid_page, std::memory_order_relaxed); })
241 Иначе
242   Вызывает head_page.store(nullptr, std::memory_order_relaxed)
243   Вызывает tail_page.store(nullptr, std::memory_order_relaxed)
245 Возвращает *this
```

<a id="sym-1832041"></a>

## tbb::detail::d2::micro_queue::assign::__anon839282c50502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 214 · function

```
tbb::detail::d2::micro_queue::assign::__anon839282c50502
```

Лямбда AST · строки 214–216

```
214 Захват лямбды — [&]
215 Вызывает head_page.store(make_copy(allocator, srcp, index, end_in_first_page, g_index, construct_item), std::memory_order_relaxed)
```

<a id="sym-1832042"></a>

## tbb::detail::d2::micro_queue::assign::__anon839282c50602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 216 · function

```
tbb::detail::d2::micro_queue::assign::__anon839282c50602
```

Лямбда AST · строки 216–219

```
216 Захват лямбды — [&]
217 Вызывает head_counter.store(0, std::memory_order_relaxed)
218 Вызывает tail_counter.store(0, std::memory_order_relaxed)
```

<a id="sym-1832043"></a>

## tbb::detail::d2::micro_queue::assign::__anon839282c50702

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 222 · function

```
tbb::detail::d2::micro_queue::assign::__anon839282c50702
```

Лямбда AST · строки 222–237

```
222 Захват лямбды — [&]
223 Если (srcp != src.tail_page.load(std::memory_order_relaxed))
224   Цикл — for (srcp = srcp->next; srcp != src.tail_page.load(std::memory_order_relaxed); srcp=srcp->next )
225     Записывает в cur_page->next значение make_copy( allocator, srcp, 0, items_per_page, g_index, construct_item )
226     Записывает в cur_page значение cur_page->next
229   Вызывает __TBB_ASSERT(srcp == src.tail_page.load(std::memory_order_relaxed), nullptr )
230   Объявляет — size_type last_index = modulo_power_of_two(tail_counter.load(std::memory_order_relaxed) / queue_rep_type::n_queue, items_per_page);
231   Если ( last_index==0 )
231     Записывает в last_index значение items_per_page
233   Записывает в cur_page->next значение make_copy( allocator, srcp, 0, last_index, g_index, construct_item )
234   Записывает в cur_page значение cur_page->next
236 Вызывает tail_page.store(cur_page, std::memory_order_relaxed)
```

<a id="sym-1832044"></a>

## tbb::detail::d2::micro_queue::assign::__anon839282c50802

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 237 · function

```
tbb::detail::d2::micro_queue::assign::__anon839282c50802
```

Лямбда AST · строки 237–240

```
237 Захват лямбды — [&]
238 Объявляет — padded_page* invalid_page = reinterpret_cast<padded_page*>(std::uintptr_t(1));
239 Вызывает tail_page.store(invalid_page, std::memory_order_relaxed)
```

<a id="sym-1832045"></a>

## tbb::detail::d2::micro_queue::make_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 248 · function

```
padded_page * tbb::detail::d2::micro_queue::make_copy(queue_allocator_type & allocator,const padded_page * src_page,size_type begin_in_page,size_type end_in_page,ticket_type & g_index,item_constructor_type construct_item)
```

AST · строки 248–261

```
251 Объявляет — page_allocator_type page_allocator(allocator);
252 Объявляет — padded_page* new_page = page_allocator_traits::allocate(page_allocator, 1);
253 Записывает в new_page->next значение nullptr
254 Вызывает new_page->mask.store(src_page->mask.load(std::memory_order_relaxed), std::memory_order_relaxed)
255 Цикл — for (; begin_in_page!=end_in_page; ++begin_in_page, ++g_index)
256   Если (new_page->mask.load(std::memory_order_relaxed) & uintptr_t(1) << begin_in_page)
257     Вызывает copy_item(*new_page, begin_in_page, *src_page, begin_in_page, construct_item)
260 Возвращает new_page
```

<a id="sym-1832046"></a>

## tbb::detail::d2::micro_queue::invalidate_page

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 263 · function

```
void tbb::detail::d2::micro_queue::invalidate_page(ticket_type k)
```

AST · строки 263–277

```
265 Объявляет — padded_page* invalid_page = reinterpret_cast<padded_page*>(std::uintptr_t(1));
267 Объявляет — spin_mutex::scoped_lock lock( page_mutex );
268 Вызывает tail_counter.store(k + queue_rep_type::n_queue + 1, std::memory_order_relaxed)
269 Объявляет — padded_page* q = tail_page.load(std::memory_order_relaxed);
270 Если (is_valid_page(q))
271   Записывает в q->next значение invalid_page
272 Иначе
273   Вызывает head_page.store(invalid_page, std::memory_order_relaxed)
275 Вызывает tail_page.store(invalid_page, std::memory_order_relaxed)
```

<a id="sym-1832047"></a>

## tbb::detail::d2::micro_queue::get_head_page

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 279 · function

```
padded_page * tbb::detail::d2::micro_queue::get_head_page()
```

Возвращает результат head_page.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает head_page.load(std::memory_order_relaxed)
```

<a id="sym-1832048"></a>

## tbb::detail::d2::micro_queue::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 283 · function

```
void tbb::detail::d2::micro_queue::clear(queue_allocator_type & allocator,padded_page * new_head=nullptr,padded_page * new_tail=nullptr)
```

AST с фрагментами · строки 283–306

```
284 Объявляет — padded_page* curr_page = get_head_page();
285 Объявляет — size_type index = (head_counter.load(std::memory_order_relaxed) / queue_rep_type::n_queue) % items_per_page;
286 Объявляет — page_allocator_type page_allocator(allocator);
288 Цикл с условием — while (curr_page && is_valid_page(curr_page))
289   Цикл с условием — while (index != items_per_page)
290     Если (curr_page->mask.load(std::memory_order_relaxed) & (std::uintptr_t(1) << index))
291       Вызывает page_allocator_traits::destroy(page_allocator, &curr_page->operator[](index))
293     Операция — ++index
296   Записывает в index значение 0
297   Объявляет — padded_page* next_page = curr_page->next;
298   Вызывает page_allocator_traits::destroy(page_allocator, curr_page)
299   Вызывает page_allocator_traits::deallocate(page_allocator, curr_page, 1)
300   Записывает в curr_page значение next_page
302 Вызывает head_counter.store(0, std::memory_order_relaxed)
303 Вызывает tail_counter.store(0, std::memory_order_relaxed)
304 Вызывает head_page.store(new_head, std::memory_order_relaxed)
305 Вызывает tail_page.store(new_tail, std::memory_order_relaxed)
```

<a id="sym-1832049"></a>

## tbb::detail::d2::micro_queue::clear_and_invalidate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 308 · function

```
void tbb::detail::d2::micro_queue::clear_and_invalidate(queue_allocator_type & allocator)
```

AST · строки 308–311

```
309 Объявляет — padded_page* invalid_page = reinterpret_cast<padded_page*>(std::uintptr_t(1));
310 Вызывает clear(allocator, invalid_page, invalid_page)
```

<a id="sym-1832050"></a>

## tbb::detail::d2::micro_queue::destroyer::destroyer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 321 · function

```
tbb::detail::d2::micro_queue::destroyer::destroyer(reference value)
```

AST · строки 321–321

```
321 Инициализирует — : my_value(value)
321 Пустое тело функции.
```

<a id="sym-1832051"></a>

## tbb::detail::d2::micro_queue::destroyer::destroyer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 322 · prototype

```
tbb::detail::d2::micro_queue::destroyer::destroyer(const destroyer &)
```

Явное объявление · строки 322–322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832052"></a>

## tbb::detail::d2::micro_queue::destroyer::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 323 · prototype

```
destroyer & tbb::detail::d2::micro_queue::destroyer::operator =(const destroyer &)
```

Явное объявление · строки 323–323

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1832053"></a>

## tbb::detail::d2::micro_queue::destroyer::~destroyer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 324 · function

```
tbb::detail::d2::micro_queue::destroyer::~destroyer()
```

AST · строки 324–324

```
324 Вызывает my_value.~T()
```

<a id="sym-1832054"></a>

## tbb::detail::d2::micro_queue::copy_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 327 · function

```
void tbb::detail::d2::micro_queue::copy_item(padded_page & dst,size_type dindex,const padded_page & src,size_type sindex,item_constructor_type construct_item)
```

AST · строки 327–332

```
330 Объявляет — auto& src_item = src[sindex];
331 Вызывает construct_item( &dst[dindex], static_cast<const void*>(&src_item) )
```

<a id="sym-1832055"></a>

## tbb::detail::d2::micro_queue::assign_and_destroy_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 334 · function

```
void tbb::detail::d2::micro_queue::assign_and_destroy_item(void * dst,padded_page & src,size_type index)
```

AST · строки 334–338

```
335 Объявляет — auto& from = src[index];
336 Объявляет — destroyer d(from);
337 Записывает в *static_cast<T*>(dst) значение std::move(from)
```

<a id="sym-1832056"></a>

## tbb::detail::d2::micro_queue::spin_wait_until_my_turn

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 340 · function

```
void tbb::detail::d2::micro_queue::spin_wait_until_my_turn(std::atomic<ticket_type> & counter,ticket_type k,queue_rep_type & rb) const
```

AST · строки 340–349

```
341 Цикл — for (atomic_backoff b{};; b.pause())
342   Объявляет — ticket_type c = counter.load(std::memory_order_acquire);
343   Если (c == k)
343     Завершает вызов без значения
344   Иначе
344     Если (c & 1)
345       Операция — ++rb.n_invalid_entries
346       Вызывает throw_exception( exception_id::bad_last_alloc)
```

<a id="sym-1832057"></a>

## tbb::detail::d2::micro_queue_pop_finalizer::micro_queue_pop_finalizer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 371 · function

```
tbb::detail::d2::micro_queue_pop_finalizer::micro_queue_pop_finalizer(Container & queue,Allocator & alloc,ticket_type k,padded_page * p)
```

AST · строки 371–373

```
371 Инициализирует — : my_ticket_type(k), my_queue(queue), my_page(p), allocator(alloc)
373 Пустое тело функции.
```

<a id="sym-1832058"></a>

## tbb::detail::d2::micro_queue_pop_finalizer::micro_queue_pop_finalizer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 375 · prototype

```
tbb::detail::d2::micro_queue_pop_finalizer::micro_queue_pop_finalizer(const micro_queue_pop_finalizer &)
```

Явное объявление · строки 375–375

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832059"></a>

## tbb::detail::d2::micro_queue_pop_finalizer::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 376 · prototype

```
micro_queue_pop_finalizer & tbb::detail::d2::micro_queue_pop_finalizer::operator =(const micro_queue_pop_finalizer &)
```

Явное объявление · строки 376–376

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1832060"></a>

## tbb::detail::d2::micro_queue_pop_finalizer::~micro_queue_pop_finalizer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 378 · function

```
tbb::detail::d2::micro_queue_pop_finalizer::~micro_queue_pop_finalizer()
```

AST · строки 378–393

```
379 Объявляет — padded_page* p = my_page;
380 Если ( is_valid_page(p) )
381   Объявляет — spin_mutex::scoped_lock lock( my_queue.page_mutex );
382   Объявляет — padded_page* q = p->next;
383   Вызывает my_queue.head_page.store(q, std::memory_order_relaxed)
384   Если ( !is_valid_page(q) )
385     Вызывает my_queue.tail_page.store(nullptr, std::memory_order_relaxed)
388 Вызывает my_queue.head_counter.store(my_ticket_type, std::memory_order_release)
389 Если ( is_valid_page(p) )
390   Вызывает allocator_traits_type::destroy(allocator, static_cast<padded_page*>(p))
391   Вызывает allocator_traits_type::deallocate(allocator, static_cast<padded_page*>(p), 1)
```

<a id="sym-1832061"></a>

## tbb::detail::d2::concurrent_queue_rep::concurrent_queue_rep

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 429 · function

```
tbb::detail::d2::concurrent_queue_rep::concurrent_queue_rep()
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-1832062"></a>

## tbb::detail::d2::concurrent_queue_rep::concurrent_queue_rep

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 431 · prototype

```
tbb::detail::d2::concurrent_queue_rep::concurrent_queue_rep(const concurrent_queue_rep &)
```

Явное объявление · строки 431–431

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832063"></a>

## tbb::detail::d2::concurrent_queue_rep::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 432 · prototype

```
concurrent_queue_rep & tbb::detail::d2::concurrent_queue_rep::operator =(const concurrent_queue_rep &)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1832064"></a>

## tbb::detail::d2::concurrent_queue_rep::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 434 · function

```
void tbb::detail::d2::concurrent_queue_rep::clear(queue_allocator_type & alloc)
```

AST · строки 434–441

```
435 Цикл — for (size_type index = 0; index < n_queue; ++index)
436   Вызывает array[index].clear(alloc)
438 Вызывает head_counter.store(0, std::memory_order_relaxed)
439 Вызывает tail_counter.store(0, std::memory_order_relaxed)
440 Вызывает n_invalid_entries.store(0, std::memory_order_relaxed)
```

<a id="sym-1832065"></a>

## tbb::detail::d2::concurrent_queue_rep::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 443 · function

```
void tbb::detail::d2::concurrent_queue_rep::assign(const concurrent_queue_rep & src,queue_allocator_type & alloc,item_constructor_type construct_item)
```

AST · строки 443–466

```
444 Вызывает head_counter.store(src.head_counter.load(std::memory_order_relaxed), std::memory_order_relaxed)
445 Вызывает tail_counter.store(src.tail_counter.load(std::memory_order_relaxed), std::memory_order_relaxed)
446 Вызывает n_invalid_entries.store(src.n_invalid_entries.load(std::memory_order_relaxed), std::memory_order_relaxed)
449 Объявляет — size_type queue_idx = 0;
450 Вызывает try_call( [&] { for (; queue_idx < n_queue; ++queue_idx) { array[queue_idx].assign(src.array[queue_idx], alloc, construct_item); } }).on_exception( [&] { for (size_type i = 0; i < queue_idx + 1; ++i) { array[i].clear_and_invalidate(alloc); } head_counter.store(0, std::memory_order_relaxed); tail_counter.store(0, std::memory_order_relaxed); n_invalid_entries.store(0, std::memory_order_relaxed); })
463 Вызывает __TBB_ASSERT(head_counter.load(std::memory_order_relaxed) == src.head_counter.load(std::memory_order_relaxed) && tail_counter.load(std::memory_order_relaxed) == src.tail_counter.load(std::memory_order_relaxed), "the source concurrent queue should not be concurrently modified." )
```

<a id="sym-1832066"></a>

## tbb::detail::d2::concurrent_queue_rep::assign::__anon839282c50902

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 450 · function

```
tbb::detail::d2::concurrent_queue_rep::assign::__anon839282c50902
```

Лямбда AST · строки 450–454

```
450 Захват лямбды — [&]
451 Цикл — for (; queue_idx < n_queue; ++queue_idx)
452   Вызывает array[queue_idx].assign(src.array[queue_idx], alloc, construct_item)
```

<a id="sym-1832067"></a>

## tbb::detail::d2::concurrent_queue_rep::assign::__anon839282c50a02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 454 · function

```
tbb::detail::d2::concurrent_queue_rep::assign::__anon839282c50a02
```

Лямбда AST · строки 454–461

```
454 Захват лямбды — [&]
455 Цикл — for (size_type i = 0; i < queue_idx + 1; ++i)
456   Вызывает array[i].clear_and_invalidate(alloc)
458 Вызывает head_counter.store(0, std::memory_order_relaxed)
459 Вызывает tail_counter.store(0, std::memory_order_relaxed)
460 Вызывает n_invalid_entries.store(0, std::memory_order_relaxed)
```

<a id="sym-1832068"></a>

## tbb::detail::d2::concurrent_queue_rep::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 468 · function

```
bool tbb::detail::d2::concurrent_queue_rep::empty() const
```

AST · строки 468–474

```
469 Объявляет — ticket_type tc = tail_counter.load(std::memory_order_acquire);
470 Объявляет — ticket_type hc = head_counter.load(std::memory_order_relaxed);
472 Возвращает tc == tail_counter.load(std::memory_order_relaxed) && std::ptrdiff_t(tc - hc - n_invalid_entries.load(std::memory_order_relaxed)) <= 0
```

<a id="sym-1832069"></a>

## tbb::detail::d2::concurrent_queue_rep::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 476 · function

```
std::ptrdiff_t tbb::detail::d2::concurrent_queue_rep::size() const
```

AST · строки 476–483

```
477 Вызывает __TBB_ASSERT(sizeof(std::ptrdiff_t) <= sizeof(size_type), nullptr)
478 Объявляет — std::ptrdiff_t hc = head_counter.load(std::memory_order_acquire);
479 Объявляет — std::ptrdiff_t tc = tail_counter.load(std::memory_order_relaxed);
480 Объявляет — std::ptrdiff_t nie = n_invalid_entries.load(std::memory_order_relaxed);
482 Возвращает tc - hc - nie
```

<a id="sym-1832070"></a>

## tbb::detail::d2::concurrent_queue_rep::index

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 488 · function

```
size_type tbb::detail::d2::concurrent_queue_rep::index(ticket_type k)
```

AST · строки 488–490

```
489 Возвращает k * phi % n_queue
```

<a id="sym-1832071"></a>

## tbb::detail::d2::concurrent_queue_rep::choose

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 492 · function

```
micro_queue_type & tbb::detail::d2::concurrent_queue_rep::choose(ticket_type k)
```

Границы Ctags · строки 492–495

```
494 Возвращает array[index(k)]
```

<a id="sym-1832072"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::concurrent_queue_iterator_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 513 · prototype

```
tbb::detail::d2::concurrent_queue_iterator_base::concurrent_queue_iterator_base()
```

Явное объявление · строки 513–513

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832073"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::concurrent_queue_iterator_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 515 · function

```
tbb::detail::d2::concurrent_queue_iterator_base::concurrent_queue_iterator_base(const concurrent_queue_iterator_base & other)
```

Передаёт управление assign с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 515–517

```
516 Вызывает assign(other)
```

<a id="sym-1832074"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::concurrent_queue_iterator_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 519 · function

```
tbb::detail::d2::concurrent_queue_iterator_base::concurrent_queue_iterator_base(queue_rep_type * queue_rep)
```

AST · строки 519–528

```
520 Инициализирует — : my_queue_rep(queue_rep), my_head_counter(my_queue_rep->head_counter.load(std::memory_order_relaxed))
523 Цикл — for (std::size_t i = 0; i < queue_rep_type::n_queue; ++i)
524   Записывает в my_array[i] значение my_queue_rep->array[i].get_head_page()
527 Если (!get_item(my_item, my_head_counter))
527   Вызывает advance()
```

<a id="sym-1832075"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 530 · function

```
void tbb::detail::d2::concurrent_queue_iterator_base::assign(const concurrent_queue_iterator_base & other)
```

AST · строки 530–541

```
531 Записывает в my_item значение other.my_item
532 Записывает в my_queue_rep значение other.my_queue_rep
534 Если (my_queue_rep != nullptr)
535   Записывает в my_head_counter значение other.my_head_counter
537   Цикл — for (std::size_t i = 0; i < queue_rep_type::n_queue; ++i)
538     Записывает в my_array[i] значение other.my_array[i]
```

<a id="sym-1832076"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::advance

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 543 · function

```
void tbb::detail::d2::concurrent_queue_iterator_base::advance()
```

AST · строки 543–559

```
544 Вызывает __TBB_ASSERT(my_item, "Attempt to increment iterator past end of the queue")
545 Объявляет — std::size_t k = my_head_counter;
546 Ветка препроцессора — #if TBB_USE_ASSERT
547   Объявляет — Value* tmp;
548   Вызывает get_item(tmp, k)
549   Вызывает __TBB_ASSERT(my_item == tmp, nullptr)
551 Объявляет — std::size_t i = modulo_power_of_two(k / queue_rep_type::n_queue, my_queue_rep->items_per_page);
552 Если (i == my_queue_rep->items_per_page - 1)
553   Объявляет — padded_page*& root = my_array[queue_rep_type::index(k)];
554   Записывает в root значение root->next
557 Записывает в my_head_counter значение ++k
558 Если (!get_item(my_item, k))
558   Вызывает advance()
```

<a id="sym-1832077"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 561 · function

```
concurrent_queue_iterator_base & tbb::detail::d2::concurrent_queue_iterator_base::operator =(const concurrent_queue_iterator_base & other)
```

Границы Ctags · строки 561–564

```
562 Вызывает this->assign(other)
563 Возвращает *this
```

<a id="sym-1832078"></a>

## tbb::detail::d2::concurrent_queue_iterator_base::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 566 · function

```
bool tbb::detail::d2::concurrent_queue_iterator_base::get_item(Value * & item,std::size_t k)
```

AST · строки 566–577

```
567 Если (k == my_queue_rep->tail_counter.load(std::memory_order_relaxed))
568   Записывает в item значение nullptr
569   Возвращает true
570 Иначе
571   Объявляет — padded_page* p = my_array[queue_rep_type::index(k)];
572   Вызывает __TBB_ASSERT(p, nullptr)
573   Объявляет — std::size_t i = modulo_power_of_two(k / queue_rep_type::n_queue, my_queue_rep->items_per_page);
574   Записывает в item значение &(*p)[i]
575   Возвращает (p->mask & uintptr_t(1) << i) != 0
```

<a id="sym-1832079"></a>

## tbb::detail::d2::concurrent_queue_iterator_provider::get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 587 · function

```
Iterator tbb::detail::d2::concurrent_queue_iterator_provider::get(const Container & container)
```

Возвращает результат Iterator с аргументами container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–589

```
588 Возвращает Iterator(container)
```

<a id="sym-1832080"></a>

## tbb::detail::d2::concurrent_queue_iterator::concurrent_queue_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 602 · prototype

```
tbb::detail::d2::concurrent_queue_iterator::concurrent_queue_iterator()
```

Явное объявление · строки 602–602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832081"></a>

## tbb::detail::d2::concurrent_queue_iterator::concurrent_queue_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 606 · function

```
tbb::detail::d2::concurrent_queue_iterator::concurrent_queue_iterator(const concurrent_queue_iterator<Container,typename Container::value_type,Allocator> & other)
```

AST · строки 606–607

```
607 Инициализирует — : base_type(other)
607 Пустое тело функции.
```

<a id="sym-1832082"></a>

## tbb::detail::d2::concurrent_queue_iterator::concurrent_queue_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 610 · function

```
tbb::detail::d2::concurrent_queue_iterator::concurrent_queue_iterator(const Container & container)
```

AST · строки 610–611

```
611 Инициализирует — : base_type(container.my_queue_representation)
611 Пустое тело функции.
```

<a id="sym-1832083"></a>

## tbb::detail::d2::concurrent_queue_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 613 · function

```
concurrent_queue_iterator & tbb::detail::d2::concurrent_queue_iterator::operator =(const concurrent_queue_iterator<Container,typename Container::value_type,Allocator> & other)
```

Границы Ctags · строки 613–616

```
614 Вызывает this->assign(other)
615 Возвращает *this
```

<a id="sym-1832084"></a>

## tbb::detail::d2::concurrent_queue_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 618 · function

```
reference tbb::detail::d2::concurrent_queue_iterator::operator *() const
```

AST · строки 618–620

```
619 Возвращает *static_cast<pointer>(this->my_item)
```

<a id="sym-1832085"></a>

## tbb::detail::d2::concurrent_queue_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 622 · function

```
pointer tbb::detail::d2::concurrent_queue_iterator::operator ->() const
```

AST с фрагментами · строки 622–622

```
622 Возвращает &operator*()
```

<a id="sym-1832086"></a>

## tbb::detail::d2::concurrent_queue_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 624 · function

```
concurrent_queue_iterator & tbb::detail::d2::concurrent_queue_iterator::operator ++()
```

Границы Ctags · строки 624–627

```
625 Вызывает this->advance()
626 Возвращает *this
```

<a id="sym-1832087"></a>

## tbb::detail::d2::concurrent_queue_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 629 · function

```
concurrent_queue_iterator tbb::detail::d2::concurrent_queue_iterator::operator ++(int)
```

AST · строки 629–633

```
630 Объявляет — concurrent_queue_iterator tmp = *this;
631 Операция — ++*this
632 Возвращает tmp
```

<a id="sym-1832088"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 635 · function

```
bool tbb::detail::d2::operator ==(const concurrent_queue_iterator & lhs,const concurrent_queue_iterator & rhs)
```

Результат определяет оператор == для левого операнда lhs.my_item и правого операнда rhs.my_item.

AST · строки 635–637

```
636 Возвращает lhs.my_item == rhs.my_item
```

<a id="sym-1832089"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_queue_base.h, строка 639 · function

```
bool tbb::detail::d2::operator !=(const concurrent_queue_iterator & lhs,const concurrent_queue_iterator & rhs)
```

Результат определяет оператор != для левого операнда lhs.my_item и правого операнда rhs.my_item.

AST · строки 639–641

```
640 Возвращает lhs.my_item != rhs.my_item
```

<a id="sym-1832090"></a>

## tbb::detail::d2::skip_list_node::skip_list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 79 · function

```
tbb::detail::d2::skip_list_node::skip_list_node(size_type levels)
```

AST · строки 79–81

```
80 Инициализирует — : my_height(levels), my_index_number(0)
81 Пустое тело функции.
```

<a id="sym-1832091"></a>

## tbb::detail::d2::skip_list_node::~skip_list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 84 · function

```
tbb::detail::d2::skip_list_node::~skip_list_node()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1832092"></a>

## tbb::detail::d2::skip_list_node::skip_list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 86 · prototype

```
tbb::detail::d2::skip_list_node::skip_list_node(const skip_list_node &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832093"></a>

## tbb::detail::d2::skip_list_node::skip_list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 87 · prototype

```
tbb::detail::d2::skip_list_node::skip_list_node(skip_list_node &&)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832094"></a>

## tbb::detail::d2::skip_list_node::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 88 · prototype

```
skip_list_node & tbb::detail::d2::skip_list_node::operator =(const skip_list_node &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1832095"></a>

## tbb::detail::d2::skip_list_node::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 89 · prototype

```
skip_list_node & tbb::detail::d2::skip_list_node::operator =(skip_list_node &&)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1832096"></a>

## tbb::detail::d2::skip_list_node::create

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 91 · function

```
skip_list_node * tbb::detail::d2::skip_list_node::create(container_allocator_type & alloc,size_type height)
```

AST · строки 91–105

```
92 Объявляет — size_type sz = calc_node_size(height);
93 Операция — static_assert(std::is_same<typename allocator_traits::value_type, std::uint8_t>::value, "skip_list_node assumes that passed in allocator operates on bytes");
94 Объявляет — auto* node = reinterpret_cast<skip_list_node*>(allocator_traits::allocate(alloc, sz));
97 Вызывает allocator_traits::construct(alloc, node, height)
100 Цикл — for (size_type l = 0; l < height; ++l)
101   Вызывает allocator_traits::construct(alloc, &node->get_atomic_next(l), nullptr)
104 Возвращает node
```

<a id="sym-1832097"></a>

## tbb::detail::d2::skip_list_node::destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 107 · function

```
void tbb::detail::d2::skip_list_node::destroy(container_allocator_type & alloc,skip_list_node * node)
```

AST · строки 107–118

```
109 Цикл — for (size_type l = 0; l < node->height(); ++l)
110   Вызывает allocator_traits::destroy(alloc, &node->atomic_next(l))
112 Объявляет — size_type sz = calc_node_size(node->height());
114 Вызывает allocator_traits::destroy(alloc, node)
117 Вызывает allocator_traits::deallocate(alloc, reinterpret_cast<std::uint8_t*>(node), sz)
```

<a id="sym-1832098"></a>

## tbb::detail::d2::skip_list_node::storage

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 121 · function

```
pointer tbb::detail::d2::skip_list_node::storage()
```

Применяет унарный оператор & к my_value и возвращает результат.

AST · строки 121–123

```
122 Возвращает &my_value
```

<a id="sym-1832099"></a>

## tbb::detail::d2::skip_list_node::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 125 · function

```
reference tbb::detail::d2::skip_list_node::value()
```

AST · строки 125–127

```
126 Возвращает *storage()
```

<a id="sym-1832100"></a>

## tbb::detail::d2::skip_list_node::next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 129 · function

```
node_ptr tbb::detail::d2::skip_list_node::next(size_type level) const
```

AST · строки 129–133

```
130 Объявляет — node_ptr res = get_atomic_next(level).load(std::memory_order_acquire);
131 Вызывает __TBB_ASSERT(res == nullptr || res->height() > level, "Broken internal structure")
132 Возвращает res
```

<a id="sym-1832101"></a>

## tbb::detail::d2::skip_list_node::atomic_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 135 · function

```
atomic_node_ptr & tbb::detail::d2::skip_list_node::atomic_next(size_type level)
```

Границы Ctags · строки 135–142

```
136 Объявляет — atomic_node_ptr& res = get_atomic_next(level);
137 Ветка препроцессора — #if TBB_USE_DEBUG
138   Объявляет — node_ptr node = res.load(std::memory_order_acquire);
139   Вызывает __TBB_ASSERT(node == nullptr || node->height() > level, "Broken internal structure")
141 Возвращает res
```

<a id="sym-1832102"></a>

## tbb::detail::d2::skip_list_node::set_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 144 · function

```
void tbb::detail::d2::skip_list_node::set_next(size_type level,node_ptr n)
```

AST · строки 144–147

```
145 Вызывает __TBB_ASSERT(n == nullptr || n->height() > level, "Broken internal structure")
146 Вызывает get_atomic_next(level).store(n, std::memory_order_relaxed)
```

<a id="sym-1832103"></a>

## tbb::detail::d2::skip_list_node::height

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 149 · function

```
size_type tbb::detail::d2::skip_list_node::height() const
```

AST · строки 149–151

```
150 Возвращает my_height
```

<a id="sym-1832104"></a>

## tbb::detail::d2::skip_list_node::set_index_number

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 153 · function

```
void tbb::detail::d2::skip_list_node::set_index_number(size_type index_num)
```

Выполняет присваивание my_index_number из index_num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–155

```
154 Записывает в my_index_number значение index_num
```

<a id="sym-1832105"></a>

## tbb::detail::d2::skip_list_node::index_number

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 157 · function

```
size_type tbb::detail::d2::skip_list_node::index_number() const
```

AST · строки 157–159

```
158 Возвращает my_index_number
```

<a id="sym-1832106"></a>

## tbb::detail::d2::skip_list_node::calc_node_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 162 · function

```
size_type tbb::detail::d2::skip_list_node::calc_node_size(size_type height)
```

AST · строки 162–165

```
163 Операция — static_assert(alignof(skip_list_node) >= alignof(atomic_node_ptr), "Incorrect alignment");
164 Возвращает sizeof(skip_list_node) + height * sizeof(atomic_node_ptr)
```

<a id="sym-1832107"></a>

## tbb::detail::d2::skip_list_node::get_atomic_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 167 · function

```
atomic_node_ptr & tbb::detail::d2::skip_list_node::get_atomic_next(size_type level)
```

Границы Ctags · строки 167–170

```
168 Объявляет — atomic_node_ptr* arr = reinterpret_cast<atomic_node_ptr*>(this + 1);
169 Возвращает arr[level]
```

<a id="sym-1832108"></a>

## tbb::detail::d2::skip_list_node::get_atomic_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 172 · function

```
const atomic_node_ptr & tbb::detail::d2::skip_list_node::get_atomic_next(size_type level) const
```

Границы Ctags · строки 172–175

```
173 Объявляет — const atomic_node_ptr* arr = reinterpret_cast<const atomic_node_ptr*>(this + 1);
174 Возвращает arr[level]
```

<a id="sym-1832109"></a>

## tbb::detail::d2::skip_list_iterator::skip_list_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 196 · function

```
tbb::detail::d2::skip_list_iterator::skip_list_iterator()
```

AST · строки 196–196

```
196 Инициализирует — : skip_list_iterator(nullptr)
196 Пустое тело функции.
```

<a id="sym-1832110"></a>

## tbb::detail::d2::skip_list_iterator::skip_list_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 198 · function

```
tbb::detail::d2::skip_list_iterator::skip_list_iterator(const skip_list_iterator<node_type,typename node_type::value_type> & other)
```

AST · строки 198–199

```
199 Инициализирует — : my_node_ptr(other.my_node_ptr)
199 Пустое тело функции.
```

<a id="sym-1832111"></a>

## tbb::detail::d2::skip_list_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 201 · function

```
skip_list_iterator & tbb::detail::d2::skip_list_iterator::operator =(const skip_list_iterator<node_type,typename node_type::value_type> & other)
```

Границы Ctags · строки 201–204

```
202 Записывает в my_node_ptr значение other.my_node_ptr
203 Возвращает *this
```

<a id="sym-1832112"></a>

## tbb::detail::d2::skip_list_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 206 · function

```
reference tbb::detail::d2::skip_list_iterator::operator *() const
```

Возвращает результат my_node_ptr->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает my_node_ptr->value()
```

<a id="sym-1832113"></a>

## tbb::detail::d2::skip_list_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 207 · function

```
pointer tbb::detail::d2::skip_list_iterator::operator ->() const
```

Возвращает результат my_node_ptr->storage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает my_node_ptr->storage()
```

<a id="sym-1832114"></a>

## tbb::detail::d2::skip_list_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 209 · function

```
skip_list_iterator & tbb::detail::d2::skip_list_iterator::operator ++()
```

Границы Ctags · строки 209–213

```
210 Вызывает __TBB_ASSERT(my_node_ptr != nullptr, nullptr)
211 Записывает в my_node_ptr значение my_node_ptr->next(0)
212 Возвращает *this
```

<a id="sym-1832115"></a>

## tbb::detail::d2::skip_list_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 215 · function

```
skip_list_iterator tbb::detail::d2::skip_list_iterator::operator ++(int)
```

AST · строки 215–219

```
216 Объявляет — skip_list_iterator tmp = *this;
217 Операция — ++*this
218 Возвращает tmp
```

<a id="sym-1832116"></a>

## tbb::detail::d2::skip_list_iterator::skip_list_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 222 · function

```
tbb::detail::d2::skip_list_iterator::skip_list_iterator(node_type * n)
```

AST · строки 222–222

```
222 Инициализирует — : my_node_ptr(n)
222 Пустое тело функции.
```

<a id="sym-1832117"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 235 · function

```
bool tbb::detail::d2::operator ==(const skip_list_iterator & lhs,const skip_list_iterator & rhs)
```

Результат определяет оператор == для левого операнда lhs.my_node_ptr и правого операнда rhs.my_node_ptr.

AST · строки 235–237

```
236 Возвращает lhs.my_node_ptr == rhs.my_node_ptr
```

<a id="sym-1832118"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 239 · function

```
bool tbb::detail::d2::operator !=(const skip_list_iterator & lhs,const skip_list_iterator & rhs)
```

Результат определяет оператор != для левого операнда lhs.my_node_ptr и правого операнда rhs.my_node_ptr.

AST · строки 239–241

```
240 Возвращает lhs.my_node_ptr != rhs.my_node_ptr
```

<a id="sym-1832119"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 289 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list()
```

AST · строки 289–289

```
289 Инициализирует — : my_head_ptr(nullptr), my_size(0), my_max_height(0)
289 Пустое тело функции.
```

<a id="sym-1832120"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 291 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(const key_compare & comp,const allocator_type & alloc=allocator_type ())
```

AST · строки 291–292

```
292 Инициализирует — : my_node_allocator(alloc), my_compare(comp), my_head_ptr(nullptr), my_size(0), my_max_height(0)
292 Пустое тело функции.
```

<a id="sym-1832121"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 294 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(const allocator_type & alloc)
```

AST · строки 294–295

```
295 Инициализирует — : concurrent_skip_list(key_compare(), alloc)
295 Пустое тело функции.
```

<a id="sym-1832122"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 298 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(InputIterator first,InputIterator last,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 298–303

```
300 Инициализирует — : concurrent_skip_list(comp, alloc)
302 Вызывает internal_copy(first, last)
```

<a id="sym-1832123"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 306 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(InputIterator first,InputIterator last,const allocator_type & alloc)
```

AST · строки 306–307

```
307 Инициализирует — : concurrent_skip_list(first, last, key_compare(), alloc)
307 Пустое тело функции.
```

<a id="sym-1832124"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 309 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(std::initializer_list<value_type> init,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 309–311

```
311 Инициализирует — : concurrent_skip_list(init.begin(), init.end(), comp, alloc)
311 Пустое тело функции.
```

<a id="sym-1832125"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 313 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(std::initializer_list<value_type> init,const allocator_type & alloc)
```

AST · строки 313–314

```
314 Инициализирует — : concurrent_skip_list(init, key_compare(), alloc)
314 Пустое тело функции.
```

<a id="sym-1832126"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 316 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(const concurrent_skip_list & other)
```

AST · строки 316–323

```
317 Инициализирует — : my_node_allocator(node_allocator_traits::select_on_container_copy_construction(other.get_allocator())), my_compare(other.my_compare), my_rng(other.my_rng), my_head_ptr(nullptr), my_size(0), my_max_height(0)
321 Вызывает internal_copy(other)
322 Вызывает __TBB_ASSERT(my_size == other.my_size, "Wrong size of copy-constructed container")
```

<a id="sym-1832127"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 325 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(const concurrent_skip_list & other,const allocator_type & alloc)
```

AST · строки 325–331

```
326 Инициализирует — : my_node_allocator(alloc), my_compare(other.my_compare), my_rng(other.my_rng), my_head_ptr(nullptr), my_size(0), my_max_height(0)
329 Вызывает internal_copy(other)
330 Вызывает __TBB_ASSERT(my_size == other.my_size, "Wrong size of copy-constructed container")
```

<a id="sym-1832128"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 333 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(concurrent_skip_list && other)
```

AST · строки 333–338

```
334 Инициализирует — : my_node_allocator(std::move(other.my_node_allocator)), my_compare(other.my_compare), my_rng(std::move(other.my_rng)), my_head_ptr(nullptr)
337 Вызывает internal_move(std::move(other))
```

<a id="sym-1832129"></a>

## tbb::detail::d2::concurrent_skip_list::concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 340 · function

```
tbb::detail::d2::concurrent_skip_list::concurrent_skip_list(concurrent_skip_list && other,const allocator_type & alloc)
```

AST · строки 340–346

```
341 Инициализирует — : my_node_allocator(alloc), my_compare(other.my_compare), my_rng(std::move(other.my_rng)), my_head_ptr(nullptr)
344 Операция — using is_always_equal = typename allocator_traits_type::is_always_equal;
345 Вызывает internal_move_construct_with_allocator(std::move(other), is_always_equal())
```

<a id="sym-1832130"></a>

## tbb::detail::d2::concurrent_skip_list::~concurrent_skip_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 348 · function

```
tbb::detail::d2::concurrent_skip_list::~concurrent_skip_list()
```

AST · строки 348–351

```
349 Вызывает clear()
350 Вызывает delete_head()
```

<a id="sym-1832131"></a>

## tbb::detail::d2::concurrent_skip_list::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 353 · function

```
concurrent_skip_list & tbb::detail::d2::concurrent_skip_list::operator =(const concurrent_skip_list & other)
```

Границы Ctags · строки 353–362

```
354 Если (this != &other)
355   Вызывает clear()
356   Вызывает copy_assign_allocators(my_node_allocator, other.my_node_allocator)
357   Записывает в my_compare значение other.my_compare
358   Записывает в my_rng значение other.my_rng
359   Вызывает internal_copy(other)
361 Возвращает *this
```

<a id="sym-1832132"></a>

## tbb::detail::d2::concurrent_skip_list::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 364 · function

```
concurrent_skip_list & tbb::detail::d2::concurrent_skip_list::operator =(concurrent_skip_list && other)
```

Границы Ctags · строки 364–378

```
365 Если (this != &other)
366   Вызывает clear()
367   Вызывает delete_head()
369   Записывает в my_compare значение std::move(other.my_compare)
370   Записывает в my_rng значение std::move(other.my_rng)
372   Вызывает move_assign_allocators(my_node_allocator, other.my_node_allocator)
373   Операция — using pocma_type = typename node_allocator_traits::propagate_on_container_move_assignment;
374   Операция — using is_always_equal = typename node_allocator_traits::is_always_equal;
375   Вызывает internal_move_assign(std::move(other), tbb::detail::disjunction<pocma_type, is_always_equal>())
377 Возвращает *this
```

<a id="sym-1832133"></a>

## tbb::detail::d2::concurrent_skip_list::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 380 · function

```
concurrent_skip_list & tbb::detail::d2::concurrent_skip_list::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 380–385

```
382 Вызывает clear()
383 Вызывает insert(il.begin(),il.end())
384 Возвращает *this
```

<a id="sym-1832134"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 387 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_skip_list::insert(const value_type & value)
```

Возвращает результат internal_insert с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–389

```
388 Возвращает internal_insert(value)
```

<a id="sym-1832135"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 391 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_skip_list::insert(value_type && value)
```

AST · строки 391–393

```
392 Возвращает internal_insert(std::move(value))
```

<a id="sym-1832136"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 395 · function

```
iterator tbb::detail::d2::concurrent_skip_list::insert(const_iterator,const_reference value)
```

AST · строки 395–398

```
397 Возвращает insert(value).first
```

<a id="sym-1832137"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 400 · function

```
iterator tbb::detail::d2::concurrent_skip_list::insert(const_iterator,value_type && value)
```

AST · строки 400–403

```
402 Возвращает insert(std::move(value)).first
```

<a id="sym-1832138"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 406 · function

```
void tbb::detail::d2::concurrent_skip_list::insert(InputIterator first,InputIterator last)
```

AST · строки 406–411

```
407 Цикл с условием — while (first != last)
408   Вызывает insert(*first)
409   Операция — ++first
```

<a id="sym-1832139"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 413 · function

```
void tbb::detail::d2::concurrent_skip_list::insert(std::initializer_list<value_type> init)
```

AST · строки 413–415

```
414 Вызывает insert(init.begin(), init.end())
```

<a id="sym-1832140"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 417 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_skip_list::insert(node_type && nh)
```

AST · строки 417–427

```
418 Если (!nh.empty())
419   Объявляет — auto insert_node = d1::node_handle_accessor::get_node_ptr(nh);
420   Объявляет — std::pair<iterator, bool> insert_result = internal_insert_node(insert_node);
421   Если (insert_result.second)
422     Вызывает d1::node_handle_accessor::deactivate(nh)
424   Возвращает insert_result
426 Возвращает std::pair<iterator, bool>(end(), false)
```

<a id="sym-1832141"></a>

## tbb::detail::d2::concurrent_skip_list::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 429 · function

```
iterator tbb::detail::d2::concurrent_skip_list::insert(const_iterator,node_type && nh)
```

AST · строки 429–432

```
431 Возвращает insert(std::move(nh)).first
```

<a id="sym-1832142"></a>

## tbb::detail::d2::concurrent_skip_list::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 435 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_skip_list::emplace(Args &&...args)
```

AST · строки 435–437

```
436 Возвращает internal_insert(std::forward<Args>(args)...)
```

<a id="sym-1832143"></a>

## tbb::detail::d2::concurrent_skip_list::emplace_hint

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 440 · function

```
iterator tbb::detail::d2::concurrent_skip_list::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 440–443

```
442 Возвращает emplace(std::forward<Args>(args)...).first
```

<a id="sym-1832144"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 445 · function

```
iterator tbb::detail::d2::concurrent_skip_list::unsafe_erase(iterator pos)
```

AST · строки 445–452

```
446 Объявляет — std::pair<node_ptr, node_ptr> extract_result = internal_extract(pos);
447 Если (extract_result.first)
448   Вызывает delete_value_node(extract_result.first)
449   Возвращает extract_result.second
451 Возвращает end()
```

<a id="sym-1832145"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 454 · function

```
iterator tbb::detail::d2::concurrent_skip_list::unsafe_erase(const_iterator pos)
```

AST · строки 454–456

```
455 Возвращает unsafe_erase(get_iterator(pos))
```

<a id="sym-1832146"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 458 · function

```
iterator tbb::detail::d2::concurrent_skip_list::unsafe_erase(const_iterator first,const_iterator last)
```

AST · строки 458–464

```
459 Цикл с условием — while (first != last)
461   Записывает в first значение unsafe_erase(first)
463 Возвращает get_iterator(first)
```

<a id="sym-1832147"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 466 · function

```
size_type tbb::detail::d2::concurrent_skip_list::unsafe_erase(const key_type & key)
```

Возвращает результат internal_erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–468

```
467 Возвращает internal_erase(key)
```

<a id="sym-1832148"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 474 · function

```
tbb::detail::d2::concurrent_skip_list::unsafe_erase(const K & key)
```

Возвращает результат internal_erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 474–477

```
476 Возвращает internal_erase(key)
```

<a id="sym-1832149"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 479 · function

```
node_type tbb::detail::d2::concurrent_skip_list::unsafe_extract(const_iterator pos)
```

AST · строки 479–482

```
480 Объявляет — std::pair<node_ptr, node_ptr> extract_result = internal_extract(pos);
481 Возвращает extract_result.first ? d1::node_handle_accessor::construct<node_type>(extract_result.first) : node_type()
```

<a id="sym-1832150"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 484 · function

```
node_type tbb::detail::d2::concurrent_skip_list::unsafe_extract(iterator pos)
```

AST · строки 484–486

```
485 Возвращает unsafe_extract(const_iterator(pos))
```

<a id="sym-1832151"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 488 · function

```
node_type tbb::detail::d2::concurrent_skip_list::unsafe_extract(const key_type & key)
```

AST · строки 488–490

```
489 Возвращает unsafe_extract(find(key))
```

<a id="sym-1832152"></a>

## tbb::detail::d2::concurrent_skip_list::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 496 · function

```
tbb::detail::d2::concurrent_skip_list::unsafe_extract(const K & key)
```

Границы Ctags · строки 496–499

```
498 Возвращает unsafe_extract(find(key))
```

<a id="sym-1832153"></a>

## tbb::detail::d2::concurrent_skip_list::lower_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 501 · function

```
iterator tbb::detail::d2::concurrent_skip_list::lower_bound(const key_type & key)
```

AST · строки 501–503

```
502 Возвращает iterator(internal_get_bound(key, my_compare))
```

<a id="sym-1832154"></a>

## tbb::detail::d2::concurrent_skip_list::lower_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 505 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::lower_bound(const key_type & key) const
```

AST · строки 505–507

```
506 Возвращает const_iterator(internal_get_bound(key, my_compare))
```

<a id="sym-1832155"></a>

## tbb::detail::d2::concurrent_skip_list::lower_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 510 · function

```
std::enable_if<is_transparent<K>::value,iterator>::type tbb::detail::d2::concurrent_skip_list::lower_bound(const K & key)
```

AST · строки 510–512

```
511 Возвращает iterator(internal_get_bound(key, my_compare))
```

<a id="sym-1832156"></a>

## tbb::detail::d2::concurrent_skip_list::lower_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 515 · function

```
std::enable_if<is_transparent<K>::value,const_iterator>::type tbb::detail::d2::concurrent_skip_list::lower_bound(const K & key) const
```

AST · строки 515–517

```
516 Возвращает const_iterator(internal_get_bound(key, my_compare))
```

<a id="sym-1832157"></a>

## tbb::detail::d2::concurrent_skip_list::upper_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 519 · function

```
iterator tbb::detail::d2::concurrent_skip_list::upper_bound(const key_type & key)
```

AST · строки 519–521

```
520 Возвращает iterator(internal_get_bound(key, not_greater_compare(my_compare)))
```

<a id="sym-1832158"></a>

## tbb::detail::d2::concurrent_skip_list::upper_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 523 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::upper_bound(const key_type & key) const
```

AST · строки 523–525

```
524 Возвращает const_iterator(internal_get_bound(key, not_greater_compare(my_compare)))
```

<a id="sym-1832159"></a>

## tbb::detail::d2::concurrent_skip_list::upper_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 528 · function

```
std::enable_if<is_transparent<K>::value,iterator>::type tbb::detail::d2::concurrent_skip_list::upper_bound(const K & key)
```

AST · строки 528–530

```
529 Возвращает iterator(internal_get_bound(key, not_greater_compare(my_compare)))
```

<a id="sym-1832160"></a>

## tbb::detail::d2::concurrent_skip_list::upper_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 533 · function

```
std::enable_if<is_transparent<K>::value,const_iterator>::type tbb::detail::d2::concurrent_skip_list::upper_bound(const K & key) const
```

AST · строки 533–535

```
534 Возвращает const_iterator(internal_get_bound(key, not_greater_compare(my_compare)))
```

<a id="sym-1832161"></a>

## tbb::detail::d2::concurrent_skip_list::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 537 · function

```
iterator tbb::detail::d2::concurrent_skip_list::find(const key_type & key)
```

AST · строки 537–539

```
538 Возвращает iterator(internal_find(key))
```

<a id="sym-1832162"></a>

## tbb::detail::d2::concurrent_skip_list::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 541 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::find(const key_type & key) const
```

AST · строки 541–543

```
542 Возвращает const_iterator(internal_find(key))
```

<a id="sym-1832163"></a>

## tbb::detail::d2::concurrent_skip_list::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 546 · function

```
std::enable_if<is_transparent<K>::value,iterator>::type tbb::detail::d2::concurrent_skip_list::find(const K & key)
```

AST · строки 546–548

```
547 Возвращает iterator(internal_find(key))
```

<a id="sym-1832164"></a>

## tbb::detail::d2::concurrent_skip_list::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 551 · function

```
std::enable_if<is_transparent<K>::value,const_iterator>::type tbb::detail::d2::concurrent_skip_list::find(const K & key) const
```

AST · строки 551–553

```
552 Возвращает const_iterator(internal_find(key))
```

<a id="sym-1832165"></a>

## tbb::detail::d2::concurrent_skip_list::count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 555 · function

```
size_type tbb::detail::d2::concurrent_skip_list::count(const key_type & key) const
```

Возвращает результат internal_count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–557

```
556 Возвращает internal_count(key)
```

<a id="sym-1832166"></a>

## tbb::detail::d2::concurrent_skip_list::count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 560 · function

```
std::enable_if<is_transparent<K>::value,size_type>::type tbb::detail::d2::concurrent_skip_list::count(const K & key) const
```

Возвращает результат internal_count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–562

```
561 Возвращает internal_count(key)
```

<a id="sym-1832167"></a>

## tbb::detail::d2::concurrent_skip_list::contains

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 564 · function

```
bool tbb::detail::d2::concurrent_skip_list::contains(const key_type & key) const
```

AST · строки 564–566

```
565 Возвращает find(key) != end()
```

<a id="sym-1832168"></a>

## tbb::detail::d2::concurrent_skip_list::contains

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 569 · function

```
std::enable_if<is_transparent<K>::value,bool>::type tbb::detail::d2::concurrent_skip_list::contains(const K & key) const
```

AST · строки 569–571

```
570 Возвращает find(key) != end()
```

<a id="sym-1832169"></a>

## tbb::detail::d2::concurrent_skip_list::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 573 · function

```
void tbb::detail::d2::concurrent_skip_list::clear()
```

AST · строки 573–594

```
575 Объявляет — node_ptr head = my_head_ptr.load(std::memory_order_relaxed);
577 Если (head == nullptr)
577   Завершает вызов без значения
579 Объявляет — node_ptr current = head->next(0);
582 Цикл с условием — while (current)
583   Объявляет — node_ptr next = current->next(0);
584   Вызывает delete_value_node(current)
585   Записывает в current значение next
588 Цикл — for (size_type level = 0; level < head->height(); ++level)
589   Вызывает head->set_next(level, nullptr)
592 Вызывает my_size.store(0, std::memory_order_relaxed)
593 Вызывает my_max_height.store(0, std::memory_order_relaxed)
```

<a id="sym-1832170"></a>

## tbb::detail::d2::concurrent_skip_list::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 596 · function

```
iterator tbb::detail::d2::concurrent_skip_list::begin()
```

AST · строки 596–598

```
597 Возвращает iterator(internal_begin())
```

<a id="sym-1832171"></a>

## tbb::detail::d2::concurrent_skip_list::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 600 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::begin() const
```

AST · строки 600–602

```
601 Возвращает const_iterator(internal_begin())
```

<a id="sym-1832172"></a>

## tbb::detail::d2::concurrent_skip_list::cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 604 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::cbegin() const
```

AST · строки 604–606

```
605 Возвращает const_iterator(internal_begin())
```

<a id="sym-1832173"></a>

## tbb::detail::d2::concurrent_skip_list::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 608 · function

```
iterator tbb::detail::d2::concurrent_skip_list::end()
```

Возвращает результат iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–610

```
609 Возвращает iterator(nullptr)
```

<a id="sym-1832174"></a>

## tbb::detail::d2::concurrent_skip_list::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 612 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::end() const
```

Возвращает результат const_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–614

```
613 Возвращает const_iterator(nullptr)
```

<a id="sym-1832175"></a>

## tbb::detail::d2::concurrent_skip_list::cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 616 · function

```
const_iterator tbb::detail::d2::concurrent_skip_list::cend() const
```

Возвращает результат const_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–618

```
617 Возвращает const_iterator(nullptr)
```

<a id="sym-1832176"></a>

## tbb::detail::d2::concurrent_skip_list::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 620 · function

```
size_type tbb::detail::d2::concurrent_skip_list::size() const
```

Возвращает результат my_size.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–622

```
621 Возвращает my_size.load(std::memory_order_relaxed)
```

<a id="sym-1832177"></a>

## tbb::detail::d2::concurrent_skip_list::max_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 624 · function

```
size_type tbb::detail::d2::concurrent_skip_list::max_size() const
```

Возвращает результат node_allocator_traits::max_size с аргументами my_node_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–626

```
625 Возвращает node_allocator_traits::max_size(my_node_allocator)
```

<a id="sym-1832178"></a>

## tbb::detail::d2::concurrent_skip_list::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 628 · function

```
__TBB_nodiscard bool tbb::detail::d2::concurrent_skip_list::empty() const
```

AST · строки 628–630

```
629 Возвращает 0 == size()
```

<a id="sym-1832179"></a>

## tbb::detail::d2::concurrent_skip_list::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 632 · function

```
allocator_type tbb::detail::d2::concurrent_skip_list::get_allocator() const
```

AST · строки 632–634

```
633 Возвращает my_node_allocator
```

<a id="sym-1832180"></a>

## tbb::detail::d2::concurrent_skip_list::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 636 · function

```
void tbb::detail::d2::concurrent_skip_list::swap(concurrent_skip_list & other)
```

AST · строки 636–642

```
637 Если (this != &other)
638   Операция — using pocs_type = typename node_allocator_traits::propagate_on_container_swap;
639   Операция — using is_always_equal = typename node_allocator_traits::is_always_equal;
640   Вызывает internal_swap(other, tbb::detail::disjunction<pocs_type, is_always_equal>())
```

<a id="sym-1832181"></a>

## tbb::detail::d2::concurrent_skip_list::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 644 · function

```
std::pair<iterator,iterator> tbb::detail::d2::concurrent_skip_list::equal_range(const key_type & key)
```

Возвращает результат internal_equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–646

```
645 Возвращает internal_equal_range(key)
```

<a id="sym-1832182"></a>

## tbb::detail::d2::concurrent_skip_list::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 648 · function

```
std::pair<const_iterator,const_iterator> tbb::detail::d2::concurrent_skip_list::equal_range(const key_type & key) const
```

Возвращает результат internal_equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–650

```
649 Возвращает internal_equal_range(key)
```

<a id="sym-1832183"></a>

## tbb::detail::d2::concurrent_skip_list::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 653 · function

```
std::enable_if<is_transparent<K>::value,std::pair<iterator,iterator>>::type tbb::detail::d2::concurrent_skip_list::equal_range(const K & key)
```

Возвращает результат internal_equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–655

```
654 Возвращает internal_equal_range(key)
```

<a id="sym-1832184"></a>

## tbb::detail::d2::concurrent_skip_list::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 658 · function

```
std::enable_if<is_transparent<K>::value,std::pair<const_iterator,const_iterator>>::type tbb::detail::d2::concurrent_skip_list::equal_range(const K & key) const
```

Возвращает результат internal_equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–660

```
659 Возвращает internal_equal_range(key)
```

<a id="sym-1832185"></a>

## tbb::detail::d2::concurrent_skip_list::key_comp

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 662 · function

```
key_compare tbb::detail::d2::concurrent_skip_list::key_comp() const
```

AST · строки 662–662

```
662 Возвращает my_compare
```

<a id="sym-1832186"></a>

## tbb::detail::d2::concurrent_skip_list::value_comp

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 664 · function

```
value_compare tbb::detail::d2::concurrent_skip_list::value_comp() const
```

Возвращает результат container_traits::value_comp с аргументами my_compare. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–664

```
664 Возвращает container_traits::value_comp(my_compare)
```

<a id="sym-1832187"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 674 · function

```
bool tbb::detail::d2::concurrent_skip_list::const_range_type::empty() const
```

AST · строки 674–677

```
675 Возвращает my_begin.my_node_ptr ? (my_begin.my_node_ptr->next(0) == my_end.my_node_ptr) : true
```

<a id="sym-1832188"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 679 · function

```
bool tbb::detail::d2::concurrent_skip_list::const_range_type::is_divisible() const
```

AST · строки 679–683

```
680 Возвращает my_begin.my_node_ptr && my_level != 0 ? my_begin.my_node_ptr->next(my_level - 1) != my_end.my_node_ptr : false
```

<a id="sym-1832189"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 685 · function

```
size_type tbb::detail::d2::concurrent_skip_list::const_range_type::size() const
```

Возвращает результат std::distance с аргументами my_begin, my_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–685

```
685 Возвращает std::distance(my_begin, my_end)
```

<a id="sym-1832190"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::const_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 687 · function

```
tbb::detail::d2::concurrent_skip_list::const_range_type::const_range_type(const_range_type & r,split)
```

AST · строки 687–698

```
688 Инициализирует — : my_end(r.my_end)
689 Если (r.empty())
690   Вызывает __TBB_ASSERT(my_end.my_node_ptr == nullptr, nullptr)
691   Записывает в my_begin значение my_end
692   Записывает в my_level значение 0
693 Иначе
694   Записывает в my_begin значение iterator(r.my_begin.my_node_ptr->next(r.my_level - 1))
695   Записывает в my_level значение my_begin.my_node_ptr->height()
697 Записывает в r.my_end значение my_begin
```

<a id="sym-1832191"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::const_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 700 · function

```
tbb::detail::d2::concurrent_skip_list::const_range_type::const_range_type(const concurrent_skip_list & l)
```

AST · строки 700–702

```
701 Инициализирует — : my_end(l.end()), my_begin(l.begin()), my_level(my_begin.my_node_ptr ? my_begin.my_node_ptr->height() : 0)
702 Пустое тело функции.
```

<a id="sym-1832192"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 704 · function

```
iterator tbb::detail::d2::concurrent_skip_list::const_range_type::begin() const
```

AST · строки 704–704

```
704 Возвращает my_begin
```

<a id="sym-1832193"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 705 · function

```
iterator tbb::detail::d2::concurrent_skip_list::const_range_type::end() const
```

AST · строки 705–705

```
705 Возвращает my_end
```

<a id="sym-1832194"></a>

## tbb::detail::d2::concurrent_skip_list::const_range_type::grainsize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 706 · function

```
size_type tbb::detail::d2::concurrent_skip_list::const_range_type::grainsize() const
```

AST · строки 706–706

```
706 Возвращает 1
```

<a id="sym-1832195"></a>

## tbb::detail::d2::concurrent_skip_list::range_type::range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 720 · function

```
tbb::detail::d2::concurrent_skip_list::range_type::range_type(range_type & r,split)
```

AST · строки 720–720

```
720 Инициализирует — : const_range_type(r, split())
720 Пустое тело функции.
```

<a id="sym-1832196"></a>

## tbb::detail::d2::concurrent_skip_list::range_type::range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 721 · function

```
tbb::detail::d2::concurrent_skip_list::range_type::range_type(const concurrent_skip_list & l)
```

AST · строки 721–721

```
721 Инициализирует — : const_range_type(l)
721 Пустое тело функции.
```

<a id="sym-1832197"></a>

## tbb::detail::d2::concurrent_skip_list::range_type::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 723 · function

```
iterator tbb::detail::d2::concurrent_skip_list::range_type::begin() const
```

AST · строки 723–726

```
724 Объявляет — node_ptr node = const_range_type::begin().my_node_ptr;
725 Возвращает iterator(node)
```

<a id="sym-1832198"></a>

## tbb::detail::d2::concurrent_skip_list::range_type::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 728 · function

```
iterator tbb::detail::d2::concurrent_skip_list::range_type::end() const
```

AST · строки 728–731

```
729 Объявляет — node_ptr node = const_range_type::end().my_node_ptr;
730 Возвращает iterator(node)
```

<a id="sym-1832199"></a>

## tbb::detail::d2::concurrent_skip_list::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 734 · function

```
range_type tbb::detail::d2::concurrent_skip_list::range()
```

Возвращает результат range_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–734

```
734 Возвращает range_type(*this)
```

<a id="sym-1832200"></a>

## tbb::detail::d2::concurrent_skip_list::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 735 · function

```
const_range_type tbb::detail::d2::concurrent_skip_list::range() const
```

Возвращает результат const_range_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–735

```
735 Возвращает const_range_type(*this)
```

<a id="sym-1832201"></a>

## tbb::detail::d2::concurrent_skip_list::internal_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 738 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_begin() const
```

AST · строки 738–741

```
739 Объявляет — node_ptr head = get_head();
740 Возвращает head == nullptr ? head : head->next(0)
```

<a id="sym-1832202"></a>

## tbb::detail::d2::concurrent_skip_list::internal_move

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 743 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_move(concurrent_skip_list && other)
```

AST · строки 743–752

```
744 Вызывает my_head_ptr.store(other.my_head_ptr.load(std::memory_order_relaxed), std::memory_order_relaxed)
745 Вызывает other.my_head_ptr.store(nullptr, std::memory_order_relaxed)
747 Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
748 Вызывает other.my_size.store(0, std::memory_order_relaxed)
750 Вызывает my_max_height.store(other.my_max_height.load(std::memory_order_relaxed), std::memory_order_relaxed)
751 Вызывает other.my_max_height.store(0, std::memory_order_relaxed)
```

<a id="sym-1832203"></a>

## tbb::detail::d2::concurrent_skip_list::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 754 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_move_construct_with_allocator(concurrent_skip_list && other,std::true_type)
```

AST · строки 754–757

```
756 Вызывает internal_move(std::move(other))
```

<a id="sym-1832204"></a>

## tbb::detail::d2::concurrent_skip_list::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 759 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_move_construct_with_allocator(concurrent_skip_list && other,std::false_type)
```

AST · строки 759–768

```
761 Если (my_node_allocator == other.get_allocator())
762   Вызывает internal_move(std::move(other))
763 Иначе
764   Вызывает my_size.store(0, std::memory_order_relaxed)
765   Вызывает my_max_height.store(other.my_max_height.load(std::memory_order_relaxed), std::memory_order_relaxed)
766   Вызывает internal_copy(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()))
```

<a id="sym-1832205"></a>

## tbb::detail::d2::concurrent_skip_list::get_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 770 · function

```
const key_type & tbb::detail::d2::concurrent_skip_list::get_key(node_ptr n)
```

Границы Ctags · строки 770–773

```
771 Вызывает __TBB_ASSERT(n, nullptr)
772 Возвращает container_traits::get_key(static_cast<node_ptr>(n)->value())
```

<a id="sym-1832206"></a>

## tbb::detail::d2::concurrent_skip_list::found

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 776 · function

```
bool tbb::detail::d2::concurrent_skip_list::found(node_ptr node,const K & key) const
```

AST · строки 776–778

```
777 Возвращает node != nullptr && !my_compare(key, get_key(node))
```

<a id="sym-1832207"></a>

## tbb::detail::d2::concurrent_skip_list::internal_find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 781 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_find(const K & key) const
```

AST · строки 781–783

```
782 Возвращает allow_multimapping ? internal_find_multi(key) : internal_find_unique(key)
```

<a id="sym-1832208"></a>

## tbb::detail::d2::concurrent_skip_list::internal_find_multi

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 786 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_find_multi(const K & key) const
```

AST · строки 786–802

```
787 Объявляет — node_ptr prev = get_head();
788 Если (prev == nullptr)
788   Возвращает nullptr
790 Объявляет — node_ptr curr = nullptr;
791 Объявляет — node_ptr old_curr = curr;
793 Цикл — for (size_type h = my_max_height.load(std::memory_order_acquire); h > 0; --h)
794   Записывает в curr значение internal_find_position(h - 1, prev, key, my_compare)
796   Если (curr != old_curr && found(curr, key))
797     Возвращает curr
799   Записывает в old_curr значение curr
801 Возвращает nullptr
```

<a id="sym-1832209"></a>

## tbb::detail::d2::concurrent_skip_list::internal_find_unique

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 805 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_find_unique(const K & key) const
```

AST · строки 805–808

```
806 Объявляет — const_iterator it = lower_bound(key);
807 Возвращает (it == end() || my_compare(key, container_traits::get_key(*it))) ? nullptr : it.my_node_ptr
```

<a id="sym-1832210"></a>

## tbb::detail::d2::concurrent_skip_list::internal_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 811 · function

```
size_type tbb::detail::d2::concurrent_skip_list::internal_count(const K & key) const
```

AST · строки 811–818

```
812 Если (allow_multimapping)
814   Объявляет — std::pair<const_iterator, const_iterator> r = equal_range(key);
815   Возвращает std::distance(r.first, r.second)
817 Возвращает size_type(contains(key) ? 1 : 0)
```

<a id="sym-1832211"></a>

## tbb::detail::d2::concurrent_skip_list::internal_equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 821 · function

```
std::pair<iterator,iterator> tbb::detail::d2::concurrent_skip_list::internal_equal_range(const K & key) const
```

AST · строки 821–854

```
822 Объявляет — iterator lb = get_iterator(lower_bound(key));
823 Объявляет — auto result = std::make_pair(lb, lb);
826 Если (found(lb.my_node_ptr, key))
828   Если (!allow_multimapping)
830     Операция — ++result.second
831   Иначе
833     Объявляет — node_ptr prev = lb.my_node_ptr;
834     Объявляет — node_ptr curr = nullptr;
835     Объявляет — not_greater_compare cmp(my_compare);
838     Цикл — for (size_type h = prev->height(); h > 0; --h)
839       Записывает в curr значение prev->next(h - 1)
840       Цикл с условием — while (curr && cmp(get_key(curr), key))
841         Записывает в prev значение curr
843         Если (h < curr->height())
844           Записывает в h значение curr->height()
846         Записывает в curr значение prev->next(h - 1)
849     Записывает в result.second значение iterator(curr)
853 Возвращает result
```

<a id="sym-1832212"></a>

## tbb::detail::d2::concurrent_skip_list::internal_find_position

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 858 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_find_position(size_type level,node_ptr & prev,const K & key,const Comparator & cmp) const
```

AST · строки 858–870

```
860 Вызывает __TBB_ASSERT(level < prev->height(), "Wrong level to find position")
861 Объявляет — node_ptr curr = prev->next(level);
863 Цикл с условием — while (curr && cmp(get_key(curr), key))
864   Записывает в prev значение curr
865   Вызывает __TBB_ASSERT(level < prev->height(), nullptr)
866   Записывает в curr значение prev->next(level)
869 Возвращает curr
```

<a id="sym-1832213"></a>

## tbb::detail::d2::concurrent_skip_list::internal_find_position

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 874 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_find_position(size_type level,node_ptr & prev,node_ptr node,const Comparator & cmp) const
```

AST · строки 874–889

```
876 Вызывает __TBB_ASSERT(level < prev->height(), "Wrong level to find position")
877 Объявляет — node_ptr curr = prev->next(level);
879 Цикл с условием — while (curr && cmp(get_key(curr), get_key(node)))
880   Если (allow_multimapping && cmp(get_key(node), get_key(curr)) && curr->index_number() > node->index_number())
881     Выходит из ближайшего цикла или switch — break;
884   Записывает в prev значение curr
885   Вызывает __TBB_ASSERT(level < prev->height(), nullptr)
886   Записывает в curr значение prev->next(level)
888 Возвращает curr
```

<a id="sym-1832214"></a>

## tbb::detail::d2::concurrent_skip_list::fill_prev_curr_arrays

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 892 · function

```
void tbb::detail::d2::concurrent_skip_list::fill_prev_curr_arrays(array_type & prev_nodes,array_type & curr_nodes,node_ptr node,const key_type & key,const Comparator & cmp,node_ptr head)
```

AST · строки 892–908

```
895 Объявляет — size_type curr_max_height = my_max_height.load(std::memory_order_acquire);
896 Объявляет — size_type node_height = node->height();
897 Если (curr_max_height < node_height)
898   Вызывает std::fill(prev_nodes.begin() + curr_max_height, prev_nodes.begin() + node_height, head)
899   Вызывает std::fill(curr_nodes.begin() + curr_max_height, curr_nodes.begin() + node_height, nullptr)
902 Объявляет — node_ptr prev = head;
903 Цикл — for (size_type level = curr_max_height; level > 0; --level)
904   Объявляет — node_ptr curr = internal_find_position(level - 1, prev, key, cmp);
905   Записывает в prev_nodes[level - 1] значение prev
906   Записывает в curr_nodes[level - 1] значение curr
```

<a id="sym-1832215"></a>

## tbb::detail::d2::concurrent_skip_list::fill_prev_array_for_existing_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 910 · function

```
void tbb::detail::d2::concurrent_skip_list::fill_prev_array_for_existing_node(array_type & prev_nodes,node_ptr node)
```

AST · строки 910–921

```
911 Объявляет — node_ptr head = create_head_if_necessary();
912 Вызывает prev_nodes.fill(head)
914 Объявляет — node_ptr prev = head;
915 Цикл — for (size_type level = node->height(); level > 0; --level)
916   Цикл с условием — while (prev->next(level - 1) != node)
917     Записывает в prev значение prev->next(level - 1)
919   Записывает в prev_nodes[level - 1] значение prev
```

<a id="sym-1832216"></a>

## tbb::detail::d2::concurrent_skip_list::not_greater_compare::not_greater_compare

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 926 · function

```
tbb::detail::d2::concurrent_skip_list::not_greater_compare::not_greater_compare(const key_compare & less_compare)
```

AST · строки 926–926

```
926 Инициализирует — : my_less_compare(less_compare)
926 Пустое тело функции.
```

<a id="sym-1832217"></a>

## tbb::detail::d2::concurrent_skip_list::not_greater_compare::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 929 · function

```
bool tbb::detail::d2::concurrent_skip_list::not_greater_compare::operator ()(const K1 & first,const K2 & second) const
```

AST · строки 929–931

```
930 Возвращает !my_less_compare(second, first)
```

<a id="sym-1832218"></a>

## tbb::detail::d2::concurrent_skip_list::select_comparator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 934 · function

```
not_greater_compare tbb::detail::d2::concurrent_skip_list::select_comparator(std::true_type)
```

Возвращает результат not_greater_compare с аргументами my_compare. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–936

```
935 Возвращает not_greater_compare(my_compare)
```

<a id="sym-1832219"></a>

## tbb::detail::d2::concurrent_skip_list::select_comparator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 938 · function

```
key_compare tbb::detail::d2::concurrent_skip_list::select_comparator(std::false_type)
```

AST · строки 938–940

```
939 Возвращает my_compare
```

<a id="sym-1832220"></a>

## tbb::detail::d2::concurrent_skip_list::internal_insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 943 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_skip_list::internal_insert(Args &&...args)
```

AST · строки 943–950

```
944 Объявляет — node_ptr new_node = create_value_node(std::forward<Args>(args)...);
945 Объявляет — std::pair<iterator, bool> insert_result = internal_insert_node(new_node);
946 Если (!insert_result.second)
947   Вызывает delete_value_node(new_node)
949 Возвращает insert_result
```

<a id="sym-1832221"></a>

## tbb::detail::d2::concurrent_skip_list::internal_insert_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 952 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_skip_list::internal_insert_node(node_ptr new_node)
```

AST · строки 952–1012

```
953 Объявляет — array_type prev_nodes;
954 Объявляет — array_type curr_nodes;
955 Объявляет — size_type new_height = new_node->height();
956 Объявляет — auto compare = select_comparator(std::integral_constant<bool, allow_multimapping>{});
958 Объявляет — node_ptr head_node = create_head_if_necessary();
960 Цикл — for (;;)
961   Вызывает fill_prev_curr_arrays(prev_nodes, curr_nodes, new_node, get_key(new_node), compare, head_node)
963   Объявляет — node_ptr prev = prev_nodes[0];
964   Объявляет — node_ptr next = curr_nodes[0];
966   Если (allow_multimapping)
967     Вызывает new_node->set_index_number(prev->index_number() + 1)
968   Иначе
969     Если (found(next, get_key(new_node)))
970       Возвращает std::pair<iterator, bool>(iterator(next), false)
974   Вызывает new_node->set_next(0, next)
975   Если (!prev->atomic_next(0).compare_exchange_strong(next, new_node))
976     Переходит к следующей итерации — continue;
983   Объявляет — size_type max_height = my_max_height.load(std::memory_order_acquire);
984   Цикл — for (;;)
985     Если (new_height <= max_height || my_max_height.compare_exchange_strong(max_height, new_height))
988       Выходит из ближайшего цикла или switch — break;
992   Цикл — for (std::size_t level = 1; level < new_height; ++level)
994     Цикл — for (;;)
995       Записывает в prev значение prev_nodes[level]
996       Записывает в next значение static_cast<node_ptr>(curr_nodes[level])
998       Вызывает new_node->set_next(level, next)
999       Вызывает __TBB_ASSERT(new_node->height() > level, "Internal structure break")
1000       Если (prev->atomic_next(level).compare_exchange_strong(next, new_node))
1001         Выходит из ближайшего цикла или switch — break;
1004       Цикл — for (size_type lev = level; lev != new_height; ++lev )
1005         Записывает в curr_nodes[lev] значение internal_find_position(lev, prev_nodes[lev], new_node, compare)
1009   Операция — ++my_size
1010   Возвращает std::pair<iterator, bool>(iterator(new_node), true)
```

<a id="sym-1832222"></a>

## tbb::detail::d2::concurrent_skip_list::internal_get_bound

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1015 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::internal_get_bound(const K & key,const Comparator & cmp) const
```

AST · строки 1015–1026

```
1016 Объявляет — node_ptr prev = get_head();
1017 Если (prev == nullptr)
1017   Возвращает nullptr
1019 Объявляет — node_ptr curr = nullptr;
1021 Цикл — for (size_type h = my_max_height.load(std::memory_order_acquire); h > 0; --h)
1022   Записывает в curr значение internal_find_position(h - 1, prev, key, cmp)
1025 Возвращает curr
```

<a id="sym-1832223"></a>

## tbb::detail::d2::concurrent_skip_list::internal_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1029 · function

```
size_type tbb::detail::d2::concurrent_skip_list::internal_erase(const K & key)
```

AST · строки 1029–1034

```
1030 Объявляет — auto eq = equal_range(key);
1031 Объявляет — size_type old_size = size();
1032 Вызывает unsafe_erase(eq.first, eq.second)
1033 Возвращает old_size - size()
```

<a id="sym-1832224"></a>

## tbb::detail::d2::concurrent_skip_list::internal_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1037 · function

```
std::pair<node_ptr,node_ptr> tbb::detail::d2::concurrent_skip_list::internal_extract(const_iterator it)
```

AST · строки 1037–1056

```
1038 Объявляет — std::pair<node_ptr, node_ptr> result(nullptr, nullptr);
1039 Если ( it != end() )
1040   Объявляет — array_type prev_nodes;
1042   Объявляет — node_ptr erase_node = it.my_node_ptr;
1043   Объявляет — node_ptr next_node = erase_node->next(0);
1044   Вызывает fill_prev_array_for_existing_node(prev_nodes, erase_node)
1046   Цикл — for (size_type level = 0; level < erase_node->height(); ++level)
1047     Вызывает prev_nodes[level]->set_next(level, erase_node->next(level))
1048     Вызывает erase_node->set_next(level, nullptr)
1050   Вызывает my_size.fetch_sub(1, std::memory_order_relaxed)
1052   Записывает в result.first значение erase_node
1053   Записывает в result.second значение next_node
1055 Возвращает result
```

<a id="sym-1832225"></a>

## tbb::detail::d2::concurrent_skip_list::internal_merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1060 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_merge(SourceType && source)
```

AST · строки 1060–1079

```
1061 Операция — using source_type = typename std::decay<SourceType>::type;
1062 Операция — using source_iterator = typename source_type::iterator;
1063 Операция — static_assert((std::is_same<node_type, typename source_type::node_type>::value), "Incompatible containers cannot be merged");
1065 Цикл — for (source_iterator it = source.begin(); it != source.end();)
1066   Объявляет — source_iterator where = it++;
1067   Если (allow_multimapping || !contains(container_traits::get_key(*where)))
1068     Объявляет — node_type handle = source.unsafe_extract(where);
1069     Вызывает __TBB_ASSERT(!handle.empty(), "Extracted handle in merge is empty")
1071     Если (!insert(std::move(handle)).second)
1072       Вызывает __TBB_ASSERT(!handle.empty(), "Handle should not be empty if insert fails")
1074       Вызывает source.insert(std::move(handle))
1076     Вызывает __TBB_ASSERT(handle.empty(), "Node handle should be empty after the insertion")
```

<a id="sym-1832226"></a>

## tbb::detail::d2::concurrent_skip_list::internal_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1082 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_copy(const concurrent_skip_list & other)
```

AST · строки 1082–1084

```
1083 Вызывает internal_copy(other.begin(), other.end())
```

<a id="sym-1832227"></a>

## tbb::detail::d2::concurrent_skip_list::internal_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1087 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_copy(Iterator first,Iterator last)
```

AST · строки 1087–1096

```
1088 Вызывает try_call([&] { for (auto it = first; it != last; ++it) { insert(*it); } }).on_exception([&] { clear(); delete_head(); })
```

<a id="sym-1832228"></a>

## tbb::detail::d2::concurrent_skip_list::internal_copy::__anon2de3b0f80202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1088 · function

```
tbb::detail::d2::concurrent_skip_list::internal_copy::__anon2de3b0f80202
```

Лямбда AST · строки 1088–1092

```
1088 Захват лямбды — [&]
1089 Цикл — for (auto it = first; it != last; ++it)
1090   Вызывает insert(*it)
```

<a id="sym-1832229"></a>

## tbb::detail::d2::concurrent_skip_list::internal_copy::__anon2de3b0f80302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1092 · function

```
tbb::detail::d2::concurrent_skip_list::internal_copy::__anon2de3b0f80302
```

Лямбда AST · строки 1092–1095

```
1092 Захват лямбды — [&]
1093 Вызывает clear()
1094 Вызывает delete_head()
```

<a id="sym-1832230"></a>

## tbb::detail::d2::concurrent_skip_list::create_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1098 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::create_node(size_type height)
```

Возвращает результат list_node_type::create с аргументами my_node_allocator, height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1100

```
1099 Возвращает list_node_type::create(my_node_allocator, height)
```

<a id="sym-1832231"></a>

## tbb::detail::d2::concurrent_skip_list::create_value_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1103 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::create_value_node(Args &&...args)
```

AST · строки 1103–1116

```
1104 Объявляет — node_ptr node = create_node(my_rng());
1108 Объявляет — auto value_guard = make_raii_guard([&] { delete_node(node); });
1113 Вызывает node_allocator_traits::construct(my_node_allocator, node->storage(), std::forward<Args>(args)...)
1114 Вызывает value_guard.dismiss()
1115 Возвращает node
```

<a id="sym-1832232"></a>

## tbb::detail::d2::concurrent_skip_list::create_value_node::__anon2de3b0f80402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1108 · function

```
tbb::detail::d2::concurrent_skip_list::create_value_node::__anon2de3b0f80402
```

Лямбда AST · строки 1108–1110

```
1108 Захват лямбды — [&]
1109 Вызывает delete_node(node)
```

<a id="sym-1832233"></a>

## tbb::detail::d2::concurrent_skip_list::create_head_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1118 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::create_head_node()
```

Возвращает результат create_node с аргументами max_level. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1118–1120

```
1119 Возвращает create_node(max_level)
```

<a id="sym-1832234"></a>

## tbb::detail::d2::concurrent_skip_list::delete_head

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1122 · function

```
void tbb::detail::d2::concurrent_skip_list::delete_head()
```

AST · строки 1122–1128

```
1123 Объявляет — node_ptr head = my_head_ptr.load(std::memory_order_relaxed);
1124 Если (head != nullptr)
1125   Вызывает delete_node(head)
1126   Вызывает my_head_ptr.store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1832235"></a>

## tbb::detail::d2::concurrent_skip_list::delete_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1130 · function

```
void tbb::detail::d2::concurrent_skip_list::delete_node(node_ptr node)
```

Передаёт управление list_node_type::destroy с аргументами my_node_allocator, node. Сам вызов записан как отдельная инструкция.

AST · строки 1130–1132

```
1131 Вызывает list_node_type::destroy(my_node_allocator, node)
```

<a id="sym-1832236"></a>

## tbb::detail::d2::concurrent_skip_list::delete_value_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1134 · function

```
void tbb::detail::d2::concurrent_skip_list::delete_value_node(node_ptr node)
```

AST · строки 1134–1138

```
1136 Вызывает node_allocator_traits::destroy(my_node_allocator, node->storage())
1137 Вызывает delete_node(node)
```

<a id="sym-1832237"></a>

## tbb::detail::d2::concurrent_skip_list::get_head

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1140 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::get_head() const
```

Возвращает результат my_head_ptr.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1140–1142

```
1141 Возвращает my_head_ptr.load(std::memory_order_acquire)
```

<a id="sym-1832238"></a>

## tbb::detail::d2::concurrent_skip_list::create_head_if_necessary

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1144 · function

```
node_ptr tbb::detail::d2::concurrent_skip_list::create_head_if_necessary()
```

AST · строки 1144–1160

```
1145 Объявляет — node_ptr current_head = get_head();
1146 Если (current_head == nullptr)
1148   Объявляет — node_ptr new_head = create_head_node();
1149   Если (my_head_ptr.compare_exchange_strong(current_head, new_head))
1150     Записывает в current_head значение new_head
1151   Иначе
1154     Вызывает delete_node(new_head)
1157 Вызывает __TBB_ASSERT(my_head_ptr.load(std::memory_order_relaxed) != nullptr, nullptr)
1158 Вызывает __TBB_ASSERT(current_head != nullptr, nullptr)
1159 Возвращает current_head
```

<a id="sym-1832239"></a>

## tbb::detail::d2::concurrent_skip_list::get_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1162 · function

```
iterator tbb::detail::d2::concurrent_skip_list::get_iterator(const_iterator it)
```

Возвращает результат iterator с аргументами it.my_node_ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1164

```
1163 Возвращает iterator(it.my_node_ptr)
```

<a id="sym-1832240"></a>

## tbb::detail::d2::concurrent_skip_list::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1166 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_move_assign(concurrent_skip_list && other,std::true_type)
```

AST · строки 1166–1168

```
1167 Вызывает internal_move(std::move(other))
```

<a id="sym-1832241"></a>

## tbb::detail::d2::concurrent_skip_list::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1170 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_move_assign(concurrent_skip_list && other,std::false_type)
```

AST · строки 1170–1176

```
1171 Если (my_node_allocator == other.my_node_allocator)
1172   Вызывает internal_move(std::move(other))
1173 Иначе
1174   Вызывает internal_copy(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()))
```

<a id="sym-1832242"></a>

## tbb::detail::d2::concurrent_skip_list::internal_swap_fields

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1178 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_swap_fields(concurrent_skip_list & other)
```

AST · строки 1178–1187

```
1179 Объявляет — using std::swap;
1180 Вызывает swap_allocators(my_node_allocator, other.my_node_allocator)
1181 Вызывает swap(my_compare, other.my_compare)
1182 Вызывает swap(my_rng, other.my_rng)
1184 Вызывает swap_atomics_relaxed(my_head_ptr, other.my_head_ptr)
1185 Вызывает swap_atomics_relaxed(my_size, other.my_size)
1186 Вызывает swap_atomics_relaxed(my_max_height, other.my_max_height)
```

<a id="sym-1832243"></a>

## tbb::detail::d2::concurrent_skip_list::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1189 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_swap(concurrent_skip_list & other,std::true_type)
```

Передаёт управление internal_swap_fields с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1189–1191

```
1190 Вызывает internal_swap_fields(other)
```

<a id="sym-1832244"></a>

## tbb::detail::d2::concurrent_skip_list::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1193 · function

```
void tbb::detail::d2::concurrent_skip_list::internal_swap(concurrent_skip_list & other,std::false_type)
```

AST · строки 1193–1196

```
1194 Вызывает __TBB_ASSERT(my_node_allocator == other.my_node_allocator, "Swapping with unequal allocators is not allowed")
1195 Вызывает internal_swap_fields(other)
```

<a id="sym-1832245"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1210 · function

```
bool tbb::detail::d2::operator ==(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

AST · строки 1210–1221

```
1211 Если (lhs.size() != rhs.size())
1211   Возвращает false
1212 Ветка препроцессора — #if _MSC_VER
1217   Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
1218   Ветка препроцессора — #else
1219     Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-1832246"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1225 · function

```
bool tbb::detail::d2::operator !=(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

AST · строки 1225–1227

```
1226 Возвращает !(lhs == rhs)
```

<a id="sym-1832247"></a>

## tbb::detail::d2::operator <=>

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1233 · function

```
tbb::detail::synthesized_three_way_result<typename Traits::value_type> tbb::detail::d2::operator <=>(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

AST · строки 1233–1237

```
1234 Возвращает std::lexicographical_compare_three_way(lhs.begin(), lhs.end(), rhs.begin(), rhs.end(), tbb::detail::synthesized_three_way_comparator{})
```

<a id="sym-1832248"></a>

## tbb::detail::d2::operator <

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1240 · function

```
bool tbb::detail::d2::operator <(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

AST · строки 1240–1242

```
1241 Возвращает std::lexicographical_compare(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-1832249"></a>

## tbb::detail::d2::operator >

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1245 · function

```
bool tbb::detail::d2::operator >(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 1245–1247

```
1246 Возвращает rhs < lhs
```

<a id="sym-1832250"></a>

## tbb::detail::d2::operator <=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1250 · function

```
bool tbb::detail::d2::operator <=(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

AST · строки 1250–1252

```
1251 Возвращает !(rhs < lhs)
```

<a id="sym-1832251"></a>

## tbb::detail::d2::operator >=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1255 · function

```
bool tbb::detail::d2::operator >=(const concurrent_skip_list<Traits> & lhs,const concurrent_skip_list<Traits> & rhs)
```

AST · строки 1255–1257

```
1256 Возвращает !(lhs < rhs)
```

<a id="sym-1832252"></a>

## tbb::detail::d2::concurrent_geometric_level_generator::concurrent_geometric_level_generator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1268 · function

```
tbb::detail::d2::concurrent_geometric_level_generator::concurrent_geometric_level_generator()
```

AST · строки 1268–1268

```
1268 Инициализирует — : engines(std::minstd_rand::result_type(time(nullptr)))
1268 Пустое тело функции.
```

<a id="sym-1832253"></a>

## tbb::detail::d2::concurrent_geometric_level_generator::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_skip_list.h, строка 1270 · function

```
std::size_t tbb::detail::d2::concurrent_geometric_level_generator::operator ()()
```

AST · строки 1270–1276

```
1273 Объявляет — std::size_t result = max_level - std::size_t(tbb::detail::log2(engines.local()() + 1)) - 1;
1274 Вызывает __TBB_ASSERT(result <= max_level, nullptr)
1275 Возвращает result
```

<a id="sym-1832254"></a>

## tbb::detail::d2::solist_iterator::solist_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 76 · function

```
tbb::detail::d2::solist_iterator::solist_iterator()
```

AST · строки 76–76

```
76 Инициализирует — : my_node_ptr(nullptr)
76 Пустое тело функции.
```

<a id="sym-1832255"></a>

## tbb::detail::d2::solist_iterator::solist_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 77 · function

```
tbb::detail::d2::solist_iterator::solist_iterator(const solist_iterator<Container,typename Container::value_type> & other)
```

AST · строки 77–78

```
78 Инициализирует — : my_node_ptr(other.my_node_ptr)
78 Пустое тело функции.
```

<a id="sym-1832256"></a>

## tbb::detail::d2::solist_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 80 · function

```
solist_iterator & tbb::detail::d2::solist_iterator::operator =(const solist_iterator<Container,typename Container::value_type> & other)
```

Границы Ctags · строки 80–83

```
81 Записывает в my_node_ptr значение other.my_node_ptr
82 Возвращает *this
```

<a id="sym-1832257"></a>

## tbb::detail::d2::solist_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 85 · function

```
reference tbb::detail::d2::solist_iterator::operator *() const
```

Возвращает результат my_node_ptr->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает my_node_ptr->value()
```

<a id="sym-1832258"></a>

## tbb::detail::d2::solist_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 89 · function

```
pointer tbb::detail::d2::solist_iterator::operator ->() const
```

Возвращает результат my_node_ptr->storage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает my_node_ptr->storage()
```

<a id="sym-1832259"></a>

## tbb::detail::d2::solist_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 93 · function

```
solist_iterator & tbb::detail::d2::solist_iterator::operator ++()
```

Границы Ctags · строки 93–100

```
94 Объявляет — auto next_node = my_node_ptr->next();
95 Цикл с условием — while(next_node && next_node->is_dummy())
96   Записывает в next_node значение next_node->next()
98 Записывает в my_node_ptr значение static_cast<node_ptr>(next_node)
99 Возвращает *this
```

<a id="sym-1832260"></a>

## tbb::detail::d2::solist_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 102 · function

```
solist_iterator tbb::detail::d2::solist_iterator::operator ++(int)
```

AST · строки 102–106

```
103 Объявляет — solist_iterator tmp = *this;
104 Операция — ++*this
105 Возвращает tmp
```

<a id="sym-1832261"></a>

## tbb::detail::d2::solist_iterator::solist_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 109 · function

```
tbb::detail::d2::solist_iterator::solist_iterator(node_ptr pnode)
```

AST · строки 109–109

```
109 Инициализирует — : my_node_ptr(pnode)
109 Пустое тело функции.
```

<a id="sym-1832262"></a>

## tbb::detail::d2::solist_iterator::get_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 111 · function

```
node_ptr tbb::detail::d2::solist_iterator::get_node_ptr() const
```

AST · строки 111–111

```
111 Возвращает my_node_ptr
```

<a id="sym-1832263"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 117 · function

```
bool tbb::detail::d2::operator ==(const solist_iterator<Solist,T> & i,const solist_iterator<Solist,U> & j)
```

Результат определяет оператор == для левого операнда i.my_node_ptr и правого операнда j.my_node_ptr.

AST · строки 117–119

```
118 Возвращает i.my_node_ptr == j.my_node_ptr
```

<a id="sym-1832264"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 122 · function

```
bool tbb::detail::d2::operator !=(const solist_iterator<Solist,T> & i,const solist_iterator<Solist,U> & j)
```

Результат определяет оператор != для левого операнда i.my_node_ptr и правого операнда j.my_node_ptr.

AST · строки 122–124

```
123 Возвращает i.my_node_ptr != j.my_node_ptr
```

<a id="sym-1832265"></a>

## tbb::detail::d2::list_node::list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 132 · function

```
tbb::detail::d2::list_node::list_node(sokey_type key)
```

AST · строки 132–132

```
132 Инициализирует — : my_next(nullptr), my_order_key(key)
132 Пустое тело функции.
```

<a id="sym-1832266"></a>

## tbb::detail::d2::list_node::init

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 134 · function

```
void tbb::detail::d2::list_node::init(sokey_type key)
```

Выполняет присваивание my_order_key из key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–136

```
135 Записывает в my_order_key значение key
```

<a id="sym-1832267"></a>

## tbb::detail::d2::list_node::order_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 138 · function

```
sokey_type tbb::detail::d2::list_node::order_key() const
```

AST · строки 138–140

```
139 Возвращает my_order_key
```

<a id="sym-1832268"></a>

## tbb::detail::d2::list_node::is_dummy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 142 · function

```
bool tbb::detail::d2::list_node::is_dummy()
```

AST · строки 142–145

```
144 Возвращает (my_order_key & 0x1) == 0
```

<a id="sym-1832269"></a>

## tbb::detail::d2::list_node::next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 147 · function

```
node_ptr tbb::detail::d2::list_node::next() const
```

Возвращает результат my_next.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–149

```
148 Возвращает my_next.load(std::memory_order_acquire)
```

<a id="sym-1832270"></a>

## tbb::detail::d2::list_node::set_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 151 · function

```
void tbb::detail::d2::list_node::set_next(node_ptr next_node)
```

Передаёт управление my_next.store с аргументами next_node, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 151–153

```
152 Вызывает my_next.store(next_node, std::memory_order_release)
```

<a id="sym-1832271"></a>

## tbb::detail::d2::list_node::try_set_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 155 · function

```
bool tbb::detail::d2::list_node::try_set_next(node_ptr expected_next,node_ptr new_next)
```

Возвращает результат my_next.compare_exchange_strong с аргументами expected_next, new_next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает my_next.compare_exchange_strong(expected_next, new_next)
```

<a id="sym-1832272"></a>

## tbb::detail::d2::value_node::value_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 172 · function

```
tbb::detail::d2::value_node::value_node(sokey_type ord_key)
```

AST · строки 172–172

```
172 Инициализирует — : base_type(ord_key)
172 Пустое тело функции.
```

<a id="sym-1832273"></a>

## tbb::detail::d2::value_node::~value_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 173 · function

```
tbb::detail::d2::value_node::~value_node()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1832274"></a>

## tbb::detail::d2::value_node::storage

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 174 · function

```
value_type * tbb::detail::d2::value_node::storage()
```

Применяет унарный оператор & к my_value и возвращает результат.

AST · строки 174–176

```
175 Возвращает &my_value
```

<a id="sym-1832275"></a>

## tbb::detail::d2::value_node::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 178 · function

```
value_type & tbb::detail::d2::value_node::value()
```

Границы Ctags · строки 178–180

```
179 Возвращает *storage()
```

<a id="sym-1832276"></a>

## tbb::detail::d2::concurrent_unordered_base::round_up_to_power_of_two

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 235 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::round_up_to_power_of_two(size_type bucket_count)
```

AST · строки 235–237

```
236 Возвращает size_type(1) << size_type(tbb::detail::log2(uintptr_t(bucket_count == 0 ? 1 : bucket_count) * 2 - 1))
```

<a id="sym-1832277"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 244 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(size_type bucket_count,const hasher & hash=hasher (),const key_equal & equal=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 244–251

```
246 Инициализирует — : my_size(0), my_bucket_count(round_up_to_power_of_two(bucket_count)), my_max_load_factor(float(initial_max_load_factor)), my_hash_compare(hash, equal), my_head(sokey_type(0)), my_segments(alloc)
251 Пустое тело функции.
```

<a id="sym-1832278"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 253 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base()
```

AST · строки 253–253

```
253 Инициализирует — : concurrent_unordered_base(initial_bucket_count)
253 Пустое тело функции.
```

<a id="sym-1832279"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 255 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(size_type bucket_count,const allocator_type & alloc)
```

AST · строки 255–256

```
256 Инициализирует — : concurrent_unordered_base(bucket_count, hasher(), key_equal(), alloc)
256 Пустое тело функции.
```

<a id="sym-1832280"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 258 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(size_type bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 258–259

```
259 Инициализирует — : concurrent_unordered_base(bucket_count, hash, key_equal(), alloc)
259 Пустое тело функции.
```

<a id="sym-1832281"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 261 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(const allocator_type & alloc)
```

AST · строки 261–262

```
262 Инициализирует — : concurrent_unordered_base(initial_bucket_count, hasher(), key_equal(), alloc)
262 Пустое тело функции.
```

<a id="sym-1832282"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 265 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(InputIterator first,InputIterator last,size_type bucket_count=initial_bucket_count,const hasher & hash=hasher (),const key_equal & equal=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 265–271

```
268 Инициализирует — : concurrent_unordered_base(bucket_count, hash, equal, alloc)
270 Вызывает insert(first, last)
```

<a id="sym-1832283"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 274 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(InputIterator first,InputIterator last,size_type bucket_count,const allocator_type & alloc)
```

AST · строки 274–276

```
276 Инициализирует — : concurrent_unordered_base(first, last, bucket_count, hasher(), key_equal(), alloc)
276 Пустое тело функции.
```

<a id="sym-1832284"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 279 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(InputIterator first,InputIterator last,size_type bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 279–281

```
281 Инициализирует — : concurrent_unordered_base(first, last, bucket_count, hash, key_equal(), alloc)
281 Пустое тело функции.
```

<a id="sym-1832285"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 283 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(const concurrent_unordered_base & other)
```

AST · строки 283–296

```
284 Инициализирует — : my_size(other.my_size.load(std::memory_order_relaxed)), my_bucket_count(other.my_bucket_count.load(std::memory_order_relaxed)), my_max_load_factor(other.my_max_load_factor), my_hash_compare(other.my_hash_compare), my_head(other.my_head.order_key()), my_segments(other.my_segments)
291 Вызывает try_call( [&] { internal_copy(other); } ).on_exception( [&] { clear(); })
```

<a id="sym-1832286"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 291 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880202
```

Лямбда AST · строки 291–293

```
291 Захват лямбды — [&]
292 Вызывает internal_copy(other)
```

<a id="sym-1832287"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 293 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880302
```

Лямбда AST · строки 293–295

```
293 Захват лямбды — [&]
294 Вызывает clear()
```

<a id="sym-1832288"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 298 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(const concurrent_unordered_base & other,const allocator_type & alloc)
```

AST · строки 298–311

```
299 Инициализирует — : my_size(other.my_size.load(std::memory_order_relaxed)), my_bucket_count(other.my_bucket_count.load(std::memory_order_relaxed)), my_max_load_factor(other.my_max_load_factor), my_hash_compare(other.my_hash_compare), my_head(other.my_head.order_key()), my_segments(other.my_segments, alloc)
306 Вызывает try_call( [&] { internal_copy(other); } ).on_exception( [&] { clear(); })
```

<a id="sym-1832289"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 306 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880402
```

Лямбда AST · строки 306–308

```
306 Захват лямбды — [&]
307 Вызывает internal_copy(other)
```

<a id="sym-1832290"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 308 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base::__anon2c5f43880502
```

Лямбда AST · строки 308–310

```
308 Захват лямбды — [&]
309 Вызывает clear()
```

<a id="sym-1832291"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 313 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(concurrent_unordered_base && other)
```

AST · строки 313–322

```
314 Инициализирует — : my_size(other.my_size.load(std::memory_order_relaxed)), my_bucket_count(other.my_bucket_count.load(std::memory_order_relaxed)), my_max_load_factor(std::move(other.my_max_load_factor)), my_hash_compare(std::move(other.my_hash_compare)), my_head(other.my_head.order_key()), my_segments(std::move(other.my_segments))
321 Вызывает move_content(std::move(other))
```

<a id="sym-1832292"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 324 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(concurrent_unordered_base && other,const allocator_type & alloc)
```

AST · строки 324–334

```
325 Инициализирует — : my_size(other.my_size.load(std::memory_order_relaxed)), my_bucket_count(other.my_bucket_count.load(std::memory_order_relaxed)), my_max_load_factor(std::move(other.my_max_load_factor)), my_hash_compare(std::move(other.my_hash_compare)), my_head(other.my_head.order_key()), my_segments(std::move(other.my_segments), alloc)
332 Операция — using is_always_equal = typename allocator_traits_type::is_always_equal;
333 Вызывает internal_move_construct_with_allocator(std::move(other), alloc, is_always_equal())
```

<a id="sym-1832293"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 336 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(std::initializer_list<value_type> init,size_type bucket_count=initial_bucket_count,const hasher & hash=hasher (),const key_equal & equal=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 336–340

```
340 Инициализирует — : concurrent_unordered_base(init.begin(), init.end(), bucket_count, hash, equal, alloc)
340 Пустое тело функции.
```

<a id="sym-1832294"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 342 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(std::initializer_list<value_type> init,size_type bucket_count,const allocator_type & alloc)
```

AST · строки 342–344

```
344 Инициализирует — : concurrent_unordered_base(init, bucket_count, hasher(), key_equal(), alloc)
344 Пустое тело функции.
```

<a id="sym-1832295"></a>

## tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 346 · function

```
tbb::detail::d2::concurrent_unordered_base::concurrent_unordered_base(std::initializer_list<value_type> init,size_type bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 346–348

```
348 Инициализирует — : concurrent_unordered_base(init, bucket_count, hash, key_equal(), alloc)
348 Пустое тело функции.
```

<a id="sym-1832296"></a>

## tbb::detail::d2::concurrent_unordered_base::~concurrent_unordered_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 350 · function

```
tbb::detail::d2::concurrent_unordered_base::~concurrent_unordered_base()
```

Передаёт управление internal_clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 350–352

```
351 Вызывает internal_clear()
```

<a id="sym-1832297"></a>

## tbb::detail::d2::concurrent_unordered_base::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 354 · function

```
concurrent_unordered_base & tbb::detail::d2::concurrent_unordered_base::operator =(const concurrent_unordered_base & other)
```

Границы Ctags · строки 354–365

```
355 Если (this != &other)
356   Вызывает clear()
357   Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
358   Вызывает my_bucket_count.store(other.my_bucket_count.load(std::memory_order_relaxed), std::memory_order_relaxed)
359   Записывает в my_max_load_factor значение other.my_max_load_factor
360   Записывает в my_hash_compare значение other.my_hash_compare
361   Записывает в my_segments значение other.my_segments
362   Вызывает internal_copy(other)
364 Возвращает *this
```

<a id="sym-1832298"></a>

## tbb::detail::d2::concurrent_unordered_base::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 367 · function

```
concurrent_unordered_base & tbb::detail::d2::concurrent_unordered_base::operator =(concurrent_unordered_base && other)
```

Границы Ctags · строки 367–381

```
368 Если (this != &other)
369   Вызывает clear()
370   Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
371   Вызывает my_bucket_count.store(other.my_bucket_count.load(std::memory_order_relaxed), std::memory_order_relaxed)
372   Записывает в my_max_load_factor значение std::move(other.my_max_load_factor)
373   Записывает в my_hash_compare значение std::move(other.my_hash_compare)
374   Записывает в my_segments значение std::move(other.my_segments)
376   Операция — using pocma_type = typename allocator_traits_type::propagate_on_container_move_assignment;
377   Операция — using is_always_equal = typename allocator_traits_type::is_always_equal;
378   Вызывает internal_move_assign(std::move(other), tbb::detail::disjunction<pocma_type, is_always_equal>())
380 Возвращает *this
```

<a id="sym-1832299"></a>

## tbb::detail::d2::concurrent_unordered_base::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 383 · function

```
concurrent_unordered_base & tbb::detail::d2::concurrent_unordered_base::operator =(std::initializer_list<value_type> init)
```

Границы Ctags · строки 383–387

```
384 Вызывает clear()
385 Вызывает insert(init)
386 Возвращает *this
```

<a id="sym-1832300"></a>

## tbb::detail::d2::concurrent_unordered_base::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 389 · function

```
void tbb::detail::d2::concurrent_unordered_base::swap(concurrent_unordered_base & other)
```

AST · строки 389–395

```
390 Если (this != &other)
391   Операция — using pocs_type = typename allocator_traits_type::propagate_on_container_swap;
392   Операция — using is_always_equal = typename allocator_traits_type::is_always_equal;
393   Вызывает internal_swap(other, tbb::detail::disjunction<pocs_type, is_always_equal>())
```

<a id="sym-1832301"></a>

## tbb::detail::d2::concurrent_unordered_base::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 397 · function

```
allocator_type tbb::detail::d2::concurrent_unordered_base::get_allocator() const
```

Возвращает результат my_segments.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает my_segments.get_allocator()
```

<a id="sym-1832302"></a>

## tbb::detail::d2::concurrent_unordered_base::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 399 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::begin()
```

AST · строки 399–399

```
399 Возвращает iterator(first_value_node(&my_head))
```

<a id="sym-1832303"></a>

## tbb::detail::d2::concurrent_unordered_base::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 400 · function

```
const_iterator tbb::detail::d2::concurrent_unordered_base::begin() const
```

AST · строки 400–400

```
400 Возвращает const_iterator(first_value_node(const_cast<node_ptr>(&my_head)))
```

<a id="sym-1832304"></a>

## tbb::detail::d2::concurrent_unordered_base::cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 401 · function

```
const_iterator tbb::detail::d2::concurrent_unordered_base::cbegin() const
```

AST · строки 401–401

```
401 Возвращает const_iterator(first_value_node(const_cast<node_ptr>(&my_head)))
```

<a id="sym-1832305"></a>

## tbb::detail::d2::concurrent_unordered_base::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 403 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::end()
```

Возвращает результат iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает iterator(nullptr)
```

<a id="sym-1832306"></a>

## tbb::detail::d2::concurrent_unordered_base::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 404 · function

```
const_iterator tbb::detail::d2::concurrent_unordered_base::end() const
```

Возвращает результат const_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает const_iterator(nullptr)
```

<a id="sym-1832307"></a>

## tbb::detail::d2::concurrent_unordered_base::cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 405 · function

```
const_iterator tbb::detail::d2::concurrent_unordered_base::cend() const
```

Возвращает результат const_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает const_iterator(nullptr)
```

<a id="sym-1832308"></a>

## tbb::detail::d2::concurrent_unordered_base::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 407 · function

```
__TBB_nodiscard bool tbb::detail::d2::concurrent_unordered_base::empty() const
```

AST · строки 407–407

```
407 Возвращает size() == 0
```

<a id="sym-1832309"></a>

## tbb::detail::d2::concurrent_unordered_base::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 408 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::size() const
```

Возвращает результат my_size.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает my_size.load(std::memory_order_relaxed)
```

<a id="sym-1832310"></a>

## tbb::detail::d2::concurrent_unordered_base::max_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 409 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::max_size() const
```

AST · строки 409–409

```
409 Возвращает allocator_traits_type::max_size(get_allocator())
```

<a id="sym-1832311"></a>

## tbb::detail::d2::concurrent_unordered_base::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 411 · function

```
void tbb::detail::d2::concurrent_unordered_base::clear()
```

Передаёт управление internal_clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–413

```
412 Вызывает internal_clear()
```

<a id="sym-1832312"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 415 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_unordered_base::insert(const value_type & value)
```

Возвращает результат internal_insert_value с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–417

```
416 Возвращает internal_insert_value(value)
```

<a id="sym-1832313"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 419 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_unordered_base::insert(value_type && value)
```

AST · строки 419–421

```
420 Возвращает internal_insert_value(std::move(value))
```

<a id="sym-1832314"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 423 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::insert(const_iterator,const value_type & value)
```

AST · строки 423–426

```
425 Возвращает insert(value).first
```

<a id="sym-1832315"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 428 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::insert(const_iterator,value_type && value)
```

AST · строки 428–431

```
430 Возвращает insert(std::move(value)).first
```

<a id="sym-1832316"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 434 · function

```
void tbb::detail::d2::concurrent_unordered_base::insert(InputIterator first,InputIterator last)
```

AST · строки 434–438

```
435 Цикл — for (; first != last; ++first)
436   Вызывает insert(*first)
```

<a id="sym-1832317"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 440 · function

```
void tbb::detail::d2::concurrent_unordered_base::insert(std::initializer_list<value_type> init)
```

AST · строки 440–442

```
441 Вызывает insert(init.begin(), init.end())
```

<a id="sym-1832318"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 444 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_unordered_base::insert(node_type && nh)
```

AST · строки 444–461

```
445 Если (!nh.empty())
446   Объявляет — value_node_ptr insert_node = d1::node_handle_accessor::get_node_ptr(nh);
447   Объявляет — auto init_node = [&insert_node]( sokey_type order_key )->value_node_ptr { insert_node->init(order_key); return insert_node; };
451   Объявляет — auto insert_result = internal_insert(insert_node->value(), init_node);
452   Если (insert_result.inserted)
454     Вызывает __TBB_ASSERT(insert_result.remaining_node == nullptr, "internal_insert_node should not return the remaining node if the insertion succeeded")
456     Вызывает d1::node_handle_accessor::deactivate(nh)
458   Возвращает { iterator(insert_result.node_with_equal_key), insert_result.inserted }
460 Возвращает {end(), false}
```

<a id="sym-1832319"></a>

## tbb::detail::d2::concurrent_unordered_base::insert::__anon2c5f43880602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 447 · function

```
value_node_ptr tbb::detail::d2::concurrent_unordered_base::insert::__anon2c5f43880602( sokey_type order_key )
```

Лямбда AST · строки 447–450

```
447 Захват лямбды — [&insert_node]
448 Вызывает insert_node->init(order_key)
449 Возвращает insert_node
```

<a id="sym-1832320"></a>

## tbb::detail::d2::concurrent_unordered_base::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 463 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::insert(const_iterator,node_type && nh)
```

AST · строки 463–466

```
465 Возвращает insert(std::move(nh)).first
```

<a id="sym-1832321"></a>

## tbb::detail::d2::concurrent_unordered_base::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 469 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_unordered_base::emplace(Args &&...args)
```

AST · строки 469–488

```
472 Объявляет — value_node_ptr insert_node = create_node(0, std::forward<Args>(args)...);
474 Объявляет — auto init_node = [&insert_node]( sokey_type order_key )->value_node_ptr { insert_node->init(order_key); return insert_node; };
479 Объявляет — auto insert_result = internal_insert(insert_node->value(), init_node);
481 Если (!insert_result.inserted)
483   Вызывает insert_node->init(split_order_key_regular(1))
484   Вызывает destroy_node(insert_node)
487 Возвращает { iterator(insert_result.node_with_equal_key), insert_result.inserted }
```

<a id="sym-1832322"></a>

## tbb::detail::d2::concurrent_unordered_base::emplace::__anon2c5f43880702

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 474 · function

```
value_node_ptr tbb::detail::d2::concurrent_unordered_base::emplace::__anon2c5f43880702( sokey_type order_key )
```

Лямбда AST · строки 474–477

```
474 Захват лямбды — [&insert_node]
475 Вызывает insert_node->init(order_key)
476 Возвращает insert_node
```

<a id="sym-1832323"></a>

## tbb::detail::d2::concurrent_unordered_base::emplace_hint

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 491 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 491–494

```
493 Возвращает emplace(std::forward<Args>(args)...).first
```

<a id="sym-1832324"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 496 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::unsafe_erase(const_iterator pos)
```

AST · строки 496–498

```
497 Возвращает iterator(first_value_node(internal_erase(pos.get_node_ptr())))
```

<a id="sym-1832325"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 500 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::unsafe_erase(iterator pos)
```

AST · строки 500–502

```
501 Возвращает iterator(first_value_node(internal_erase(pos.get_node_ptr())))
```

<a id="sym-1832326"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 504 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::unsafe_erase(const_iterator first,const_iterator last)
```

AST · строки 504–509

```
505 Цикл с условием — while(first != last)
506   Записывает в first значение unsafe_erase(first)
508 Возвращает iterator(first.get_node_ptr())
```

<a id="sym-1832327"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 511 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::unsafe_erase(const key_type & key)
```

Возвращает результат internal_erase_by_key с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–513

```
512 Возвращает internal_erase_by_key(key)
```

<a id="sym-1832328"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 519 · function

```
tbb::detail::d2::concurrent_unordered_base::unsafe_erase(const K & key)
```

Возвращает результат internal_erase_by_key с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 519–522

```
521 Возвращает internal_erase_by_key(key)
```

<a id="sym-1832329"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 524 · function

```
node_type tbb::detail::d2::concurrent_unordered_base::unsafe_extract(const_iterator pos)
```

AST · строки 524–527

```
525 Вызывает internal_extract(pos.get_node_ptr())
526 Возвращает d1::node_handle_accessor::construct<node_type>(pos.get_node_ptr())
```

<a id="sym-1832330"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 529 · function

```
node_type tbb::detail::d2::concurrent_unordered_base::unsafe_extract(iterator pos)
```

AST · строки 529–532

```
530 Вызывает internal_extract(pos.get_node_ptr())
531 Возвращает d1::node_handle_accessor::construct<node_type>(pos.get_node_ptr())
```

<a id="sym-1832331"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 534 · function

```
node_type tbb::detail::d2::concurrent_unordered_base::unsafe_extract(const key_type & key)
```

AST · строки 534–537

```
535 Объявляет — iterator item = find(key);
536 Возвращает item == end() ? node_type() : unsafe_extract(item)
```

<a id="sym-1832332"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 543 · function

```
tbb::detail::d2::concurrent_unordered_base::unsafe_extract(const K & key)
```

Границы Ctags · строки 543–547

```
545 Объявляет — iterator item = find(key);
546 Возвращает item == end() ? node_type() : unsafe_extract(item)
```

<a id="sym-1832333"></a>

## tbb::detail::d2::concurrent_unordered_base::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 550 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::find(const key_type & key)
```

AST · строки 550–553

```
551 Объявляет — value_node_ptr result = internal_find(key);
552 Возвращает result == nullptr ? end() : iterator(result)
```

<a id="sym-1832334"></a>

## tbb::detail::d2::concurrent_unordered_base::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 555 · function

```
const_iterator tbb::detail::d2::concurrent_unordered_base::find(const key_type & key) const
```

AST · строки 555–558

```
556 Объявляет — value_node_ptr result = const_cast<self_type*>(this)->internal_find(key);
557 Возвращает result == nullptr ? end() : const_iterator(result)
```

<a id="sym-1832335"></a>

## tbb::detail::d2::concurrent_unordered_base::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 561 · function

```
std::enable_if<is_transparent<K>::value,iterator>::type tbb::detail::d2::concurrent_unordered_base::find(const K & key)
```

AST · строки 561–564

```
562 Объявляет — value_node_ptr result = internal_find(key);
563 Возвращает result == nullptr ? end() : iterator(result)
```

<a id="sym-1832336"></a>

## tbb::detail::d2::concurrent_unordered_base::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 567 · function

```
std::enable_if<is_transparent<K>::value,const_iterator>::type tbb::detail::d2::concurrent_unordered_base::find(const K & key) const
```

AST · строки 567–570

```
568 Объявляет — value_node_ptr result = const_cast<self_type*>(this)->internal_find(key);
569 Возвращает result == nullptr ? end() : const_iterator(result)
```

<a id="sym-1832337"></a>

## tbb::detail::d2::concurrent_unordered_base::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 572 · function

```
std::pair<iterator,iterator> tbb::detail::d2::concurrent_unordered_base::equal_range(const key_type & key)
```

AST · строки 572–575

```
573 Объявляет — auto result = internal_equal_range(key);
574 Возвращает std::make_pair(iterator(result.first), iterator(result.second))
```

<a id="sym-1832338"></a>

## tbb::detail::d2::concurrent_unordered_base::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 577 · function

```
std::pair<const_iterator,const_iterator> tbb::detail::d2::concurrent_unordered_base::equal_range(const key_type & key) const
```

AST · строки 577–580

```
578 Объявляет — auto result = const_cast<self_type*>(this)->internal_equal_range(key);
579 Возвращает std::make_pair(const_iterator(result.first), const_iterator(result.second))
```

<a id="sym-1832339"></a>

## tbb::detail::d2::concurrent_unordered_base::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 583 · function

```
std::enable_if<is_transparent<K>::value,std::pair<iterator,iterator>>::type tbb::detail::d2::concurrent_unordered_base::equal_range(const K & key)
```

AST · строки 583–586

```
584 Объявляет — auto result = internal_equal_range(key);
585 Возвращает std::make_pair(iterator(result.first), iterator(result.second))
```

<a id="sym-1832340"></a>

## tbb::detail::d2::concurrent_unordered_base::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 589 · function

```
std::enable_if<is_transparent<K>::value,std::pair<const_iterator,const_iterator>>::type tbb::detail::d2::concurrent_unordered_base::equal_range(const K & key) const
```

AST · строки 589–592

```
590 Объявляет — auto result = const_cast<self_type*>(this)->internal_equal_range(key);
591 Возвращает std::make_pair(iterator(result.first), iterator(result.second))
```

<a id="sym-1832341"></a>

## tbb::detail::d2::concurrent_unordered_base::count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 594 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::count(const key_type & key) const
```

Возвращает результат internal_count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–596

```
595 Возвращает internal_count(key)
```

<a id="sym-1832342"></a>

## tbb::detail::d2::concurrent_unordered_base::count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 599 · function

```
std::enable_if<is_transparent<K>::value,size_type>::type tbb::detail::d2::concurrent_unordered_base::count(const K & key) const
```

Возвращает результат internal_count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–601

```
600 Возвращает internal_count(key)
```

<a id="sym-1832343"></a>

## tbb::detail::d2::concurrent_unordered_base::contains

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 603 · function

```
bool tbb::detail::d2::concurrent_unordered_base::contains(const key_type & key) const
```

AST · строки 603–605

```
604 Возвращает find(key) != end()
```

<a id="sym-1832344"></a>

## tbb::detail::d2::concurrent_unordered_base::contains

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 608 · function

```
std::enable_if<is_transparent<K>::value,bool>::type tbb::detail::d2::concurrent_unordered_base::contains(const K & key) const
```

AST · строки 608–610

```
609 Возвращает find(key) != end()
```

<a id="sym-1832345"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 613 · function

```
local_iterator tbb::detail::d2::concurrent_unordered_base::unsafe_begin(size_type n)
```

AST · строки 613–615

```
614 Возвращает local_iterator(first_value_node(get_bucket(n)))
```

<a id="sym-1832346"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 617 · function

```
const_local_iterator tbb::detail::d2::concurrent_unordered_base::unsafe_begin(size_type n) const
```

AST · строки 617–620

```
618 Объявляет — auto bucket_begin = first_value_node(const_cast<self_type*>(this)->get_bucket(n));
619 Возвращает const_local_iterator(bucket_begin)
```

<a id="sym-1832347"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 622 · function

```
const_local_iterator tbb::detail::d2::concurrent_unordered_base::unsafe_cbegin(size_type n) const
```

AST · строки 622–625

```
623 Объявляет — auto bucket_begin = first_value_node(const_cast<self_type*>(this)->get_bucket(n));
624 Возвращает const_local_iterator(bucket_begin)
```

<a id="sym-1832348"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 627 · function

```
local_iterator tbb::detail::d2::concurrent_unordered_base::unsafe_end(size_type n)
```

AST · строки 627–630

```
628 Объявляет — size_type bucket_count = my_bucket_count.load(std::memory_order_relaxed);
629 Возвращает n != bucket_count - 1 ? unsafe_begin(get_next_bucket_index(n)) : local_iterator(nullptr)
```

<a id="sym-1832349"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 632 · function

```
const_local_iterator tbb::detail::d2::concurrent_unordered_base::unsafe_end(size_type n) const
```

AST · строки 632–635

```
633 Объявляет — size_type bucket_count = my_bucket_count.load(std::memory_order_relaxed);
634 Возвращает n != bucket_count - 1 ? unsafe_begin(get_next_bucket_index(n)) : const_local_iterator(nullptr)
```

<a id="sym-1832350"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 637 · function

```
const_local_iterator tbb::detail::d2::concurrent_unordered_base::unsafe_cend(size_type n) const
```

AST · строки 637–640

```
638 Объявляет — size_type bucket_count = my_bucket_count.load(std::memory_order_relaxed);
639 Возвращает n != bucket_count - 1 ? unsafe_begin(get_next_bucket_index(n)) : const_local_iterator(nullptr)
```

<a id="sym-1832351"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_bucket_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 642 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::unsafe_bucket_count() const
```

Возвращает результат my_bucket_count.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает my_bucket_count.load(std::memory_order_relaxed)
```

<a id="sym-1832352"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_max_bucket_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 644 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::unsafe_max_bucket_count() const
```

Возвращает результат max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–646

```
645 Возвращает max_size()
```

<a id="sym-1832353"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_bucket_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 648 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::unsafe_bucket_size(size_type n) const
```

AST · строки 648–650

```
649 Возвращает size_type(std::distance(unsafe_begin(n), unsafe_end(n)))
```

<a id="sym-1832354"></a>

## tbb::detail::d2::concurrent_unordered_base::unsafe_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 652 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::unsafe_bucket(const key_type & key) const
```

AST · строки 652–654

```
653 Возвращает my_hash_compare(key) % my_bucket_count.load(std::memory_order_relaxed)
```

<a id="sym-1832355"></a>

## tbb::detail::d2::concurrent_unordered_base::load_factor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 657 · function

```
float tbb::detail::d2::concurrent_unordered_base::load_factor() const
```

AST · строки 657–659

```
658 Возвращает float(size() / float(my_bucket_count.load(std::memory_order_acquire)))
```

<a id="sym-1832356"></a>

## tbb::detail::d2::concurrent_unordered_base::max_load_factor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 661 · function

```
float tbb::detail::d2::concurrent_unordered_base::max_load_factor() const
```

AST · строки 661–661

```
661 Возвращает my_max_load_factor
```

<a id="sym-1832357"></a>

## tbb::detail::d2::concurrent_unordered_base::max_load_factor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 663 · function

```
void tbb::detail::d2::concurrent_unordered_base::max_load_factor(float mlf)
```

AST · строки 663–668

```
664 Если (mlf != mlf || mlf < 0)
665   Вызывает tbb::detail::throw_exception(exception_id::invalid_load_factor)
667 Записывает в my_max_load_factor значение mlf
```

<a id="sym-1832358"></a>

## tbb::detail::d2::concurrent_unordered_base::rehash

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 670 · function

```
void tbb::detail::d2::concurrent_unordered_base::rehash(size_type bucket_count)
```

AST · строки 670–676

```
671 Объявляет — size_type current_bucket_count = my_bucket_count.load(std::memory_order_acquire);
672 Если (current_bucket_count < bucket_count)
674   Вызывает my_bucket_count.compare_exchange_strong(current_bucket_count, round_up_to_power_of_two(bucket_count))
```

<a id="sym-1832359"></a>

## tbb::detail::d2::concurrent_unordered_base::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 678 · function

```
void tbb::detail::d2::concurrent_unordered_base::reserve(size_type elements_count)
```

AST · строки 678–693

```
679 Объявляет — size_type current_bucket_count = my_bucket_count.load(std::memory_order_acquire);
680 Объявляет — size_type necessary_bucket_count = current_bucket_count;
685 Цикл с условием — while (necessary_bucket_count * max_load_factor() < elements_count)
686   Обновляет necessary_bucket_count операцией <<= с 1
689 Цикл с условием — while (!my_bucket_count.compare_exchange_strong(current_bucket_count, necessary_bucket_count))
690   Если (current_bucket_count >= necessary_bucket_count)
691     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832360"></a>

## tbb::detail::d2::concurrent_unordered_base::hash_function

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 696 · function

```
hasher tbb::detail::d2::concurrent_unordered_base::hash_function() const
```

Возвращает результат my_hash_compare.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–696

```
696 Возвращает my_hash_compare.hash_function()
```

<a id="sym-1832361"></a>

## tbb::detail::d2::concurrent_unordered_base::key_eq

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 697 · function

```
key_equal tbb::detail::d2::concurrent_unordered_base::key_eq() const
```

Возвращает результат my_hash_compare.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–697

```
697 Возвращает my_hash_compare.key_eq()
```

<a id="sym-1832362"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 712 · function

```
bool tbb::detail::d2::concurrent_unordered_base::const_range_type::empty() const
```

Результат определяет оператор == для левого операнда my_begin_node и правого операнда my_end_node.

AST · строки 712–712

```
712 Возвращает my_begin_node == my_end_node
```

<a id="sym-1832363"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 714 · function

```
bool tbb::detail::d2::concurrent_unordered_base::const_range_type::is_divisible() const
```

Результат определяет оператор != для левого операнда my_midpoint_node и правого операнда my_end_node.

AST · строки 714–716

```
715 Возвращает my_midpoint_node != my_end_node
```

<a id="sym-1832364"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::grainsize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 718 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::const_range_type::grainsize() const
```

AST · строки 718–718

```
718 Возвращает 1
```

<a id="sym-1832365"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::const_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 720 · function

```
tbb::detail::d2::concurrent_unordered_base::const_range_type::const_range_type(const_range_type & range,split)
```

AST · строки 720–730

```
721 Инициализирует — : my_instance(range.my_instance), my_begin_node(range.my_midpoint_node), my_end_node(range.my_end_node)
725 Записывает в range.my_end_node значение my_begin_node
726 Вызывает __TBB_ASSERT(!empty(), "Splitting despite the range is not divisible")
727 Вызывает __TBB_ASSERT(!range.empty(), "Splitting despite the range is not divisible")
728 Вызывает set_midpoint()
729 Вызывает range.set_midpoint()
```

<a id="sym-1832366"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 732 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::const_range_type::begin() const
```

AST · строки 732–732

```
732 Возвращает iterator(my_instance.first_value_node(my_begin_node))
```

<a id="sym-1832367"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 733 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::const_range_type::end() const
```

AST · строки 733–733

```
733 Возвращает iterator(my_instance.first_value_node(my_end_node))
```

<a id="sym-1832368"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::const_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 735 · function

```
tbb::detail::d2::concurrent_unordered_base::const_range_type::const_range_type(const concurrent_unordered_base & table)
```

AST · строки 735–739

```
736 Инициализирует — : my_instance(table), my_begin_node(my_instance.first_value_node(const_cast<node_ptr>(&table.my_head))), my_end_node(nullptr)
738 Вызывает set_midpoint()
```

<a id="sym-1832369"></a>

## tbb::detail::d2::concurrent_unordered_base::const_range_type::set_midpoint

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 741 · function

```
void tbb::detail::d2::concurrent_unordered_base::const_range_type::set_midpoint() const
```

AST · строки 741–763

```
742 Если (empty())
743   Записывает в my_midpoint_node значение my_end_node
744 Иначе
745   Объявляет — sokey_type invalid_key = ~sokey_type(0);
746   Объявляет — sokey_type begin_key = my_begin_node != nullptr ? my_begin_node->order_key() : invalid_key;
747   Объявляет — sokey_type end_key = my_end_node != nullptr ? my_end_node->order_key() : invalid_key;
749   Объявляет — size_type mid_bucket = reverse_bits(begin_key + (end_key - begin_key) / 2) % my_instance.my_bucket_count.load(std::memory_order_relaxed);
751   Цикл с условием — while( my_instance.my_segments[mid_bucket].load(std::memory_order_relaxed) == nullptr)
752     Записывает в mid_bucket значение my_instance.get_parent(mid_bucket)
754   Если (reverse_bits(mid_bucket) > begin_key)
756     Записывает в my_midpoint_node значение my_instance.first_value_node( my_instance.my_segments[mid_bucket].load(std::memory_order_relaxed))
758   Иначе
760     Записывает в my_midpoint_node значение my_end_node
```

<a id="sym-1832370"></a>

## tbb::detail::d2::concurrent_unordered_base::range_type::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 771 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::range_type::begin() const
```

AST · строки 771–771

```
771 Возвращает iterator(const_range_type::begin().get_node_ptr())
```

<a id="sym-1832371"></a>

## tbb::detail::d2::concurrent_unordered_base::range_type::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 772 · function

```
iterator tbb::detail::d2::concurrent_unordered_base::range_type::end() const
```

AST · строки 772–772

```
772 Возвращает iterator(const_range_type::end().get_node_ptr())
```

<a id="sym-1832372"></a>

## tbb::detail::d2::concurrent_unordered_base::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 776 · function

```
range_type tbb::detail::d2::concurrent_unordered_base::range()
```

Возвращает результат range_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–778

```
777 Возвращает range_type(*this)
```

<a id="sym-1832373"></a>

## tbb::detail::d2::concurrent_unordered_base::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 780 · function

```
const_range_type tbb::detail::d2::concurrent_unordered_base::range() const
```

Возвращает результат const_range_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–782

```
781 Возвращает const_range_type(*this)
```

<a id="sym-1832374"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 813 · function

```
tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table(const base_allocator_type & alloc=base_allocator_type ())
```

AST · строки 813–814

```
814 Инициализирует — : base_type(alloc)
814 Пустое тело функции.
```

<a id="sym-1832375"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 816 · prototype

```
tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table(const unordered_segment_table &)
```

Явное объявление · строки 816–816

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832376"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 818 · function

```
tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table(const unordered_segment_table & other,const base_allocator_type & alloc)
```

AST · строки 818–819

```
819 Инициализирует — : base_type(other, alloc)
819 Пустое тело функции.
```

<a id="sym-1832377"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 821 · prototype

```
tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table(unordered_segment_table &&)
```

Явное объявление · строки 821–821

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1832378"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 823 · function

```
tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::unordered_segment_table(unordered_segment_table && other,const base_allocator_type & alloc)
```

AST · строки 823–824

```
824 Инициализирует — : base_type(std::move(other), alloc)
824 Пустое тело функции.
```

<a id="sym-1832379"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 826 · prototype

```
unordered_segment_table & tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::operator =(const unordered_segment_table &)
```

Явное объявление · строки 826–826

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1832380"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 828 · prototype

```
unordered_segment_table & tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::operator =(unordered_segment_table &&)
```

Явное объявление · строки 828–828

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1832381"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::create_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 830 · function

```
segment_type tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::create_segment(typename base_type::segment_table_type,typename base_type::segment_index_type segment_index,size_type)
```

AST · строки 830–838

```
831 Объявляет — segment_allocator_type alloc(this->get_allocator());
832 Объявляет — size_type seg_size = this->segment_size(segment_index);
833 Объявляет — segment_type new_segment = segment_allocator_traits::allocate(alloc, seg_size);
834 Цикл — for (size_type i = 0; i != seg_size; ++i)
835   Вызывает segment_allocator_traits::construct(alloc, new_segment + i, nullptr)
837 Возвращает new_segment
```

<a id="sym-1832382"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::nullify_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 840 · function

```
segment_type tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::nullify_segment(typename base_type::segment_table_type table,size_type segment_index)
```

AST · строки 840–844

```
841 Объявляет — segment_type target_segment = table[segment_index].load(std::memory_order_relaxed);
842 Вызывает table[segment_index].store(nullptr, std::memory_order_relaxed)
843 Возвращает target_segment
```

<a id="sym-1832383"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::deallocate_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 848 · function

```
void tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::deallocate_segment(segment_type address,size_type index)
```

Передаёт управление destroy_segment с аргументами address, index. Сам вызов записан как отдельная инструкция.

AST · строки 848–850

```
849 Вызывает destroy_segment(address, index)
```

<a id="sym-1832384"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::destroy_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 852 · function

```
void tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::destroy_segment(segment_type address,size_type index)
```

AST · строки 852–858

```
853 Объявляет — segment_allocator_type alloc(this->get_allocator());
854 Цикл — for (size_type i = 0; i != this->segment_size(index); ++i)
855   Вызывает segment_allocator_traits::destroy(alloc, address + i)
857 Вызывает segment_allocator_traits::deallocate(alloc, address, this->segment_size(index))
```

<a id="sym-1832385"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::copy_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 861 · function

```
void tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::copy_segment(size_type index,segment_type,segment_type to)
```

AST · строки 861–872

```
862 Если (index == 0)
866   Вызывает to[1].store(nullptr, std::memory_order_relaxed)
867 Иначе
868   Цикл — for (size_type i = 0; i != this->segment_size(index); ++i)
869     Вызывает to[i].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1832386"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::move_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 874 · function

```
void tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::move_segment(size_type index,segment_type from,segment_type to)
```

AST · строки 874–886

```
875 Если (index == 0)
879   Вызывает to[1].store(from[1].load(std::memory_order_relaxed), std::memory_order_relaxed)
880 Иначе
881   Цикл — for (size_type i = 0; i != this->segment_size(index); ++i)
882     Вызывает to[i].store(from[i].load(std::memory_order_relaxed), std::memory_order_relaxed)
883     Вызывает from[i].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1832387"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::allocate_long_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 889 · function

```
base_type::segment_table_type tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::allocate_long_table(const typename base_type::atomic_segment *,size_type)
```

AST · строки 889–893

```
890 Вызывает __TBB_ASSERT(false, "This method should never been called")
892 Возвращает nullptr
```

<a id="sym-1832388"></a>

## tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::destroy_elements

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 897 · function

```
void tbb::detail::d2::concurrent_unordered_base::unordered_segment_table::destroy_elements()
```

AST · строки 897–897

```
897 Пустое тело функции.
```

<a id="sym-1832389"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 900 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_clear()
```

AST · строки 900–915

```
902 Объявляет — node_ptr next = my_head.next();
903 Объявляет — node_ptr curr = next;
905 Вызывает my_head.set_next(nullptr)
907 Цикл с условием — while (curr != nullptr)
908   Записывает в next значение curr->next()
909   Вызывает destroy_node(curr)
910   Записывает в curr значение next
913 Вызывает my_size.store(0, std::memory_order_relaxed)
914 Вызывает my_segments.clear()
```

<a id="sym-1832390"></a>

## tbb::detail::d2::concurrent_unordered_base::destroy_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 917 · function

```
void tbb::detail::d2::concurrent_unordered_base::destroy_node(node_ptr node)
```

AST с фрагментами · строки 917–938

```
918 Если (node->is_dummy())
919   Объявляет — node_allocator_type dummy_node_allocator(my_segments.get_allocator());
921   Вызывает node_allocator_traits::destroy(dummy_node_allocator, node)
923   Вызывает node_allocator_traits::deallocate(dummy_node_allocator, node, 1)
924 Иначе
926   Ветка препроцессора — #if (__TBB_GCC_VERSION >= 110100 && __TBB_GCC_VERSION < 160000 ) && !__clang__ && !__INTEL_COMPILER
927     Фрагмент с неоднозначным синтаксисом — volatile
929   Объявляет — value_node_ptr val_node = static_cast<value_node_ptr>(node);
930   Объявляет — value_node_allocator_type value_node_allocator(my_segments.get_allocator());
932   Вызывает value_node_allocator_traits::destroy(value_node_allocator, val_node->storage())
934   Вызывает value_node_allocator_traits::destroy(value_node_allocator, val_node)
936   Вызывает value_node_allocator_traits::deallocate(value_node_allocator, val_node, 1)
```

<a id="sym-1832391"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_insert_value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 954 · function

```
std::pair<iterator,bool> tbb::detail::d2::concurrent_unordered_base::internal_insert_value(ValueType && value)
```

AST · строки 954–970

```
956 Объявляет — auto create_value_node = [&value, this]( sokey_type order_key )->value_node_ptr { return create_node(order_key, std::forward<ValueType>(value)); };
960 Объявляет — auto insert_result = internal_insert(value, create_value_node);
962 Если (insert_result.remaining_node != nullptr)
964   Вызывает __TBB_ASSERT(!insert_result.inserted, "remaining_node should be nullptr if the node was successfully inserted")
966   Вызывает destroy_node(insert_result.remaining_node)
969 Возвращает { iterator(insert_result.node_with_equal_key), insert_result.inserted }
```

<a id="sym-1832392"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_insert_value::__anon2c5f43880802

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 956 · function

```
value_node_ptr tbb::detail::d2::concurrent_unordered_base::internal_insert_value::__anon2c5f43880802( sokey_type order_key )
```

Лямбда AST · строки 956–958

```
956 Захват лямбды — [&value, this]
957 Возвращает create_node(order_key, std::forward<ValueType>(value))
```

<a id="sym-1832393"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 987 · function

```
internal_insert_return_type tbb::detail::d2::concurrent_unordered_base::internal_insert(ValueType && value,CreateInsertNode create_insert_node)
```

AST · строки 987–1017

```
988 Операция — static_assert(std::is_same<typename std::decay<ValueType>::type, value_type>::value, "Incorrect type in internal_insert");
990 Объявляет — const key_type& key = traits_type::get_key(value);
991 Объявляет — sokey_type hash_key = sokey_type(my_hash_compare(key));
993 Объявляет — sokey_type order_key = split_order_key_regular(hash_key);
994 Объявляет — node_ptr prev = prepare_bucket(hash_key);
995 Вызывает __TBB_ASSERT(prev != nullptr, "Invalid head node")
997 Объявляет — auto search_result = search_after(prev, order_key, key);
999 Если (search_result.second)
1000   Возвращает internal_insert_return_type{ nullptr, search_result.first, false }
1003 Объявляет — value_node_ptr new_node = create_insert_node(order_key);
1004 Объявляет — node_ptr curr = search_result.first;
1006 Цикл с условием — while (!try_insert(prev, new_node, curr))
1007   Записывает в search_result значение search_after(prev, order_key, key)
1008   Если (search_result.second)
1009     Возвращает internal_insert_return_type{ new_node, search_result.first, false }
1011   Записывает в curr значение search_result.first
1014 Объявляет — auto sz = my_size.fetch_add(1);
1015 Вызывает adjust_table_size(sz + 1, my_bucket_count.load(std::memory_order_acquire))
1016 Возвращает internal_insert_return_type{ nullptr, static_cast<value_node_ptr>(new_node), true }
```

<a id="sym-1832394"></a>

## tbb::detail::d2::concurrent_unordered_base::search_after

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1022 · function

```
std::pair<value_node_ptr,bool> tbb::detail::d2::concurrent_unordered_base::search_after(node_ptr & prev,sokey_type order_key,const key_type & key)
```

AST · строки 1022–1039

```
1026 Объявляет — node_ptr curr = prev->next();
1028 Цикл с условием — while (curr != nullptr && (curr->order_key() < order_key || (curr->order_key() == order_key && !my_hash_compare(traits_type::get_key(static_cast<value_node_ptr>(curr)->value()), key))))
1031   Записывает в prev значение curr
1032   Записывает в curr значение curr->next()
1035 Если (curr != nullptr && curr->order_key() == order_key && !allow_multimapping)
1036   Возвращает { static_cast<value_node_ptr>(curr), true }
1038 Возвращает { static_cast<value_node_ptr>(curr), false }
```

<a id="sym-1832395"></a>

## tbb::detail::d2::concurrent_unordered_base::adjust_table_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1041 · function

```
void tbb::detail::d2::concurrent_unordered_base::adjust_table_size(size_type total_elements,size_type current_size)
```

AST · строки 1041–1047

```
1043 Если ( (float(total_elements) / float(current_size)) > my_max_load_factor )
1045   Вызывает my_bucket_count.compare_exchange_strong(current_size, 2u * current_size)
```

<a id="sym-1832396"></a>

## tbb::detail::d2::concurrent_unordered_base::insert_dummy_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1049 · function

```
node_ptr tbb::detail::d2::concurrent_unordered_base::insert_dummy_node(node_ptr parent_dummy_node,sokey_type order_key)
```

AST · строки 1049–1072

```
1050 Объявляет — node_ptr prev_node = parent_dummy_node;
1052 Объявляет — node_ptr dummy_node = create_dummy_node(order_key);
1053 Объявляет — node_ptr next_node;
1055 Тело цикла — do
1056   Записывает в next_node значение prev_node->next()
1058   Цикл с условием — while (next_node != nullptr && next_node->order_key() < order_key)
1059     Записывает в prev_node значение next_node
1060     Записывает в next_node значение next_node->next()
1063   Если (next_node != nullptr && next_node->order_key() == order_key)
1066     Вызывает destroy_node(dummy_node)
1067     Возвращает next_node
1055 Условие продолжения — (!try_insert(prev_node, dummy_node, next_node))
1071 Возвращает dummy_node
```

<a id="sym-1832397"></a>

## tbb::detail::d2::concurrent_unordered_base::try_insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1076 · function

```
bool tbb::detail::d2::concurrent_unordered_base::try_insert(node_ptr prev_node,node_ptr new_node,node_ptr current_next_node)
```

AST · строки 1076–1079

```
1077 Вызывает new_node->set_next(current_next_node)
1078 Возвращает prev_node->try_set_next(current_next_node, new_node)
```

<a id="sym-1832398"></a>

## tbb::detail::d2::concurrent_unordered_base::prepare_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1082 · function

```
node_ptr tbb::detail::d2::concurrent_unordered_base::prepare_bucket(sokey_type hash_key)
```

AST · строки 1082–1085

```
1083 Объявляет — size_type bucket = hash_key % my_bucket_count.load(std::memory_order_acquire);
1084 Возвращает get_bucket(bucket)
```

<a id="sym-1832399"></a>

## tbb::detail::d2::concurrent_unordered_base::get_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1088 · function

```
node_ptr tbb::detail::d2::concurrent_unordered_base::get_bucket(size_type bucket_index)
```

AST · строки 1088–1093

```
1089 Если (my_segments[bucket_index].load(std::memory_order_acquire) == nullptr)
1090   Вызывает init_bucket(bucket_index)
1092 Возвращает my_segments[bucket_index].load(std::memory_order_acquire)
```

<a id="sym-1832400"></a>

## tbb::detail::d2::concurrent_unordered_base::init_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1095 · function

```
void tbb::detail::d2::concurrent_unordered_base::init_bucket(size_type bucket)
```

AST · строки 1095–1119

```
1096 Если (bucket == 0)
1098   Объявляет — node_ptr disabled = nullptr;
1099   Вызывает my_segments[0].compare_exchange_strong(disabled, &my_head)
1100   Завершает вызов без значения
1103 Объявляет — size_type parent_bucket = get_parent(bucket);
1105 Цикл с условием — while (my_segments[parent_bucket].load(std::memory_order_acquire) == nullptr)
1107   Вызывает init_bucket(parent_bucket)
1110 Вызывает __TBB_ASSERT(my_segments[parent_bucket].load(std::memory_order_acquire) != nullptr, "Parent bucket should be initialized")
1111 Объявляет — node_ptr parent = my_segments[parent_bucket].load(std::memory_order_acquire);
1114 Объявляет — node_ptr dummy_node = insert_dummy_node(parent, split_order_key_dummy(bucket));
1118 Вызывает my_segments[bucket].store(dummy_node, std::memory_order_release)
```

<a id="sym-1832401"></a>

## tbb::detail::d2::concurrent_unordered_base::create_dummy_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1121 · function

```
node_ptr tbb::detail::d2::concurrent_unordered_base::create_dummy_node(sokey_type order_key)
```

AST · строки 1121–1126

```
1122 Объявляет — node_allocator_type dummy_node_allocator(my_segments.get_allocator());
1123 Объявляет — node_ptr dummy_node = node_allocator_traits::allocate(dummy_node_allocator, 1);
1124 Вызывает node_allocator_traits::construct(dummy_node_allocator, dummy_node, order_key)
1125 Возвращает dummy_node
```

<a id="sym-1832402"></a>

## tbb::detail::d2::concurrent_unordered_base::create_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1129 · function

```
value_node_ptr tbb::detail::d2::concurrent_unordered_base::create_node(sokey_type order_key,Args &&...args)
```

AST · строки 1129–1147

```
1130 Объявляет — value_node_allocator_type value_node_allocator(my_segments.get_allocator());
1132 Объявляет — value_node_ptr new_node = value_node_allocator_traits::allocate(value_node_allocator, 1);
1134 Вызывает value_node_allocator_traits::construct(value_node_allocator, new_node, order_key)
1138 Объявляет — auto value_guard = make_raii_guard([&] { value_node_allocator_traits::destroy(value_node_allocator, new_node); value_node_allocator_traits::deallocate(value_node_allocator, new_node, 1); });
1144 Вызывает value_node_allocator_traits::construct(value_node_allocator, new_node->storage(), std::forward<Args>(args)...)
1145 Вызывает value_guard.dismiss()
1146 Возвращает new_node
```

<a id="sym-1832403"></a>

## tbb::detail::d2::concurrent_unordered_base::create_node::__anon2c5f43880902

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1138 · function

```
tbb::detail::d2::concurrent_unordered_base::create_node::__anon2c5f43880902
```

Лямбда AST · строки 1138–1141

```
1138 Захват лямбды — [&]
1139 Вызывает value_node_allocator_traits::destroy(value_node_allocator, new_node)
1140 Вызывает value_node_allocator_traits::deallocate(value_node_allocator, new_node, 1)
```

<a id="sym-1832404"></a>

## tbb::detail::d2::concurrent_unordered_base::first_value_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1149 · function

```
value_node_ptr tbb::detail::d2::concurrent_unordered_base::first_value_node(node_ptr first_node) const
```

AST · строки 1149–1154

```
1150 Цикл с условием — while (first_node != nullptr && first_node->is_dummy())
1151   Записывает в first_node значение first_node->next()
1153 Возвращает static_cast<value_node_ptr>(first_node)
```

<a id="sym-1832405"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1157 · function

```
node_ptr tbb::detail::d2::concurrent_unordered_base::internal_erase(value_node_ptr node_to_erase)
```

AST · строки 1157–1163

```
1158 Вызывает __TBB_ASSERT(node_to_erase != nullptr, "Invalid iterator for erase")
1159 Объявляет — node_ptr next_node = node_to_erase->next();
1160 Вызывает internal_extract(node_to_erase)
1161 Вызывает destroy_node(node_to_erase)
1162 Возвращает next_node
```

<a id="sym-1832406"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_erase_by_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1166 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::internal_erase_by_key(const K & key)
```

AST · строки 1166–1177

```
1169 Объявляет — auto eq_range = equal_range(key);
1170 Объявляет — size_type erased_count = 0;
1172 Цикл — for (auto it = eq_range.first; it != eq_range.second;)
1173   Записывает в it значение unsafe_erase(it)
1174   Операция — ++erased_count
1176 Возвращает erased_count
```

<a id="sym-1832407"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_extract

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1180 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_extract(value_node_ptr node_to_extract)
```

AST · строки 1180–1195

```
1181 Объявляет — const key_type& key = traits_type::get_key(node_to_extract->value());
1182 Объявляет — sokey_type hash_key = sokey_type(my_hash_compare(key));
1184 Объявляет — node_ptr prev_node = prepare_bucket(hash_key);
1186 Цикл — for (node_ptr node = prev_node->next(); node != nullptr; prev_node = node, node = node->next())
1187   Если (node == node_to_extract)
1188     Вызывает unlink_node(prev_node, node, node_to_extract->next())
1189     Вызывает my_size.store(my_size.load(std::memory_order_relaxed) - 1, std::memory_order_relaxed)
1190     Завершает вызов без значения
1192   Вызывает __TBB_ASSERT(node->order_key() <= node_to_extract->order_key(), "node, which is going to be extracted should be presented in the list")
```

<a id="sym-1832408"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1199 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_merge(SourceType && source)
```

AST · строки 1199–1246

```
1200 Операция — static_assert(std::is_same<node_type, typename std::decay<SourceType>::type::node_type>::value, "Incompatible containers cannot be merged");
1203 Цикл — for (node_ptr source_prev = &source.my_head; source_prev->next() != nullptr;)
1204   Если (!source_prev->next()->is_dummy())
1205     Объявляет — value_node_ptr curr = static_cast<value_node_ptr>(source_prev->next());
1208     Если (allow_multimapping || !contains(traits_type::get_key(curr->value())))
1209       Объявляет — node_ptr next_node = curr->next();
1210       Вызывает source.unlink_node(source_prev, curr, next_node)
1213       Объявляет — sokey_type old_order_key = curr->order_key();
1217       Объявляет — node_type curr_node = d1::node_handle_accessor::construct<node_type>(curr);
1220       Если (!insert(std::move(curr_node)).second)
1221         Вызывает __TBB_ASSERT(!allow_multimapping, "Insertion should succeed for multicontainer")
1222         Вызывает __TBB_ASSERT(source_prev->next() == next_node, "Concurrent operations with the source container in merge are prohibited")
1227         Вызывает curr->init(old_order_key)
1228         Вызывает __TBB_ASSERT(old_order_key >= source_prev->order_key() && (next_node == nullptr || old_order_key <= next_node->order_key()), "Wrong nodes order in the source container")
1232         Вызывает curr->set_next(next_node)
1233         Вызывает source_prev->set_next(curr)
1234         Записывает в source_prev значение curr
1235         Вызывает d1::node_handle_accessor::deactivate(curr_node)
1236       Иначе
1237         Вызывает source.my_size.fetch_sub(1, std::memory_order_relaxed)
1239     Иначе
1240       Записывает в source_prev значение curr
1242   Иначе
1243     Записывает в source_prev значение source_prev->next()
```

<a id="sym-1832409"></a>

## tbb::detail::d2::concurrent_unordered_base::unlink_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1250 · function

```
void tbb::detail::d2::concurrent_unordered_base::unlink_node(node_ptr prev_node,node_ptr node_to_unlink,node_ptr next_node)
```

AST · строки 1250–1256

```
1251 Вызывает __TBB_ASSERT(prev_node->next() == node_to_unlink && node_to_unlink->next() == next_node, "erasing and extracting nodes from the containers are unsafe in concurrent mode")
1254 Вызывает prev_node->set_next(next_node)
1255 Вызывает node_to_unlink->set_next(nullptr)
```

<a id="sym-1832410"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1259 · function

```
value_node_ptr tbb::detail::d2::concurrent_unordered_base::internal_find(const K & key)
```

AST · строки 1259–1281

```
1260 Объявляет — sokey_type hash_key = sokey_type(my_hash_compare(key));
1261 Объявляет — sokey_type order_key = split_order_key_regular(hash_key);
1263 Объявляет — node_ptr curr = prepare_bucket(hash_key);
1265 Цикл с условием — while (curr != nullptr)
1266   Если (curr->order_key() > order_key)
1269     Возвращает nullptr
1270   Иначе
1270     Если (curr->order_key() == order_key && my_hash_compare(traits_type::get_key(static_cast<value_node_ptr>(curr)->value()), key))
1275       Возвращает static_cast<value_node_ptr>(curr)
1277   Записывает в curr значение curr->next()
1280 Возвращает nullptr
```

<a id="sym-1832411"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1284 · function

```
std::pair<value_node_ptr,value_node_ptr> tbb::detail::d2::concurrent_unordered_base::internal_equal_range(const K & key)
```

AST · строки 1284–1308

```
1285 Объявляет — sokey_type hash_key = sokey_type(my_hash_compare(key));
1286 Объявляет — sokey_type order_key = split_order_key_regular(hash_key);
1288 Объявляет — node_ptr curr = prepare_bucket(hash_key);
1290 Цикл с условием — while (curr != nullptr)
1291   Если (curr->order_key() > order_key)
1294     Возвращает std::make_pair(nullptr, nullptr)
1295   Иначе
1295     Если (curr->order_key() == order_key && my_hash_compare(traits_type::get_key(static_cast<value_node_ptr>(curr)->value()), key))
1297       Объявляет — value_node_ptr first = static_cast<value_node_ptr>(curr);
1298       Объявляет — node_ptr last = first;
1299       Тело цикла — do
1300         Записывает в last значение last->next()
1299       Условие продолжения — (allow_multimapping && last != nullptr && !last->is_dummy() && my_hash_compare(traits_type::get_key(static_cast<value_node_ptr>(last)->value()), key))
1303       Возвращает std::make_pair(first, first_value_node(last))
1305   Записывает в curr значение curr->next()
1307 Возвращает {nullptr, nullptr}
```

<a id="sym-1832412"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1311 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::internal_count(const K & key) const
```

AST · строки 1311–1319

```
1312 Если (allow_multimapping)
1314   Объявляет — auto eq_range = equal_range(key);
1315   Возвращает std::distance(eq_range.first, eq_range.second)
1316 Иначе
1317   Возвращает contains(key) ? 1 : 0
```

<a id="sym-1832413"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1321 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_copy(const concurrent_unordered_base & other)
```

AST · строки 1321–1339

```
1322 Объявляет — node_ptr last_node = &my_head;
1323 Вызывает my_segments[0].store(&my_head, std::memory_order_relaxed)
1325 Цикл — for (node_ptr node = other.my_head.next(); node != nullptr; node = node->next())
1326   Объявляет — node_ptr new_node;
1327   Если (!node->is_dummy())
1329     Записывает в new_node значение create_node(node->order_key(), static_cast<value_node_ptr>(node)->value())
1330   Иначе
1332     Записывает в new_node значение create_dummy_node(node->order_key())
1333     Вызывает my_segments[reverse_bits(node->order_key())].store(new_node, std::memory_order_relaxed)
1336   Вызывает last_node->set_next(new_node)
1337   Записывает в last_node значение new_node
```

<a id="sym-1832414"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1341 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_move(concurrent_unordered_base && other)
```

AST · строки 1341–1360

```
1342 Объявляет — node_ptr last_node = &my_head;
1343 Вызывает my_segments[0].store(&my_head, std::memory_order_relaxed)
1345 Цикл — for (node_ptr node = other.my_head.next(); node != nullptr; node = node->next())
1346   Объявляет — node_ptr new_node;
1347   Если (!node->is_dummy())
1349     Записывает в new_node значение create_node(node->order_key(), std::move(static_cast<value_node_ptr>(node)->value()))
1350   Иначе
1353     Записывает в new_node значение create_dummy_node(node->order_key())
1354     Вызывает my_segments[reverse_bits(node->order_key())].store(new_node, std::memory_order_relaxed)
1357   Вызывает last_node->set_next(new_node)
1358   Записывает в last_node значение new_node
```

<a id="sym-1832415"></a>

## tbb::detail::d2::concurrent_unordered_base::move_content

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1362 · function

```
void tbb::detail::d2::concurrent_unordered_base::move_content(concurrent_unordered_base && other)
```

AST · строки 1362–1371

```
1364 Вызывает my_head.set_next(other.my_head.next())
1365 Вызывает other.my_head.set_next(nullptr)
1366 Вызывает my_segments[0].store(&my_head, std::memory_order_relaxed)
1368 Вызывает other.my_bucket_count.store(initial_bucket_count, std::memory_order_relaxed)
1369 Записывает в other.my_max_load_factor значение initial_max_load_factor
1370 Вызывает other.my_size.store(0, std::memory_order_relaxed)
```

<a id="sym-1832416"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1373 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator(concurrent_unordered_base && other,const allocator_type &,std::true_type)
```

AST · строки 1373–1377

```
1376 Вызывает move_content(std::move(other))
```

<a id="sym-1832417"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1379 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator(concurrent_unordered_base && other,const allocator_type & alloc,std::false_type)
```

AST · строки 1379–1391

```
1382 Если (alloc == other.my_segments.get_allocator())
1383   Вызывает move_content(std::move(other))
1384 Иначе
1385   Вызывает try_call( [&] { internal_move(std::move(other)); } ).on_exception( [&] { clear(); })
```

<a id="sym-1832418"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator::__anon2c5f43880a02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1385 · function

```
tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator::__anon2c5f43880a02
```

Лямбда AST · строки 1385–1387

```
1385 Захват лямбды — [&]
1386 Вызывает internal_move(std::move(other))
```

<a id="sym-1832419"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator::__anon2c5f43880b02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1387 · function

```
tbb::detail::d2::concurrent_unordered_base::internal_move_construct_with_allocator::__anon2c5f43880b02
```

Лямбда AST · строки 1387–1389

```
1387 Захват лямбды — [&]
1388 Вызывает clear()
```

<a id="sym-1832420"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1395 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_move_assign(concurrent_unordered_base && other,std::true_type)
```

AST · строки 1395–1397

```
1396 Вызывает move_content(std::move(other))
```

<a id="sym-1832421"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1401 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_move_assign(concurrent_unordered_base && other,std::false_type)
```

AST · строки 1401–1408

```
1402 Если (my_segments.get_allocator() == other.my_segments.get_allocator())
1403   Вызывает move_content(std::move(other))
1404 Иначе
1406   Вызывает internal_move(std::move(other))
```

<a id="sym-1832422"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1410 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_swap(concurrent_unordered_base & other,std::true_type)
```

Передаёт управление internal_swap_fields с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1410–1412

```
1411 Вызывает internal_swap_fields(other)
```

<a id="sym-1832423"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1414 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_swap(concurrent_unordered_base & other,std::false_type)
```

AST · строки 1414–1418

```
1415 Вызывает __TBB_ASSERT(my_segments.get_allocator() == other.my_segments.get_allocator(), "Swapping with unequal allocators is not allowed")
1417 Вызывает internal_swap_fields(other)
```

<a id="sym-1832424"></a>

## tbb::detail::d2::concurrent_unordered_base::internal_swap_fields

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1420 · function

```
void tbb::detail::d2::concurrent_unordered_base::internal_swap_fields(concurrent_unordered_base & other)
```

AST · строки 1420–1443

```
1421 Объявляет — node_ptr first_node = my_head.next();
1422 Вызывает my_head.set_next(other.my_head.next())
1423 Вызывает other.my_head.set_next(first_node)
1425 Объявляет — size_type current_size = my_size.load(std::memory_order_relaxed);
1426 Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
1427 Вызывает other.my_size.store(current_size, std::memory_order_relaxed)
1429 Объявляет — size_type bucket_count = my_bucket_count.load(std::memory_order_relaxed);
1430 Вызывает my_bucket_count.store(other.my_bucket_count.load(std::memory_order_relaxed), std::memory_order_relaxed)
1431 Вызывает other.my_bucket_count.store(bucket_count, std::memory_order_relaxed)
1433 Объявляет — using std::swap;
1434 Вызывает swap(my_max_load_factor, other.my_max_load_factor)
1435 Вызывает swap(my_hash_compare, other.my_hash_compare)
1436 Вызывает my_segments.swap(other.my_segments)
1441 Вызывает my_segments[0].store(&my_head, std::memory_order_relaxed)
1442 Вызывает other.my_segments[0].store(&other.my_head, std::memory_order_relaxed)
```

<a id="sym-1832425"></a>

## tbb::detail::d2::concurrent_unordered_base::split_order_key_regular

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1446 · function

```
sokey_type tbb::detail::d2::concurrent_unordered_base::split_order_key_regular(sokey_type hash)
```

AST · строки 1446–1448

```
1447 Возвращает reverse_bits(hash) | 0x1
```

<a id="sym-1832426"></a>

## tbb::detail::d2::concurrent_unordered_base::split_order_key_dummy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1451 · function

```
sokey_type tbb::detail::d2::concurrent_unordered_base::split_order_key_dummy(sokey_type hash)
```

AST · строки 1451–1453

```
1452 Возвращает reverse_bits(hash) & ~sokey_type(0x1)
```

<a id="sym-1832427"></a>

## tbb::detail::d2::concurrent_unordered_base::get_parent

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1455 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::get_parent(size_type bucket) const
```

AST · строки 1455–1460

```
1457 Вызывает __TBB_ASSERT(bucket != 0, "Unable to get_parent of the bucket 0")
1458 Объявляет — size_type msb = tbb::detail::log2(bucket);
1459 Возвращает bucket & ~(size_type(1) << msb)
```

<a id="sym-1832428"></a>

## tbb::detail::d2::concurrent_unordered_base::get_next_bucket_index

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1462 · function

```
size_type tbb::detail::d2::concurrent_unordered_base::get_next_bucket_index(size_type bucket) const
```

AST · строки 1462–1466

```
1463 Объявляет — size_type bits = tbb::detail::log2(my_bucket_count.load(std::memory_order_relaxed));
1464 Объявляет — size_type reversed_next = reverse_n_bits(bucket, bits) + 1;
1465 Возвращает reverse_n_bits(reversed_next, bits)
```

<a id="sym-1832429"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1484 · function

```
bool tbb::detail::d2::operator ==(const concurrent_unordered_base<Traits> & lhs,const concurrent_unordered_base<Traits> & rhs)
```

AST · строки 1484–1498

```
1486 Если (&lhs == &rhs)
1486   Возвращает true
1487 Если (lhs.size() != rhs.size())
1487   Возвращает false
1489 Ветка препроцессора — #if _MSC_VER
1494   Возвращает std::is_permutation(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
1495   Ветка препроцессора — #else
1496     Возвращает std::is_permutation(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-1832430"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_concurrent_unordered_base.h, строка 1502 · function

```
bool tbb::detail::d2::operator !=(const concurrent_unordered_base<Traits> & lhs,const concurrent_unordered_base<Traits> & rhs)
```

AST · строки 1502–1505

```
1504 Возвращает !(lhs == rhs)
```

<a id="sym-1832431"></a>

## tbb::detail::r1::bad_last_alloc::what

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_exception.h, строка 53 · prototype

```
const char * __TBB_EXPORTED_METHOD tbb::detail::r1::bad_last_alloc::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1832432"></a>

## tbb::detail::r1::user_abort::what

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_exception.h, строка 59 · prototype

```
const char * __TBB_EXPORTED_METHOD tbb::detail::r1::user_abort::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1832433"></a>

## tbb::detail::r1::missing_wait::what

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_exception.h, строка 65 · prototype

```
const char * __TBB_EXPORTED_METHOD tbb::detail::r1::missing_wait::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1832434"></a>

## tbb::detail::r1::unsafe_wait::unsafe_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_exception.h, строка 74 · function

```
tbb::detail::r1::unsafe_wait::unsafe_wait(const char * msg)
```

AST · строки 74–74

```
74 Инициализирует — : std::runtime_error(msg)
74 Пустое тело функции.
```

<a id="sym-1832435"></a>

## tbb::detail::r1::throw_exception

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_exception.h, строка 83 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::throw_exception(exception_id)
```

Комментарий исходника

```
Its purpose is to minimize code bloat that can be caused by throw operators
scattered in multiple places, especially in templates. *
```

<a id="sym-1832436"></a>

## input_body::~input_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 79 · function

```
input_body::~input_body()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1832437"></a>

## input_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 80 · prototype

```
Output input_body::operator ()(d1::flow_control & fc)
```

Явное объявление · строки 80–80

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1832438"></a>

## input_body::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 81 · prototype

```
input_body * input_body::clone()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832439"></a>

## input_body_leaf::input_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 88 · function

```
input_body_leaf::input_body_leaf(const Body & _body)
```

AST · строки 88–88

```
88 Инициализирует — : body(_body)
88 Пустое тело функции.
```

<a id="sym-1832440"></a>

## input_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 89 · function

```
Output input_body_leaf::operator ()(d1::flow_control & fc)
```

Возвращает результат body с аргументами fc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает body(fc)
```

<a id="sym-1832441"></a>

## input_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 90 · function

```
input_body_leaf * input_body_leaf::clone()
```

AST · строки 90–92

```
91 Возвращает new input_body_leaf< Output, Body >(body)
```

<a id="sym-1832442"></a>

## input_body_leaf::get_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 93 · function

```
Body input_body_leaf::get_body()
```

AST · строки 93–93

```
93 Возвращает body
```

<a id="sym-1832443"></a>

## function_body::~function_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 102 · function

```
function_body::~function_body()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1832444"></a>

## function_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 103 · prototype

```
Output function_body::operator ()(const Input & input)
```

Явное объявление · строки 103–103

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1832445"></a>

## function_body::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 104 · prototype

```
function_body * function_body::clone()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832446"></a>

## function_body_leaf::function_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 111 · function

```
function_body_leaf::function_body_leaf(const B & _body)
```

AST · строки 111–111

```
111 Инициализирует — : body(_body)
111 Пустое тело функции.
```

<a id="sym-1832447"></a>

## function_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 112 · function

```
Output function_body_leaf::operator ()(const Input & i)
```

Возвращает результат tbb::detail::invoke с аргументами body,i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает tbb::detail::invoke(body,i)
```

<a id="sym-1832448"></a>

## function_body_leaf::get_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 113 · function

```
B function_body_leaf::get_body()
```

AST · строки 113–113

```
113 Возвращает body
```

<a id="sym-1832449"></a>

## function_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 114 · function

```
function_body_leaf * function_body_leaf::clone()
```

AST · строки 114–116

```
115 Возвращает new function_body_leaf< Input, Output, B >(body)
```

<a id="sym-1832450"></a>

## function_body_leaf::function_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 125 · function

```
function_body_leaf::function_body_leaf(const B & _body)
```

AST · строки 125–125

```
125 Инициализирует — : body(_body)
125 Пустое тело функции.
```

<a id="sym-1832451"></a>

## function_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 126 · function

```
continue_msg function_body_leaf::operator ()(const continue_msg & i)
```

AST · строки 126–129

```
127 Вызывает body(i)
128 Возвращает i
```

<a id="sym-1832452"></a>

## function_body_leaf::get_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 130 · function

```
B function_body_leaf::get_body()
```

AST · строки 130–130

```
130 Возвращает body
```

<a id="sym-1832453"></a>

## function_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 131 · function

```
function_body_leaf * function_body_leaf::clone()
```

AST · строки 131–133

```
132 Возвращает new function_body_leaf< continue_msg, continue_msg, B >(body)
```

<a id="sym-1832454"></a>

## function_body_leaf::function_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 142 · function

```
function_body_leaf::function_body_leaf(const B & _body)
```

AST · строки 142–142

```
142 Инициализирует — : body(_body)
142 Пустое тело функции.
```

<a id="sym-1832455"></a>

## function_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 143 · function

```
continue_msg function_body_leaf::operator ()(const Input & i)
```

AST · строки 143–146

```
144 Вызывает body(i)
145 Возвращает continue_msg()
```

<a id="sym-1832456"></a>

## function_body_leaf::get_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 147 · function

```
B function_body_leaf::get_body()
```

AST · строки 147–147

```
147 Возвращает body
```

<a id="sym-1832457"></a>

## function_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 148 · function

```
function_body_leaf * function_body_leaf::clone()
```

AST · строки 148–150

```
149 Возвращает new function_body_leaf< Input, continue_msg, B >(body)
```

<a id="sym-1832458"></a>

## function_body_leaf::function_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 159 · function

```
function_body_leaf::function_body_leaf(const B & _body)
```

AST · строки 159–159

```
159 Инициализирует — : body(_body)
159 Пустое тело функции.
```

<a id="sym-1832459"></a>

## function_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 160 · function

```
Output function_body_leaf::operator ()(const continue_msg & i)
```

Возвращает результат body с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает body(i)
```

<a id="sym-1832460"></a>

## function_body_leaf::get_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 163 · function

```
B function_body_leaf::get_body()
```

AST · строки 163–163

```
163 Возвращает body
```

<a id="sym-1832461"></a>

## function_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 164 · function

```
function_body_leaf * function_body_leaf::clone()
```

AST · строки 164–166

```
165 Возвращает new function_body_leaf< continue_msg, Output, B >(body)
```

<a id="sym-1832462"></a>

## multifunction_body::~multifunction_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 175 · function

```
multifunction_body::~multifunction_body()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1832463"></a>

## multifunction_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 176 · prototype

```
void multifunction_body::operator ()(const Input &,OutputSet &)
```

Явное объявление · строки 176–176

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1832464"></a>

## multifunction_body::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 177 · prototype

```
multifunction_body * multifunction_body::clone()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832465"></a>

## multifunction_body::get_body_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 178 · prototype

```
void * multifunction_body::get_body_ptr()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832466"></a>

## multifunction_body_leaf::multifunction_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 185 · function

```
multifunction_body_leaf::multifunction_body_leaf(const B & _body)
```

AST · строки 185–185

```
185 Инициализирует — : body(_body)
185 Пустое тело функции.
```

<a id="sym-1832467"></a>

## multifunction_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 186 · function

```
void multifunction_body_leaf::operator ()(const Input & input,OutputSet & oset)
```

Передаёт управление tbb::detail::invoke с аргументами body, input, oset. Сам вызов записан как отдельная инструкция.

AST · строки 186–188

```
187 Вызывает tbb::detail::invoke(body, input, oset)
```

<a id="sym-1832468"></a>

## multifunction_body_leaf::get_body_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 189 · function

```
void * multifunction_body_leaf::get_body_ptr()
```

Применяет унарный оператор & к body и возвращает результат.

AST · строки 189–189

```
189 Возвращает &body
```

<a id="sym-1832469"></a>

## multifunction_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 190 · function

```
multifunction_body_leaf * multifunction_body_leaf::clone()
```

AST · строки 190–192

```
191 Возвращает new multifunction_body_leaf<Input, OutputSet,B>(body)
```

<a id="sym-1832470"></a>

## type_to_key_function_body::~type_to_key_function_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 203 · function

```
type_to_key_function_body::~type_to_key_function_body()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1832471"></a>

## type_to_key_function_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 204 · prototype

```
Output type_to_key_function_body::operator ()(const Input & input)
```

Явное объявление · строки 204–204

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1832472"></a>

## type_to_key_function_body::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 205 · prototype

```
type_to_key_function_body * type_to_key_function_body::clone()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832473"></a>

## type_to_key_function_body::~type_to_key_function_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 212 · function

```
type_to_key_function_body::~type_to_key_function_body()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1832474"></a>

## type_to_key_function_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 213 · prototype

```
const Output & type_to_key_function_body::operator ()(const Input & input)
```

Явное объявление · строки 213–213

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1832475"></a>

## type_to_key_function_body::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 214 · prototype

```
type_to_key_function_body * type_to_key_function_body::clone()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832476"></a>

## type_to_key_function_body_leaf::type_to_key_function_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 220 · function

```
type_to_key_function_body_leaf::type_to_key_function_body_leaf(const B & _body)
```

AST · строки 220–220

```
220 Инициализирует — : body(_body)
220 Пустое тело функции.
```

<a id="sym-1832477"></a>

## type_to_key_function_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 221 · function

```
Output type_to_key_function_body_leaf::operator ()(const Input & i)
```

Возвращает результат tbb::detail::invoke с аргументами body, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает tbb::detail::invoke(body, i)
```

<a id="sym-1832478"></a>

## type_to_key_function_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 222 · function

```
type_to_key_function_body_leaf * type_to_key_function_body_leaf::clone()
```

AST · строки 222–224

```
223 Возвращает new type_to_key_function_body_leaf< Input, Output, B>(body)
```

<a id="sym-1832479"></a>

## type_to_key_function_body_leaf::type_to_key_function_body_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 232 · function

```
type_to_key_function_body_leaf::type_to_key_function_body_leaf(const B & _body)
```

AST · строки 232–232

```
232 Инициализирует — : body(_body)
232 Пустое тело функции.
```

<a id="sym-1832480"></a>

## type_to_key_function_body_leaf::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 233 · function

```
const Output & type_to_key_function_body_leaf::operator ()(const Input & i)
```

Возвращает результат tbb::detail::invoke с аргументами body, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–235

```
234 Возвращает tbb::detail::invoke(body, i)
```

<a id="sym-1832481"></a>

## type_to_key_function_body_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 236 · function

```
type_to_key_function_body_leaf * type_to_key_function_body_leaf::clone()
```

AST · строки 236–238

```
237 Возвращает new type_to_key_function_body_leaf< Input, Output&, B>(body)
```

<a id="sym-1832482"></a>

## forward_task_bypass::forward_task_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 252 · function

```
forward_task_bypass::forward_task_bypass(graph & g,d1::small_object_allocator & allocator,NodeType & n,node_priority_t node_priority=no_priority)
```

AST · строки 252–255

```
254 Инициализирует — : graph_task(g, allocator, node_priority), my_node(n)
255 Пустое тело функции.
```

<a id="sym-1832483"></a>

## forward_task_bypass::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 257 · function

```
d1::task * forward_task_bypass::execute(d1::execution_data & ed)
```

AST · строки 257–265

```
258 Объявляет — graph_task* next_task = my_node.forward_task();
259 Если (SUCCESSFULLY_ENQUEUED == next_task)
260   Записывает в next_task значение nullptr
261 Иначе
261   Если (next_task)
262     Записывает в next_task значение prioritize_task(my_node.graph_reference(), *next_task)
263 Вызывает finalize<forward_task_bypass>(ed)
264 Возвращает next_task
```

<a id="sym-1832484"></a>

## forward_task_bypass::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 267 · function

```
d1::task * forward_task_bypass::cancel(d1::execution_data & ed)
```

AST · строки 267–270

```
268 Вызывает finalize<forward_task_bypass>(ed)
269 Возвращает nullptr
```

<a id="sym-1832485"></a>

## apply_body_task_bypass::call_apply_body_bypass_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 286 · function

```
graph_task * apply_body_task_bypass::call_apply_body_bypass_impl(without_metainfo)
```

AST с фрагментами · строки 286–289

```
287 Возвращает my_node.apply_body_bypass(my_input __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832486"></a>

## apply_body_task_bypass::call_apply_body_bypass_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 292 · function

```
graph_task * apply_body_task_bypass::call_apply_body_bypass_impl(with_metainfo)
```

AST · строки 292–294

```
293 Возвращает my_node.apply_body_bypass(my_input, message_metainfo{this->get_msg_wait_context_vertices()})
```

<a id="sym-1832487"></a>

## apply_body_task_bypass::call_apply_body_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 297 · function

```
graph_task * apply_body_task_bypass::call_apply_body_bypass()
```

Возвращает результат call_apply_body_bypass_impl с аргументами check_metainfo{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–299

```
298 Возвращает call_apply_body_bypass_impl(check_metainfo{})
```

<a id="sym-1832488"></a>

## apply_body_task_bypass::apply_body_task_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 304 · function

```
apply_body_task_bypass::apply_body_task_bypass(graph & g,d1::small_object_allocator & allocator,NodeType & n,const Input & i,node_priority_t node_priority,Metainfo && metainfo)
```

AST · строки 304–307

```
306 Инициализирует — : BaseTaskType(g, allocator, node_priority, std::forward<Metainfo>(metainfo).waiters()) , my_node(n), my_input(i)
307 Пустое тело функции.
```

<a id="sym-1832489"></a>

## apply_body_task_bypass::apply_body_task_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 310 · function

```
apply_body_task_bypass::apply_body_task_bypass(graph & g,d1::small_object_allocator & allocator,NodeType & n,const Input & i,node_priority_t node_priority=no_priority)
```

AST · строки 310–312

```
312 Инициализирует — : BaseTaskType(g, allocator, node_priority), my_node(n), my_input(i)
312 Пустое тело функции.
```

<a id="sym-1832490"></a>

## apply_body_task_bypass::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 314 · function

```
d1::task * apply_body_task_bypass::execute(d1::execution_data & ed)
```

AST · строки 314–322

```
315 Объявляет — graph_task* next_task = call_apply_body_bypass();
316 Если (SUCCESSFULLY_ENQUEUED == next_task)
317   Записывает в next_task значение nullptr
318 Иначе
318   Если (next_task)
319     Записывает в next_task значение prioritize_task(my_node.graph_reference(), *next_task)
320 Вызывает BaseTaskType::template finalize<apply_body_task_bypass>(ed)
321 Возвращает next_task
```

<a id="sym-1832491"></a>

## apply_body_task_bypass::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 324 · function

```
d1::task * apply_body_task_bypass::cancel(d1::execution_data & ed)
```

AST · строки 324–327

```
325 Вызывает BaseTaskType::template finalize<apply_body_task_bypass>(ed)
326 Возвращает nullptr
```

<a id="sym-1832492"></a>

## input_node_task_bypass::input_node_task_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 335 · function

```
input_node_task_bypass::input_node_task_bypass(graph & g,d1::small_object_allocator & allocator,NodeType & n)
```

AST · строки 335–336

```
336 Инициализирует — : graph_task(g, allocator), my_node(n)
336 Пустое тело функции.
```

<a id="sym-1832493"></a>

## input_node_task_bypass::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 338 · function

```
d1::task * input_node_task_bypass::execute(d1::execution_data & ed)
```

AST · строки 338–346

```
339 Объявляет — graph_task* next_task = my_node.apply_body_bypass( );
340 Если (SUCCESSFULLY_ENQUEUED == next_task)
341   Записывает в next_task значение nullptr
342 Иначе
342   Если (next_task)
343     Записывает в next_task значение prioritize_task(my_node.graph_reference(), *next_task)
344 Вызывает finalize<input_node_task_bypass>(ed)
345 Возвращает next_task
```

<a id="sym-1832494"></a>

## input_node_task_bypass::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 348 · function

```
d1::task * input_node_task_bypass::cancel(d1::execution_data & ed)
```

AST · строки 348–351

```
349 Вызывает finalize<input_node_task_bypass>(ed)
350 Возвращает nullptr
```

<a id="sym-1832495"></a>

## threshold_regulator::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 367 · function

```
graph_task * threshold_regulator::try_put_task(const DecrementType & value)
```

AST · строки 367–372

```
368 Объявляет — graph_task* result = my_node->decrement_counter( value );
369 Если ( !result )
370   Записывает в result значение SUCCESSFULLY_ENQUEUED
371 Возвращает result
```

<a id="sym-1832496"></a>

## threshold_regulator::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 378 · function

```
graph_task * threshold_regulator::try_put_task(const DecrementType & value,const message_metainfo &)
```

Возвращает результат try_put_task с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–380

```
379 Возвращает try_put_task(value)
```

<a id="sym-1832497"></a>

## threshold_regulator::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 383 · function

```
graph & threshold_regulator::graph_reference() const
```

Границы Ctags · строки 383–385

```
384 Возвращает my_node->my_graph
```

<a id="sym-1832498"></a>

## threshold_regulator::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 388 · function

```
void threshold_regulator::reset_receiver(reset_flags)
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-1832499"></a>

## threshold_regulator::threshold_regulator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 391 · function

```
threshold_regulator::threshold_regulator(T * owner)
```

AST · строки 391–393

```
391 Инициализирует — : my_node(owner)
391 Пустое тело функции.
```

<a id="sym-1832500"></a>

## threshold_regulator::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 405 · function

```
graph_task * threshold_regulator::execute(const message_metainfo &)
```

AST с фрагментами · строки 405–410

```
406 Операция — #else
407 Вложенное определение — graph_task* execute() override {
```

<a id="sym-1832501"></a>

## threshold_regulator::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 414 · function

```
graph & threshold_regulator::graph_reference() const
```

Границы Ctags · строки 414–416

```
415 Возвращает my_node->my_graph
```

<a id="sym-1832502"></a>

## threshold_regulator::threshold_regulator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_body_impl.h, строка 422 · function

```
threshold_regulator::threshold_regulator(T * owner)
```

AST · строки 422–426

```
423 Инициализирует — : continue_receiver( /*number_of_predecessors=*/0, no_priority ), my_node(owner)
424 Пустое тело функции.
```

<a id="sym-1832503"></a>

## node_cache::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 33 · function

```
bool node_cache::empty()
```

AST · строки 33–36

```
34 Объявляет — typename mutex_type::scoped_lock lock( my_mutex );
35 Возвращает internal_empty()
```

<a id="sym-1832504"></a>

## node_cache::add

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 38 · function

```
void node_cache::add(T & n)
```

AST · строки 38–41

```
39 Объявляет — typename mutex_type::scoped_lock lock( my_mutex );
40 Вызывает internal_push(n)
```

<a id="sym-1832505"></a>

## node_cache::remove

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 43 · function

```
void node_cache::remove(T & n)
```

AST · строки 43–51

```
44 Объявляет — typename mutex_type::scoped_lock lock( my_mutex );
45 Цикл — for ( size_t i = internal_size(); i != 0; --i )
46   Объявляет — T &s = internal_pop();
47   Если ( &s == &n )
48     Выходит из ближайшего цикла или switch — break;
49   Вызывает internal_push(s)
```

<a id="sym-1832506"></a>

## node_cache::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 53 · function

```
void node_cache::clear()
```

AST · строки 53–55

```
54 Цикл с условием — while( !my_q.empty())
54   Операция — (void)my_q.pop()
```

<a id="sym-1832507"></a>

## node_cache::internal_empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 64 · function

```
bool node_cache::internal_empty()
```

Возвращает результат my_q.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает my_q.empty()
```

<a id="sym-1832508"></a>

## node_cache::internal_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 69 · function

```
size_type node_cache::internal_size()
```

Возвращает результат my_q.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает my_q.size()
```

<a id="sym-1832509"></a>

## node_cache::internal_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 74 · function

```
void node_cache::internal_push(T & n)
```

Передаёт управление my_q.push с аргументами &n. Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает my_q.push(&n)
```

<a id="sym-1832510"></a>

## node_cache::internal_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 79 · function

```
T & node_cache::internal_pop()
```

Границы Ctags · строки 79–83

```
80 Объявляет — T *v = my_q.front();
81 Вызывает my_q.pop()
82 Возвращает *v
```

<a id="sym-1832511"></a>

## predecessor_cache::predecessor_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 96 · function

```
predecessor_cache::predecessor_cache(successor_type * owner)
```

AST · строки 96–99

```
96 Инициализирует — : my_owner( owner )
97 Вызывает __TBB_ASSERT( my_owner, "predecessor_cache should have an owner." )
```

<a id="sym-1832512"></a>

## predecessor_cache::get_item_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 102 · function

```
bool predecessor_cache::get_item_impl(output_type & v __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo * metainfo_ptr=nullptr))
```

Границы Ctags с фрагментами · строки 102–137

```
106 Объявляет — bool successful_get = false;
108 Тело цикла — do
109   Объявляет — predecessor_type *src;
111   Объявляет — typename mutex_type::scoped_lock lock(this->my_mutex);
112   Если ( this->internal_empty() )
113     Выходит из ближайшего цикла или switch — break;
115   Записывает в src значение &this->internal_pop()
119   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
120     Если (metainfo_ptr)
121       Записывает в successful_get значение src->try_get( v, *metainfo_ptr )
122     Фрагмент с неоднозначным синтаксисом — else
125   Записывает в successful_get значение src->try_get( v )
128   Если (successful_get == false)
130     Вызывает register_successor(*src, *my_owner)
131   Иначе
133     Вызывает this->add(*src)
108 Условие продолжения — ( successful_get == false )
136 Возвращает successful_get
```

<a id="sym-1832513"></a>

## predecessor_cache::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 139 · function

```
bool predecessor_cache::get_item(output_type & v)
```

Возвращает результат get_item_impl с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает get_item_impl(v)
```

<a id="sym-1832514"></a>

## predecessor_cache::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 144 · function

```
bool predecessor_cache::get_item(output_type & v,message_metainfo & metainfo)
```

Возвращает результат get_item_impl с аргументами v, &metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–146

```
145 Возвращает get_item_impl(v, &metainfo)
```

<a id="sym-1832515"></a>

## predecessor_cache::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 150 · function

```
void predecessor_cache::reset()
```

AST · строки 150–159

```
151 Цикл — for(;;)
152   Объявляет — predecessor_type *src;
154   Если (this->internal_empty())
154     Выходит из ближайшего цикла или switch — break;
155   Записывает в src значение &this->internal_pop()
157   Вызывает register_successor(*src, *my_owner)
```

<a id="sym-1832516"></a>

## reservable_predecessor_cache::reservable_predecessor_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 174 · function

```
reservable_predecessor_cache::reservable_predecessor_cache(successor_type * owner)
```

AST · строки 174–178

```
175 Инициализирует — : predecessor_cache<T,M>(owner), reserved_src(nullptr)
176 Пустое тело функции.
```

<a id="sym-1832517"></a>

## reservable_predecessor_cache::try_reserve_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 181 · function

```
bool reservable_predecessor_cache::try_reserve_impl(output_type & v __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo * metainfo))
```

Границы Ctags с фрагментами · строки 181–217

```
182 Объявляет — bool successful_reserve = false;
184 Тело цикла — do
185   Объявляет — predecessor_type* pred = nullptr;
187   Объявляет — typename mutex_type::scoped_lock lock(this->my_mutex);
188   Если ( reserved_src.load(std::memory_order_relaxed) || this->internal_empty() )
189     Возвращает false
191   Записывает в pred значение &this->internal_pop()
192   Вызывает reserved_src.store(pred, std::memory_order_relaxed)
196   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
197     Если (metainfo)
198       Записывает в successful_reserve значение pred->try_reserve( v, *metainfo )
199     Фрагмент с неоднозначным синтаксисом — else
202   Записывает в successful_reserve значение pred->try_reserve( v )
205   Если (successful_reserve == false)
206     Объявляет — typename mutex_type::scoped_lock lock(this->my_mutex);
208     Вызывает register_successor( *pred, *this->my_owner )
209     Вызывает reserved_src.store(nullptr, std::memory_order_relaxed)
210   Иначе
212     Вызывает this->add( *pred)
184 Условие продолжения — ( successful_reserve == false )
216 Возвращает successful_reserve
```

<a id="sym-1832518"></a>

## reservable_predecessor_cache::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 219 · function

```
bool reservable_predecessor_cache::try_reserve(output_type & v)
```

AST с фрагментами · строки 219–221

```
220 Возвращает try_reserve_impl(v __TBB_FLOW_GRAPH_METAINFO_ARG(nullptr))
```

<a id="sym-1832519"></a>

## reservable_predecessor_cache::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 224 · function

```
bool reservable_predecessor_cache::try_reserve(output_type & v,message_metainfo & metainfo)
```

Возвращает результат try_reserve_impl с аргументами v, &metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–226

```
225 Возвращает try_reserve_impl(v, &metainfo)
```

<a id="sym-1832520"></a>

## reservable_predecessor_cache::try_release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 229 · function

```
bool reservable_predecessor_cache::try_release()
```

AST · строки 229–233

```
230 Вызывает reserved_src.load(std::memory_order_relaxed)->try_release()
231 Вызывает reserved_src.store(nullptr, std::memory_order_relaxed)
232 Возвращает true
```

<a id="sym-1832521"></a>

## reservable_predecessor_cache::try_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 235 · function

```
bool reservable_predecessor_cache::try_consume()
```

AST · строки 235–239

```
236 Вызывает reserved_src.load(std::memory_order_relaxed)->try_consume()
237 Вызывает reserved_src.store(nullptr, std::memory_order_relaxed)
238 Возвращает true
```

<a id="sym-1832522"></a>

## reservable_predecessor_cache::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 241 · function

```
void reservable_predecessor_cache::reset()
```

AST · строки 241–244

```
242 Вызывает reserved_src.store(nullptr, std::memory_order_relaxed)
243 Вызывает predecessor_cache<T, M>::reset()
```

<a id="sym-1832523"></a>

## reservable_predecessor_cache::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 246 · function

```
void reservable_predecessor_cache::clear()
```

AST · строки 246–249

```
247 Вызывает reserved_src.store(nullptr, std::memory_order_relaxed)
248 Вызывает predecessor_cache<T, M>::clear()
```

<a id="sym-1832524"></a>

## successor_cache::successor_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 274 · function

```
successor_cache::successor_cache(owner_type * owner)
```

AST · строки 274–276

```
274 Инициализирует — : my_owner(owner)
274 Пустое тело функции.
```

<a id="sym-1832525"></a>

## successor_cache::~successor_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 278 · function

```
successor_cache::~successor_cache()
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1832526"></a>

## successor_cache::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 280 · function

```
void successor_cache::register_successor(successor_type & r)
```

AST · строки 280–286

```
281 Объявляет — typename mutex_type::scoped_lock l(my_mutex, true);
282 Если ( r.priority() != no_priority )
283   Вызывает my_successors.push_front( &r )
284 Иначе
285   Вызывает my_successors.push_back( &r )
```

<a id="sym-1832527"></a>

## successor_cache::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 288 · function

```
void successor_cache::remove_successor(successor_type & r)
```

AST · строки 288–297

```
289 Объявляет — typename mutex_type::scoped_lock l(my_mutex, true);
290 Цикл — for ( typename successors_type::iterator i = my_successors.begin(); i != my_successors.end(); ++i )
292   Если ( *i == & r )
293     Вызывает my_successors.erase(i)
294     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832528"></a>

## successor_cache::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 299 · function

```
bool successor_cache::empty()
```

AST · строки 299–302

```
300 Объявляет — typename mutex_type::scoped_lock l(my_mutex, false);
301 Возвращает my_successors.empty()
```

<a id="sym-1832529"></a>

## successor_cache::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 304 · function

```
void successor_cache::clear()
```

Передаёт управление my_successors.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 304–306

```
305 Вызывает my_successors.clear()
```

<a id="sym-1832530"></a>

## successor_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 308 · prototype

```
graph_task * successor_cache::try_put_task(const T & t)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832531"></a>

## successor_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 310 · prototype

```
graph_task * successor_cache::try_put_task(const T & t,const message_metainfo & metainfo)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832532"></a>

## successor_cache::successor_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 330 · function

```
successor_cache::successor_cache(sender<continue_msg> * owner)
```

AST · строки 330–332

```
330 Инициализирует — : my_owner(owner)
330 Пустое тело функции.
```

<a id="sym-1832533"></a>

## successor_cache::~successor_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 334 · function

```
successor_cache::~successor_cache()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-1832534"></a>

## successor_cache::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 336 · function

```
void successor_cache::register_successor(successor_type & r)
```

AST · строки 336–346

```
337 Объявляет — typename mutex_type::scoped_lock l(my_mutex, true);
338 Если ( r.priority() != no_priority )
339   Вызывает my_successors.push_front( &r )
340 Иначе
341   Вызывает my_successors.push_back( &r )
342 Вызывает __TBB_ASSERT( my_owner, "Cache of successors must have an owner." )
343 Если ( r.is_continue_receiver() )
344   Вызывает r.register_predecessor( *my_owner )
```

<a id="sym-1832535"></a>

## successor_cache::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 348 · function

```
void successor_cache::remove_successor(successor_type & r)
```

AST · строки 348–359

```
349 Объявляет — typename mutex_type::scoped_lock l(my_mutex, true);
350 Цикл — for ( successors_type::iterator i = my_successors.begin(); i != my_successors.end(); ++i )
351   Если ( *i == &r )
352     Вызывает __TBB_ASSERT(my_owner, "Cache of successors must have an owner.")
354     Вызывает r.remove_predecessor( *my_owner )
355     Вызывает my_successors.erase(i)
356     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832536"></a>

## successor_cache::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 361 · function

```
bool successor_cache::empty()
```

AST · строки 361–364

```
362 Объявляет — typename mutex_type::scoped_lock l(my_mutex, false);
363 Возвращает my_successors.empty()
```

<a id="sym-1832537"></a>

## successor_cache::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 366 · function

```
void successor_cache::clear()
```

Передаёт управление my_successors.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–368

```
367 Вызывает my_successors.clear()
```

<a id="sym-1832538"></a>

## successor_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 370 · prototype

```
graph_task * successor_cache::try_put_task(const continue_msg & t)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832539"></a>

## successor_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 372 · prototype

```
graph_task * successor_cache::try_put_task(const continue_msg & t,const message_metainfo & metainfo)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832540"></a>

## broadcast_cache::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 383 · function

```
graph_task * broadcast_cache::try_put_task_impl(const T & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 383–404

```
384 Объявляет — graph_task * last_task = nullptr;
385 Объявляет — typename mutex_type::scoped_lock l(this->my_mutex, /*write=*/true);
386 Объявляет — typename successors_type::iterator i = this->my_successors.begin();
387 Цикл с условием — while ( i != this->my_successors.end() )
388   Объявляет — graph_task *new_task = (*i)->try_put_task(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
390   Объявляет — graph& graph_ref = (*i)->graph_reference();
391   Записывает в last_task значение combine_tasks(graph_ref, last_task, new_task)
392   Если (new_task)
393     Операция — ++i
395   Иначе
396     Если ( (*i)->register_predecessor(*this->my_owner) )
397       Записывает в i значение this->my_successors.erase(i)
398     Иначе
399       Операция — ++i
403 Возвращает last_task
```

<a id="sym-1832541"></a>

## broadcast_cache::broadcast_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 407 · function

```
broadcast_cache::broadcast_cache(typename base_type::owner_type * owner)
```

AST · строки 407–409

```
407 Инициализирует — : base_type(owner)
407 Пустое тело функции.
```

<a id="sym-1832542"></a>

## broadcast_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 411 · function

```
graph_task * broadcast_cache::try_put_task(const T & t)
```

AST с фрагментами · строки 411–413

```
412 Возвращает try_put_task_impl(t __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832543"></a>

## broadcast_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 416 · function

```
graph_task * broadcast_cache::try_put_task(const T & t,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–418

```
417 Возвращает try_put_task_impl(t, metainfo)
```

<a id="sym-1832544"></a>

## broadcast_cache::gather_successful_try_puts

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 422 · function

```
bool broadcast_cache::gather_successful_try_puts(const T & t,graph_task_list & tasks)
```

AST · строки 422–444

```
423 Объявляет — bool is_at_least_one_put_successful = false;
424 Объявляет — typename mutex_type::scoped_lock l(this->my_mutex, /*write=*/true);
425 Объявляет — typename successors_type::iterator i = this->my_successors.begin();
426 Цикл с условием — while ( i != this->my_successors.end() )
427   Объявляет — graph_task * new_task = (*i)->try_put_task(t);
428   Если (new_task)
429     Операция — ++i
430     Если (new_task != SUCCESSFULLY_ENQUEUED)
431       Вызывает tasks.push_back(*new_task)
433     Записывает в is_at_least_one_put_successful значение true
435   Иначе
436     Если ( (*i)->register_predecessor(*this->my_owner) )
437       Записывает в i значение this->my_successors.erase(i)
438     Иначе
439       Операция — ++i
443 Возвращает is_at_least_one_put_successful
```

<a id="sym-1832545"></a>

## round_robin_cache::round_robin_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 457 · function

```
round_robin_cache::round_robin_cache(typename base_type::owner_type * owner)
```

AST · строки 457–459

```
457 Инициализирует — : base_type(owner)
457 Пустое тело функции.
```

<a id="sym-1832546"></a>

## round_robin_cache::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 461 · function

```
size_type round_robin_cache::size()
```

AST · строки 461–464

```
462 Объявляет — typename mutex_type::scoped_lock l(this->my_mutex, false);
463 Возвращает this->my_successors.size()
```

<a id="sym-1832547"></a>

## round_robin_cache::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 468 · function

```
graph_task * round_robin_cache::try_put_task_impl(const T & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 468–487

```
471 Объявляет — typename mutex_type::scoped_lock l(this->my_mutex, /*write=*/true);
472 Объявляет — typename successors_type::iterator i = this->my_successors.begin();
473 Цикл с условием — while ( i != this->my_successors.end() )
474   Объявляет — graph_task* new_task = (*i)->try_put_task(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
475   Если ( new_task )
476     Возвращает new_task
477   Иначе
478     Если ( (*i)->register_predecessor(*this->my_owner) )
479       Записывает в i значение this->my_successors.erase(i)
481     Иначе
482       Операция — ++i
486 Возвращает nullptr
```

<a id="sym-1832548"></a>

## round_robin_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 490 · function

```
graph_task * round_robin_cache::try_put_task(const T & t)
```

AST с фрагментами · строки 490–492

```
491 Возвращает try_put_task_impl(t __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832549"></a>

## round_robin_cache::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_cache_impl.h, строка 495 · function

```
graph_task * round_robin_cache::try_put_task(const T & t,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–497

```
496 Возвращает try_put_task_impl(t, metainfo)
```

<a id="sym-1832550"></a>

## tbb::detail::d2::graph_iterator::graph_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 57 · function

```
tbb::detail::d2::graph_iterator::graph_iterator(const graph_iterator & other)
```

AST · строки 57–59

```
57 Инициализирует — : my_graph(other.my_graph), current_node(other.current_node)
59 Пустое тело функции.
```

<a id="sym-1832551"></a>

## tbb::detail::d2::graph_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 62 · function

```
graph_iterator & tbb::detail::d2::graph_iterator::operator =(const graph_iterator & other)
```

Границы Ctags · строки 62–68

```
63 Если (this != &other)
64   Записывает в my_graph значение other.my_graph
65   Записывает в current_node значение other.current_node
67 Возвращает *this
```

<a id="sym-1832552"></a>

## tbb::detail::d2::graph_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 71 · prototype

```
reference tbb::detail::d2::graph_iterator::operator *() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833799)

Комментарий исходника

```
! Dereference
```

<a id="sym-1832553"></a>

## tbb::detail::d2::graph_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 74 · prototype

```
pointer tbb::detail::d2::graph_iterator::operator ->() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833800)

Комментарий исходника

```
! Dereference
```

<a id="sym-1832554"></a>

## tbb::detail::d2::graph_iterator::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 77 · function

```
bool tbb::detail::d2::graph_iterator::operator ==(const graph_iterator & other) const
```

AST · строки 77–79

```
78 Возвращает ((my_graph == other.my_graph) && (current_node == other.current_node))
```

<a id="sym-1832555"></a>

## tbb::detail::d2::graph_iterator::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 83 · function

```
bool tbb::detail::d2::graph_iterator::operator !=(const graph_iterator & other) const
```

AST · строки 83–83

```
83 Возвращает !(operator==(other))
```

<a id="sym-1832556"></a>

## tbb::detail::d2::graph_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 87 · function

```
graph_iterator & tbb::detail::d2::graph_iterator::operator ++()
```

Границы Ctags · строки 87–90

```
88 Вызывает internal_forward()
89 Возвращает *this
```

<a id="sym-1832557"></a>

## tbb::detail::d2::graph_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 93 · function

```
graph_iterator tbb::detail::d2::graph_iterator::operator ++(int)
```

AST с фрагментами · строки 93–97

```
94 Объявляет — graph_iterator result = *this;
95 Фрагмент с неоднозначным синтаксисом — operator++()
95 Операция — ;
96 Возвращает result
```

<a id="sym-1832558"></a>

## tbb::detail::d2::graph_iterator::graph_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 106 · prototype

```
tbb::detail::d2::graph_iterator::graph_iterator(GraphContainerType * g,bool begin)
```

Комментарий исходника

```
! Private initializing constructor for begin() and end() iterators
```

<a id="sym-1832559"></a>

## tbb::detail::d2::graph_iterator::internal_forward

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 107 · prototype

```
void tbb::detail::d2::graph_iterator::internal_forward()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833801)

<a id="sym-1832560"></a>

## tbb::detail::d2::activate_graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 117 · prototype

```
void tbb::detail::d2::activate_graph(graph & g)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832612)

<a id="sym-1832561"></a>

## tbb::detail::d2::deactivate_graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 118 · prototype

```
void tbb::detail::d2::deactivate_graph(graph & g)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832613)

<a id="sym-1832562"></a>

## tbb::detail::d2::is_graph_active

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 119 · prototype

```
bool tbb::detail::d2::is_graph_active(graph & g)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832614)

<a id="sym-1832563"></a>

## tbb::detail::d2::prioritize_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 120 · prototype

```
graph_task * tbb::detail::d2::prioritize_task(graph & g,graph_task & arena_task)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832615)

<a id="sym-1832564"></a>

## tbb::detail::d2::spawn_in_graph_arena

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 121 · prototype

```
void tbb::detail::d2::spawn_in_graph_arena(graph & g,graph_task & arena_task)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832616)

<a id="sym-1832565"></a>

## tbb::detail::d2::enqueue_in_graph_arena

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 122 · prototype

```
void tbb::detail::d2::enqueue_in_graph_arena(graph & g,graph_task & arena_task)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832617)

<a id="sym-1832566"></a>

## tbb::detail::d2::graph_task::graph_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 129 · prototype

```
tbb::detail::d2::graph_task::graph_task(graph & g,d1::small_object_allocator & allocator,node_priority_t node_priority=no_priority)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832607)

<a id="sym-1832567"></a>

## tbb::detail::d2::graph_task::destruct_and_deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 136 · prototype

```
void tbb::detail::d2::graph_task::destruct_and_deallocate(const d1::execution_data & ed)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832605)

<a id="sym-1832568"></a>

## tbb::detail::d2::graph_task::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 139 · prototype

```
void tbb::detail::d2::graph_task::finalize(const d1::execution_data & ed)
```

[Разбор связанной реализации](symbols-1833.md#sym-1832606)

<a id="sym-1832569"></a>

## tbb::detail::d2::trackable_messages_graph_task::trackable_messages_graph_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 153 · function

```
tbb::detail::d2::trackable_messages_graph_task::trackable_messages_graph_task(graph & g,d1::small_object_allocator & allocator,node_priority_t node_priority,const std::forward_list<d1::wait_context_vertex * > & msg_waiters)
```

AST · строки 153–167

```
156 Инициализирует — : graph_task(g, allocator, node_priority) , my_msg_wait_context_vertices(msg_waiters)
159 Объявляет — auto last_iterator = my_msg_reference_vertices.cbefore_begin();
161 Перебор — for (auto& msg_waiter : my_msg_wait_context_vertices)
162   Объявляет — d1::wait_tree_vertex_interface* ref_vertex = r1::get_thread_reference_vertex(msg_waiter);
163   Записывает в last_iterator значение my_msg_reference_vertices.emplace_after(last_iterator, ref_vertex)
165   Вызывает ref_vertex->reserve(1)
```

<a id="sym-1832570"></a>

## tbb::detail::d2::trackable_messages_graph_task::trackable_messages_graph_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 169 · function

```
tbb::detail::d2::trackable_messages_graph_task::trackable_messages_graph_task(graph & g,d1::small_object_allocator & allocator,node_priority_t node_priority,std::forward_list<d1::wait_context_vertex * > && msg_waiters)
```

AST · строки 169–175

```
172 Инициализирует — : graph_task(g, allocator, node_priority) , my_msg_wait_context_vertices(std::move(msg_waiters))
174 Пустое тело функции.
```

<a id="sym-1832571"></a>

## tbb::detail::d2::trackable_messages_graph_task::get_msg_wait_context_vertices

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 177 · function

```
const std::forward_list<d1::wait_context_vertex * > tbb::detail::d2::trackable_messages_graph_task::get_msg_wait_context_vertices() const
```

AST · строки 177–179

```
178 Возвращает my_msg_wait_context_vertices
```

<a id="sym-1832572"></a>

## tbb::detail::d2::trackable_messages_graph_task::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 183 · function

```
void tbb::detail::d2::trackable_messages_graph_task::finalize(const d1::execution_data & ed)
```

AST · строки 183–200

```
184 Объявляет — auto wait_context_vertices = std::move(my_msg_wait_context_vertices);
185 Объявляет — auto msg_reference_vertices = std::move(my_msg_reference_vertices);
186 Вызывает graph_task::finalize<DerivedType>(ed)
191 Если (msg_reference_vertices.empty())
192   Перебор — for (auto& msg_waiter : wait_context_vertices)
193     Вызывает msg_waiter->release(1)
195 Иначе
196   Перебор — for (auto& msg_waiter : msg_reference_vertices)
197     Вызывает msg_waiter->release(1)
```

<a id="sym-1832573"></a>

## tbb::detail::d2::graph_task_comparator::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 213 · function

```
bool tbb::detail::d2::graph_task_comparator::operator ()(const graph_task * left,const graph_task * right)
```

Результат определяет оператор < для левого операнда left->priority и правого операнда right->priority.

AST · строки 213–215

```
214 Возвращает left->priority < right->priority
```

<a id="sym-1832574"></a>

## tbb::detail::d2::priority_task_selector::priority_task_selector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 222 · function

```
tbb::detail::d2::priority_task_selector::priority_task_selector(graph_task_priority_queue_t & priority_queue,d1::small_object_allocator & allocator)
```

AST · строки 222–223

```
223 Инициализирует — : my_priority_queue(priority_queue), my_allocator(allocator), my_task()
223 Пустое тело функции.
```

<a id="sym-1832575"></a>

## tbb::detail::d2::priority_task_selector::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 224 · function

```
task * tbb::detail::d2::priority_task_selector::execute(d1::execution_data & ed)
```

AST · строки 224–230

```
225 Вызывает next_task()
226 Вызывает __TBB_ASSERT(my_task, nullptr)
227 Объявляет — task* t_next = my_task->execute(ed);
228 Вызывает my_allocator.delete_object(this, ed)
229 Возвращает t_next
```

<a id="sym-1832576"></a>

## tbb::detail::d2::priority_task_selector::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 231 · function

```
task * tbb::detail::d2::priority_task_selector::cancel(d1::execution_data & ed)
```

AST · строки 231–239

```
232 Если (!my_task)
233   Вызывает next_task()
235 Вызывает __TBB_ASSERT(my_task, nullptr)
236 Объявляет — task* t_next = my_task->cancel(ed);
237 Вызывает my_allocator.delete_object(this, ed)
238 Возвращает t_next
```

<a id="sym-1832577"></a>

## tbb::detail::d2::priority_task_selector::next_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 241 · function

```
void tbb::detail::d2::priority_task_selector::next_task()
```

AST · строки 241–250

```
243 Объявляет — bool result = my_priority_queue.try_pop(my_task);
244 Вызывает __TBB_ASSERT_EX(result, "Number of critical tasks for scheduler and tasks" " in graph's priority queue mismatched")
246 Вызывает __TBB_ASSERT(my_task && my_task != SUCCESSFULLY_ENQUEUED, "Incorrect task submitted to graph priority queue")
248 Вызывает __TBB_ASSERT(my_task->priority != no_priority, "Tasks from graph's priority queue must have priority")
```

<a id="sym-1832578"></a>

## tbb::detail::d2::graph_task_list::graph_task_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 271 · function

```
tbb::detail::d2::graph_task_list::graph_task_list()
```

AST · строки 271–271

```
271 Инициализирует — : my_first(nullptr), my_next_ptr(&my_first)
271 Пустое тело функции.
```

<a id="sym-1832579"></a>

## tbb::detail::d2::graph_task_list::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 274 · function

```
bool tbb::detail::d2::graph_task_list::empty() const
```

Возвращает результат применения оператора ! к my_first.

AST · строки 274–274

```
274 Возвращает !my_first
```

<a id="sym-1832580"></a>

## tbb::detail::d2::graph_task_list::push_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 277 · function

```
void tbb::detail::d2::graph_task_list::push_back(graph_task & task)
```

AST · строки 277–281

```
278 Записывает в task.my_next значение nullptr
279 Записывает в *my_next_ptr значение &task
280 Записывает в my_next_ptr значение &task.my_next
```

<a id="sym-1832581"></a>

## tbb::detail::d2::graph_task_list::pop_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 284 · function

```
graph_task & tbb::detail::d2::graph_task_list::pop_front()
```

Границы Ctags · строки 284–292

```
285 Вызывает __TBB_ASSERT(!empty(), "attempt to pop item from empty task_list")
286 Объявляет — graph_task* result = my_first;
287 Записывает в my_first значение result->my_next
288 Если (!my_first)
289   Записывает в my_next_ptr значение &my_first
291 Возвращает *result
```

<a id="sym-1832582"></a>

## tbb::detail::d2::graph::prepare_task_arena

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 300 · function

```
void tbb::detail::d2::graph::prepare_task_arena(bool reinit=false)
```

AST · строки 300–313

```
301 Если (reinit)
302   Вызывает __TBB_ASSERT(my_task_arena, "task arena is nullptr")
303   Вызывает my_task_arena->terminate()
304   Вызывает my_task_arena->initialize(task_arena::attach())
306 Иначе
307   Вызывает __TBB_ASSERT(my_task_arena == nullptr, "task arena is not nullptr")
308   Записывает в my_task_arena значение new task_arena(task_arena::attach())
310 Если (!my_task_arena->is_active())
311   Вызывает my_task_arena->initialize()
312 Вызывает __TBB_ASSERT(my_task_arena->is_active(), "task arena is not active")
```

<a id="sym-1832583"></a>

## tbb::detail::d2::graph::graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 317 · prototype

```
tbb::detail::d2::graph::graph()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833802)

Комментарий исходника

```
! Constructs a graph with isolated task_group_context
```

<a id="sym-1832584"></a>

## tbb::detail::d2::graph::graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 320 · prototype

```
tbb::detail::d2::graph::graph(task_group_context & use_this_context)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833803)

Комментарий исходника

```
! Constructs a graph with use_this_context as context
```

<a id="sym-1832585"></a>

## tbb::detail::d2::graph::~graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 324 · prototype

```
tbb::detail::d2::graph::~graph()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833804)

Комментарий исходника

```
Calls wait_for_all, then destroys the root task and context.
```

<a id="sym-1832586"></a>

## tbb::detail::d2::graph::reserve_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 329 · prototype

```
void tbb::detail::d2::graph::reserve_wait()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833805)

Комментарий исходника

```
The graph will not return from wait_for_all until a matching number of release_wait calls is
made.
```

<a id="sym-1832587"></a>

## tbb::detail::d2::graph::release_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 334 · prototype

```
void tbb::detail::d2::graph::release_wait()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833806)

Комментарий исходника

```
The graph will not return from wait_for_all until all the number of reserve_wait calls
matches the number of release_wait calls.
```

<a id="sym-1832588"></a>

## tbb::detail::d2::graph::wait_for_all

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 339 · function

```
void tbb::detail::d2::graph::wait_for_all()
```

AST · строки 339–358

```
340 Записывает в cancelled значение false
341 Записывает в caught_exception значение false
342 Вызывает try_call([this] { my_task_arena->execute([this] { d1::wait(my_wait_context_vertex.get_context(), *my_context); }); cancelled = my_context->is_group_execution_cancelled(); }).on_exception([this] { my_context->reset(); caught_exception = true; cancelled = true; })
355 Если (!(my_context->traits() & task_group_context::concurrent_wait))
356   Вызывает my_context->reset()
```

<a id="sym-1832589"></a>

## tbb::detail::d2::graph::wait_for_all::__anon827834de0102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 342 · function

```
tbb::detail::d2::graph::wait_for_all::__anon827834de0102
```

Лямбда AST · строки 342–347

```
342 Захват лямбды — [this]
343 Вызывает my_task_arena->execute([this] { d1::wait(my_wait_context_vertex.get_context(), *my_context); })
346 Записывает в cancelled значение my_context->is_group_execution_cancelled()
```

<a id="sym-1832590"></a>

## tbb::detail::d2::graph::wait_for_all::__anon827834de0102::__anon827834de0202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 343 · function

```
tbb::detail::d2::graph::wait_for_all::__anon827834de0102::__anon827834de0202
```

Лямбда AST · строки 343–345

```
343 Захват лямбды — [this]
344 Вызывает d1::wait(my_wait_context_vertex.get_context(), *my_context)
```

<a id="sym-1832591"></a>

## tbb::detail::d2::graph::wait_for_all::__anon827834de0302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 347 · function

```
tbb::detail::d2::graph::wait_for_all::__anon827834de0302
```

Лямбда AST · строки 347–351

```
347 Захват лямбды — [this]
348 Вызывает my_context->reset()
349 Записывает в caught_exception значение true
350 Записывает в cancelled значение true
```

<a id="sym-1832592"></a>

## tbb::detail::d2::graph::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 372 · prototype

```
iterator tbb::detail::d2::graph::begin()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833811)

Комментарий исходника

```
Graph iterator constructors
! start iterator
```

<a id="sym-1832593"></a>

## tbb::detail::d2::graph::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 374 · prototype

```
iterator tbb::detail::d2::graph::end()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833812)

Комментарий исходника

```
! end iterator
```

<a id="sym-1832594"></a>

## tbb::detail::d2::graph::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 376 · prototype

```
const_iterator tbb::detail::d2::graph::begin() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833813)

Комментарий исходника

```
! start const iterator
```

<a id="sym-1832595"></a>

## tbb::detail::d2::graph::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 378 · prototype

```
const_iterator tbb::detail::d2::graph::end() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833814)

Комментарий исходника

```
! end const iterator
```

<a id="sym-1832596"></a>

## tbb::detail::d2::graph::cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 380 · prototype

```
const_iterator tbb::detail::d2::graph::cbegin() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833815)

Комментарий исходника

```
! start const iterator
```

<a id="sym-1832597"></a>

## tbb::detail::d2::graph::cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 382 · prototype

```
const_iterator tbb::detail::d2::graph::cend() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833816)

Комментарий исходника

```
! end const iterator
```

<a id="sym-1832598"></a>

## tbb::detail::d2::graph::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 385 · prototype

```
void tbb::detail::d2::graph::reset(reset_flags f=rf_reset_protocol)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833809)

Комментарий исходника

```
thread-unsafe state reset.
```

<a id="sym-1832599"></a>

## tbb::detail::d2::graph::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 388 · prototype

```
void tbb::detail::d2::graph::cancel()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833810)

Комментарий исходника

```
! cancels execution of the associated task_group_context
```

<a id="sym-1832600"></a>

## tbb::detail::d2::graph::is_cancelled

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 391 · function

```
bool tbb::detail::d2::graph::is_cancelled()
```

AST · строки 391–391

```
391 Возвращает cancelled
```

<a id="sym-1832601"></a>

## tbb::detail::d2::graph::exception_thrown

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 392 · function

```
bool tbb::detail::d2::graph::exception_thrown()
```

AST · строки 392–392

```
392 Возвращает caught_exception
```

<a id="sym-1832602"></a>

## tbb::detail::d2::graph::register_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 405 · prototype

```
void tbb::detail::d2::graph::register_node(graph_node * n)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833807)

<a id="sym-1832603"></a>

## tbb::detail::d2::graph::remove_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 406 · prototype

```
void tbb::detail::d2::graph::remove_node(graph_node * n)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833808)

<a id="sym-1832604"></a>

## tbb::detail::d2::graph::get_wait_context_vertex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 412 · function

```
d1::wait_context_vertex & tbb::detail::d2::graph::get_wait_context_vertex()
```

Границы Ctags · строки 412–412

```
412 Возвращает my_wait_context_vertex
```

<a id="sym-1832605"></a>

## tbb::detail::d2::graph_task::destruct_and_deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 429 · function

```
void tbb::detail::d2::graph_task::destruct_and_deallocate(const d1::execution_data & ed)
```

AST · строки 429–434

```
430 Объявляет — auto allocator = my_allocator;
432 Вызывает this->~graph_task()
433 Вызывает allocator.deallocate(static_cast<DerivedType*>(this), ed)
```

<a id="sym-1832606"></a>

## tbb::detail::d2::graph_task::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 437 · function

```
void tbb::detail::d2::graph_task::finalize(const d1::execution_data & ed)
```

AST · строки 437–441

```
438 Объявляет — d1::wait_tree_vertex_interface* reference_vertex = my_reference_vertex;
439 Вызывает destruct_and_deallocate<DerivedType>(ed)
440 Вызывает reference_vertex->release()
```

<a id="sym-1832607"></a>

## tbb::detail::d2::graph_task::graph_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 443 · function

```
tbb::detail::d2::graph_task::graph_task(graph & g,d1::small_object_allocator & allocator,node_priority_t node_priority)
```

AST · строки 443–453

```
445 Инициализирует — : my_graph(g) , priority(node_priority) , my_allocator(allocator)
449 Объявляет — d1::wait_context_vertex* graph_wait_context_vertex = &my_graph.get_wait_context_vertex();
450 Записывает в my_reference_vertex значение r1::get_thread_reference_vertex(graph_wait_context_vertex)
451 Вызывает __TBB_ASSERT(my_reference_vertex, nullptr)
452 Вызывает my_reference_vertex->reserve()
```

<a id="sym-1832608"></a>

## tbb::detail::d2::graph_node::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 476 · function

```
graph & tbb::detail::d2::graph_node::graph_reference() const
```

Границы Ctags · строки 476–479

```
478 Возвращает my_graph
```

<a id="sym-1832609"></a>

## tbb::detail::d2::graph_node::graph_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 483 · prototype

```
tbb::detail::d2::graph_node::graph_node(graph & g)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833817)

<a id="sym-1832610"></a>

## tbb::detail::d2::graph_node::~graph_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 485 · prototype

```
tbb::detail::d2::graph_node::~graph_node()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833818)

<a id="sym-1832611"></a>

## tbb::detail::d2::graph_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 489 · prototype

```
void tbb::detail::d2::graph_node::reset_node(reset_flags f=rf_reset_protocol)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832612"></a>

## tbb::detail::d2::activate_graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 492 · function

```
void tbb::detail::d2::activate_graph(graph & g)
```

Выполняет присваивание g.my_is_active из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 492–494

```
493 Записывает в g.my_is_active значение true
```

<a id="sym-1832613"></a>

## tbb::detail::d2::deactivate_graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 496 · function

```
void tbb::detail::d2::deactivate_graph(graph & g)
```

Выполняет присваивание g.my_is_active из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–498

```
497 Записывает в g.my_is_active значение false
```

<a id="sym-1832614"></a>

## tbb::detail::d2::is_graph_active

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 500 · function

```
bool tbb::detail::d2::is_graph_active(graph & g)
```

AST · строки 500–502

```
501 Возвращает g.my_is_active
```

<a id="sym-1832615"></a>

## tbb::detail::d2::prioritize_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 504 · function

```
graph_task * tbb::detail::d2::prioritize_task(graph & g,graph_task & gt)
```

AST · строки 504–521

```
505 Если ( no_priority == gt.priority )
506   Возвращает &gt
514 Объявляет — d1::small_object_allocator allocator;
515 Объявляет — d1::task* critical_task = allocator.new_object<priority_task_selector>(g.my_priority_queue, allocator);
516 Вызывает __TBB_ASSERT( critical_task, "bad_alloc?" )
517 Вызывает g.my_priority_queue.push(&gt)
518 Объявляет — using tbb::detail::d1::submit;
519 Вызывает submit( *critical_task, *g.my_task_arena, *g.my_context, /*as_critical=*/true )
520 Возвращает nullptr
```

<a id="sym-1832616"></a>

## tbb::detail::d2::spawn_in_graph_arena

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 524 · function

```
void tbb::detail::d2::spawn_in_graph_arena(graph & g,graph_task & arena_task)
```

AST с фрагментами · строки 524–537

```
525 Если (is_graph_active(g))
526   Объявляет — d1::task* gt = prioritize_task(g, arena_task);
527   Если ( !gt )
528     Завершает вызов без значения
530   Вызывает __TBB_ASSERT(g.my_task_arena && g.my_task_arena->is_active(), nullptr)
531   Вызывает submit( *gt, *g.my_task_arena, *g.my_context #if __TBB_CRITICAL_TASKS , /*as_critical=*/false #endif )
```

<a id="sym-1832617"></a>

## tbb::detail::d2::enqueue_in_graph_arena

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_impl.h, строка 542 · function

```
void tbb::detail::d2::enqueue_in_graph_arena(graph & g,graph_task & arena_task)
```

AST · строки 542–550

```
543 Если (is_graph_active(g))
544   Вызывает __TBB_ASSERT( g.my_task_arena && g.my_task_arena->is_active(), "Is graph's arena initialized and active?" )
547   Если ( d1::task* gt = prioritize_task(g, arena_task) )
548     Вызывает submit( *gt, *g.my_task_arena, *g.my_context, /*as_critical=*/false)
```

<a id="sym-1832618"></a>

## do_try_put

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 34 · function

```
graph_task * do_try_put(const T & v,void * p __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 34–37

```
35 Объявляет — typename IndexerNodeBaseType::output_type o(K, v);
36 Возвращает reinterpret_cast<IndexerNodeBaseType *>(p)->try_put_task(&o __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
```

<a id="sym-1832619"></a>

## indexer_helper::set_indexer_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 42 · function

```
void indexer_helper::set_indexer_node_pointer(PortTuple & my_input,IndexerNodeBaseType * p,graph & g)
```

AST · строки 42–47

```
43 Операция — typedef typename std::tuple_element<N-1, TupleTypes>::type T;
44 Объявляет — auto indexer_node_put_task = do_try_put<IndexerNodeBaseType, T, N-1>;
45 Вызывает std::get<N-1>(my_input).set_up(p, indexer_node_put_task, g)
46 Вызывает indexer_helper<TupleTypes,N-1>::template set_indexer_node_pointer<IndexerNodeBaseType,PortTuple>(my_input, p, g)
```

<a id="sym-1832620"></a>

## indexer_helper::set_indexer_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 53 · function

```
void indexer_helper::set_indexer_node_pointer(PortTuple & my_input,IndexerNodeBaseType * p,graph & g)
```

AST · строки 53–57

```
54 Операция — typedef typename std::tuple_element<0, TupleTypes>::type T;
55 Объявляет — auto indexer_node_put_task = do_try_put<IndexerNodeBaseType, T, 0>;
56 Вызывает std::get<0>(my_input).set_up(p, indexer_node_put_task, g)
```

<a id="sym-1832621"></a>

## indexer_input_port::set_up

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 69 · function

```
void indexer_input_port::set_up(void * p,forward_function_ptr f,graph & g)
```

AST · строки 69–73

```
70 Записывает в my_indexer_ptr значение p
71 Записывает в my_try_put_task значение f
72 Записывает в my_graph значение &g
```

<a id="sym-1832622"></a>

## indexer_input_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 79 · function

```
graph_task * indexer_input_port::try_put_task(const T & v)
```

AST с фрагментами · строки 79–81

```
80 Возвращает my_try_put_task(v, my_indexer_ptr __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832623"></a>

## indexer_input_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 84 · function

```
graph_task * indexer_input_port::try_put_task(const T & v,const message_metainfo & metainfo)
```

Возвращает результат my_try_put_task с аргументами v, my_indexer_ptr, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает my_try_put_task(v, my_indexer_ptr, metainfo)
```

<a id="sym-1832624"></a>

## indexer_input_port::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 89 · function

```
graph & indexer_input_port::graph_reference() const
```

Границы Ctags · строки 89–91

```
90 Возвращает *my_graph
```

<a id="sym-1832625"></a>

## indexer_node_FE::indexer_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 102 · function

```
indexer_node_FE::indexer_node_FE()
```

AST · строки 102–102

```
102 Инициализирует — : my_inputs()
102 Пустое тело функции.
```

<a id="sym-1832626"></a>

## indexer_node_FE::input_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 104 · function

```
input_type & indexer_node_FE::input_ports()
```

Границы Ctags · строки 104–104

```
104 Возвращает my_inputs
```

<a id="sym-1832627"></a>

## indexer_node_base::indexer_node_base_operation::indexer_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 139 · function

```
indexer_node_base::indexer_node_base_operation::indexer_node_base_operation(const output_type * e,op_type t)
```

AST · строки 139–141

```
139 Инициализирует — : type(char(t)), my_arg(e) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(nullptr))
141 Пустое тело функции.
```

<a id="sym-1832628"></a>

## indexer_node_base::indexer_node_base_operation::indexer_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 143 · function

```
indexer_node_base::indexer_node_base_operation::indexer_node_base_operation(const output_type * e,op_type t,const message_metainfo & info)
```

AST · строки 143–144

```
144 Инициализирует — : type(char(t)), my_arg(e), metainfo(&info)
144 Пустое тело функции.
```

<a id="sym-1832629"></a>

## indexer_node_base::indexer_node_base_operation::indexer_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 146 · function

```
indexer_node_base::indexer_node_base_operation::indexer_node_base_operation(const successor_type & s,op_type t)
```

AST · строки 146–147

```
146 Инициализирует — : type(char(t)), my_succ(const_cast<successor_type *>(&s))
147 Пустое тело функции.
```

<a id="sym-1832630"></a>

## indexer_node_base::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 154 · function

```
void indexer_node_base::handle_operations(indexer_node_base_operation * op_list)
```

AST с фрагментами · строки 154–178

```
155 Объявляет — indexer_node_base_operation *current;
156 Цикл с условием — while(op_list)
157   Записывает в current значение op_list
158   Записывает в op_list значение op_list->next
159   Выбор ветви — switch(current->type)
161     Ветка reg_succ
162       Вызывает my_successors.register_successor(*(current->my_succ))
163       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
164       Выходит из ближайшего цикла или switch — break;
166     Ветка rem_succ
167       Вызывает my_successors.remove_successor(*(current->my_succ))
168       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
169       Выходит из ближайшего цикла или switch — break;
170     Ветка try__put_task
171       Записывает в current->bypass_t значение my_successors.try_put_task(*(current->my_arg) __TBB_FLOW_GRAPH_METAINFO_ARG(*(current->metainfo)))
173       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
175       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832631"></a>

## indexer_node_base::indexer_node_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 181 · function

```
indexer_node_base::indexer_node_base(graph & g)
```

AST · строки 181–184

```
181 Инициализирует — : graph_node(g), input_ports_type(), my_successors(this)
182 Вызывает indexer_helper<StructTypes,N>::set_indexer_node_pointer(this->my_inputs, this, g)
183 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832632"></a>

## indexer_node_base::indexer_node_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 186 · function

```
indexer_node_base::indexer_node_base(const indexer_node_base & other)
```

AST · строки 186–191

```
187 Инициализирует — : graph_node(other.my_graph), input_ports_type(), sender<output_type>(), my_successors(this)
189 Вызывает indexer_helper<StructTypes,N>::set_indexer_node_pointer(this->my_inputs, this, other.my_graph)
190 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832633"></a>

## indexer_node_base::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 193 · function

```
bool indexer_node_base::register_successor(successor_type & r)
```

AST · строки 193–197

```
194 Объявляет — indexer_node_base_operation op_data(r, reg_succ);
195 Вызывает my_aggregator.execute(&op_data)
196 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832634"></a>

## indexer_node_base::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 199 · function

```
bool indexer_node_base::remove_successor(successor_type & r)
```

AST · строки 199–203

```
200 Объявляет — indexer_node_base_operation op_data(r, rem_succ);
201 Вызывает my_aggregator.execute(&op_data)
202 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832635"></a>

## indexer_node_base::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 206 · function

```
graph_task * indexer_node_base::try_put_task(output_type const * v __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 206–212

```
209 Объявляет — indexer_node_base_operation op_data(v, try__put_task __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
210 Вызывает my_aggregator.execute(&op_data)
211 Возвращает op_data.bypass_t
```

<a id="sym-1832636"></a>

## indexer_node_base::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 215 · function

```
void indexer_node_base::reset_node(reset_flags f)
```

AST · строки 215–219

```
216 Если (f & rf_clear_edges)
217   Вызывает my_successors.clear()
```

<a id="sym-1832637"></a>

## unfolded_indexer_node::unfolded_indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 366 · function

```
unfolded_indexer_node::unfolded_indexer_node(graph & g)
```

AST · строки 366–366

```
366 Инициализирует — : base_type(g)
366 Пустое тело функции.
```

<a id="sym-1832638"></a>

## unfolded_indexer_node::unfolded_indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_indexer_impl.h, строка 367 · function

```
unfolded_indexer_node::unfolded_indexer_node(const unfolded_indexer_node & other)
```

AST · строки 367–367

```
367 Инициализирует — : base_type(other)
367 Пустое тело функции.
```

<a id="sym-1832639"></a>

## item_buffer::buffer_empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 56 · function

```
bool item_buffer::buffer_empty() const
```

Результат определяет оператор == для левого операнда my_head и правого операнда my_tail.

AST · строки 56–56

```
56 Возвращает my_head == my_tail
```

<a id="sym-1832640"></a>

## item_buffer::element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 58 · function

```
aligned_space_item & item_buffer::element(size_type i)
```

Границы Ctags · строки 58–65

```
59 Вызывает __TBB_ASSERT(!(size_type(&(my_array[i&(my_array_size-1)].begin()->state))%alignment_of<buffer_item_state>::value), nullptr)
60 Вызывает __TBB_ASSERT(!(size_type(&(my_array[i&(my_array_size-1)].begin()->item))%alignment_of<item_type>::value), nullptr)
61 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
62   Вызывает __TBB_ASSERT(!(size_type(&(my_array[i&(my_array_size-1)].begin()->metainfo))%alignment_of<message_metainfo>::value), nullptr)
64 Возвращает *my_array[i & (my_array_size - 1) ].begin()
```

<a id="sym-1832641"></a>

## item_buffer::element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 67 · function

```
const aligned_space_item & item_buffer::element(size_type i) const
```

Границы Ctags · строки 67–74

```
68 Вызывает __TBB_ASSERT(!(size_type(&(my_array[i&(my_array_size-1)].begin()->state))%alignment_of<buffer_item_state>::value), nullptr)
69 Вызывает __TBB_ASSERT(!(size_type(&(my_array[i&(my_array_size-1)].begin()->item))%alignment_of<item_type>::value), nullptr)
70 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
71   Вызывает __TBB_ASSERT(!(size_type(&(my_array[i&(my_array_size-1)].begin()->metainfo))%alignment_of<message_metainfo>::value), nullptr)
73 Возвращает *my_array[i & (my_array_size-1)].begin()
```

<a id="sym-1832642"></a>

## item_buffer::my_item_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 76 · function

```
bool item_buffer::my_item_valid(size_type i) const
```

AST · строки 76–76

```
76 Возвращает (i < my_tail) && (i >= my_head) && (element(i).state != no_item)
```

<a id="sym-1832643"></a>

## item_buffer::my_item_reserved

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 78 · function

```
bool item_buffer::my_item_reserved(size_type i) const
```

AST · строки 78–78

```
78 Возвращает element(i).state == reserved_item
```

<a id="sym-1832644"></a>

## item_buffer::get_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 82 · function

```
const item_type & item_buffer::get_my_item(size_t i) const
```

Границы Ctags · строки 82–85

```
83 Вызывает __TBB_ASSERT(my_item_valid(i),"attempt to get invalid item")
84 Возвращает element(i).item
```

<a id="sym-1832645"></a>

## item_buffer::get_my_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 88 · function

```
message_metainfo & item_buffer::get_my_metainfo(size_t i)
```

Границы Ctags · строки 88–91

```
89 Вызывает __TBB_ASSERT(my_item_valid(i), "attempt to get invalid item")
90 Возвращает element(i).metainfo
```

<a id="sym-1832646"></a>

## item_buffer::set_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 95 · function

```
void item_buffer::set_my_item(size_t i,const item_type & o __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 95–110

```
98 Если (element(i).state != no_item)
99   Вызывает destroy_item(i)
101 Операция — new(&(element(i).item)) item_type(o)
102 Записывает в element(i).state значение has_item
103 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
104   Операция — new(&element(i).metainfo) message_metainfo(metainfo)
106   Перебор — for (auto& waiter : metainfo.waiters())
107     Вызывает waiter->reserve(1)
```

<a id="sym-1832647"></a>

## item_buffer::set_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 113 · function

```
void item_buffer::set_my_item(size_t i,const item_type & o,message_metainfo && metainfo)
```

AST · строки 113–123

```
114 Если (element(i).state != no_item)
115   Вызывает destroy_item(i)
118 Операция — new(&(element(i).item)) item_type(o)
119 Операция — new(&element(i).metainfo) message_metainfo(std::move(metainfo))
122 Записывает в element(i).state значение has_item
```

<a id="sym-1832648"></a>

## item_buffer::fetch_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 128 · function

```
void item_buffer::fetch_item(size_t i,item_type & o,message_metainfo & metainfo)
```

AST · строки 128–133

```
129 Вызывает __TBB_ASSERT(my_item_valid(i), "Trying to fetch an empty slot")
130 Записывает в o значение get_my_item(i)
131 Записывает в metainfo значение std::move(get_my_metainfo(i))
132 Вызывает destroy_item(i)
```

<a id="sym-1832649"></a>

## item_buffer::fetch_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 135 · function

```
void item_buffer::fetch_item(size_t i,item_type & o)
```

AST · строки 135–139

```
136 Вызывает __TBB_ASSERT(my_item_valid(i), "Trying to fetch an empty slot")
137 Записывает в o значение get_my_item(i)
138 Вызывает destroy_item(i)
```

<a id="sym-1832650"></a>

## item_buffer::move_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 145 · function

```
void item_buffer::move_item(size_t to,size_t from)
```

AST с фрагментами · строки 145–151

```
146 Вызывает __TBB_ASSERT(!my_item_valid(to), "Trying to move to a non-empty slot")
147 Вызывает __TBB_ASSERT(my_item_valid(from), "Trying to move from an empty slot")
149 Вызывает set_my_item(to, get_my_item(from) __TBB_FLOW_GRAPH_METAINFO_ARG(get_my_metainfo(from)))
150 Вызывает destroy_item(from)
```

<a id="sym-1832651"></a>

## item_buffer::place_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 156 · function

```
bool item_buffer::place_item(size_t here,const item_type & me,Metainfo && metainfo)
```

AST · строки 156–162

```
157 Ветка препроцессора — #if !TBB_DEPRECATED_SEQUENCER_DUPLICATES
158   Если (my_item_valid(here))
158     Возвращает false
160 Вызывает set_my_item(here, me, std::forward<Metainfo>(metainfo))
161 Возвращает true
```

<a id="sym-1832652"></a>

## item_buffer::place_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 164 · function

```
bool item_buffer::place_item(size_t here,const item_type & me)
```

AST · строки 164–170

```
165 Ветка препроцессора — #if !TBB_DEPRECATED_SEQUENCER_DUPLICATES
166   Если (my_item_valid(here))
166     Возвращает false
168 Вызывает set_my_item(here, me)
169 Возвращает true
```

<a id="sym-1832653"></a>

## item_buffer::swap_items

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 174 · function

```
void item_buffer::swap_items(size_t i,size_t j)
```

AST · строки 174–185

```
175 Вызывает __TBB_ASSERT(my_item_valid(i) && my_item_valid(j), "attempt to swap invalid item(s)")
176 Объявляет — item_type temp = get_my_item(i);
177 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
178   Объявляет — message_metainfo temp_metainfo = get_my_metainfo(i);
179   Вызывает set_my_item(i, get_my_item(j), get_my_metainfo(j))
180   Вызывает set_my_item(j, temp, temp_metainfo)
181   Ветка препроцессора — #else
182     Вызывает set_my_item(i, get_my_item(j))
183     Вызывает set_my_item(j, temp)
```

<a id="sym-1832654"></a>

## item_buffer::destroy_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 187 · function

```
void item_buffer::destroy_item(size_type i)
```

AST · строки 187–201

```
188 Вызывает __TBB_ASSERT(my_item_valid(i), "destruction of invalid item")
190 Объявляет — auto& e = element(i);
191 Вызывает e.item.~item_type()
192 Записывает в e.state значение no_item
194 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
195   Перебор — for (auto& msg_waiter : e.metainfo.waiters())
196     Вызывает msg_waiter->release(1)
199   Вызывает e.metainfo.~message_metainfo()
```

<a id="sym-1832655"></a>

## item_buffer::front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 204 · function

```
const item_type & item_buffer::front() const
```

Границы Ctags · строки 204–208

```
206 Вызывает __TBB_ASSERT(my_item_valid(my_head), "attempt to fetch head non-item")
207 Возвращает get_my_item(my_head)
```

<a id="sym-1832656"></a>

## item_buffer::front_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 211 · function

```
const message_metainfo & item_buffer::front_metainfo() const
```

Границы Ctags · строки 211–215

```
213 Вызывает __TBB_ASSERT(my_item_valid(my_head), "attempt to fetch head non-item")
214 Возвращает element(my_head).metainfo
```

<a id="sym-1832657"></a>

## item_buffer::back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 219 · function

```
const item_type & item_buffer::back() const
```

Границы Ctags · строки 219–223

```
221 Вызывает __TBB_ASSERT(my_item_valid(my_tail - 1), "attempt to fetch head non-item")
222 Возвращает get_my_item(my_tail - 1)
```

<a id="sym-1832658"></a>

## item_buffer::back_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 226 · function

```
const message_metainfo & item_buffer::back_metainfo() const
```

Границы Ctags · строки 226–229

```
227 Вызывает __TBB_ASSERT(my_item_valid(my_tail - 1), "attempt to fetch head non-item")
228 Возвращает element(my_tail - 1).metainfo
```

<a id="sym-1832659"></a>

## item_buffer::reserve_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 233 · function

```
void item_buffer::reserve_item(size_type i)
```

AST · строки 233–236

```
234 Вызывает __TBB_ASSERT(my_item_valid(i) && !my_item_reserved(i), "item cannot be reserved")
235 Записывает в element(i).state значение reserved_item
```

<a id="sym-1832660"></a>

## item_buffer::release_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 238 · function

```
void item_buffer::release_item(size_type i)
```

AST · строки 238–241

```
239 Вызывает __TBB_ASSERT(my_item_reserved(i), "item is not reserved")
240 Записывает в element(i).state значение has_item
```

<a id="sym-1832661"></a>

## item_buffer::destroy_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 243 · function

```
void item_buffer::destroy_front()
```

AST · строки 243–243

```
243 Вызывает destroy_item(my_head)
243 Операция — ++my_head
```

<a id="sym-1832662"></a>

## item_buffer::destroy_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 244 · function

```
void item_buffer::destroy_back()
```

AST · строки 244–244

```
244 Вызывает destroy_item(my_tail-1)
244 Операция — --my_tail
```

<a id="sym-1832663"></a>

## item_buffer::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 248 · function

```
size_type item_buffer::size(size_t new_tail=0)
```

AST · строки 248–248

```
248 Возвращает (new_tail ? new_tail : my_tail) - my_head
```

<a id="sym-1832664"></a>

## item_buffer::capacity

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 249 · function

```
size_type item_buffer::capacity()
```

AST · строки 249–249

```
249 Возвращает my_array_size
```

<a id="sym-1832665"></a>

## item_buffer::buffer_full

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 252 · function

```
bool item_buffer::buffer_full()
```

AST · строки 252–252

```
252 Возвращает size() >= capacity()
```

<a id="sym-1832666"></a>

## item_buffer::grow_my_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 255 · function

```
void item_buffer::grow_my_array(size_t minimum_size)
```

AST · строки 255–284

```
257 Вызывает __TBB_ASSERT(capacity() >= my_tail - my_head, "total items exceed capacity")
258 Объявляет — size_type new_size = my_array_size ? 2*my_array_size : initial_buffer_size;
259 Цикл с условием — while( new_size<minimum_size )
260   Обновляет new_size операцией *= с 2
262 Объявляет — buffer_item_type* new_array = allocator_type().allocate(new_size);
265 Цикл — for( size_type i=0; i<new_size; ++i )
265   Записывает в new_array[i].begin()->state значение no_item
267 Цикл — for( size_type i=my_head; i<my_tail; ++i)
268   Если (my_item_valid(i))
270     Объявляет — char *new_space = (char *)&(new_array[i&(new_size-1)].begin()->item);
271     Операция — (void)new(new_space) item_type(get_my_item(i))
272     Записывает в new_array[i&(new_size-1)].begin()->state значение element(i).state
273     Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
274       Объявляет — char* meta_space = (char *)&(new_array[i&(new_size-1)].begin()->metainfo);
275       Операция — ::new(meta_space) message_metainfo(std::move(element(i).metainfo))
280 Вызывает clean_up_buffer(/*reset_pointers*/false)
282 Записывает в my_array значение new_array
283 Записывает в my_array_size значение new_size
```

<a id="sym-1832667"></a>

## item_buffer::push_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 286 · function

```
bool item_buffer::push_back(item_type & v __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

Границы Ctags с фрагментами · строки 286–295

```
289 Если (buffer_full())
290   Вызывает grow_my_array(size() + 1)
292 Фрагмент с неоднозначным синтаксисом — set_my_item(my_tail, v __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
292 Операция — ;
293 Операция — ++my_tail
294 Возвращает true
```

<a id="sym-1832668"></a>

## item_buffer::pop_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 297 · function

```
bool item_buffer::pop_back(item_type & v __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo & metainfo))
```

Границы Ctags · строки 297–311

```
300 Если (!my_item_valid(my_tail - 1))
301   Возвращает false
303 Объявляет — auto& e = element(my_tail - 1);
304 Записывает в v значение e.item
305 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
306   Записывает в metainfo значение std::move(e.metainfo)
309 Вызывает destroy_back()
310 Возвращает true
```

<a id="sym-1832669"></a>

## item_buffer::pop_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 313 · function

```
bool item_buffer::pop_front(item_type & v __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo & metainfo))
```

Границы Ctags · строки 313–327

```
316 Если (!my_item_valid(my_head))
317   Возвращает false
319 Объявляет — auto& e = element(my_head);
320 Записывает в v значение e.item
321 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
322   Записывает в metainfo значение std::move(e.metainfo)
325 Вызывает destroy_front()
326 Возвращает true
```

<a id="sym-1832670"></a>

## item_buffer::pop_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 330 · function

```
bool item_buffer::pop_back(item_type & v)
```

AST · строки 330–333

```
331 Объявляет — message_metainfo metainfo;
332 Возвращает pop_back(v, metainfo)
```

<a id="sym-1832671"></a>

## item_buffer::pop_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 335 · function

```
bool item_buffer::pop_front(item_type & v)
```

AST · строки 335–338

```
336 Объявляет — message_metainfo metainfo;
337 Возвращает pop_front(v, metainfo)
```

<a id="sym-1832672"></a>

## item_buffer::clean_up_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 343 · function

```
void item_buffer::clean_up_buffer(bool reset_pointers)
```

AST · строки 343–355

```
344 Если (my_array)
345   Цикл — for( size_type i=my_head; i<my_tail; ++i )
346     Если (my_item_valid(i))
347       Вызывает destroy_item(i)
349   Вызывает allocator_type().deallocate(my_array,my_array_size)
351 Записывает в my_array значение nullptr
352 Если (reset_pointers)
353   Записывает в my_head значение my_tail = my_array_size = 0
```

<a id="sym-1832673"></a>

## item_buffer::item_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 359 · function

```
item_buffer::item_buffer()
```

AST · строки 359–362

```
359 Инициализирует — : my_array(nullptr), my_array_size(0), my_head(0), my_tail(0)
361 Вызывает grow_my_array(initial_buffer_size)
```

<a id="sym-1832674"></a>

## item_buffer::~item_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 364 · function

```
item_buffer::~item_buffer()
```

Передаёт управление clean_up_buffer с аргументами /*reset_pointers*/true. Сам вызов записан как отдельная инструкция.

AST · строки 364–366

```
365 Вызывает clean_up_buffer(/*reset_pointers*/true)
```

<a id="sym-1832675"></a>

## item_buffer::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 368 · function

```
void item_buffer::reset()
```

AST · строки 368–368

```
368 Вызывает clean_up_buffer(/*reset_pointers*/true)
368 Вызывает grow_my_array(initial_buffer_size)
```

<a id="sym-1832676"></a>

## reservable_item_buffer::reservable_item_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 382 · function

```
reservable_item_buffer::reservable_item_buffer()
```

AST · строки 382–382

```
382 Инициализирует — : item_buffer<T, A>(), my_reserved(false)
382 Пустое тело функции.
```

<a id="sym-1832677"></a>

## reservable_item_buffer::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 383 · function

```
void reservable_item_buffer::reset()
```

AST · строки 383–383

```
383 Записывает в my_reserved значение false
383 Вызывает item_buffer<T,A>::reset()
```

<a id="sym-1832678"></a>

## reservable_item_buffer::reserve_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 386 · function

```
bool reservable_item_buffer::reserve_front(T & v)
```

AST · строки 386–393

```
387 Если (my_reserved || !my_item_valid(this->my_head))
387   Возвращает false
388 Записывает в my_reserved значение true
390 Записывает в v значение this->front()
391 Вызывает this->reserve_item(this->my_head)
392 Возвращает true
```

<a id="sym-1832679"></a>

## reservable_item_buffer::reserve_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 396 · function

```
bool reservable_item_buffer::reserve_front(T & v,message_metainfo & metainfo)
```

AST · строки 396–404

```
397 Если (my_reserved || !my_item_valid(this->my_head))
397   Возвращает false
398 Записывает в my_reserved значение true
400 Записывает в v значение this->front()
401 Записывает в metainfo значение this->front_metainfo()
402 Вызывает this->reserve_item(this->my_head)
403 Возвращает true
```

<a id="sym-1832680"></a>

## reservable_item_buffer::consume_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 407 · function

```
void reservable_item_buffer::consume_front()
```

AST · строки 407–411

```
408 Вызывает __TBB_ASSERT(my_reserved, "Attempt to consume a non-reserved item")
409 Вызывает this->destroy_front()
410 Записывает в my_reserved значение false
```

<a id="sym-1832681"></a>

## reservable_item_buffer::release_front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_item_buffer_impl.h, строка 413 · function

```
void reservable_item_buffer::release_front()
```

AST · строки 413–417

```
414 Вызывает __TBB_ASSERT(my_reserved, "Attempt to release a non-reserved item")
415 Вызывает this->release_item(this->my_head)
416 Записывает в my_reserved значение false
```

<a id="sym-1832682"></a>

## forwarding_base::forwarding_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 27 · function

```
forwarding_base::forwarding_base(graph & g)
```

AST · строки 27–27

```
27 Инициализирует — : graph_ref(g)
27 Пустое тело функции.
```

<a id="sym-1832683"></a>

## forwarding_base::~forwarding_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 28 · function

```
forwarding_base::~forwarding_base()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1832684"></a>

## queueing_forwarding_base::decrement_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 36 · prototype

```
graph_task * queueing_forwarding_base::decrement_port_count(bool handle_task)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832685"></a>

## reserving_forwarding_base::decrement_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 43 · prototype

```
graph_task * reserving_forwarding_base::decrement_port_count()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832686"></a>

## reserving_forwarding_base::increment_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 44 · prototype

```
void reserving_forwarding_base::increment_port_count()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832687"></a>

## matching_forwarding_base::matching_forwarding_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 52 · function

```
matching_forwarding_base::matching_forwarding_base(graph & g)
```

AST · строки 52–52

```
52 Инициализирует — : forwarding_base(g)
52 Пустое тело функции.
```

<a id="sym-1832688"></a>

## matching_forwarding_base::increment_key_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 53 · prototype

```
graph_task * matching_forwarding_base::increment_key_count(current_key_type const &)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832689"></a>

## join_helper::set_join_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 61 · function

```
void join_helper::set_join_node_pointer(TupleType & my_input,PortType * port)
```

AST · строки 61–64

```
62 Вызывает std::get<N-1>( my_input ).set_join_node_pointer(port)
63 Вызывает join_helper<N-1>::set_join_node_pointer( my_input, port )
```

<a id="sym-1832690"></a>

## join_helper::consume_reservations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 66 · function

```
void join_helper::consume_reservations(TupleType & my_input)
```

AST · строки 66–69

```
67 Вызывает std::get<N-1>( my_input ).consume()
68 Вызывает join_helper<N-1>::consume_reservations( my_input )
```

<a id="sym-1832691"></a>

## join_helper::release_my_reservation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 72 · function

```
void join_helper::release_my_reservation(TupleType & my_input)
```

AST · строки 72–74

```
73 Вызывает std::get<N-1>( my_input ).release()
```

<a id="sym-1832692"></a>

## join_helper::release_reservations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 77 · function

```
void join_helper::release_reservations(TupleType & my_input)
```

AST · строки 77–80

```
78 Вызывает join_helper<N-1>::release_reservations(my_input)
79 Вызывает release_my_reservation(my_input)
```

<a id="sym-1832693"></a>

## join_helper::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 83 · function

```
bool join_helper::reserve(InputTuple & my_input,OutputTuple & out)
```

AST · строки 83–90

```
84 Если ( !std::get<N-1>( my_input ).reserve( std::get<N-1>( out ) ) )
84   Возвращает false
85 Если ( !join_helper<N-1>::reserve( my_input, out ) )
86   Вызывает release_my_reservation( my_input )
87   Возвращает false
89 Возвращает true
```

<a id="sym-1832694"></a>

## join_helper::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 94 · function

```
bool join_helper::reserve(InputTuple & my_input,OutputTuple & out,message_metainfo & metainfo)
```

AST · строки 94–104

```
95 Объявляет — message_metainfo element_metainfo;
96 Если (!std::get<N - 1>(my_input).reserve(std::get<N - 1>(out), element_metainfo))
96   Возвращает false
97 Если (!join_helper<N - 1>::reserve(my_input, out, metainfo))
98   Вызывает release_my_reservation(my_input)
99   Возвращает false
101 Вызывает metainfo.merge(element_metainfo)
102 Возвращает true
```

<a id="sym-1832695"></a>

## join_helper::get_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 108 · function

```
bool join_helper::get_my_item(InputTuple & my_input,OutputTuple & out)
```

AST · строки 108–111

```
109 Объявляет — bool res = std::get<N-1>(my_input).get_item(std::get<N-1>(out) );
110 Возвращает join_helper<N-1>::get_my_item(my_input, out) && res
```

<a id="sym-1832696"></a>

## join_helper::get_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 115 · function

```
bool join_helper::get_my_item(InputTuple & my_input,OutputTuple & out,message_metainfo & metainfo)
```

AST · строки 115–120

```
116 Объявляет — message_metainfo element_metainfo;
117 Объявляет — bool res = std::get<N-1>(my_input).get_item(std::get<N-1>(out), element_metainfo);
118 Вызывает metainfo.merge(element_metainfo)
119 Возвращает join_helper<N-1>::get_my_item(my_input, out, metainfo) && res
```

<a id="sym-1832697"></a>

## join_helper::get_items

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 124 · function

```
bool join_helper::get_items(InputTuple & my_input,OutputTuple & out)
```

Возвращает результат get_my_item с аргументами my_input, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает get_my_item(my_input, out)
```

<a id="sym-1832698"></a>

## join_helper::get_items

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 130 · function

```
bool join_helper::get_items(InputTuple & my_input,OutputTuple & out,message_metainfo & metainfo)
```

Возвращает результат get_my_item с аргументами my_input, out, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает get_my_item(my_input, out, metainfo)
```

<a id="sym-1832699"></a>

## join_helper::reset_my_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 136 · function

```
void join_helper::reset_my_port(InputTuple & my_input)
```

AST · строки 136–139

```
137 Вызывает join_helper<N-1>::reset_my_port(my_input)
138 Вызывает std::get<N-1>(my_input).reset_port()
```

<a id="sym-1832700"></a>

## join_helper::reset_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 142 · function

```
void join_helper::reset_ports(InputTuple & my_input)
```

Передаёт управление reset_my_port с аргументами my_input. Сам вызов записан как отдельная инструкция.

AST · строки 142–144

```
143 Вызывает reset_my_port(my_input)
```

<a id="sym-1832701"></a>

## join_helper::set_key_functors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 147 · function

```
void join_helper::set_key_functors(InputTuple & my_input,KeyFuncTuple & my_key_funcs)
```

AST · строки 147–151

```
148 Вызывает std::get<N-1>(my_input).set_my_key_func(std::get<N-1>(my_key_funcs))
149 Записывает в std::get<N-1>(my_key_funcs) значение nullptr
150 Вызывает join_helper<N-1>::set_key_functors(my_input, my_key_funcs)
```

<a id="sym-1832702"></a>

## join_helper::copy_key_functors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 154 · function

```
void join_helper::copy_key_functors(KeyFuncTuple & my_inputs,KeyFuncTuple & other_inputs)
```

AST · строки 154–161

```
155 Вызывает __TBB_ASSERT( std::get<N-1>(other_inputs).get_my_key_func(), "key matching join node should not be instantiated without functors." )
159 Вызывает std::get<N-1>(my_inputs).set_my_key_func(std::get<N-1>(other_inputs).get_my_key_func()->clone())
160 Вызывает join_helper<N-1>::copy_key_functors(my_inputs, other_inputs)
```

<a id="sym-1832703"></a>

## join_helper::reset_inputs

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 164 · function

```
void join_helper::reset_inputs(InputTuple & my_input,reset_flags f)
```

AST · строки 164–167

```
165 Вызывает join_helper<N-1>::reset_inputs(my_input, f)
166 Вызывает std::get<N-1>(my_input).reset_receiver(f)
```

<a id="sym-1832704"></a>

## join_helper::set_join_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 174 · function

```
void join_helper::set_join_node_pointer(TupleType & my_input,PortType * port)
```

AST · строки 174–176

```
175 Вызывает std::get<0>( my_input ).set_join_node_pointer(port)
```

<a id="sym-1832705"></a>

## join_helper::consume_reservations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 179 · function

```
void join_helper::consume_reservations(TupleType & my_input)
```

AST · строки 179–181

```
180 Вызывает std::get<0>( my_input ).consume()
```

<a id="sym-1832706"></a>

## join_helper::release_my_reservation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 184 · function

```
void join_helper::release_my_reservation(TupleType & my_input)
```

AST · строки 184–186

```
185 Вызывает std::get<0>( my_input ).release()
```

<a id="sym-1832707"></a>

## join_helper::release_reservations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 189 · function

```
void join_helper::release_reservations(TupleType & my_input)
```

Передаёт управление release_my_reservation с аргументами my_input. Сам вызов записан как отдельная инструкция.

AST · строки 189–191

```
190 Вызывает release_my_reservation(my_input)
```

<a id="sym-1832708"></a>

## join_helper::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 194 · function

```
bool join_helper::reserve(InputTuple & my_input,OutputTuple & out)
```

AST · строки 194–196

```
195 Возвращает std::get<0>( my_input ).reserve( std::get<0>( out ) )
```

<a id="sym-1832709"></a>

## join_helper::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 200 · function

```
bool join_helper::reserve(InputTuple & my_input,OutputTuple & out,message_metainfo & metainfo)
```

AST · строки 200–205

```
201 Объявляет — message_metainfo element_metainfo;
202 Объявляет — bool result = std::get<0>(my_input).reserve(std::get<0>(out), element_metainfo);
203 Вызывает metainfo.merge(element_metainfo)
204 Возвращает result
```

<a id="sym-1832710"></a>

## join_helper::get_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 209 · function

```
bool join_helper::get_my_item(InputTuple & my_input,OutputTuple & out)
```

AST · строки 209–211

```
210 Возвращает std::get<0>(my_input).get_item(std::get<0>(out))
```

<a id="sym-1832711"></a>

## join_helper::get_my_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 215 · function

```
bool join_helper::get_my_item(InputTuple & my_input,OutputTuple & out,message_metainfo & metainfo)
```

AST · строки 215–220

```
216 Объявляет — message_metainfo element_metainfo;
217 Объявляет — bool res = std::get<0>(my_input).get_item(std::get<0>(out), element_metainfo);
218 Вызывает metainfo.merge(element_metainfo)
219 Возвращает res
```

<a id="sym-1832712"></a>

## join_helper::get_items

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 224 · function

```
bool join_helper::get_items(InputTuple & my_input,OutputTuple & out)
```

Возвращает результат get_my_item с аргументами my_input, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–226

```
225 Возвращает get_my_item(my_input, out)
```

<a id="sym-1832713"></a>

## join_helper::get_items

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 230 · function

```
bool join_helper::get_items(InputTuple & my_input,OutputTuple & out,message_metainfo & metainfo)
```

Возвращает результат get_my_item с аргументами my_input, out, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает get_my_item(my_input, out, metainfo)
```

<a id="sym-1832714"></a>

## join_helper::reset_my_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 236 · function

```
void join_helper::reset_my_port(InputTuple & my_input)
```

AST · строки 236–238

```
237 Вызывает std::get<0>(my_input).reset_port()
```

<a id="sym-1832715"></a>

## join_helper::reset_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 241 · function

```
void join_helper::reset_ports(InputTuple & my_input)
```

Передаёт управление reset_my_port с аргументами my_input. Сам вызов записан как отдельная инструкция.

AST · строки 241–243

```
242 Вызывает reset_my_port(my_input)
```

<a id="sym-1832716"></a>

## join_helper::set_key_functors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 246 · function

```
void join_helper::set_key_functors(InputTuple & my_input,KeyFuncTuple & my_key_funcs)
```

AST · строки 246–249

```
247 Вызывает std::get<0>(my_input).set_my_key_func(std::get<0>(my_key_funcs))
248 Записывает в std::get<0>(my_key_funcs) значение nullptr
```

<a id="sym-1832717"></a>

## join_helper::copy_key_functors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 252 · function

```
void join_helper::copy_key_functors(KeyFuncTuple & my_inputs,KeyFuncTuple & other_inputs)
```

AST · строки 252–258

```
253 Вызывает __TBB_ASSERT( std::get<0>(other_inputs).get_my_key_func(), "key matching join node should not be instantiated without functors." )
257 Вызывает std::get<0>(my_inputs).set_my_key_func(std::get<0>(other_inputs).get_my_key_func()->clone())
```

<a id="sym-1832718"></a>

## join_helper::reset_inputs

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 260 · function

```
void join_helper::reset_inputs(InputTuple & my_input,reset_flags f)
```

AST · строки 260–262

```
261 Вызывает std::get<0>(my_input).reset_receiver(f)
```

<a id="sym-1832719"></a>

## reserving_port::reserving_port_operation::reserving_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 288 · function

```
reserving_port::reserving_port_operation::reserving_port_operation(const T & e,op_type t __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo & info))
```

AST · строки 288–290

```
288 Инициализирует — : type(char(t)), my_arg(const_cast<T*>(&e)) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(&info))
290 Пустое тело функции.
```

<a id="sym-1832720"></a>

## reserving_port::reserving_port_operation::reserving_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 292 · function

```
reserving_port::reserving_port_operation::reserving_port_operation(const T & e,op_type t)
```

AST · строки 292–293

```
293 Инициализирует — : type(char(t)), my_arg(const_cast<T*>(&e)), metainfo(nullptr)
293 Пустое тело функции.
```

<a id="sym-1832721"></a>

## reserving_port::reserving_port_operation::reserving_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 295 · function

```
reserving_port::reserving_port_operation::reserving_port_operation(const predecessor_type & s,op_type t)
```

AST · строки 295–296

```
295 Инициализирует — : type(char(t)), my_pred(const_cast<predecessor_type *>(&s))
296 Пустое тело функции.
```

<a id="sym-1832722"></a>

## reserving_port::reserving_port_operation::reserving_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 297 · function

```
reserving_port::reserving_port_operation::reserving_port_operation(op_type t)
```

AST · строки 297–297

```
297 Инициализирует — : type(char(t))
297 Пустое тело функции.
```

<a id="sym-1832723"></a>

## reserving_port::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 304 · function

```
void reserving_port::handle_operations(reserving_port_operation * op_list)
```

AST с фрагментами · строки 304–366

```
305 Объявляет — reserving_port_operation *current;
306 Объявляет — bool was_missing_predecessors = false;
307 Цикл с условием — while(op_list)
308   Записывает в current значение op_list
309   Записывает в op_list значение op_list->next
310   Выбор ветви — switch(current->type)
311     Ветка reg_pred
312       Записывает в was_missing_predecessors значение my_predecessors.empty()
313       Вызывает my_predecessors.add(*(current->my_pred))
314       Если ( was_missing_predecessors )
315         Операция — (void) my_join->decrement_port_count()
317       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
318       Выходит из ближайшего цикла или switch — break;
319     Ветка rem_pred
320       Если ( !my_predecessors.empty() )
321         Вызывает my_predecessors.remove(*(current->my_pred))
322         Если ( my_predecessors.empty() )
323           Вызывает my_join->increment_port_count()
326       Вызывает current->status.store( SUCCEEDED, std::memory_order_release )
327       Выходит из ближайшего цикла или switch — break;
328     Ветка res_item
329       Если ( reserved )
330         Вызывает current->status.store( FAILED, std::memory_order_release)
332       Иначе
333         Объявляет — bool reserve_result = false;
334         Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
335           Если (current->metainfo)
336             Записывает в reserve_result значение my_predecessors.try_reserve(*(current->my_arg), *(current->metainfo))
338           Фрагмент с неоднозначным синтаксисом — else
341         Записывает в reserve_result значение my_predecessors.try_reserve(*(current->my_arg))
343         Если (reserve_result)
344           Записывает в reserved значение true
345           Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
346         Иначе
347           Если ( my_predecessors.empty() )
348             Вызывает my_join->increment_port_count()
350           Вызывает current->status.store( FAILED, std::memory_order_release)
353       Выходит из ближайшего цикла или switch — break;
354     Ветка rel_res
355       Записывает в reserved значение false
356       Вызывает my_predecessors.try_release( )
357       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
358       Выходит из ближайшего цикла или switch — break;
359     Ветка con_res
360       Записывает в reserved значение false
361       Вызывает my_predecessors.try_consume( )
362       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
363       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832724"></a>

## reserving_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 372 · function

```
graph_task * reserving_port::try_put_task(const T &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 372–374

```
373 Возвращает nullptr
```

<a id="sym-1832725"></a>

## reserving_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 377 · function

```
graph_task * reserving_port::try_put_task(const T &,const message_metainfo &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 377–377

```
377 Возвращает nullptr
```

<a id="sym-1832726"></a>

## reserving_port::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 380 · function

```
graph & reserving_port::graph_reference() const
```

Границы Ctags · строки 380–382

```
381 Возвращает my_join->graph_ref
```

<a id="sym-1832727"></a>

## reserving_port::reserving_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 387 · function

```
reserving_port::reserving_port()
```

AST · строки 387–389

```
387 Инициализирует — : my_join(nullptr), my_predecessors(this), reserved(false)
388 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832728"></a>

## reserving_port::reserving_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 392 · prototype

```
reserving_port::reserving_port(const reserving_port &)
```

Явное объявление · строки 392–392

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832729"></a>

## reserving_port::set_join_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 394 · function

```
void reserving_port::set_join_node_pointer(reserving_forwarding_base * join)
```

Выполняет присваивание my_join из join. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–396

```
395 Записывает в my_join значение join
```

<a id="sym-1832730"></a>

## reserving_port::register_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 399 · function

```
bool reserving_port::register_predecessor(predecessor_type & src)
```

AST · строки 399–403

```
400 Объявляет — reserving_port_operation op_data(src, reg_pred);
401 Вызывает my_aggregator.execute(&op_data)
402 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832731"></a>

## reserving_port::remove_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 406 · function

```
bool reserving_port::remove_predecessor(predecessor_type & src)
```

AST · строки 406–410

```
407 Объявляет — reserving_port_operation op_data(src, rem_pred);
408 Вызывает my_aggregator.execute(&op_data)
409 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832732"></a>

## reserving_port::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 413 · function

```
bool reserving_port::reserve(T & v)
```

AST · строки 413–417

```
414 Объявляет — reserving_port_operation op_data(v, res_item);
415 Вызывает my_aggregator.execute(&op_data)
416 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832733"></a>

## reserving_port::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 420 · function

```
bool reserving_port::reserve(T & v,message_metainfo & metainfo)
```

AST · строки 420–424

```
421 Объявляет — reserving_port_operation op_data(v, res_item, metainfo);
422 Вызывает my_aggregator.execute(&op_data)
423 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832734"></a>

## reserving_port::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 428 · function

```
void reserving_port::release()
```

AST · строки 428–431

```
429 Объявляет — reserving_port_operation op_data(rel_res);
430 Вызывает my_aggregator.execute(&op_data)
```

<a id="sym-1832735"></a>

## reserving_port::consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 434 · function

```
void reserving_port::consume()
```

AST · строки 434–437

```
435 Объявляет — reserving_port_operation op_data(con_res);
436 Вызывает my_aggregator.execute(&op_data)
```

<a id="sym-1832736"></a>

## reserving_port::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 439 · function

```
void reserving_port::reset_receiver(reset_flags f)
```

AST · строки 439–445

```
440 Если (f & rf_clear_edges)
440   Вызывает my_predecessors.clear()
441 Иначе
442   Вызывает my_predecessors.reset()
443 Записывает в reserved значение false
444 Вызывает __TBB_ASSERT(!(f&rf_clear_edges) || my_predecessors.empty(), "port edges not removed")
```

<a id="sym-1832737"></a>

## queueing_port::queueing_port_operation::queueing_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 480 · function

```
queueing_port::queueing_port_operation::queueing_port_operation(const T & e,op_type t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & info))
```

AST · строки 480–484

```
481 Инициализирует — : type(char(t)), my_val(e), my_arg(nullptr) , bypass_t(nullptr) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(const_cast<message_metainfo*>(&info)))
484 Пустое тело функции.
```

<a id="sym-1832738"></a>

## queueing_port::queueing_port_operation::queueing_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 486 · function

```
queueing_port::queueing_port_operation::queueing_port_operation(const T * p,op_type t __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo & info))
```

AST · строки 486–490

```
486 Инициализирует — : type(char(t)), my_arg(const_cast<T*>(p)) , bypass_t(nullptr) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(&info))
490 Пустое тело функции.
```

<a id="sym-1832739"></a>

## queueing_port::queueing_port_operation::queueing_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 492 · function

```
queueing_port::queueing_port_operation::queueing_port_operation(const T * p,op_type t)
```

AST · строки 492–494

```
493 Инициализирует — : type(char(t)), my_arg(const_cast<T*>(p)), bypass_t(nullptr), metainfo(nullptr)
494 Пустое тело функции.
```

<a id="sym-1832740"></a>

## queueing_port::queueing_port_operation::queueing_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 497 · function

```
queueing_port::queueing_port_operation::queueing_port_operation(op_type t)
```

AST · строки 497–500

```
497 Инициализирует — : type(char(t)), my_arg(nullptr) , bypass_t(nullptr) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(nullptr))
500 Пустое тело функции.
```

<a id="sym-1832741"></a>

## queueing_port::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 507 · function

```
void queueing_port::handle_operations(queueing_port_operation * op_list)
```

AST · строки 507–555

```
508 Объявляет — queueing_port_operation *current;
509 Объявляет — bool was_empty;
510 Цикл с условием — while(op_list)
511   Записывает в current значение op_list
512   Записывает в op_list значение op_list->next
513   Выбор ветви — switch(current->type)
514     Ветка try__put_task
515       Объявляет — graph_task* rtask = nullptr;
516       Записывает в was_empty значение this->buffer_empty()
517       Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
518         Вызывает __TBB_ASSERT(current->metainfo, nullptr)
519         Вызывает this->push_back(current->my_val, *(current->metainfo))
520         Ветка препроцессора — #else
521           Вызывает this->push_back(current->my_val)
523       Если (was_empty)
523         Записывает в rtask значение my_join->decrement_port_count(false)
524       Иначе
525         Записывает в rtask значение SUCCESSFULLY_ENQUEUED
526       Записывает в current->bypass_t значение rtask
527       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
529       Выходит из ближайшего цикла или switch — break;
530     Ветка get__item
531       Если (!this->buffer_empty())
532         Вызывает __TBB_ASSERT(current->my_arg, nullptr)
533         Записывает в *(current->my_arg) значение this->front()
534         Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
535           Если (current->metainfo)
536             Записывает в *(current->metainfo) значение this->front_metainfo()
539         Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
541       Иначе
542         Вызывает current->status.store( FAILED, std::memory_order_release)
544       Выходит из ближайшего цикла или switch — break;
545     Ветка res_port
546       Вызывает __TBB_ASSERT(this->my_item_valid(this->my_head), "No item to reset")
547       Вызывает this->destroy_front()
548       Если (this->my_item_valid(this->my_head))
549         Операция — (void)my_join->decrement_port_count(true)
551       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
552       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832742"></a>

## queueing_port::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 564 · function

```
graph_task * queueing_port::try_put_task_impl(const T & v __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 564–570

```
565 Объявляет — queueing_port_operation op_data(v, try__put_task __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
566 Вызывает my_aggregator.execute(&op_data)
567 Вызывает __TBB_ASSERT(op_data.status == SUCCEEDED || !op_data.bypass_t, "inconsistent return from aggregator")
568 Если (!op_data.bypass_t)
568   Возвращает SUCCESSFULLY_ENQUEUED
569 Возвращает op_data.bypass_t
```

<a id="sym-1832743"></a>

## queueing_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 573 · function

```
graph_task * queueing_port::try_put_task(const T & v)
```

AST с фрагментами · строки 573–575

```
574 Возвращает try_put_task_impl(v __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832744"></a>

## queueing_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 578 · function

```
graph_task * queueing_port::try_put_task(const T & v,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами v, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–580

```
579 Возвращает try_put_task_impl(v, metainfo)
```

<a id="sym-1832745"></a>

## queueing_port::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 583 · function

```
graph & queueing_port::graph_reference() const
```

Границы Ctags · строки 583–585

```
584 Возвращает my_join->graph_ref
```

<a id="sym-1832746"></a>

## queueing_port::queueing_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 590 · function

```
queueing_port::queueing_port()
```

AST · строки 590–593

```
590 Инициализирует — : item_buffer<T>()
591 Записывает в my_join значение nullptr
592 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832747"></a>

## queueing_port::queueing_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 596 · prototype

```
queueing_port::queueing_port(const queueing_port &)
```

Явное объявление · строки 596–596

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832748"></a>

## queueing_port::set_join_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 599 · function

```
void queueing_port::set_join_node_pointer(queueing_forwarding_base * join)
```

Выполняет присваивание my_join из join. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 599–601

```
600 Записывает в my_join значение join
```

<a id="sym-1832749"></a>

## queueing_port::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 603 · function

```
bool queueing_port::get_item(T & v)
```

AST · строки 603–607

```
604 Объявляет — queueing_port_operation op_data(&v, get__item);
605 Вызывает my_aggregator.execute(&op_data)
606 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832750"></a>

## queueing_port::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 610 · function

```
bool queueing_port::get_item(T & v,message_metainfo & metainfo)
```

AST · строки 610–614

```
611 Объявляет — queueing_port_operation op_data(&v, get__item, metainfo);
612 Вызывает my_aggregator.execute(&op_data)
613 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832751"></a>

## queueing_port::reset_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 619 · function

```
void queueing_port::reset_port()
```

AST · строки 619–623

```
620 Объявляет — queueing_port_operation op_data(res_port);
621 Вызывает my_aggregator.execute(&op_data)
622 Завершает вызов без значения
```

<a id="sym-1832752"></a>

## queueing_port::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 625 · function

```
void queueing_port::reset_receiver(reset_flags)
```

AST · строки 625–627

```
626 Вызывает item_buffer<T>::reset()
```

<a id="sym-1832753"></a>

## key_to_count_functor::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 650 · function

```
const K & key_to_count_functor::operator ()(const table_item_type & v)
```

Границы Ctags · строки 650–650

```
650 Возвращает v.my_key
```

<a id="sym-1832754"></a>

## key_matching_port::key_matching_port_operation::key_matching_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 696 · function

```
key_matching_port::key_matching_port_operation::key_matching_port_operation(const input_type & e,op_type t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & info))
```

AST · строки 696–699

```
698 Инициализирует — : type(char(t)), my_val(e), my_arg(nullptr) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(const_cast<message_metainfo*>(&info)))
699 Пустое тело функции.
```

<a id="sym-1832755"></a>

## key_matching_port::key_matching_port_operation::key_matching_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 702 · function

```
key_matching_port::key_matching_port_operation::key_matching_port_operation(const input_type * p,op_type t __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo & info))
```

AST · строки 702–705

```
704 Инициализирует — : type(char(t)), my_arg(const_cast<input_type*>(p)) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(&info))
705 Пустое тело функции.
```

<a id="sym-1832756"></a>

## key_matching_port::key_matching_port_operation::key_matching_port_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 708 · function

```
key_matching_port::key_matching_port_operation::key_matching_port_operation(op_type t)
```

AST · строки 708–708

```
708 Инициализирует — : type(char(t)), my_arg(nullptr)
708 Пустое тело функции.
```

<a id="sym-1832757"></a>

## key_matching_port::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 715 · function

```
void key_matching_port::handle_operations(key_matching_port_operation * op_list)
```

AST · строки 715–759

```
716 Объявляет — key_matching_port_operation *current;
717 Цикл с условием — while(op_list)
718   Записывает в current значение op_list
719   Записывает в op_list значение op_list->next
720   Выбор ветви — switch(current->type)
721     Ветка try__put
722       Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
723         Вызывает __TBB_ASSERT(current->metainfo, nullptr)
724         Объявляет — bool was_inserted = this->insert_with_key(current->my_val, *(current->metainfo));
725         Ветка препроцессора — #else
726           Объявляет — bool was_inserted = this->insert_with_key(current->my_val);
729       Вызывает current->status.store( was_inserted ? SUCCEEDED : FAILED, std::memory_order_release)
731       Выходит из ближайшего цикла или switch — break;
732     Ветка get__item
734       Вызывает __TBB_ASSERT(current->my_arg, nullptr)
735       Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
736         Вызывает __TBB_ASSERT(current->metainfo, nullptr)
737         Объявляет — bool find_result = this->find_with_key(my_join->current_key, *(current->my_arg), *(current->metainfo));
739         Ветка препроцессора — #else
740           Объявляет — bool find_result = this->find_with_key(my_join->current_key, *(current->my_arg));
742       Ветка препроцессора — #if TBB_USE_DEBUG
743         Если (!find_result)
744           Вызывает __TBB_ASSERT(false, "Failed to find item corresponding to current_key.")
746         Ветка препроцессора — #else
747           Вызывает tbb::detail::suppress_unused_warning(find_result)
749       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
751       Выходит из ближайшего цикла или switch — break;
752     Ветка res_port
754       Вызывает this->delete_with_key(my_join->current_key)
755       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
756       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832758"></a>

## key_matching_port::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 766 · function

```
graph_task * key_matching_port::try_put_task_impl(const input_type & v __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 766–776

```
767 Объявляет — key_matching_port_operation op_data(v, try__put __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
768 Объявляет — graph_task* rtask = nullptr;
769 Вызывает my_aggregator.execute(&op_data)
770 Если (op_data.status == SUCCEEDED)
771   Записывает в rtask значение my_join->increment_key_count((*(this->get_key_func()))(v))
773   Если (!rtask)
773     Записывает в rtask значение SUCCESSFULLY_ENQUEUED
775 Возвращает rtask
```

<a id="sym-1832759"></a>

## key_matching_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 778 · function

```
graph_task * key_matching_port::try_put_task(const input_type & v)
```

AST с фрагментами · строки 778–780

```
779 Возвращает try_put_task_impl(v __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832760"></a>

## key_matching_port::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 783 · function

```
graph_task * key_matching_port::try_put_task(const input_type & v,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами v, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–785

```
784 Возвращает try_put_task_impl(v, metainfo)
```

<a id="sym-1832761"></a>

## key_matching_port::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 788 · function

```
graph & key_matching_port::graph_reference() const
```

Границы Ctags · строки 788–790

```
789 Возвращает my_join->graph_ref
```

<a id="sym-1832762"></a>

## key_matching_port::key_matching_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 794 · function

```
key_matching_port::key_matching_port()
```

AST · строки 794–797

```
794 Инициализирует — : receiver<input_type>(), buffer_type()
795 Записывает в my_join значение nullptr
796 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832763"></a>

## key_matching_port::key_matching_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 800 · prototype

```
key_matching_port::key_matching_port(const key_matching_port &)
```

Явное объявление · строки 800–800

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832764"></a>

## key_matching_port::~key_matching_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 806 · function

```
key_matching_port::~key_matching_port()
```

AST · строки 806–806

```
806 Пустое тело функции.
```

<a id="sym-1832765"></a>

## key_matching_port::set_join_node_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 808 · function

```
void key_matching_port::set_join_node_pointer(forwarding_base * join)
```

AST · строки 808–810

```
809 Записывает в my_join значение dynamic_cast<matching_forwarding_base<key_type>*>(join)
```

<a id="sym-1832766"></a>

## key_matching_port::set_my_key_func

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 812 · function

```
void key_matching_port::set_my_key_func(type_to_key_func_type * f)
```

Передаёт управление this->set_key_func с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 812–812

```
812 Вызывает this->set_key_func(f)
```

<a id="sym-1832767"></a>

## key_matching_port::get_my_key_func

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 814 · function

```
type_to_key_func_type * key_matching_port::get_my_key_func()
```

Возвращает результат this->get_key_func без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–814

```
814 Возвращает this->get_key_func()
```

<a id="sym-1832768"></a>

## key_matching_port::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 816 · function

```
bool key_matching_port::get_item(input_type & v)
```

AST · строки 816–821

```
818 Объявляет — key_matching_port_operation op_data(&v, get__item);
819 Вызывает my_aggregator.execute(&op_data)
820 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832769"></a>

## key_matching_port::get_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 824 · function

```
bool key_matching_port::get_item(input_type & v,message_metainfo & metainfo)
```

AST · строки 824–829

```
826 Объявляет — key_matching_port_operation op_data(&v, get__item, metainfo);
827 Вызывает my_aggregator.execute(&op_data)
828 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832770"></a>

## key_matching_port::reset_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 834 · function

```
void key_matching_port::reset_port()
```

AST · строки 834–838

```
835 Объявляет — key_matching_port_operation op_data(res_port);
836 Вызывает my_aggregator.execute(&op_data)
837 Завершает вызов без значения
```

<a id="sym-1832771"></a>

## key_matching_port::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 840 · function

```
void key_matching_port::reset_receiver(reset_flags)
```

Передаёт управление buffer_type::reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 840–842

```
841 Вызывает buffer_type::reset()
```

<a id="sym-1832772"></a>

## join_node_FE::join_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 867 · function

```
join_node_FE::join_node_FE(graph & g)
```

AST · строки 867–870

```
867 Инициализирует — : reserving_forwarding_base(g), my_node(nullptr)
868 Записывает в ports_with_no_inputs значение N
869 Вызывает join_helper<N>::set_join_node_pointer(my_inputs, this)
```

<a id="sym-1832773"></a>

## join_node_FE::join_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 872 · function

```
join_node_FE::join_node_FE(const join_node_FE & other)
```

AST · строки 872–875

```
872 Инициализирует — : reserving_forwarding_base((other.reserving_forwarding_base::graph_ref)), my_node(nullptr)
873 Записывает в ports_with_no_inputs значение N
874 Вызывает join_helper<N>::set_join_node_pointer(my_inputs, this)
```

<a id="sym-1832774"></a>

## join_node_FE::set_my_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 877 · function

```
void join_node_FE::set_my_node(base_node_type * new_my_node)
```

Выполняет присваивание my_node из new_my_node. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 877–877

```
877 Записывает в my_node значение new_my_node
```

<a id="sym-1832775"></a>

## join_node_FE::increment_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 879 · function

```
void join_node_FE::increment_port_count()
```

AST · строки 879–881

```
880 Операция — ++ports_with_no_inputs
```

<a id="sym-1832776"></a>

## join_node_FE::decrement_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 884 · function

```
graph_task * join_node_FE::decrement_port_count()
```

AST · строки 884–894

```
885 Если (ports_with_no_inputs.fetch_sub(1) == 1)
886   Если (is_graph_active(this->graph_ref))
887     Объявляет — d1::small_object_allocator allocator{};
888     Операция — typedef forward_task_bypass<base_node_type> task_type;
889     Объявляет — graph_task* t = allocator.new_object<task_type>(graph_ref, allocator, *my_node);
890     Вызывает spawn_in_graph_arena(this->graph_ref, *t)
893 Возвращает nullptr
```

<a id="sym-1832777"></a>

## join_node_FE::input_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 896 · function

```
input_type & join_node_FE::input_ports()
```

Границы Ctags · строки 896–896

```
896 Возвращает my_inputs
```

<a id="sym-1832778"></a>

## join_node_FE::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 900 · function

```
void join_node_FE::reset(reset_flags f)
```

AST · строки 900–904

```
902 Записывает в ports_with_no_inputs значение N
903 Вызывает join_helper<N>::reset_inputs(my_inputs, f)
```

<a id="sym-1832779"></a>

## join_node_FE::tuple_build_may_succeed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 908 · function

```
bool join_node_FE::tuple_build_may_succeed()
```

Возвращает результат применения оператора ! к ports_with_no_inputs.

AST · строки 908–910

```
909 Возвращает !ports_with_no_inputs
```

<a id="sym-1832780"></a>

## join_node_FE::try_to_make_tuple

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 912 · function

```
bool join_node_FE::try_to_make_tuple(output_type & out)
```

AST · строки 912–915

```
913 Если (ports_with_no_inputs)
913   Возвращает false
914 Возвращает join_helper<N>::reserve(my_inputs, out)
```

<a id="sym-1832781"></a>

## join_node_FE::try_to_make_tuple

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 918 · function

```
bool join_node_FE::try_to_make_tuple(output_type & out,message_metainfo & metainfo)
```

AST · строки 918–921

```
919 Если (ports_with_no_inputs)
919   Возвращает false
920 Возвращает join_helper<N>::reserve(my_inputs, out, metainfo)
```

<a id="sym-1832782"></a>

## join_node_FE::tuple_accepted

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 924 · function

```
void join_node_FE::tuple_accepted()
```

AST · строки 924–926

```
925 Вызывает join_helper<N>::consume_reservations(my_inputs)
```

<a id="sym-1832783"></a>

## join_node_FE::tuple_rejected

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 927 · function

```
void join_node_FE::tuple_rejected()
```

AST · строки 927–929

```
928 Вызывает join_helper<N>::release_reservations(my_inputs)
```

<a id="sym-1832784"></a>

## join_node_FE::join_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 944 · function

```
join_node_FE::join_node_FE(graph & g)
```

AST · строки 944–947

```
944 Инициализирует — : queueing_forwarding_base(g), my_node(nullptr)
945 Записывает в ports_with_no_items значение N
946 Вызывает join_helper<N>::set_join_node_pointer(my_inputs, this)
```

<a id="sym-1832785"></a>

## join_node_FE::join_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 949 · function

```
join_node_FE::join_node_FE(const join_node_FE & other)
```

AST · строки 949–952

```
949 Инициализирует — : queueing_forwarding_base((other.queueing_forwarding_base::graph_ref)), my_node(nullptr)
950 Записывает в ports_with_no_items значение N
951 Вызывает join_helper<N>::set_join_node_pointer(my_inputs, this)
```

<a id="sym-1832786"></a>

## join_node_FE::set_my_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 955 · function

```
void join_node_FE::set_my_node(base_node_type * new_my_node)
```

Выполняет присваивание my_node из new_my_node. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 955–955

```
955 Записывает в my_node значение new_my_node
```

<a id="sym-1832787"></a>

## join_node_FE::reset_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 957 · function

```
void join_node_FE::reset_port_count()
```

Выполняет присваивание ports_with_no_items из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 957–959

```
958 Записывает в ports_with_no_items значение N
```

<a id="sym-1832788"></a>

## join_node_FE::decrement_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 962 · function

```
graph_task * join_node_FE::decrement_port_count(bool handle_task)
```

AST · строки 962–975

```
964 Если (ports_with_no_items.fetch_sub(1) == 1)
965   Если (is_graph_active(this->graph_ref))
966     Объявляет — d1::small_object_allocator allocator{};
967     Операция — typedef forward_task_bypass<base_node_type> task_type;
968     Объявляет — graph_task* t = allocator.new_object<task_type>(graph_ref, allocator, *my_node);
969     Если ( !handle_task )
970       Возвращает t
971     Вызывает spawn_in_graph_arena(this->graph_ref, *t)
974 Возвращает nullptr
```

<a id="sym-1832789"></a>

## join_node_FE::input_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 977 · function

```
input_type & join_node_FE::input_ports()
```

Границы Ctags · строки 977–977

```
977 Возвращает my_inputs
```

<a id="sym-1832790"></a>

## join_node_FE::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 981 · function

```
void join_node_FE::reset(reset_flags f)
```

AST · строки 981–984

```
982 Вызывает reset_port_count()
983 Вызывает join_helper<N>::reset_inputs(my_inputs, f )
```

<a id="sym-1832791"></a>

## join_node_FE::tuple_build_may_succeed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 988 · function

```
bool join_node_FE::tuple_build_may_succeed()
```

Возвращает результат применения оператора ! к ports_with_no_items.

AST · строки 988–990

```
989 Возвращает !ports_with_no_items
```

<a id="sym-1832792"></a>

## join_node_FE::try_to_make_tuple

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 992 · function

```
bool join_node_FE::try_to_make_tuple(output_type & out)
```

AST · строки 992–995

```
993 Если (ports_with_no_items)
993   Возвращает false
994 Возвращает join_helper<N>::get_items(my_inputs, out)
```

<a id="sym-1832793"></a>

## join_node_FE::try_to_make_tuple

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 998 · function

```
bool join_node_FE::try_to_make_tuple(output_type & out,message_metainfo & metainfo)
```

AST · строки 998–1001

```
999 Если (ports_with_no_items)
999   Возвращает false
1000 Возвращает join_helper<N>::get_items(my_inputs, out, metainfo)
```

<a id="sym-1832794"></a>

## join_node_FE::tuple_accepted

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1004 · function

```
void join_node_FE::tuple_accepted()
```

AST · строки 1004–1007

```
1005 Вызывает reset_port_count()
1006 Вызывает join_helper<N>::reset_ports(my_inputs)
```

<a id="sym-1832795"></a>

## join_node_FE::tuple_rejected

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1008 · function

```
void join_node_FE::tuple_rejected()
```

AST · строки 1008–1010

```
1008 Пустое тело функции.
```

<a id="sym-1832796"></a>

## join_node_FE::key_matching_FE_operation::key_matching_FE_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1068 · function

```
join_node_FE::key_matching_FE_operation::key_matching_FE_operation(const unref_key_type & e,op_type t)
```

AST · строки 1068–1069

```
1068 Инициализирует — : type(char(t)), my_val(e), my_output(nullptr), bypass_t(nullptr)
1069 Пустое тело функции.
```

<a id="sym-1832797"></a>

## join_node_FE::key_matching_FE_operation::key_matching_FE_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1070 · function

```
join_node_FE::key_matching_FE_operation::key_matching_FE_operation(output_type * p,op_type t)
```

AST · строки 1070–1070

```
1070 Инициализирует — : type(char(t)), my_output(p), bypass_t(nullptr)
1070 Пустое тело функции.
```

<a id="sym-1832798"></a>

## join_node_FE::key_matching_FE_operation::key_matching_FE_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1072 · function

```
join_node_FE::key_matching_FE_operation::key_matching_FE_operation(output_type * p,op_type t,message_metainfo & info)
```

AST · строки 1072–1073

```
1073 Инициализирует — : type(char(t)), my_output(p), bypass_t(nullptr), metainfo(&info)
1073 Пустое тело функции.
```

<a id="sym-1832799"></a>

## join_node_FE::key_matching_FE_operation::key_matching_FE_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1076 · function

```
join_node_FE::key_matching_FE_operation::key_matching_FE_operation(op_type t)
```

AST · строки 1076–1076

```
1076 Инициализирует — : type(char(t)), my_output(nullptr), bypass_t(nullptr)
1076 Пустое тело функции.
```

<a id="sym-1832800"></a>

## join_node_FE::fill_output_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1086 · function

```
graph_task * join_node_FE::fill_output_buffer(unref_key_type & t)
```

AST с фрагментами · строки 1086–1110

```
1087 Объявляет — output_type l_out;
1088 Объявляет — graph_task* rtask = nullptr;
1089 Объявляет — bool do_fwd = this->buffer_empty() && is_graph_active(this->graph_ref);
1090 Записывает в this->current_key значение t
1091 Вызывает this->delete_with_key(this->current_key)
1092 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1093   Объявляет — message_metainfo metainfo;
1095 Если (join_helper<N>::get_items(my_inputs, l_out __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo)))
1096   Вызывает this->push_back(l_out __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
1097   Если (do_fwd)
1098     Объявляет — d1::small_object_allocator allocator{};
1099     Операция — typedef forward_task_bypass<base_node_type> task_type;
1100     Записывает в rtask значение allocator.new_object<task_type>(this->graph_ref, allocator, *my_node)
1101     Записывает в do_fwd значение false
1104   Вызывает join_helper<N>::reset_ports(my_inputs)
1106 Иначе
1107   Вызывает __TBB_ASSERT(false, "should have had something to push")
1109 Возвращает rtask
```

<a id="sym-1832801"></a>

## join_node_FE::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1112 · function

```
void join_node_FE::handle_operations(key_matching_FE_operation * op_list)
```

AST · строки 1112–1160

```
1113 Объявляет — key_matching_FE_operation *current;
1114 Цикл с условием — while(op_list)
1115   Записывает в current значение op_list
1116   Записывает в op_list значение op_list->next
1117   Выбор ветви — switch(current->type)
1118     Ветка res_count
1120       Вызывает this->destroy_front()
1121       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1123       Выходит из ближайшего цикла или switch — break;
1124     Ветка inc_count
1125       Объявляет — count_element_type *p = nullptr;
1126       Объявляет — unref_key_type &t = current->my_val;
1127       Если (!(this->find_ref_with_key(t,p)))
1128         Объявляет — count_element_type ev;
1129         Записывает в ev.my_key значение t
1130         Записывает в ev.my_value значение 0
1131         Вызывает this->insert_with_key(ev)
1132         Объявляет — bool found = this->find_ref_with_key(t, p);
1133         Вызывает __TBB_ASSERT_EX(found, "should find key after inserting it")
1135       Если (++(p->my_value) == size_t(N))
1136         Записывает в current->bypass_t значение fill_output_buffer(t)
1139       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1140       Выходит из ближайшего цикла или switch — break;
1141     Ветка may_succeed
1142       Вызывает current->status.store( this->buffer_empty() ? FAILED : SUCCEEDED, std::memory_order_release)
1143       Выходит из ближайшего цикла или switch — break;
1144     Ветка try_make
1145       Если (this->buffer_empty())
1146         Вызывает current->status.store( FAILED, std::memory_order_release)
1148       Иначе
1149         Записывает в *(current->my_output) значение this->front()
1150         Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1151           Если (current->metainfo)
1152             Записывает в *(current->metainfo) значение this->front_metainfo()
1155         Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1157       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832802"></a>

## join_node_FE::join_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1165 · function

```
join_node_FE::join_node_FE(graph & g,FunctionTuple & TtoK_funcs)
```

AST · строки 1165–1171

```
1165 Инициализирует — : forwarding_base_type(g), my_node(nullptr)
1166 Вызывает join_helper<N>::set_join_node_pointer(my_inputs, this)
1167 Вызывает join_helper<N>::set_key_functors(my_inputs, TtoK_funcs)
1168 Вызывает my_aggregator.initialize_handler(handler_type(this))
1169 Объявляет — TtoK_function_body_type *cfb = new TtoK_function_body_leaf_type(key_to_count_func());
1170 Вызывает this->set_key_func(cfb)
```

<a id="sym-1832803"></a>

## join_node_FE::join_node_FE

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1173 · function

```
join_node_FE::join_node_FE(const join_node_FE & other)
```

AST · строки 1173–1181

```
1173 Инициализирует — : forwarding_base_type((other.forwarding_base_type::graph_ref)), key_to_count_buffer_type(), output_buffer_type()
1175 Записывает в my_node значение nullptr
1176 Вызывает join_helper<N>::set_join_node_pointer(my_inputs, this)
1177 Вызывает join_helper<N>::copy_key_functors(my_inputs, const_cast<input_type &>(other.my_inputs))
1178 Вызывает my_aggregator.initialize_handler(handler_type(this))
1179 Объявляет — TtoK_function_body_type *cfb = new TtoK_function_body_leaf_type(key_to_count_func());
1180 Вызывает this->set_key_func(cfb)
```

<a id="sym-1832804"></a>

## join_node_FE::set_my_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1184 · function

```
void join_node_FE::set_my_node(base_node_type * new_my_node)
```

Выполняет присваивание my_node из new_my_node. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1184–1184

```
1184 Записывает в my_node значение new_my_node
```

<a id="sym-1832805"></a>

## join_node_FE::reset_port_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1186 · function

```
void join_node_FE::reset_port_count()
```

AST · строки 1186–1190

```
1187 Объявляет — key_matching_FE_operation op_data(res_count);
1188 Вызывает my_aggregator.execute(&op_data)
1189 Завершает вызов без значения
```

<a id="sym-1832806"></a>

## join_node_FE::increment_key_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1194 · function

```
graph_task * join_node_FE::increment_key_count(unref_key_type const & t)
```

AST · строки 1194–1198

```
1195 Объявляет — key_matching_FE_operation op_data(t, inc_count);
1196 Вызывает my_aggregator.execute(&op_data)
1197 Возвращает op_data.bypass_t
```

<a id="sym-1832807"></a>

## join_node_FE::input_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1200 · function

```
input_type & join_node_FE::input_ports()
```

Границы Ctags · строки 1200–1200

```
1200 Возвращает my_inputs
```

<a id="sym-1832808"></a>

## join_node_FE::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1204 · function

```
void join_node_FE::reset(reset_flags f)
```

AST · строки 1204–1210

```
1206 Вызывает join_helper<N>::reset_inputs(my_inputs, f)
1208 Вызывает key_to_count_buffer_type::reset()
1209 Вызывает output_buffer_type::reset()
```

<a id="sym-1832809"></a>

## join_node_FE::tuple_build_may_succeed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1214 · function

```
bool join_node_FE::tuple_build_may_succeed()
```

AST · строки 1214–1218

```
1215 Объявляет — key_matching_FE_operation op_data(may_succeed);
1216 Вызывает my_aggregator.execute(&op_data)
1217 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832810"></a>

## join_node_FE::try_to_make_tuple

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1222 · function

```
bool join_node_FE::try_to_make_tuple(output_type & out)
```

AST · строки 1222–1226

```
1223 Объявляет — key_matching_FE_operation op_data(&out,try_make);
1224 Вызывает my_aggregator.execute(&op_data)
1225 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832811"></a>

## join_node_FE::try_to_make_tuple

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1229 · function

```
bool join_node_FE::try_to_make_tuple(output_type & out,message_metainfo & metainfo)
```

AST · строки 1229–1233

```
1230 Объявляет — key_matching_FE_operation op_data(&out, try_make, metainfo);
1231 Вызывает my_aggregator.execute(&op_data)
1232 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832812"></a>

## join_node_FE::tuple_accepted

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1236 · function

```
void join_node_FE::tuple_accepted()
```

Передаёт управление reset_port_count без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1236–1238

```
1237 Вызывает reset_port_count()
```

<a id="sym-1832813"></a>

## join_node_FE::tuple_rejected

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1240 · function

```
void join_node_FE::tuple_rejected()
```

AST · строки 1240–1242

```
1240 Пустое тело функции.
```

<a id="sym-1832814"></a>

## join_node_base::join_node_base_operation::join_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1281 · function

```
join_node_base::join_node_base_operation::join_node_base_operation(const output_type & e,op_type t __TBB_FLOW_GRAPH_METAINFO_ARG (message_metainfo & info))
```

AST · строки 1281–1283

```
1282 Инициализирует — : type(char(t)), my_arg(const_cast<output_type*>(&e)), bypass_t(nullptr) __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo(&info))
1283 Пустое тело функции.
```

<a id="sym-1832815"></a>

## join_node_base::join_node_base_operation::join_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1285 · function

```
join_node_base::join_node_base_operation::join_node_base_operation(const output_type & e,op_type t)
```

AST · строки 1285–1286

```
1286 Инициализирует — : type(char(t)), my_arg(const_cast<output_type*>(&e)), bypass_t(nullptr), metainfo(nullptr)
1286 Пустое тело функции.
```

<a id="sym-1832816"></a>

## join_node_base::join_node_base_operation::join_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1288 · function

```
join_node_base::join_node_base_operation::join_node_base_operation(const successor_type & s,op_type t)
```

AST · строки 1288–1289

```
1288 Инициализирует — : type(char(t)), my_succ(const_cast<successor_type *>(&s)), bypass_t(nullptr)
1289 Пустое тело функции.
```

<a id="sym-1832817"></a>

## join_node_base::join_node_base_operation::join_node_base_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1290 · function

```
join_node_base::join_node_base_operation::join_node_base_operation(op_type t)
```

AST · строки 1290–1290

```
1290 Инициализирует — : type(char(t)), bypass_t(nullptr)
1290 Пустое тело функции.
```

<a id="sym-1832818"></a>

## join_node_base::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1298 · function

```
void join_node_base::handle_operations(join_node_base_operation * op_list)
```

AST с фрагментами · строки 1298–1388

```
1299 Объявляет — join_node_base_operation *current;
1300 Цикл с условием — while(op_list)
1301   Записывает в current значение op_list
1302   Записывает в op_list значение op_list->next
1303   Выбор ветви — switch(current->type)
1304     Ветка reg_succ
1305       Вызывает my_successors.register_successor(*(current->my_succ))
1306       Если (tuple_build_may_succeed() && !forwarder_busy && is_graph_active(my_graph))
1307         Объявляет — d1::small_object_allocator allocator{};
1308         Операция — typedef forward_task_bypass< join_node_base<JP, InputTuple, OutputTuple> > task_type;
1309         Объявляет — graph_task* t = allocator.new_object<task_type>(my_graph, allocator, *this);
1310         Вызывает spawn_in_graph_arena(my_graph, *t)
1311         Записывает в forwarder_busy значение true
1313       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1315       Выходит из ближайшего цикла или switch — break;
1316     Ветка rem_succ
1317       Вызывает my_successors.remove_successor(*(current->my_succ))
1318       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1319       Выходит из ближайшего цикла или switch — break;
1320     Ветка try__get
1321       Если (tuple_build_may_succeed())
1322         Объявляет — bool make_tuple_result = false;
1323         Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1324           Если (current->metainfo)
1325             Записывает в make_tuple_result значение try_to_make_tuple(*(current->my_arg), *(current->metainfo))
1326           Фрагмент с неоднозначным синтаксисом — else
1329         Записывает в make_tuple_result значение try_to_make_tuple(*(current->my_arg))
1331         Если (make_tuple_result)
1332           Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1333             Если (current->metainfo)
1337               Перебор — for (auto waiter : current->metainfo->waiters())
1338                 Вызывает waiter->reserve(1)
1342           Вызывает tuple_accepted()
1343           Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1345         Иначе
1345           Вызывает current->status.store( FAILED, std::memory_order_release)
1347       Иначе
1347         Вызывает current->status.store( FAILED, std::memory_order_release)
1348       Выходит из ближайшего цикла или switch — break;
1349     Ветка do_fwrd_bypass
1350       Объявляет — bool build_succeeded;
1351       Объявляет — graph_task *last_task = nullptr;
1352       Объявляет — output_type out;
1360       Если (tuple_build_may_succeed())
1361         Тело цикла — do
1362           Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1363             Объявляет — message_metainfo metainfo;
1366           Записывает в build_succeeded значение try_to_make_tuple(out __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
1367           Если (build_succeeded)
1368             Объявляет — graph_task *new_task = my_successors.try_put_task(out __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
1370             Записывает в last_task значение combine_tasks(my_graph, last_task, new_task)
1371             Если (new_task)
1372               Вызывает tuple_accepted()
1374             Иначе
1375               Вызывает tuple_rejected()
1376               Записывает в build_succeeded значение false
1361         Условие продолжения — (build_succeeded)
1381       Записывает в current->bypass_t значение last_task
1382       Вызывает current->status.store( SUCCEEDED, std::memory_order_release)
1383       Записывает в forwarder_busy значение false
1385       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832819"></a>

## join_node_base::join_node_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1391 · function

```
join_node_base::join_node_base(graph & g)
```

AST · строки 1391–1396

```
1392 Инициализирует — : graph_node(g), input_ports_type(g), forwarder_busy(false), my_successors(this)
1394 Вызывает input_ports_type::set_my_node(this)
1395 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832820"></a>

## join_node_base::join_node_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1398 · function

```
join_node_base::join_node_base(const join_node_base & other)
```

AST · строки 1398–1404

```
1398 Инициализирует — : graph_node(other.graph_node::my_graph), input_ports_type(other), sender<OutputTuple>(), forwarder_busy(false), my_successors(this)
1402 Вызывает input_ports_type::set_my_node(this)
1403 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832821"></a>

## join_node_base::join_node_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1407 · function

```
join_node_base::join_node_base(graph & g,FunctionTuple f)
```

AST · строки 1407–1412

```
1408 Инициализирует — : graph_node(g), input_ports_type(g, f), forwarder_busy(false), my_successors(this)
1410 Вызывает input_ports_type::set_my_node(this)
1411 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832822"></a>

## join_node_base::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1414 · function

```
bool join_node_base::register_successor(successor_type & r)
```

AST · строки 1414–1418

```
1415 Объявляет — join_node_base_operation op_data(r, reg_succ);
1416 Вызывает my_aggregator.execute(&op_data)
1417 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832823"></a>

## join_node_base::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1420 · function

```
bool join_node_base::remove_successor(successor_type & r)
```

AST · строки 1420–1424

```
1421 Объявляет — join_node_base_operation op_data(r, rem_succ);
1422 Вызывает my_aggregator.execute(&op_data)
1423 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832824"></a>

## join_node_base::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1426 · function

```
bool join_node_base::try_get(output_type & v)
```

AST · строки 1426–1430

```
1427 Объявляет — join_node_base_operation op_data(v, try__get);
1428 Вызывает my_aggregator.execute(&op_data)
1429 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832825"></a>

## join_node_base::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1433 · function

```
bool join_node_base::try_get(output_type & v,message_metainfo & metainfo)
```

AST · строки 1433–1437

```
1434 Объявляет — join_node_base_operation op_data(v, try__get, metainfo);
1435 Вызывает my_aggregator.execute(&op_data)
1436 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1832826"></a>

## join_node_base::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1441 · function

```
void join_node_base::reset_node(reset_flags f)
```

AST · строки 1441–1444

```
1442 Вызывает input_ports_type::reset(f)
1443 Если (f & rf_clear_edges)
1443   Вызывает my_successors.clear()
```

<a id="sym-1832827"></a>

## join_node_base::forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1450 · function

```
graph_task * join_node_base::forward_task()
```

AST · строки 1450–1454

```
1451 Объявляет — join_node_base_operation op_data(do_fwrd_bypass);
1452 Вызывает my_aggregator.execute(&op_data)
1453 Возвращает op_data.bypass_t
```

<a id="sym-1832828"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1487 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1487–1487

```
1487 Инициализирует — : base_type(g)
1487 Пустое тело функции.
```

<a id="sym-1832829"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1488 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1488–1488

```
1488 Инициализирует — : base_type(other)
1488 Пустое тело функции.
```

<a id="sym-1832830"></a>

## key_from_message_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1494 · function

```
K key_from_message_body::operator ()(const T & t) const
```

AST · строки 1494–1496

```
1495 Возвращает key_from_message<K>(t)
```

<a id="sym-1832831"></a>

## key_from_message_body::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1501 · function

```
const K & key_from_message_body::operator ()(const T & t) const
```

Границы Ctags · строки 1501–1503

```
1502 Возвращает key_from_message<const K&>(t)
```

<a id="sym-1832832"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1524 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1524–1529

```
1524 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()) ) )
1528 Пустое тело функции.
```

<a id="sym-1832833"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1532 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1)
```

AST · строки 1532–1538

```
1532 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1) ) )
1537 Операция — static_assert(std::tuple_size<OutputTuple>::value == 2, "wrong number of body initializers");
```

<a id="sym-1832834"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1539 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1539–1539

```
1539 Инициализирует — : base_type(other)
1539 Пустое тело функции.
```

<a id="sym-1832835"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1559 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1559–1565

```
1559 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()) ) )
1564 Пустое тело функции.
```

<a id="sym-1832836"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1568 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2)
```

AST · строки 1568–1575

```
1568 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2) ) )
1574 Операция — static_assert(std::tuple_size<OutputTuple>::value == 3, "wrong number of body initializers");
```

<a id="sym-1832837"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1576 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1576–1576

```
1576 Инициализирует — : base_type(other)
1576 Пустое тело функции.
```

<a id="sym-1832838"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1598 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1598–1605

```
1598 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()) ) )
1604 Пустое тело функции.
```

<a id="sym-1832839"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1608 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3)
```

AST · строки 1608–1616

```
1608 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3) ) )
1615 Операция — static_assert(std::tuple_size<OutputTuple>::value == 4, "wrong number of body initializers");
```

<a id="sym-1832840"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1617 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1617–1617

```
1617 Инициализирует — : base_type(other)
1617 Пустое тело функции.
```

<a id="sym-1832841"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1641 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1641–1649

```
1641 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()), new type_to_key_function_body_leaf<T4, K, key_from_message_body<K,T4> >(key_from_message_body<K,T4>()) ) )
1648 Пустое тело функции.
```

<a id="sym-1832842"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1652 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3,Body4 body4)
```

AST · строки 1652–1661

```
1652 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3), new type_to_key_function_body_leaf<T4, K, Body4>(body4) ) )
1660 Операция — static_assert(std::tuple_size<OutputTuple>::value == 5, "wrong number of body initializers");
```

<a id="sym-1832843"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1662 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1662–1662

```
1662 Инициализирует — : base_type(other)
1662 Пустое тело функции.
```

<a id="sym-1832844"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1689 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1689–1698

```
1689 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()), new type_to_key_function_body_leaf<T4, K, key_from_message_body<K,T4> >(key_from_message_body<K,T4>()), new type_to_key_function_body_leaf<T5, K, key_from_message_body<K,T5> >(key_from_message_body<K,T5>()) ) )
1697 Пустое тело функции.
```

<a id="sym-1832845"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1701 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3,Body4 body4,Body5 body5)
```

AST · строки 1701–1711

```
1702 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3), new type_to_key_function_body_leaf<T4, K, Body4>(body4), new type_to_key_function_body_leaf<T5, K, Body5>(body5) ) )
1710 Операция — static_assert(std::tuple_size<OutputTuple>::value == 6, "wrong number of body initializers");
```

<a id="sym-1832846"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1712 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1712–1712

```
1712 Инициализирует — : base_type(other)
1712 Пустое тело функции.
```

<a id="sym-1832847"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1742 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1742–1752

```
1742 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()), new type_to_key_function_body_leaf<T4, K, key_from_message_body<K,T4> >(key_from_message_body<K,T4>()), new type_to_key_function_body_leaf<T5, K, key_from_message_body<K,T5> >(key_from_message_body<K,T5>()), new type_to_key_function_body_leaf<T6, K, key_from_message_body<K,T6> >(key_from_message_body<K,T6>()) ) )
1751 Пустое тело функции.
```

<a id="sym-1832848"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1756 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3,Body4 body4,Body5 body5,Body6 body6)
```

AST · строки 1756–1767

```
1757 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3), new type_to_key_function_body_leaf<T4, K, Body4>(body4), new type_to_key_function_body_leaf<T5, K, Body5>(body5), new type_to_key_function_body_leaf<T6, K, Body6>(body6) ) )
1766 Операция — static_assert(std::tuple_size<OutputTuple>::value == 7, "wrong number of body initializers");
```

<a id="sym-1832849"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1768 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1768–1768

```
1768 Инициализирует — : base_type(other)
1768 Пустое тело функции.
```

<a id="sym-1832850"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1800 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1800–1811

```
1800 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()), new type_to_key_function_body_leaf<T4, K, key_from_message_body<K,T4> >(key_from_message_body<K,T4>()), new type_to_key_function_body_leaf<T5, K, key_from_message_body<K,T5> >(key_from_message_body<K,T5>()), new type_to_key_function_body_leaf<T6, K, key_from_message_body<K,T6> >(key_from_message_body<K,T6>()), new type_to_key_function_body_leaf<T7, K, key_from_message_body<K,T7> >(key_from_message_body<K,T7>()) ) )
1810 Пустое тело функции.
```

<a id="sym-1832851"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1815 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3,Body4 body4,Body5 body5,Body6 body6,Body7 body7)
```

AST · строки 1815–1827

```
1816 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3), new type_to_key_function_body_leaf<T4, K, Body4>(body4), new type_to_key_function_body_leaf<T5, K, Body5>(body5), new type_to_key_function_body_leaf<T6, K, Body6>(body6), new type_to_key_function_body_leaf<T7, K, Body7>(body7) ) )
1826 Операция — static_assert(std::tuple_size<OutputTuple>::value == 8, "wrong number of body initializers");
```

<a id="sym-1832852"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1828 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1828–1828

```
1828 Инициализирует — : base_type(other)
1828 Пустое тело функции.
```

<a id="sym-1832853"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1862 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1862–1874

```
1862 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()), new type_to_key_function_body_leaf<T4, K, key_from_message_body<K,T4> >(key_from_message_body<K,T4>()), new type_to_key_function_body_leaf<T5, K, key_from_message_body<K,T5> >(key_from_message_body<K,T5>()), new type_to_key_function_body_leaf<T6, K, key_from_message_body<K,T6> >(key_from_message_body<K,T6>()), new type_to_key_function_body_leaf<T7, K, key_from_message_body<K,T7> >(key_from_message_body<K,T7>()), new type_to_key_function_body_leaf<T8, K, key_from_message_body<K,T8> >(key_from_message_body<K,T8>()) ) )
1873 Пустое тело функции.
```

<a id="sym-1832854"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1878 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3,Body4 body4,Body5 body5,Body6 body6,Body7 body7,Body8 body8)
```

AST · строки 1878–1891

```
1879 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3), new type_to_key_function_body_leaf<T4, K, Body4>(body4), new type_to_key_function_body_leaf<T5, K, Body5>(body5), new type_to_key_function_body_leaf<T6, K, Body6>(body6), new type_to_key_function_body_leaf<T7, K, Body7>(body7), new type_to_key_function_body_leaf<T8, K, Body8>(body8) ) )
1890 Операция — static_assert(std::tuple_size<OutputTuple>::value == 9, "wrong number of body initializers");
```

<a id="sym-1832855"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1892 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1892–1892

```
1892 Инициализирует — : base_type(other)
1892 Пустое тело функции.
```

<a id="sym-1832856"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1928 · function

```
unfolded_join_node::unfolded_join_node(graph & g)
```

AST · строки 1928–1941

```
1928 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, key_from_message_body<K,T0> >(key_from_message_body<K,T0>()), new type_to_key_function_body_leaf<T1, K, key_from_message_body<K,T1> >(key_from_message_body<K,T1>()), new type_to_key_function_body_leaf<T2, K, key_from_message_body<K,T2> >(key_from_message_body<K,T2>()), new type_to_key_function_body_leaf<T3, K, key_from_message_body<K,T3> >(key_from_message_body<K,T3>()), new type_to_key_function_body_leaf<T4, K, key_from_message_body<K,T4> >(key_from_message_body<K,T4>()), new type_to_key_function_body_leaf<T5, K, key_from_message_body<K,T5> >(key_from_message_body<K,T5>()), new type_to_key_function_body_leaf<T6, K, key_from_message_body<K,T6> >(key_from_message_body<K,T6>()), new type_to_key_function_body_leaf<T7, K, key_from_message_body<K,T7> >(key_from_message_body<K,T7>()), new type_to_key_function_body_leaf<T8, K, key_from_message_body<K,T8> >(key_from_message_body<K,T8>()), new type_to_key_function_body_leaf<T9, K, key_from_message_body<K,T9> >(key_from_message_body<K,T9>()) ) )
1940 Пустое тело функции.
```

<a id="sym-1832857"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1945 · function

```
unfolded_join_node::unfolded_join_node(graph & g,Body0 body0,Body1 body1,Body2 body2,Body3 body3,Body4 body4,Body5 body5,Body6 body6,Body7 body7,Body8 body8,Body9 body9)
```

AST · строки 1945–1959

```
1946 Инициализирует — : base_type(g, func_initializer_type( new type_to_key_function_body_leaf<T0, K, Body0>(body0), new type_to_key_function_body_leaf<T1, K, Body1>(body1), new type_to_key_function_body_leaf<T2, K, Body2>(body2), new type_to_key_function_body_leaf<T3, K, Body3>(body3), new type_to_key_function_body_leaf<T4, K, Body4>(body4), new type_to_key_function_body_leaf<T5, K, Body5>(body5), new type_to_key_function_body_leaf<T6, K, Body6>(body6), new type_to_key_function_body_leaf<T7, K, Body7>(body7), new type_to_key_function_body_leaf<T8, K, Body8>(body8), new type_to_key_function_body_leaf<T9, K, Body9>(body9) ) )
1958 Операция — static_assert(std::tuple_size<OutputTuple>::value == 10, "wrong number of body initializers");
```

<a id="sym-1832858"></a>

## unfolded_join_node::unfolded_join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1960 · function

```
unfolded_join_node::unfolded_join_node(const unfolded_join_node & other)
```

AST · строки 1960–1960

```
1960 Инициализирует — : base_type(other)
1960 Пустое тело функции.
```

<a id="sym-1832859"></a>

## input_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_join_impl.h, строка 1966 · function

```
std::tuple_element<N,typename JNT::input_ports_type>::type & input_port(JNT & jn)
```

Границы Ctags · строки 1966–1968

```
1967 Возвращает std::get<N>(jn.input_ports())
```

<a id="sym-1832860"></a>

## function_input_queue::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 29 · function

```
bool function_input_queue::empty() const
```

Возвращает результат this->buffer_empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает this->buffer_empty()
```

<a id="sym-1832861"></a>

## function_input_queue::front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 33 · function

```
const T & function_input_queue::front() const
```

Границы Ctags · строки 33–35

```
34 Возвращает this->item_buffer<T, A>::front()
```

<a id="sym-1832862"></a>

## function_input_queue::front_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 38 · function

```
const message_metainfo & function_input_queue::front_metainfo() const
```

Границы Ctags · строки 38–40

```
39 Возвращает this->item_buffer<T,A>::front_metainfo()
```

<a id="sym-1832863"></a>

## function_input_queue::pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 43 · function

```
void function_input_queue::pop()
```

Передаёт управление this->destroy_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает this->destroy_front()
```

<a id="sym-1832864"></a>

## function_input_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 47 · function

```
bool function_input_queue::push(T & t)
```

Возвращает результат this->push_back с аргументами  t . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает this->push_back( t )
```

<a id="sym-1832865"></a>

## function_input_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 52 · function

```
bool function_input_queue::push(T & t,const message_metainfo & metainfo)
```

Возвращает результат this->push_back с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает this->push_back(t, metainfo)
```

<a id="sym-1832866"></a>

## function_input_base::function_input_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 78 · function

```
function_input_base::function_input_base(graph & g,size_t max_concurrency,node_priority_t a_priority,bool is_no_throw)
```

AST · строки 78–86

```
79 Инициализирует — : my_graph_ref(g), my_max_concurrency(max_concurrency) , my_concurrency(0), my_priority(a_priority), my_is_no_throw(is_no_throw) , my_queue(!has_policy<rejecting, Policy>::value ? new input_queue_type() : nullptr) , my_predecessors(this) , forwarder_busy(false)
85 Вызывает my_aggregator.initialize_handler(handler_type(this))
```

<a id="sym-1832867"></a>

## function_input_base::function_input_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 89 · function

```
function_input_base::function_input_base(const function_input_base & src)
```

AST · строки 89–90

```
90 Инициализирует — : function_input_base(src.my_graph_ref, src.my_max_concurrency, src.my_priority, src.my_is_no_throw)
90 Пустое тело функции.
```

<a id="sym-1832868"></a>

## function_input_base::~function_input_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 96 · function

```
function_input_base::~function_input_base()
```

AST · строки 96–99

```
97 Операция — delete my_queue
98 Записывает в my_queue значение nullptr
```

<a id="sym-1832869"></a>

## function_input_base::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 101 · function

```
graph_task * function_input_base::try_put_task(const input_type & t)
```

AST с фрагментами · строки 101–103

```
102 Возвращает try_put_task_base(t __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1832870"></a>

## function_input_base::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 106 · function

```
graph_task * function_input_base::try_put_task(const input_type & t,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_base с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–108

```
107 Возвращает try_put_task_base(t, metainfo)
```

<a id="sym-1832871"></a>

## function_input_base::register_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 112 · function

```
bool function_input_base::register_predecessor(predecessor_type & src)
```

AST · строки 112–117

```
113 Объявляет — operation_type op_data(reg_pred);
114 Записывает в op_data.r значение &src
115 Вызывает my_aggregator.execute(&op_data)
116 Возвращает true
```

<a id="sym-1832872"></a>

## function_input_base::remove_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 120 · function

```
bool function_input_base::remove_predecessor(predecessor_type & src)
```

AST · строки 120–125

```
121 Объявляет — operation_type op_data(rem_pred);
122 Записывает в op_data.r значение &src
123 Вызывает my_aggregator.execute(&op_data)
124 Возвращает true
```

<a id="sym-1832873"></a>

## function_input_base::reset_function_input_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 129 · function

```
void function_input_base::reset_function_input_base(reset_flags f)
```

AST · строки 129–136

```
130 Записывает в my_concurrency значение 0
131 Если (my_queue)
132   Вызывает my_queue->reset()
134 Вызывает reset_receiver(f)
135 Записывает в forwarder_busy значение false
```

<a id="sym-1832874"></a>

## function_input_base::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 146 · function

```
void function_input_base::reset_receiver(reset_flags f)
```

AST · строки 146–151

```
147 Если ( f & rf_clear_edges)
147   Вызывает my_predecessors.clear()
148 Иначе
149   Вызывает my_predecessors.reset()
150 Вызывает __TBB_ASSERT(!(f & rf_clear_edges) || my_predecessors.empty(), "function_input_base reset failed")
```

<a id="sym-1832875"></a>

## function_input_base::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 153 · function

```
graph & function_input_base::graph_reference() const
```

Границы Ctags · строки 153–155

```
154 Возвращает my_graph_ref
```

<a id="sym-1832876"></a>

## function_input_base::try_get_postponed_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 157 · function

```
graph_task * function_input_base::try_get_postponed_task(const input_type & i)
```

AST · строки 157–161

```
158 Объявляет — operation_type op_data(i, app_body_bypass);
159 Вызывает my_aggregator.execute(&op_data)
160 Возвращает op_data.bypass_t
```

<a id="sym-1832877"></a>

## function_input_base::operation_type::operation_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 182 · function

```
function_input_base::operation_type::operation_type(const input_type & e,op_type t)
```

AST · строки 182–187

```
182 Инициализирует — : type(char(t)), elem(const_cast<input_type*>(&e)), bypass_t(nullptr) #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT , metainfo(nullptr)
187 Пустое тело функции.
```

<a id="sym-1832878"></a>

## function_input_base::operation_type::operation_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 189 · function

```
function_input_base::operation_type::operation_type(const input_type & e,op_type t,const message_metainfo & info)
```

AST · строки 189–191

```
189 Инициализирует — : type(char(t)), elem(const_cast<input_type*>(&e)), bypass_t(nullptr), metainfo(const_cast<message_metainfo*>(&info))
191 Пустое тело функции.
```

<a id="sym-1832879"></a>

## function_input_base::operation_type::operation_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 193 · function

```
function_input_base::operation_type::operation_type(op_type t)
```

AST · строки 193–193

```
193 Инициализирует — : type(char(t)), r(nullptr), bypass_t(nullptr)
193 Пустое тело функции.
```

<a id="sym-1832880"></a>

## function_input_base::perform_queued_requests

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 201 · function

```
graph_task * function_input_base::perform_queued_requests()
```

AST с фрагментами · строки 201–225

```
202 Объявляет — graph_task* new_task = nullptr;
203 Если (my_queue)
204   Если (!my_queue->empty())
205     Операция — ++my_concurrency
208     Записывает в new_task значение create_body_task(my_queue->front() __TBB_FLOW_GRAPH_METAINFO_ARG(my_queue->front_metainfo()))
211     Вызывает my_queue->pop()
214 Иначе
215   Объявляет — input_type i;
216   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
217     Объявляет — message_metainfo metainfo;
219   Если (my_predecessors.get_item(i __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo)))
220     Операция — ++my_concurrency
221     Записывает в new_task значение create_body_task(i __TBB_FLOW_GRAPH_METAINFO_ARG(std::move(metainfo)))
224 Возвращает new_task
```

<a id="sym-1832881"></a>

## function_input_base::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 226 · function

```
void function_input_base::handle_operations(operation_type * op_list)
```

AST · строки 226–265

```
227 Объявляет — operation_type* tmp;
228 Цикл с условием — while (op_list)
229   Записывает в tmp значение op_list
230   Записывает в op_list значение op_list->next
231   Выбор ветви — switch (tmp->type)
232     Ветка reg_pred
233       Вызывает my_predecessors.add(*(tmp->r))
234       Вызывает tmp->status.store(SUCCEEDED, std::memory_order_release)
235       Если (!forwarder_busy)
236         Записывает в forwarder_busy значение true
237         Вызывает spawn_forward_task()
239       Выходит из ближайшего цикла или switch — break;
240     Ветка rem_pred
241       Вызывает my_predecessors.remove(*(tmp->r))
242       Вызывает tmp->status.store(SUCCEEDED, std::memory_order_release)
243       Выходит из ближайшего цикла или switch — break;
244     Ветка app_body_bypass
245       Записывает в tmp->bypass_t значение nullptr
246       Вызывает __TBB_ASSERT(my_max_concurrency != 0, nullptr)
247       Операция — --my_concurrency
248       Если (my_concurrency<my_max_concurrency)
249         Записывает в tmp->bypass_t значение perform_queued_requests()
250       Вызывает tmp->status.store(SUCCEEDED, std::memory_order_release)
252       Выходит из ближайшего цикла или switch — break;
253     Ветка tryput_bypass
253       Вызывает internal_try_put_task(tmp)
253       Выходит из ближайшего цикла или switch — break;
254     Ветка try_fwd
254       Вызывает internal_forward(tmp)
254       Выходит из ближайшего цикла или switch — break;
255     Ветка occupy_concurrency
256       Если (my_concurrency < my_max_concurrency)
257         Операция — ++my_concurrency
258         Вызывает tmp->status.store(SUCCEEDED, std::memory_order_release)
259       Иначе
260         Вызывает tmp->status.store(FAILED, std::memory_order_release)
262       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1832882"></a>

## function_input_base::internal_try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 268 · function

```
void function_input_base::internal_try_put_task(operation_type * op)
```

AST с фрагментами · строки 268–285

```
269 Вызывает __TBB_ASSERT(my_max_concurrency != 0, nullptr)
270 Если (my_concurrency < my_max_concurrency)
271   Операция — ++my_concurrency
272   Объявляет — graph_task* new_task = create_body_task(*(op->elem) __TBB_FLOW_GRAPH_METAINFO_ARG(*(op->metainfo)));
274   Записывает в op->bypass_t значение new_task
275   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
276 Иначе
276   Если ( my_queue && my_queue->push(*(op->elem) __TBB_FLOW_GRAPH_METAINFO_ARG(*(op->metainfo))) )
279     Записывает в op->bypass_t значение SUCCESSFULLY_ENQUEUED
280     Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
281   Иначе
282     Записывает в op->bypass_t значение nullptr
283     Вызывает op->status.store(FAILED, std::memory_order_release)
```

<a id="sym-1832883"></a>

## function_input_base::internal_forward

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 288 · function

```
void function_input_base::internal_forward(operation_type * op)
```

AST · строки 288–298

```
289 Записывает в op->bypass_t значение nullptr
290 Если (my_concurrency < my_max_concurrency)
291   Записывает в op->bypass_t значение perform_queued_requests()
292 Если (op->bypass_t)
293   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
294 Иначе
295   Записывает в forwarder_busy значение false
296   Вызывает op->status.store(FAILED, std::memory_order_release)
```

<a id="sym-1832884"></a>

## function_input_base::internal_try_put_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 300 · function

```
graph_task * function_input_base::internal_try_put_bypass(const input_type & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 300–309

```
303 Объявляет — operation_type op_data(t, tryput_bypass __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
304 Вызывает my_aggregator.execute(&op_data)
305 Если ( op_data.status == SUCCEEDED )
306   Возвращает op_data.bypass_t
308 Возвращает nullptr
```

<a id="sym-1832885"></a>

## function_input_base::try_put_task_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 311 · function

```
graph_task * function_input_base::try_put_task_base(const input_type & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 311–320

```
314 Если ( my_is_no_throw )
315   Возвращает try_put_task_impl(t, has_policy<lightweight, Policy>() __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
317 Иначе
318   Возвращает try_put_task_impl(t, std::false_type() __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
```

<a id="sym-1832886"></a>

## function_input_base::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 322 · function

```
graph_task * function_input_base::try_put_task_impl(const input_type & t,std::true_type __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 322–335

```
325 Если ( my_max_concurrency == 0 )
326   Возвращает apply_body_bypass(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
327 Иначе
328   Объявляет — operation_type check_op(t, occupy_concurrency);
329   Вызывает my_aggregator.execute(&check_op)
330   Если ( check_op.status == SUCCEEDED )
331     Возвращает apply_body_bypass(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
333   Возвращает internal_try_put_bypass(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
```

<a id="sym-1832887"></a>

## function_input_base::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 337 · function

```
graph_task * function_input_base::try_put_task_impl(const input_type & t,std::false_type __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 337–345

```
340 Если ( my_max_concurrency == 0 )
341   Возвращает create_body_task(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
342 Иначе
343   Возвращает internal_try_put_bypass(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
```

<a id="sym-1832888"></a>

## function_input_base::apply_body_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 349 · function

```
graph_task * function_input_base::apply_body_bypass(const input_type & i __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 349–354

```
353 Возвращает static_cast<ImplType *>(this)->apply_body_impl_bypass(i __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
```

<a id="sym-1832889"></a>

## function_input_base::create_body_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 359 · function

```
graph_task * function_input_base::create_body_task(const input_type & input,Metainfo && metainfo)
```

AST с фрагментами · строки 359–381

```
364 Если (!is_graph_active(my_graph_ref))
365   Возвращает nullptr
368 Объявляет — d1::small_object_allocator allocator{};
369 Объявляет — graph_task* t = nullptr;
370 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
371   Если (!metainfo.empty())
372     Операция — using task_type = apply_body_task_bypass<class_type, input_type, trackable_messages_graph_task>;
373     Записывает в t значение allocator.new_object<task_type>(my_graph_ref, allocator, *this, input, my_priority, std::forward<Metainfo>(metainfo))
374   Фрагмент с неоднозначным синтаксисом — else
377 Операция — using task_type = apply_body_task_bypass<class_type, input_type>;
378 Записывает в t значение allocator.new_object<task_type>(my_graph_ref, allocator, *this, input, my_priority)
380 Возвращает t
```

<a id="sym-1832890"></a>

## function_input_base::forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 384 · function

```
graph_task * function_input_base::forward_task()
```

AST · строки 384–397

```
385 Объявляет — operation_type op_data(try_fwd);
386 Объявляет — graph_task* rval = nullptr;
387 Тело цикла — do
388   Записывает в op_data.status значение WAIT
389   Вызывает my_aggregator.execute(&op_data)
390   Если (op_data.status == SUCCEEDED)
391     Объявляет — graph_task* ttask = op_data.bypass_t;
392     Вызывает __TBB_ASSERT( ttask && ttask != SUCCESSFULLY_ENQUEUED, nullptr)
393     Записывает в rval значение combine_tasks(my_graph_ref, rval, ttask)
387 Условие продолжения — (op_data.status == SUCCEEDED)
396 Возвращает rval
```

<a id="sym-1832891"></a>

## function_input_base::create_forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 399 · function

```
graph_task * function_input_base::create_forward_task()
```

AST · строки 399–407

```
400 Если (!is_graph_active(my_graph_ref))
401   Возвращает nullptr
403 Объявляет — d1::small_object_allocator allocator{};
404 Операция — typedef forward_task_bypass<class_type> task_type;
405 Объявляет — graph_task* t = allocator.new_object<task_type>( graph_reference(), allocator, *this, my_priority );
406 Возвращает t
```

<a id="sym-1832892"></a>

## function_input_base::spawn_forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 410 · function

```
void function_input_base::spawn_forward_task()
```

AST · строки 410–415

```
411 Объявляет — graph_task* tp = create_forward_task();
412 Если (tp)
413   Вызывает spawn_in_graph_arena(graph_reference(), *tp)
```

<a id="sym-1832893"></a>

## function_input_base::priority

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 417 · function

```
node_priority_t function_input_base::priority() const
```

AST · строки 417–417

```
417 Возвращает my_priority
```

<a id="sym-1832894"></a>

## function_input::function_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 434 · function

```
function_input::function_input(graph & g,size_t max_concurrency,Body & body,node_priority_t a_priority)
```

AST · строки 434–439

```
436 Инициализирует — : base_type(g, max_concurrency, a_priority, noexcept(tbb::detail::invoke(body, input_type()))) , my_body( new function_body_leaf< input_type, output_type, Body>(body) ) , my_init_body( new function_body_leaf< input_type, output_type, Body>(body) )
438 Пустое тело функции.
```

<a id="sym-1832895"></a>

## function_input::function_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 442 · function

```
function_input::function_input(const function_input & src)
```

AST · строки 442–446

```
442 Инициализирует — : base_type(src), my_body( src.my_init_body->clone() ), my_init_body(src.my_init_body->clone() )
445 Пустое тело функции.
```

<a id="sym-1832896"></a>

## function_input::~function_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 452 · function

```
function_input::~function_input()
```

AST · строки 452–455

```
453 Операция — delete my_body
454 Операция — delete my_init_body
```

<a id="sym-1832897"></a>

## function_input::copy_function_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 458 · function

```
Body function_input::copy_function_object()
```

AST · строки 458–461

```
459 Объявляет — function_body_type &body_ref = *this->my_body;
460 Возвращает dynamic_cast< function_body_leaf<input_type, output_type, Body> & >(body_ref).get_body()
```

<a id="sym-1832898"></a>

## function_input::apply_body_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 463 · function

```
output_type function_input::apply_body_impl(const input_type & i)
```

AST · строки 463–470

```
466 Вызывает fgt_begin_body( my_body )
467 Объявляет — output_type v = tbb::detail::invoke(*my_body, i);
468 Вызывает fgt_end_body( my_body )
469 Возвращает v
```

<a id="sym-1832899"></a>

## function_input::apply_body_impl_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 473 · function

```
graph_task * function_input::apply_body_impl_bypass(const input_type & i __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 473–503

```
476 Объявляет — output_type v = apply_body_impl(i);
477 Объявляет — graph_task* postponed_task = nullptr;
478 Если ( base_type::my_max_concurrency != 0 )
479   Записывает в postponed_task значение base_type::try_get_postponed_task(i)
480   Вызывает __TBB_ASSERT( !postponed_task || postponed_task != SUCCESSFULLY_ENQUEUED, nullptr)
482 Если ( postponed_task )
485   Вызывает spawn_in_graph_arena(base_type::graph_reference(), *postponed_task)
487 Объявляет — graph_task* successor_task = successors().try_put_task(v __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
488 Ветка препроцессора — #if _MSC_VER && !__INTEL_COMPILER
489   Операция — #pragma warning (push)
490   Операция — #pragma warning (disable: 4127) /* suppress conditional expression is constant */
492 Если (has_policy<lightweight, Policy>::value)
493   Ветка препроцессора — #if _MSC_VER && !__INTEL_COMPILER
494     Операция — #pragma warning (pop)
496   Если (!successor_task)
499     Записывает в successor_task значение SUCCESSFULLY_ENQUEUED
502 Возвращает successor_task
```

<a id="sym-1832900"></a>

## function_input::reset_function_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 507 · function

```
void function_input::reset_function_input(reset_flags f)
```

AST · строки 507–514

```
508 Вызывает base_type::reset_function_input_base(f)
509 Если (f & rf_reset_bodies)
510   Объявляет — function_body_type *tmp = my_init_body->clone();
511   Операция — delete my_body
512   Записывает в my_body значение tmp
```

<a id="sym-1832901"></a>

## function_input::successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 518 · prototype

```
broadcast_cache<output_type> & function_input::successors()
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832902"></a>

## clear_element::clear_this

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 525 · function

```
void clear_element::clear_this(P & p)
```

AST · строки 525–528

```
526 Операция — (void)std::get<N-1>(p).successors().clear()
527 Вызывает clear_element<N-1>::clear_this(p)
```

<a id="sym-1832903"></a>

## clear_element::this_empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 530 · function

```
bool clear_element::this_empty(P & p)
```

AST · строки 530–534

```
531 Если (std::get<N-1>(p).successors().empty())
532   Возвращает clear_element<N-1>::this_empty(p)
533 Возвращает false
```

<a id="sym-1832904"></a>

## clear_element::clear_this

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 539 · function

```
void clear_element::clear_this(P & p)
```

AST · строки 539–541

```
540 Операция — (void)std::get<0>(p).successors().clear()
```

<a id="sym-1832905"></a>

## clear_element::this_empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 543 · function

```
bool clear_element::this_empty(P & p)
```

AST · строки 543–545

```
544 Возвращает std::get<0>(p).successors().empty()
```

<a id="sym-1832906"></a>

## init_output_ports::call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 552 · function

```
OutputTuple init_output_ports::call(graph & g,const std::tuple<Args...> &)
```

AST · строки 552–554

```
553 Возвращает OutputTuple(Args(g)...)
```

<a id="sym-1832907"></a>

## multifunction_input::multifunction_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 572 · function

```
multifunction_input::multifunction_input(graph & g,size_t max_concurrency,Body & body,node_priority_t a_priority)
```

AST · строки 572–577

```
573 Инициализирует — : base_type(g, max_concurrency, a_priority, noexcept(tbb::detail::invoke(body, input_type(), my_output_ports))) , my_body( new multifunction_body_leaf<input_type, output_ports_type, Body>(body) ) , my_init_body( new multifunction_body_leaf<input_type, output_ports_type, Body>(body) ) , my_output_ports(init_output_ports<output_ports_type>::call(g, my_output_ports))
576 Пустое тело функции.
```

<a id="sym-1832908"></a>

## multifunction_input::multifunction_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 580 · function

```
multifunction_input::multifunction_input(const multifunction_input & src)
```

AST · строки 580–585

```
580 Инициализирует — : base_type(src), my_body( src.my_init_body->clone() ), my_init_body(src.my_init_body->clone() ), my_output_ports( init_output_ports<output_ports_type>::call(src.my_graph_ref, my_output_ports) )
584 Пустое тело функции.
```

<a id="sym-1832909"></a>

## multifunction_input::~multifunction_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 587 · function

```
multifunction_input::~multifunction_input()
```

AST · строки 587–590

```
588 Операция — delete my_body
589 Операция — delete my_init_body
```

<a id="sym-1832910"></a>

## multifunction_input::copy_function_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 593 · function

```
Body multifunction_input::copy_function_object()
```

AST · строки 593–596

```
594 Объявляет — multifunction_body_type &body_ref = *this->my_body;
595 Возвращает *static_cast<Body*>(dynamic_cast< multifunction_body_leaf<input_type, output_ports_type, Body> & >(body_ref).get_body_ptr())
```

<a id="sym-1832911"></a>

## multifunction_input::apply_body_impl_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 601 · function

```
graph_task * multifunction_input::apply_body_impl_bypass(const input_type & i __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo &))
```

AST · строки 601–612

```
604 Вызывает fgt_begin_body( my_body )
605 Вызывает (*my_body)(i, my_output_ports)
606 Вызывает fgt_end_body( my_body )
607 Объявляет — graph_task* ttask = nullptr;
608 Если (base_type::my_max_concurrency != 0)
609   Записывает в ttask значение base_type::try_get_postponed_task(i)
611 Возвращает ttask ? ttask : SUCCESSFULLY_ENQUEUED
```

<a id="sym-1832912"></a>

## multifunction_input::output_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 614 · function

```
output_ports_type & multifunction_input::output_ports()
```

Границы Ctags · строки 614–614

```
614 Возвращает my_output_ports
```

<a id="sym-1832913"></a>

## multifunction_input::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 618 · function

```
void multifunction_input::reset(reset_flags f)
```

AST · строки 618–627

```
619 Вызывает base_type::reset_function_input_base(f)
620 Если (f & rf_clear_edges)
620   Вызывает clear_element<N>::clear_this(my_output_ports)
621 Если (f & rf_reset_bodies)
622   Объявляет — multifunction_body_type* tmp = my_init_body->clone();
623   Операция — delete my_body
624   Записывает в my_body значение tmp
626 Вызывает __TBB_ASSERT(!(f & rf_clear_edges) || clear_element<N>::this_empty(my_output_ports), "multifunction_node reset failed")
```

<a id="sym-1832914"></a>

## output_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 637 · function

```
std::tuple_element<N,typename MOP::output_ports_type>::type & output_port(MOP & op)
```

Границы Ctags · строки 637–639

```
638 Возвращает std::get<N>(op.output_ports())
```

<a id="sym-1832915"></a>

## check_task_and_spawn

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 641 · function

```
void check_task_and_spawn(graph & g,graph_task * t)
```

AST · строки 641–645

```
642 Если (t && t != SUCCESSFULLY_ENQUEUED)
643   Вызывает spawn_in_graph_arena(g, *t)
```

<a id="sym-1832916"></a>

## emit_element::emit_this

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 651 · function

```
graph_task * emit_element::emit_this(graph & g,const T & t,P & p)
```

AST · строки 651–656

```
653 Объявляет — graph_task* last_task = std::get<N-1>(p).try_put_task(std::get<N-1>(t));
654 Вызывает check_task_and_spawn(g, last_task)
655 Возвращает emit_element<N-1>::emit_this(g,t,p)
```

<a id="sym-1832917"></a>

## emit_element::emit_this

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 660 · function

```
graph_task * emit_element::emit_this(graph & g,const TupleType & t,PortsType & p,const message_metainfo & metainfo)
```

AST · строки 660–667

```
664 Объявляет — graph_task* last_task = std::get<N-1>(p).try_put_task(std::get<N-1>(t), metainfo);
665 Вызывает check_task_and_spawn(g, last_task)
666 Возвращает emit_element<N-1>::emit_this(g, t, p, metainfo)
```

<a id="sym-1832918"></a>

## emit_element::emit_this

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 674 · function

```
graph_task * emit_element::emit_this(graph & g,const T & t,P & p)
```

AST · строки 674–678

```
675 Объявляет — graph_task* last_task = std::get<0>(p).try_put_task(std::get<0>(t));
676 Вызывает check_task_and_spawn(g, last_task)
677 Возвращает SUCCESSFULLY_ENQUEUED
```

<a id="sym-1832919"></a>

## emit_element::emit_this

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 682 · function

```
graph_task * emit_element::emit_this(graph & g,const TupleType & t,PortsType & ports,const message_metainfo & metainfo)
```

AST · строки 682–688

```
685 Объявляет — graph_task* last_task = std::get<0>(ports).try_put_task(std::get<0>(t), metainfo);
686 Вызывает check_task_and_spawn(g, last_task)
687 Возвращает SUCCESSFULLY_ENQUEUED
```

<a id="sym-1832920"></a>

## continue_input::continue_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 706 · function

```
continue_input::continue_input(graph & g,Body & body,node_priority_t a_priority)
```

AST · строки 706–711

```
707 Инициализирует — : continue_receiver(/*number_of_predecessors=*/0, a_priority) , my_graph_ref(g) , my_body( new function_body_leaf< input_type, output_type, Body>(body) ) , my_init_body( new function_body_leaf< input_type, output_type, Body>(body) )
711 Пустое тело функции.
```

<a id="sym-1832921"></a>

## continue_input::continue_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 714 · function

```
continue_input::continue_input(graph & g,int number_of_predecessors,Body & body,node_priority_t a_priority)
```

AST · строки 714–720

```
716 Инициализирует — : continue_receiver( number_of_predecessors, a_priority ) , my_graph_ref(g) , my_body( new function_body_leaf< input_type, output_type, Body>(body) ) , my_init_body( new function_body_leaf< input_type, output_type, Body>(body) )
720 Пустое тело функции.
```

<a id="sym-1832922"></a>

## continue_input::continue_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 722 · function

```
continue_input::continue_input(const continue_input & src)
```

AST · строки 722–725

```
722 Инициализирует — : continue_receiver(src), my_graph_ref(src.my_graph_ref), my_body( src.my_init_body->clone() ), my_init_body( src.my_init_body->clone() )
725 Пустое тело функции.
```

<a id="sym-1832923"></a>

## continue_input::~continue_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 727 · function

```
continue_input::~continue_input()
```

AST · строки 727–730

```
728 Операция — delete my_body
729 Операция — delete my_init_body
```

<a id="sym-1832924"></a>

## continue_input::copy_function_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 733 · function

```
Body continue_input::copy_function_object()
```

AST · строки 733–736

```
734 Объявляет — function_body_type &body_ref = *my_body;
735 Возвращает dynamic_cast< function_body_leaf<input_type, output_type, Body> & >(body_ref).get_body()
```

<a id="sym-1832925"></a>

## continue_input::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 738 · function

```
void continue_input::reset_receiver(reset_flags f)
```

AST · строки 738–745

```
739 Вызывает continue_receiver::reset_receiver(f)
740 Если (f & rf_reset_bodies)
741   Объявляет — function_body_type *tmp = my_init_body->clone();
742   Операция — delete my_body
743   Записывает в my_body значение tmp
```

<a id="sym-1832926"></a>

## continue_input::successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 753 · prototype

```
broadcast_cache<output_type> & continue_input::successors()
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1832927"></a>

## continue_input::apply_body_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 761 · function

```
graph_task * continue_input::apply_body_bypass(input_type __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 761–768

```
764 Вызывает fgt_begin_body( my_body )
765 Объявляет — output_type v = (*my_body)( continue_msg() );
766 Вызывает fgt_end_body( my_body )
767 Возвращает successors().try_put_task( v __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo) )
```

<a id="sym-1832928"></a>

## continue_input::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 771 · function

```
graph_task * continue_input::execute(const message_metainfo & metainfo)
```

AST с фрагментами · строки 771–803

```
772 Операция — #else
773 Вложенное определение — graph_task* execute() override {
```

<a id="sym-1832929"></a>

## continue_input::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 805 · function

```
graph & continue_input::graph_reference() const
```

Границы Ctags · строки 805–807

```
806 Возвращает my_graph_ref
```

<a id="sym-1832930"></a>

## function_output::function_output

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 820 · function

```
function_output::function_output(graph & g)
```

AST · строки 820–820

```
820 Инициализирует — : my_successors(this), my_graph_ref(g)
820 Пустое тело функции.
```

<a id="sym-1832931"></a>

## function_output::function_output

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 821 · prototype

```
function_output::function_output(const function_output & other)
```

Явное объявление · строки 821–821

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1832932"></a>

## function_output::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 824 · function

```
bool function_output::register_successor(successor_type & r)
```

AST · строки 824–827

```
825 Вызывает successors().register_successor( r )
826 Возвращает true
```

<a id="sym-1832933"></a>

## function_output::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 830 · function

```
bool function_output::remove_successor(successor_type & r)
```

AST · строки 830–833

```
831 Вызывает successors().remove_successor( r )
832 Возвращает true
```

<a id="sym-1832934"></a>

## function_output::successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 835 · function

```
broadcast_cache_type & function_output::successors()
```

Границы Ctags · строки 835–835

```
835 Возвращает my_successors
```

<a id="sym-1832935"></a>

## function_output::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 837 · function

```
graph & function_output::graph_reference() const
```

Границы Ctags · строки 837–837

```
837 Возвращает my_graph_ref
```

<a id="sym-1832936"></a>

## multifunction_output::multifunction_output

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 850 · function

```
multifunction_output::multifunction_output(graph & g)
```

AST · строки 850–850

```
850 Инициализирует — : base_type(g)
850 Пустое тело функции.
```

<a id="sym-1832937"></a>

## multifunction_output::multifunction_output

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 851 · function

```
multifunction_output::multifunction_output(const multifunction_output & other)
```

AST · строки 851–851

```
851 Инициализирует — : base_type(other.my_graph_ref)
851 Пустое тело функции.
```

<a id="sym-1832938"></a>

## multifunction_output::try_put

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 853 · function

```
bool multifunction_output::try_put(const output_type & i)
```

AST · строки 853–862

```
854 Объявляет — graph_task *res = try_put_task(i);
855 Если ( !res )
855   Возвращает false
856 Если ( res != SUCCESSFULLY_ENQUEUED )
859   Вызывает spawn_in_graph_arena(graph_reference(), *res)
861 Возвращает true
```

<a id="sym-1832939"></a>

## multifunction_output::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 868 · function

```
graph_task * multifunction_output::try_put_task(const output_type & i)
```

Возвращает результат my_successors.try_put_task с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–870

```
869 Возвращает my_successors.try_put_task(i)
```

<a id="sym-1832940"></a>

## multifunction_output::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 873 · function

```
graph_task * multifunction_output::try_put_task(const output_type & i,const message_metainfo & metainfo)
```

Возвращает результат my_successors.try_put_task с аргументами i, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–875

```
874 Возвращает my_successors.try_put_task(i, metainfo)
```

<a id="sym-1832941"></a>

## add_nodes_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 884 · function

```
void add_nodes_impl(CompositeType *,bool)
```

AST · строки 884–884

```
884 Пустое тело функции.
```

<a id="sym-1832942"></a>

## add_nodes_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_impl.h, строка 887 · function

```
void add_nodes_impl(CompositeType * c_node,bool visible,const NodeType1 & n1,const NodeTypes &...n)
```

AST · строки 887–892

```
888 Объявляет — void *addr = const_cast<NodeType1 *>(&n1);
890 Вызывает fgt_alias_port(c_node, addr, visible)
891 Вызывает add_nodes_impl(c_node, visible, n...)
```

<a id="sym-1832943"></a>

## get_graph_helper::get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 43 · function

```
graph & get_graph_helper::get(const T & object)
```

Границы Ctags · строки 43–45

```
44 Возвращает get_impl(object, std::is_base_of<graph_node, T>())
```

<a id="sym-1832944"></a>

## get_graph_helper::get_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 50 · function

```
graph & get_graph_helper::get_impl(const T & object,std::true_type)
```

Границы Ctags · строки 50–52

```
51 Возвращает static_cast<const graph_node*>(&object)->my_graph
```

<a id="sym-1832945"></a>

## get_graph_helper::get_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 55 · function

```
graph & get_graph_helper::get_impl(const T & object,std::false_type)
```

Возвращает результат object.graph_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–57

```
56 Возвращает object.graph_reference()
```

<a id="sym-1832946"></a>

## node_set::node_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 65 · function

```
node_set::node_set(Nodes &...ns)
```

AST · строки 65–65

```
65 Инициализирует — : nodes(ns...)
65 Пустое тело функции.
```

<a id="sym-1832947"></a>

## node_set::node_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 68 · function

```
node_set::node_set(const node_set<order::undefined,Nodes2...> & set)
```

AST · строки 68–68

```
68 Инициализирует — : nodes(set.nodes)
68 Пустое тело функции.
```

<a id="sym-1832948"></a>

## node_set::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 70 · function

```
graph & node_set::graph_reference() const
```

Границы Ctags · строки 70–72

```
71 Возвращает get_graph_helper::get(std::get<0>(nodes))
```

<a id="sym-1832949"></a>

## follows

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 108 · function

```
node_set<order::following,FirstPredecessor,Predecessors...> follows(FirstPredecessor & first_predecessor,Predecessors &...predecessors)
```

AST · строки 108–115

```
109 Операция — static_assert((conjunction<has_output_type<FirstPredecessor>, has_output_type<Predecessors>...>::value), "Not all node's predecessors has output_type typedef");
112 Операция — static_assert((conjunction<is_sender<FirstPredecessor>, is_sender<Predecessors>...>::value), "Not all node's predecessors are senders");
114 Возвращает node_set<order::following, FirstPredecessor, Predecessors...>(first_predecessor, predecessors...)
```

<a id="sym-1832950"></a>

## follows

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 119 · function

```
node_set<order::following,Predecessors...> follows(node_set<order::undefined,Predecessors...> & predecessors_set)
```

AST · строки 119–125

```
120 Операция — static_assert((conjunction<has_output_type<Predecessors>...>::value), "Not all nodes in the set has output_type typedef");
122 Операция — static_assert((conjunction<is_sender<Predecessors>...>::value), "Not all nodes in the set are senders");
124 Возвращает node_set<order::following, Predecessors...>(predecessors_set)
```

<a id="sym-1832951"></a>

## precedes

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 129 · function

```
node_set<order::preceding,FirstSuccessor,Successors...> precedes(FirstSuccessor & first_successor,Successors &...successors)
```

AST · строки 129–136

```
130 Операция — static_assert((conjunction<has_input_type<FirstSuccessor>, has_input_type<Successors>...>::value), "Not all node's successors has input_type typedef");
133 Операция — static_assert((conjunction<is_receiver<FirstSuccessor>, is_receiver<Successors>...>::value), "Not all node's successors are receivers");
135 Возвращает node_set<order::preceding, FirstSuccessor, Successors...>(first_successor, successors...)
```

<a id="sym-1832952"></a>

## precedes

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 140 · function

```
node_set<order::preceding,Successors...> precedes(node_set<order::undefined,Successors...> & successors_set)
```

AST · строки 140–146

```
141 Операция — static_assert((conjunction<has_input_type<Successors>...>::value), "Not all nodes in the set has input_type typedef");
143 Операция — static_assert((conjunction<is_receiver<Successors>...>::value), "Not all nodes in the set are receivers");
145 Возвращает node_set<order::preceding, Successors...>(successors_set)
```

<a id="sym-1832953"></a>

## make_node_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 150 · function

```
node_set<order::undefined,Node,Nodes...> make_node_set(Node & first_node,Nodes &...nodes)
```

AST · строки 150–152

```
151 Возвращает node_set<order::undefined, Node, Nodes...>(first_node, nodes...)
```

<a id="sym-1832954"></a>

## successor_selector::get_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 157 · function

```
decltype(input_port<I> (node)) successor_selector::get_impl(NodeType & node,std::true_type)
```

AST · строки 157–159

```
158 Возвращает input_port<I>(node)
```

<a id="sym-1832955"></a>

## successor_selector::get_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 162 · function

```
NodeType & successor_selector::get_impl(NodeType & node,std::false_type)
```

Границы Ctags · строки 162–162

```
162 Возвращает node
```

<a id="sym-1832956"></a>

## successor_selector::get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 167 · function

```
auto & successor_selector::get(NodeType & node)
```

AST · строки 167–173

```
172 Возвращает get_impl(node, has_input_ports_type<NodeType>())
```

<a id="sym-1832957"></a>

## predecessor_selector::internal_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 179 · function

```
decltype(output_port<I> (node)) predecessor_selector::internal_get(NodeType & node,std::true_type)
```

AST · строки 179–181

```
180 Возвращает output_port<I>(node)
```

<a id="sym-1832958"></a>

## predecessor_selector::internal_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 184 · function

```
NodeType & predecessor_selector::internal_get(NodeType & node,std::false_type)
```

Границы Ctags · строки 184–184

```
184 Возвращает node
```

<a id="sym-1832959"></a>

## predecessor_selector::get_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 188 · function

```
auto & predecessor_selector::get_impl(NodeType & node,std::false_type)
```

AST · строки 188–194

```
193 Возвращает internal_get(node, has_output_ports_type<NodeType>())
```

<a id="sym-1832960"></a>

## predecessor_selector::get_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 197 · function

```
AsyncNode & predecessor_selector::get_impl(AsyncNode & node,std::true_type)
```

Границы Ctags · строки 197–197

```
197 Возвращает node
```

<a id="sym-1832961"></a>

## predecessor_selector::get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 202 · function

```
auto & predecessor_selector::get(NodeType & node)
```

AST · строки 202–208

```
207 Возвращает get_impl(node, is_async_node<NodeType>())
```

<a id="sym-1832962"></a>

## make_edges_helper::connect_predecessors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 215 · function

```
void make_edges_helper::connect_predecessors(PredecessorsTuple & predecessors,NodeType & node)
```

AST · строки 215–218

```
216 Вызывает make_edge(std::get<I>(predecessors), successor_selector<I>::get(node))
217 Вызывает make_edges_helper<I - 1>::connect_predecessors(predecessors, node)
```

<a id="sym-1832963"></a>

## make_edges_helper::connect_successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 221 · function

```
void make_edges_helper::connect_successors(NodeType & node,SuccessorsTuple & successors)
```

AST · строки 221–224

```
222 Вызывает make_edge(predecessor_selector<I>::get(node), std::get<I>(successors))
223 Вызывает make_edges_helper<I - 1>::connect_successors(node, successors)
```

<a id="sym-1832964"></a>

## make_edges_helper::connect_predecessors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 230 · function

```
void make_edges_helper::connect_predecessors(PredecessorsTuple & predecessors,NodeType & node)
```

AST · строки 230–232

```
231 Вызывает make_edge(std::get<0>(predecessors), successor_selector<0>::get(node))
```

<a id="sym-1832965"></a>

## make_edges_helper::connect_successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 235 · function

```
void make_edges_helper::connect_successors(NodeType & node,SuccessorsTuple & successors)
```

AST · строки 235–237

```
236 Вызывает make_edge(predecessor_selector<0>::get(node), std::get<0>(successors))
```

<a id="sym-1832966"></a>

## make_edges

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 242 · function

```
void make_edges(const node_set<OrderFlagType,Args...> & s,NodeType & node)
```

AST · строки 242–245

```
243 Объявляет — const std::size_t SetSize = std::tuple_size<decltype(s.nodes)>::value;
244 Вызывает make_edges_helper<SetSize - 1>::connect_predecessors(s.nodes, node)
```

<a id="sym-1832967"></a>

## make_edges

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 248 · function

```
void make_edges(NodeType & node,const node_set<OrderFlagType,Args...> & s)
```

AST · строки 248–251

```
249 Объявляет — const std::size_t SetSize = std::tuple_size<decltype(s.nodes)>::value;
250 Вызывает make_edges_helper<SetSize - 1>::connect_successors(node, s.nodes)
```

<a id="sym-1832968"></a>

## make_edges_in_order

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 254 · function

```
void make_edges_in_order(const node_set<order::following,Nodes...> & ns,NodeType & node)
```

Передаёт управление make_edges с аргументами ns, node. Сам вызов записан как отдельная инструкция.

AST · строки 254–256

```
255 Вызывает make_edges(ns, node)
```

<a id="sym-1832969"></a>

## make_edges_in_order

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_node_set_impl.h, строка 259 · function

```
void make_edges_in_order(const node_set<order::preceding,Nodes...> & ns,NodeType & node)
```

Передаёт управление make_edges с аргументами node, ns. Сам вызов записан как отдельная инструкция.

AST · строки 259–261

```
260 Вызывает make_edges(node, ns)
```

<a id="sym-1832970"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 75 · prototype

```
decltype(name) tbb::detail::d2::decide_on_operator_overload(Output (T::* name)(const Input &)const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832971"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 78 · prototype

```
decltype(name) tbb::detail::d2::decide_on_operator_overload(Output (T::* name)(const Input &))
```

Реализация для этой записи пока не установлена.

<a id="sym-1832972"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 81 · prototype

```
decltype(name) tbb::detail::d2::decide_on_operator_overload(Output (T::* name)(Input &)const)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832973"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 84 · prototype

```
decltype(name) tbb::detail::d2::decide_on_operator_overload(Output (T::* name)(Input &))
```

Реализация для этой записи пока не установлена.

<a id="sym-1832974"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 87 · prototype

```
decltype(name) tbb::detail::d2::decide_on_operator_overload(Output (* name)(const Input &))
```

Реализация для этой записи пока не установлена.

<a id="sym-1832975"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 90 · prototype

```
decltype(name) tbb::detail::d2::decide_on_operator_overload(Output (* name)(Input &))
```

Реализация для этой записи пока не установлена.

<a id="sym-1832976"></a>

## tbb::detail::d2::decide_on_callable_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 93 · prototype

```
decltype(decide_on_operator_overload (& Body::operator ())) tbb::detail::d2::decide_on_callable_type(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832977"></a>

## tbb::detail::d2::decide_on_operator_overload

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 96 · prototype

```
decltype() decide_on_callable_type (...) tbb::detail::d2::decide_on_operator_overload(std::declval<Body> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1832978"></a>

## tbb::detail::d2::input_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 101 · prototype

```
tbb::detail::d2::input_node(GraphOrSet &&,Body)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832979"></a>

## tbb::detail::d2::broadcast_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 123 · prototype

```
tbb::detail::d2::broadcast_node(const NodeSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832980"></a>

## tbb::detail::d2::buffer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 127 · prototype

```
tbb::detail::d2::buffer_node(const NodeSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832981"></a>

## tbb::detail::d2::queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 131 · prototype

```
tbb::detail::d2::queue_node(const NodeSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832982"></a>

## tbb::detail::d2::sequencer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 136 · prototype

```
tbb::detail::d2::sequencer_node(GraphOrProxy &&,Sequencer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832983"></a>

## tbb::detail::d2::priority_queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 141 · prototype

```
tbb::detail::d2::priority_queue_node(const NodeSet &,const Compare &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832984"></a>

## tbb::detail::d2::priority_queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 145 · prototype

```
tbb::detail::d2::priority_queue_node(const NodeSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832985"></a>

## tbb::detail::d2::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 164 · prototype

```
tbb::detail::d2::join_node(const node_set<order::following,Predecessors...> &,Policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832986"></a>

## tbb::detail::d2::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 169 · prototype

```
tbb::detail::d2::join_node(const node_set<order::preceding,Successor,Successors...> &,Policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832987"></a>

## tbb::detail::d2::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 173 · prototype

```
tbb::detail::d2::join_node(const node_set<order::following,Predecessors...>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832988"></a>

## tbb::detail::d2::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 178 · prototype

```
tbb::detail::d2::join_node(const node_set<order::preceding,Successor,Successors...>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832989"></a>

## tbb::detail::d2::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 183 · prototype

```
tbb::detail::d2::join_node(GraphOrProxy &&,Body,Bodies...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832990"></a>

## tbb::detail::d2::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 190 · prototype

```
tbb::detail::d2::indexer_node(const node_set<order::following,Predecessors...> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832991"></a>

## tbb::detail::d2::limiter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 196 · prototype

```
tbb::detail::d2::limiter_node(const NodeSet &,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832992"></a>

## tbb::detail::d2::split_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 200 · prototype

```
tbb::detail::d2::split_node(const node_set<order::following,Predecessor,Predecessors...> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832993"></a>

## tbb::detail::d2::split_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 204 · prototype

```
tbb::detail::d2::split_node(const node_set<order::preceding,Successors...> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832994"></a>

## tbb::detail::d2::function_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 210 · prototype

```
tbb::detail::d2::function_node(GraphOrSet &&,size_t,Body,Policy,node_priority_t=no_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832995"></a>

## tbb::detail::d2::function_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 218 · prototype

```
tbb::detail::d2::function_node(GraphOrSet &&,size_t,Body,node_priority_t=no_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832996"></a>

## tbb::detail::d2::continue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 238 · prototype

```
tbb::detail::d2::continue_node(GraphOrSet &&,Body,Policy,node_priority_t=no_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832997"></a>

## tbb::detail::d2::continue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 244 · prototype

```
tbb::detail::d2::continue_node(GraphOrSet &&,int,Body,Policy,node_priority_t=no_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832998"></a>

## tbb::detail::d2::continue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 251 · prototype

```
tbb::detail::d2::continue_node(GraphOrSet &&,Body,node_priority_t=no_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1832999"></a>

## tbb::detail::d2::continue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 256 · prototype

```
tbb::detail::d2::continue_node(GraphOrSet &&,int,Body,node_priority_t=no_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833000"></a>

## tbb::detail::d2::overwrite_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 264 · prototype

```
tbb::detail::d2::overwrite_node(const NodeSet &)
```

Реализация для этой записи пока не установлена.

