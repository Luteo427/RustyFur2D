# Записи 1833001–1834000

[По модулям](README.md) · [Предыдущий том](symbols-1833.md) · [Следующий том](symbols-1835.md)

<a id="sym-1833001"></a>

## tbb::detail::d2::write_once_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_nodes_deduction.h, строка 268 · prototype

```
tbb::detail::d2::write_once_node(const NodeSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833002"></a>

## hash_buffer_element::get_value_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 39 · function

```
value_type * hash_buffer_element::get_value_ptr()
```

AST · строки 39–39

```
39 Возвращает reinterpret_cast<value_type*>(this->first)
```

<a id="sym-1833003"></a>

## hash_buffer_element::get_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 40 · function

```
hash_buffer_element * hash_buffer_element::get_next()
```

AST · строки 40–40

```
40 Возвращает reinterpret_cast<hash_buffer_element*>(this->second)
```

<a id="sym-1833004"></a>

## hash_buffer_element::set_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 41 · function

```
void hash_buffer_element::set_next(hash_buffer_element * new_next)
```

AST · строки 41–41

```
41 Записывает в this->second значение reinterpret_cast<void*>(new_next)
```

<a id="sym-1833005"></a>

## hash_buffer_element::create_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 43 · function

```
void hash_buffer_element::create_element(const value_type & v)
```

AST · строки 43–45

```
44 Операция — ::new(this->first) value_type(v)
```

<a id="sym-1833006"></a>

## hash_buffer_element::create_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 47 · function

```
void hash_buffer_element::create_element(hash_buffer_element && other)
```

AST · строки 47–49

```
48 Операция — ::new(this->first) value_type(std::move(*other.get_value_ptr()))
```

<a id="sym-1833007"></a>

## hash_buffer_element::destroy_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 51 · function

```
void hash_buffer_element::destroy_element()
```

AST · строки 51–53

```
52 Вызывает get_value_ptr()->~value_type()
```

<a id="sym-1833008"></a>

## metainfo_hash_buffer_element::get_value_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 62 · function

```
value_type * metainfo_hash_buffer_element::get_value_ptr()
```

AST · строки 62–62

```
62 Возвращает reinterpret_cast<value_type*>(this->first)
```

<a id="sym-1833009"></a>

## metainfo_hash_buffer_element::get_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 63 · function

```
metainfo_hash_buffer_element * metainfo_hash_buffer_element::get_next()
```

AST · строки 63–65

```
64 Возвращает reinterpret_cast<metainfo_hash_buffer_element*>(this->second)
```

<a id="sym-1833010"></a>

## metainfo_hash_buffer_element::set_next

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 66 · function

```
void metainfo_hash_buffer_element::set_next(metainfo_hash_buffer_element * new_next)
```

AST · строки 66–66

```
66 Записывает в this->second значение reinterpret_cast<void*>(new_next)
```

<a id="sym-1833011"></a>

## metainfo_hash_buffer_element::get_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 67 · function

```
message_metainfo & metainfo_hash_buffer_element::get_metainfo()
```

Границы Ctags · строки 67–67

```
67 Возвращает this->third
```

<a id="sym-1833012"></a>

## metainfo_hash_buffer_element::create_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 69 · function

```
void metainfo_hash_buffer_element::create_element(const value_type & v,const message_metainfo & metainfo)
```

AST · строки 69–77

```
70 Вызывает __TBB_ASSERT(this->third.empty(), nullptr)
71 Операция — ::new(this->first) value_type(v)
72 Записывает в this->third значение metainfo
74 Перебор — for (auto waiter : metainfo.waiters())
75   Вызывает waiter->reserve(1)
```

<a id="sym-1833013"></a>

## metainfo_hash_buffer_element::create_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 79 · function

```
void metainfo_hash_buffer_element::create_element(metainfo_hash_buffer_element && other)
```

AST · строки 79–83

```
80 Вызывает __TBB_ASSERT(this->third.empty(), nullptr)
81 Операция — ::new(this->first) value_type(std::move(*other.get_value_ptr()))
82 Записывает в this->third значение std::move(other.get_metainfo())
```

<a id="sym-1833014"></a>

## metainfo_hash_buffer_element::destroy_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 85 · function

```
void metainfo_hash_buffer_element::destroy_element()
```

AST · строки 85–92

```
86 Вызывает get_value_ptr()->~value_type()
88 Перебор — for (auto waiter : get_metainfo().waiters())
89   Вызывает waiter->release(1)
91 Записывает в get_metainfo() значение message_metainfo{}
```

<a id="sym-1833015"></a>

## hash_buffer_impl::mask

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 124 · function

```
size_t hash_buffer_impl::mask()
```

AST · строки 124–124

```
124 Возвращает my_size - 1
```

<a id="sym-1833016"></a>

## hash_buffer_impl::set_up_free_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 126 · function

```
void hash_buffer_impl::set_up_free_list(element_type ** p_free_list,list_array_type la,size_t sz)
```

AST · строки 126–132

```
127 Цикл — for(size_t i=0; i < sz - 1; ++i )
128   Вызывает la[i].set_next(&(la[i + 1]))
130 Вызывает la[sz - 1].set_next(nullptr)
131 Записывает в *p_free_list значение (element_type *)&(la[0])
```

<a id="sym-1833017"></a>

## hash_buffer_impl::DoCleanup::DoCleanup

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 140 · function

```
hash_buffer_impl::DoCleanup::DoCleanup(pointer_array_type & pa,list_array_type & my_els,size_t sz)
```

AST · строки 140–141

```
140 Инициализирует — : my_pa(&pa), my_elements(&my_els), my_size(sz)
141 Пустое тело функции.
```

<a id="sym-1833018"></a>

## hash_buffer_impl::DoCleanup::~DoCleanup

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 142 · function

```
hash_buffer_impl::DoCleanup::~DoCleanup()
```

AST · строки 142–147

```
143 Если (my_pa)
144   Объявляет — size_t dont_care = 0;
145   Вызывает internal_free_buffer(*my_pa, *my_elements, my_size, dont_care)
```

<a id="sym-1833019"></a>

## hash_buffer_impl::grow_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 151 · function

```
void hash_buffer_impl::grow_array()
```

AST · строки 151–184

```
152 Объявляет — size_t new_size = my_size*2;
153 Объявляет — size_t new_nelements = nelements;
154 Объявляет — list_array_type new_elements_array = nullptr;
155 Объявляет — pointer_array_type new_pointer_array = nullptr;
156 Объявляет — list_array_type new_free_list = nullptr;
158 Объявляет — DoCleanup my_cleanup(new_pointer_array, new_elements_array, new_size);
159 Записывает в new_elements_array значение elements_array_allocator().allocate(my_size)
160 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
161   Цикл — for (std::size_t i = 0; i < my_size; ++i)
162     Операция — ::new(new_elements_array + i) element_type()
165 Записывает в new_pointer_array значение pointer_array_allocator_type().allocate(new_size)
166 Цикл — for(size_t i=0; i < new_size; ++i)
166   Записывает в new_pointer_array[i] значение nullptr
167 Вызывает set_up_free_list(&new_free_list, new_elements_array, my_size )
169 Цикл — for(size_t i=0; i < my_size; ++i)
170   Цикл — for( element_type* op = pointer_array[i]; op; op = (element_type *)(op->get_next()))
171     Вызывает internal_insert_with_key(new_pointer_array, new_size, new_free_list, std::move(*op))
174 Записывает в my_cleanup.my_pa значение nullptr
175 Записывает в my_cleanup.my_elements значение nullptr
178 Вызывает internal_free_buffer(pointer_array, elements_array, my_size, nelements)
179 Записывает в free_list значение new_free_list
180 Записывает в pointer_array значение new_pointer_array
181 Записывает в elements_array значение new_elements_array
182 Записывает в my_size значение new_size
183 Записывает в nelements значение new_nelements
```

<a id="sym-1833020"></a>

## hash_buffer_impl::get_value_from_pack

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 189 · function

```
const value_type & hash_buffer_impl::get_value_from_pack(const Value & value,const Args &...)
```

Границы Ctags · строки 189–191

```
190 Возвращает value
```

<a id="sym-1833021"></a>

## hash_buffer_impl::get_value_from_pack

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 194 · function

```
const value_type & hash_buffer_impl::get_value_from_pack(Element && element)
```

Границы Ctags · строки 194–196

```
195 Возвращает *(element.get_value_ptr())
```

<a id="sym-1833022"></a>

## hash_buffer_impl::internal_insert_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 199 · function

```
void hash_buffer_impl::internal_insert_with_key(element_type ** p_pointer_array,size_t p_sz,list_array_type & p_free_list,Args &&...args)
```

AST · строки 199–209

```
201 Объявляет — size_t l_mask = p_sz-1;
202 Вызывает __TBB_ASSERT(my_key, "Error: value-to-key functor not provided")
203 Объявляет — size_t h = this->hash(tbb::detail::invoke(*my_key, get_value_from_pack(args...))) & l_mask;
204 Вызывает __TBB_ASSERT(p_free_list, "Error: free list not set up.")
205 Объявляет — element_type* my_elem = p_free_list;
205 Записывает в p_free_list значение (element_type *)(p_free_list->get_next())
206 Вызывает my_elem->create_element(std::forward<Args>(args)...)
207 Вызывает my_elem->set_next(p_pointer_array[h])
208 Записывает в p_pointer_array[h] значение my_elem
```

<a id="sym-1833023"></a>

## hash_buffer_impl::internal_initialize_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 211 · function

```
void hash_buffer_impl::internal_initialize_buffer()
```

AST · строки 211–221

```
212 Записывает в pointer_array значение pointer_array_allocator_type().allocate(my_size)
213 Цикл — for(size_t i = 0; i < my_size; ++i)
213   Записывает в pointer_array[i] значение nullptr
214 Записывает в elements_array значение elements_array_allocator().allocate(my_size / 2)
215 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
216   Цикл — for (std::size_t i = 0; i < my_size / 2; ++i)
217     Операция — ::new(elements_array + i) element_type()
220 Вызывает set_up_free_list(&free_list, elements_array, my_size / 2)
```

<a id="sym-1833024"></a>

## hash_buffer_impl::internal_free_buffer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 224 · function

```
void hash_buffer_impl::internal_free_buffer(pointer_array_type & pa,list_array_type & el,size_t & sz,size_t & ne)
```

AST · строки 224–249

```
225 Если (pa)
226   Цикл — for(size_t i = 0; i < sz; ++i )
227     Объявляет — element_type *p_next;
228     Цикл — for( element_type *p = pa[i]; p; p = p_next)
229       Записывает в p_next значение p->get_next()
230       Вызывает p->destroy_element()
233   Вызывает pointer_array_allocator_type().deallocate(pa, sz)
234   Записывает в pa значение nullptr
238 Если (el)
239   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
240     Цикл — for (std::size_t i = 0; i < sz / 2; ++i)
241       Вызывает (el + i)->~element_type()
244   Вызывает elements_array_allocator().deallocate(el, sz / 2)
245   Записывает в el значение nullptr
247 Записывает в sz значение INITIAL_SIZE
248 Записывает в ne значение 0
```

<a id="sym-1833025"></a>

## hash_buffer_impl::hash_buffer_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 252 · function

```
hash_buffer_impl::hash_buffer_impl()
```

AST · строки 252–254

```
252 Инициализирует — : my_key(nullptr), my_size(INITIAL_SIZE), nelements(0)
253 Вызывает internal_initialize_buffer()
```

<a id="sym-1833026"></a>

## hash_buffer_impl::~hash_buffer_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 256 · function

```
hash_buffer_impl::~hash_buffer_impl()
```

AST · строки 256–260

```
257 Вызывает internal_free_buffer(pointer_array, elements_array, my_size, nelements)
258 Операция — delete my_key
259 Записывает в my_key значение nullptr
```

<a id="sym-1833027"></a>

## hash_buffer_impl::hash_buffer_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 261 · prototype

```
hash_buffer_impl::hash_buffer_impl(const hash_buffer_impl &)
```

Явное объявление · строки 261–261

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833028"></a>

## hash_buffer_impl::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 262 · prototype

```
hash_buffer_impl & hash_buffer_impl::operator =(const hash_buffer_impl &)
```

Явное объявление · строки 262–262

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833029"></a>

## hash_buffer_impl::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 264 · function

```
void hash_buffer_impl::reset()
```

AST · строки 264–267

```
265 Вызывает internal_free_buffer(pointer_array, elements_array, my_size, nelements)
266 Вызывает internal_initialize_buffer()
```

<a id="sym-1833030"></a>

## hash_buffer_impl::set_key_func

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 271 · function

```
void hash_buffer_impl::set_key_func(ValueToKey * vtk)
```

Выполняет присваивание my_key из vtk. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–271

```
271 Записывает в my_key значение vtk
```

<a id="sym-1833031"></a>

## hash_buffer_impl::get_key_func

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 273 · function

```
ValueToKey * hash_buffer_impl::get_key_func()
```

AST · строки 273–273

```
273 Возвращает my_key
```

<a id="sym-1833032"></a>

## hash_buffer_impl::insert_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 276 · function

```
bool hash_buffer_impl::insert_with_key(const value_type & v,Args &&...args)
```

AST · строки 276–288

```
277 Объявляет — element_type* p = nullptr;
278 Вызывает __TBB_ASSERT(my_key, "Error: value-to-key functor not provided")
279 Если (find_element_ref_with_key(tbb::detail::invoke(*my_key, v), p))
280   Вызывает p->destroy_element()
281   Вызывает p->create_element(v, std::forward<Args>(args)...)
282   Возвращает false
284 Операция — ++nelements
285 Если (nelements*2 > my_size)
285   Вызывает grow_array()
286 Вызывает internal_insert_with_key(pointer_array, my_size, free_list, v, std::forward<Args>(args)...)
287 Возвращает true
```

<a id="sym-1833033"></a>

## hash_buffer_impl::find_element_ref_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 290 · function

```
bool hash_buffer_impl::find_element_ref_with_key(const Knoref & k,element_type * & v)
```

AST · строки 290–300

```
291 Объявляет — size_t i = this->hash(k) & mask();
292 Цикл — for(element_type* p = pointer_array[i]; p; p = (element_type *)(p->get_next()))
293   Вызывает __TBB_ASSERT(my_key, "Error: value-to-key functor not provided")
294   Если (this->equal(tbb::detail::invoke(*my_key, *p->get_value_ptr()), k))
295     Записывает в v значение p
296     Возвращает true
299 Возвращает false
```

<a id="sym-1833034"></a>

## hash_buffer_impl::find_ref_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 303 · function

```
bool hash_buffer_impl::find_ref_with_key(const Knoref & k,pointer_type & v)
```

AST · строки 303–308

```
304 Объявляет — element_type* element_ptr = nullptr;
305 Объявляет — bool res = find_element_ref_with_key(k, element_ptr);
306 Если (res)
306   Записывает в v значение element_ptr->get_value_ptr()
307 Возвращает res
```

<a id="sym-1833035"></a>

## hash_buffer_impl::find_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 310 · function

```
bool hash_buffer_impl::find_with_key(const Knoref & k,value_type & v)
```

AST · строки 310–318

```
311 Объявляет — value_type *p;
312 Если (find_ref_with_key(k, p))
313   Записывает в v значение *p
314   Возвращает true
316 Иначе
317   Возвращает false
```

<a id="sym-1833036"></a>

## hash_buffer_impl::delete_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 320 · function

```
void hash_buffer_impl::delete_with_key(const Knoref & k)
```

AST · строки 320–337

```
321 Объявляет — size_t h = this->hash(k) & mask();
322 Объявляет — element_type* prev = nullptr;
323 Цикл — for(element_type* p = pointer_array[h]; p; prev = p, p = (element_type *)(p->get_next()))
324   Объявляет — value_type *vp = p->get_value_ptr();
325   Вызывает __TBB_ASSERT(my_key, "Error: value-to-key functor not provided")
326   Если (this->equal(tbb::detail::invoke(*my_key, *vp), k))
327     Вызывает p->destroy_element()
328     Если (prev)
328       Вызывает prev->set_next(p->get_next())
329     Иначе
329       Записывает в pointer_array[h] значение (element_type *)(p->get_next())
330     Вызывает p->set_next(free_list)
331     Записывает в free_list значение p
332     Операция — --nelements
333     Завершает вызов без значения
336 Вызывает __TBB_ASSERT(false, "key not found for delete")
```

<a id="sym-1833037"></a>

## metainfo_hash_buffer::find_with_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_tagged_buffer_impl.h, строка 367 · function

```
bool metainfo_hash_buffer::find_with_key(const typename base_type::Knoref & k,typename base_type::value_type & v,message_metainfo & metainfo)
```

AST · строки 367–377

```
370 Объявляет — typename base_type::element_type* p = nullptr;
371 Объявляет — bool result = this->find_element_ref_with_key(k, p);
372 Если (result)
373   Записывает в v значение *(p->get_value_ptr())
374   Записывает в metainfo значение p->get_metainfo()
376 Возвращает result
```

<a id="sym-1833038"></a>

## tbb::detail::d2::fgt_alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 45 · function

```
void tbb::detail::d2::fgt_alias_port(void * node,void * p,bool visible)
```

AST · строки 45–50

```
46 Если (visible)
47   Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, __itt_relation_is_parent_of, p, FLOW_NODE )
48 Иначе
49   Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, p, FLOW_NODE, __itt_relation_is_child_of, node, FLOW_NODE )
```

<a id="sym-1833039"></a>

## tbb::detail::d2::fgt_composite

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 52 · function

```
void tbb::detail::d2::fgt_composite(void * codeptr,void * node,void * graph)
```

AST · строки 52–60

```
53 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, graph, FLOW_GRAPH, FLOW_COMPOSITE_NODE )
54 Вызывает suppress_unused_warning( codeptr )
55 Ветка препроцессора — #if __TBB_FLOW_TRACE_CODEPTR
56   Если (codeptr != nullptr)
57     Вызывает register_node_addr(d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, CODE_ADDRESS, &codeptr)
```

<a id="sym-1833040"></a>

## tbb::detail::d2::fgt_internal_alias_input_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 62 · function

```
void tbb::detail::d2::fgt_internal_alias_input_port(void * node,void * p,string_resource_index name_index)
```

AST · строки 62–65

```
63 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, p, FLOW_INPUT_PORT, node, FLOW_NODE, name_index )
64 Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, __itt_relation_is_parent_of, p, FLOW_INPUT_PORT )
```

<a id="sym-1833041"></a>

## tbb::detail::d2::fgt_internal_alias_output_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 67 · function

```
void tbb::detail::d2::fgt_internal_alias_output_port(void * node,void * p,string_resource_index name_index)
```

AST · строки 67–70

```
68 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, p, FLOW_OUTPUT_PORT, node, FLOW_NODE, name_index )
69 Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, __itt_relation_is_parent_of, p, FLOW_OUTPUT_PORT )
```

<a id="sym-1833042"></a>

## tbb::detail::d2::alias_input_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 73 · function

```
void tbb::detail::d2::alias_input_port(void * node,receiver<InputType> * port,string_resource_index name_index)
```

Передаёт управление fgt_internal_alias_input_port с аргументами  node, port, name_index. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает fgt_internal_alias_input_port( node, port, name_index)
```

<a id="sym-1833043"></a>

## tbb::detail::d2::fgt_internal_input_alias_helper::alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 80 · function

```
void tbb::detail::d2::fgt_internal_input_alias_helper::alias_port(void * node,PortsTuple & ports)
```

AST · строки 80–83

```
81 Вызывает alias_input_port( node, &(std::get<N-1>(ports)), static_cast<string_resource_index>(FLOW_INPUT_PORT_0 + N - 1) )
82 Вызывает fgt_internal_input_alias_helper<PortsTuple, N-1>::alias_port( node, ports )
```

<a id="sym-1833044"></a>

## tbb::detail::d2::fgt_internal_input_alias_helper::alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 88 · function

```
void tbb::detail::d2::fgt_internal_input_alias_helper::alias_port(void *,PortsTuple &)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1833045"></a>

## tbb::detail::d2::alias_output_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 92 · function

```
void tbb::detail::d2::alias_output_port(void * node,sender<OutputType> * port,string_resource_index name_index)
```

AST · строки 92–95

```
94 Вызывает fgt_internal_alias_output_port( node, static_cast<void *>(port), name_index)
```

<a id="sym-1833046"></a>

## tbb::detail::d2::fgt_internal_output_alias_helper::alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 99 · function

```
void tbb::detail::d2::fgt_internal_output_alias_helper::alias_port(void * node,PortsTuple & ports)
```

AST · строки 99–102

```
100 Вызывает alias_output_port( node, &(std::get<N-1>(ports)), static_cast<string_resource_index>(FLOW_OUTPUT_PORT_0 + N - 1) )
101 Вызывает fgt_internal_output_alias_helper<PortsTuple, N-1>::alias_port( node, ports )
```

<a id="sym-1833047"></a>

## tbb::detail::d2::fgt_internal_output_alias_helper::alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 107 · function

```
void tbb::detail::d2::fgt_internal_output_alias_helper::alias_port(void *,PortsTuple &)
```

AST · строки 107–108

```
107 Пустое тело функции.
```

<a id="sym-1833048"></a>

## tbb::detail::d2::fgt_internal_create_input_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 111 · function

```
void tbb::detail::d2::fgt_internal_create_input_port(void * node,void * p,string_resource_index name_index)
```

Передаёт управление itt_make_task_group с аргументами  d1::ITT_DOMAIN_FLOW, p, FLOW_INPUT_PORT, node, FLOW_NODE, name_index . Сам вызов записан как отдельная инструкция.

AST · строки 111–113

```
112 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, p, FLOW_INPUT_PORT, node, FLOW_NODE, name_index )
```

<a id="sym-1833049"></a>

## tbb::detail::d2::fgt_internal_create_output_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 115 · function

```
void tbb::detail::d2::fgt_internal_create_output_port(void * codeptr,void * node,void * p,string_resource_index name_index)
```

AST · строки 115–123

```
116 Вызывает itt_make_task_group(d1::ITT_DOMAIN_FLOW, p, FLOW_OUTPUT_PORT, node, FLOW_NODE, name_index)
117 Вызывает suppress_unused_warning( codeptr )
118 Ветка препроцессора — #if __TBB_FLOW_TRACE_CODEPTR
119   Если (codeptr != nullptr)
120     Вызывает register_node_addr(d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, CODE_ADDRESS, &codeptr)
```

<a id="sym-1833050"></a>

## tbb::detail::d2::register_input_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 126 · function

```
void tbb::detail::d2::register_input_port(void * node,receiver<InputType> * port,string_resource_index name_index)
```

AST · строки 126–129

```
128 Вызывает fgt_internal_create_input_port(node, static_cast<void*>(port), name_index)
```

<a id="sym-1833051"></a>

## tbb::detail::d2::fgt_internal_input_helper::register_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 133 · function

```
void tbb::detail::d2::fgt_internal_input_helper::register_port(void * node,PortsTuple & ports)
```

AST · строки 133–136

```
134 Вызывает register_input_port( node, &(std::get<N-1>(ports)), static_cast<string_resource_index>(FLOW_INPUT_PORT_0 + N - 1) )
135 Вызывает fgt_internal_input_helper<PortsTuple, N-1>::register_port( node, ports )
```

<a id="sym-1833052"></a>

## tbb::detail::d2::fgt_internal_input_helper::register_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 141 · function

```
void tbb::detail::d2::fgt_internal_input_helper::register_port(void * node,PortsTuple & ports)
```

AST · строки 141–143

```
142 Вызывает register_input_port( node, &(std::get<0>(ports)), FLOW_INPUT_PORT_0 )
```

<a id="sym-1833053"></a>

## tbb::detail::d2::register_output_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 147 · function

```
void tbb::detail::d2::register_output_port(void * codeptr,void * node,sender<OutputType> * port,string_resource_index name_index)
```

AST · строки 147–150

```
149 Вызывает fgt_internal_create_output_port( codeptr, node, static_cast<void *>(port), name_index)
```

<a id="sym-1833054"></a>

## tbb::detail::d2::fgt_internal_output_helper::register_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 154 · function

```
void tbb::detail::d2::fgt_internal_output_helper::register_port(void * codeptr,void * node,PortsTuple & ports)
```

AST · строки 154–157

```
155 Вызывает register_output_port( codeptr, node, &(std::get<N-1>(ports)), static_cast<string_resource_index>(FLOW_OUTPUT_PORT_0 + N - 1) )
156 Вызывает fgt_internal_output_helper<PortsTuple, N-1>::register_port( codeptr, node, ports )
```

<a id="sym-1833055"></a>

## tbb::detail::d2::fgt_internal_output_helper::register_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 162 · function

```
void tbb::detail::d2::fgt_internal_output_helper::register_port(void * codeptr,void * node,PortsTuple & ports)
```

AST · строки 162–164

```
163 Вызывает register_output_port( codeptr, node, &(std::get<0>(ports)), FLOW_OUTPUT_PORT_0 )
```

<a id="sym-1833056"></a>

## tbb::detail::d2::fgt_multioutput_node_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 168 · function

```
void tbb::detail::d2::fgt_multioutput_node_desc(const NodeType * node,const char * desc)
```

AST · строки 168–171

```
169 Объявляет — void *addr = (void *)( static_cast< receiver< typename NodeType::input_type > * >(const_cast< NodeType *>(node)) );
170 Вызывает itt_metadata_str_add( d1::ITT_DOMAIN_FLOW, addr, FLOW_NODE, FLOW_OBJECT_NAME, desc )
```

<a id="sym-1833057"></a>

## tbb::detail::d2::fgt_multiinput_multioutput_node_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 174 · function

```
void tbb::detail::d2::fgt_multiinput_multioutput_node_desc(const NodeType * node,const char * desc)
```

AST · строки 174–177

```
175 Объявляет — void *addr = const_cast<NodeType *>(node);
176 Вызывает itt_metadata_str_add( d1::ITT_DOMAIN_FLOW, addr, FLOW_NODE, FLOW_OBJECT_NAME, desc )
```

<a id="sym-1833058"></a>

## tbb::detail::d2::fgt_node_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 180 · function

```
void tbb::detail::d2::fgt_node_desc(const NodeType * node,const char * desc)
```

AST · строки 180–183

```
181 Объявляет — void *addr = (void *)( static_cast< sender< typename NodeType::output_type > * >(const_cast< NodeType *>(node)) );
182 Вызывает itt_metadata_str_add( d1::ITT_DOMAIN_FLOW, addr, FLOW_NODE, FLOW_OBJECT_NAME, desc )
```

<a id="sym-1833059"></a>

## tbb::detail::d2::fgt_graph_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 185 · function

```
void tbb::detail::d2::fgt_graph_desc(const void * g,const char * desc)
```

AST · строки 185–188

```
186 Объявляет — void *addr = const_cast< void *>(g);
187 Вызывает itt_metadata_str_add( d1::ITT_DOMAIN_FLOW, addr, FLOW_GRAPH, FLOW_OBJECT_NAME, desc )
```

<a id="sym-1833060"></a>

## tbb::detail::d2::fgt_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 190 · function

```
void tbb::detail::d2::fgt_body(void * node,void * body)
```

Передаёт управление itt_relation_add с аргументами  d1::ITT_DOMAIN_FLOW, body, FLOW_BODY, __itt_relation_is_child_of, node, FLOW_NODE . Сам вызов записан как отдельная инструкция.

AST · строки 190–192

```
191 Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, body, FLOW_BODY, __itt_relation_is_child_of, node, FLOW_NODE )
```

<a id="sym-1833061"></a>

## tbb::detail::d2::fgt_multioutput_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 195 · function

```
void tbb::detail::d2::fgt_multioutput_node(void * codeptr,string_resource_index t,void * g,void * input_port,PortsTuple & ports)
```

AST · строки 195–199

```
196 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, input_port, FLOW_NODE, g, FLOW_GRAPH, t )
197 Вызывает fgt_internal_create_input_port( input_port, input_port, FLOW_INPUT_PORT_0 )
198 Вызывает fgt_internal_output_helper<PortsTuple, N>::register_port(codeptr, input_port, ports )
```

<a id="sym-1833062"></a>

## tbb::detail::d2::fgt_multioutput_node_with_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 202 · function

```
void tbb::detail::d2::fgt_multioutput_node_with_body(void * codeptr,string_resource_index t,void * g,void * input_port,PortsTuple & ports,void * body)
```

AST · строки 202–207

```
203 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, input_port, FLOW_NODE, g, FLOW_GRAPH, t )
204 Вызывает fgt_internal_create_input_port( input_port, input_port, FLOW_INPUT_PORT_0 )
205 Вызывает fgt_internal_output_helper<PortsTuple, N>::register_port( codeptr, input_port, ports )
206 Вызывает fgt_body( input_port, body )
```

<a id="sym-1833063"></a>

## tbb::detail::d2::fgt_multiinput_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 210 · function

```
void tbb::detail::d2::fgt_multiinput_node(void * codeptr,string_resource_index t,void * g,PortsTuple & ports,void * output_port)
```

AST · строки 210–214

```
211 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, output_port, FLOW_NODE, g, FLOW_GRAPH, t )
212 Вызывает fgt_internal_create_output_port( codeptr, output_port, output_port, FLOW_OUTPUT_PORT_0 )
213 Вызывает fgt_internal_input_helper<PortsTuple, N>::register_port( output_port, ports )
```

<a id="sym-1833064"></a>

## tbb::detail::d2::fgt_multiinput_multioutput_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 216 · function

```
void tbb::detail::d2::fgt_multiinput_multioutput_node(void * codeptr,string_resource_index t,void * n,void * g)
```

AST · строки 216–224

```
217 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, n, FLOW_NODE, g, FLOW_GRAPH, t )
218 Вызывает suppress_unused_warning( codeptr )
219 Ветка препроцессора — #if __TBB_FLOW_TRACE_CODEPTR
220   Если (codeptr != nullptr)
221     Вызывает register_node_addr(d1::ITT_DOMAIN_FLOW, n, FLOW_NODE, CODE_ADDRESS, &codeptr)
```

<a id="sym-1833065"></a>

## tbb::detail::d2::fgt_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 226 · function

```
void tbb::detail::d2::fgt_node(void * codeptr,string_resource_index t,void * g,void * output_port)
```

AST · строки 226–229

```
227 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, output_port, FLOW_NODE, g, FLOW_GRAPH, t )
228 Вызывает fgt_internal_create_output_port( codeptr, output_port, output_port, FLOW_OUTPUT_PORT_0 )
```

<a id="sym-1833066"></a>

## tbb::detail::d2::fgt_node_with_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 231 · function

```
void tbb::detail::d2::fgt_node_with_body(void * codeptr,string_resource_index t,void * g,void * output_port,void * body)
```

AST · строки 231–235

```
232 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, output_port, FLOW_NODE, g, FLOW_GRAPH, t )
233 Вызывает fgt_internal_create_output_port(codeptr, output_port, output_port, FLOW_OUTPUT_PORT_0 )
234 Вызывает fgt_body( output_port, body )
```

<a id="sym-1833067"></a>

## tbb::detail::d2::fgt_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 237 · function

```
void tbb::detail::d2::fgt_node(void * codeptr,string_resource_index t,void * g,void * input_port,void * output_port)
```

AST · строки 237–240

```
238 Вызывает fgt_node( codeptr, t, g, output_port )
239 Вызывает fgt_internal_create_input_port( output_port, input_port, FLOW_INPUT_PORT_0 )
```

<a id="sym-1833068"></a>

## tbb::detail::d2::fgt_node_with_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 242 · function

```
void tbb::detail::d2::fgt_node_with_body(void * codeptr,string_resource_index t,void * g,void * input_port,void * output_port,void * body)
```

AST · строки 242–245

```
243 Вызывает fgt_node_with_body( codeptr, t, g, output_port, body )
244 Вызывает fgt_internal_create_input_port( output_port, input_port, FLOW_INPUT_PORT_0 )
```

<a id="sym-1833069"></a>

## tbb::detail::d2::fgt_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 248 · function

```
void tbb::detail::d2::fgt_node(void * codeptr,string_resource_index t,void * g,void * input_port,void * decrement_port,void * output_port)
```

AST · строки 248–251

```
249 Вызывает fgt_node( codeptr, t, g, input_port, output_port )
250 Вызывает fgt_internal_create_input_port( output_port, decrement_port, FLOW_INPUT_PORT_1 )
```

<a id="sym-1833070"></a>

## tbb::detail::d2::fgt_make_edge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 253 · function

```
void tbb::detail::d2::fgt_make_edge(void * output_port,void * input_port)
```

Передаёт управление itt_relation_add с аргументами  d1::ITT_DOMAIN_FLOW, output_port, FLOW_OUTPUT_PORT, __itt_relation_is_predecessor_to, input_port, FLOW_INPUT_PORT. Сам вызов записан как отдельная инструкция.

AST · строки 253–255

```
254 Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, output_port, FLOW_OUTPUT_PORT, __itt_relation_is_predecessor_to, input_port, FLOW_INPUT_PORT)
```

<a id="sym-1833071"></a>

## tbb::detail::d2::fgt_remove_edge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 257 · function

```
void tbb::detail::d2::fgt_remove_edge(void * output_port,void * input_port)
```

Передаёт управление itt_relation_add с аргументами  d1::ITT_DOMAIN_FLOW, output_port, FLOW_OUTPUT_PORT, __itt_relation_is_sibling_of, input_port, FLOW_INPUT_PORT. Сам вызов записан как отдельная инструкция.

AST · строки 257–259

```
258 Вызывает itt_relation_add( d1::ITT_DOMAIN_FLOW, output_port, FLOW_OUTPUT_PORT, __itt_relation_is_sibling_of, input_port, FLOW_INPUT_PORT)
```

<a id="sym-1833072"></a>

## tbb::detail::d2::fgt_graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 261 · function

```
void tbb::detail::d2::fgt_graph(void * g)
```

Передаёт управление itt_make_task_group с аргументами  d1::ITT_DOMAIN_FLOW, g, FLOW_GRAPH, nullptr, FLOW_NULL, FLOW_GRAPH . Сам вызов записан как отдельная инструкция.

AST · строки 261–263

```
262 Вызывает itt_make_task_group( d1::ITT_DOMAIN_FLOW, g, FLOW_GRAPH, nullptr, FLOW_NULL, FLOW_GRAPH )
```

<a id="sym-1833073"></a>

## tbb::detail::d2::fgt_begin_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 265 · function

```
void tbb::detail::d2::fgt_begin_body(void * body)
```

Передаёт управление itt_task_begin с аргументами  d1::ITT_DOMAIN_FLOW, body, FLOW_BODY, nullptr, FLOW_NULL, FLOW_BODY . Сам вызов записан как отдельная инструкция.

AST · строки 265–267

```
266 Вызывает itt_task_begin( d1::ITT_DOMAIN_FLOW, body, FLOW_BODY, nullptr, FLOW_NULL, FLOW_BODY )
```

<a id="sym-1833074"></a>

## tbb::detail::d2::fgt_end_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 269 · function

```
void tbb::detail::d2::fgt_end_body(void *)
```

Передаёт управление itt_task_end с аргументами  d1::ITT_DOMAIN_FLOW . Сам вызов записан как отдельная инструкция.

AST · строки 269–271

```
270 Вызывает itt_task_end( d1::ITT_DOMAIN_FLOW )
```

<a id="sym-1833075"></a>

## tbb::detail::d2::fgt_async_try_put_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 273 · function

```
void tbb::detail::d2::fgt_async_try_put_begin(void * node,void * port)
```

Передаёт управление itt_task_begin с аргументами  d1::ITT_DOMAIN_FLOW, port, FLOW_OUTPUT_PORT, node, FLOW_NODE, FLOW_OUTPUT_PORT . Сам вызов записан как отдельная инструкция.

AST · строки 273–275

```
274 Вызывает itt_task_begin( d1::ITT_DOMAIN_FLOW, port, FLOW_OUTPUT_PORT, node, FLOW_NODE, FLOW_OUTPUT_PORT )
```

<a id="sym-1833076"></a>

## tbb::detail::d2::fgt_async_try_put_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 277 · function

```
void tbb::detail::d2::fgt_async_try_put_end(void *,void *)
```

Передаёт управление itt_task_end с аргументами  d1::ITT_DOMAIN_FLOW . Сам вызов записан как отдельная инструкция.

AST · строки 277–279

```
278 Вызывает itt_task_end( d1::ITT_DOMAIN_FLOW )
```

<a id="sym-1833077"></a>

## tbb::detail::d2::fgt_async_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 281 · function

```
void tbb::detail::d2::fgt_async_reserve(void * node,void * graph)
```

Передаёт управление itt_region_begin с аргументами  d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, graph, FLOW_GRAPH, FLOW_NULL . Сам вызов записан как отдельная инструкция.

AST · строки 281–283

```
282 Вызывает itt_region_begin( d1::ITT_DOMAIN_FLOW, node, FLOW_NODE, graph, FLOW_GRAPH, FLOW_NULL )
```

<a id="sym-1833078"></a>

## tbb::detail::d2::fgt_async_commit

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 285 · function

```
void tbb::detail::d2::fgt_async_commit(void * node,void *)
```

Передаёт управление itt_region_end с аргументами  d1::ITT_DOMAIN_FLOW, node, FLOW_NODE . Сам вызов записан как отдельная инструкция.

AST · строки 285–287

```
286 Вызывает itt_region_end( d1::ITT_DOMAIN_FLOW, node, FLOW_NODE )
```

<a id="sym-1833079"></a>

## tbb::detail::d2::fgt_reserve_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 289 · function

```
void tbb::detail::d2::fgt_reserve_wait(void * graph)
```

Передаёт управление itt_region_begin с аргументами  d1::ITT_DOMAIN_FLOW, graph, FLOW_GRAPH, nullptr, FLOW_NULL, FLOW_NULL . Сам вызов записан как отдельная инструкция.

AST · строки 289–291

```
290 Вызывает itt_region_begin( d1::ITT_DOMAIN_FLOW, graph, FLOW_GRAPH, nullptr, FLOW_NULL, FLOW_NULL )
```

<a id="sym-1833080"></a>

## tbb::detail::d2::fgt_release_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 293 · function

```
void tbb::detail::d2::fgt_release_wait(void * graph)
```

Передаёт управление itt_region_end с аргументами  d1::ITT_DOMAIN_FLOW, graph, FLOW_GRAPH . Сам вызов записан как отдельная инструкция.

AST · строки 293–295

```
294 Вызывает itt_region_end( d1::ITT_DOMAIN_FLOW, graph, FLOW_GRAPH )
```

<a id="sym-1833081"></a>

## tbb::detail::d2::fgt_alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 301 · function

```
void tbb::detail::d2::fgt_alias_port(void *,void *,bool)
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1833082"></a>

## tbb::detail::d2::fgt_composite

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 303 · function

```
void tbb::detail::d2::fgt_composite(void *,void *,void *)
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1833083"></a>

## tbb::detail::d2::fgt_graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 305 · function

```
void tbb::detail::d2::fgt_graph(void *)
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1833084"></a>

## tbb::detail::d2::fgt_multioutput_node_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 308 · function

```
void tbb::detail::d2::fgt_multioutput_node_desc(const NodeType *,const char *)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1833085"></a>

## tbb::detail::d2::fgt_node_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 311 · function

```
void tbb::detail::d2::fgt_node_desc(const NodeType *,const char *)
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-1833086"></a>

## tbb::detail::d2::fgt_graph_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 313 · function

```
void tbb::detail::d2::fgt_graph_desc(const void *,const char *)
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1833087"></a>

## tbb::detail::d2::fgt_multioutput_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 316 · function

```
void tbb::detail::d2::fgt_multioutput_node(void *,string_resource_index,void *,void *,PortsTuple &)
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-1833088"></a>

## tbb::detail::d2::fgt_multioutput_node_with_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 319 · function

```
void tbb::detail::d2::fgt_multioutput_node_with_body(void *,string_resource_index,void *,void *,PortsTuple &,void *)
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-1833089"></a>

## tbb::detail::d2::fgt_multiinput_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 322 · function

```
void tbb::detail::d2::fgt_multiinput_node(void *,string_resource_index,void *,PortsTuple &,void *)
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1833090"></a>

## tbb::detail::d2::fgt_multiinput_multioutput_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 324 · function

```
void tbb::detail::d2::fgt_multiinput_multioutput_node(void *,string_resource_index,void *,void *)
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-1833091"></a>

## tbb::detail::d2::fgt_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 326 · function

```
void tbb::detail::d2::fgt_node(void *,string_resource_index,void *,void *,void *)
```

AST · строки 326–326

```
326 Пустое тело функции.
```

<a id="sym-1833092"></a>

## tbb::detail::d2::fgt_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 327 · function

```
void tbb::detail::d2::fgt_node(void *,string_resource_index,void *,void *,void *,void *)
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1833093"></a>

## tbb::detail::d2::fgt_node_with_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 329 · function

```
void tbb::detail::d2::fgt_node_with_body(void *,string_resource_index,void *,void *,void *)
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-1833094"></a>

## tbb::detail::d2::fgt_node_with_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 330 · function

```
void tbb::detail::d2::fgt_node_with_body(void *,string_resource_index,void *,void *,void *,void *)
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1833095"></a>

## tbb::detail::d2::fgt_make_edge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 332 · function

```
void tbb::detail::d2::fgt_make_edge(void *,void *)
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-1833096"></a>

## tbb::detail::d2::fgt_remove_edge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 333 · function

```
void tbb::detail::d2::fgt_remove_edge(void *,void *)
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-1833097"></a>

## tbb::detail::d2::fgt_begin_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 335 · function

```
void tbb::detail::d2::fgt_begin_body(void *)
```

AST · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-1833098"></a>

## tbb::detail::d2::fgt_end_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 336 · function

```
void tbb::detail::d2::fgt_end_body(void *)
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-1833099"></a>

## tbb::detail::d2::fgt_async_try_put_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 338 · function

```
void tbb::detail::d2::fgt_async_try_put_begin(void *,void *)
```

AST · строки 338–338

```
338 Пустое тело функции.
```

<a id="sym-1833100"></a>

## tbb::detail::d2::fgt_async_try_put_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 339 · function

```
void tbb::detail::d2::fgt_async_try_put_end(void *,void *)
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-1833101"></a>

## tbb::detail::d2::fgt_async_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 340 · function

```
void tbb::detail::d2::fgt_async_reserve(void *,void *)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1833102"></a>

## tbb::detail::d2::fgt_async_commit

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 341 · function

```
void tbb::detail::d2::fgt_async_commit(void *,void *)
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-1833103"></a>

## tbb::detail::d2::fgt_reserve_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 342 · function

```
void tbb::detail::d2::fgt_reserve_wait(void *)
```

AST · строки 342–342

```
342 Пустое тело функции.
```

<a id="sym-1833104"></a>

## tbb::detail::d2::fgt_release_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 343 · function

```
void tbb::detail::d2::fgt_release_wait(void *)
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-1833105"></a>

## tbb::detail::d2::fgt_multiinput_multioutput_node_desc

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 346 · function

```
void tbb::detail::d2::fgt_multiinput_multioutput_node_desc(const NodeType *,const char *)
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1833106"></a>

## tbb::detail::d2::fgt_internal_input_alias_helper::alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 350 · function

```
void tbb::detail::d2::fgt_internal_input_alias_helper::alias_port(void *,PortsTuple &)
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-1833107"></a>

## tbb::detail::d2::fgt_internal_output_alias_helper::alias_port

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_trace_impl.h, строка 355 · function

```
void tbb::detail::d2::fgt_internal_output_alias_helper::alias_port(void *,PortsTuple &)
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-1833108"></a>

## WrapperBase::~WrapperBase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 136 · function

```
WrapperBase::~WrapperBase()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1833109"></a>

## WrapperBase::CopyTo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 137 · prototype

```
void WrapperBase::CopyTo(void *) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833110"></a>

## Wrapper::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 150 · function

```
const value_type & Wrapper::value() const
```

Границы Ctags · строки 150–150

```
150 Возвращает value_space
```

<a id="sym-1833111"></a>

## Wrapper::Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 153 · prototype

```
Wrapper::Wrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1833112"></a>

## Wrapper::_unwind_space::_unwind_space

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 158 · function

```
Wrapper::_unwind_space::_unwind_space(pointer_type p)
```

AST · строки 158–158

```
158 Инициализирует — : space(p)
158 Пустое тело функции.
```

<a id="sym-1833113"></a>

## Wrapper::_unwind_space::~_unwind_space

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 159 · function

```
Wrapper::_unwind_space::~_unwind_space()
```

AST · строки 159–161

```
160 Если (space)
160   Операция — (void) new (space) Wrapper<default_constructed>(default_constructed())
```

<a id="sym-1833114"></a>

## Wrapper::Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 164 · function

```
Wrapper::Wrapper(const T & other)
```

AST · строки 164–164

```
164 Инициализирует — : value_space(other)
164 Пустое тело функции.
```

<a id="sym-1833115"></a>

## Wrapper::Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 165 · prototype

```
Wrapper::Wrapper(const Wrapper & other)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833123)

<a id="sym-1833116"></a>

## Wrapper::CopyTo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 167 · function

```
void Wrapper::CopyTo(void * newSpace) const
```

AST · строки 167–171

```
168 Объявляет — _unwind_space guard((pointer_type)newSpace);
169 Операция — (void) new(newSpace) Wrapper(value_space)
170 Записывает в guard.space значение nullptr
```

<a id="sym-1833117"></a>

## Wrapper::~Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 172 · function

```
Wrapper::~Wrapper()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1833118"></a>

## Wrapper::_unwind_class::_unwind_class

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 196 · function

```
Wrapper::_unwind_class::_unwind_class(pointer_type p)
```

AST · строки 196–196

```
196 Инициализирует — : space(p), already_built(0)
196 Пустое тело функции.
```

<a id="sym-1833119"></a>

## Wrapper::_unwind_class::~_unwind_class

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 197 · function

```
Wrapper::_unwind_class::~_unwind_class()
```

AST · строки 197–202

```
198 Если (space)
199   Цикл — for(size_t i = already_built; i > 0 ; --i )
199     Вызывает space[i-1].~value_type()
200   Операция — (void) new(space) Wrapper<default_constructed>(default_constructed())
```

<a id="sym-1833120"></a>

## Wrapper::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 205 · function

```
const ArrayType & Wrapper::value() const
```

Границы Ctags · строки 205–208

```
206 Объявляет — char *vp = const_cast<char *>(value_space);
207 Возвращает reinterpret_cast<ArrayType &>(*vp)
```

<a id="sym-1833121"></a>

## Wrapper::Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 211 · prototype

```
Wrapper::Wrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1833122"></a>

## Wrapper::Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 214 · function

```
Wrapper::Wrapper(const ArrayType & other)
```

AST · строки 214–222

```
215 Объявляет — _unwind_class guard((pointer_type)value_space);
216 Объявляет — pointer_type vp = reinterpret_cast<pointer_type>(&value_space);
217 Цикл — for(size_t i = 0; i < N; ++i )
218   Операция — (void) new(vp++) value_type(other[i])
219   Операция — ++(guard.already_built)
221 Записывает в guard.space значение nullptr
```

<a id="sym-1833123"></a>

## Wrapper::Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 223 · function

```
Wrapper::Wrapper(const Wrapper & other)
```

AST · строки 223–233

```
223 Инициализирует — : WrapperBase()
225 Объявляет — _unwind_class guard((pointer_type)value_space);
226 Объявляет — pointer_type dp = reinterpret_cast<pointer_type>(value_space);
227 Объявляет — pointer_type sp = reinterpret_cast<pointer_type>(const_cast<char *>(other.value_space));
228 Цикл — for(size_t i = 0; i < N; ++i, ++dp, ++sp)
229   Операция — (void) new(dp) value_type(*sp)
230   Операция — ++(guard.already_built)
232 Записывает в guard.space значение nullptr
```

<a id="sym-1833124"></a>

## Wrapper::CopyTo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 235 · function

```
void Wrapper::CopyTo(void * newSpace) const
```

AST · строки 235–237

```
236 Операция — (void) new(newSpace) Wrapper(*this)
```

<a id="sym-1833125"></a>

## Wrapper::~Wrapper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 239 · function

```
Wrapper::~Wrapper()
```

AST · строки 239–243

```
241 Объявляет — pointer_type vp = reinterpret_cast<pointer_type>(&value_space);
242 Цикл — for(size_t i = N; i > 0 ; --i )
242   Вызывает vp[i-1].~value_type()
```

<a id="sym-1833126"></a>

## do_if::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 292 · function

```
void do_if::construct(void * mySpace,const T & x)
```

AST · строки 292–294

```
293 Операция — (void) new(mySpace) Wrapper<T>(x)
```

<a id="sym-1833127"></a>

## do_if::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 298 · function

```
void do_if::construct(void *,const T & x)
```

AST · строки 298–302

```
301 Вызывает ERROR_Type_Not_allowed_In_Tagged_Msg_Not_Member_Of_Tuple<T>::bad_type(x)
```

<a id="sym-1833128"></a>

## tagged_msg::variant::variant

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 347 · function

```
tagged_msg::variant::variant()
```

AST · строки 347–347

```
347 Операция — (void) new(&my_space) Wrapper<default_constructed>(default_constructed())
```

<a id="sym-1833129"></a>

## tagged_msg::variant::variant

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 350 · function

```
tagged_msg::variant::variant(const T & x)
```

AST · строки 350–352

```
351 Вызывает do_if<T, is_element_of<T, N, Tuple>::value>::construct(&my_space,x)
```

<a id="sym-1833130"></a>

## tagged_msg::variant::variant

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 354 · function

```
tagged_msg::variant::variant(const variant & other)
```

AST · строки 354–357

```
355 Объявляет — const WrapperBase * h = punned_cast<const WrapperBase *>(&(other.my_space));
356 Вызывает h->CopyTo(&my_space)
```

<a id="sym-1833131"></a>

## tagged_msg::variant::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 361 · function

```
void tagged_msg::variant::operator =(const variant & rhs)
```

AST · строки 361–368

```
362 Если (&rhs != this)
363   Объявляет — WrapperBase *h = punned_cast<WrapperBase *>(&my_space);
364   Вызывает h->~WrapperBase()
365   Объявляет — const WrapperBase *ch = punned_cast<const WrapperBase *>(&(rhs.my_space));
366   Вызывает ch->CopyTo(&my_space)
```

<a id="sym-1833132"></a>

## tagged_msg::variant::variant_cast_to

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 371 · function

```
const U & tagged_msg::variant::variant_cast_to() const
```

Границы Ctags · строки 371–377

```
372 Объявляет — const Wrapper<U> *h = dynamic_cast<const Wrapper<U>*>(punned_cast<const WrapperBase *>(&my_space));
373 Если (!h)
374   Вызывает throw_exception(exception_id::bad_tagged_msg_cast)
376 Возвращает h->value()
```

<a id="sym-1833133"></a>

## tagged_msg::variant::variant_is_a

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 379 · function

```
bool tagged_msg::variant::variant_is_a() const
```

AST · строки 379–379

```
379 Возвращает dynamic_cast<const Wrapper<U>*>(punned_cast<const WrapperBase *>(&my_space)) != nullptr
```

<a id="sym-1833134"></a>

## tagged_msg::variant::variant_is_default_constructed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 381 · function

```
bool tagged_msg::variant::variant_is_default_constructed() const
```

AST · строки 381–381

```
381 Возвращает variant_is_a<default_constructed>()
```

<a id="sym-1833135"></a>

## tagged_msg::variant::~variant

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 383 · function

```
tagged_msg::variant::~variant()
```

AST · строки 383–386

```
384 Объявляет — WrapperBase *h = punned_cast<WrapperBase *>(&my_space);
385 Вызывает h->~WrapperBase()
```

<a id="sym-1833136"></a>

## tagged_msg::tagged_msg

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 393 · function

```
tagged_msg::tagged_msg()
```

AST · строки 393–393

```
393 Инициализирует — : my_tag(TagType(~0)), my_msg()
393 Пустое тело функции.
```

<a id="sym-1833137"></a>

## tagged_msg::tagged_msg

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 396 · function

```
tagged_msg::tagged_msg(T const & index,R const & value)
```

AST · строки 396–396

```
396 Инициализирует — : my_tag(index), my_msg(value)
396 Пустое тело функции.
```

<a id="sym-1833138"></a>

## tagged_msg::tagged_msg

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 399 · function

```
tagged_msg::tagged_msg(T const & index,R (& value)[N])
```

AST · строки 399–399

```
399 Инициализирует — : my_tag(index), my_msg(value)
399 Пустое тело функции.
```

<a id="sym-1833139"></a>

## tagged_msg::set_tag

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 401 · function

```
void tagged_msg::set_tag(TagType const & index)
```

Выполняет присваивание my_tag из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–401

```
401 Записывает в my_tag значение index
```

<a id="sym-1833140"></a>

## tagged_msg::tag

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 402 · function

```
TagType tagged_msg::tag() const
```

AST · строки 402–402

```
402 Возвращает my_tag
```

<a id="sym-1833141"></a>

## tagged_msg::cast_to

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 405 · function

```
const V & tagged_msg::cast_to() const
```

Границы Ctags · строки 405–405

```
405 Возвращает my_msg.template variant_cast_to<V>()
```

<a id="sym-1833142"></a>

## tagged_msg::is_a

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 408 · function

```
bool tagged_msg::is_a() const
```

AST · строки 408–408

```
408 Возвращает my_msg.template variant_is_a<V>()
```

<a id="sym-1833143"></a>

## tagged_msg::is_default_constructed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 410 · function

```
bool tagged_msg::is_default_constructed() const
```

Возвращает результат my_msg.variant_is_default_constructed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает my_msg.variant_is_default_constructed()
```

<a id="sym-1833144"></a>

## cast_to

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 415 · function

```
const V & cast_to(T const & t)
```

Границы Ctags · строки 415–415

```
415 Возвращает t.template cast_to<V>()
```

<a id="sym-1833145"></a>

## is_a

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_flow_graph_types_impl.h, строка 418 · function

```
bool is_a(T const & t)
```

AST · строки 418–418

```
418 Возвращает t.template is_a<V>()
```

<a id="sym-1833146"></a>

## tbb::detail::d1::hash_compare::hash_compare

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 35 · prototype

```
tbb::detail::d1::hash_compare::hash_compare()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833147"></a>

## tbb::detail::d1::hash_compare::hash_compare

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 36 · function

```
tbb::detail::d1::hash_compare::hash_compare(hasher hash,key_equal equal)
```

AST · строки 36–36

```
36 Инициализирует — : my_hasher(hash), my_equal(equal)
36 Пустое тело функции.
```

<a id="sym-1833148"></a>

## tbb::detail::d1::hash_compare::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 38 · function

```
std::size_t tbb::detail::d1::hash_compare::operator ()(const Key & key) const
```

AST · строки 38–40

```
39 Возвращает std::size_t(my_hasher(key))
```

<a id="sym-1833149"></a>

## tbb::detail::d1::hash_compare::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 42 · function

```
bool tbb::detail::d1::hash_compare::operator ()(const Key & key1,const Key & key2) const
```

Возвращает результат my_equal с аргументами key1, key2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает my_equal(key1, key2)
```

<a id="sym-1833150"></a>

## tbb::detail::d1::hash_compare::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 47 · function

```
std::size_t tbb::detail::d1::hash_compare::operator ()(const K & key) const
```

AST · строки 47–49

```
48 Возвращает std::size_t(my_hasher(key))
```

<a id="sym-1833151"></a>

## tbb::detail::d1::hash_compare::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 52 · function

```
bool tbb::detail::d1::hash_compare::operator ()(const K1 & key1,const K2 & key2) const
```

Возвращает результат my_equal с аргументами key1, key2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает my_equal(key1, key2)
```

<a id="sym-1833152"></a>

## tbb::detail::d1::hash_compare::hash_function

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 56 · function

```
hasher tbb::detail::d1::hash_compare::hash_function() const
```

AST · строки 56–58

```
57 Возвращает my_hasher
```

<a id="sym-1833153"></a>

## tbb::detail::d1::hash_compare::key_eq

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 60 · function

```
key_equal tbb::detail::d1::hash_compare::key_eq() const
```

AST · строки 60–62

```
61 Возвращает my_equal
```

<a id="sym-1833154"></a>

## tbb::detail::d1::tbb_hash_compare::hash

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 74 · function

```
std::size_t tbb::detail::d1::tbb_hash_compare::hash(const Key & a) const
```

Возвращает результат my_hash_func с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает my_hash_func(a)
```

<a id="sym-1833155"></a>

## tbb::detail::d1::tbb_hash_compare::equal

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 80 · function

```
bool tbb::detail::d1::tbb_hash_compare::equal(const Key & a,const Key & b) const
```

Возвращает результат my_key_equal с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает my_key_equal(a, b)
```

<a id="sym-1833156"></a>

## std::hash::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 112 · function

```
std::size_t std::hash::operator ()(const std::pair<T,U> & p) const
```

AST · строки 112–114

```
113 Возвращает first_hash(p.first) ^ second_hash(p.second)
```

<a id="sym-1833157"></a>

## std::hash::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_hash_compare.h, строка 127 · function

```
std::size_t std::hash::operator ()(const std::basic_string<CharT,Traits,Allocator> & s) const
```

AST · строки 127–133

```
128 Объявляет — std::size_t h = 0;
129 Цикл — for ( const CharT* c = s.c_str(); *c; ++c )
130   Записывает в h значение h * hash_multiplier ^ char_hash(*c)
132 Возвращает h
```

<a id="sym-1833158"></a>

## tbb::detail::d1::intrusive_list_node::intrusive_list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_intrusive_list_node.h, строка 33 · function

```
tbb::detail::d1::intrusive_list_node::intrusive_list_node()
```

AST · строки 33–33

```
33 Записывает в my_prev_node значение my_next_node = this
```

<a id="sym-1833159"></a>

## tbb::detail::d0::yield

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 65 · function

```
void tbb::detail::d0::yield()
```

AST · строки 65–68

```
66 Объявляет — int err = sched_yield();
67 Вызывает __TBB_ASSERT_EX(err == 0, "sched_yield has failed")
```

<a id="sym-1833160"></a>

## tbb::detail::d0::atomic_fence_seq_cst

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 82 · function

```
void tbb::detail::d0::atomic_fence_seq_cst()
```

AST · строки 82–89

```
83 Ветка препроцессора — #if (__TBB_x86_64 || __TBB_x86_32) && defined(__GNUC__) && __GNUC__ < 11
84   Объявляет — unsigned char dummy = 0u;
85   Операция — __asm__ __volatile__ ("lock; notb %0" : "+m" (dummy) :: "memory")
86   Ветка препроцессора — #else
87     Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1833161"></a>

## tbb::detail::d0::machine_pause

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 95 · function

```
void tbb::detail::d0::machine_pause(int32_t delay)
```

AST · строки 95–104

```
96 Ветка препроцессора — #if __TBB_x86_64 || __TBB_x86_32
97   Цикл с условием — while (delay-- > 0)
97     Вызывает _mm_pause()
98   Ветка препроцессора — #elif __ARM_ARCH_7A__ || __aarch64__
99     Цикл с условием — while (delay-- > 0)
99       Операция — __asm__ __volatile__("isb sy" ::: "memory")
100     Ветка препроцессора — #else /* Generic */
101       Операция — (void)delay
102       Вызывает yield()
```

<a id="sym-1833162"></a>

## tbb::detail::d0::gnu_builtins::clz

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 113 · function

```
uintptr_t tbb::detail::d0::gnu_builtins::clz(unsigned int x)
```

AST · строки 113–113

```
113 Возвращает static_cast<uintptr_t>(__builtin_clz(x))
```

<a id="sym-1833163"></a>

## tbb::detail::d0::gnu_builtins::clz

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 114 · function

```
uintptr_t tbb::detail::d0::gnu_builtins::clz(unsigned long int x)
```

AST · строки 114–114

```
114 Возвращает static_cast<uintptr_t>(__builtin_clzl(x))
```

<a id="sym-1833164"></a>

## tbb::detail::d0::gnu_builtins::clz

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 115 · function

```
uintptr_t tbb::detail::d0::gnu_builtins::clz(unsigned long long int x)
```

AST · строки 115–115

```
115 Возвращает static_cast<uintptr_t>(__builtin_clzll(x))
```

<a id="sym-1833165"></a>

## tbb::detail::d0::msvc_intrinsics::bit_scan_reverse

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 120 · function

```
uintptr_t tbb::detail::d0::msvc_intrinsics::bit_scan_reverse(uintptr_t i)
```

AST · строки 120–124

```
121 Объявляет — unsigned long j;
122 Вызывает __TBB_W(_BitScanReverse)( &j, i )
123 Возвращает j
```

<a id="sym-1833166"></a>

## tbb::detail::d0::number_of_bits

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 129 · function

```
std::uintptr_t tbb::detail::d0::number_of_bits()
```

AST · строки 129–131

```
130 Возвращает sizeof(T) * CHAR_BIT
```

<a id="sym-1833167"></a>

## tbb::detail::d0::machine_log2

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 134 · function

```
uintptr_t tbb::detail::d0::machine_log2(uintptr_t x)
```

AST с фрагментами · строки 134–175

```
135 Ветка препроцессора — #if defined(__GNUC__) || defined(__clang__)
137   Возвращает (number_of_bits<decltype(x)>() - 1) ^ gnu_builtins::clz(x)
138   Ветка препроцессора — #elif defined(_MSC_VER)
139     Возвращает msvc_intrinsics::bit_scan_reverse(x)
140     Ветка препроцессора — #elif __i386__ || __i386 /*for Sun OS*/ || __MINGW32__
141       Объявляет — uintptr_t j, i = x;
142       Операция — __asm__("bsr %1,%0" : "=r"(j) : "r"(i))
143       Возвращает j
144       Ветка препроцессора — #elif __powerpc__ || __POWERPC__
145         Ветка препроцессора — #if __TBB_WORDSIZE==8
146           Операция — __asm__ __volatile__ ("cntlzd %0,%0" : "+r"(x))
147           Возвращает 63 - static_cast<intptr_t>(x)
148           Ветка препроцессора — #else
149             Операция — __asm__ __volatile__ ("cntlzw %0,%0" : "+r"(x))
150             Возвращает 31 - static_cast<intptr_t>(x)
152         Ветка препроцессора — #elif __sparc
153           Объявляет — uint64_t count;
155           Обновляет x операцией |= с (x >> 1)
156           Обновляет x операцией |= с (x >> 2)
157           Обновляет x операцией |= с (x >> 4)
158           Обновляет x операцией |= с (x >> 8)
159           Обновляет x операцией |= с (x >> 16)
160           Обновляет x операцией |= с (x >> 32)
162           Операция — __asm__ ("popc %1, %0" : "=r"(count) : "r"(x) )
163           Возвращает count - 1
164           Ветка препроцессора — #else
165             Объявляет — intptr_t result = 0;
167             Если ( sizeof(x) > 4 && (uintptr_t tmp = x >> 32) )
167               Записывает в x значение tmp
167               Обновляет result операцией += с 32
168             Если ( uintptr_t tmp = x >> 16 )
168               Записывает в x значение tmp
168               Обновляет result операцией += с 16
169             Если ( uintptr_t tmp = x >> 8 )
169               Записывает в x значение tmp
169               Обновляет result операцией += с 8
170             Если ( uintptr_t tmp = x >> 4 )
170               Записывает в x значение tmp
170               Обновляет result операцией += с 4
171             Если ( uintptr_t tmp = x >> 2 )
171               Записывает в x значение tmp
171               Обновляет result операцией += с 2
173             Возвращает (x & 2) ? result + 1 : result
```

<a id="sym-1833168"></a>

## tbb::detail::d0::llvm_builtins::builtin_bitreverse

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 182 · function

```
uint8_t tbb::detail::d0::llvm_builtins::builtin_bitreverse(uint8_t x)
```

AST · строки 182–182

```
182 Возвращает __builtin_bitreverse8 (x)
```

<a id="sym-1833169"></a>

## tbb::detail::d0::llvm_builtins::builtin_bitreverse

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 183 · function

```
uint16_t tbb::detail::d0::llvm_builtins::builtin_bitreverse(uint16_t x)
```

Возвращает результат __builtin_bitreverse16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает __builtin_bitreverse16(x)
```

<a id="sym-1833170"></a>

## tbb::detail::d0::llvm_builtins::builtin_bitreverse

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 184 · function

```
uint32_t tbb::detail::d0::llvm_builtins::builtin_bitreverse(uint32_t x)
```

Возвращает результат __builtin_bitreverse32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает __builtin_bitreverse32(x)
```

<a id="sym-1833171"></a>

## tbb::detail::d0::llvm_builtins::builtin_bitreverse

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 185 · function

```
uint64_t tbb::detail::d0::llvm_builtins::builtin_bitreverse(uint64_t x)
```

Возвращает результат __builtin_bitreverse64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает __builtin_bitreverse64(x)
```

<a id="sym-1833172"></a>

## tbb::detail::d0::reverse_byte

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 213 · function

```
unsigned char tbb::detail::d0::reverse_byte(unsigned char src)
```

AST · строки 213–215

```
214 Возвращает reverse<unsigned char>::byte_table[src]
```

<a id="sym-1833173"></a>

## tbb::detail::d0::machine_reverse_bits

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 219 · function

```
T tbb::detail::d0::machine_reverse_bits(T src)
```

AST · строки 219–233

```
220 Ветка препроцессора — #if TBB_USE_CLANG_BITREVERSE_BUILTINS
221   Возвращает builtin_bitreverse(fixed_width_cast(src))
222   Ветка препроцессора — #else /* Generic */
223     Объявляет — T dst;
224     Объявляет — unsigned char *original = reinterpret_cast<unsigned char *>(&src);
225     Объявляет — unsigned char *reversed = reinterpret_cast<unsigned char *>(&dst);
227     Цикл — for ( int i = sizeof(T) - 1; i >= 0; i-- )
228       Записывает в reversed[i] значение reverse_byte( original[sizeof(T) - i - 1] )
231     Возвращает dst
```

<a id="sym-1833174"></a>

## tbb::detail::d1::cpu_ctl_env::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 257 · function

```
bool tbb::detail::d1::cpu_ctl_env::operator !=(const cpu_ctl_env & ctl) const
```

AST с фрагментами · строки 257–263

```
258 Фрагмент с неоднозначным синтаксисом — return
259 Ветка препроцессора — #if (__TBB_x86_32 || __TBB_x86_64)
260   Фрагмент с неоднозначным синтаксисом — mxcsr != ctl.mxcsr ||
262 Операция — x87cw != ctl.x87cw
```

<a id="sym-1833175"></a>

## tbb::detail::d1::cpu_ctl_env::get_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 264 · function

```
void tbb::detail::d1::cpu_ctl_env::get_env()
```

AST · строки 264–269

```
265 Записывает в x87cw значение _control87(0, 0)
266 Ветка препроцессора — #if (__TBB_x86_32 || __TBB_x86_64)
267   Записывает в mxcsr значение _mm_getcsr()
```

<a id="sym-1833176"></a>

## tbb::detail::d1::cpu_ctl_env::set_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 270 · function

```
void tbb::detail::d1::cpu_ctl_env::set_env() const
```

AST · строки 270–275

```
271 Вызывает _control87(x87cw, X87CW_CONTROL_MASK)
272 Ветка препроцессора — #if (__TBB_x86_32 || __TBB_x86_64)
273   Вызывает _mm_setcsr(mxcsr & MXCSR_CONTROL_MASK)
```

<a id="sym-1833177"></a>

## tbb::detail::r1::cache_aligned_allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 320 · prototype

```
void * __TBB_EXPORTED_FUNC tbb::detail::r1::cache_aligned_allocate(std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833178"></a>

## tbb::detail::r1::cache_aligned_deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 321 · prototype

```
void __TBB_EXPORTED_FUNC tbb::detail::r1::cache_aligned_deallocate(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833179"></a>

## tbb::detail::d1::cpu_ctl_env::cpu_ctl_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 329 · function

```
tbb::detail::d1::cpu_ctl_env::cpu_ctl_env()
```

AST · строки 329–329

```
329 Инициализирует — : my_fenv_ptr(nullptr)
329 Пустое тело функции.
```

<a id="sym-1833180"></a>

## tbb::detail::d1::cpu_ctl_env::~cpu_ctl_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 330 · function

```
tbb::detail::d1::cpu_ctl_env::~cpu_ctl_env()
```

AST · строки 330–333

```
331 Если ( my_fenv_ptr )
332   Вызывает r1::cache_aligned_deallocate( (void*)my_fenv_ptr )
```

<a id="sym-1833181"></a>

## tbb::detail::d1::cpu_ctl_env::cpu_ctl_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 340 · function

```
tbb::detail::d1::cpu_ctl_env::cpu_ctl_env(const cpu_ctl_env & src)
```

AST · строки 340–342

```
340 Инициализирует — : my_fenv_ptr(nullptr)
341 Записывает в *this значение src
```

<a id="sym-1833182"></a>

## tbb::detail::d1::cpu_ctl_env::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 343 · function

```
cpu_ctl_env & tbb::detail::d1::cpu_ctl_env::operator =(const cpu_ctl_env & src)
```

Границы Ctags · строки 343–349

```
344 Вызывает __TBB_ASSERT( src.my_fenv_ptr, nullptr)
345 Если ( !my_fenv_ptr )
346   Записывает в my_fenv_ptr значение (fenv_t*)r1::cache_aligned_allocate(sizeof(fenv_t))
347 Записывает в *my_fenv_ptr значение *src.my_fenv_ptr
348 Возвращает *this
```

<a id="sym-1833183"></a>

## tbb::detail::d1::cpu_ctl_env::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 350 · function

```
bool tbb::detail::d1::cpu_ctl_env::operator !=(const cpu_ctl_env & ctl) const
```

AST · строки 350–354

```
351 Вызывает __TBB_ASSERT( my_fenv_ptr, "cpu_ctl_env is not initialized." )
352 Вызывает __TBB_ASSERT( ctl.my_fenv_ptr, "cpu_ctl_env is not initialized." )
353 Возвращает std::memcmp( (void*)my_fenv_ptr, (void*)ctl.my_fenv_ptr, sizeof(fenv_t) )
```

<a id="sym-1833184"></a>

## tbb::detail::d1::cpu_ctl_env::get_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 355 · function

```
void tbb::detail::d1::cpu_ctl_env::get_env()
```

AST · строки 355–359

```
356 Если ( !my_fenv_ptr )
357   Записывает в my_fenv_ptr значение (fenv_t*)r1::cache_aligned_allocate(sizeof(fenv_t))
358 Вызывает fegetenv( my_fenv_ptr )
```

<a id="sym-1833185"></a>

## tbb::detail::d1::cpu_ctl_env::set_env

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_machine.h, строка 360 · function

```
const cpu_ctl_env & tbb::detail::d1::cpu_ctl_env::set_env() const
```

Границы Ctags · строки 360–364

```
361 Вызывает __TBB_ASSERT( my_fenv_ptr, "cpu_ctl_env is not initialized." )
362 Вызывает fesetenv( my_fenv_ptr )
363 Возвращает *this
```

<a id="sym-1833186"></a>

## tbb::detail::d0::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_mutex_common.h, строка 34 · prototype

```
lock. tbb::detail::d0::acquire(mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833187"></a>

## tbb::detail::d0::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_mutex_common.h, строка 36 · prototype

```
lock. tbb::detail::d0::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1833188"></a>

## tbb::detail::d0::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_mutex_common.h, строка 43 · prototype

```
lock. tbb::detail::d0::acquire(mutex,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833189"></a>

## tbb::detail::d1::node_handle_accessor::get_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 32 · function

```
NodeHandleType::node * tbb::detail::d1::node_handle_accessor::get_node_ptr(NodeHandleType & nh)
```

Возвращает результат nh.get_node_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–34

```
33 Возвращает nh.get_node_ptr()
```

<a id="sym-1833190"></a>

## tbb::detail::d1::node_handle_accessor::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 37 · function

```
NodeHandleType tbb::detail::d1::node_handle_accessor::construct(typename NodeHandleType::node * node_ptr)
```

AST · строки 37–39

```
38 Возвращает NodeHandleType{node_ptr}
```

<a id="sym-1833191"></a>

## tbb::detail::d1::node_handle_accessor::deactivate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 42 · function

```
void tbb::detail::d1::node_handle_accessor::deactivate(NodeHandleType & nh)
```

Передаёт управление nh.deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает nh.deactivate()
```

<a id="sym-1833192"></a>

## tbb::detail::d1::node_handle_base::node_handle_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 56 · function

```
tbb::detail::d1::node_handle_base::node_handle_base()
```

AST · строки 56–56

```
56 Инициализирует — : my_node(nullptr), my_allocator()
56 Пустое тело функции.
```

<a id="sym-1833193"></a>

## tbb::detail::d1::node_handle_base::node_handle_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 57 · function

```
tbb::detail::d1::node_handle_base::node_handle_base(node_handle_base && nh)
```

AST · строки 57–60

```
57 Инициализирует — : my_node(nh.my_node), my_allocator(std::move(nh.my_allocator))
59 Записывает в nh.my_node значение nullptr
```

<a id="sym-1833194"></a>

## tbb::detail::d1::node_handle_base::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 62 · function

```
__TBB_nodiscard bool tbb::detail::d1::node_handle_base::empty() const
```

Результат определяет оператор == для левого операнда my_node и правого операнда nullptr.

AST · строки 62–62

```
62 Возвращает my_node == nullptr
```

<a id="sym-1833195"></a>

## tbb::detail::d1::node_handle_base::operator bool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 63 · function

```
tbb::detail::d1::node_handle_base::operator bool() const
```

Результат определяет оператор != для левого операнда my_node и правого операнда nullptr.

Границы Ctags · строки 63–63

```
63 Возвращает my_node != nullptr
```

<a id="sym-1833196"></a>

## tbb::detail::d1::node_handle_base::~node_handle_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 65 · function

```
tbb::detail::d1::node_handle_base::~node_handle_base()
```

Передаёт управление internal_destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает internal_destroy()
```

<a id="sym-1833197"></a>

## tbb::detail::d1::node_handle_base::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 67 · function

```
node_handle_base & tbb::detail::d1::node_handle_base::operator =(node_handle_base && nh)
```

Границы Ctags · строки 67–73

```
68 Вызывает internal_destroy()
69 Записывает в my_node значение nh.my_node
70 Вызывает move_assign_allocators(my_allocator, nh.my_allocator)
71 Вызывает nh.deactivate()
72 Возвращает *this
```

<a id="sym-1833198"></a>

## tbb::detail::d1::node_handle_base::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 75 · function

```
void tbb::detail::d1::node_handle_base::swap(node_handle_base & nh)
```

AST · строки 75–79

```
76 Объявляет — using std::swap;
77 Вызывает swap(my_node, nh.my_node)
78 Вызывает swap_allocators(my_allocator, nh.my_allocator)
```

<a id="sym-1833199"></a>

## tbb::detail::d1::node_handle_base::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 81 · function

```
allocator_type tbb::detail::d1::node_handle_base::get_allocator() const
```

AST · строки 81–83

```
82 Возвращает my_allocator
```

<a id="sym-1833200"></a>

## tbb::detail::d1::node_handle_base::node_handle_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 86 · function

```
tbb::detail::d1::node_handle_base::node_handle_base(node * n)
```

AST · строки 86–86

```
86 Инициализирует — : my_node(n)
86 Пустое тело функции.
```

<a id="sym-1833201"></a>

## tbb::detail::d1::node_handle_base::internal_destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 88 · function

```
void tbb::detail::d1::node_handle_base::internal_destroy()
```

AST · строки 88–94

```
89 Если (my_node != nullptr)
90   Вызывает allocator_traits_type::destroy(my_allocator, my_node->storage())
91   Объявляет — typename allocator_traits_type::template rebind_alloc<node> node_allocator(my_allocator);
92   Вызывает node_allocator.deallocate(my_node, 1)
```

<a id="sym-1833202"></a>

## tbb::detail::d1::node_handle_base::get_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 96 · function

```
node * tbb::detail::d1::node_handle_base::get_node_ptr()
```

AST · строки 96–96

```
96 Возвращает my_node
```

<a id="sym-1833203"></a>

## tbb::detail::d1::node_handle_base::deactivate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 98 · function

```
void tbb::detail::d1::node_handle_base::deactivate()
```

Выполняет присваивание my_node из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в my_node значение nullptr
```

<a id="sym-1833204"></a>

## tbb::detail::d1::node_handle::node_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 113 · prototype

```
tbb::detail::d1::node_handle::node_handle()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833205"></a>

## tbb::detail::d1::node_handle::key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 115 · function

```
key_type & tbb::detail::d1::node_handle::key() const
```

Границы Ctags · строки 115–118

```
116 Вызывает __TBB_ASSERT(!this->empty(), "Cannot get key from the empty node_type object")
117 Возвращает *const_cast<key_type*>(&(this->my_node->value().first))
```

<a id="sym-1833206"></a>

## tbb::detail::d1::node_handle::mapped

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 120 · function

```
mapped_type & tbb::detail::d1::node_handle::mapped() const
```

Границы Ctags · строки 120–123

```
121 Вызывает __TBB_ASSERT(!this->empty(), "Cannot get mapped value from the empty node_type object")
122 Возвращает this->my_node->value().second
```

<a id="sym-1833207"></a>

## tbb::detail::d1::node_handle::node_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 128 · function

```
tbb::detail::d1::node_handle::node_handle(typename base_type::node * n)
```

AST · строки 128–128

```
128 Инициализирует — : base_type(n)
128 Пустое тело функции.
```

<a id="sym-1833208"></a>

## tbb::detail::d1::node_handle::node_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 139 · prototype

```
tbb::detail::d1::node_handle::node_handle()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833209"></a>

## tbb::detail::d1::node_handle::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 141 · function

```
value_type & tbb::detail::d1::node_handle::value() const
```

Границы Ctags · строки 141–144

```
142 Вызывает __TBB_ASSERT(!this->empty(), "Cannot get value from the empty node_type object")
143 Возвращает *const_cast<value_type*>(&(this->my_node->value()))
```

<a id="sym-1833210"></a>

## tbb::detail::d1::node_handle::node_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 149 · function

```
tbb::detail::d1::node_handle::node_handle(typename base_type::node * n)
```

AST · строки 149–149

```
149 Инициализирует — : base_type(n)
149 Пустое тело функции.
```

<a id="sym-1833211"></a>

## tbb::detail::d1::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_node_handle.h, строка 153 · function

```
void tbb::detail::d1::swap(node_handle<Key,Value,Node,Allocator> & lhs,node_handle<Key,Value,Node,Allocator> & rhs)
```

Возвращает результат lhs.swap с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает lhs.swap(rhs)
```

<a id="sym-1833212"></a>

## tbb::detail::r1::set_end_of_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 42 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::set_end_of_input(d1::base_filter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833213"></a>

## tbb::detail::d1::base_filter::not_in_pipeline

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 56 · function

```
base_filter * tbb::detail::d1::base_filter::not_in_pipeline()
```

AST · строки 56–56

```
56 Возвращает reinterpret_cast<base_filter*>(std::intptr_t(-1))
```

<a id="sym-1833214"></a>

## tbb::detail::d1::base_filter::base_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 67 · prototype

```
tbb::detail::d1::base_filter::base_filter(const base_filter &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833215"></a>

## tbb::detail::d1::base_filter::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 68 · prototype

```
base_filter & tbb::detail::d1::base_filter::operator =(const base_filter &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833216"></a>

## tbb::detail::d1::base_filter::base_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 71 · function

```
tbb::detail::d1::base_filter::base_filter(unsigned int m)
```

AST · строки 71–76

```
71 Инициализирует — : next_filter_in_pipeline(not_in_pipeline()), my_input_buffer(nullptr), my_filter_mode(m), my_pipeline(nullptr)
76 Пустое тело функции.
```

<a id="sym-1833217"></a>

## tbb::detail::d1::base_filter::set_end_of_input

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 79 · function

```
void tbb::detail::d1::base_filter::set_end_of_input()
```

Передаёт управление r1::set_end_of_input с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает r1::set_end_of_input(*this)
```

<a id="sym-1833218"></a>

## tbb::detail::d1::base_filter::is_serial

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 85 · function

```
bool tbb::detail::d1::base_filter::is_serial() const
```

Возвращает результат bool с аргументами  my_filter_mode & filter_is_serial . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает bool( my_filter_mode & filter_is_serial )
```

<a id="sym-1833219"></a>

## tbb::detail::d1::base_filter::is_ordered

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 90 · function

```
bool tbb::detail::d1::base_filter::is_ordered() const
```

AST · строки 90–92

```
91 Возвращает (my_filter_mode & filter_is_serial) && !(my_filter_mode & filter_is_out_of_order)
```

<a id="sym-1833220"></a>

## tbb::detail::d1::base_filter::object_may_be_null

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 95 · function

```
bool tbb::detail::d1::base_filter::object_may_be_null()
```

AST · строки 95–97

```
96 Возвращает ( my_filter_mode & filter_may_emit_null ) == filter_may_emit_null
```

<a id="sym-1833221"></a>

## tbb::detail::d1::base_filter::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 101 · prototype

```
void * tbb::detail::d1::base_filter::operator ()(void * item)
```

Явное объявление · строки 101–101

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1833222"></a>

## tbb::detail::d1::base_filter::~base_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 104 · function

```
tbb::detail::d1::base_filter::~base_filter()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1833223"></a>

## tbb::detail::d1::base_filter::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 109 · function

```
void tbb::detail::d1::base_filter::finalize(void *)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1833224"></a>

## tbb::detail::d1::flow_control::flow_control

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 136 · prototype

```
tbb::detail::d1::flow_control::flow_control()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833225"></a>

## tbb::detail::d1::flow_control::stop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 142 · function

```
void tbb::detail::d1::flow_control::stop()
```

Выполняет присваивание is_pipeline_stopped из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в is_pipeline_stopped значение true
```

<a id="sym-1833226"></a>

## tbb::detail::d1::token_helper::create_token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 182 · function

```
pointer tbb::detail::d1::token_helper::create_token(value_type && source)
```

AST · строки 182–184

```
183 Возвращает new (r1::allocate_memory(sizeof(T))) T(std::move(source))
```

<a id="sym-1833227"></a>

## tbb::detail::d1::token_helper::token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 185 · function

```
value_type & tbb::detail::d1::token_helper::token(pointer & t)
```

Границы Ctags · строки 185–185

```
185 Возвращает *t
```

<a id="sym-1833228"></a>

## tbb::detail::d1::token_helper::cast_to_void_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 186 · function

```
void * tbb::detail::d1::token_helper::cast_to_void_ptr(pointer ref)
```

AST · строки 186–186

```
186 Возвращает reinterpret_cast<void *>(ref)
```

<a id="sym-1833229"></a>

## tbb::detail::d1::token_helper::cast_from_void_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 187 · function

```
pointer tbb::detail::d1::token_helper::cast_from_void_ptr(void * ref)
```

AST · строки 187–187

```
187 Возвращает reinterpret_cast<pointer>(ref)
```

<a id="sym-1833230"></a>

## tbb::detail::d1::token_helper::destroy_token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 188 · function

```
void tbb::detail::d1::token_helper::destroy_token(pointer token)
```

AST · строки 188–191

```
189 Вызывает token->~value_type()
190 Вызывает r1::deallocate_memory(token)
```

<a id="sym-1833231"></a>

## tbb::detail::d1::token_helper::create_token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 199 · function

```
pointer tbb::detail::d1::token_helper::create_token(const value_type & source)
```

AST · строки 199–199

```
199 Возвращает source
```

<a id="sym-1833232"></a>

## tbb::detail::d1::token_helper::token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 200 · function

```
value_type & tbb::detail::d1::token_helper::token(pointer & t)
```

Границы Ctags · строки 200–200

```
200 Возвращает t
```

<a id="sym-1833233"></a>

## tbb::detail::d1::token_helper::cast_to_void_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 201 · function

```
void * tbb::detail::d1::token_helper::cast_to_void_ptr(pointer ref)
```

AST · строки 201–201

```
201 Возвращает reinterpret_cast<void *>(ref)
```

<a id="sym-1833234"></a>

## tbb::detail::d1::token_helper::cast_from_void_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 202 · function

```
pointer tbb::detail::d1::token_helper::cast_from_void_ptr(void * ref)
```

AST · строки 202–202

```
202 Возвращает reinterpret_cast<pointer>(ref)
```

<a id="sym-1833235"></a>

## tbb::detail::d1::token_helper::destroy_token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 203 · function

```
void tbb::detail::d1::token_helper::destroy_token(pointer)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1833236"></a>

## tbb::detail::d1::token_helper::create_token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 215 · function

```
pointer tbb::detail::d1::token_helper::create_token(const value_type & source)
```

AST · строки 215–215

```
215 Возвращает source
```

<a id="sym-1833237"></a>

## tbb::detail::d1::token_helper::token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 216 · function

```
value_type & tbb::detail::d1::token_helper::token(pointer & t)
```

Границы Ctags · строки 216–216

```
216 Возвращает t
```

<a id="sym-1833238"></a>

## tbb::detail::d1::token_helper::cast_to_void_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 217 · function

```
void * tbb::detail::d1::token_helper::cast_to_void_ptr(pointer ref)
```

AST · строки 217–222

```
218 Объявляет — type_to_void_ptr_map mymap;
219 Записывает в mymap.void_overlay значение nullptr
220 Записывает в mymap.actual_value значение ref
221 Возвращает mymap.void_overlay
```

<a id="sym-1833239"></a>

## tbb::detail::d1::token_helper::cast_from_void_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 223 · function

```
pointer tbb::detail::d1::token_helper::cast_from_void_ptr(void * ref)
```

AST · строки 223–227

```
224 Объявляет — type_to_void_ptr_map mymap;
225 Записывает в mymap.void_overlay значение ref
226 Возвращает mymap.actual_value
```

<a id="sym-1833240"></a>

## tbb::detail::d1::token_helper::destroy_token

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 228 · function

```
void tbb::detail::d1::token_helper::destroy_token(pointer)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1833241"></a>

## tbb::detail::d1::concrete_filter::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 240 · function

```
void * tbb::detail::d1::concrete_filter::operator ()(void * input)
```

AST · строки 240–245

```
241 Объявляет — input_pointer temp_input = input_helper::cast_from_void_ptr(input);
242 Объявляет — output_pointer temp_output = output_helper::create_token(tbb::detail::invoke(my_body, std::move(input_helper::token(temp_input))));
243 Вызывает input_helper::destroy_token(temp_input)
244 Возвращает output_helper::cast_to_void_ptr(temp_output)
```

<a id="sym-1833242"></a>

## tbb::detail::d1::concrete_filter::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 247 · function

```
void tbb::detail::d1::concrete_filter::finalize(void * input)
```

AST · строки 247–250

```
248 Объявляет — input_pointer temp_input = input_helper::cast_from_void_ptr(input);
249 Вызывает input_helper::destroy_token(temp_input)
```

<a id="sym-1833243"></a>

## tbb::detail::d1::concrete_filter::concrete_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 253 · function

```
tbb::detail::d1::concrete_filter::concrete_filter(unsigned int m,const Body & body)
```

AST · строки 253–253

```
253 Инициализирует — : base_filter(m), my_body(body)
253 Пустое тело функции.
```

<a id="sym-1833244"></a>

## tbb::detail::d1::concrete_filter::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 263 · function

```
void * tbb::detail::d1::concrete_filter::operator ()(void *)
```

AST · строки 263–272

```
264 Объявляет — flow_control control;
265 Объявляет — output_pointer temp_output = output_helper::create_token(my_body(control));
266 Если (control.is_pipeline_stopped)
267   Вызывает output_helper::destroy_token(temp_output)
268   Вызывает set_end_of_input()
269   Возвращает nullptr
271 Возвращает output_helper::cast_to_void_ptr(temp_output)
```

<a id="sym-1833245"></a>

## tbb::detail::d1::concrete_filter::concrete_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 275 · function

```
tbb::detail::d1::concrete_filter::concrete_filter(unsigned int m,const Body & body)
```

AST · строки 275–278

```
275 Инициализирует — : base_filter(m | filter_may_emit_null), my_body(body)
278 Пустое тело функции.
```

<a id="sym-1833246"></a>

## tbb::detail::d1::concrete_filter::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 288 · function

```
void * tbb::detail::d1::concrete_filter::operator ()(void * input)
```

AST · строки 288–293

```
289 Объявляет — input_pointer temp_input = input_helper::cast_from_void_ptr(input);
290 Вызывает tbb::detail::invoke(my_body, std::move(input_helper::token(temp_input)))
291 Вызывает input_helper::destroy_token(temp_input)
292 Возвращает nullptr
```

<a id="sym-1833247"></a>

## tbb::detail::d1::concrete_filter::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 294 · function

```
void tbb::detail::d1::concrete_filter::finalize(void * input)
```

AST · строки 294–297

```
295 Объявляет — input_pointer temp_input = input_helper::cast_from_void_ptr(input);
296 Вызывает input_helper::destroy_token(temp_input)
```

<a id="sym-1833248"></a>

## tbb::detail::d1::concrete_filter::concrete_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 300 · function

```
tbb::detail::d1::concrete_filter::concrete_filter(unsigned int m,const Body & body)
```

AST · строки 300–300

```
300 Инициализирует — : base_filter(m), my_body(body)
300 Пустое тело функции.
```

<a id="sym-1833249"></a>

## tbb::detail::d1::concrete_filter::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 307 · function

```
void * tbb::detail::d1::concrete_filter::operator ()(void *)
```

AST · строки 307–312

```
308 Объявляет — flow_control control;
309 Вызывает my_body(control)
310 Объявляет — void* output = control.is_pipeline_stopped ? nullptr : (void*)(std::intptr_t)-1;
311 Возвращает output
```

<a id="sym-1833250"></a>

## tbb::detail::d1::concrete_filter::concrete_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 314 · function

```
tbb::detail::d1::concrete_filter::concrete_filter(unsigned int m,const Body & body)
```

AST · строки 314–314

```
314 Инициализирует — : base_filter(m), my_body(body)
314 Пустое тело функции.
```

<a id="sym-1833251"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 321 · function

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr()
```

AST · строки 321–321

```
321 Инициализирует — : my_node(nullptr)
321 Пустое тело функции.
```

<a id="sym-1833252"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 322 · prototype

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr(filter_node *)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833269)

<a id="sym-1833253"></a>

## tbb::detail::d1::filter_node_ptr::~filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 323 · prototype

```
tbb::detail::d1::filter_node_ptr::~filter_node_ptr()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833270)

<a id="sym-1833254"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 324 · prototype

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr(const filter_node_ptr &)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833271)

<a id="sym-1833255"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 325 · prototype

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr(filter_node_ptr &&)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833272)

<a id="sym-1833256"></a>

## tbb::detail::d1::filter_node_ptr::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 326 · prototype

```
void tbb::detail::d1::filter_node_ptr::operator =(filter_node *)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833273)

<a id="sym-1833257"></a>

## tbb::detail::d1::filter_node_ptr::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 327 · prototype

```
void tbb::detail::d1::filter_node_ptr::operator =(const filter_node_ptr &)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833274)

<a id="sym-1833258"></a>

## tbb::detail::d1::filter_node_ptr::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 328 · prototype

```
void tbb::detail::d1::filter_node_ptr::operator =(filter_node_ptr &&)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833275)

<a id="sym-1833259"></a>

## tbb::detail::d1::filter_node_ptr::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 329 · prototype

```
filter_node & tbb::detail::d1::filter_node_ptr::operator *() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833276)

<a id="sym-1833260"></a>

## tbb::detail::d1::filter_node_ptr::operator bool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 330 · prototype

```
tbb::detail::d1::filter_node_ptr::operator bool() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833277)

<a id="sym-1833261"></a>

## tbb::detail::d1::filter_node::filter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 342 · function

```
tbb::detail::d1::filter_node::filter_node()
```

AST · строки 342–346

```
342 Инициализирует — : ref_count(0), left(nullptr), right(nullptr)
343 Ветка препроцессора — #ifdef __TBB_TEST_FILTER_NODE_COUNT
344   Операция — ++(__TBB_TEST_FILTER_NODE_COUNT)
```

<a id="sym-1833262"></a>

## tbb::detail::d1::filter_node::filter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 348 · function

```
tbb::detail::d1::filter_node::filter_node(const filter_node_ptr & x,const filter_node_ptr & y)
```

AST · строки 348–351

```
348 Инициализирует — : filter_node()
349 Записывает в left значение x
350 Записывает в right значение y
```

<a id="sym-1833263"></a>

## tbb::detail::d1::filter_node::filter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 352 · prototype

```
tbb::detail::d1::filter_node::filter_node(const filter_node &)
```

Явное объявление · строки 352–352

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833264"></a>

## tbb::detail::d1::filter_node::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 353 · prototype

```
filter_node & tbb::detail::d1::filter_node::operator =(const filter_node &)
```

Явное объявление · строки 353–353

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833265"></a>

## tbb::detail::d1::filter_node::create_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 356 · function

```
base_filter * tbb::detail::d1::filter_node::create_filter() const
```

AST · строки 356–359

```
357 Вызывает __TBB_ASSERT(false, "method of non-leaf was called")
358 Возвращает nullptr
```

<a id="sym-1833266"></a>

## tbb::detail::d1::filter_node::add_ref

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 362 · function

```
void tbb::detail::d1::filter_node::add_ref()
```

Передаёт управление ref_count.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 362–362

```
362 Вызывает ref_count.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1833267"></a>

## tbb::detail::d1::filter_node::remove_ref

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 365 · function

```
void tbb::detail::d1::filter_node::remove_ref()
```

AST · строки 365–371

```
366 Вызывает __TBB_ASSERT(ref_count>0,"ref_count underflow")
367 Если ( ref_count.fetch_sub(1, std::memory_order_relaxed) == 1 )
368   Вызывает this->~filter_node()
369   Вызывает r1::deallocate_memory(this)
```

<a id="sym-1833268"></a>

## tbb::detail::d1::filter_node::~filter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 373 · function

```
tbb::detail::d1::filter_node::~filter_node()
```

AST · строки 373–377

```
374 Ветка препроцессора — #ifdef __TBB_TEST_FILTER_NODE_COUNT
375   Операция — --(__TBB_TEST_FILTER_NODE_COUNT)
```

<a id="sym-1833269"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 380 · function

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr(filter_node * nd)
```

AST · строки 380–384

```
380 Инициализирует — : my_node(nd)
381 Если (my_node)
382   Вызывает my_node->add_ref()
```

<a id="sym-1833270"></a>

## tbb::detail::d1::filter_node_ptr::~filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 386 · function

```
tbb::detail::d1::filter_node_ptr::~filter_node_ptr()
```

AST · строки 386–390

```
387 Если (my_node)
388   Вызывает my_node->remove_ref()
```

<a id="sym-1833271"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 392 · function

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr(const filter_node_ptr & rhs)
```

AST · строки 392–396

```
392 Инициализирует — : my_node(rhs.my_node)
393 Если (my_node)
394   Вызывает my_node->add_ref()
```

<a id="sym-1833272"></a>

## tbb::detail::d1::filter_node_ptr::filter_node_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 398 · function

```
tbb::detail::d1::filter_node_ptr::filter_node_ptr(filter_node_ptr && rhs)
```

AST · строки 398–400

```
398 Инициализирует — : my_node(rhs.my_node)
399 Записывает в rhs.my_node значение nullptr
```

<a id="sym-1833273"></a>

## tbb::detail::d1::filter_node_ptr::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 402 · function

```
void tbb::detail::d1::filter_node_ptr::operator =(filter_node * rhs)
```

AST · строки 402–413

```
405 Объявляет — filter_node* old = my_node;
406 Записывает в my_node значение rhs
407 Если (my_node)
408   Вызывает my_node->add_ref()
410 Если (old)
411   Вызывает old->remove_ref()
```

<a id="sym-1833274"></a>

## tbb::detail::d1::filter_node_ptr::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 415 · function

```
void tbb::detail::d1::filter_node_ptr::operator =(const filter_node_ptr & rhs)
```

AST · строки 415–417

```
416 Записывает в *this значение rhs.my_node
```

<a id="sym-1833275"></a>

## tbb::detail::d1::filter_node_ptr::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 419 · function

```
void tbb::detail::d1::filter_node_ptr::operator =(filter_node_ptr && rhs)
```

AST · строки 419–426

```
420 Объявляет — filter_node* old = my_node;
421 Записывает в my_node значение rhs.my_node
422 Записывает в rhs.my_node значение nullptr
423 Если (old)
424   Вызывает old->remove_ref()
```

<a id="sym-1833276"></a>

## tbb::detail::d1::filter_node_ptr::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 428 · function

```
filter_node & tbb::detail::d1::filter_node_ptr::operator *() const
```

Границы Ctags · строки 428–431

```
429 Вызывает __TBB_ASSERT(my_node,"nullptr node is used")
430 Возвращает *my_node
```

<a id="sym-1833277"></a>

## tbb::detail::d1::filter_node_ptr::operator bool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 433 · function

```
tbb::detail::d1::filter_node_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда my_node и правого операнда nullptr.

Границы Ctags · строки 433–435

```
434 Возвращает my_node != nullptr
```

<a id="sym-1833278"></a>

## tbb::detail::d1::filter_node_leaf::create_filter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 442 · function

```
base_filter * tbb::detail::d1::filter_node_leaf::create_filter() const
```

AST · строки 442–444

```
443 Возвращает new(r1::allocate_memory(sizeof(concrete_filter<InputType, OutputType, Body>))) concrete_filter<InputType, OutputType, Body>(my_mode,my_body)
```

<a id="sym-1833279"></a>

## tbb::detail::d1::filter_node_leaf::filter_node_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_pipeline_filters.h, строка 446 · function

```
tbb::detail::d1::filter_node_leaf::filter_node_leaf(unsigned int m,const Body & b)
```

AST · строки 446–446

```
446 Инициализирует — : my_mode(m), my_body(b)
446 Пустое тело функции.
```

<a id="sym-1833280"></a>

## tbb::detail::d0::proportional_split::proportional_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 45 · function

```
tbb::detail::d0::proportional_split::proportional_split(size_t _left=1,size_t _right=1)
```

AST · строки 45–45

```
45 Инициализирует — : my_left(_left), my_right(_right)
45 Пустое тело функции.
```

<a id="sym-1833281"></a>

## tbb::detail::d0::proportional_split::left

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 47 · function

```
size_t tbb::detail::d0::proportional_split::left() const
```

AST · строки 47–47

```
47 Возвращает my_left
```

<a id="sym-1833282"></a>

## tbb::detail::d0::proportional_split::right

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 48 · function

```
size_t tbb::detail::d0::proportional_split::right() const
```

AST · строки 48–48

```
48 Возвращает my_right
```

<a id="sym-1833283"></a>

## tbb::detail::d0::proportional_split::operator split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 51 · function

```
tbb::detail::d0::proportional_split::operator split() const
```

Возвращает результат split без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–51

```
51 Возвращает split()
```

<a id="sym-1833284"></a>

## tbb::detail::d0::range_split_object_provider::get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 60 · function

```
split tbb::detail::d0::range_split_object_provider::get(PartitionerSplitType &)
```

Возвращает результат split без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает split()
```

<a id="sym-1833285"></a>

## tbb::detail::d0::range_split_object_provider::get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 67 · function

```
PartitionerSplitType & tbb::detail::d0::range_split_object_provider::get(PartitionerSplitType & split_obj)
```

Границы Ctags · строки 67–67

```
67 Возвращает split_obj
```

<a id="sym-1833286"></a>

## tbb::detail::d0::get_range_split_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_range_common.h, строка 71 · function

```
decltype(range_split_object_provider<Range>::get (split_obj)) tbb::detail::d0::get_range_split_object(PartitionerSplitType & split_obj)
```

AST · строки 71–74

```
73 Возвращает range_split_object_provider<Range>::get(split_obj)
```

<a id="sym-1833287"></a>

## tbb::detail::d1::rtm_mutex::rtm_mutex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 53 · function

```
tbb::detail::d1::rtm_mutex::rtm_mutex()
```

Передаёт управление create_itt_sync с аргументами this, "tbb::speculative_spin_mutex", "". Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает create_itt_sync(this, "tbb::speculative_spin_mutex", "")
```

<a id="sym-1833288"></a>

## tbb::detail::d1::rtm_mutex::~rtm_mutex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 58 · prototype

```
tbb::detail::d1::rtm_mutex::~rtm_mutex()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833289"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 66 · function

```
tbb::detail::d1::rtm_mutex::scoped_lock::scoped_lock()
```

AST · строки 66–66

```
66 Инициализирует — : m_mutex(nullptr), m_transaction_state(rtm_state::rtm_none)
66 Пустое тело функции.
```

<a id="sym-1833290"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 69 · function

```
tbb::detail::d1::rtm_mutex::scoped_lock::scoped_lock(rtm_mutex & m)
```

AST · строки 69–71

```
69 Инициализирует — : m_mutex(nullptr), m_transaction_state(rtm_state::rtm_none)
70 Вызывает acquire(m)
```

<a id="sym-1833291"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 74 · function

```
tbb::detail::d1::rtm_mutex::scoped_lock::~scoped_lock()
```

AST · строки 74–78

```
75 Если (m_transaction_state != rtm_state::rtm_none)
76   Вызывает release()
```

<a id="sym-1833292"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 81 · prototype

```
tbb::detail::d1::rtm_mutex::scoped_lock::scoped_lock(const scoped_lock &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833293"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 82 · prototype

```
scoped_lock & tbb::detail::d1::rtm_mutex::scoped_lock::operator =(const scoped_lock &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833294"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 85 · prototype

```
void tbb::detail::d1::rtm_mutex::scoped_lock::acquire(rtm_mutex & m)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833300)

Комментарий исходника

```
! Acquire lock on given mutex.
```

<a id="sym-1833295"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 88 · prototype

```
bool tbb::detail::d1::rtm_mutex::scoped_lock::try_acquire(rtm_mutex & m)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833301)

Комментарий исходника

```
! Try acquire lock on given mutex.
```

<a id="sym-1833296"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 91 · prototype

```
void tbb::detail::d1::rtm_mutex::scoped_lock::release()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833302)

Комментарий исходника

```
! Release lock
```

<a id="sym-1833297"></a>

## tbb::detail::r1::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 111 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::acquire(d1::rtm_mutex &,d1::rtm_mutex::scoped_lock &,bool only_speculate=false)
```

Комментарий исходника

```
! Internal acquire lock.
only_speculate == true if we're doing a try_lock, else false.
```

<a id="sym-1833298"></a>

## tbb::detail::r1::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 113 · prototype

```
TBB_EXPORT bool __TBB_EXPORTED_FUNC tbb::detail::r1::try_acquire(d1::rtm_mutex &,d1::rtm_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal try_acquire lock.
```

<a id="sym-1833299"></a>

## tbb::detail::r1::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 115 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::release(d1::rtm_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal release lock.
```

<a id="sym-1833300"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 120 · function

```
void tbb::detail::d1::rtm_mutex::scoped_lock::acquire(rtm_mutex & m)
```

Границы Ctags · строки 120–123

```
121 Вызывает __TBB_ASSERT(!m_mutex, "lock is already acquired")
122 Вызывает r1::acquire(m, *this)
```

<a id="sym-1833301"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 126 · function

```
bool tbb::detail::d1::rtm_mutex::scoped_lock::try_acquire(rtm_mutex & m)
```

Границы Ctags · строки 126–129

```
127 Вызывает __TBB_ASSERT(!m_mutex, "lock is already acquired")
128 Возвращает r1::try_acquire(m, *this)
```

<a id="sym-1833302"></a>

## tbb::detail::d1::rtm_mutex::scoped_lock::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 132 · function

```
void tbb::detail::d1::rtm_mutex::scoped_lock::release()
```

Границы Ctags · строки 132–136

```
133 Вызывает __TBB_ASSERT(m_mutex, "lock is not acquired")
134 Вызывает __TBB_ASSERT(m_transaction_state != rtm_state::rtm_none, "lock is not acquired")
135 Возвращает r1::release(*this)
```

<a id="sym-1833303"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 143 · function

```
void tbb::detail::d1::set_name(rtm_mutex & obj,const char * name)
```

Передаёт управление itt_set_sync_name с аргументами &obj, name. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает itt_set_sync_name(&obj, name)
```

<a id="sym-1833304"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 147 · function

```
void tbb::detail::d1::set_name(rtm_mutex & obj,const wchar_t * name)
```

Передаёт управление itt_set_sync_name с аргументами &obj, name. Сам вызов записан как отдельная инструкция.

AST · строки 147–149

```
148 Вызывает itt_set_sync_name(&obj, name)
```

<a id="sym-1833305"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 152 · function

```
void tbb::detail::d1::set_name(rtm_mutex &,const char *)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1833306"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_mutex.h, строка 154 · function

```
void tbb::detail::d1::set_name(rtm_mutex &,const wchar_t *)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1833307"></a>

## tbb::detail::d1::rtm_rw_mutex::rtm_rw_mutex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 56 · function

```
tbb::detail::d1::rtm_rw_mutex::rtm_rw_mutex()
```

AST · строки 56–58

```
56 Инициализирует — : write_flag(false)
57 Вызывает create_itt_sync(this, "tbb::speculative_spin_rw_mutex", "")
```

<a id="sym-1833308"></a>

## tbb::detail::d1::rtm_rw_mutex::~rtm_rw_mutex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 61 · prototype

```
tbb::detail::d1::rtm_rw_mutex::~rtm_rw_mutex()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833309"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 69 · function

```
tbb::detail::d1::rtm_rw_mutex::scoped_lock::scoped_lock()
```

AST · строки 69–69

```
69 Инициализирует — : m_mutex(nullptr), m_transaction_state(rtm_type::rtm_not_in_mutex)
69 Пустое тело функции.
```

<a id="sym-1833310"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 72 · function

```
tbb::detail::d1::rtm_rw_mutex::scoped_lock::scoped_lock(rtm_rw_mutex & m,bool write=true)
```

AST · строки 72–74

```
72 Инициализирует — : m_mutex(nullptr), m_transaction_state(rtm_type::rtm_not_in_mutex)
73 Вызывает acquire(m, write)
```

<a id="sym-1833311"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 77 · function

```
tbb::detail::d1::rtm_rw_mutex::scoped_lock::~scoped_lock()
```

AST · строки 77–81

```
78 Если (m_transaction_state != rtm_type::rtm_not_in_mutex)
79   Вызывает release()
```

<a id="sym-1833312"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 84 · prototype

```
tbb::detail::d1::rtm_rw_mutex::scoped_lock::scoped_lock(const scoped_lock &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833313"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 85 · prototype

```
scoped_lock & tbb::detail::d1::rtm_rw_mutex::scoped_lock::operator =(const scoped_lock &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833314"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 88 · prototype

```
void tbb::detail::d1::rtm_rw_mutex::scoped_lock::acquire(rtm_rw_mutex & m,bool write=true)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833327)

Комментарий исходника

```
! Acquire lock on given mutex.
```

<a id="sym-1833315"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 91 · prototype

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::try_acquire(rtm_rw_mutex & m,bool write=true)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833328)

Комментарий исходника

```
! Try acquire lock on given mutex.
```

<a id="sym-1833316"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 94 · prototype

```
void tbb::detail::d1::rtm_rw_mutex::scoped_lock::release()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833329)

Комментарий исходника

```
! Release lock
```

<a id="sym-1833317"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::upgrade_to_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 98 · prototype

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::upgrade_to_writer()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833330)

Комментарий исходника

```
Returns whether the upgrade happened without releasing and re-acquiring the lock
```

<a id="sym-1833318"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::downgrade_to_reader

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 101 · prototype

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::downgrade_to_reader()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833331)

Комментарий исходника

```
! Downgrade writer to become a reader.
```

<a id="sym-1833319"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::is_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 103 · prototype

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::is_writer() const
```

[Разбор связанной реализации](symbols-1834.md#sym-1833332)

<a id="sym-1833320"></a>

## tbb::detail::r1::acquire_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 127 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::acquire_writer(d1::rtm_rw_mutex &,d1::rtm_rw_mutex::scoped_lock &,bool only_speculate=false)
```

Комментарий исходника

```
! Internal acquire write lock.
only_speculate == true if we're doing a try_lock, else false.
```

<a id="sym-1833321"></a>

## tbb::detail::r1::acquire_reader

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 130 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::acquire_reader(d1::rtm_rw_mutex &,d1::rtm_rw_mutex::scoped_lock &,bool only_speculate=false)
```

Комментарий исходника

```
! Internal acquire read lock.
only_speculate == true if we're doing a try_lock, else false.
```

<a id="sym-1833322"></a>

## tbb::detail::r1::upgrade

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 132 · prototype

```
TBB_EXPORT bool __TBB_EXPORTED_FUNC tbb::detail::r1::upgrade(d1::rtm_rw_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal upgrade reader to become a writer.
```

<a id="sym-1833323"></a>

## tbb::detail::r1::downgrade

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 134 · prototype

```
TBB_EXPORT bool __TBB_EXPORTED_FUNC tbb::detail::r1::downgrade(d1::rtm_rw_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal downgrade writer to become a reader.
```

<a id="sym-1833324"></a>

## tbb::detail::r1::try_acquire_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 136 · prototype

```
TBB_EXPORT bool __TBB_EXPORTED_FUNC tbb::detail::r1::try_acquire_writer(d1::rtm_rw_mutex &,d1::rtm_rw_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal try_acquire write lock.
```

<a id="sym-1833325"></a>

## tbb::detail::r1::try_acquire_reader

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 138 · prototype

```
TBB_EXPORT bool __TBB_EXPORTED_FUNC tbb::detail::r1::try_acquire_reader(d1::rtm_rw_mutex &,d1::rtm_rw_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal try_acquire read lock.
```

<a id="sym-1833326"></a>

## tbb::detail::r1::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 140 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::release(d1::rtm_rw_mutex::scoped_lock &)
```

Комментарий исходника

```
! Internal release lock.
```

<a id="sym-1833327"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 145 · function

```
void tbb::detail::d1::rtm_rw_mutex::scoped_lock::acquire(rtm_rw_mutex & m,bool write)
```

Границы Ctags · строки 145–152

```
146 Вызывает __TBB_ASSERT(!m_mutex, "lock is already acquired")
147 Если (write)
148   Вызывает r1::acquire_writer(m, *this)
149 Иначе
150   Вызывает r1::acquire_reader(m, *this)
```

<a id="sym-1833328"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 155 · function

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::try_acquire(rtm_rw_mutex & m,bool write)
```

Границы Ctags · строки 155–162

```
156 Вызывает __TBB_ASSERT(!m_mutex, "lock is already acquired")
157 Если (write)
158   Возвращает r1::try_acquire_writer(m, *this)
159 Иначе
160   Возвращает r1::try_acquire_reader(m, *this)
```

<a id="sym-1833329"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 165 · function

```
void tbb::detail::d1::rtm_rw_mutex::scoped_lock::release()
```

Границы Ctags · строки 165–169

```
166 Вызывает __TBB_ASSERT(m_mutex, "lock is not acquired")
167 Вызывает __TBB_ASSERT(m_transaction_state != rtm_type::rtm_not_in_mutex, "lock is not acquired")
168 Возвращает r1::release(*this)
```

<a id="sym-1833330"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::upgrade_to_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 173 · function

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::upgrade_to_writer()
```

Границы Ctags · строки 173–179

```
174 Вызывает __TBB_ASSERT(m_mutex, "lock is not acquired")
175 Если (m_transaction_state == rtm_type::rtm_transacting_writer || m_transaction_state == rtm_type::rtm_real_writer)
176   Возвращает true
178 Возвращает r1::upgrade(*this)
```

<a id="sym-1833331"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::downgrade_to_reader

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 182 · function

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::downgrade_to_reader()
```

Границы Ctags · строки 182–188

```
183 Вызывает __TBB_ASSERT(m_mutex, "lock is not acquired")
184 Если (m_transaction_state == rtm_type::rtm_transacting_reader || m_transaction_state == rtm_type::rtm_real_reader)
185   Возвращает true
187 Возвращает r1::downgrade(*this)
```

<a id="sym-1833332"></a>

## tbb::detail::d1::rtm_rw_mutex::scoped_lock::is_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 190 · function

```
bool tbb::detail::d1::rtm_rw_mutex::scoped_lock::is_writer() const
```

Границы Ctags · строки 190–193

```
191 Вызывает __TBB_ASSERT(m_mutex, "lock is not acquired")
192 Возвращает m_transaction_state == rtm_type::rtm_transacting_writer || m_transaction_state == rtm_type::rtm_real_writer
```

<a id="sym-1833333"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 196 · function

```
void tbb::detail::d1::set_name(rtm_rw_mutex & obj,const char * name)
```

Передаёт управление itt_set_sync_name с аргументами &obj, name. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает itt_set_sync_name(&obj, name)
```

<a id="sym-1833334"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 200 · function

```
void tbb::detail::d1::set_name(rtm_rw_mutex & obj,const wchar_t * name)
```

Передаёт управление itt_set_sync_name с аргументами &obj, name. Сам вызов записан как отдельная инструкция.

AST · строки 200–202

```
201 Вызывает itt_set_sync_name(&obj, name)
```

<a id="sym-1833335"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 205 · function

```
void tbb::detail::d1::set_name(rtm_rw_mutex &,const char *)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1833336"></a>

## tbb::detail::d1::set_name

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_rtm_rw_mutex.h, строка 207 · function

```
void tbb::detail::d1::set_name(rtm_rw_mutex &,const wchar_t *)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1833337"></a>

## tbb::detail::d1::unique_scoped_lock::unique_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 32 · function

```
tbb::detail::d1::unique_scoped_lock::unique_scoped_lock()
```

AST · строки 32–32

```
32 Инициализирует — : m_mutex(nullptr)
32 Пустое тело функции.
```

<a id="sym-1833338"></a>

## tbb::detail::d1::unique_scoped_lock::unique_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 35 · function

```
tbb::detail::d1::unique_scoped_lock::unique_scoped_lock(Mutex & m)
```

Передаёт управление acquire с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает acquire(m)
```

<a id="sym-1833339"></a>

## tbb::detail::d1::unique_scoped_lock::unique_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 40 · prototype

```
tbb::detail::d1::unique_scoped_lock::unique_scoped_lock(const unique_scoped_lock &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833340"></a>

## tbb::detail::d1::unique_scoped_lock::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 41 · prototype

```
unique_scoped_lock & tbb::detail::d1::unique_scoped_lock::operator =(const unique_scoped_lock &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833341"></a>

## tbb::detail::d1::unique_scoped_lock::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 44 · function

```
void tbb::detail::d1::unique_scoped_lock::acquire(Mutex & m)
```

AST · строки 44–48

```
45 Вызывает __TBB_ASSERT(m_mutex == nullptr, "The mutex is already acquired")
46 Записывает в m_mutex значение &m
47 Вызывает m.lock()
```

<a id="sym-1833342"></a>

## tbb::detail::d1::unique_scoped_lock::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 52 · function

```
bool tbb::detail::d1::unique_scoped_lock::try_acquire(Mutex & m)
```

AST · строки 52–59

```
53 Вызывает __TBB_ASSERT(m_mutex == nullptr, "The mutex is already acquired")
54 Объявляет — bool succeed = m.try_lock();
55 Если (succeed)
56   Записывает в m_mutex значение &m
58 Возвращает succeed
```

<a id="sym-1833343"></a>

## tbb::detail::d1::unique_scoped_lock::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 62 · function

```
void tbb::detail::d1::unique_scoped_lock::release()
```

AST · строки 62–66

```
63 Вызывает __TBB_ASSERT(m_mutex, "release on Mutex::unique_scoped_lock that is not holding a lock")
64 Вызывает m_mutex->unlock()
65 Записывает в m_mutex значение nullptr
```

<a id="sym-1833344"></a>

## tbb::detail::d1::unique_scoped_lock::~unique_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 69 · function

```
tbb::detail::d1::unique_scoped_lock::~unique_scoped_lock()
```

AST · строки 69–73

```
70 Если (m_mutex)
71   Вызывает release()
```

<a id="sym-1833345"></a>

## tbb::detail::d1::rw_scoped_lock::rw_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 82 · function

```
tbb::detail::d1::rw_scoped_lock::rw_scoped_lock()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1833346"></a>

## tbb::detail::d1::rw_scoped_lock::rw_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 85 · function

```
tbb::detail::d1::rw_scoped_lock::rw_scoped_lock(Mutex & m,bool write=true)
```

Передаёт управление acquire с аргументами m, write. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает acquire(m, write)
```

<a id="sym-1833347"></a>

## tbb::detail::d1::rw_scoped_lock::~rw_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 90 · function

```
tbb::detail::d1::rw_scoped_lock::~rw_scoped_lock()
```

AST · строки 90–94

```
91 Если (m_mutex)
92   Вызывает release()
```

<a id="sym-1833348"></a>

## tbb::detail::d1::rw_scoped_lock::rw_scoped_lock

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 97 · prototype

```
tbb::detail::d1::rw_scoped_lock::rw_scoped_lock(const rw_scoped_lock &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833349"></a>

## tbb::detail::d1::rw_scoped_lock::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 98 · prototype

```
rw_scoped_lock & tbb::detail::d1::rw_scoped_lock::operator =(const rw_scoped_lock &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833350"></a>

## tbb::detail::d1::rw_scoped_lock::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 101 · function

```
void tbb::detail::d1::rw_scoped_lock::acquire(Mutex & m,bool write=true)
```

AST · строки 101–110

```
102 Вызывает __TBB_ASSERT(m_mutex == nullptr, "The mutex is already acquired")
103 Записывает в m_is_writer значение write
104 Записывает в m_mutex значение &m
105 Если (write)
106   Вызывает m_mutex->lock()
107 Иначе
108   Вызывает m_mutex->lock_shared()
```

<a id="sym-1833351"></a>

## tbb::detail::d1::rw_scoped_lock::try_acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 113 · function

```
bool tbb::detail::d1::rw_scoped_lock::try_acquire(Mutex & m,bool write=true)
```

AST · строки 113–120

```
114 Объявляет — bool succeed = write ? m.try_lock() : m.try_lock_shared();
115 Если (succeed)
116   Записывает в m_mutex значение &m
117   Записывает в m_is_writer значение write
119 Возвращает succeed
```

<a id="sym-1833352"></a>

## tbb::detail::d1::rw_scoped_lock::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 123 · function

```
void tbb::detail::d1::rw_scoped_lock::release()
```

AST · строки 123–133

```
124 Вызывает __TBB_ASSERT(m_mutex != nullptr, "The mutex is not acquired")
125 Объявляет — Mutex* m = m_mutex;
126 Записывает в m_mutex значение nullptr
128 Если (m_is_writer)
129   Вызывает m->unlock()
130 Иначе
131   Вызывает m->unlock_shared()
```

<a id="sym-1833353"></a>

## tbb::detail::d1::rw_scoped_lock::upgrade_to_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 137 · function

```
bool tbb::detail::d1::rw_scoped_lock::upgrade_to_writer()
```

AST · строки 137–144

```
138 Вызывает __TBB_ASSERT(m_mutex != nullptr, "The mutex is not acquired")
139 Если (m_is_writer)
140   Возвращает true
142 Записывает в m_is_writer значение true
143 Возвращает m_mutex->upgrade()
```

<a id="sym-1833354"></a>

## tbb::detail::d1::rw_scoped_lock::downgrade_to_reader

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 147 · function

```
bool tbb::detail::d1::rw_scoped_lock::downgrade_to_reader()
```

AST · строки 147–154

```
148 Вызывает __TBB_ASSERT(m_mutex != nullptr, "The mutex is not acquired")
149 Если (m_is_writer)
150   Вызывает m_mutex->downgrade()
151   Записывает в m_is_writer значение false
153 Возвращает true
```

<a id="sym-1833355"></a>

## tbb::detail::d1::rw_scoped_lock::is_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_scoped_lock.h, строка 156 · function

```
bool tbb::detail::d1::rw_scoped_lock::is_writer() const
```

AST · строки 156–159

```
157 Вызывает __TBB_ASSERT(m_mutex != nullptr, "The mutex is not acquired")
158 Возвращает m_is_writer
```

<a id="sym-1833356"></a>

## tbb::detail::d1::segment_table::segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 62 · function

```
tbb::detail::d1::segment_table::segment_table(const allocator_type & alloc=allocator_type ())
```

AST · строки 62–68

```
63 Инициализирует — : my_segment_table_allocator(alloc), my_segment_table(nullptr) , my_first_block{}, my_size{}, my_segment_table_allocation_failed{}
66 Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
67 Вызывает zero_table(my_embedded_table, pointers_per_embedded_table)
```

<a id="sym-1833357"></a>

## tbb::detail::d1::segment_table::segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 70 · function

```
tbb::detail::d1::segment_table::segment_table(const segment_table & other)
```

AST · строки 70–82

```
71 Инициализирует — : my_segment_table_allocator(segment_table_allocator_traits:: select_on_container_copy_construction(other.my_segment_table_allocator)) , my_segment_table(nullptr), my_first_block{}, my_size{}, my_segment_table_allocation_failed{}
75 Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
76 Вызывает zero_table(my_embedded_table, pointers_per_embedded_table)
77 Вызывает try_call( [&] { internal_transfer(other, copy_segment_body_type{*this}); } ).on_exception( [&] { clear(); })
```

<a id="sym-1833358"></a>

## tbb::detail::d1::segment_table::segment_table::__anon0c28047e0102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 77 · function

```
tbb::detail::d1::segment_table::segment_table::__anon0c28047e0102
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — [&]
78 Вызывает internal_transfer(other, copy_segment_body_type{*this})
```

<a id="sym-1833359"></a>

## tbb::detail::d1::segment_table::segment_table::__anon0c28047e0202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 79 · function

```
tbb::detail::d1::segment_table::segment_table::__anon0c28047e0202
```

Лямбда AST · строки 79–81

```
79 Захват лямбды — [&]
80 Вызывает clear()
```

<a id="sym-1833360"></a>

## tbb::detail::d1::segment_table::segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 84 · function

```
tbb::detail::d1::segment_table::segment_table(const segment_table & other,const allocator_type & alloc)
```

AST · строки 84–95

```
85 Инициализирует — : my_segment_table_allocator(alloc), my_segment_table(nullptr) , my_first_block{}, my_size{}, my_segment_table_allocation_failed{}
88 Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
89 Вызывает zero_table(my_embedded_table, pointers_per_embedded_table)
90 Вызывает try_call( [&] { internal_transfer(other, copy_segment_body_type{*this}); } ).on_exception( [&] { clear(); })
```

<a id="sym-1833361"></a>

## tbb::detail::d1::segment_table::segment_table::__anon0c28047e0302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 90 · function

```
tbb::detail::d1::segment_table::segment_table::__anon0c28047e0302
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — [&]
91 Вызывает internal_transfer(other, copy_segment_body_type{*this})
```

<a id="sym-1833362"></a>

## tbb::detail::d1::segment_table::segment_table::__anon0c28047e0402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 92 · function

```
tbb::detail::d1::segment_table::segment_table::__anon0c28047e0402
```

Лямбда AST · строки 92–94

```
92 Захват лямбды — [&]
93 Вызывает clear()
```

<a id="sym-1833363"></a>

## tbb::detail::d1::segment_table::segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 97 · function

```
tbb::detail::d1::segment_table::segment_table(segment_table && other)
```

AST · строки 97–104

```
98 Инициализирует — : my_segment_table_allocator(std::move(other.my_segment_table_allocator)), my_segment_table(nullptr) , my_first_block{}, my_size{}, my_segment_table_allocation_failed{}
101 Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
102 Вызывает zero_table(my_embedded_table, pointers_per_embedded_table)
103 Вызывает internal_move(std::move(other))
```

<a id="sym-1833364"></a>

## tbb::detail::d1::segment_table::segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 106 · function

```
tbb::detail::d1::segment_table::segment_table(segment_table && other,const allocator_type & alloc)
```

AST · строки 106–114

```
107 Инициализирует — : my_segment_table_allocator(alloc), my_segment_table(nullptr), my_first_block{} , my_size{}, my_segment_table_allocation_failed{}
110 Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
111 Вызывает zero_table(my_embedded_table, pointers_per_embedded_table)
112 Операция — using is_equal_type = typename segment_table_allocator_traits::is_always_equal;
113 Вызывает internal_move_construct_with_allocator(std::move(other), alloc, is_equal_type())
```

<a id="sym-1833365"></a>

## tbb::detail::d1::segment_table::~segment_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 116 · function

```
tbb::detail::d1::segment_table::~segment_table()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает clear()
```

<a id="sym-1833366"></a>

## tbb::detail::d1::segment_table::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 120 · function

```
segment_table & tbb::detail::d1::segment_table::operator =(const segment_table & other)
```

Границы Ctags · строки 120–126

```
121 Если (this != &other)
122   Вызывает copy_assign_allocators(my_segment_table_allocator, other.my_segment_table_allocator)
123   Вызывает internal_transfer(other, copy_segment_body_type{*this})
125 Возвращает *this
```

<a id="sym-1833367"></a>

## tbb::detail::d1::segment_table::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 128 · function

```
segment_table & tbb::detail::d1::segment_table::operator =(segment_table && other)
```

Границы Ctags · строки 128–139

```
131 Операция — using pocma_type = typename segment_table_allocator_traits::propagate_on_container_move_assignment;
132 Операция — using is_equal_type = typename segment_table_allocator_traits::is_always_equal;
134 Если (this != &other)
135   Вызывает move_assign_allocators(my_segment_table_allocator, other.my_segment_table_allocator)
136   Вызывает internal_move_assign(std::move(other), tbb::detail::disjunction<is_equal_type, pocma_type>())
138 Возвращает *this
```

<a id="sym-1833368"></a>

## tbb::detail::d1::segment_table::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 141 · function

```
void tbb::detail::d1::segment_table::swap(segment_table & other)
```

AST · строки 141–151

```
144 Операция — using is_equal_type = typename segment_table_allocator_traits::is_always_equal;
145 Операция — using pocs_type = typename segment_table_allocator_traits::propagate_on_container_swap;
147 Если (this != &other)
148   Вызывает swap_allocators(my_segment_table_allocator, other.my_segment_table_allocator)
149   Вызывает internal_swap(other, tbb::detail::disjunction<is_equal_type, pocs_type>())
```

<a id="sym-1833369"></a>

## tbb::detail::d1::segment_table::get_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 153 · function

```
segment_type tbb::detail::d1::segment_table::get_segment(segment_index_type index) const
```

AST · строки 153–155

```
154 Возвращает get_table()[index] + segment_base(index)
```

<a id="sym-1833370"></a>

## tbb::detail::d1::segment_table::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 157 · function

```
value_type & tbb::detail::d1::segment_table::operator [](size_type index)
```

Границы Ctags · строки 157–159

```
158 Возвращает internal_subscript<true>(index)
```

<a id="sym-1833371"></a>

## tbb::detail::d1::segment_table::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 161 · function

```
const value_type & tbb::detail::d1::segment_table::operator [](size_type index) const
```

Границы Ctags · строки 161–163

```
162 Возвращает const_cast<segment_table*>(this)->internal_subscript<true>(index)
```

<a id="sym-1833372"></a>

## tbb::detail::d1::segment_table::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 165 · function

```
const segment_table_allocator_type & tbb::detail::d1::segment_table::get_allocator() const
```

Границы Ctags · строки 165–167

```
166 Возвращает my_segment_table_allocator
```

<a id="sym-1833373"></a>

## tbb::detail::d1::segment_table::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 169 · function

```
segment_table_allocator_type & tbb::detail::d1::segment_table::get_allocator()
```

Границы Ctags · строки 169–171

```
170 Возвращает my_segment_table_allocator
```

<a id="sym-1833374"></a>

## tbb::detail::d1::segment_table::enable_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 173 · function

```
void tbb::detail::d1::segment_table::enable_segment(segment_type & segment,segment_table_type table,segment_index_type seg_index,size_type index)
```

AST · строки 173–189

```
175 Объявляет — segment_type new_segment = self()->create_segment(table, seg_index, index);
176 Если (new_segment != nullptr)
179   Объявляет — segment_type disabled_segment = nullptr;
180   Если (!table[seg_index].compare_exchange_strong(disabled_segment, new_segment - segment_base(seg_index)))
183     Вызывает self()->deallocate_segment(new_segment, seg_index)
187 Записывает в segment значение table[seg_index].load(std::memory_order_acquire)
188 Вызывает __TBB_ASSERT(segment != nullptr, "If create_segment returned nullptr, the element should be stored in the table")
```

<a id="sym-1833375"></a>

## tbb::detail::d1::segment_table::delete_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 191 · function

```
void tbb::detail::d1::segment_table::delete_segment(segment_index_type seg_index)
```

AST · строки 191–201

```
192 Объявляет — segment_type segment_to_delete = self()->nullify_segment(get_table(), seg_index);
193 Если (segment_to_delete == segment_allocation_failure_tag)
194   Завершает вызов без значения
197 Обновляет segment_to_delete операцией += с segment_base(seg_index)
200 Вызывает self()->destroy_segment(segment_to_delete, seg_index)
```

<a id="sym-1833376"></a>

## tbb::detail::d1::segment_table::number_of_segments

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 203 · function

```
size_type tbb::detail::d1::segment_table::number_of_segments(segment_table_type table) const
```

AST · строки 203–207

```
206 Возвращает table == my_embedded_table ? pointers_per_embedded_table : pointers_per_long_table
```

<a id="sym-1833377"></a>

## tbb::detail::d1::segment_table::capacity

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 209 · function

```
size_type tbb::detail::d1::segment_table::capacity() const
```

AST · строки 209–219

```
210 Объявляет — segment_table_type table = get_table();
211 Объявляет — size_type num_segments = number_of_segments(table);
212 Цикл — for (size_type seg_index = 0; seg_index < num_segments; ++seg_index)
214   Если (table[seg_index].load(std::memory_order_relaxed) <= segment_allocation_failure_tag)
215     Возвращает segment_base(seg_index)
218 Возвращает segment_base(num_segments)
```

<a id="sym-1833378"></a>

## tbb::detail::d1::segment_table::find_last_allocated_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 221 · function

```
size_type tbb::detail::d1::segment_table::find_last_allocated_segment(segment_table_type table) const
```

AST · строки 221–231

```
222 Объявляет — size_type end = 0;
223 Объявляет — size_type num_segments = number_of_segments(table);
224 Цикл — for (size_type seg_index = 0; seg_index < num_segments; ++seg_index)
226   Если (table[seg_index].load(std::memory_order_relaxed) > segment_allocation_failure_tag)
227     Записывает в end значение seg_index + 1
230 Возвращает end
```

<a id="sym-1833379"></a>

## tbb::detail::d1::segment_table::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 233 · function

```
void tbb::detail::d1::segment_table::reserve(size_type n)
```

AST · строки 233–244

```
234 Если (n > allocator_traits_type::max_size(my_segment_table_allocator))
235   Вызывает throw_exception(exception_id::reservation_length_error)
238 Объявляет — size_type size = my_size.load(std::memory_order_relaxed);
239 Объявляет — segment_index_type start_seg_idx = size == 0 ? 0 : segment_index_of(size - 1) + 1;
240 Цикл — for (segment_index_type seg_idx = start_seg_idx; segment_base(seg_idx) < n; ++seg_idx)
241   Объявляет — size_type first_index = segment_base(seg_idx);
242   Вызывает internal_subscript<true>(first_index)
```

<a id="sym-1833380"></a>

## tbb::detail::d1::segment_table::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 246 · function

```
void tbb::detail::d1::segment_table::clear()
```

AST · строки 246–251

```
247 Вызывает clear_segments()
248 Вызывает clear_table()
249 Вызывает my_size.store(0, std::memory_order_relaxed)
250 Вызывает my_first_block.store(0, std::memory_order_relaxed)
```

<a id="sym-1833381"></a>

## tbb::detail::d1::segment_table::clear_segments

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 253 · function

```
void tbb::detail::d1::segment_table::clear_segments()
```

AST · строки 253–261

```
254 Объявляет — segment_table_type current_segment_table = get_table();
255 Цикл — for (size_type i = number_of_segments(current_segment_table); i != 0; --i)
256   Если (current_segment_table[i - 1].load(std::memory_order_relaxed) != nullptr)
258     Вызывает delete_segment(i - 1)
```

<a id="sym-1833382"></a>

## tbb::detail::d1::segment_table::destroy_and_deallocate_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 263 · function

```
void tbb::detail::d1::segment_table::destroy_and_deallocate_table(segment_table_type table,size_type num_segments)
```

AST · строки 263–269

```
264 Объявляет — auto& alloc = get_allocator();
265 Цикл — for (size_type seg_idx = 0; seg_idx < num_segments; ++seg_idx)
266   Вызывает segment_table_allocator_traits::destroy(alloc, &table[seg_idx])
268 Вызывает segment_table_allocator_traits::deallocate(alloc, table, num_segments)
```

<a id="sym-1833383"></a>

## tbb::detail::d1::segment_table::clear_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 271 · function

```
void tbb::detail::d1::segment_table::clear_table()
```

AST · строки 271–279

```
272 Объявляет — segment_table_type current_segment_table = get_table();
273 Если (current_segment_table != my_embedded_table)
275   Вызывает destroy_and_deallocate_table(current_segment_table, pointers_per_long_table)
276   Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
277   Вызывает zero_table(my_embedded_table, pointers_per_embedded_table)
```

<a id="sym-1833384"></a>

## tbb::detail::d1::segment_table::extend_table_if_necessary

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 281 · function

```
void tbb::detail::d1::segment_table::extend_table_if_necessary(segment_table_type & table,size_type start_index,size_type end_index)
```

AST · строки 281–321

```
284 Если (table == my_embedded_table && end_index > embedded_table_size)
285   Если (start_index <= embedded_table_size)
290     Вызывает try_call([&] { segment_table_type new_table = self()->allocate_long_table(my_embedded_table, start_index); // It is possible that the table was extended by the thread that allocated first // block. In this case, the below CAS fails and re-reads the new table pointer. if (my_segment_table.compare_exchange_strong( table, new_table, /*memory order in case of a success*/std::memory_order_release, /*memory order in case of a failure*/std::memory_order_acquire)) { // CAS was successful, update the local table pointer with now actual table = new_table; } else if (new_table) { // Other thread was the first to replace the segment table. Current thread's // table is not needed anymore, so destroying it. destroy_and_deallocate_table(new_table, pointers_per_long_table); } }).on_exception([&] { my_segment_table_allocation_failed.store(true, std::memory_order_relaxed); })
310   Иначе
311     Объявляет — atomic_backoff backoff;
312     Тело цикла — do
313       Если (my_segment_table_allocation_failed.load(std::memory_order_relaxed))
314         Вызывает throw_exception(exception_id::bad_alloc)
316       Вызывает backoff.pause()
317       Записывает в table значение my_segment_table.load(std::memory_order_acquire)
312     Условие продолжения — (table == my_embedded_table)
```

<a id="sym-1833385"></a>

## tbb::detail::d1::segment_table::extend_table_if_necessary::__anon0c28047e0502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 290 · function

```
tbb::detail::d1::segment_table::extend_table_if_necessary::__anon0c28047e0502
```

Лямбда AST · строки 290–307

```
290 Захват лямбды — [&]
291 Объявляет — segment_table_type new_table = self()->allocate_long_table(my_embedded_table, start_index);
295 Если (my_segment_table.compare_exchange_strong( table, new_table, /*memory order in case of a success*/std::memory_order_release, /*memory order in case of a failure*/std::memory_order_acquire))
301   Записывает в table значение new_table
302 Иначе
302   Если (new_table)
305     Вызывает destroy_and_deallocate_table(new_table, pointers_per_long_table)
```

<a id="sym-1833386"></a>

## tbb::detail::d1::segment_table::extend_table_if_necessary::__anon0c28047e0602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 307 · function

```
tbb::detail::d1::segment_table::extend_table_if_necessary::__anon0c28047e0602
```

Лямбда AST · строки 307–309

```
307 Захват лямбды — [&]
308 Вызывает my_segment_table_allocation_failed.store(true, std::memory_order_relaxed)
```

<a id="sym-1833387"></a>

## tbb::detail::d1::segment_table::segment_index_of

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 324 · function

```
segment_index_type tbb::detail::d1::segment_table::segment_index_of(size_type index)
```

AST · строки 324–326

```
325 Возвращает size_type(tbb::detail::log2(uintptr_t(index|1)))
```

<a id="sym-1833388"></a>

## tbb::detail::d1::segment_table::segment_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 329 · function

```
size_type tbb::detail::d1::segment_table::segment_base(size_type index)
```

AST · строки 329–331

```
330 Возвращает size_type(1) << index & ~size_type(1)
```

<a id="sym-1833389"></a>

## tbb::detail::d1::segment_table::segment_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 334 · function

```
size_type tbb::detail::d1::segment_table::segment_size(size_type index)
```

AST · строки 334–336

```
335 Возвращает index == 0 ? 2 : size_type(1) << index
```

<a id="sym-1833390"></a>

## tbb::detail::d1::segment_table::self

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 340 · function

```
derived_type * tbb::detail::d1::segment_table::self()
```

AST · строки 340–342

```
341 Возвращает static_cast<derived_type*>(this)
```

<a id="sym-1833391"></a>

## tbb::detail::d1::segment_table::copy_segment_body_type::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 345 · function

```
void tbb::detail::d1::segment_table::copy_segment_body_type::operator ()(segment_index_type index,segment_type from,segment_type to) const
```

AST · строки 345–347

```
346 Вызывает my_instance.self()->copy_segment(index, from, to)
```

<a id="sym-1833392"></a>

## tbb::detail::d1::segment_table::move_segment_body_type::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 352 · function

```
void tbb::detail::d1::segment_table::move_segment_body_type::operator ()(segment_index_type index,segment_type from,segment_type to) const
```

AST · строки 352–354

```
353 Вызывает my_instance.self()->move_segment(index, from, to)
```

<a id="sym-1833393"></a>

## tbb::detail::d1::segment_table::internal_transfer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 360 · function

```
void tbb::detail::d1::segment_table::internal_transfer(const segment_table & other,TransferBody transfer_segment)
```

AST · строки 360–386

```
361 Вызывает static_cast<derived_type*>(this)->destroy_elements()
363 Вызывает assign_first_block_if_necessary(other.my_first_block.load(std::memory_order_relaxed))
364 Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
366 Объявляет — segment_table_type other_table = other.get_table();
367 Объявляет — size_type end_segment_size = segment_size(other.find_last_allocated_segment(other_table));
370 Объявляет — size_type other_size = end_segment_size < other.my_size.load(std::memory_order_relaxed) ? other.my_size.load(std::memory_order_relaxed) : end_segment_size;
372 Записывает в other_size значение my_segment_table_allocation_failed ? embedded_table_size : other_size
374 Цикл — for (segment_index_type i = 0; segment_base(i) < other_size; ++i)
376   Если (other_table[i].load(std::memory_order_relaxed) == segment_allocation_failure_tag)
378     Записывает в my_size значение segment_base(i)
379     Выходит из ближайшего цикла или switch — break;
380   Иначе
380     Если (other_table[i].load(std::memory_order_relaxed) != nullptr)
381       Вызывает internal_subscript<true>(segment_base(i))
382       Вызывает transfer_segment(i, other.get_table()[i].load(std::memory_order_relaxed) + segment_base(i), get_table()[i].load(std::memory_order_relaxed) + segment_base(i))
```

<a id="sym-1833394"></a>

## tbb::detail::d1::segment_table::internal_move

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 390 · function

```
void tbb::detail::d1::segment_table::internal_move(segment_table && other)
```

AST · строки 390–409

```
392 Вызывает clear()
393 Вызывает my_first_block.store(other.my_first_block.load(std::memory_order_relaxed), std::memory_order_relaxed)
394 Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
396 Если (other.get_table() == other.my_embedded_table)
397   Цикл — for ( size_type i = 0; i != pointers_per_embedded_table; ++i )
398     Объявляет — segment_type other_segment = other.my_embedded_table[i].load(std::memory_order_relaxed);
399     Вызывает my_embedded_table[i].store(other_segment, std::memory_order_relaxed)
400     Вызывает other.my_embedded_table[i].store(nullptr, std::memory_order_relaxed)
402   Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
403 Иначе
404   Вызывает my_segment_table.store(other.my_segment_table, std::memory_order_relaxed)
405   Вызывает other.my_segment_table.store(other.my_embedded_table, std::memory_order_relaxed)
406   Вызывает zero_table(other.my_embedded_table, pointers_per_embedded_table)
408 Вызывает other.my_size.store(0, std::memory_order_relaxed)
```

<a id="sym-1833395"></a>

## tbb::detail::d1::segment_table::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 413 · function

```
void tbb::detail::d1::segment_table::internal_move_construct_with_allocator(segment_table && other,const allocator_type &,std::true_type)
```

AST · строки 413–416

```
415 Вызывает internal_move(std::move(other))
```

<a id="sym-1833396"></a>

## tbb::detail::d1::segment_table::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 420 · function

```
void tbb::detail::d1::segment_table::internal_move_construct_with_allocator(segment_table && other,const allocator_type & alloc,std::false_type)
```

AST · строки 420–433

```
422 Если (other.my_segment_table_allocator == alloc)
424   Вызывает internal_move(std::move(other))
425 Иначе
427   Вызывает try_call( [&] { internal_transfer(other, move_segment_body_type{*this}); } ).on_exception( [&] { clear(); })
```

<a id="sym-1833397"></a>

## tbb::detail::d1::segment_table::internal_move_construct_with_allocator::__anon0c28047e0702

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 427 · function

```
tbb::detail::d1::segment_table::internal_move_construct_with_allocator::__anon0c28047e0702
```

Лямбда AST · строки 427–429

```
427 Захват лямбды — [&]
428 Вызывает internal_transfer(other, move_segment_body_type{*this})
```

<a id="sym-1833398"></a>

## tbb::detail::d1::segment_table::internal_move_construct_with_allocator::__anon0c28047e0802

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 429 · function

```
tbb::detail::d1::segment_table::internal_move_construct_with_allocator::__anon0c28047e0802
```

Лямбда AST · строки 429–431

```
429 Захват лямбды — [&]
430 Вызывает clear()
```

<a id="sym-1833399"></a>

## tbb::detail::d1::segment_table::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 437 · function

```
void tbb::detail::d1::segment_table::internal_move_assign(segment_table && other,std::true_type)
```

AST · строки 437–439

```
438 Вызывает internal_move(std::move(other))
```

<a id="sym-1833400"></a>

## tbb::detail::d1::segment_table::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 443 · function

```
void tbb::detail::d1::segment_table::internal_move_assign(segment_table && other,std::false_type)
```

AST · строки 443–451

```
444 Если (my_segment_table_allocator == other.my_segment_table_allocator)
446   Вызывает internal_move(std::move(other))
447 Иначе
449   Вызывает internal_transfer(other, move_segment_body_type{*this})
```

<a id="sym-1833401"></a>

## tbb::detail::d1::segment_table::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 455 · function

```
void tbb::detail::d1::segment_table::internal_swap(segment_table & other,std::true_type)
```

Передаёт управление internal_swap_fields с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 455–457

```
456 Вызывает internal_swap_fields(other)
```

<a id="sym-1833402"></a>

## tbb::detail::d1::segment_table::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 463 · function

```
void tbb::detail::d1::segment_table::internal_swap(segment_table & other,std::false_type)
```

AST · строки 463–467

```
464 Вызывает __TBB_ASSERT(my_segment_table_allocator == other.my_segment_table_allocator, "Swapping with unequal allocators is not allowed")
466 Вызывает internal_swap_fields(other)
```

<a id="sym-1833403"></a>

## tbb::detail::d1::segment_table::internal_swap_fields

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 469 · function

```
void tbb::detail::d1::segment_table::internal_swap_fields(segment_table & other)
```

AST · строки 469–510

```
471 Если (get_table() == my_embedded_table || other.get_table() == other.my_embedded_table)
474   Цикл — for (size_type i = 0; i != pointers_per_embedded_table; ++i)
475     Объявляет — segment_type current_segment = my_embedded_table[i].load(std::memory_order_relaxed);
476     Объявляет — segment_type other_segment = other.my_embedded_table[i].load(std::memory_order_relaxed);
478     Вызывает my_embedded_table[i].store(other_segment, std::memory_order_relaxed)
479     Вызывает other.my_embedded_table[i].store(current_segment, std::memory_order_relaxed)
483 Объявляет — segment_table_type current_segment_table = get_table();
484 Объявляет — segment_table_type other_segment_table = other.get_table();
488 Если (current_segment_table == my_embedded_table)
489   Вызывает other.my_segment_table.store(other.my_embedded_table, std::memory_order_relaxed)
490 Иначе
492   Вызывает other.my_segment_table.store(current_segment_table, std::memory_order_relaxed)
497 Если (other_segment_table == other.my_embedded_table)
498   Вызывает my_segment_table.store(my_embedded_table, std::memory_order_relaxed)
499 Иначе
501   Вызывает my_segment_table.store(other_segment_table, std::memory_order_relaxed)
503 Объявляет — auto first_block = other.my_first_block.load(std::memory_order_relaxed);
504 Вызывает other.my_first_block.store(my_first_block.load(std::memory_order_relaxed), std::memory_order_relaxed)
505 Вызывает my_first_block.store(first_block, std::memory_order_relaxed)
507 Объявляет — auto size = other.my_size.load(std::memory_order_relaxed);
508 Вызывает other.my_size.store(my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
509 Вызывает my_size.store(size, std::memory_order_relaxed)
```

<a id="sym-1833404"></a>

## tbb::detail::d1::segment_table::internal_subscript

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 518 · function

```
value_type & tbb::detail::d1::segment_table::internal_subscript(size_type index)
```

Границы Ctags · строки 518–543

```
519 Объявляет — segment_index_type seg_index = segment_index_of(index);
520 Объявляет — segment_table_type table = my_segment_table.load(std::memory_order_acquire);
521 Объявляет — segment_type segment = nullptr;
523 Если (allow_out_of_range_access)
524   Если (derived_type::allow_table_extending)
525     Вызывает extend_table_if_necessary(table, index, index + 1)
528   Записывает в segment значение table[seg_index].load(std::memory_order_acquire)
530   Если (segment == nullptr)
531     Вызывает enable_segment(segment, table, seg_index, index)
534   Если (segment == segment_allocation_failure_tag)
535     Вызывает throw_exception(exception_id::bad_alloc)
537 Иначе
538   Записывает в segment значение table[seg_index].load(std::memory_order_acquire)
540 Вызывает __TBB_ASSERT(segment != nullptr, nullptr)
542 Возвращает segment[index]
```

<a id="sym-1833405"></a>

## tbb::detail::d1::segment_table::assign_first_block_if_necessary

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 545 · function

```
void tbb::detail::d1::segment_table::assign_first_block_if_necessary(segment_index_type index)
```

AST · строки 545–550

```
546 Объявляет — size_type zero = 0;
547 Если (this->my_first_block.load(std::memory_order_relaxed) == zero)
548   Вызывает this->my_first_block.compare_exchange_strong(zero, index)
```

<a id="sym-1833406"></a>

## tbb::detail::d1::segment_table::zero_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 552 · function

```
void tbb::detail::d1::segment_table::zero_table(segment_table_type table,size_type count)
```

AST · строки 552–556

```
553 Цикл — for (size_type i = 0; i != count; ++i)
554   Вызывает table[i].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1833407"></a>

## tbb::detail::d1::segment_table::get_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_segment_table.h, строка 558 · function

```
segment_table_type tbb::detail::d1::segment_table::get_table() const
```

Возвращает результат my_segment_table.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–560

```
559 Возвращает my_segment_table.load(std::memory_order_acquire)
```

<a id="sym-1833408"></a>

## tbb::detail::d1::small_object_pool::small_object_pool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 34 · prototype

```
tbb::detail::d1::small_object_pool::small_object_pool()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833409"></a>

## tbb::detail::r1::allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 40 · prototype

```
TBB_EXPORT void * __TBB_EXPORTED_FUNC tbb::detail::r1::allocate(d1::small_object_pool * & pool,std::size_t number_of_bytes,const d1::execution_data & ed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833410"></a>

## tbb::detail::r1::allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 42 · prototype

```
TBB_EXPORT void * __TBB_EXPORTED_FUNC tbb::detail::r1::allocate(d1::small_object_pool * & pool,std::size_t number_of_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833411"></a>

## tbb::detail::r1::deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 43 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::deallocate(d1::small_object_pool & pool,void * ptr,std::size_t number_of_bytes,const d1::execution_data & ed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833412"></a>

## tbb::detail::r1::deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 45 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::deallocate(d1::small_object_pool & pool,void * ptr,std::size_t number_of_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833413"></a>

## tbb::detail::d1::small_object_allocator::new_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 52 · function

```
Type * tbb::detail::d1::small_object_allocator::new_object(execution_data & ed,Args &&...args)
```

AST · строки 52–57

```
53 Объявляет — void* allocated_object = r1::allocate(m_pool, sizeof(Type), ed);
55 Объявляет — auto constructed_object = new(allocated_object) Type(std::forward<Args>(args)...);
56 Возвращает constructed_object
```

<a id="sym-1833414"></a>

## tbb::detail::d1::small_object_allocator::new_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 60 · function

```
Type * tbb::detail::d1::small_object_allocator::new_object(Args &&...args)
```

AST · строки 60–65

```
61 Объявляет — void* allocated_object = r1::allocate(m_pool, sizeof(Type));
63 Объявляет — auto constructed_object = new(allocated_object) Type(std::forward<Args>(args)...);
64 Возвращает constructed_object
```

<a id="sym-1833415"></a>

## tbb::detail::d1::small_object_allocator::delete_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 68 · function

```
void tbb::detail::d1::small_object_allocator::delete_object(Type * object,const execution_data & ed)
```

AST · строки 68–74

```
71 Объявляет — small_object_allocator alloc = *this;
72 Вызывает object->~Type()
73 Вызывает alloc.deallocate(object, ed)
```

<a id="sym-1833416"></a>

## tbb::detail::d1::small_object_allocator::delete_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 77 · function

```
void tbb::detail::d1::small_object_allocator::delete_object(Type * object)
```

AST · строки 77–83

```
80 Объявляет — small_object_allocator alloc = *this;
81 Вызывает object->~Type()
82 Вызывает alloc.deallocate(object)
```

<a id="sym-1833417"></a>

## tbb::detail::d1::small_object_allocator::deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 86 · function

```
void tbb::detail::d1::small_object_allocator::deallocate(Type * ptr,const execution_data & ed)
```

AST · строки 86–91

```
87 Вызывает call_itt_task_notify(destroy, ptr)
89 Вызывает __TBB_ASSERT(m_pool != nullptr, "Pool must be valid for deallocate call")
90 Вызывает r1::deallocate(*m_pool, ptr, sizeof(Type), ed)
```

<a id="sym-1833418"></a>

## tbb::detail::d1::small_object_allocator::deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_small_object_pool.h, строка 94 · function

```
void tbb::detail::d1::small_object_allocator::deallocate(Type * ptr)
```

AST · строки 94–99

```
95 Вызывает call_itt_task_notify(destroy, ptr)
97 Вызывает __TBB_ASSERT(m_pool != nullptr, "Pool must be valid for deallocate call")
98 Вызывает r1::deallocate(*m_pool, ptr, sizeof(Type))
```

<a id="sym-1833419"></a>

## tbb::detail::r1::spawn

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 58 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::spawn(d1::task & t,d1::task_group_context & ctx)
```

Комментарий исходника

```
! Task spawn/wait entry points
```

<a id="sym-1833420"></a>

## tbb::detail::r1::spawn

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 59 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::spawn(d1::task & t,d1::task_group_context & ctx,d1::slot_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833421"></a>

## tbb::detail::r1::execute_and_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 60 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::execute_and_wait(d1::task & t,d1::task_group_context & t_ctx,d1::wait_context &,d1::task_group_context & w_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833422"></a>

## tbb::detail::r1::wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 61 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::wait(d1::wait_context &,d1::task_group_context & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833423"></a>

## tbb::detail::r1::execution_slot

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 62 · prototype

```
TBB_EXPORT d1::slot_id __TBB_EXPORTED_FUNC tbb::detail::r1::execution_slot(const d1::execution_data *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833424"></a>

## tbb::detail::r1::execution_slot

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 63 · prototype

```
TBB_EXPORT d1::slot_id __TBB_EXPORTED_FUNC tbb::detail::r1::execution_slot(const d1::task_arena_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833425"></a>

## tbb::detail::r1::current_context

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 64 · prototype

```
TBB_EXPORT d1::task_group_context * __TBB_EXPORTED_FUNC tbb::detail::r1::current_context()
```

Реализация для этой записи пока не установлена.

<a id="sym-1833426"></a>

## tbb::detail::r1::get_thread_reference_vertex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 65 · prototype

```
TBB_EXPORT d1::wait_tree_vertex_interface * tbb::detail::r1::get_thread_reference_vertex(d1::wait_tree_vertex_interface * wc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833427"></a>

## tbb::detail::r1::current_task_ptr

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 66 · prototype

```
TBB_EXPORT d1::task * __TBB_EXPORTED_FUNC tbb::detail::r1::current_task_ptr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1833428"></a>

## tbb::detail::r1::suspend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 72 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::suspend(suspend_callback_type suspend_callback,void * user_callback)
```

Комментарий исходника

```
! The resumable tasks entry points
```

<a id="sym-1833429"></a>

## tbb::detail::r1::resume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 73 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::resume(suspend_point_type * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833430"></a>

## tbb::detail::r1::current_suspend_point

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 74 · prototype

```
TBB_EXPORT suspend_point_type * __TBB_EXPORTED_FUNC tbb::detail::r1::current_suspend_point()
```

Реализация для этой записи пока не установлена.

<a id="sym-1833431"></a>

## tbb::detail::r1::notify_waiters

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 75 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::notify_waiters(std::uintptr_t wait_ctx_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833432"></a>

## tbb::detail::d1::suspend_callback

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 91 · function

```
void tbb::detail::d1::suspend_callback(void * user_callback,suspend_point sp)
```

AST · строки 91–96

```
94 Объявляет — F user_callback_copy = *static_cast<F*>(user_callback);
95 Вызывает user_callback_copy(sp)
```

<a id="sym-1833433"></a>

## tbb::detail::d1::suspend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 99 · function

```
void tbb::detail::d1::suspend(F f)
```

Передаёт управление r1::suspend с аргументами &suspend_callback<F>, &f. Сам вызов записан как отдельная инструкция.

AST · строки 99–101

```
100 Вызывает r1::suspend(&suspend_callback<F>, &f)
```

<a id="sym-1833434"></a>

## tbb::detail::d1::resume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 103 · function

```
void tbb::detail::d1::resume(suspend_point tag)
```

Передаёт управление r1::resume с аргументами tag. Сам вызов записан как отдельная инструкция.

AST · строки 103–105

```
104 Вызывает r1::resume(tag)
```

<a id="sym-1833435"></a>

## tbb::detail::d1::wait_context::add_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 115 · function

```
void tbb::detail::d1::wait_context::add_reference(std::int64_t delta)
```

AST · строки 115–127

```
116 Вызывает call_itt_task_notify(releasing, this)
117 Объявляет — std::uint64_t r = m_ref_count.fetch_add(static_cast<std::uint64_t>(delta)) + static_cast<std::uint64_t>(delta);
119 Вызывает __TBB_ASSERT_EX((r & overflow_mask) == 0, "Overflow is detected")
121 Если (!r)
124   Объявляет — std::uintptr_t wait_ctx_addr = std::uintptr_t(this);
125   Вызывает r1::notify_waiters(wait_ctx_addr)
```

<a id="sym-1833436"></a>

## tbb::detail::d1::wait_context::continue_execution

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 129 · function

```
bool tbb::detail::d1::wait_context::continue_execution() const
```

AST · строки 129–133

```
130 Объявляет — std::uint64_t r = m_ref_count.load(std::memory_order_acquire);
131 Вызывает __TBB_ASSERT_EX((r & overflow_mask) == 0, "Overflow is detected")
132 Возвращает r > 0
```

<a id="sym-1833437"></a>

## tbb::detail::d1::wait_context::wait_context

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 144 · function

```
tbb::detail::d1::wait_context::wait_context(std::uint32_t ref_count)
```

AST · строки 144–144

```
144 Инициализирует — : m_ref_count{ref_count}
144 Вызывает suppress_unused_warning(m_version_and_traits)
```

<a id="sym-1833438"></a>

## tbb::detail::d1::wait_context::wait_context

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 145 · prototype

```
tbb::detail::d1::wait_context::wait_context(const wait_context &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833439"></a>

## tbb::detail::d1::wait_context::~wait_context

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 147 · function

```
tbb::detail::d1::wait_context::~wait_context()
```

AST · строки 147–149

```
148 Вызывает __TBB_ASSERT(!continue_execution(), nullptr)
```

<a id="sym-1833440"></a>

## tbb::detail::d1::wait_context::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 151 · function

```
void tbb::detail::d1::wait_context::reserve(std::uint32_t delta=1)
```

Передаёт управление add_reference с аргументами delta. Сам вызов записан как отдельная инструкция.

AST · строки 151–153

```
152 Вызывает add_reference(delta)
```

<a id="sym-1833441"></a>

## tbb::detail::d1::wait_context::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 155 · function

```
void tbb::detail::d1::wait_context::release(std::uint32_t delta=1)
```

AST · строки 155–157

```
156 Вызывает add_reference(-std::int64_t(delta))
```

<a id="sym-1833442"></a>

## tbb::detail::d1::wait_tree_vertex_interface::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 162 · prototype

```
void tbb::detail::d1::wait_tree_vertex_interface::reserve(std::uint32_t delta=1)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833443"></a>

## tbb::detail::d1::wait_tree_vertex_interface::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 163 · prototype

```
void tbb::detail::d1::wait_tree_vertex_interface::release(std::uint32_t delta=1)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833444"></a>

## tbb::detail::d1::wait_tree_vertex_interface::~wait_tree_vertex_interface

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 166 · prototype

```
tbb::detail::d1::wait_tree_vertex_interface::~wait_tree_vertex_interface()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833445"></a>

## tbb::detail::d1::wait_context_vertex::wait_context_vertex

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 171 · function

```
tbb::detail::d1::wait_context_vertex::wait_context_vertex(std::uint32_t ref=0)
```

AST · строки 171–171

```
171 Инициализирует — : m_wait(ref)
171 Пустое тело функции.
```

<a id="sym-1833446"></a>

## tbb::detail::d1::wait_context_vertex::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 173 · function

```
void tbb::detail::d1::wait_context_vertex::reserve(std::uint32_t delta=1)
```

Передаёт управление m_wait.reserve с аргументами delta. Сам вызов записан как отдельная инструкция.

AST · строки 173–175

```
174 Вызывает m_wait.reserve(delta)
```

<a id="sym-1833447"></a>

## tbb::detail::d1::wait_context_vertex::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 177 · function

```
void tbb::detail::d1::wait_context_vertex::release(std::uint32_t delta=1)
```

Передаёт управление m_wait.release с аргументами delta. Сам вызов записан как отдельная инструкция.

AST · строки 177–179

```
178 Вызывает m_wait.release(delta)
```

<a id="sym-1833448"></a>

## tbb::detail::d1::wait_context_vertex::get_context

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 181 · function

```
wait_context & tbb::detail::d1::wait_context_vertex::get_context()
```

Границы Ctags · строки 181–183

```
182 Возвращает m_wait
```

<a id="sym-1833449"></a>

## tbb::detail::d1::wait_context_vertex::continue_execution

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 188 · function

```
bool tbb::detail::d1::wait_context_vertex::continue_execution() const
```

Возвращает результат m_wait.continue_execution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает m_wait.continue_execution()
```

<a id="sym-1833450"></a>

## tbb::detail::d1::context

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 201 · function

```
task_group_context * tbb::detail::d1::context(const execution_data & ed)
```

AST · строки 201–203

```
202 Возвращает ed.context
```

<a id="sym-1833451"></a>

## tbb::detail::d1::original_slot

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 205 · function

```
slot_id tbb::detail::d1::original_slot(const execution_data & ed)
```

AST · строки 205–207

```
206 Возвращает ed.original_slot
```

<a id="sym-1833452"></a>

## tbb::detail::d1::affinity_slot

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 209 · function

```
slot_id tbb::detail::d1::affinity_slot(const execution_data & ed)
```

AST · строки 209–211

```
210 Возвращает ed.affinity_slot
```

<a id="sym-1833453"></a>

## tbb::detail::d1::execution_slot

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 213 · function

```
slot_id tbb::detail::d1::execution_slot(const execution_data & ed)
```

Возвращает результат r1::execution_slot с аргументами &ed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает r1::execution_slot(&ed)
```

<a id="sym-1833454"></a>

## tbb::detail::d1::is_same_affinity

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 217 · function

```
bool tbb::detail::d1::is_same_affinity(const execution_data & ed)
```

AST · строки 217–219

```
218 Возвращает affinity_slot(ed) == no_slot || affinity_slot(ed) == execution_slot(ed)
```

<a id="sym-1833455"></a>

## tbb::detail::d1::is_stolen

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 221 · function

```
bool tbb::detail::d1::is_stolen(const execution_data & ed)
```

AST · строки 221–223

```
222 Возвращает original_slot(ed) != execution_slot(ed)
```

<a id="sym-1833456"></a>

## tbb::detail::d1::spawn

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 225 · function

```
void tbb::detail::d1::spawn(task & t,task_group_context & ctx)
```

AST · строки 225–228

```
226 Вызывает call_itt_task_notify(releasing, &t)
227 Вызывает r1::spawn(t, ctx)
```

<a id="sym-1833457"></a>

## tbb::detail::d1::spawn

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 230 · function

```
void tbb::detail::d1::spawn(task & t,task_group_context & ctx,slot_id id)
```

AST · строки 230–233

```
231 Вызывает call_itt_task_notify(releasing, &t)
232 Вызывает r1::spawn(t, ctx, id)
```

<a id="sym-1833458"></a>

## tbb::detail::d1::execute_and_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 235 · function

```
void tbb::detail::d1::execute_and_wait(task & t,task_group_context & t_ctx,wait_context & wait_ctx,task_group_context & w_ctx)
```

AST · строки 235–239

```
236 Вызывает r1::execute_and_wait(t, t_ctx, wait_ctx, w_ctx)
237 Вызывает call_itt_task_notify(acquired, &wait_ctx)
238 Вызывает call_itt_task_notify(destroy, &wait_ctx)
```

<a id="sym-1833459"></a>

## tbb::detail::d1::wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 241 · function

```
void tbb::detail::d1::wait(wait_context & wait_ctx,task_group_context & ctx)
```

AST · строки 241–245

```
242 Вызывает r1::wait(wait_ctx, ctx)
243 Вызывает call_itt_task_notify(acquired, &wait_ctx)
244 Вызывает call_itt_task_notify(destroy, &wait_ctx)
```

<a id="sym-1833460"></a>

## tbb::detail::d1::task::~task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 262 · prototype

```
tbb::detail::d1::task::~task()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833461"></a>

## tbb::detail::d1::task::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 265 · prototype

```
task * tbb::detail::d1::task::execute(execution_data &)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833462"></a>

## tbb::detail::d1::task::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task.h, строка 266 · prototype

```
task * tbb::detail::d1::task::cancel(execution_data &)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833463"></a>

## tbb::detail::d2::successor_list_node::successor_list_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 46 · function

```
tbb::detail::d2::successor_list_node::successor_list_node(task_dynamic_state * state,d1::small_object_allocator & alloc)
```

AST · строки 46–48

```
47 Инициализирует — : successor_state(state), allocator(alloc)
48 Пустое тело функции.
```

<a id="sym-1833464"></a>

## tbb::detail::d2::successor_list_node::destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 50 · function

```
void tbb::detail::d2::successor_list_node::destroy()
```

Передаёт управление allocator.delete_object с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает allocator.delete_object(this)
```

<a id="sym-1833465"></a>

## tbb::detail::d2::task_dynamic_state::task_dynamic_state

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 57 · function

```
tbb::detail::d2::task_dynamic_state::task_dynamic_state(task_handle_task * task,d1::small_object_allocator & alloc)
```

AST · строки 57–64

```
58 Инициализирует — : m_task(task) , m_successor_list_head(nullptr) , m_new_completion_point(nullptr) , m_num_dependencies(0) , m_num_references(1) // reserves a task co-ownership for dynamic state , m_allocator(alloc)
64 Пустое тело функции.
```

<a id="sym-1833466"></a>

## tbb::detail::d2::task_dynamic_state::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 66 · function

```
void tbb::detail::d2::task_dynamic_state::reserve()
```

AST · строки 66–66

```
66 Операция — ++m_num_references
```

<a id="sym-1833467"></a>

## tbb::detail::d2::task_dynamic_state::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 68 · function

```
void tbb::detail::d2::task_dynamic_state::release()
```

AST · строки 68–76

```
69 Если (--m_num_references == 0)
70   Объявляет — task_dynamic_state* new_completion_point = m_new_completion_point.load(std::memory_order_relaxed);
73   Если (new_completion_point)
73     Вызывает new_completion_point->release()
74   Вызывает m_allocator.delete_object(this)
```

<a id="sym-1833468"></a>

## tbb::detail::d2::task_dynamic_state::register_dependency

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 78 · function

```
void tbb::detail::d2::task_dynamic_state::register_dependency()
```

AST · строки 78–83

```
79 Если (m_num_dependencies++ == 0)
81   Операция — ++m_num_dependencies
```

<a id="sym-1833469"></a>

## tbb::detail::d2::task_dynamic_state::release_dependency

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 86 · function

```
bool tbb::detail::d2::task_dynamic_state::release_dependency()
```

AST · строки 86–89

```
87 Объявляет — auto updated_dependency_counter = --m_num_dependencies;
88 Возвращает updated_dependency_counter == 0
```

<a id="sym-1833470"></a>

## tbb::detail::d2::task_dynamic_state::has_dependencies

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 91 · function

```
bool tbb::detail::d2::task_dynamic_state::has_dependencies() const
```

AST · строки 91–93

```
92 Возвращает m_num_dependencies.load(std::memory_order_acquire) != 0
```

<a id="sym-1833471"></a>

## tbb::detail::d2::task_dynamic_state::complete_and_try_get_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 95 · prototype

```
task_handle_task * tbb::detail::d2::task_dynamic_state::complete_and_try_get_successor()
```

[Разбор связанной реализации](symbols-1834.md#sym-1833507)

<a id="sym-1833472"></a>

## tbb::detail::d2::task_dynamic_state::add_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 97 · prototype

```
void tbb::detail::d2::task_dynamic_state::add_successor(task_handle & successor)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833505)

<a id="sym-1833473"></a>

## tbb::detail::d2::task_dynamic_state::add_successor_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 98 · prototype

```
void tbb::detail::d2::task_dynamic_state::add_successor_node(successor_list_node * new_successor_node,successor_list_node * current_successor_list_head)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833504)

<a id="sym-1833474"></a>

## tbb::detail::d2::task_dynamic_state::add_successor_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 99 · prototype

```
void tbb::detail::d2::task_dynamic_state::add_successor_list(successor_list_node * successor_list)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833506)

<a id="sym-1833475"></a>

## tbb::detail::d2::task_dynamic_state::represents_completed_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 105 · function

```
bool tbb::detail::d2::task_dynamic_state::represents_completed_task(successor_list_node * list_head)
```

AST · строки 105–107

```
106 Возвращает list_head == reinterpret_cast<successor_list_node*>(COMPLETED_FLAG)
```

<a id="sym-1833476"></a>

## tbb::detail::d2::task_dynamic_state::represents_transferred_completion

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 109 · function

```
bool tbb::detail::d2::task_dynamic_state::represents_transferred_completion(successor_list_node * list_head)
```

AST · строки 109–111

```
110 Возвращает list_head == reinterpret_cast<successor_list_node*>(TRANSFERRED_FLAG)
```

<a id="sym-1833477"></a>

## tbb::detail::d2::task_dynamic_state::fetch_successor_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 113 · function

```
successor_list_node * tbb::detail::d2::task_dynamic_state::fetch_successor_list(successor_list_state_flag new_list_state_flag)
```

AST · строки 113–115

```
114 Возвращает m_successor_list_head.exchange(reinterpret_cast<successor_list_node*>(new_list_state_flag))
```

<a id="sym-1833478"></a>

## tbb::detail::d2::task_dynamic_state::transfer_completion_to

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 117 · function

```
void tbb::detail::d2::task_dynamic_state::transfer_completion_to(task_dynamic_state * new_completion_point)
```

AST · строки 117–125

```
118 Вызывает __TBB_ASSERT(new_completion_point != nullptr, nullptr)
121 Вызывает new_completion_point->reserve()
122 Вызывает m_new_completion_point.store(new_completion_point, std::memory_order_relaxed)
123 Объявляет — successor_list_node* successor_list = fetch_successor_list(TRANSFERRED_FLAG);
124 Вызывает new_completion_point->add_successor_list(successor_list)
```

<a id="sym-1833479"></a>

## tbb::detail::d2::task_dynamic_state::get_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 127 · function

```
task_handle_task * tbb::detail::d2::task_dynamic_state::get_task()
```

AST · строки 127–127

```
127 Возвращает m_task
```

<a id="sym-1833480"></a>

## tbb::detail::d2::task_handle_task::destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 156 · function

```
void tbb::detail::d2::task_handle_task::destroy(const d1::execution_data * ed=nullptr)
```

AST · строки 156–167

```
157 Объявляет — destroy_func_type destroy_func = reinterpret_cast<destroy_func_type>(m_destroy_func);
158 Если (destroy_func != nullptr)
160   Вызывает (*destroy_func)(this, m_allocator, ed)
161 Иначе
165   Вызывает this->~task_handle_task()
```

<a id="sym-1833481"></a>

## tbb::detail::d2::task_handle_task::task_handle_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 169 · function

```
tbb::detail::d2::task_handle_task::task_handle_task(d1::wait_tree_vertex_interface * vertex,d1::task_group_context & ctx,d1::small_object_allocator & alloc,destroy_func_type destroy_func)
```

AST · строки 169–180

```
171 Инициализирует — : m_destroy_func(reinterpret_cast<std::uint64_t>(destroy_func)) , m_wait_tree_vertex(vertex) , m_ctx(ctx) , m_allocator(alloc) #if __TBB_PREVIEW_TASK_GROUP_EXTENSIONS , m_dynamic_state(nullptr)
179 Вызывает m_wait_tree_vertex->reserve()
```

<a id="sym-1833482"></a>

## tbb::detail::d2::task_handle_task::~task_handle_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 182 · function

```
tbb::detail::d2::task_handle_task::~task_handle_task()
```

AST · строки 182–190

```
183 Вызывает m_wait_tree_vertex->release()
184 Ветка препроцессора — #if __TBB_PREVIEW_TASK_GROUP_EXTENSIONS
185   Объявляет — task_dynamic_state* current_state = m_dynamic_state.load(std::memory_order_relaxed);
186   Если (current_state != nullptr)
187     Вызывает current_state->release()
```

<a id="sym-1833483"></a>

## tbb::detail::d2::task_handle_task::ctx

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 192 · function

```
d1::task_group_context & tbb::detail::d2::task_handle_task::ctx() const
```

Границы Ctags · строки 192–192

```
192 Возвращает m_ctx
```

<a id="sym-1833484"></a>

## tbb::detail::d2::task_handle_task::get_dynamic_state

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 196 · function

```
task_dynamic_state * tbb::detail::d2::task_handle_task::get_dynamic_state()
```

AST · строки 196–214

```
197 Объявляет — task_dynamic_state* current_state = m_dynamic_state.load(std::memory_order_acquire);
199 Если (current_state == nullptr)
200   Объявляет — d1::small_object_allocator alloc;
202   Объявляет — task_dynamic_state* new_state = alloc.new_object<task_dynamic_state>(this, alloc);
204   Если (m_dynamic_state.compare_exchange_strong(current_state, new_state))
205     Записывает в current_state значение new_state
206   Иначе
208     Вызывает alloc.delete_object(new_state)
212 Вызывает __TBB_ASSERT(current_state != nullptr, "Failed to create dynamic state")
213 Возвращает current_state
```

<a id="sym-1833485"></a>

## tbb::detail::d2::task_handle_task::complete_and_try_get_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 216 · function

```
task_handle_task * tbb::detail::d2::task_handle_task::complete_and_try_get_successor()
```

AST · строки 216–224

```
217 Объявляет — task_handle_task* next_task = nullptr;
219 Объявляет — task_dynamic_state* current_state = m_dynamic_state.load(std::memory_order_relaxed);
220 Если (current_state != nullptr)
221   Записывает в next_task значение current_state->complete_and_try_get_successor()
223 Возвращает next_task
```

<a id="sym-1833486"></a>

## tbb::detail::d2::task_handle_task::release_dependency

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 227 · function

```
bool tbb::detail::d2::task_handle_task::release_dependency()
```

AST · строки 227–232

```
228 Объявляет — task_dynamic_state* current_state = m_dynamic_state.load(std::memory_order_relaxed);
229 Вызывает __TBB_ASSERT(current_state != nullptr && current_state->has_dependencies(), "release_dependency was called for task without dependencies")
231 Возвращает current_state->release_dependency()
```

<a id="sym-1833487"></a>

## tbb::detail::d2::task_handle_task::has_dependencies

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 234 · function

```
bool tbb::detail::d2::task_handle_task::has_dependencies() const
```

AST · строки 234–237

```
235 Объявляет — task_dynamic_state* current_state = m_dynamic_state.load(std::memory_order_relaxed);
236 Возвращает current_state ? current_state->has_dependencies() : false
```

<a id="sym-1833488"></a>

## tbb::detail::d2::task_handle_task::transfer_completion_to

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 239 · prototype

```
void tbb::detail::d2::task_handle_task::transfer_completion_to(task_handle & receiving_task)
```

[Разбор связанной реализации](symbols-1834.md#sym-1833508)

<a id="sym-1833489"></a>

## tbb::detail::d2::task_handle::task_handle_task_deleter::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 245 · function

```
void tbb::detail::d2::task_handle::task_handle_task_deleter::operator ()(task_handle_task * p)
```

Передаёт управление p->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–245

```
245 Вызывает p->destroy()
```

<a id="sym-1833490"></a>

## tbb::detail::d2::task_handle::task_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 251 · prototype

```
tbb::detail::d2::task_handle::task_handle()
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833491"></a>

## tbb::detail::d2::task_handle::task_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 252 · prototype

```
tbb::detail::d2::task_handle::task_handle(task_handle &&)
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833492"></a>

## tbb::detail::d2::task_handle::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 253 · prototype

```
task_handle & tbb::detail::d2::task_handle::operator =(task_handle &&)
```

Явное объявление · строки 253–253

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1833493"></a>

## tbb::detail::d2::task_handle::operator bool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 255 · function

```
tbb::detail::d2::task_handle::operator bool() const
```

Границы Ctags · строки 255–255

```
255 Возвращает static_cast<bool>(m_handle)
```

<a id="sym-1833494"></a>

## tbb::detail::d2::task_handle::task_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 269 · function

```
tbb::detail::d2::task_handle::task_handle(task_handle_task * t)
```

AST · строки 269–269

```
269 Инициализирует — : m_handle {t}
269 Пустое тело функции.
```

<a id="sym-1833495"></a>

## tbb::detail::d2::task_handle::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 271 · function

```
d1::task * tbb::detail::d2::task_handle::release()
```

Возвращает результат m_handle.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–273

```
272 Возвращает m_handle.release()
```

<a id="sym-1833496"></a>

## tbb::detail::d2::task_handle_accessor::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 277 · function

```
task_handle tbb::detail::d2::task_handle_accessor::construct(task_handle_task * t)
```

AST · строки 277–277

```
277 Возвращает {t}
```

<a id="sym-1833497"></a>

## tbb::detail::d2::task_handle_accessor::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 279 · function

```
task_handle_task * tbb::detail::d2::task_handle_accessor::release(task_handle & th)
```

Возвращает результат th.m_handle.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает th.m_handle.release()
```

<a id="sym-1833498"></a>

## tbb::detail::d2::task_handle_accessor::ctx_of

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 283 · function

```
d1::task_group_context & tbb::detail::d2::task_handle_accessor::ctx_of(task_handle & th)
```

Границы Ctags · строки 283–286

```
284 Вызывает __TBB_ASSERT(th.m_handle, "ctx_of does not expect empty task_handle.")
285 Возвращает th.m_handle->ctx()
```

<a id="sym-1833499"></a>

## tbb::detail::d2::task_handle_accessor::get_task_dynamic_state

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 289 · function

```
task_dynamic_state * tbb::detail::d2::task_handle_accessor::get_task_dynamic_state(task_handle & th)
```

Возвращает результат th.m_handle->get_dynamic_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–291

```
290 Возвращает th.m_handle->get_dynamic_state()
```

<a id="sym-1833500"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 295 · function

```
bool tbb::detail::d2::operator ==(task_handle const & th,std::nullptr_t)
```

Результат определяет оператор == для левого операнда th.m_handle и правого операнда nullptr.

AST · строки 295–297

```
296 Возвращает th.m_handle == nullptr
```

<a id="sym-1833501"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 298 · function

```
bool tbb::detail::d2::operator ==(std::nullptr_t,task_handle const & th)
```

Результат определяет оператор == для левого операнда th.m_handle и правого операнда nullptr.

AST · строки 298–300

```
299 Возвращает th.m_handle == nullptr
```

<a id="sym-1833502"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 302 · function

```
bool tbb::detail::d2::operator !=(task_handle const & th,std::nullptr_t)
```

Результат определяет оператор != для левого операнда th.m_handle и правого операнда nullptr.

AST · строки 302–304

```
303 Возвращает th.m_handle != nullptr
```

<a id="sym-1833503"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 306 · function

```
bool tbb::detail::d2::operator !=(std::nullptr_t,task_handle const & th)
```

Результат определяет оператор != для левого операнда th.m_handle и правого операнда nullptr.

AST · строки 306–308

```
307 Возвращает th.m_handle != nullptr
```

<a id="sym-1833504"></a>

## tbb::detail::d2::task_dynamic_state::add_successor_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 311 · function

```
void tbb::detail::d2::task_dynamic_state::add_successor_node(successor_list_node * new_successor_node,successor_list_node * current_successor_list_head)
```

AST · строки 311–336

```
314 Вызывает __TBB_ASSERT(new_successor_node != nullptr, nullptr)
316 Записывает в new_successor_node->next_node значение current_successor_list_head
318 Цикл с условием — while (!m_successor_list_head.compare_exchange_strong(current_successor_list_head, new_successor_node))
321   Если (represents_completed_task(current_successor_list_head))
323     Вызывает new_successor_node->successor_state->release_dependency()
324     Вызывает new_successor_node->destroy()
325     Выходит из ближайшего цикла или switch — break;
326   Иначе
326     Если (represents_transferred_completion(current_successor_list_head))
328       Объявляет — task_dynamic_state* new_completion_point = m_new_completion_point.load(std::memory_order_relaxed);
329       Вызывает __TBB_ASSERT(new_completion_point, "successor list is marked as transferred, but new dynamic state is not set")
330       Вызывает new_completion_point->add_successor_node(new_successor_node, new_completion_point->m_successor_list_head.load(std::memory_order_acquire))
331       Выходит из ближайшего цикла или switch — break;
334   Записывает в new_successor_node->next_node значение current_successor_list_head
```

<a id="sym-1833505"></a>

## tbb::detail::d2::task_dynamic_state::add_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 338 · function

```
void tbb::detail::d2::task_dynamic_state::add_successor(task_handle & successor)
```

AST · строки 338–356

```
339 Объявляет — successor_list_node* current_successor_list_head = m_successor_list_head.load(std::memory_order_acquire);
341 Если (!represents_completed_task(current_successor_list_head))
342   Если (represents_transferred_completion(current_successor_list_head))
344     Объявляет — task_dynamic_state* new_completion_point = m_new_completion_point.load(std::memory_order_relaxed);
345     Вызывает __TBB_ASSERT(new_completion_point, "successor list is marked as transferred, but new dynamic state is not set")
346     Вызывает new_completion_point->add_successor(successor)
347   Иначе
348     Объявляет — task_dynamic_state* successor_state = task_handle_accessor::get_task_dynamic_state(successor);
349     Вызывает successor_state->register_dependency()
351     Объявляет — d1::small_object_allocator alloc;
352     Объявляет — successor_list_node* new_successor_node = alloc.new_object<successor_list_node>(successor_state, alloc);
353     Вызывает add_successor_node(new_successor_node, current_successor_list_head)
```

<a id="sym-1833506"></a>

## tbb::detail::d2::task_dynamic_state::add_successor_list

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 358 · function

```
void tbb::detail::d2::task_dynamic_state::add_successor_list(successor_list_node * successor_list)
```

AST · строки 358–377

```
359 Если (successor_list == nullptr)
359   Завершает вызов без значения
361 Объявляет — successor_list_node* last_node = successor_list;
363 Цикл с условием — while (last_node->next_node != nullptr)
364   Записывает в last_node значение last_node->next_node
367 Объявляет — successor_list_node* current_successor_list_head = m_successor_list_head.load(std::memory_order_acquire);
368 Записывает в last_node->next_node значение current_successor_list_head
370 Цикл с условием — while (!m_successor_list_head.compare_exchange_strong(current_successor_list_head, successor_list))
371   Вызывает __TBB_ASSERT(!represents_completed_task(current_successor_list_head) && !represents_transferred_completion(current_successor_list_head), "Task receiving the completion was executed or completed")
375   Записывает в last_node->next_node значение current_successor_list_head
```

<a id="sym-1833507"></a>

## tbb::detail::d2::task_dynamic_state::complete_and_try_get_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 379 · function

```
task_handle_task * tbb::detail::d2::task_dynamic_state::complete_and_try_get_successor()
```

AST · строки 379–407

```
380 Объявляет — task_handle_task* next_task = nullptr;
382 Объявляет — successor_list_node* node = m_successor_list_head.load(std::memory_order_acquire);
386 Если (!represents_transferred_completion(node))
387   Записывает в node значение fetch_successor_list(COMPLETED_FLAG)
389   Цикл с условием — while (node != nullptr)
390     Объявляет — task_dynamic_state* successor_state = node->successor_state;
392     Если (successor_state->release_dependency())
393       Объявляет — task_handle_task* successor_task = successor_state->get_task();
394       Если (next_task == nullptr)
395         Записывает в next_task значение successor_task
396       Иначе
397         Вызывает d1::spawn(*successor_task, successor_task->ctx())
401     Объявляет — successor_list_node* next_node = node->next_node;
402     Вызывает node->destroy()
403     Записывает в node значение next_node
406 Возвращает next_task
```

<a id="sym-1833508"></a>

## tbb::detail::d2::task_handle_task::transfer_completion_to

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 409 · function

```
void tbb::detail::d2::task_handle_task::transfer_completion_to(task_handle & receiving_task)
```

AST · строки 409–418

```
410 Вызывает __TBB_ASSERT(receiving_task, nullptr)
411 Объявляет — task_dynamic_state* current_state = m_dynamic_state.load(std::memory_order_relaxed);
415 Если (current_state != nullptr)
416   Вызывает current_state->transfer_completion_to(task_handle_accessor::get_task_dynamic_state(receiving_task))
```

<a id="sym-1833509"></a>

## tbb::detail::d2::task_completion_handle::task_completion_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 422 · function

```
tbb::detail::d2::task_completion_handle::task_completion_handle()
```

AST · строки 422–422

```
422 Инициализирует — : m_task_state(nullptr)
422 Пустое тело функции.
```

<a id="sym-1833510"></a>

## tbb::detail::d2::task_completion_handle::task_completion_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 424 · function

```
tbb::detail::d2::task_completion_handle::task_completion_handle(const task_completion_handle & other)
```

AST · строки 424–429

```
425 Инициализирует — : m_task_state(other.m_task_state)
428 Если (m_task_state)
428   Вызывает m_task_state->reserve()
```

<a id="sym-1833511"></a>

## tbb::detail::d2::task_completion_handle::task_completion_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 430 · function

```
tbb::detail::d2::task_completion_handle::task_completion_handle(task_completion_handle && other)
```

AST · строки 430–434

```
431 Инициализирует — : m_task_state(other.m_task_state)
433 Записывает в other.m_task_state значение nullptr
```

<a id="sym-1833512"></a>

## tbb::detail::d2::task_completion_handle::task_completion_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 436 · function

```
tbb::detail::d2::task_completion_handle::task_completion_handle(const task_handle & th)
```

AST · строки 436–443

```
437 Инициализирует — : m_task_state(nullptr)
439 Вызывает __TBB_ASSERT(th, "Construction of task_completion_handle from an empty task_handle")
440 Записывает в m_task_state значение th.m_handle->get_dynamic_state()
442 Вызывает m_task_state->reserve()
```

<a id="sym-1833513"></a>

## tbb::detail::d2::task_completion_handle::~task_completion_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 445 · function

```
tbb::detail::d2::task_completion_handle::~task_completion_handle()
```

AST · строки 445–447

```
446 Если (m_task_state)
446   Вызывает m_task_state->release()
```

<a id="sym-1833514"></a>

## tbb::detail::d2::task_completion_handle::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 449 · function

```
task_completion_handle & tbb::detail::d2::task_completion_handle::operator =(const task_completion_handle & other)
```

Границы Ctags · строки 449–460

```
450 Если (m_task_state != other.m_task_state)
452   Если (m_task_state)
452     Вызывает m_task_state->release()
454   Записывает в m_task_state значение other.m_task_state
457   Если (m_task_state)
457     Вызывает m_task_state->reserve()
459 Возвращает *this
```

<a id="sym-1833515"></a>

## tbb::detail::d2::task_completion_handle::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 462 · function

```
task_completion_handle & tbb::detail::d2::task_completion_handle::operator =(task_completion_handle && other)
```

Границы Ctags · строки 462–471

```
463 Если (this != &other)
465   Если (m_task_state)
465     Вызывает m_task_state->release()
467   Записывает в m_task_state значение other.m_task_state
468   Записывает в other.m_task_state значение nullptr
470 Возвращает *this
```

<a id="sym-1833516"></a>

## tbb::detail::d2::task_completion_handle::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 473 · function

```
task_completion_handle & tbb::detail::d2::task_completion_handle::operator =(const task_handle & th)
```

Границы Ctags · строки 473–487

```
474 Вызывает __TBB_ASSERT(th, "Assignment of task_completion_state from an empty task_handle")
475 Объявляет — task_dynamic_state* th_state = th.m_handle->get_dynamic_state();
476 Вызывает __TBB_ASSERT(th_state != nullptr, "No state in the non-empty task_handle")
477 Если (m_task_state != th_state)
479   Если (m_task_state)
479     Вызывает m_task_state->release()
481   Записывает в m_task_state значение th_state
484   Вызывает m_task_state->reserve()
486 Возвращает *this
```

<a id="sym-1833517"></a>

## tbb::detail::d2::task_completion_handle::operator bool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 489 · function

```
tbb::detail::d2::task_completion_handle::operator bool() const
```

Результат определяет оператор != для левого операнда m_task_state и правого операнда nullptr.

Границы Ctags · строки 489–489

```
489 Возвращает m_task_state != nullptr
```

<a id="sym-1833518"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 491 · function

```
bool tbb::detail::d2::operator ==(const task_completion_handle & t,std::nullptr_t)
```

Результат определяет оператор == для левого операнда t.m_task_state и правого операнда nullptr.

AST · строки 491–493

```
492 Возвращает t.m_task_state == nullptr
```

<a id="sym-1833519"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 495 · function

```
bool tbb::detail::d2::operator ==(const task_completion_handle & lhs,const task_completion_handle & rhs)
```

Результат определяет оператор == для левого операнда lhs.m_task_state и правого операнда rhs.m_task_state.

AST · строки 495–497

```
496 Возвращает lhs.m_task_state == rhs.m_task_state
```

<a id="sym-1833520"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 500 · function

```
bool tbb::detail::d2::operator ==(std::nullptr_t,const task_completion_handle & t)
```

Результат определяет оператор == для левого операнда t и правого операнда nullptr.

AST · строки 500–502

```
501 Возвращает t == nullptr
```

<a id="sym-1833521"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 504 · function

```
bool tbb::detail::d2::operator !=(const task_completion_handle & t,std::nullptr_t)
```

AST · строки 504–506

```
505 Возвращает !(t == nullptr)
```

<a id="sym-1833522"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 508 · function

```
bool tbb::detail::d2::operator !=(std::nullptr_t,const task_completion_handle & t)
```

AST · строки 508–510

```
509 Возвращает !(t == nullptr)
```

<a id="sym-1833523"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 512 · function

```
bool tbb::detail::d2::operator !=(const task_completion_handle & lhs,const task_completion_handle & rhs)
```

AST · строки 512–514

```
513 Возвращает !(lhs == rhs)
```

<a id="sym-1833524"></a>

## tbb::detail::d2::task_completion_handle_accessor::get_task_dynamic_state

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_task_handle.h, строка 523 · function

```
task_dynamic_state * tbb::detail::d2::task_completion_handle_accessor::get_task_dynamic_state(task_completion_handle & tracker)
```

AST · строки 523–525

```
524 Возвращает tracker.m_task_state
```

<a id="sym-1833525"></a>

## tbb::detail::d0::punned_cast

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 72 · function

```
T tbb::detail::d0::punned_cast(U * ptr)
```

AST · строки 72–75

```
73 Объявляет — std::uintptr_t x = reinterpret_cast<std::uintptr_t>(ptr);
74 Возвращает reinterpret_cast<T>(x)
```

<a id="sym-1833526"></a>

## tbb::detail::d0::raii_guard::raii_guard

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 195 · function

```
tbb::detail::d0::raii_guard::raii_guard(Func f)
```

AST · строки 195–195

```
195 Инициализирует — : my_func(f), is_active(true)
195 Пустое тело функции.
```

<a id="sym-1833527"></a>

## tbb::detail::d0::raii_guard::raii_guard

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 197 · function

```
tbb::detail::d0::raii_guard::raii_guard(raii_guard && g)
```

AST · строки 197–199

```
197 Инициализирует — : my_func(std::move(g.my_func)), is_active(g.is_active)
198 Записывает в g.is_active значение false
```

<a id="sym-1833528"></a>

## tbb::detail::d0::raii_guard::~raii_guard

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 201 · function

```
tbb::detail::d0::raii_guard::~raii_guard()
```

AST · строки 201–205

```
202 Если (is_active)
203   Вызывает my_func()
```

<a id="sym-1833529"></a>

## tbb::detail::d0::raii_guard::dismiss

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 207 · function

```
void tbb::detail::d0::raii_guard::dismiss()
```

Выполняет присваивание is_active из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–209

```
208 Записывает в is_active значение false
```

<a id="sym-1833530"></a>

## tbb::detail::d0::make_raii_guard

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 216 · function

```
raii_guard<Func> tbb::detail::d0::make_raii_guard(Func f)
```

AST · строки 216–218

```
217 Возвращает raii_guard<Func>(f)
```

<a id="sym-1833531"></a>

## tbb::detail::d0::try_call_proxy::try_call_proxy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 222 · function

```
tbb::detail::d0::try_call_proxy::try_call_proxy(Body b)
```

AST · строки 222–222

```
222 Инициализирует — : body(b)
222 Пустое тело функции.
```

<a id="sym-1833532"></a>

## tbb::detail::d0::try_call_proxy::on_exception

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 225 · function

```
void tbb::detail::d0::try_call_proxy::on_exception(OnExceptionBody on_exception_body)
```

AST · строки 225–229

```
226 Объявляет — auto guard = make_raii_guard(on_exception_body);
227 Вызывает body()
228 Вызывает guard.dismiss()
```

<a id="sym-1833533"></a>

## tbb::detail::d0::try_call_proxy::on_completion

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 232 · function

```
void tbb::detail::d0::try_call_proxy::on_completion(OnCompletionBody on_completion_body)
```

AST · строки 232–235

```
233 Объявляет — auto guard = make_raii_guard(on_completion_body);
234 Вызывает body()
```

<a id="sym-1833534"></a>

## tbb::detail::d0::try_call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 244 · function

```
try_call_proxy<Body> tbb::detail::d0::try_call(Body b)
```

AST · строки 244–246

```
245 Возвращает try_call_proxy<Body>(b)
```

<a id="sym-1833535"></a>

## tbb::detail::d0::stored_pack::stored_pack

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 288 · function

```
tbb::detail::d0::stored_pack::stored_pack()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1833536"></a>

## tbb::detail::d0::stored_pack::call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 298 · function

```
Ret tbb::detail::d0::stored_pack::call(F && f,const pack_type &,Preceding &&...params)
```

AST · строки 298–300

```
299 Возвращает std::forward<F>(f)(std::forward<Preceding>(params)...)
```

<a id="sym-1833537"></a>

## tbb::detail::d0::stored_pack::call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 302 · function

```
Ret tbb::detail::d0::stored_pack::call(F && f,pack_type &&,Preceding &&...params)
```

AST · строки 302–304

```
303 Возвращает std::forward<F>(f)(std::forward<Preceding>(params)...)
```

<a id="sym-1833538"></a>

## tbb::detail::d0::stored_pack::stored_pack

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 319 · function

```
tbb::detail::d0::stored_pack::stored_pack(T && t,Types &&...types)
```

AST · строки 319–320

```
320 Инициализирует — : pack_remainder(std::forward<Types>(types)...), leftmost_value(std::forward<T>(t))
320 Пустое тело функции.
```

<a id="sym-1833539"></a>

## tbb::detail::d0::stored_pack::call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 328 · function

```
Ret tbb::detail::d0::stored_pack::call(F && f,pack_type & pack,Preceding &&...params)
```

AST · строки 328–333

```
329 Возвращает pack_remainder::template call<Ret>( std::forward<F>(f), static_cast<pack_remainder&>(pack), std::forward<Preceding>(params)... , pack.leftmost_value )
```

<a id="sym-1833540"></a>

## tbb::detail::d0::stored_pack::call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 336 · function

```
Ret tbb::detail::d0::stored_pack::call(F && f,pack_type && pack,Preceding &&...params)
```

AST · строки 336–341

```
337 Возвращает pack_remainder::template call<Ret>( std::forward<F>(f), static_cast<pack_remainder&&>(pack), std::forward<Preceding>(params)... , std::move(pack.leftmost_value) )
```

<a id="sym-1833541"></a>

## tbb::detail::d0::call

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 346 · function

```
void tbb::detail::d0::call(F && f,Pack && p)
```

AST · строки 346–348

```
347 Вызывает std::decay<Pack>::type::template call<void>(std::forward<F>(f), std::forward<Pack>(p))
```

<a id="sym-1833542"></a>

## tbb::detail::d0::call_and_return

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 351 · function

```
Ret tbb::detail::d0::call_and_return(F && f,Pack && p)
```

AST · строки 351–353

```
352 Возвращает std::decay<Pack>::type::template call<Ret>(std::forward<F>(f), std::forward<Pack>(p))
```

<a id="sym-1833543"></a>

## tbb::detail::d0::save_pack

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_template_helpers.h, строка 356 · function

```
stored_pack<Types...> tbb::detail::d0::save_pack(Types &&...types)
```

AST · строки 356–358

```
357 Возвращает stored_pack<Types...>(std::forward<Types>(types)...)
```

<a id="sym-1833544"></a>

## tbb::detail::d0::suppress_unused_warning

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 34 · function

```
void tbb::detail::d0::suppress_unused_warning(T &&...)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1833545"></a>

## tbb::detail::d0::atomic_backoff::atomic_backoff

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 56 · function

```
tbb::detail::d0::atomic_backoff::atomic_backoff()
```

AST · строки 56–56

```
56 Инициализирует — : count(1)
56 Пустое тело функции.
```

<a id="sym-1833546"></a>

## tbb::detail::d0::atomic_backoff::atomic_backoff

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 58 · function

```
tbb::detail::d0::atomic_backoff::atomic_backoff(bool)
```

AST · строки 58–58

```
58 Инициализирует — : count(1)
58 Вызывает pause()
```

<a id="sym-1833547"></a>

## tbb::detail::d0::atomic_backoff::atomic_backoff

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 61 · prototype

```
tbb::detail::d0::atomic_backoff::atomic_backoff(const atomic_backoff &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833548"></a>

## tbb::detail::d0::atomic_backoff::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 62 · prototype

```
atomic_backoff & tbb::detail::d0::atomic_backoff::operator =(const atomic_backoff &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833549"></a>

## tbb::detail::d0::atomic_backoff::pause

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 65 · function

```
void tbb::detail::d0::atomic_backoff::pause()
```

AST · строки 65–74

```
66 Если (count <= LOOPS_BEFORE_YIELD)
67   Вызывает machine_pause(count)
69   Обновляет count операцией *= с 2
70 Иначе
72   Вызывает yield()
```

<a id="sym-1833550"></a>

## tbb::detail::d0::atomic_backoff::bounded_pause

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 77 · function

```
bool tbb::detail::d0::atomic_backoff::bounded_pause()
```

AST · строки 77–86

```
78 Вызывает machine_pause(count)
79 Если (count < LOOPS_BEFORE_YIELD)
81   Обновляет count операцией *= с 2
82   Возвращает true
83 Иначе
84   Возвращает false
```

<a id="sym-1833551"></a>

## tbb::detail::d0::atomic_backoff::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 88 · function

```
void tbb::detail::d0::atomic_backoff::reset()
```

Выполняет присваивание count из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–90

```
89 Записывает в count значение 1
```

<a id="sym-1833552"></a>

## tbb::detail::d0::spin_wait_while

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 96 · function

```
T tbb::detail::d0::spin_wait_while(const std::atomic<T> & location,C comp,std::memory_order order)
```

AST · строки 96–104

```
97 Объявляет — atomic_backoff backoff;
98 Объявляет — T snapshot = location.load(order);
99 Цикл с условием — while (comp(snapshot))
100   Вызывает backoff.pause()
101   Записывает в snapshot значение location.load(order)
103 Возвращает snapshot
```

<a id="sym-1833553"></a>

## tbb::detail::d0::spin_wait_while_eq

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 109 · function

```
T tbb::detail::d0::spin_wait_while_eq(const std::atomic<T> & location,const U value,std::memory_order order=std::memory_order_acquire)
```

AST · строки 109–111

```
110 Возвращает spin_wait_while(location, [&value](T t) { return t == value; }, order)
```

<a id="sym-1833554"></a>

## tbb::detail::d0::spin_wait_while_eq::__anonb15bcc150102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 110 · function

```
tbb::detail::d0::spin_wait_while_eq::__anonb15bcc150102(T t)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [&value]
110 Возвращает t == value
```

<a id="sym-1833555"></a>

## tbb::detail::d0::spin_wait_until_eq

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 116 · function

```
T tbb::detail::d0::spin_wait_until_eq(const std::atomic<T> & location,const U value,std::memory_order order=std::memory_order_acquire)
```

AST · строки 116–118

```
117 Возвращает spin_wait_while(location, [&value](T t) { return t != value; }, order)
```

<a id="sym-1833556"></a>

## tbb::detail::d0::spin_wait_until_eq::__anonb15bcc150202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 117 · function

```
tbb::detail::d0::spin_wait_until_eq::__anonb15bcc150202(T t)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [&value]
117 Возвращает t != value
```

<a id="sym-1833557"></a>

## tbb::detail::d0::timed_spin_wait_until

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 123 · function

```
bool tbb::detail::d0::timed_spin_wait_until(Condition condition)
```

AST · строки 123–133

```
125 Объявляет — bool finish = condition();
126 Цикл — for (int i = 1; !finish && i < 32; finish = condition(), i *= 2)
127   Вызывает machine_pause(i)
129 Цикл — for (int i = 32; !finish && i < 64; finish = condition(), ++i)
130   Вызывает yield()
132 Возвращает finish
```

<a id="sym-1833558"></a>

## tbb::detail::d0::clamp

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 136 · function

```
T tbb::detail::d0::clamp(T value,T lower_bound,T upper_bound)
```

AST · строки 136–139

```
137 Вызывает __TBB_ASSERT(lower_bound <= upper_bound, "Incorrect bounds")
138 Возвращает value > lower_bound ? (value > upper_bound ? upper_bound : value) : lower_bound
```

<a id="sym-1833559"></a>

## tbb::detail::d0::log2

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 142 · function

```
std::uintptr_t tbb::detail::d0::log2(T in)
```

AST · строки 142–145

```
143 Вызывает __TBB_ASSERT(in > 0, "The logarithm of a non-positive value is undefined.")
144 Возвращает machine_log2(in)
```

<a id="sym-1833560"></a>

## tbb::detail::d0::reverse_bits

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 148 · function

```
T tbb::detail::d0::reverse_bits(T src)
```

Возвращает результат machine_reverse_bits с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает machine_reverse_bits(src)
```

<a id="sym-1833561"></a>

## tbb::detail::d0::reverse_n_bits

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 153 · function

```
T tbb::detail::d0::reverse_n_bits(T src,std::size_t n)
```

AST · строки 153–156

```
154 Вызывает __TBB_ASSERT(n != 0, "Reverse for 0 bits is undefined behavior.")
155 Возвращает reverse_bits(src) >> (number_of_bits<T>() - n)
```

<a id="sym-1833562"></a>

## tbb::detail::d0::is_power_of_two

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 160 · function

```
bool tbb::detail::d0::is_power_of_two(IntegerType arg)
```

AST · строки 160–164

```
161 Операция — static_assert(std::is_integral<IntegerType>::value, "An argument for is_power_of_two should be integral type");
163 Возвращает arg && (0 == (arg & (arg - 1)))
```

<a id="sym-1833563"></a>

## tbb::detail::d0::is_power_of_two_at_least

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 170 · function

```
bool tbb::detail::d0::is_power_of_two_at_least(ArgIntegerType arg,DivisorIntegerType divisor)
```

AST · строки 170–175

```
172 Операция — static_assert(std::is_integral<ArgIntegerType>::value, "An argument for is_power_of_two_at_least should be integral type");
174 Возвращает 0 == (arg & (arg - divisor))
```

<a id="sym-1833564"></a>

## tbb::detail::d0::modulo_power_of_two

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 179 · function

```
ArgIntegerType tbb::detail::d0::modulo_power_of_two(ArgIntegerType arg,DivisorIntegerType divisor)
```

AST · строки 179–182

```
180 Вызывает __TBB_ASSERT( is_power_of_two(divisor), "Divisor should be a power of two" )
181 Возвращает arg & (divisor - 1)
```

<a id="sym-1833565"></a>

## tbb::detail::d0::is_aligned

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 186 · function

```
bool tbb::detail::d0::is_aligned(T * pointer,std::uintptr_t alignment)
```

AST · строки 186–188

```
187 Возвращает 0 == (reinterpret_cast<std::uintptr_t>(pointer) & (alignment - 1))
```

<a id="sym-1833566"></a>

## tbb::detail::d0::poison_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 195 · function

```
void tbb::detail::d0::poison_pointer(T * & p)
```

AST · строки 195–195

```
195 Записывает в p значение reinterpret_cast<T*>(poisoned_ptr)
```

<a id="sym-1833567"></a>

## tbb::detail::d0::poison_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 198 · function

```
void tbb::detail::d0::poison_pointer(std::atomic<T * > & p)
```

AST · строки 198–198

```
198 Вызывает p.store(reinterpret_cast<T*>(poisoned_ptr), std::memory_order_relaxed)
```

<a id="sym-1833568"></a>

## tbb::detail::d0::is_poisoned

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 202 · function

```
bool tbb::detail::d0::is_poisoned(T * p)
```

AST · строки 202–202

```
202 Возвращает p == reinterpret_cast<T*>(poisoned_ptr)
```

<a id="sym-1833569"></a>

## tbb::detail::d0::is_poisoned

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 205 · function

```
bool tbb::detail::d0::is_poisoned(const std::atomic<T * > & p)
```

AST · строки 205–205

```
205 Возвращает is_poisoned(p.load(std::memory_order_relaxed))
```

<a id="sym-1833570"></a>

## tbb::detail::d0::poison_pointer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 208 · function

```
void tbb::detail::d0::poison_pointer(T &)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1833571"></a>

## tbb::detail::d0::assert_pointer_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 212 · function

```
bool tbb::detail::d0::assert_pointer_valid(T * p,const char * comment=nullptr)
```

AST · строки 212–221

```
213 Вызывает suppress_unused_warning(p, comment)
214 Вызывает __TBB_ASSERT(p != nullptr, comment)
215 Вызывает __TBB_ASSERT(!is_poisoned(p), comment)
216 Ветка препроцессора — #if !(_MSC_VER && _MSC_VER <= 1900 && !__INTEL_COMPILER)
217   Вызывает __TBB_ASSERT(is_aligned(p, alignment == 0 ? alignof(T) : alignment), comment)
220 Возвращает true
```

<a id="sym-1833572"></a>

## tbb::detail::d0::assert_pointers_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 224 · function

```
void tbb::detail::d0::assert_pointers_valid(Args * ...p)
```

Границы Ctags · строки 224–227

```
226 Вызывает suppress_unused_warning(assert_pointer_valid(p)...)
```

<a id="sym-1833573"></a>

## tbb::detail::d0::no_assign::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 232 · prototype

```
void tbb::detail::d0::no_assign::operator =(const no_assign &)
```

Явное объявление · строки 232–232

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833574"></a>

## tbb::detail::d0::no_assign::no_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 233 · prototype

```
tbb::detail::d0::no_assign::no_assign(const no_assign &)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833575"></a>

## tbb::detail::d0::no_assign::no_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 234 · prototype

```
tbb::detail::d0::no_assign::no_assign()
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833576"></a>

## tbb::detail::d0::no_copy::no_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 240 · prototype

```
tbb::detail::d0::no_copy::no_copy(const no_copy &)
```

Явное объявление · строки 240–240

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833577"></a>

## tbb::detail::d0::no_copy::no_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 241 · prototype

```
tbb::detail::d0::no_copy::no_copy()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833578"></a>

## tbb::detail::d0::swap_atomics_relaxed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 245 · function

```
void tbb::detail::d0::swap_atomics_relaxed(std::atomic<T> & lhs,std::atomic<T> & rhs)
```

AST · строки 245–249

```
246 Объявляет — T tmp = lhs.load(std::memory_order_relaxed);
247 Вызывает lhs.store(rhs.load(std::memory_order_relaxed), std::memory_order_relaxed)
248 Вызывает rhs.store(tmp, std::memory_order_relaxed)
```

<a id="sym-1833579"></a>

## tbb::detail::d0::atomic_do_once

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 268 · function

```
void tbb::detail::d0::atomic_do_once(const F & initializer,std::atomic<do_once_state> & state)
```

AST с фрагментами · строки 268–290

```
274 Объявляет — do_once_state expected_state;
275 Цикл с условием — while ( state.load( std::memory_order_acquire ) != do_once_state::executed )
276   Если ( state.load( std::memory_order_relaxed ) == do_once_state::uninitialized )
277     Записывает в expected_state значение do_once_state::uninitialized
278     Ветка препроцессора — #if defined(__INTEL_COMPILER) && __INTEL_COMPILER <= 1910
279       Операция — using enum_type = typename std::underlying_type<do_once_state>::type;
280       Если ( ((std::atomic<enum_type>&)state).compare_exchange_strong( (enum_type&)expected_state, (enum_type)do_once_state::pending ) )
281         Операция — #else
282         Если ( state.compare_exchange_strong( expected_state, do_once_state::pending ) )
283           Операция — #endif
284           Вызывает run_initializer( initializer, state )
285           Выходит из ближайшего цикла или switch — break;
288       Вызывает spin_wait_while_eq( state, do_once_state::pending )
```

<a id="sym-1833580"></a>

## tbb::detail::d0::run_initializer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 294 · function

```
void tbb::detail::d0::run_initializer(const Functor & f,std::atomic<do_once_state> & state)
```

AST · строки 294–297

```
295 Вызывает f()
296 Вызывает state.store(do_once_state::executed, std::memory_order_release)
```

<a id="sym-1833581"></a>

## tbb::detail::d0::synthesized_three_way_comparator::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 311 · function

```
auto tbb::detail::d0::synthesized_three_way_comparator::operator ()(const T1 & lhs,const T2 & rhs) const
```

Границы Ctags с фрагментами · строки 311–315

```
313 Фрагмент с неоднозначным синтаксисом — { lhs < rhs } ->
313 Операция — boolean_testable
314 Операция — rhs < lhs } -> boolean_testable
```

<a id="sym-1833582"></a>

## tbb::detail::d0::invoke

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 351 · function

```
auto tbb::detail::d0::invoke(F && f,Args &&...args)
```

Границы Ctags · строки 351–357

```
356 Возвращает std::invoke(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-1833583"></a>

## tbb::detail::d1::delegate_base::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 372 · prototype

```
bool tbb::detail::d1::delegate_base::operator ()() const
```

Явное объявление · строки 372–372

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1833584"></a>

## tbb::detail::d1::delegate_base::~delegate_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 373 · function

```
tbb::detail::d1::delegate_base::~delegate_base()
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-1833585"></a>

## tbb::detail::d1::delegated_function::delegated_function

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 379 · function

```
tbb::detail::d1::delegated_function::delegated_function(FuncType & f)
```

AST · строки 379–379

```
379 Инициализирует — : my_func(f)
379 Пустое тело функции.
```

<a id="sym-1833586"></a>

## tbb::detail::d1::delegated_function::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_utils.h, строка 381 · function

```
bool tbb::detail::d1::delegated_function::operator ()() const
```

Возвращает результат my_func без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–383

```
382 Возвращает my_func()
```

<a id="sym-1833587"></a>

## tbb::detail::r1::wait_on_address

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 26 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::wait_on_address(void * address,d1::delegate_base & wakeup_condition,std::uintptr_t context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833588"></a>

## tbb::detail::r1::notify_by_address

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 27 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::notify_by_address(void * address,std::uintptr_t context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833589"></a>

## tbb::detail::r1::notify_by_address_one

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 28 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::notify_by_address_one(void * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833590"></a>

## tbb::detail::r1::notify_by_address_all

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 29 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::notify_by_address_all(void * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833591"></a>

## tbb::detail::d1::adaptive_wait_on_address

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 35 · function

```
void tbb::detail::d1::adaptive_wait_on_address(void * address,Predicate wakeup_condition,std::uintptr_t context)
```

AST · строки 35–40

```
36 Если (!timed_spin_wait_until(wakeup_condition))
37   Объявляет — d1::delegated_function<Predicate> pred(wakeup_condition);
38   Вызывает r1::wait_on_address(address, pred, context)
```

<a id="sym-1833592"></a>

## tbb::detail::d1::waitable_atomic::waitable_atomic

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 45 · prototype

```
tbb::detail::d1::waitable_atomic::waitable_atomic()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833593"></a>

## tbb::detail::d1::waitable_atomic::waitable_atomic

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 47 · function

```
tbb::detail::d1::waitable_atomic::waitable_atomic(T value)
```

AST · строки 47–47

```
47 Инициализирует — : my_atomic(value)
47 Пустое тело функции.
```

<a id="sym-1833594"></a>

## tbb::detail::d1::waitable_atomic::waitable_atomic

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 49 · prototype

```
tbb::detail::d1::waitable_atomic::waitable_atomic(const waitable_atomic &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1833595"></a>

## tbb::detail::d1::waitable_atomic::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 50 · prototype

```
waitable_atomic & tbb::detail::d1::waitable_atomic::operator =(const waitable_atomic &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1833596"></a>

## tbb::detail::d1::waitable_atomic::load

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 52 · function

```
T tbb::detail::d1::waitable_atomic::load(std::memory_order order) const
```

Возвращает результат my_atomic.load с аргументами order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает my_atomic.load(order)
```

<a id="sym-1833597"></a>

## tbb::detail::d1::waitable_atomic::exchange

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 56 · function

```
T tbb::detail::d1::waitable_atomic::exchange(T desired)
```

Возвращает результат my_atomic.exchange с аргументами desired. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает my_atomic.exchange(desired)
```

<a id="sym-1833598"></a>

## tbb::detail::d1::waitable_atomic::wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 60 · function

```
void tbb::detail::d1::waitable_atomic::wait(T old,std::uintptr_t context,std::memory_order order)
```

AST · строки 60–70

```
61 Объявляет — auto wakeup_condition = [&] { return my_atomic.load(order) != old; };
62 Если (!timed_spin_wait_until(wakeup_condition))
65   Объявляет — d1::delegated_function<decltype(wakeup_condition)> pred(wakeup_condition);
66   Тело цикла — do
67     Вызывает r1::wait_on_address(this, pred, context)
66   Условие продолжения — (!wakeup_condition())
```

<a id="sym-1833599"></a>

## tbb::detail::d1::waitable_atomic::wait::__anonfda73b690102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 61 · function

```
tbb::detail::d1::waitable_atomic::wait::__anonfda73b690102
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [&]
61 Возвращает my_atomic.load(order) != old
```

<a id="sym-1833600"></a>

## tbb::detail::d1::waitable_atomic::notify_one_relaxed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/detail/_waitable_atomic.h, строка 72 · function

```
void tbb::detail::d1::waitable_atomic::notify_one_relaxed()
```

Передаёт управление r1::notify_by_address_one с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает r1::notify_by_address_one(this)
```

<a id="sym-1833601"></a>

## tbb::detail::d1::internal_ets_key_selector::current_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 72 · function

```
key_type tbb::detail::d1::internal_ets_key_selector::current_key()
```

Возвращает результат std::this_thread::get_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает std::this_thread::get_id()
```

<a id="sym-1833602"></a>

## tbb::detail::d1::internal_ets_key_selector::current_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 82 · function

```
key_type tbb::detail::d1::internal_ets_key_selector::current_key()
```

AST · строки 82–85

```
83 Объявляет — auto id = std::this_thread::get_id();
84 Возвращает reinterpret_cast<key_type&>(id)
```

<a id="sym-1833603"></a>

## tbb::detail::d1::ets_key_selector::current_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 96 · function

```
key_type tbb::detail::d1::ets_key_selector::current_key()
```

Возвращает результат r1::current_suspend_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает r1::current_suspend_point()
```

<a id="sym-1833604"></a>

## tbb::detail::d1::ets_base::array::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 112 · function

```
slot & tbb::detail::d1::ets_base::array::at(std::size_t k)
```

Границы Ctags · строки 112–114

```
113 Возвращает (reinterpret_cast<slot*>(reinterpret_cast<void*>(this+1)))[k]
```

<a id="sym-1833605"></a>

## tbb::detail::d1::ets_base::array::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 115 · function

```
std::size_t tbb::detail::d1::ets_base::array::size() const
```

AST · строки 115–115

```
115 Возвращает std::size_t(1) << lg_size
```

<a id="sym-1833606"></a>

## tbb::detail::d1::ets_base::array::mask

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 116 · function

```
std::size_t tbb::detail::d1::ets_base::array::mask() const
```

AST · строки 116–116

```
116 Возвращает size() - 1
```

<a id="sym-1833607"></a>

## tbb::detail::d1::ets_base::array::start

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 117 · function

```
std::size_t tbb::detail::d1::ets_base::array::start(std::size_t h) const
```

AST · строки 117–119

```
118 Возвращает h >> (8 * sizeof(std::size_t) - lg_size)
```

<a id="sym-1833608"></a>

## tbb::detail::d1::ets_base::slot::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 124 · function

```
bool tbb::detail::d1::ets_base::slot::empty() const
```

AST · строки 124–124

```
124 Возвращает key.load(std::memory_order_relaxed) == key_type()
```

<a id="sym-1833609"></a>

## tbb::detail::d1::ets_base::slot::match

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 125 · function

```
bool tbb::detail::d1::ets_base::slot::match(key_type k) const
```

AST · строки 125–125

```
125 Возвращает key.load(std::memory_order_relaxed) == k
```

<a id="sym-1833610"></a>

## tbb::detail::d1::ets_base::slot::claim

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 126 · function

```
bool tbb::detail::d1::ets_base::slot::claim(key_type k)
```

AST · строки 126–130

```
128 Объявляет — key_type expected = key_type();
129 Возвращает key.compare_exchange_strong(expected, k)
```

<a id="sym-1833611"></a>

## tbb::detail::d1::ets_base::create_local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 140 · prototype

```
void * tbb::detail::d1::ets_base::create_local()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833612"></a>

## tbb::detail::d1::ets_base::create_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 141 · prototype

```
void * tbb::detail::d1::ets_base::create_array(std::size_t _size)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833613"></a>

## tbb::detail::d1::ets_base::free_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 142 · prototype

```
void tbb::detail::d1::ets_base::free_array(void * ptr,std::size_t _size)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833614"></a>

## tbb::detail::d1::ets_base::allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 144 · function

```
array * tbb::detail::d1::ets_base::allocate(std::size_t lg_size)
```

AST · строки 144–150

```
145 Объявляет — std::size_t n = std::size_t(1) << lg_size;
146 Объявляет — array* a = static_cast<array*>(create_array(sizeof(array) + n * sizeof(slot)));
147 Записывает в a->lg_size значение lg_size
148 Вызывает std::memset( a + 1, 0, n * sizeof(slot) )
149 Возвращает a
```

<a id="sym-1833615"></a>

## tbb::detail::d1::ets_base::deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 151 · function

```
void tbb::detail::d1::ets_base::deallocate(array * a)
```

AST · строки 151–154

```
152 Объявляет — std::size_t n = std::size_t(1) << (a->lg_size);
153 Вызывает free_array( static_cast<void*>(a), std::size_t(sizeof(array) + n * sizeof(slot)) )
```

<a id="sym-1833616"></a>

## tbb::detail::d1::ets_base::ets_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 156 · function

```
tbb::detail::d1::ets_base::ets_base()
```

AST · строки 156–156

```
156 Инициализирует — : my_root{nullptr}, my_count{0}
156 Пустое тело функции.
```

<a id="sym-1833617"></a>

## tbb::detail::d1::ets_base::~ets_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 157 · prototype

```
tbb::detail::d1::ets_base::~ets_base()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1834.md#sym-1833622) · [вариант 2](symbols-1834.md#sym-1833641)

<a id="sym-1833618"></a>

## tbb::detail::d1::ets_base::table_lookup

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 159 · prototype

```
void * tbb::detail::d1::ets_base::table_lookup(bool & exists)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1834.md#sym-1833624) · [вариант 2](symbols-1834.md#sym-1833642)

<a id="sym-1833619"></a>

## tbb::detail::d1::ets_base::table_clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 160 · prototype

```
void tbb::detail::d1::ets_base::table_clear()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1834.md#sym-1833623) · [вариант 2](symbols-1834.md#sym-1833643)

<a id="sym-1833620"></a>

## tbb::detail::d1::ets_base::table_elementwise_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 164 · function

```
void tbb::detail::d1::ets_base::table_elementwise_copy(const ets_base & other,void * (* add_element)(ets_base<E2> &,void *))
```

AST · строки 164–191

```
166 Вызывает __TBB_ASSERT(!my_root.load(std::memory_order_relaxed), nullptr)
167 Вызывает __TBB_ASSERT(!my_count.load(std::memory_order_relaxed), nullptr)
168 Если ( !other.my_root.load(std::memory_order_relaxed) )
168   Завершает вызов без значения
169 Объявляет — array* root = allocate(other.my_root.load(std::memory_order_relaxed)->lg_size);
170 Вызывает my_root.store(root, std::memory_order_relaxed)
171 Записывает в root->next значение nullptr
172 Вызывает my_count.store(other.my_count.load(std::memory_order_relaxed), std::memory_order_relaxed)
173 Объявляет — std::size_t mask = root->mask();
174 Цикл — for( array* r = other.my_root.load(std::memory_order_relaxed); r; r = r->next )
175   Цикл — for( std::size_t i = 0; i < r->size(); ++i )
176     Объявляет — slot& s1 = r->at(i);
177     Если ( !s1.empty() )
178       Цикл — for( std::size_t j = root->start(std::hash<key_type>{}(s1.key.load(std::memory_order_relaxed))); ; j = (j+1)&mask )
179         Объявляет — slot& s2 = root->at(j);
180         Если ( s2.empty() )
181           Записывает в s2.ptr значение add_element(static_cast<ets_base<E2>&>(*this), s1.ptr)
182           Вызывает s2.key.store(s1.key.load(std::memory_order_relaxed), std::memory_order_relaxed)
183           Выходит из ближайшего цикла или switch — break;
185         Иначе
185           Если ( s2.match(s1.key.load(std::memory_order_relaxed)) )
186             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1833621"></a>

## tbb::detail::d1::ets_base::table_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 192 · function

```
void tbb::detail::d1::ets_base::table_swap(ets_base & other)
```

AST · строки 192–196

```
193 Вызывает __TBB_ASSERT(this!=&other, "Don't swap an instance with itself")
194 Вызывает swap_atomics_relaxed(my_root, other.my_root)
195 Вызывает swap_atomics_relaxed(my_count, other.my_count)
```

<a id="sym-1833622"></a>

## tbb::detail::d1::ets_base::~ets_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 200 · function

```
tbb::detail::d1::ets_base::~ets_base()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef __TBB_enumerable_thread_specific_H
```

AST · строки 200–202

```
201 Вызывает __TBB_ASSERT(!my_root.load(std::memory_order_relaxed), nullptr)
```

<a id="sym-1833623"></a>

## tbb::detail::d1::ets_base::table_clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 205 · function

```
void tbb::detail::d1::ets_base::table_clear()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef __TBB_enumerable_thread_specific_H
```

AST · строки 205–211

```
206 Цикл с условием — while ( array* r = my_root.load(std::memory_order_relaxed) )
207   Вызывает my_root.store(r->next, std::memory_order_relaxed)
208   Вызывает deallocate(r)
210 Вызывает my_count.store(0, std::memory_order_relaxed)
```

<a id="sym-1833624"></a>

## tbb::detail::d1::ets_base::table_lookup

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 214 · function

```
void * tbb::detail::d1::ets_base::table_lookup(bool & exists)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef __TBB_enumerable_thread_specific_H
```

AST · строки 214–285

```
215 Объявляет — const key_type k = ets_key_selector<ETS_key_type>::current_key();
217 Вызывает __TBB_ASSERT(k != key_type(), nullptr)
218 Объявляет — void* found;
219 Объявляет — std::size_t h = std::hash<key_type>{}(k);
220 Цикл — for( array* r = my_root.load(std::memory_order_acquire); r; r = r->next )
221   Вызывает call_itt_notify(acquired,r)
222   Объявляет — std::size_t mask=r->mask();
223   Цикл — for(std::size_t i = r->start(h); ;i=(i+1)&mask)
224     Объявляет — slot& s = r->at(i);
225     Если ( s.empty() )
225       Выходит из ближайшего цикла или switch — break;
226     Если ( s.match(k) )
227       Если ( r == my_root.load(std::memory_order_acquire) )
229         Записывает в exists значение true
230         Возвращает s.ptr
231       Иначе
233         Записывает в exists значение true
234         Записывает в found значение s.ptr
235         Переходит к метке — goto insert;
243 Записывает в exists значение false
244 Записывает в found значение create_local()
246 Объявляет — std::size_t c = ++my_count;
247 Объявляет — array* r = my_root.load(std::memory_order_acquire);
248 Вызывает call_itt_notify(acquired,r)
249 Если ( !r || c > r->size()/2 )
250   Объявляет — std::size_t s = r ? r->lg_size : 2;
251   Цикл с условием — while( c > std::size_t(1)<<(s-1) )
251     Операция — ++s
252   Объявляет — array* a = allocate(s);
253   Цикл — for(;;)
254     Записывает в a->next значение r
255     Вызывает call_itt_notify(releasing,a)
256     Объявляет — array* new_r = r;
257     Если ( my_root.compare_exchange_strong(new_r, a) )
257       Выходит из ближайшего цикла или switch — break;
258     Вызывает call_itt_notify(acquired, new_r)
259     Вызывает __TBB_ASSERT(new_r != nullptr, nullptr)
260     Если ( new_r->lg_size >= s )
262       Вызывает deallocate(a)
263       Выходит из ближайшего цикла или switch — break;
265     Записывает в r значение new_r
269 Операция — insert: // Whether a slot has been found in an older table, or if it has been inserted at this level, // it has already been accounted for in the total. Guaranteed to be room for it, and it is // not present, so search for empty slot and use it. array* ir = my_root.load(std::memory_order_acquire);
274 Вызывает call_itt_notify(acquired, ir)
275 Объявляет — std::size_t mask = ir->mask();
276 Цикл — for(std::size_t i = ir->start(h);; i = (i+1)&mask)
277   Объявляет — slot& s = ir->at(i);
278   Если ( s.empty() )
279     Если ( s.claim(k) )
280       Записывает в s.ptr значение found
281       Возвращает found
```

<a id="sym-1833625"></a>

## tbb::detail::d1::ets_base::create_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 294 · function

```
void tbb::detail::d1::ets_base::create_key()
```

AST · строки 294–294

```
294 Записывает в my_key значение FlsAlloc(nullptr)
```

<a id="sym-1833626"></a>

## tbb::detail::d1::ets_base::destroy_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 295 · function

```
void tbb::detail::d1::ets_base::destroy_key()
```

Передаёт управление FlsFree с аргументами my_key. Сам вызов записан как отдельная инструкция.

AST · строки 295–295

```
295 Вызывает FlsFree(my_key)
```

<a id="sym-1833627"></a>

## tbb::detail::d1::ets_base::set_tls

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 296 · function

```
void tbb::detail::d1::ets_base::set_tls(void * value)
```

AST · строки 296–296

```
296 Вызывает FlsSetValue(my_key, (LPVOID)value)
```

<a id="sym-1833628"></a>

## tbb::detail::d1::ets_base::get_tls

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 297 · function

```
void * tbb::detail::d1::ets_base::get_tls()
```

AST · строки 297–297

```
297 Возвращает (void *)FlsGetValue(my_key)
```

<a id="sym-1833629"></a>

## tbb::detail::d1::ets_base::create_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 300 · function

```
void tbb::detail::d1::ets_base::create_key()
```

AST · строки 300–300

```
300 Записывает в my_key значение TlsAlloc()
```

<a id="sym-1833630"></a>

## tbb::detail::d1::ets_base::destroy_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 301 · function

```
void tbb::detail::d1::ets_base::destroy_key()
```

Передаёт управление TlsFree с аргументами my_key. Сам вызов записан как отдельная инструкция.

AST · строки 301–301

```
301 Вызывает TlsFree(my_key)
```

<a id="sym-1833631"></a>

## tbb::detail::d1::ets_base::set_tls

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 302 · function

```
void tbb::detail::d1::ets_base::set_tls(void * value)
```

AST · строки 302–302

```
302 Вызывает TlsSetValue(my_key, (LPVOID)value)
```

<a id="sym-1833632"></a>

## tbb::detail::d1::ets_base::get_tls

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 303 · function

```
void * tbb::detail::d1::ets_base::get_tls()
```

AST · строки 303–303

```
303 Возвращает (void *)TlsGetValue(my_key)
```

<a id="sym-1833633"></a>

## tbb::detail::d1::ets_base::create_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 307 · function

```
void tbb::detail::d1::ets_base::create_key()
```

Передаёт управление pthread_key_create с аргументами &my_key, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 307–307

```
307 Вызывает pthread_key_create(&my_key, nullptr)
```

<a id="sym-1833634"></a>

## tbb::detail::d1::ets_base::destroy_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 308 · function

```
void tbb::detail::d1::ets_base::destroy_key()
```

Передаёт управление pthread_key_delete с аргументами my_key. Сам вызов записан как отдельная инструкция.

AST · строки 308–308

```
308 Вызывает pthread_key_delete(my_key)
```

<a id="sym-1833635"></a>

## tbb::detail::d1::ets_base::set_tls

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 309 · function

```
void tbb::detail::d1::ets_base::set_tls(void * value) const
```

Передаёт управление pthread_setspecific с аргументами my_key, value. Сам вызов записан как отдельная инструкция.

AST · строки 309–309

```
309 Вызывает pthread_setspecific(my_key, value)
```

<a id="sym-1833636"></a>

## tbb::detail::d1::ets_base::get_tls

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 310 · function

```
void * tbb::detail::d1::ets_base::get_tls() const
```

Возвращает результат pthread_getspecific с аргументами my_key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает pthread_getspecific(my_key)
```

<a id="sym-1833637"></a>

## tbb::detail::d1::ets_base::create_local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 313 · prototype

```
void * tbb::detail::d1::ets_base::create_local()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833638"></a>

## tbb::detail::d1::ets_base::create_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 314 · prototype

```
void * tbb::detail::d1::ets_base::create_array(std::size_t _size)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833639"></a>

## tbb::detail::d1::ets_base::free_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 315 · prototype

```
void tbb::detail::d1::ets_base::free_array(void * ptr,std::size_t _size)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833640"></a>

## tbb::detail::d1::ets_base::ets_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 317 · function

```
tbb::detail::d1::ets_base::ets_base()
```

Передаёт управление create_key без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–317

```
317 Вызывает create_key()
```

<a id="sym-1833641"></a>

## tbb::detail::d1::ets_base::~ets_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 318 · function

```
tbb::detail::d1::ets_base::~ets_base()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef __TBB_enumerable_thread_specific_H
```

Передаёт управление destroy_key без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–318

```
318 Вызывает destroy_key()
```

<a id="sym-1833642"></a>

## tbb::detail::d1::ets_base::table_lookup

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 319 · function

```
void * tbb::detail::d1::ets_base::table_lookup(bool & exists)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef __TBB_enumerable_thread_specific_H
```

AST · строки 319–328

```
320 Объявляет — void* found = get_tls();
321 Если ( found )
322   Записывает в exists значение true
323 Иначе
324   Записывает в found значение super::table_lookup(exists)
325   Вызывает set_tls(found)
327 Возвращает found
```

<a id="sym-1833643"></a>

## tbb::detail::d1::ets_base::table_clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 329 · function

```
void tbb::detail::d1::ets_base::table_clear()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef __TBB_enumerable_thread_specific_H
```

AST · строки 329–333

```
330 Вызывает destroy_key()
331 Вызывает create_key()
332 Вызывает super::table_clear()
```

<a id="sym-1833644"></a>

## tbb::detail::d1::ets_base::table_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 334 · function

```
void tbb::detail::d1::ets_base::table_swap(ets_base & other)
```

AST · строки 334–339

```
335 Объявляет — using std::swap;
336 Вызывает __TBB_ASSERT(this!=&other, "Don't swap an instance with itself")
337 Вызывает swap(my_key, other.my_key)
338 Вызывает super::table_swap(other)
```

<a id="sym-1833645"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::enumerable_thread_specific_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 375 · function

```
tbb::detail::d1::enumerable_thread_specific_iterator::enumerable_thread_specific_iterator(const Container & container,typename Container::size_type index)
```

AST · строки 375–376

```
375 Инициализирует — : my_container(&const_cast<Container &>(container)), my_index(index), my_value(nullptr)
376 Пустое тело функции.
```

<a id="sym-1833646"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::enumerable_thread_specific_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 379 · function

```
tbb::detail::d1::enumerable_thread_specific_iterator::enumerable_thread_specific_iterator()
```

AST · строки 379–379

```
379 Инициализирует — : my_container(nullptr), my_index(0), my_value(nullptr)
379 Пустое тело функции.
```

<a id="sym-1833647"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::enumerable_thread_specific_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 382 · function

```
tbb::detail::d1::enumerable_thread_specific_iterator::enumerable_thread_specific_iterator(const enumerable_thread_specific_iterator<Container,U> & other)
```

AST · строки 382–383

```
382 Инициализирует — : my_container( other.my_container ), my_index( other.my_index), my_value( const_cast<Value *>(other.my_value) )
383 Пустое тело функции.
```

<a id="sym-1833648"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator +

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 385 · function

```
enumerable_thread_specific_iterator tbb::detail::d1::enumerable_thread_specific_iterator::operator +(std::ptrdiff_t offset) const
```

Возвращает результат enumerable_thread_specific_iterator с аргументами *my_container, my_index + offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–387

```
386 Возвращает enumerable_thread_specific_iterator(*my_container, my_index + offset)
```

<a id="sym-1833649"></a>

## tbb::detail::d1::operator +

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 389 · function

```
enumerable_thread_specific_iterator tbb::detail::d1::operator +(std::ptrdiff_t offset,enumerable_thread_specific_iterator v)
```

Возвращает результат enumerable_thread_specific_iterator с аргументами *v.my_container, v.my_index + offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–391

```
390 Возвращает enumerable_thread_specific_iterator(*v.my_container, v.my_index + offset)
```

<a id="sym-1833650"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator +=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 393 · function

```
enumerable_thread_specific_iterator & tbb::detail::d1::enumerable_thread_specific_iterator::operator +=(std::ptrdiff_t offset)
```

Границы Ctags · строки 393–397

```
394 Обновляет my_index операцией += с offset
395 Записывает в my_value значение nullptr
396 Возвращает *this
```

<a id="sym-1833651"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator -

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 399 · function

```
enumerable_thread_specific_iterator tbb::detail::d1::enumerable_thread_specific_iterator::operator -(std::ptrdiff_t offset) const
```

Возвращает результат enumerable_thread_specific_iterator с аргументами  *my_container, my_index-offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–401

```
400 Возвращает enumerable_thread_specific_iterator( *my_container, my_index-offset )
```

<a id="sym-1833652"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator -=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 403 · function

```
enumerable_thread_specific_iterator & tbb::detail::d1::enumerable_thread_specific_iterator::operator -=(std::ptrdiff_t offset)
```

Границы Ctags · строки 403–407

```
404 Обновляет my_index операцией -= с offset
405 Записывает в my_value значение nullptr
406 Возвращает *this
```

<a id="sym-1833653"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 409 · function

```
Value & tbb::detail::d1::enumerable_thread_specific_iterator::operator *() const
```

Границы Ctags · строки 409–416

```
410 Объявляет — Value* value = my_value;
411 Если ( !value )
412   Записывает в value значение my_value = (*my_container)[my_index].value()
414 Вызывает __TBB_ASSERT( value==(*my_container)[my_index].value(), "corrupt cache" )
415 Возвращает *value
```

<a id="sym-1833654"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 418 · function

```
Value & tbb::detail::d1::enumerable_thread_specific_iterator::operator [](std::ptrdiff_t k) const
```

Границы Ctags · строки 418–420

```
419 Возвращает *(*my_container)[my_index + k].value()
```

<a id="sym-1833655"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 422 · function

```
Value * tbb::detail::d1::enumerable_thread_specific_iterator::operator ->() const
```

AST с фрагментами · строки 422–422

```
422 Возвращает &operator*()
```

<a id="sym-1833656"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 424 · function

```
enumerable_thread_specific_iterator & tbb::detail::d1::enumerable_thread_specific_iterator::operator ++()
```

Границы Ctags · строки 424–428

```
425 Операция — ++my_index
426 Записывает в my_value значение nullptr
427 Возвращает *this
```

<a id="sym-1833657"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator --

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 430 · function

```
enumerable_thread_specific_iterator & tbb::detail::d1::enumerable_thread_specific_iterator::operator --()
```

Границы Ctags · строки 430–434

```
431 Операция — --my_index
432 Записывает в my_value значение nullptr
433 Возвращает *this
```

<a id="sym-1833658"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 437 · function

```
enumerable_thread_specific_iterator tbb::detail::d1::enumerable_thread_specific_iterator::operator ++(int)
```

AST · строки 437–442

```
438 Объявляет — enumerable_thread_specific_iterator result = *this;
439 Операция — ++my_index
440 Записывает в my_value значение nullptr
441 Возвращает result
```

<a id="sym-1833659"></a>

## tbb::detail::d1::enumerable_thread_specific_iterator::operator --

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 445 · function

```
enumerable_thread_specific_iterator tbb::detail::d1::enumerable_thread_specific_iterator::operator --(int)
```

AST · строки 445–450

```
446 Объявляет — enumerable_thread_specific_iterator result = *this;
447 Операция — --my_index
448 Записывает в my_value значение nullptr
449 Возвращает result
```

<a id="sym-1833660"></a>

## tbb::detail::d1::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 454 · function

```
bool tbb::detail::d1::operator ==(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

AST · строки 454–457

```
456 Возвращает i.my_index == j.my_index && i.my_container == j.my_container
```

<a id="sym-1833661"></a>

## tbb::detail::d1::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 460 · function

```
bool tbb::detail::d1::operator !=(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

AST · строки 460–463

```
462 Возвращает !(i==j)
```

<a id="sym-1833662"></a>

## tbb::detail::d1::operator <

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 466 · function

```
bool tbb::detail::d1::operator <(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

Результат определяет оператор < для левого операнда i.my_index и правого операнда j.my_index.

AST · строки 466–469

```
468 Возвращает i.my_index<j.my_index
```

<a id="sym-1833663"></a>

## tbb::detail::d1::operator >

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 472 · function

```
bool tbb::detail::d1::operator >(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

Результат определяет оператор < для левого операнда j и правого операнда i.

AST · строки 472–475

```
474 Возвращает j<i
```

<a id="sym-1833664"></a>

## tbb::detail::d1::operator >=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 478 · function

```
bool tbb::detail::d1::operator >=(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

AST · строки 478–481

```
480 Возвращает !(i<j)
```

<a id="sym-1833665"></a>

## tbb::detail::d1::operator <=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 484 · function

```
bool tbb::detail::d1::operator <=(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

AST · строки 484–487

```
486 Возвращает !(j<i)
```

<a id="sym-1833666"></a>

## tbb::detail::d1::operator -

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 490 · function

```
std::ptrdiff_t tbb::detail::d1::operator -(const enumerable_thread_specific_iterator<Container,T> & i,const enumerable_thread_specific_iterator<Container,U> & j)
```

AST · строки 490–493

```
492 Возвращает i.my_index-j.my_index
```

<a id="sym-1833667"></a>

## tbb::detail::d1::segmented_iterator::segmented_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 508 · function

```
tbb::detail::d1::segmented_iterator::segmented_iterator()
```

Выполняет присваивание my_segcont из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–508

```
508 Записывает в my_segcont значение nullptr
```

<a id="sym-1833668"></a>

## tbb::detail::d1::segmented_iterator::segmented_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 510 · function

```
tbb::detail::d1::segmented_iterator::segmented_iterator(const SegmentedContainer & _segmented_container)
```

AST · строки 510–512

```
510 Инициализирует — : my_segcont(const_cast<SegmentedContainer*>(&_segmented_container)), outer_iter(my_segcont->end())
512 Пустое тело функции.
```

<a id="sym-1833669"></a>

## tbb::detail::d1::segmented_iterator::~segmented_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 514 · function

```
tbb::detail::d1::segmented_iterator::~segmented_iterator()
```

AST · строки 514–514

```
514 Пустое тело функции.
```

<a id="sym-1833670"></a>

## tbb::detail::d1::segmented_iterator::segmented_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 531 · function

```
tbb::detail::d1::segmented_iterator::segmented_iterator(const segmented_iterator<SegmentedContainer,U> & other)
```

AST · строки 531–536

```
531 Инициализирует — : my_segcont(other.my_segcont), outer_iter(other.outer_iter), // can we assign a default-constructed iterator to inner if we're at the end? inner_iter(other.inner_iter)
536 Пустое тело функции.
```

<a id="sym-1833671"></a>

## tbb::detail::d1::segmented_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 540 · function

```
segmented_iterator & tbb::detail::d1::segmented_iterator::operator =(const segmented_iterator<SegmentedContainer,U> & other)
```

Границы Ctags · строки 540–545

```
541 Записывает в my_segcont значение other.my_segcont
542 Записывает в outer_iter значение other.outer_iter
543 Если (outer_iter != my_segcont->end())
543   Записывает в inner_iter значение other.inner_iter
544 Возвращает *this
```

<a id="sym-1833672"></a>

## tbb::detail::d1::segmented_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 550 · function

```
segmented_iterator & tbb::detail::d1::segmented_iterator::operator =(const outer_iterator & new_outer_iter)
```

Границы Ctags · строки 550–560

```
551 Вызывает __TBB_ASSERT(my_segcont != nullptr, nullptr)
553 Цикл — for(outer_iter = new_outer_iter ;outer_iter!=my_segcont->end(); ++outer_iter)
554   Если ( !outer_iter->empty() )
555     Записывает в inner_iter значение outer_iter->begin()
556     Выходит из ближайшего цикла или switch — break;
559 Возвращает *this
```

<a id="sym-1833673"></a>

## tbb::detail::d1::segmented_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 563 · function

```
segmented_iterator & tbb::detail::d1::segmented_iterator::operator ++()
```

Границы Ctags · строки 563–566

```
564 Вызывает advance_me()
565 Возвращает *this
```

<a id="sym-1833674"></a>

## tbb::detail::d1::segmented_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 569 · function

```
segmented_iterator tbb::detail::d1::segmented_iterator::operator ++(int)
```

AST с фрагментами · строки 569–573

```
570 Объявляет — segmented_iterator tmp = *this;
571 Фрагмент с неоднозначным синтаксисом — operator++()
571 Операция — ;
572 Возвращает tmp
```

<a id="sym-1833675"></a>

## tbb::detail::d1::segmented_iterator::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 575 · function

```
bool tbb::detail::d1::segmented_iterator::operator ==(const outer_iterator & other_outer) const
```

AST · строки 575–579

```
576 Вызывает __TBB_ASSERT(my_segcont != nullptr, nullptr)
577 Возвращает (outer_iter == other_outer && (outer_iter == my_segcont->end() || inner_iter == outer_iter->begin()))
```

<a id="sym-1833676"></a>

## tbb::detail::d1::segmented_iterator::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 581 · function

```
bool tbb::detail::d1::segmented_iterator::operator !=(const outer_iterator & other_outer) const
```

AST · строки 581–584

```
582 Возвращает !operator==(other_outer)
```

<a id="sym-1833677"></a>

## tbb::detail::d1::segmented_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 587 · function

```
reference tbb::detail::d1::segmented_iterator::operator *() const
```

AST · строки 587–592

```
588 Вызывает __TBB_ASSERT(my_segcont != nullptr, nullptr)
589 Вызывает __TBB_ASSERT(outer_iter != my_segcont->end(), "Dereferencing a pointer at end of container")
590 Вызывает __TBB_ASSERT(inner_iter != outer_iter->end(), nullptr)
591 Возвращает *inner_iter
```

<a id="sym-1833678"></a>

## tbb::detail::d1::segmented_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 595 · function

```
pointer tbb::detail::d1::segmented_iterator::operator ->() const
```

AST с фрагментами · строки 595–595

```
595 Возвращает &operator*()
```

<a id="sym-1833679"></a>

## tbb::detail::d1::segmented_iterator::advance_me

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 602 · function

```
void tbb::detail::d1::segmented_iterator::advance_me()
```

AST · строки 602–610

```
603 Вызывает __TBB_ASSERT(my_segcont != nullptr, nullptr)
604 Вызывает __TBB_ASSERT(outer_iter != my_segcont->end(), nullptr)
605 Вызывает __TBB_ASSERT(inner_iter != outer_iter->end(), nullptr)
606 Операция — ++inner_iter
607 Цикл с условием — while(inner_iter == outer_iter->end() && ++outer_iter != my_segcont->end())
608   Записывает в inner_iter значение outer_iter->begin()
```

<a id="sym-1833680"></a>

## tbb::detail::d1::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 614 · function

```
bool tbb::detail::d1::operator ==(const segmented_iterator<SegmentedContainer,T> & i,const segmented_iterator<SegmentedContainer,U> & j)
```

AST · строки 614–621

```
616 Если (i.my_segcont != j.my_segcont)
616   Возвращает false
617 Если (i.my_segcont == nullptr)
617   Возвращает true
618 Если (i.outer_iter != j.outer_iter)
618   Возвращает false
619 Если (i.outer_iter == i.my_segcont->end())
619   Возвращает true
620 Возвращает i.inner_iter == j.inner_iter
```

<a id="sym-1833681"></a>

## tbb::detail::d1::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 625 · function

```
bool tbb::detail::d1::operator !=(const segmented_iterator<SegmentedContainer,T> & i,const segmented_iterator<SegmentedContainer,U> & j)
```

AST · строки 625–628

```
627 Возвращает !(i==j)
```

<a id="sym-1833682"></a>

## tbb::detail::d1::construct_by_default::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 632 · function

```
void tbb::detail::d1::construct_by_default::construct(void * where)
```

AST · строки 632–632

```
632 Операция — new(where) T()
```

<a id="sym-1833683"></a>

## tbb::detail::d1::construct_by_default::construct_by_default

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 633 · function

```
tbb::detail::d1::construct_by_default::construct_by_default(int)
```

AST · строки 633–633

```
633 Пустое тело функции.
```

<a id="sym-1833684"></a>

## tbb::detail::d1::construct_by_exemplar::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 639 · function

```
void tbb::detail::d1::construct_by_exemplar::construct(void * where)
```

AST · строки 639–639

```
639 Операция — new(where) T(exemplar)
```

<a id="sym-1833685"></a>

## tbb::detail::d1::construct_by_exemplar::construct_by_exemplar

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 640 · function

```
tbb::detail::d1::construct_by_exemplar::construct_by_exemplar(const T & t)
```

AST · строки 640–640

```
640 Инициализирует — : exemplar(t)
640 Пустое тело функции.
```

<a id="sym-1833686"></a>

## tbb::detail::d1::construct_by_exemplar::construct_by_exemplar

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 641 · function

```
tbb::detail::d1::construct_by_exemplar::construct_by_exemplar(T && t)
```

AST · строки 641–641

```
641 Инициализирует — : exemplar(std::move(t))
641 Пустое тело функции.
```

<a id="sym-1833687"></a>

## tbb::detail::d1::construct_by_finit::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 647 · function

```
void tbb::detail::d1::construct_by_finit::construct(void * where)
```

AST · строки 647–647

```
647 Операция — new(where) T(f())
```

<a id="sym-1833688"></a>

## tbb::detail::d1::construct_by_finit::construct_by_finit

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 648 · function

```
tbb::detail::d1::construct_by_finit::construct_by_finit(Finit && f_)
```

AST · строки 648–648

```
648 Инициализирует — : f(std::move(f_))
648 Пустое тело функции.
```

<a id="sym-1833689"></a>

## tbb::detail::d1::construct_by_args::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 654 · function

```
void tbb::detail::d1::construct_by_args::construct(void * where)
```

AST · строки 654–658

```
655 Вызывает call( [where](const typename std::decay<P>::type&... args ){ new(where) T(args...); }, pack )
```

<a id="sym-1833690"></a>

## tbb::detail::d1::construct_by_args::construct::__anon6c76e47f0102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 655 · function

```
tbb::detail::d1::construct_by_args::construct::__anon6c76e47f0102(const typename std::decay<P>::type&... args )
```

Лямбда AST · строки 655–657

```
655 Захват лямбды — [where]
656 Операция — new(where) T(args...)
```

<a id="sym-1833691"></a>

## tbb::detail::d1::construct_by_args::construct_by_args

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 659 · function

```
tbb::detail::d1::construct_by_args::construct_by_args(P &&...args)
```

AST · строки 659–659

```
659 Инициализирует — : pack(std::forward<P>(args)...)
659 Пустое тело функции.
```

<a id="sym-1833692"></a>

## tbb::detail::d1::callback_base::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 667 · prototype

```
callback_base * tbb::detail::d1::callback_base::clone() const
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833693"></a>

## tbb::detail::d1::callback_base::destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 669 · prototype

```
void tbb::detail::d1::callback_base::destroy()
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833694"></a>

## tbb::detail::d1::callback_base::~callback_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 671 · function

```
tbb::detail::d1::callback_base::~callback_base()
```

AST · строки 671–671

```
671 Пустое тело функции.
```

<a id="sym-1833695"></a>

## tbb::detail::d1::callback_base::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 673 · prototype

```
void tbb::detail::d1::callback_base::construct(void * where)
```

Явное объявление · строки 673–673

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833696"></a>

## tbb::detail::d1::callback_leaf::callback_leaf

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 678 · function

```
tbb::detail::d1::callback_leaf::callback_leaf(P &&...params)
```

AST · строки 678–678

```
678 Инициализирует — : Constructor(std::forward<P>(params)...)
678 Пустое тело функции.
```

<a id="sym-1833697"></a>

## tbb::detail::d1::callback_leaf::clone

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 682 · function

```
callback_base * tbb::detail::d1::callback_leaf::clone() const
```

Возвращает результат make с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–684

```
683 Возвращает make(*this)
```

<a id="sym-1833698"></a>

## tbb::detail::d1::callback_leaf::destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 686 · function

```
void tbb::detail::d1::callback_leaf::destroy()
```

AST · строки 686–690

```
687 Объявляет — my_allocator_type alloc;
688 Вызывает tbb::detail::allocator_traits<my_allocator_type>::destroy(alloc, this)
689 Вызывает tbb::detail::allocator_traits<my_allocator_type>::deallocate(alloc, this, 1)
```

<a id="sym-1833699"></a>

## tbb::detail::d1::callback_leaf::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 692 · function

```
void tbb::detail::d1::callback_leaf::construct(void * where)
```

Передаёт управление Constructor::construct с аргументами where. Сам вызов записан как отдельная инструкция.

AST · строки 692–694

```
693 Вызывает Constructor::construct(where)
```

<a id="sym-1833700"></a>

## tbb::detail::d1::callback_leaf::make

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 698 · function

```
callback_base * tbb::detail::d1::callback_leaf::make(P &&...params)
```

AST · строки 698–701

```
699 Объявляет — void* where = my_allocator_type().allocate(1);
700 Возвращает new(where) callback_leaf( std::forward<P>(params)... )
```

<a id="sym-1833701"></a>

## tbb::detail::d1::ets_element::ets_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 717 · function

```
tbb::detail::d1::ets_element::ets_element()
```

Выполняет присваивание is_built из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 717–717

```
717 Записывает в is_built значение false
```

<a id="sym-1833702"></a>

## tbb::detail::d1::ets_element::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 718 · function

```
U * tbb::detail::d1::ets_element::value()
```

Возвращает результат my_space.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–718

```
718 Возвращает my_space.begin()
```

<a id="sym-1833703"></a>

## tbb::detail::d1::ets_element::value_committed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 719 · function

```
U * tbb::detail::d1::ets_element::value_committed()
```

AST · строки 719–719

```
719 Записывает в is_built значение true
719 Возвращает my_space.begin()
```

<a id="sym-1833704"></a>

## tbb::detail::d1::ets_element::~ets_element

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 720 · function

```
tbb::detail::d1::ets_element::~ets_element()
```

AST · строки 720–725

```
721 Если (is_built)
722   Вызывает my_space.begin()->~U()
723   Записывает в is_built значение false
```

<a id="sym-1833705"></a>

## tbb::detail::d1::enumerable_thread_specific::generic_range_type::generic_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 777 · function

```
tbb::detail::d1::enumerable_thread_specific::generic_range_type::generic_range_type(I begin_,I end_,std::size_t grainsize_=1)
```

AST · строки 777–777

```
777 Инициализирует — : blocked_range<I>(begin_,end_,grainsize_)
777 Пустое тело функции.
```

<a id="sym-1833706"></a>

## tbb::detail::d1::enumerable_thread_specific::generic_range_type::generic_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 779 · function

```
tbb::detail::d1::enumerable_thread_specific::generic_range_type::generic_range_type(const generic_range_type<U> & r)
```

AST · строки 779–779

```
779 Инициализирует — : blocked_range<I>(r.begin(),r.end(),r.grainsize())
779 Пустое тело функции.
```

<a id="sym-1833707"></a>

## tbb::detail::d1::enumerable_thread_specific::generic_range_type::generic_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 780 · function

```
tbb::detail::d1::enumerable_thread_specific::generic_range_type::generic_range_type(generic_range_type & r,split)
```

AST · строки 780–780

```
780 Инициализирует — : blocked_range<I>(r,split())
780 Пустое тело функции.
```

<a id="sym-1833708"></a>

## tbb::detail::d1::enumerable_thread_specific::create_local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 794 · function

```
void * tbb::detail::d1::enumerable_thread_specific::create_local()
```

AST · строки 794–798

```
795 Объявляет — padded_element& lref = *my_locals.grow_by(1);
796 Вызывает my_construct_callback->construct(lref.value())
797 Возвращает lref.value_committed()
```

<a id="sym-1833709"></a>

## tbb::detail::d1::enumerable_thread_specific::create_local_by_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 800 · function

```
void * tbb::detail::d1::enumerable_thread_specific::create_local_by_copy(ets_base<ETS_key_type> & base,void * p)
```

AST · строки 800–805

```
801 Объявляет — enumerable_thread_specific& ets = static_cast<enumerable_thread_specific&>(base);
802 Объявляет — padded_element& lref = *ets.my_locals.grow_by(1);
803 Операция — new(lref.value()) T(*static_cast<T*>(p))
804 Возвращает lref.value_committed()
```

<a id="sym-1833710"></a>

## tbb::detail::d1::enumerable_thread_specific::create_local_by_move

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 807 · function

```
void * tbb::detail::d1::enumerable_thread_specific::create_local_by_move(ets_base<ETS_key_type> & base,void * p)
```

AST · строки 807–812

```
808 Объявляет — enumerable_thread_specific& ets = static_cast<enumerable_thread_specific&>(base);
809 Объявляет — padded_element& lref = *ets.my_locals.grow_by(1);
810 Операция — new(lref.value()) T(std::move(*static_cast<T*>(p)))
811 Возвращает lref.value_committed()
```

<a id="sym-1833711"></a>

## tbb::detail::d1::enumerable_thread_specific::create_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 817 · function

```
void * tbb::detail::d1::enumerable_thread_specific::create_array(std::size_t _size)
```

AST · строки 817–820

```
818 Объявляет — std::size_t nelements = (_size + sizeof(uintptr_t) -1) / sizeof(uintptr_t);
819 Возвращает array_allocator_type().allocate(nelements)
```

<a id="sym-1833712"></a>

## tbb::detail::d1::enumerable_thread_specific::free_array

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 822 · function

```
void tbb::detail::d1::enumerable_thread_specific::free_array(void * _ptr,std::size_t _size)
```

AST · строки 822–825

```
823 Объявляет — std::size_t nelements = (_size + sizeof(uintptr_t) -1) / sizeof(uintptr_t);
824 Вызывает array_allocator_type().deallocate( reinterpret_cast<uintptr_t *>(_ptr),nelements)
```

<a id="sym-1833713"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 849 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific()
```

AST · строки 849–851

```
849 Инициализирует — : my_construct_callback( callback_leaf<construct_by_default<T> >::make(/*dummy argument*/0) )
851 Пустое тело функции.
```

<a id="sym-1833714"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 855 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(Finit finit)
```

AST · строки 855–857

```
855 Инициализирует — : my_construct_callback( callback_leaf<construct_by_finit<T,Finit> >::make( std::move(finit) ) )
857 Пустое тело функции.
```

<a id="sym-1833715"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 860 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(const T & exemplar)
```

AST · строки 860–862

```
860 Инициализирует — : my_construct_callback( callback_leaf<construct_by_exemplar<T> >::make( exemplar ) )
862 Пустое тело функции.
```

<a id="sym-1833716"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 864 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(T && exemplar)
```

AST · строки 864–866

```
864 Инициализирует — : my_construct_callback( callback_leaf<construct_by_exemplar<T> >::make( std::move(exemplar) ) )
866 Пустое тело функции.
```

<a id="sym-1833717"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 874 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(P1 && arg1,P &&...args)
```

AST · строки 874–876

```
874 Инициализирует — : my_construct_callback( callback_leaf<construct_by_args<T,P1,P...> >::make( std::forward<P1>(arg1), std::forward<P>(args)... ) )
876 Пустое тело функции.
```

<a id="sym-1833718"></a>

## tbb::detail::d1::enumerable_thread_specific::~enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 879 · function

```
tbb::detail::d1::enumerable_thread_specific::~enumerable_thread_specific()
```

AST · строки 879–883

```
880 Если (my_construct_callback)
880   Вызывает my_construct_callback->destroy()
882 Вызывает this->ets_base<ETS_key_type>::table_clear()
```

<a id="sym-1833719"></a>

## tbb::detail::d1::enumerable_thread_specific::local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 886 · function

```
reference tbb::detail::d1::enumerable_thread_specific::local()
```

AST · строки 886–889

```
887 Объявляет — bool exists;
888 Возвращает local(exists)
```

<a id="sym-1833720"></a>

## tbb::detail::d1::enumerable_thread_specific::local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 892 · function

```
reference tbb::detail::d1::enumerable_thread_specific::local(bool & exists)
```

AST · строки 892–895

```
893 Объявляет — void* ptr = this->table_lookup(exists);
894 Возвращает *(T*)ptr
```

<a id="sym-1833721"></a>

## tbb::detail::d1::enumerable_thread_specific::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 898 · function

```
size_type tbb::detail::d1::enumerable_thread_specific::size() const
```

Возвращает результат my_locals.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–898

```
898 Возвращает my_locals.size()
```

<a id="sym-1833722"></a>

## tbb::detail::d1::enumerable_thread_specific::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 901 · function

```
bool tbb::detail::d1::enumerable_thread_specific::empty() const
```

Возвращает результат my_locals.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–901

```
901 Возвращает my_locals.empty()
```

<a id="sym-1833723"></a>

## tbb::detail::d1::enumerable_thread_specific::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 904 · function

```
iterator tbb::detail::d1::enumerable_thread_specific::begin()
```

Возвращает результат iterator с аргументами  my_locals, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–904

```
904 Возвращает iterator( my_locals, 0 )
```

<a id="sym-1833724"></a>

## tbb::detail::d1::enumerable_thread_specific::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 906 · function

```
iterator tbb::detail::d1::enumerable_thread_specific::end()
```

AST · строки 906–906

```
906 Возвращает iterator(my_locals, my_locals.size() )
```

<a id="sym-1833725"></a>

## tbb::detail::d1::enumerable_thread_specific::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 909 · function

```
const_iterator tbb::detail::d1::enumerable_thread_specific::begin() const
```

Возвращает результат const_iterator с аргументами my_locals, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–909

```
909 Возвращает const_iterator(my_locals, 0)
```

<a id="sym-1833726"></a>

## tbb::detail::d1::enumerable_thread_specific::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 912 · function

```
const_iterator tbb::detail::d1::enumerable_thread_specific::end() const
```

AST · строки 912–912

```
912 Возвращает const_iterator(my_locals, my_locals.size())
```

<a id="sym-1833727"></a>

## tbb::detail::d1::enumerable_thread_specific::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 915 · function

```
range_type tbb::detail::d1::enumerable_thread_specific::range(std::size_t grainsize=1)
```

AST · строки 915–915

```
915 Возвращает range_type( begin(), end(), grainsize )
```

<a id="sym-1833728"></a>

## tbb::detail::d1::enumerable_thread_specific::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 918 · function

```
const_range_type tbb::detail::d1::enumerable_thread_specific::range(std::size_t grainsize=1) const
```

AST · строки 918–918

```
918 Возвращает const_range_type( begin(), end(), grainsize )
```

<a id="sym-1833729"></a>

## tbb::detail::d1::enumerable_thread_specific::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 921 · function

```
void tbb::detail::d1::enumerable_thread_specific::clear()
```

AST · строки 921–925

```
922 Вызывает my_locals.clear()
923 Вызывает this->table_clear()
```

<a id="sym-1833730"></a>

## tbb::detail::d1::enumerable_thread_specific::internal_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 929 · function

```
void tbb::detail::d1::enumerable_thread_specific::internal_copy(const enumerable_thread_specific<T,A2,C2> & other)
```

AST · строки 929–937

```
931 Операция — static_assert( (is_compatible_ets<T, typename std::decay<decltype(other)>::type>::value), "is_compatible_ets fails" );
933 Записывает в my_construct_callback значение other.my_construct_callback->clone()
934 Вызывает __TBB_ASSERT(my_locals.size()==0, nullptr)
935 Вызывает my_locals.reserve(other.size())
936 Вызывает this->table_elementwise_copy( other, create_local_by_copy )
```

<a id="sym-1833731"></a>

## tbb::detail::d1::enumerable_thread_specific::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 939 · function

```
void tbb::detail::d1::enumerable_thread_specific::internal_swap(enumerable_thread_specific & other)
```

AST · строки 939–947

```
940 Объявляет — using std::swap;
941 Вызывает __TBB_ASSERT( this!=&other, nullptr)
942 Вызывает swap(my_construct_callback, other.my_construct_callback)
945 Вызывает swap(my_locals, other.my_locals)
946 Вызывает this->ets_base<ETS_key_type>::table_swap(other)
```

<a id="sym-1833732"></a>

## tbb::detail::d1::enumerable_thread_specific::internal_move

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 950 · function

```
void tbb::detail::d1::enumerable_thread_specific::internal_move(enumerable_thread_specific<T,A2,C2> && other)
```

AST · строки 950–957

```
951 Операция — static_assert( (is_compatible_ets<T, typename std::decay<decltype(other)>::type>::value), "is_compatible_ets fails" );
952 Записывает в my_construct_callback значение other.my_construct_callback
953 Записывает в other.my_construct_callback значение nullptr
954 Вызывает __TBB_ASSERT(my_locals.size()==0, nullptr)
955 Вызывает my_locals.reserve(other.size())
956 Вызывает this->table_elementwise_copy( other, create_local_by_move )
```

<a id="sym-1833733"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 960 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(const enumerable_thread_specific & other)
```

AST · строки 960–964

```
961 Инициализирует — : ets_base<ETS_key_type>()
963 Вызывает internal_copy(other)
```

<a id="sym-1833734"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 967 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(const enumerable_thread_specific<T,Alloc,Cachetype> & other)
```

Передаёт управление internal_copy с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 967–970

```
969 Вызывает internal_copy(other)
```

<a id="sym-1833735"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 972 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(enumerable_thread_specific && other)
```

AST · строки 972–976

```
972 Инициализирует — : my_construct_callback()
975 Вызывает internal_swap(other)
```

<a id="sym-1833736"></a>

## tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 979 · function

```
tbb::detail::d1::enumerable_thread_specific::enumerable_thread_specific(enumerable_thread_specific<T,Alloc,Cachetype> && other)
```

AST · строки 979–982

```
979 Инициализирует — : my_construct_callback()
981 Вызывает internal_move(std::move(other))
```

<a id="sym-1833737"></a>

## tbb::detail::d1::enumerable_thread_specific::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 984 · function

```
enumerable_thread_specific & tbb::detail::d1::enumerable_thread_specific::operator =(const enumerable_thread_specific & other)
```

Границы Ctags · строки 984–992

```
986 Если ( this != &other )
987   Вызывает this->clear()
988   Вызывает my_construct_callback->destroy()
989   Вызывает internal_copy( other )
991 Возвращает *this
```

<a id="sym-1833738"></a>

## tbb::detail::d1::enumerable_thread_specific::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 995 · function

```
enumerable_thread_specific & tbb::detail::d1::enumerable_thread_specific::operator =(const enumerable_thread_specific<T,Alloc,Cachetype> & other)
```

Границы Ctags · строки 995–1002

```
997 Вызывает __TBB_ASSERT( static_cast<void*>(this)!=static_cast<const void*>(&other), nullptr)
998 Вызывает this->clear()
999 Вызывает my_construct_callback->destroy()
1000 Вызывает internal_copy(other)
1001 Возвращает *this
```

<a id="sym-1833739"></a>

## tbb::detail::d1::enumerable_thread_specific::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1004 · function

```
enumerable_thread_specific & tbb::detail::d1::enumerable_thread_specific::operator =(enumerable_thread_specific && other)
```

Границы Ctags · строки 1004–1011

```
1006 Если ( this != &other )
1008   Вызывает internal_swap(other)
1010 Возвращает *this
```

<a id="sym-1833740"></a>

## tbb::detail::d1::enumerable_thread_specific::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1014 · function

```
enumerable_thread_specific & tbb::detail::d1::enumerable_thread_specific::operator =(enumerable_thread_specific<T,Alloc,Cachetype> && other)
```

Границы Ctags · строки 1014–1021

```
1016 Вызывает __TBB_ASSERT( static_cast<void*>(this)!=static_cast<const void*>(&other), nullptr)
1017 Вызывает this->clear()
1018 Вызывает my_construct_callback->destroy()
1019 Вызывает internal_move(std::move(other))
1020 Возвращает *this
```

<a id="sym-1833741"></a>

## tbb::detail::d1::enumerable_thread_specific::combine

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1025 · function

```
T tbb::detail::d1::enumerable_thread_specific::combine(CombineFunc f_combine)
```

AST · строки 1025–1036

```
1026 Если (begin() == end())
1027   Объявляет — ets_element<T> location;
1028   Вызывает my_construct_callback->construct(location.value())
1029   Возвращает *location.value_committed()
1031 Объявляет — const_iterator ci = begin();
1032 Объявляет — T my_result = *ci;
1033 Цикл с условием — while(++ci != end())
1034   Записывает в my_result значение f_combine( my_result, *ci )
1035 Возвращает my_result
```

<a id="sym-1833742"></a>

## tbb::detail::d1::enumerable_thread_specific::combine_each

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1040 · function

```
void tbb::detail::d1::enumerable_thread_specific::combine_each(CombineFunc f_combine)
```

AST · строки 1040–1044

```
1041 Цикл — for(iterator ci = begin(); ci != end(); ++ci)
1042   Вызывает f_combine( *ci )
```

<a id="sym-1833743"></a>

## tbb::detail::d1::flattened2d::flattened2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1067 · function

```
tbb::detail::d1::flattened2d::flattened2d(const Container & c,typename Container::const_iterator b,typename Container::const_iterator e)
```

AST · строки 1067–1068

```
1067 Инициализирует — : my_container(const_cast<Container*>(&c)), my_begin(b), my_end(e)
1068 Пустое тело функции.
```

<a id="sym-1833744"></a>

## tbb::detail::d1::flattened2d::flattened2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1070 · function

```
tbb::detail::d1::flattened2d::flattened2d(const Container & c)
```

AST · строки 1070–1071

```
1070 Инициализирует — : my_container(const_cast<Container*>(&c)), my_begin(c.begin()), my_end(c.end())
1071 Пустое тело функции.
```

<a id="sym-1833745"></a>

## tbb::detail::d1::flattened2d::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1073 · function

```
iterator tbb::detail::d1::flattened2d::begin()
```

AST · строки 1073–1073

```
1073 Возвращает iterator(*my_container) = my_begin
```

<a id="sym-1833746"></a>

## tbb::detail::d1::flattened2d::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1074 · function

```
iterator tbb::detail::d1::flattened2d::end()
```

AST · строки 1074–1074

```
1074 Возвращает iterator(*my_container) = my_end
```

<a id="sym-1833747"></a>

## tbb::detail::d1::flattened2d::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1075 · function

```
const_iterator tbb::detail::d1::flattened2d::begin() const
```

AST · строки 1075–1075

```
1075 Возвращает const_iterator(*my_container) = my_begin
```

<a id="sym-1833748"></a>

## tbb::detail::d1::flattened2d::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1076 · function

```
const_iterator tbb::detail::d1::flattened2d::end() const
```

AST · строки 1076–1076

```
1076 Возвращает const_iterator(*my_container) = my_end
```

<a id="sym-1833749"></a>

## tbb::detail::d1::flattened2d::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1078 · function

```
size_type tbb::detail::d1::flattened2d::size() const
```

AST · строки 1078–1084

```
1079 Объявляет — size_type tot_size = 0;
1080 Цикл — for(typename Container::const_iterator i = my_begin; i != my_end; ++i)
1081   Обновляет tot_size операцией += с i->size()
1083 Возвращает tot_size
```

<a id="sym-1833750"></a>

## tbb::detail::d1::flatten2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1093 · function

```
flattened2d<Container> tbb::detail::d1::flatten2d(const Container & c,const typename Container::const_iterator b,const typename Container::const_iterator e)
```

AST · строки 1093–1095

```
1094 Возвращает flattened2d<Container>(c, b, e)
```

<a id="sym-1833751"></a>

## tbb::detail::d1::flatten2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/enumerable_thread_specific.h, строка 1098 · function

```
flattened2d<Container> tbb::detail::d1::flatten2d(const Container & c)
```

AST · строки 1098–1100

```
1099 Возвращает flattened2d<Container>(c)
```

<a id="sym-1833752"></a>

## tbb::detail::d2::order_tasks

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 169 · function

```
std::pair<graph_task *,graph_task * > tbb::detail::d2::order_tasks(graph_task * first,graph_task * second)
```

AST · строки 169–173

```
170 Если (second->priority > first->priority)
171   Возвращает std::make_pair(second, first)
172 Возвращает std::make_pair(first, second)
```

<a id="sym-1833753"></a>

## tbb::detail::d2::combine_tasks

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 176 · function

```
graph_task * tbb::detail::d2::combine_tasks(graph & g,graph_task * left,graph_task * right)
```

AST · строки 176–190

```
178 Если (right == nullptr)
178   Возвращает left
180 Если (left == nullptr)
180   Возвращает right
181 Если (left == SUCCESSFULLY_ENQUEUED)
181   Возвращает right
183 Если (right != SUCCESSFULLY_ENQUEUED)
185   Объявляет — auto tasks_pair = order_tasks(left, right);
186   Вызывает spawn_in_graph_arena(g, *tasks_pair.first)
187   Возвращает tasks_pair.second
189 Возвращает left
```

<a id="sym-1833754"></a>

## tbb::detail::d2::message_metainfo::message_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 197 · prototype

```
tbb::detail::d2::message_metainfo::message_metainfo()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1833755"></a>

## tbb::detail::d2::message_metainfo::message_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 199 · function

```
tbb::detail::d2::message_metainfo::message_metainfo(const waiters_type & waiters)
```

AST · строки 199–199

```
199 Инициализирует — : my_waiters(waiters)
199 Пустое тело функции.
```

<a id="sym-1833756"></a>

## tbb::detail::d2::message_metainfo::message_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 200 · function

```
tbb::detail::d2::message_metainfo::message_metainfo(waiters_type && waiters)
```

AST · строки 200–200

```
200 Инициализирует — : my_waiters(std::move(waiters))
200 Пустое тело функции.
```

<a id="sym-1833757"></a>

## tbb::detail::d2::message_metainfo::waiters

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 202 · function

```
const waiters_type & tbb::detail::d2::message_metainfo::waiters() const
```

Границы Ctags · строки 202–202

```
202 Возвращает my_waiters
```

<a id="sym-1833758"></a>

## tbb::detail::d2::message_metainfo::waiters

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 203 · function

```
waiters_type && tbb::detail::d2::message_metainfo::waiters()
```

Возвращает результат std::move с аргументами my_waiters. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–203

```
203 Возвращает std::move(my_waiters)
```

<a id="sym-1833759"></a>

## tbb::detail::d2::message_metainfo::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 205 · function

```
bool tbb::detail::d2::message_metainfo::empty() const
```

Возвращает результат my_waiters.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает my_waiters.empty()
```

<a id="sym-1833760"></a>

## tbb::detail::d2::message_metainfo::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 207 · function

```
void tbb::detail::d2::message_metainfo::merge(const message_metainfo & other)
```

AST · строки 207–212

```
209 Вызывает my_waiters.insert_after(my_waiters.before_begin(), other.waiters().begin(), other.waiters().end())
```

<a id="sym-1833761"></a>

## tbb::detail::d2::sender::~sender

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 227 · function

```
tbb::detail::d2::sender::~sender()
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1833762"></a>

## tbb::detail::d2::sender::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 230 · function

```
bool tbb::detail::d2::sender::try_get(T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1833763"></a>

## tbb::detail::d2::sender::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 233 · function

```
bool tbb::detail::d2::sender::try_get(T &,message_metainfo &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-1833764"></a>

## tbb::detail::d2::sender::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 237 · function

```
bool tbb::detail::d2::sender::try_reserve(T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–237

```
237 Возвращает false
```

<a id="sym-1833765"></a>

## tbb::detail::d2::sender::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 240 · function

```
bool tbb::detail::d2::sender::try_reserve(T &,message_metainfo &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–240

```
240 Возвращает false
```

<a id="sym-1833766"></a>

## tbb::detail::d2::sender::try_release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 244 · function

```
bool tbb::detail::d2::sender::try_release()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 244–244

```
244 Возвращает false
```

<a id="sym-1833767"></a>

## tbb::detail::d2::sender::try_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 247 · function

```
bool tbb::detail::d2::sender::try_consume()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 247–247

```
247 Возвращает false
```

<a id="sym-1833768"></a>

## tbb::detail::d2::sender::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 257 · prototype

```
bool tbb::detail::d2::sender::register_successor(successor_type & r)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833769"></a>

## tbb::detail::d2::sender::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 260 · prototype

```
bool tbb::detail::d2::sender::remove_successor(successor_type & r)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833770"></a>

## tbb::detail::d2::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 270 · function

```
bool tbb::detail::d2::register_successor(sender<C> & s,receiver<C> & r)
```

Возвращает результат s.register_successor с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–272

```
271 Возвращает s.register_successor(r)
```

<a id="sym-1833771"></a>

## tbb::detail::d2::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 275 · function

```
bool tbb::detail::d2::remove_successor(sender<C> & s,receiver<C> & r)
```

Возвращает результат s.remove_successor с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–277

```
276 Возвращает s.remove_successor(r)
```

<a id="sym-1833772"></a>

## tbb::detail::d2::receiver::internal_try_put

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 284 · function

```
bool tbb::detail::d2::receiver::internal_try_put(const T & t,TryPutTaskArgs &&...args)
```

AST · строки 284–289

```
285 Объявляет — graph_task* res = try_put_task(t, std::forward<TryPutTaskArgs>(args)...);
286 Если (!res)
286   Возвращает false
287 Если (res != SUCCESSFULLY_ENQUEUED)
287   Вызывает spawn_in_graph_arena(graph_reference(), *res)
288 Возвращает true
```

<a id="sym-1833773"></a>

## tbb::detail::d2::receiver::~receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 293 · function

```
tbb::detail::d2::receiver::~receiver()
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1833774"></a>

## tbb::detail::d2::receiver::try_put

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 296 · function

```
bool tbb::detail::d2::receiver::try_put(const T & t)
```

Возвращает результат internal_try_put с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–298

```
297 Возвращает internal_try_put(t)
```

<a id="sym-1833775"></a>

## tbb::detail::d2::receiver::try_put_and_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 302 · function

```
bool tbb::detail::d2::receiver::try_put_and_wait(const T & t)
```

AST · строки 302–312

```
304 Объявляет — d1::wait_context_vertex msg_wait_vertex{};
306 Объявляет — bool res = internal_try_put(t, message_metainfo{message_metainfo::waiters_type{&msg_wait_vertex}});
307 Если (res)
308   Вызывает __TBB_ASSERT(graph_reference().my_context != nullptr, "No wait_context associated with the Flow Graph")
309   Вызывает d1::wait(msg_wait_vertex.get_context(), *graph_reference().my_context)
311 Возвращает res
```

<a id="sym-1833776"></a>

## tbb::detail::d2::receiver::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 326 · prototype

```
graph_task * tbb::detail::d2::receiver::try_put_task(const T & t)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833777"></a>

## tbb::detail::d2::receiver::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 328 · prototype

```
graph_task * tbb::detail::d2::receiver::try_put_task(const T & t,const message_metainfo &)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833778"></a>

## tbb::detail::d2::receiver::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 330 · prototype

```
graph & tbb::detail::d2::receiver::graph_reference() const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833779"></a>

## tbb::detail::d2::receiver::is_continue_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 334 · function

```
bool tbb::detail::d2::receiver::is_continue_receiver()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 334–334

```
334 Возвращает false
```

<a id="sym-1833780"></a>

## tbb::detail::d2::receiver::priority

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 337 · function

```
node_priority_t tbb::detail::d2::receiver::priority() const
```

AST · строки 337–337

```
337 Возвращает no_priority
```

<a id="sym-1833781"></a>

## tbb::detail::d2::receiver::register_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 340 · function

```
bool tbb::detail::d2::receiver::register_predecessor(predecessor_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 340–340

```
340 Возвращает false
```

<a id="sym-1833782"></a>

## tbb::detail::d2::receiver::remove_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 343 · function

```
bool tbb::detail::d2::receiver::remove_predecessor(predecessor_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 343–343

```
343 Возвращает false
```

<a id="sym-1833783"></a>

## tbb::detail::d2::register_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 352 · function

```
bool tbb::detail::d2::register_predecessor(receiver<C> & r,sender<C> & s)
```

Возвращает результат r.register_predecessor с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–354

```
353 Возвращает r.register_predecessor(s)
```

<a id="sym-1833784"></a>

## tbb::detail::d2::remove_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 357 · function

```
bool tbb::detail::d2::remove_predecessor(receiver<C> & r,sender<C> & s)
```

Возвращает результат r.remove_predecessor с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–359

```
358 Возвращает r.remove_predecessor(s)
```

<a id="sym-1833785"></a>

## tbb::detail::d2::continue_receiver::continue_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 367 · function

```
tbb::detail::d2::continue_receiver::continue_receiver(int number_of_predecessors,node_priority_t a_priority)
```

AST · строки 367–371

```
368 Записывает в my_predecessor_count значение my_initial_predecessor_count = number_of_predecessors
369 Записывает в my_current_count значение 0
370 Записывает в my_priority значение a_priority
```

<a id="sym-1833786"></a>

## tbb::detail::d2::continue_receiver::continue_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 374 · function

```
tbb::detail::d2::continue_receiver::continue_receiver(const continue_receiver & src)
```

AST · строки 374–378

```
374 Инициализирует — : receiver<continue_msg>()
375 Записывает в my_predecessor_count значение my_initial_predecessor_count = src.my_initial_predecessor_count
376 Записывает в my_current_count значение 0
377 Записывает в my_priority значение src.my_priority
```

<a id="sym-1833787"></a>

## tbb::detail::d2::continue_receiver::register_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 381 · function

```
bool tbb::detail::d2::continue_receiver::register_predecessor(predecessor_type &)
```

AST · строки 381–385

```
382 Объявляет — spin_mutex::scoped_lock l(my_mutex);
383 Операция — ++my_predecessor_count
384 Возвращает true
```

<a id="sym-1833788"></a>

## tbb::detail::d2::continue_receiver::remove_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 391 · function

```
bool tbb::detail::d2::continue_receiver::remove_predecessor(predecessor_type &)
```

AST · строки 391–395

```
392 Объявляет — spin_mutex::scoped_lock l(my_mutex);
393 Операция — --my_predecessor_count
394 Возвращает true
```

<a id="sym-1833789"></a>

## tbb::detail::d2::continue_receiver::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 409 · function

```
graph_task * tbb::detail::d2::continue_receiver::try_put_task_impl(const input_type & __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 409–441

```
410 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
411   Объявляет — message_metainfo predecessor_metainfo;
414 Объявляет — spin_mutex::scoped_lock l(my_mutex);
415 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
417   Перебор — for (auto waiter : metainfo.waiters())
418     Вызывает waiter->reserve(1)
420   Вызывает my_current_metainfo.merge(metainfo)
422 Если ( ++my_current_count < my_predecessor_count )
423   Возвращает SUCCESSFULLY_ENQUEUED
424 Иначе
425   Записывает в my_current_count значение 0
426   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
427     Записывает в predecessor_metainfo значение my_current_metainfo
428     Записывает в my_current_metainfo значение message_metainfo{}
432 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
433   Объявляет — graph_task* res = execute(predecessor_metainfo);
434   Перебор — for (auto waiter : predecessor_metainfo.waiters())
435     Вызывает waiter->release(1)
437   Ветка препроцессора — #else
438     Объявляет — graph_task* res = execute();
440 Возвращает res? res : SUCCESSFULLY_ENQUEUED
```

<a id="sym-1833790"></a>

## tbb::detail::d2::continue_receiver::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 444 · function

```
graph_task * tbb::detail::d2::continue_receiver::try_put_task(const input_type & input)
```

AST с фрагментами · строки 444–446

```
445 Возвращает try_put_task_impl(input __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1833791"></a>

## tbb::detail::d2::continue_receiver::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 449 · function

```
graph_task * tbb::detail::d2::continue_receiver::try_put_task(const input_type & input,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами input, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–451

```
450 Возвращает try_put_task_impl(input, metainfo)
```

<a id="sym-1833792"></a>

## tbb::detail::d2::continue_receiver::reset_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 466 · function

```
void tbb::detail::d2::continue_receiver::reset_receiver(reset_flags f)
```

AST · строки 466–471

```
467 Записывает в my_current_count значение 0
468 Если (f & rf_clear_edges)
469   Записывает в my_predecessor_count значение my_initial_predecessor_count
```

<a id="sym-1833793"></a>

## tbb::detail::d2::continue_receiver::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 477 · prototype

```
graph_task * tbb::detail::d2::continue_receiver::execute(const message_metainfo & metainfo)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833794"></a>

## tbb::detail::d2::continue_receiver::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 479 · prototype

```
graph_task * tbb::detail::d2::continue_receiver::execute()
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1833795"></a>

## tbb::detail::d2::continue_receiver::is_continue_receiver

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 482 · function

```
bool tbb::detail::d2::continue_receiver::is_continue_receiver()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 482–482

```
482 Возвращает true
```

<a id="sym-1833796"></a>

## tbb::detail::d2::continue_receiver::priority

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 484 · function

```
node_priority_t tbb::detail::d2::continue_receiver::priority() const
```

AST · строки 484–484

```
484 Возвращает my_priority
```

<a id="sym-1833797"></a>

## tbb::detail::d2::key_from_message

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 489 · function

```
K tbb::detail::d2::key_from_message(const T & t)
```

Возвращает результат t.key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–491

```
490 Возвращает t.key()
```

<a id="sym-1833798"></a>

## tbb::detail::d2::graph_iterator::graph_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 512 · function

```
tbb::detail::d2::graph_iterator::graph_iterator(C * g,bool begin)
```

AST · строки 512–516

```
512 Инициализирует — : my_graph(g), current_node(nullptr)
514 Если (begin)
514   Записывает в current_node значение my_graph->my_nodes
```

<a id="sym-1833799"></a>

## tbb::detail::d2::graph_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 519 · function

```
graph_iterator<C,N>::reference tbb::detail::d2::graph_iterator::operator *() const
```

AST с фрагментами · строки 519–522

```
520 Вызывает __TBB_ASSERT(current_node, "graph_iterator at end")
521 Возвращает *operator->()
```

<a id="sym-1833800"></a>

## tbb::detail::d2::graph_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 525 · function

```
graph_iterator<C,N>::pointer tbb::detail::d2::graph_iterator::operator ->() const
```

AST · строки 525–527

```
526 Возвращает current_node
```

<a id="sym-1833801"></a>

## tbb::detail::d2::graph_iterator::internal_forward

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 530 · function

```
void tbb::detail::d2::graph_iterator::internal_forward()
```

AST · строки 530–532

```
531 Если (current_node)
531   Записывает в current_node значение current_node->next
```

<a id="sym-1833802"></a>

## tbb::detail::d2::graph::graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 535 · function

```
tbb::detail::d2::graph::graph()
```

AST · строки 535–543

```
535 Инициализирует — : my_wait_context_vertex(0), my_nodes(nullptr), my_nodes_last(nullptr), my_task_arena(nullptr)
536 Вызывает prepare_task_arena()
537 Записывает в own_context значение true
538 Записывает в cancelled значение false
539 Записывает в caught_exception значение false
540 Записывает в my_context значение new (r1::cache_aligned_allocate(sizeof(task_group_context))) task_group_context(FLOW_TASKS)
541 Вызывает fgt_graph(this)
542 Записывает в my_is_active значение true
```

<a id="sym-1833803"></a>

## tbb::detail::d2::graph::graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 545 · function

```
tbb::detail::d2::graph::graph(task_group_context & use_this_context)
```

AST · строки 545–553

```
545 Инициализирует — : my_wait_context_vertex(0), my_context(&use_this_context), my_nodes(nullptr), my_nodes_last(nullptr), my_task_arena(nullptr)
547 Вызывает prepare_task_arena()
548 Записывает в own_context значение false
549 Записывает в cancelled значение false
550 Записывает в caught_exception значение false
551 Вызывает fgt_graph(this)
552 Записывает в my_is_active значение true
```

<a id="sym-1833804"></a>

## tbb::detail::d2::graph::~graph

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 555 · function

```
tbb::detail::d2::graph::~graph()
```

AST · строки 555–562

```
556 Вызывает wait_for_all()
557 Если (own_context)
558   Вызывает my_context->~task_group_context()
559   Вызывает r1::cache_aligned_deallocate(my_context)
561 Операция — delete my_task_arena
```

<a id="sym-1833805"></a>

## tbb::detail::d2::graph::reserve_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 564 · function

```
void tbb::detail::d2::graph::reserve_wait()
```

AST · строки 564–567

```
565 Вызывает my_wait_context_vertex.reserve()
566 Вызывает fgt_reserve_wait(this)
```

<a id="sym-1833806"></a>

## tbb::detail::d2::graph::release_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 569 · function

```
void tbb::detail::d2::graph::release_wait()
```

AST · строки 569–572

```
570 Вызывает fgt_release_wait(this)
571 Вызывает my_wait_context_vertex.release()
```

<a id="sym-1833807"></a>

## tbb::detail::d2::graph::register_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 574 · function

```
void tbb::detail::d2::graph::register_node(graph_node * n)
```

AST · строки 574–583

```
575 Записывает в n->next значение nullptr
577 Объявляет — spin_mutex::scoped_lock lock(nodelist_mutex);
578 Записывает в n->prev значение my_nodes_last
579 Если (my_nodes_last)
579   Записывает в my_nodes_last->next значение n
580 Записывает в my_nodes_last значение n
581 Если (!my_nodes)
581   Записывает в my_nodes значение n
```

<a id="sym-1833808"></a>

## tbb::detail::d2::graph::remove_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 585 · function

```
void tbb::detail::d2::graph::remove_node(graph_node * n)
```

AST · строки 585–595

```
587 Объявляет — spin_mutex::scoped_lock lock(nodelist_mutex);
588 Вызывает __TBB_ASSERT(my_nodes && my_nodes_last, "graph::remove_node: Error: no registered nodes")
589 Если (n->prev)
589   Записывает в n->prev->next значение n->next
590 Если (n->next)
590   Записывает в n->next->prev значение n->prev
591 Если (my_nodes_last == n)
591   Записывает в my_nodes_last значение n->prev
592 Если (my_nodes == n)
592   Записывает в my_nodes значение n->next
594 Записывает в n->prev значение n->next = nullptr
```

<a id="sym-1833809"></a>

## tbb::detail::d2::graph::reset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 597 · function

```
void tbb::detail::d2::graph::reset(reset_flags f)
```

AST · строки 597–613

```
599 Вызывает deactivate_graph(*this)
601 Вызывает my_context->reset()
602 Записывает в cancelled значение false
603 Записывает в caught_exception значение false
605 Цикл — for(iterator ii = begin(); ii != end(); ++ii)
606   Объявляет — graph_node *my_p = &(*ii);
607   Вызывает my_p->reset_node(f)
611 Вызывает prepare_task_arena( /*reinit=*/true )
612 Вызывает activate_graph(*this)
```

<a id="sym-1833810"></a>

## tbb::detail::d2::graph::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 615 · function

```
void tbb::detail::d2::graph::cancel()
```

Передаёт управление my_context->cancel_group_execution без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 615–617

```
616 Вызывает my_context->cancel_group_execution()
```

<a id="sym-1833811"></a>

## tbb::detail::d2::graph::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 619 · function

```
graph::iterator tbb::detail::d2::graph::begin()
```

Возвращает результат iterator с аргументами this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает iterator(this, true)
```

<a id="sym-1833812"></a>

## tbb::detail::d2::graph::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 621 · function

```
graph::iterator tbb::detail::d2::graph::end()
```

Возвращает результат iterator с аргументами this, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает iterator(this, false)
```

<a id="sym-1833813"></a>

## tbb::detail::d2::graph::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 623 · function

```
graph::const_iterator tbb::detail::d2::graph::begin() const
```

Возвращает результат const_iterator с аргументами this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–623

```
623 Возвращает const_iterator(this, true)
```

<a id="sym-1833814"></a>

## tbb::detail::d2::graph::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 625 · function

```
graph::const_iterator tbb::detail::d2::graph::end() const
```

Возвращает результат const_iterator с аргументами this, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–625

```
625 Возвращает const_iterator(this, false)
```

<a id="sym-1833815"></a>

## tbb::detail::d2::graph::cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 627 · function

```
graph::const_iterator tbb::detail::d2::graph::cbegin() const
```

Возвращает результат const_iterator с аргументами this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–627

```
627 Возвращает const_iterator(this, true)
```

<a id="sym-1833816"></a>

## tbb::detail::d2::graph::cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 629 · function

```
graph::const_iterator tbb::detail::d2::graph::cend() const
```

Возвращает результат const_iterator с аргументами this, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–629

```
629 Возвращает const_iterator(this, false)
```

<a id="sym-1833817"></a>

## tbb::detail::d2::graph_node::graph_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 631 · function

```
tbb::detail::d2::graph_node::graph_node(graph & g)
```

AST · строки 631–633

```
631 Инициализирует — : my_graph(g)
632 Вызывает my_graph.register_node(this)
```

<a id="sym-1833818"></a>

## tbb::detail::d2::graph_node::~graph_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 635 · function

```
tbb::detail::d2::graph_node::~graph_node()
```

Передаёт управление my_graph.remove_node с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 635–637

```
636 Вызывает my_graph.remove_node(this)
```

<a id="sym-1833819"></a>

## tbb::detail::d2::input_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 659 · function

```
tbb::detail::d2::input_node::__TBB_requires(input_node_body<Body,Output>)
```

Границы Ctags · строки 659–668

```
666 Вызывает fgt_node_with_body(CODEPTR(), FLOW_INPUT_NODE, &this->my_graph, static_cast<sender<output_type> *>(this), this->my_body)
```

<a id="sym-1833820"></a>

## tbb::detail::d2::input_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 672 · function

```
tbb::detail::d2::input_node::__TBB_requires(input_node_body<Body,Output>)
```

Передаёт управление make_edges с аргументами *this, successors. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 672–677

```
676 Вызывает make_edges(*this, successors)
```

<a id="sym-1833821"></a>

## tbb::detail::d2::input_node::input_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 681 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::input_node::input_node(const input_node & src)
```

Границы Ctags · строки 681–689

```
687 Вызывает fgt_node_with_body(CODEPTR(), FLOW_INPUT_NODE, &this->my_graph, static_cast<sender<output_type> *>(this), this->my_body)
```

<a id="sym-1833822"></a>

## tbb::detail::d2::input_node::~input_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 692 · function

```
tbb::detail::d2::input_node::~input_node()
```

AST · строки 692–692

```
692 Операция — delete my_body
692 Операция — delete my_init_body
```

<a id="sym-1833823"></a>

## tbb::detail::d2::input_node::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 695 · function

```
bool tbb::detail::d2::input_node::register_successor(successor_type & r)
```

AST · строки 695–701

```
696 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
697 Вызывает my_successors.register_successor(r)
698 Если ( my_active )
699   Вызывает spawn_put()
700 Возвращает true
```

<a id="sym-1833824"></a>

## tbb::detail::d2::input_node::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 704 · function

```
bool tbb::detail::d2::input_node::remove_successor(successor_type & r)
```

AST · строки 704–708

```
705 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
706 Вызывает my_successors.remove_successor(r)
707 Возвращает true
```

<a id="sym-1833825"></a>

## tbb::detail::d2::input_node::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 711 · function

```
bool tbb::detail::d2::input_node::try_get(output_type & v)
```

AST · строки 711–726

```
712 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
713 Если ( my_reserved )
714   Возвращает false
716 Если ( my_has_cached_item )
717   Записывает в v значение my_cached_item
718   Записывает в my_has_cached_item значение false
719   Возвращает true
723 Если ( my_active )
724   Вызывает spawn_put()
725 Возвращает false
```

<a id="sym-1833826"></a>

## tbb::detail::d2::input_node::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 729 · function

```
bool tbb::detail::d2::input_node::try_reserve(output_type & v)
```

AST · строки 729–742

```
730 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
731 Если ( my_reserved )
732   Возвращает false
735 Если ( my_has_cached_item )
736   Записывает в v значение my_cached_item
737   Записывает в my_reserved значение true
738   Возвращает true
739 Иначе
740   Возвращает false
```

<a id="sym-1833827"></a>

## tbb::detail::d2::input_node::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 746 · function

```
bool tbb::detail::d2::input_node::try_reserve(output_type & v,message_metainfo &)
```

Возвращает результат try_reserve с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–748

```
747 Возвращает try_reserve(v)
```

<a id="sym-1833828"></a>

## tbb::detail::d2::input_node::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 750 · function

```
bool tbb::detail::d2::input_node::try_get(output_type & v,message_metainfo &)
```

Возвращает результат try_get с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–752

```
751 Возвращает try_get(v)
```

<a id="sym-1833829"></a>

## tbb::detail::d2::input_node::try_release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 758 · function

```
bool tbb::detail::d2::input_node::try_release()
```

AST · строки 758–765

```
759 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
760 Вызывает __TBB_ASSERT( my_reserved && my_has_cached_item, "releasing non-existent reservation" )
761 Записывает в my_reserved значение false
762 Если (!my_successors.empty())
763   Вызывает spawn_put()
764 Возвращает true
```

<a id="sym-1833830"></a>

## tbb::detail::d2::input_node::try_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 768 · function

```
bool tbb::detail::d2::input_node::try_consume()
```

AST · строки 768–777

```
769 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
770 Вызывает __TBB_ASSERT( my_reserved && my_has_cached_item, "consuming non-existent reservation" )
771 Записывает в my_reserved значение false
772 Записывает в my_has_cached_item значение false
773 Если ( !my_successors.empty() )
774   Вызывает spawn_put()
776 Возвращает true
```

<a id="sym-1833831"></a>

## tbb::detail::d2::input_node::activate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 780 · function

```
void tbb::detail::d2::input_node::activate()
```

AST · строки 780–785

```
781 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
782 Записывает в my_active значение true
783 Если (!my_successors.empty())
784   Вызывает spawn_put()
```

<a id="sym-1833832"></a>

## tbb::detail::d2::input_node::copy_function_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 788 · function

```
Body tbb::detail::d2::input_node::copy_function_object()
```

AST · строки 788–791

```
789 Объявляет — input_body<output_type> &body_ref = *this->my_body;
790 Возвращает dynamic_cast< input_body_leaf<output_type, Body> & >(body_ref).get_body()
```

<a id="sym-1833833"></a>

## tbb::detail::d2::input_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 796 · function

```
void tbb::detail::d2::input_node::reset_node(reset_flags f)
```

AST · строки 796–807

```
797 Записывает в my_active значение false
798 Записывает в my_reserved значение false
799 Записывает в my_has_cached_item значение false
801 Если (f & rf_clear_edges)
801   Вызывает my_successors.clear()
802 Если (f & rf_reset_bodies)
803   Объявляет — input_body<output_type> *tmp = my_init_body->clone();
804   Операция — delete my_body
805   Записывает в my_body значение tmp
```

<a id="sym-1833834"></a>

## tbb::detail::d2::input_node::try_reserve_apply_body

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 820 · function

```
bool tbb::detail::d2::input_node::try_reserve_apply_body(output_type & v)
```

AST · строки 820–842

```
821 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
822 Если ( my_reserved )
823   Возвращает false
825 Если ( !my_has_cached_item )
826   Объявляет — d1::flow_control control;
828   Вызывает fgt_begin_body( my_body )
830   Записывает в my_cached_item значение (*my_body)(control)
831   Записывает в my_has_cached_item значение !control.is_pipeline_stopped
833   Вызывает fgt_end_body( my_body )
835 Если ( my_has_cached_item )
836   Записывает в v значение my_cached_item
837   Записывает в my_reserved значение true
838   Возвращает true
839 Иначе
840   Возвращает false
```

<a id="sym-1833835"></a>

## tbb::detail::d2::input_node::create_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 844 · function

```
graph_task * tbb::detail::d2::input_node::create_put_task()
```

AST · строки 844–849

```
845 Объявляет — d1::small_object_allocator allocator{};
846 Операция — typedef input_node_task_bypass< input_node<output_type> > task_type;
847 Объявляет — graph_task* t = allocator.new_object<task_type>(my_graph, allocator, *this);
848 Возвращает t
```

<a id="sym-1833836"></a>

## tbb::detail::d2::input_node::spawn_put

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 852 · function

```
void tbb::detail::d2::input_node::spawn_put()
```

AST · строки 852–856

```
853 Если (is_graph_active(this->my_graph))
854   Вызывает spawn_in_graph_arena(this->my_graph, *create_put_task())
```

<a id="sym-1833837"></a>

## tbb::detail::d2::input_node::apply_body_bypass

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 860 · function

```
graph_task * tbb::detail::d2::input_node::apply_body_bypass()
```

AST · строки 860–871

```
861 Объявляет — output_type v;
862 Если ( !try_reserve_apply_body(v) )
863   Возвращает nullptr
865 Объявляет — graph_task *last_task = my_successors.try_put_task(v);
866 Если ( last_task )
867   Вызывает try_consume()
868 Иначе
869   Вызывает try_release()
870 Возвращает last_task
```

<a id="sym-1833838"></a>

## tbb::detail::d2::function_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 902 · function

```
tbb::detail::d2::function_node::__TBB_requires(function_node_body<Body,Input,Output>)
```

Границы Ctags · строки 902–909

```
907 Вызывает fgt_node_with_body( CODEPTR(), FLOW_FUNCTION_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this), this->my_body )
```

<a id="sym-1833839"></a>

## tbb::detail::d2::function_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 912 · function

```
tbb::detail::d2::function_node::__TBB_requires(function_node_body<Body,Input,Output>)
```

Границы Ctags · строки 912–914

```
914 Пустое тело функции.
```

<a id="sym-1833840"></a>

## tbb::detail::d2::function_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 918 · function

```
tbb::detail::d2::function_node::__TBB_requires(function_node_body<Body,Input,Output>)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 918–923

```
922 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833841"></a>

## tbb::detail::d2::function_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 926 · function

```
tbb::detail::d2::function_node::__TBB_requires(function_node_body<Body,Input,Output>)
```

Границы Ctags · строки 926–928

```
928 Пустое тело функции.
```

<a id="sym-1833842"></a>

## tbb::detail::d2::function_node::function_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 932 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::function_node::function_node(const function_node & src)
```

Границы Ctags · строки 932–938

```
936 Вызывает fgt_node_with_body( CODEPTR(), FLOW_FUNCTION_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this), this->my_body )
```

<a id="sym-1833843"></a>

## tbb::detail::d2::function_node::successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 946 · function

```
broadcast_cache<output_type> & tbb::detail::d2::function_node::successors()
```

Границы Ctags · строки 946–946

```
946 Возвращает fOutput_type::my_successors
```

<a id="sym-1833844"></a>

## tbb::detail::d2::function_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 948 · function

```
void tbb::detail::d2::function_node::reset_node(reset_flags f)
```

AST · строки 948–957

```
949 Вызывает input_impl_type::reset_function_input(f)
951 Если (f & rf_clear_edges)
952   Вызывает successors().clear()
953   Вызывает my_predecessors.clear()
955 Вызывает __TBB_ASSERT(!(f & rf_clear_edges) || successors().empty(), "function_node successors not empty")
956 Вызывает __TBB_ASSERT(this->my_predecessors.empty(), "function_node predecessors not empty")
```

<a id="sym-1833845"></a>

## tbb::detail::d2::multifunction_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 995 · function

```
tbb::detail::d2::multifunction_node::__TBB_requires(multifunction_node_body<Body,Input,output_ports_type>)
```

Границы Ctags · строки 995–1005

```
1000 Вызывает fgt_multioutput_node_with_body<N>( CODEPTR(), FLOW_MULTIFUNCTION_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), this->output_ports(), this->my_body )
```

<a id="sym-1833846"></a>

## tbb::detail::d2::multifunction_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1008 · function

```
tbb::detail::d2::multifunction_node::__TBB_requires(multifunction_node_body<Body,Input,output_ports_type>)
```

Границы Ctags · строки 1008–1010

```
1010 Пустое тело функции.
```

<a id="sym-1833847"></a>

## tbb::detail::d2::multifunction_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1014 · function

```
tbb::detail::d2::multifunction_node::__TBB_requires(multifunction_node_body<Body,Input,output_ports_type>)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1014–1019

```
1018 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833848"></a>

## tbb::detail::d2::multifunction_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1022 · function

```
tbb::detail::d2::multifunction_node::__TBB_requires(multifunction_node_body<Body,Input,output_ports_type>)
```

Границы Ctags · строки 1022–1024

```
1024 Пустое тело функции.
```

<a id="sym-1833849"></a>

## tbb::detail::d2::multifunction_node::multifunction_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1027 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::multifunction_node::multifunction_node(const multifunction_node & other)
```

Границы Ctags · строки 1027–1032

```
1029 Вызывает fgt_multioutput_node_with_body<N>( CODEPTR(), FLOW_MULTIFUNCTION_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), this->output_ports(), this->my_body )
```

<a id="sym-1833850"></a>

## tbb::detail::d2::multifunction_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1036 · function

```
void tbb::detail::d2::multifunction_node::reset_node(reset_flags f)
```

Передаёт управление input_impl_type::reset с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 1036–1036

```
1036 Вызывает input_impl_type::reset(f)
```

<a id="sym-1833851"></a>

## tbb::detail::d2::split_node::split_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1053 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::split_node::split_node(graph & g)
```

Границы Ctags · строки 1053–1059

```
1057 Вызывает fgt_multioutput_node<N>(CODEPTR(), FLOW_SPLIT_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), this->output_ports())
```

<a id="sym-1833852"></a>

## tbb::detail::d2::split_node::split_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1063 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::split_node::split_node(const node_set<Args...> & nodes)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1063–1065

```
1064 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833853"></a>

## tbb::detail::d2::split_node::split_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1068 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::split_node::split_node(const split_node & other)
```

Границы Ctags · строки 1068–1074

```
1072 Вызывает fgt_multioutput_node<N>(CODEPTR(), FLOW_SPLIT_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), this->output_ports())
```

<a id="sym-1833854"></a>

## tbb::detail::d2::split_node::output_ports

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1076 · function

```
output_ports_type & tbb::detail::d2::split_node::output_ports()
```

Границы Ctags · строки 1076–1076

```
1076 Возвращает my_output_ports
```

<a id="sym-1833855"></a>

## tbb::detail::d2::split_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1079 · function

```
graph_task * tbb::detail::d2::split_node::try_put_task(const TupleType & t)
```

AST · строки 1079–1083

```
1082 Возвращает emit_element<N>::emit_this(this->my_graph, t, output_ports())
```

<a id="sym-1833856"></a>

## tbb::detail::d2::split_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1085 · function

```
graph_task * tbb::detail::d2::split_node::try_put_task(const TupleType & t,const message_metainfo & metainfo)
```

AST · строки 1085–1089

```
1088 Возвращает emit_element<N>::emit_this(this->my_graph, t, output_ports(), metainfo)
```

<a id="sym-1833857"></a>

## tbb::detail::d2::split_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1092 · function

```
void tbb::detail::d2::split_node::reset_node(reset_flags f)
```

AST · строки 1092–1097

```
1093 Если (f & rf_clear_edges)
1094   Вызывает clear_element<N>::clear_this(my_output_ports)
1096 Вызывает __TBB_ASSERT(!(f & rf_clear_edges) || clear_element<N>::this_empty(my_output_ports), "split_node reset failed")
```

<a id="sym-1833858"></a>

## tbb::detail::d2::split_node::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1098 · function

```
graph & tbb::detail::d2::split_node::graph_reference() const
```

Границы Ctags · строки 1098–1100

```
1099 Возвращает my_graph
```

<a id="sym-1833859"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1121 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Границы Ctags · строки 1121–1131

```
1127 Вызывает fgt_node_with_body( CODEPTR(), FLOW_CONTINUE_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this), this->my_body )
```

<a id="sym-1833860"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1134 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Границы Ctags · строки 1134–1136

```
1136 Пустое тело функции.
```

<a id="sym-1833861"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1140 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1140–1145

```
1144 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833862"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1147 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Границы Ctags · строки 1147–1149

```
1149 Пустое тело функции.
```

<a id="sym-1833863"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1154 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Границы Ctags · строки 1154–1164

```
1161 Вызывает fgt_node_with_body( CODEPTR(), FLOW_CONTINUE_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this), this->my_body )
```

<a id="sym-1833864"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1167 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Границы Ctags · строки 1167–1169

```
1169 Пустое тело функции.
```

<a id="sym-1833865"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1173 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1173–1178

```
1177 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833866"></a>

## tbb::detail::d2::continue_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1181 · function

```
tbb::detail::d2::continue_node::__TBB_requires(continue_node_body<Body,Output>)
```

Границы Ctags · строки 1181–1184

```
1184 Пустое тело функции.
```

<a id="sym-1833867"></a>

## tbb::detail::d2::continue_node::continue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1188 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::continue_node::continue_node(const continue_node & src)
```

Границы Ctags · строки 1188–1194

```
1191 Вызывает fgt_node_with_body( CODEPTR(), FLOW_CONTINUE_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this), this->my_body )
```

<a id="sym-1833868"></a>

## tbb::detail::d2::continue_node::successors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1201 · function

```
broadcast_cache<output_type> & tbb::detail::d2::continue_node::successors()
```

Границы Ctags · строки 1201–1201

```
1201 Возвращает fOutput_type::my_successors
```

<a id="sym-1833869"></a>

## tbb::detail::d2::continue_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1203 · function

```
void tbb::detail::d2::continue_node::reset_node(reset_flags f)
```

AST · строки 1203–1207

```
1204 Вызывает input_impl_type::reset_receiver(f)
1205 Если (f & rf_clear_edges)
1205   Вызывает successors().clear()
1206 Вызывает __TBB_ASSERT(!(f & rf_clear_edges) || successors().empty(), "continue_node not reset")
```

<a id="sym-1833870"></a>

## tbb::detail::d2::broadcast_node::broadcast_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1222 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::broadcast_node::broadcast_node(graph & g)
```

Границы Ctags · строки 1222–1225

```
1223 Вызывает fgt_node( CODEPTR(), FLOW_BROADCAST_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833871"></a>

## tbb::detail::d2::broadcast_node::broadcast_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1229 · function

```
tbb::detail::d2::broadcast_node::broadcast_node(const node_set<Args...> & nodes)
```

AST · строки 1229–1231

```
1229 Инициализирует — : broadcast_node(nodes.graph_reference())
1230 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833872"></a>

## tbb::detail::d2::broadcast_node::broadcast_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1235 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::broadcast_node::broadcast_node(const broadcast_node & src)
```

Границы Ctags · строки 1235–1235

```
1235 Пустое тело функции.
```

<a id="sym-1833873"></a>

## tbb::detail::d2::broadcast_node::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1238 · function

```
bool tbb::detail::d2::broadcast_node::register_successor(successor_type & r)
```

AST · строки 1238–1241

```
1239 Вызывает my_successors.register_successor( r )
1240 Возвращает true
```

<a id="sym-1833874"></a>

## tbb::detail::d2::broadcast_node::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1244 · function

```
bool tbb::detail::d2::broadcast_node::remove_successor(successor_type & r)
```

AST · строки 1244–1247

```
1245 Вызывает my_successors.remove_successor( r )
1246 Возвращает true
```

<a id="sym-1833875"></a>

## tbb::detail::d2::broadcast_node::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1250 · function

```
graph_task * tbb::detail::d2::broadcast_node::try_put_task_impl(const T & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 1250–1254

```
1251 Объявляет — graph_task* new_task = my_successors.try_put_task(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
1252 Если (!new_task)
1252   Записывает в new_task значение SUCCESSFULLY_ENQUEUED
1253 Возвращает new_task
```

<a id="sym-1833876"></a>

## tbb::detail::d2::broadcast_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1261 · function

```
graph_task * tbb::detail::d2::broadcast_node::try_put_task(const T & t)
```

AST с фрагментами · строки 1261–1263

```
1262 Возвращает try_put_task_impl(t __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1833877"></a>

## tbb::detail::d2::broadcast_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1266 · function

```
graph_task * tbb::detail::d2::broadcast_node::try_put_task(const T & t,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1266–1268

```
1267 Возвращает try_put_task_impl(t, metainfo)
```

<a id="sym-1833878"></a>

## tbb::detail::d2::broadcast_node::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1271 · function

```
graph & tbb::detail::d2::broadcast_node::graph_reference() const
```

Границы Ctags · строки 1271–1273

```
1272 Возвращает my_graph
```

<a id="sym-1833879"></a>

## tbb::detail::d2::broadcast_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1275 · function

```
void tbb::detail::d2::broadcast_node::reset_node(reset_flags f)
```

AST · строки 1275–1280

```
1276 Если (f&rf_clear_edges)
1277   Вызывает my_successors.clear()
1279 Вызывает __TBB_ASSERT(!(f & rf_clear_edges) || my_successors.empty(), "Error resetting broadcast_node")
```

<a id="sym-1833880"></a>

## tbb::detail::d2::buffer_node::buffer_operation::buffer_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1319 · function

```
tbb::detail::d2::buffer_node::buffer_operation::buffer_operation(const T & e,op_type t)
```

AST · строки 1319–1322

```
1319 Инициализирует — : type(char(t)) , elem(const_cast<T*>(&e)) , ltask(nullptr) , r(nullptr)
1322 Пустое тело функции.
```

<a id="sym-1833881"></a>

## tbb::detail::d2::buffer_node::buffer_operation::buffer_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1325 · function

```
tbb::detail::d2::buffer_node::buffer_operation::buffer_operation(const T & e,op_type t,const message_metainfo & info)
```

AST · строки 1325–1328

```
1326 Инициализирует — : type(char(t)), elem(const_cast<T*>(&e)), ltask(nullptr), r(nullptr) , metainfo(const_cast<message_metainfo*>(&info))
1328 Пустое тело функции.
```

<a id="sym-1833882"></a>

## tbb::detail::d2::buffer_node::buffer_operation::buffer_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1330 · function

```
tbb::detail::d2::buffer_node::buffer_operation::buffer_operation(op_type t,message_metainfo & info)
```

AST · строки 1330–1331

```
1331 Инициализирует — : type(char(t)), elem(nullptr), ltask(nullptr), r(nullptr), metainfo(&info)
1331 Пустое тело функции.
```

<a id="sym-1833883"></a>

## tbb::detail::d2::buffer_node::buffer_operation::buffer_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1333 · function

```
tbb::detail::d2::buffer_node::buffer_operation::buffer_operation(op_type t)
```

AST · строки 1333–1333

```
1333 Инициализирует — : type(char(t)), elem(nullptr), ltask(nullptr), r(nullptr)
1333 Пустое тело функции.
```

<a id="sym-1833884"></a>

## tbb::detail::d2::buffer_node::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1341 · function

```
void tbb::detail::d2::buffer_node::handle_operations(buffer_operation * op_list)
```

Передаёт управление handle_operations_impl с аргументами op_list, this. Сам вызов записан как отдельная инструкция.

AST · строки 1341–1343

```
1342 Вызывает handle_operations_impl(op_list, this)
```

<a id="sym-1833885"></a>

## tbb::detail::d2::buffer_node::handle_operations_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1346 · function

```
void tbb::detail::d2::buffer_node::handle_operations_impl(buffer_operation * op_list,derived_type * derived)
```

AST · строки 1346–1385

```
1347 Вызывает __TBB_ASSERT(static_cast<class_type*>(derived) == this, "'this' is not a base class for derived")
1349 Объявляет — buffer_operation *tmp = nullptr;
1350 Объявляет — bool try_forwarding = false;
1351 Цикл с условием — while (op_list)
1352   Записывает в tmp значение op_list
1353   Записывает в op_list значение op_list->next
1354   Выбор ветви — switch (tmp->type)
1355     Ветка reg_succ
1355       Вызывает internal_reg_succ(tmp)
1355       Записывает в try_forwarding значение true
1355       Выходит из ближайшего цикла или switch — break;
1356     Ветка rem_succ
1356       Вызывает internal_rem_succ(tmp)
1356       Выходит из ближайшего цикла или switch — break;
1357     Ветка req_item
1357       Вызывает internal_pop(tmp)
1357       Выходит из ближайшего цикла или switch — break;
1358     Ветка res_item
1358       Вызывает internal_reserve(tmp)
1358       Выходит из ближайшего цикла или switch — break;
1359     Ветка rel_res
1359       Вызывает internal_release(tmp)
1359       Записывает в try_forwarding значение true
1359       Выходит из ближайшего цикла или switch — break;
1360     Ветка con_res
1360       Вызывает internal_consume(tmp)
1360       Записывает в try_forwarding значение true
1360       Выходит из ближайшего цикла или switch — break;
1361     Ветка put_item
1361       Записывает в try_forwarding значение internal_push(tmp)
1361       Выходит из ближайшего цикла или switch — break;
1362     Ветка try_fwd_task
1362       Вызывает internal_forward_task(tmp)
1362       Выходит из ближайшего цикла или switch — break;
1366 Вызывает derived->order()
1368 Если (try_forwarding && !forwarder_busy)
1369   Если (is_graph_active(this->my_graph))
1370     Записывает в forwarder_busy значение true
1371     Операция — typedef forward_task_bypass<class_type> task_type;
1372     Объявляет — d1::small_object_allocator allocator{};
1373     Объявляет — graph_task* new_task = allocator.new_object<task_type>(graph_reference(), allocator, *this);
1380     Объявляет — graph_task *z = tmp->ltask;
1381     Объявляет — graph &g = this->my_graph;
1382     Записывает в tmp->ltask значение combine_tasks(g, z, new_task)
```

<a id="sym-1833886"></a>

## tbb::detail::d2::buffer_node::grab_forwarding_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1387 · function

```
graph_task * tbb::detail::d2::buffer_node::grab_forwarding_task(buffer_operation & op_data)
```

AST · строки 1387–1389

```
1388 Возвращает op_data.ltask
```

<a id="sym-1833887"></a>

## tbb::detail::d2::buffer_node::enqueue_forwarding_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1391 · function

```
bool tbb::detail::d2::buffer_node::enqueue_forwarding_task(buffer_operation & op_data)
```

AST · строки 1391–1398

```
1392 Объявляет — graph_task *ft = grab_forwarding_task(op_data);
1393 Если (ft)
1394   Вызывает spawn_in_graph_arena(graph_reference(), *ft)
1395   Возвращает true
1397 Возвращает false
```

<a id="sym-1833888"></a>

## tbb::detail::d2::buffer_node::forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1401 · function

```
graph_task * tbb::detail::d2::buffer_node::forward_task()
```

AST · строки 1401–1415

```
1402 Объявляет — buffer_operation op_data(try_fwd_task);
1403 Объявляет — graph_task *last_task = nullptr;
1404 Тело цикла — do
1405   Записывает в op_data.status значение WAIT
1406   Записывает в op_data.ltask значение nullptr
1407   Вызывает my_aggregator.execute(&op_data)
1410   Объявляет — graph_task *xtask = op_data.ltask;
1411   Объявляет — graph& g = this->my_graph;
1412   Записывает в last_task значение combine_tasks(g, last_task, xtask)
1404 Условие продолжения — (op_data.status ==SUCCEEDED)
1414 Возвращает last_task
```

<a id="sym-1833889"></a>

## tbb::detail::d2::buffer_node::internal_reg_succ

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1418 · function

```
void tbb::detail::d2::buffer_node::internal_reg_succ(buffer_operation * op)
```

AST · строки 1418–1422

```
1419 Вызывает __TBB_ASSERT(op->r, nullptr)
1420 Вызывает my_successors.register_successor(*(op->r))
1421 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833890"></a>

## tbb::detail::d2::buffer_node::internal_rem_succ

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1425 · function

```
void tbb::detail::d2::buffer_node::internal_rem_succ(buffer_operation * op)
```

AST · строки 1425–1429

```
1426 Вызывает __TBB_ASSERT(op->r, nullptr)
1427 Вызывает my_successors.remove_successor(*(op->r))
1428 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833891"></a>

## tbb::detail::d2::buffer_node::order

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1432 · function

```
void tbb::detail::d2::buffer_node::order()
```

AST · строки 1432–1432

```
1432 Пустое тело функции.
```

<a id="sym-1833892"></a>

## tbb::detail::d2::buffer_node::is_item_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1434 · function

```
bool tbb::detail::d2::buffer_node::is_item_valid()
```

Возвращает результат this->my_item_valid с аргументами this->my_tail - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1434–1436

```
1435 Возвращает this->my_item_valid(this->my_tail - 1)
```

<a id="sym-1833893"></a>

## tbb::detail::d2::buffer_node::try_put_and_add_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1438 · function

```
void tbb::detail::d2::buffer_node::try_put_and_add_task(graph_task * & last_task)
```

AST с фрагментами · строки 1438–1447

```
1439 Объявляет — graph_task* new_task = my_successors.try_put_task(this->back() __TBB_FLOW_GRAPH_METAINFO_ARG(this->back_metainfo()));
1441 Если (new_task)
1443   Объявляет — graph& g = this->my_graph;
1444   Записывает в last_task значение combine_tasks(g, last_task, new_task)
1445   Вызывает this->destroy_back()
```

<a id="sym-1833894"></a>

## tbb::detail::d2::buffer_node::internal_forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1451 · function

```
void tbb::detail::d2::buffer_node::internal_forward_task(buffer_operation * op)
```

Передаёт управление internal_forward_task_impl с аргументами op, this. Сам вызов записан как отдельная инструкция.

AST · строки 1451–1453

```
1452 Вызывает internal_forward_task_impl(op, this)
```

<a id="sym-1833895"></a>

## tbb::detail::d2::buffer_node::internal_forward_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1456 · function

```
void tbb::detail::d2::buffer_node::internal_forward_task_impl(buffer_operation * op,derived_type * derived)
```

AST · строки 1456–1478

```
1457 Вызывает __TBB_ASSERT(static_cast<class_type*>(derived) == this, "'this' is not a base class for derived")
1459 Если (this->my_reserved || !derived->is_item_valid())
1460   Вызывает op->status.store(FAILED, std::memory_order_release)
1461   Записывает в this->forwarder_busy значение false
1462   Завершает вызов без значения
1465 Объявляет — graph_task* last_task = nullptr;
1466 Объявляет — size_type counter = my_successors.size();
1467 Цикл — for (; counter > 0 && derived->is_item_valid(); --counter)
1468   Вызывает derived->try_put_and_add_task(last_task)
1470 Записывает в op->ltask значение last_task
1471 Если (last_task && !counter)
1472   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1474 Иначе
1475   Вызывает op->status.store(FAILED, std::memory_order_release)
1476   Записывает в forwarder_busy значение false
```

<a id="sym-1833896"></a>

## tbb::detail::d2::buffer_node::internal_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1480 · function

```
bool tbb::detail::d2::buffer_node::internal_push(buffer_operation * op)
```

AST · строки 1480–1490

```
1481 Вызывает __TBB_ASSERT(op->elem, nullptr)
1482 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1483   Вызывает __TBB_ASSERT(op->metainfo, nullptr)
1484   Вызывает this->push_back(*(op->elem), (*op->metainfo))
1485   Ветка препроцессора — #else
1486     Вызывает this->push_back(*(op->elem))
1488 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1489 Возвращает true
```

<a id="sym-1833897"></a>

## tbb::detail::d2::buffer_node::internal_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1492 · function

```
void tbb::detail::d2::buffer_node::internal_pop(buffer_operation * op)
```

AST · строки 1492–1506

```
1493 Вызывает __TBB_ASSERT(op->elem, nullptr)
1494 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1495   Объявляет — bool pop_result = op->metainfo ? this->pop_back(*(op->elem), *(op->metainfo)) : this->pop_back(*(op->elem));
1497   Ветка препроцессора — #else
1498     Объявляет — bool pop_result = this->pop_back(*(op->elem));
1500 Если (pop_result)
1501   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1503 Иначе
1504   Вызывает op->status.store(FAILED, std::memory_order_release)
```

<a id="sym-1833898"></a>

## tbb::detail::d2::buffer_node::internal_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1508 · function

```
void tbb::detail::d2::buffer_node::internal_reserve(buffer_operation * op)
```

AST · строки 1508–1522

```
1509 Вызывает __TBB_ASSERT(op->elem, nullptr)
1510 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1511   Объявляет — bool reserve_result = op->metainfo ? this->reserve_front(*(op->elem), *(op->metainfo)) : this->reserve_front(*(op->elem));
1513   Ветка препроцессора — #else
1514     Объявляет — bool reserve_result = this->reserve_front(*(op->elem));
1516 Если (reserve_result)
1517   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1519 Иначе
1520   Вызывает op->status.store(FAILED, std::memory_order_release)
```

<a id="sym-1833899"></a>

## tbb::detail::d2::buffer_node::internal_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1524 · function

```
void tbb::detail::d2::buffer_node::internal_consume(buffer_operation * op)
```

AST · строки 1524–1527

```
1525 Вызывает this->consume_front()
1526 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833900"></a>

## tbb::detail::d2::buffer_node::internal_release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1529 · function

```
void tbb::detail::d2::buffer_node::internal_release(buffer_operation * op)
```

AST · строки 1529–1532

```
1530 Вызывает this->release_front()
1531 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833901"></a>

## tbb::detail::d2::buffer_node::buffer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1536 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::buffer_node::buffer_node(graph & g)
```

Границы Ctags · строки 1536–1543

```
1540 Вызывает my_aggregator.initialize_handler(handler_type(this))
1541 Вызывает fgt_node( CODEPTR(), FLOW_BUFFER_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833902"></a>

## tbb::detail::d2::buffer_node::buffer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1547 · function

```
tbb::detail::d2::buffer_node::buffer_node(const node_set<Args...> & nodes)
```

AST · строки 1547–1549

```
1547 Инициализирует — : buffer_node(nodes.graph_reference())
1548 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833903"></a>

## tbb::detail::d2::buffer_node::buffer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1553 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::buffer_node::buffer_node(const buffer_node & src)
```

Границы Ctags · строки 1553–1553

```
1553 Пустое тело функции.
```

<a id="sym-1833904"></a>

## tbb::detail::d2::buffer_node::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1561 · function

```
bool tbb::detail::d2::buffer_node::register_successor(successor_type & r)
```

AST · строки 1561–1567

```
1562 Объявляет — buffer_operation op_data(reg_succ);
1563 Записывает в op_data.r значение &r
1564 Вызывает my_aggregator.execute(&op_data)
1565 Операция — (void)enqueue_forwarding_task(op_data)
1566 Возвращает true
```

<a id="sym-1833905"></a>

## tbb::detail::d2::buffer_node::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1572 · function

```
bool tbb::detail::d2::buffer_node::remove_successor(successor_type & r)
```

AST · строки 1572–1583

```
1574 Вызывает tbb::detail::d2::remove_predecessor(r, *this)
1575 Объявляет — buffer_operation op_data(rem_succ);
1576 Записывает в op_data.r значение &r
1577 Вызывает my_aggregator.execute(&op_data)
1581 Операция — (void)enqueue_forwarding_task(op_data)
1582 Возвращает true
```

<a id="sym-1833906"></a>

## tbb::detail::d2::buffer_node::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1588 · function

```
bool tbb::detail::d2::buffer_node::try_get(T & v)
```

AST · строки 1588–1594

```
1589 Объявляет — buffer_operation op_data(req_item);
1590 Записывает в op_data.elem значение &v
1591 Вызывает my_aggregator.execute(&op_data)
1592 Операция — (void)enqueue_forwarding_task(op_data)
1593 Возвращает (op_data.status==SUCCEEDED)
```

<a id="sym-1833907"></a>

## tbb::detail::d2::buffer_node::try_get

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1597 · function

```
bool tbb::detail::d2::buffer_node::try_get(T & v,message_metainfo & metainfo)
```

AST · строки 1597–1603

```
1598 Объявляет — buffer_operation op_data(req_item, metainfo);
1599 Записывает в op_data.elem значение &v
1600 Вызывает my_aggregator.execute(&op_data)
1601 Операция — (void)enqueue_forwarding_task(op_data)
1602 Возвращает (op_data.status==SUCCEEDED)
```

<a id="sym-1833908"></a>

## tbb::detail::d2::buffer_node::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1609 · function

```
bool tbb::detail::d2::buffer_node::try_reserve(T & v)
```

AST · строки 1609–1615

```
1610 Объявляет — buffer_operation op_data(res_item);
1611 Записывает в op_data.elem значение &v
1612 Вызывает my_aggregator.execute(&op_data)
1613 Операция — (void)enqueue_forwarding_task(op_data)
1614 Возвращает (op_data.status==SUCCEEDED)
```

<a id="sym-1833909"></a>

## tbb::detail::d2::buffer_node::try_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1618 · function

```
bool tbb::detail::d2::buffer_node::try_reserve(output_type & v,message_metainfo & metainfo)
```

AST · строки 1618–1624

```
1619 Объявляет — buffer_operation op_data(res_item, metainfo);
1620 Записывает в op_data.elem значение &v
1621 Вызывает my_aggregator.execute(&op_data)
1622 Операция — (void)enqueue_forwarding_task(op_data)
1623 Возвращает op_data.status==SUCCEEDED
```

<a id="sym-1833910"></a>

## tbb::detail::d2::buffer_node::try_release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1629 · function

```
bool tbb::detail::d2::buffer_node::try_release()
```

AST · строки 1629–1634

```
1630 Объявляет — buffer_operation op_data(rel_res);
1631 Вызывает my_aggregator.execute(&op_data)
1632 Операция — (void)enqueue_forwarding_task(op_data)
1633 Возвращает true
```

<a id="sym-1833911"></a>

## tbb::detail::d2::buffer_node::try_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1638 · function

```
bool tbb::detail::d2::buffer_node::try_consume()
```

AST · строки 1638–1643

```
1639 Объявляет — buffer_operation op_data(con_res);
1640 Вызывает my_aggregator.execute(&op_data)
1641 Операция — (void)enqueue_forwarding_task(op_data)
1642 Возвращает true
```

<a id="sym-1833912"></a>

## tbb::detail::d2::buffer_node::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1646 · function

```
graph_task * tbb::detail::d2::buffer_node::try_put_task_impl(const T & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST · строки 1646–1663

```
1647 Объявляет — buffer_operation op_data(t, put_item __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
1648 Вызывает my_aggregator.execute(&op_data)
1649 Объявляет — graph_task *ft = grab_forwarding_task(op_data);
1653 Если (ft && op_data.status ==FAILED)
1657   Вызывает spawn_in_graph_arena(graph_reference(), *ft)
1657   Записывает в ft значение nullptr
1659 Иначе
1659   Если (!ft && op_data.status ==SUCCEEDED)
1660     Записывает в ft значение SUCCESSFULLY_ENQUEUED
1662 Возвращает ft
```

<a id="sym-1833913"></a>

## tbb::detail::d2::buffer_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1671 · function

```
graph_task * tbb::detail::d2::buffer_node::try_put_task(const T & t)
```

AST с фрагментами · строки 1671–1673

```
1672 Возвращает try_put_task_impl(t __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1833914"></a>

## tbb::detail::d2::buffer_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1676 · function

```
graph_task * tbb::detail::d2::buffer_node::try_put_task(const T & t,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1676–1678

```
1677 Возвращает try_put_task_impl(t, metainfo)
```

<a id="sym-1833915"></a>

## tbb::detail::d2::buffer_node::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1681 · function

```
graph & tbb::detail::d2::buffer_node::graph_reference() const
```

Границы Ctags · строки 1681–1683

```
1682 Возвращает my_graph
```

<a id="sym-1833916"></a>

## tbb::detail::d2::buffer_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1686 · function

```
void tbb::detail::d2::buffer_node::reset_node(reset_flags f)
```

AST · строки 1686–1693

```
1687 Вызывает reservable_item_buffer<T, internals_allocator>::reset()
1689 Если (f&rf_clear_edges)
1690   Вызывает my_successors.clear()
1692 Записывает в forwarder_busy значение false
```

<a id="sym-1833917"></a>

## tbb::detail::d2::queue_node::is_item_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1708 · function

```
bool tbb::detail::d2::queue_node::is_item_valid()
```

Возвращает результат this->my_item_valid с аргументами this->my_head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1708–1710

```
1709 Возвращает this->my_item_valid(this->my_head)
```

<a id="sym-1833918"></a>

## tbb::detail::d2::queue_node::try_put_and_add_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1712 · function

```
void tbb::detail::d2::queue_node::try_put_and_add_task(graph_task * & last_task)
```

AST с фрагментами · строки 1712–1722

```
1713 Объявляет — graph_task* new_task = this->my_successors.try_put_task(this->front() __TBB_FLOW_GRAPH_METAINFO_ARG(this->front_metainfo()));
1716 Если (new_task)
1718   Объявляет — graph& graph_ref = this->graph_reference();
1719   Записывает в last_task значение combine_tasks(graph_ref, last_task, new_task)
1720   Вызывает this->destroy_front()
```

<a id="sym-1833919"></a>

## tbb::detail::d2::queue_node::internal_forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1725 · function

```
void tbb::detail::d2::queue_node::internal_forward_task(queue_operation * op)
```

Передаёт управление this->internal_forward_task_impl с аргументами op, this. Сам вызов записан как отдельная инструкция.

AST · строки 1725–1727

```
1726 Вызывает this->internal_forward_task_impl(op, this)
```

<a id="sym-1833920"></a>

## tbb::detail::d2::queue_node::internal_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1729 · function

```
void tbb::detail::d2::queue_node::internal_pop(queue_operation * op)
```

AST с фрагментами · строки 1729–1744

```
1730 Если ( this->my_reserved || !this->my_item_valid(this->my_head))
1731   Вызывает op->status.store(FAILED, std::memory_order_release)
1733 Иначе
1734   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1735     Если (op->metainfo)
1736       Вызывает this->pop_front(*(op->elem), *(op->metainfo))
1737     Фрагмент с неоднозначным синтаксисом — else
1740   Вызывает this->pop_front(*(op->elem))
1742   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833921"></a>

## tbb::detail::d2::queue_node::internal_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1745 · function

```
void tbb::detail::d2::queue_node::internal_reserve(queue_operation * op)
```

AST с фрагментами · строки 1745–1761

```
1746 Если (this->my_reserved || !this->my_item_valid(this->my_head))
1747   Вызывает op->status.store(FAILED, std::memory_order_release)
1749 Иначе
1750   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1751     Если (op->metainfo)
1752       Вызывает this->reserve_front(*(op->elem), *(op->metainfo))
1754     Фрагмент с неоднозначным синтаксисом — else
1757   Вызывает this->reserve_front(*(op->elem))
1759   Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833922"></a>

## tbb::detail::d2::queue_node::internal_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1762 · function

```
void tbb::detail::d2::queue_node::internal_consume(queue_operation * op)
```

AST · строки 1762–1765

```
1763 Вызывает this->consume_front()
1764 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
```

<a id="sym-1833923"></a>

## tbb::detail::d2::queue_node::queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1774 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::queue_node::queue_node(graph & g)
```

Границы Ctags · строки 1774–1778

```
1775 Вызывает fgt_node( CODEPTR(), FLOW_QUEUE_NODE, &(this->my_graph), static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833924"></a>

## tbb::detail::d2::queue_node::queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1782 · function

```
tbb::detail::d2::queue_node::queue_node(const node_set<Args...> & nodes)
```

AST · строки 1782–1784

```
1782 Инициализирует — : queue_node(nodes.graph_reference())
1783 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833925"></a>

## tbb::detail::d2::queue_node::queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1788 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::queue_node::queue_node(const queue_node & src)
```

Границы Ctags · строки 1788–1792

```
1789 Вызывает fgt_node( CODEPTR(), FLOW_QUEUE_NODE, &(this->my_graph), static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833926"></a>

## tbb::detail::d2::queue_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1796 · function

```
void tbb::detail::d2::queue_node::reset_node(reset_flags f)
```

Передаёт управление base_type::reset_node с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 1796–1798

```
1797 Вызывает base_type::reset_node(f)
```

<a id="sym-1833927"></a>

## tbb::detail::d2::sequencer_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1816 · function

```
tbb::detail::d2::sequencer_node::__TBB_requires(sequencer<Sequencer,T>)
```

Границы Ctags · строки 1816–1822

```
1819 Вызывает fgt_node( CODEPTR(), FLOW_SEQUENCER_NODE, &(this->my_graph), static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833928"></a>

## tbb::detail::d2::sequencer_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1826 · function

```
tbb::detail::d2::sequencer_node::__TBB_requires(sequencer<Sequencer,T>)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1826–1830

```
1829 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833929"></a>

## tbb::detail::d2::sequencer_node::sequencer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1834 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::sequencer_node::sequencer_node(const sequencer_node & src)
```

Границы Ctags · строки 1834–1839

```
1836 Вызывает fgt_node( CODEPTR(), FLOW_SEQUENCER_NODE, &(this->my_graph), static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833930"></a>

## tbb::detail::d2::sequencer_node::~sequencer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1842 · function

```
tbb::detail::d2::sequencer_node::~sequencer_node()
```

AST · строки 1842–1842

```
1842 Операция — delete my_sequencer
```

<a id="sym-1833931"></a>

## tbb::detail::d2::sequencer_node::internal_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1849 · function

```
bool tbb::detail::d2::sequencer_node::internal_push(sequencer_operation * op)
```

AST · строки 1849–1875

```
1850 Объявляет — size_type tag = (*my_sequencer)(*(op->elem));
1851 Ветка препроцессора — #if !TBB_DEPRECATED_SEQUENCER_DUPLICATES
1852   Если (tag < this->my_head)
1854     Вызывает op->status.store(FAILED, std::memory_order_release)
1855     Возвращает false
1859 Объявляет — size_t new_tail = (tag+1 > this->my_tail) ? tag+1 : this->my_tail;
1861 Если (this->size(new_tail) > this->capacity())
1862   Вызывает this->grow_my_array(this->size(new_tail))
1864 Записывает в this->my_tail значение new_tail
1866 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1867   Вызывает __TBB_ASSERT(op->metainfo, nullptr)
1868   Объявляет — bool place_item_result = this->place_item(tag, *(op->elem), *(op->metainfo));
1869   Объявляет — const op_stat res = place_item_result ? SUCCEEDED : FAILED;
1870   Ветка препроцессора — #else
1871     Объявляет — const op_stat res = this->place_item(tag, *(op->elem)) ? SUCCEEDED : FAILED;
1873 Вызывает op->status.store(res, std::memory_order_release)
1874 Возвращает res ==SUCCEEDED
```

<a id="sym-1833932"></a>

## tbb::detail::d2::priority_queue_node::priority_queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1890 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::priority_queue_node::priority_queue_node(graph & g,const Compare & comp=Compare ())
```

Границы Ctags · строки 1890–1895

```
1892 Вызывает fgt_node( CODEPTR(), FLOW_PRIORITY_QUEUE_NODE, &(this->my_graph), static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833933"></a>

## tbb::detail::d2::priority_queue_node::priority_queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1899 · function

```
tbb::detail::d2::priority_queue_node::priority_queue_node(const node_set<Args...> & nodes,const Compare & comp=Compare ())
```

AST · строки 1899–1902

```
1900 Инициализирует — : priority_queue_node(nodes.graph_reference(), comp)
1901 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833934"></a>

## tbb::detail::d2::priority_queue_node::priority_queue_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1906 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::priority_queue_node::priority_queue_node(const priority_queue_node & src)
```

Границы Ctags · строки 1906–1912

```
1909 Вызывает fgt_node( CODEPTR(), FLOW_PRIORITY_QUEUE_NODE, &(this->my_graph), static_cast<receiver<input_type> *>(this), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833935"></a>

## tbb::detail::d2::priority_queue_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1916 · function

```
void tbb::detail::d2::priority_queue_node::reset_node(reset_flags f)
```

AST · строки 1916–1919

```
1917 Записывает в mark значение 0
1918 Вызывает base_type::reset_node(f)
```

<a id="sym-1833936"></a>

## tbb::detail::d2::priority_queue_node::internal_forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1926 · function

```
void tbb::detail::d2::priority_queue_node::internal_forward_task(prio_operation * op)
```

Передаёт управление this->internal_forward_task_impl с аргументами op, this. Сам вызов записан как отдельная инструкция.

AST · строки 1926–1928

```
1927 Вызывает this->internal_forward_task_impl(op, this)
```

<a id="sym-1833937"></a>

## tbb::detail::d2::priority_queue_node::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1930 · function

```
void tbb::detail::d2::priority_queue_node::handle_operations(prio_operation * op_list)
```

Передаёт управление this->handle_operations_impl с аргументами op_list, this. Сам вызов записан как отдельная инструкция.

AST · строки 1930–1932

```
1931 Вызывает this->handle_operations_impl(op_list, this)
```

<a id="sym-1833938"></a>

## tbb::detail::d2::priority_queue_node::internal_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1934 · function

```
bool tbb::detail::d2::priority_queue_node::internal_push(prio_operation * op)
```

AST · строки 1934–1943

```
1935 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1936   Вызывает __TBB_ASSERT(op->metainfo, nullptr)
1937   Вызывает prio_push(*(op->elem), *(op->metainfo))
1938   Ветка препроцессора — #else
1939     Вызывает prio_push(*(op->elem))
1941 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1942 Возвращает true
```

<a id="sym-1833939"></a>

## tbb::detail::d2::priority_queue_node::internal_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1945 · function

```
void tbb::detail::d2::priority_queue_node::internal_pop(prio_operation * op)
```

AST · строки 1945–1961

```
1947 Если ( this->my_reserved == true || this->my_tail == 0 )
1948   Вызывает op->status.store(FAILED, std::memory_order_release)
1949   Завершает вызов без значения
1952 Записывает в *(op->elem) значение prio()
1953 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1954   Если (op->metainfo)
1955     Записывает в *(op->metainfo) значение std::move(prio_metainfo())
1958 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1959 Вызывает prio_pop()
```

<a id="sym-1833940"></a>

## tbb::detail::d2::priority_queue_node::internal_reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1964 · function

```
void tbb::detail::d2::priority_queue_node::internal_reserve(prio_operation * op)
```

AST · строки 1964–1980

```
1965 Если (this->my_reserved == true || this->my_tail == 0)
1966   Вызывает op->status.store(FAILED, std::memory_order_release)
1967   Завершает вызов без значения
1969 Записывает в this->my_reserved значение true
1970 Записывает в *(op->elem) значение prio()
1971 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1972   Если (op->metainfo)
1973     Записывает в *(op->metainfo) значение std::move(prio_metainfo())
1974     Записывает в reserved_metainfo значение *(op->metainfo)
1977 Записывает в reserved_item значение *(op->elem)
1978 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1979 Вызывает prio_pop()
```

<a id="sym-1833941"></a>

## tbb::detail::d2::priority_queue_node::internal_consume

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1982 · function

```
void tbb::detail::d2::priority_queue_node::internal_consume(prio_operation * op)
```

AST · строки 1982–1993

```
1983 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1984 Записывает в this->my_reserved значение false
1985 Записывает в reserved_item значение input_type()
1986 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
1987   Перебор — for (auto waiter : reserved_metainfo.waiters())
1988     Вызывает waiter->release(1)
1991   Записывает в reserved_metainfo значение message_metainfo{}
```

<a id="sym-1833942"></a>

## tbb::detail::d2::priority_queue_node::internal_release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 1995 · function

```
void tbb::detail::d2::priority_queue_node::internal_release(prio_operation * op)
```

AST с фрагментами · строки 1995–2007

```
1996 Вызывает op->status.store(SUCCEEDED, std::memory_order_release)
1997 Фрагмент с неоднозначным синтаксисом — prio_push(reserved_item __TBB_FLOW_GRAPH_METAINFO_ARG(reserved_metainfo))
1997 Операция — ;
1998 Записывает в this->my_reserved значение false
1999 Записывает в reserved_item значение input_type()
2000 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
2001   Перебор — for (auto waiter : reserved_metainfo.waiters())
2002     Вызывает waiter->release(1)
2005   Записывает в reserved_metainfo значение message_metainfo{}
```

<a id="sym-1833943"></a>

## tbb::detail::d2::priority_queue_node::order

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2012 · function

```
void tbb::detail::d2::priority_queue_node::order()
```

AST · строки 2012–2015

```
2013 Если (mark < this->my_tail)
2013   Вызывает heapify()
2014 Вызывает __TBB_ASSERT(mark == this->my_tail, "mark unequal after heapify")
```

<a id="sym-1833944"></a>

## tbb::detail::d2::priority_queue_node::is_item_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2017 · function

```
bool tbb::detail::d2::priority_queue_node::is_item_valid()
```

Результат определяет оператор > для левого операнда this->my_tail и правого операнда 0.

AST · строки 2017–2019

```
2018 Возвращает this->my_tail > 0
```

<a id="sym-1833945"></a>

## tbb::detail::d2::priority_queue_node::try_put_and_add_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2021 · function

```
void tbb::detail::d2::priority_queue_node::try_put_and_add_task(graph_task * & last_task)
```

AST с фрагментами · строки 2021–2030

```
2022 Объявляет — graph_task* new_task = this->my_successors.try_put_task(this->prio() __TBB_FLOW_GRAPH_METAINFO_ARG(this->prio_metainfo()));
2024 Если (new_task)
2026   Объявляет — graph& graph_ref = this->graph_reference();
2027   Записывает в last_task значение combine_tasks(graph_ref, last_task, new_task)
2028   Вызывает prio_pop()
```

<a id="sym-1833946"></a>

## tbb::detail::d2::priority_queue_node::prio_use_tail

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2042 · function

```
bool tbb::detail::d2::priority_queue_node::prio_use_tail()
```

AST · строки 2042–2045

```
2043 Вызывает __TBB_ASSERT(mark <= this->my_tail, "mark outside bounds before test")
2044 Возвращает mark < this->my_tail && compare(this->get_my_item(0), this->get_my_item(this->my_tail - 1))
```

<a id="sym-1833947"></a>

## tbb::detail::d2::priority_queue_node::prio_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2048 · function

```
void tbb::detail::d2::priority_queue_node::prio_push(const T & src __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 2048–2054

```
2049 Если ( this->my_tail >= this->my_array_size )
2050   Вызывает this->grow_my_array( this->my_tail + 1 )
2051 Операция — (void) this->place_item(this->my_tail, src __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
2052 Операция — ++(this->my_tail)
2053 Вызывает __TBB_ASSERT(mark < this->my_tail, "mark outside bounds after push")
```

<a id="sym-1833948"></a>

## tbb::detail::d2::priority_queue_node::prio_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2059 · function

```
void tbb::detail::d2::priority_queue_node::prio_pop()
```

AST · строки 2059–2079

```
2060 Если (prio_use_tail())
2063   Вызывает this->destroy_item(this->my_tail-1)
2064   Операция — --(this->my_tail)
2065   Вызывает __TBB_ASSERT(mark <= this->my_tail, "mark outside bounds after pop")
2066   Завершает вызов без значения
2068 Вызывает this->destroy_item(0)
2069 Если (this->my_tail > 1)
2071   Вызывает __TBB_ASSERT(this->my_item_valid(this->my_tail - 1), nullptr)
2072   Вызывает this->move_item(0,this->my_tail - 1)
2074 Операция — --(this->my_tail)
2075 Если (mark > this->my_tail)
2075   Операция — --mark
2076 Если (this->my_tail > 1)
2077   Вызывает reheap()
2078 Вызывает __TBB_ASSERT(mark <= this->my_tail, "mark outside bounds after pop")
```

<a id="sym-1833949"></a>

## tbb::detail::d2::priority_queue_node::prio

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2081 · function

```
const T & tbb::detail::d2::priority_queue_node::prio()
```

Границы Ctags · строки 2081–2083

```
2082 Возвращает this->get_my_item(prio_use_tail() ? this->my_tail-1 : 0)
```

<a id="sym-1833950"></a>

## tbb::detail::d2::priority_queue_node::prio_metainfo

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2086 · function

```
message_metainfo & tbb::detail::d2::priority_queue_node::prio_metainfo()
```

Границы Ctags · строки 2086–2088

```
2087 Возвращает this->get_my_metainfo(prio_use_tail() ? this->my_tail-1 : 0)
```

<a id="sym-1833951"></a>

## tbb::detail::d2::priority_queue_node::heapify

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2092 · function

```
void tbb::detail::d2::priority_queue_node::heapify()
```

AST с фрагментами · строки 2092–2114

```
2093 Если (this->my_tail == 0)
2094   Записывает в mark значение 0
2095   Завершает вызов без значения
2097 Если (!mark)
2097   Записывает в mark значение 1
2098 Цикл — for (; mark<this->my_tail; ++mark)
2099   Объявляет — size_type cur_pos = mark;
2100   Объявляет — input_type to_place;
2101   Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
2102     Объявляет — message_metainfo metainfo;
2104   Вызывает this->fetch_item(mark, to_place __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))
2105   Тело цикла — do
2106     Объявляет — size_type parent = (cur_pos-1)>>1;
2107     Если (!compare(this->get_my_item(parent), to_place))
2108       Выходит из ближайшего цикла или switch — break;
2109     Вызывает this->move_item(cur_pos, parent)
2110     Записывает в cur_pos значение parent
2105   Условие продолжения — ( cur_pos )
2112   Вызывает this->place_item(cur_pos, to_place __TBB_FLOW_GRAPH_METAINFO_ARG(std::move(metainfo)))
```

<a id="sym-1833952"></a>

## tbb::detail::d2::priority_queue_node::reheap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2117 · function

```
void tbb::detail::d2::priority_queue_node::reheap()
```

AST · строки 2117–2134

```
2118 Объявляет — size_type cur_pos=0, child=1;
2119 Цикл с условием — while (child < mark)
2120   Объявляет — size_type target = child;
2121   Если (child+1<mark && compare(this->get_my_item(child), this->get_my_item(child+1)))
2124     Операция — ++target
2126   Если (compare(this->get_my_item(target), this->get_my_item(cur_pos)))
2128     Выходит из ближайшего цикла или switch — break;
2130   Вызывает this->swap_items(cur_pos, target)
2131   Записывает в cur_pos значение target
2132   Записывает в child значение (cur_pos<<1)+1
```

<a id="sym-1833953"></a>

## tbb::detail::d2::limiter_node::decrement_counter

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2162 · function

```
graph_task * tbb::detail::d2::limiter_node::decrement_counter(long long delta)
```

AST · строки 2162–2184

```
2163 Если ( delta > 0 && size_t(delta) > my_threshold )
2164   Записывает в delta значение my_threshold
2168 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2169 Если ( delta > 0 && size_t(delta) > my_count )
2170   Если ( my_tries > 0 )
2171     Обновляет my_future_decrement операцией += с (size_t(delta) - my_count)
2173   Записывает в my_count значение 0
2175 Иначе
2175   Если ( delta < 0 && size_t(-delta) > my_threshold - my_count )
2176     Записывает в my_count значение my_threshold
2178   Иначе
2179     Обновляет my_count операцией -= с size_t(delta)
2181 Вызывает __TBB_ASSERT(my_count <= my_threshold, "counter values are truncated to be inside the [0, threshold] interval")
2183 Возвращает forward_task()
```

<a id="sym-1833954"></a>

## tbb::detail::d2::limiter_node::check_conditions

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2191 · function

```
bool tbb::detail::d2::limiter_node::check_conditions()
```

AST · строки 2191–2193

```
2192 Возвращает ( my_count + my_tries < my_threshold && !my_predecessors.empty() && !my_successors.empty() )
```

<a id="sym-1833955"></a>

## tbb::detail::d2::limiter_node::forward_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2196 · function

```
graph_task * tbb::detail::d2::limiter_node::forward_task()
```

AST с фрагментами · строки 2196–2263

```
2197 Объявляет — input_type v;
2198 Объявляет — graph_task* rval = nullptr;
2199 Объявляет — bool reserved = false;
2202 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2203 Если ( check_conditions() )
2204   Операция — ++my_tries
2205 Иначе
2206   Возвращает nullptr
2212 Ветка препроцессора — #if __TBB_PREVIEW_FLOW_GRAPH_TRY_PUT_AND_WAIT
2213   Объявляет — message_metainfo metainfo;
2215 Если ( (my_predecessors.try_reserve(v __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))) == true )
2216   Записывает в reserved значение true
2217   Если ( (rval = my_successors.try_put_task(v __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo))) != nullptr )
2219     Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2220     Операция — ++my_count
2221     Если ( my_future_decrement )
2222       Если ( my_count > my_future_decrement )
2223         Обновляет my_count операцией -= с my_future_decrement
2224         Записывает в my_future_decrement значение 0
2226       Иначе
2227         Обновляет my_future_decrement операцией -= с my_count
2228         Записывает в my_count значение 0
2231     Операция — --my_tries
2232     Вызывает my_predecessors.try_consume()
2233     Если ( check_conditions() )
2234       Если ( is_graph_active(this->my_graph) )
2235         Операция — typedef forward_task_bypass<limiter_node<T, DecrementType>> task_type;
2236         Объявляет — d1::small_object_allocator allocator{};
2237         Объявляет — graph_task* rtask = allocator.new_object<task_type>( my_graph, allocator, *this );
2238         Вызывает spawn_in_graph_arena(graph_reference(), *rtask)
2242     Возвращает rval
2249 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2250 Операция — --my_tries
2251 Если (reserved)
2251   Вызывает my_predecessors.try_release()
2252 Если ( check_conditions() )
2253   Если ( is_graph_active(this->my_graph) )
2254     Объявляет — d1::small_object_allocator allocator{};
2255     Операция — typedef forward_task_bypass<limiter_node<T, DecrementType>> task_type;
2256     Объявляет — graph_task* t = allocator.new_object<task_type>(my_graph, allocator, *this);
2257     Вызывает __TBB_ASSERT(!rval, "Have two tasks to handle")
2258     Возвращает t
2261 Возвращает rval
```

<a id="sym-1833956"></a>

## tbb::detail::d2::limiter_node::initialize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2265 · function

```
void tbb::detail::d2::limiter_node::initialize()
```

AST · строки 2265–2271

```
2266 Вызывает fgt_node( CODEPTR(), FLOW_LIMITER_NODE, &this->my_graph, static_cast<receiver<input_type> *>(this), static_cast<receiver<DecrementType> *>(&decrement), static_cast<sender<output_type> *>(this) )
```

<a id="sym-1833957"></a>

## tbb::detail::d2::limiter_node::limiter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2275 · function

```
tbb::detail::d2::limiter_node::limiter_node(graph & g,size_t threshold)
```

AST · строки 2275–2280

```
2276 Инициализирует — : graph_node(g), my_threshold(threshold), my_count(0), my_tries(0), my_future_decrement(0), my_predecessors(this), my_successors(this), decrement(this)
2279 Вызывает initialize()
```

<a id="sym-1833958"></a>

## tbb::detail::d2::limiter_node::limiter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2284 · function

```
tbb::detail::d2::limiter_node::limiter_node(const node_set<Args...> & nodes,size_t threshold)
```

AST · строки 2284–2287

```
2285 Инициализирует — : limiter_node(nodes.graph_reference(), threshold)
2286 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833959"></a>

## tbb::detail::d2::limiter_node::limiter_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2291 · function

```
tbb::detail::d2::limiter_node::limiter_node(const limiter_node & src)
```

AST · строки 2291–2291

```
2291 Инициализирует — : limiter_node(src.my_graph, src.my_threshold)
2291 Пустое тело функции.
```

<a id="sym-1833960"></a>

## tbb::detail::d2::limiter_node::decrementer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2294 · function

```
receiver<DecrementType> & tbb::detail::d2::limiter_node::decrementer()
```

Границы Ctags · строки 2294–2294

```
2294 Возвращает decrement
```

<a id="sym-1833961"></a>

## tbb::detail::d2::limiter_node::register_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2297 · function

```
bool tbb::detail::d2::limiter_node::register_successor(successor_type & r)
```

AST · строки 2297–2311

```
2298 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2299 Объявляет — bool was_empty = my_successors.empty();
2300 Вызывает my_successors.register_successor(r)
2302 Если ( was_empty && !my_predecessors.empty() && my_count + my_tries < my_threshold )
2303   Если ( is_graph_active(this->my_graph) )
2304     Объявляет — d1::small_object_allocator allocator{};
2305     Операция — typedef forward_task_bypass<limiter_node<T, DecrementType>> task_type;
2306     Объявляет — graph_task* t = allocator.new_object<task_type>(my_graph, allocator, *this);
2307     Вызывает spawn_in_graph_arena(graph_reference(), *t)
2310 Возвращает true
```

<a id="sym-1833962"></a>

## tbb::detail::d2::limiter_node::remove_successor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2315 · function

```
bool tbb::detail::d2::limiter_node::remove_successor(successor_type & r)
```

AST · строки 2315–2320

```
2317 Вызывает tbb::detail::d2::remove_predecessor(r, *this)
2318 Вызывает my_successors.remove_successor(r)
2319 Возвращает true
```

<a id="sym-1833963"></a>

## tbb::detail::d2::limiter_node::register_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2323 · function

```
bool tbb::detail::d2::limiter_node::register_predecessor(predecessor_type & src)
```

AST · строки 2323–2333

```
2324 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2325 Вызывает my_predecessors.add( src )
2326 Если ( my_count + my_tries < my_threshold && !my_successors.empty() && is_graph_active(this->my_graph) )
2327   Объявляет — d1::small_object_allocator allocator{};
2328   Операция — typedef forward_task_bypass<limiter_node<T, DecrementType>> task_type;
2329   Объявляет — graph_task* t = allocator.new_object<task_type>(my_graph, allocator, *this);
2330   Вызывает spawn_in_graph_arena(graph_reference(), *t)
2332 Возвращает true
```

<a id="sym-1833964"></a>

## tbb::detail::d2::limiter_node::remove_predecessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2336 · function

```
bool tbb::detail::d2::limiter_node::remove_predecessor(predecessor_type & src)
```

AST · строки 2336–2339

```
2337 Вызывает my_predecessors.remove( src )
2338 Возвращает true
```

<a id="sym-1833965"></a>

## tbb::detail::d2::limiter_node::try_put_task_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2349 · function

```
graph_task * tbb::detail::d2::limiter_node::try_put_task_impl(const T & t __TBB_FLOW_GRAPH_METAINFO_ARG (const message_metainfo & metainfo))
```

AST с фрагментами · строки 2349–2384

```
2351 Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2352 Если ( my_count + my_tries >= my_threshold )
2353   Возвращает nullptr
2354 Иначе
2355   Операция — ++my_tries
2358 Объявляет — graph_task* rtask = my_successors.try_put_task(t __TBB_FLOW_GRAPH_METAINFO_ARG(metainfo));
2359 Если ( !rtask )
2360   Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2361   Операция — --my_tries
2362   Если (check_conditions() && is_graph_active(this->my_graph))
2363     Объявляет — d1::small_object_allocator allocator{};
2364     Операция — typedef forward_task_bypass<limiter_node<T, DecrementType>> task_type;
2365     Записывает в rtask значение allocator.new_object<task_type>(my_graph, allocator, *this)
2368 Иначе
2369   Объявляет — spin_mutex::scoped_lock lock(my_mutex);
2370   Операция — ++my_count
2371   Если ( my_future_decrement )
2372     Если ( my_count > my_future_decrement )
2373       Обновляет my_count операцией -= с my_future_decrement
2374       Записывает в my_future_decrement значение 0
2376     Иначе
2377       Обновляет my_future_decrement операцией -= с my_count
2378       Записывает в my_count значение 0
2381   Операция — --my_tries
2383 Возвращает rtask
```

<a id="sym-1833966"></a>

## tbb::detail::d2::limiter_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2387 · function

```
graph_task * tbb::detail::d2::limiter_node::try_put_task(const T & t)
```

AST с фрагментами · строки 2387–2389

```
2388 Возвращает try_put_task_impl(t __TBB_FLOW_GRAPH_METAINFO_ARG(message_metainfo{}))
```

<a id="sym-1833967"></a>

## tbb::detail::d2::limiter_node::try_put_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2391 · function

```
graph_task * tbb::detail::d2::limiter_node::try_put_task(const T & t,const message_metainfo & metainfo)
```

Возвращает результат try_put_task_impl с аргументами t, metainfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2391–2393

```
2392 Возвращает try_put_task_impl(t, metainfo)
```

<a id="sym-1833968"></a>

## tbb::detail::d2::limiter_node::graph_reference

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2396 · function

```
graph & tbb::detail::d2::limiter_node::graph_reference() const
```

Границы Ctags · строки 2396–2396

```
2396 Возвращает my_graph
```

<a id="sym-1833969"></a>

## tbb::detail::d2::limiter_node::reset_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2398 · function

```
void tbb::detail::d2::limiter_node::reset_node(reset_flags f)
```

AST · строки 2398–2408

```
2399 Записывает в my_count значение 0
2400 Если ( f & rf_clear_edges )
2401   Вызывает my_predecessors.clear()
2402   Вызывает my_successors.clear()
2404 Иначе
2405   Вызывает my_predecessors.reset()
2407 Вызывает decrement.reset_receiver(f)
```

<a id="sym-1833970"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2423 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(graph & g)
```

Границы Ctags · строки 2423–2426

```
2424 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_RESERVING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833971"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2430 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(const node_set<Args...> & nodes,reserving=reserving ())
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2430–2432

```
2431 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833972"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2435 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(const join_node & other)
```

Границы Ctags · строки 2435–2438

```
2436 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_RESERVING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833973"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2450 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(graph & g)
```

Границы Ctags · строки 2450–2453

```
2451 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_QUEUEING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833974"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2457 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(const node_set<Args...> & nodes,queueing=queueing ())
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2457–2459

```
2458 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833975"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2462 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(const join_node & other)
```

Границы Ctags · строки 2462–2465

```
2463 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_QUEUEING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833976"></a>

## tbb::detail::d2::join_node_function_objects_helper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2474 · prototype

```
void tbb::detail::d2::join_node_function_objects_helper(std::index_sequence<Idx...>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1833977"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2498 · function

```
tbb::detail::d2::join_node::join_node(graph & g)
```

AST · строки 2498–2498

```
2498 Инициализирует — : unfolded_type(g)
2498 Пустое тело функции.
```

<a id="sym-1833978"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2502 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1>)
```

Границы Ctags · строки 2502–2506

```
2504 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833979"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2508 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2>)
```

Границы Ctags · строки 2508–2512

```
2510 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833980"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2514 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3>)
```

Границы Ctags · строки 2514–2518

```
2516 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833981"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2520 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3,__TBB_B4>)
```

Границы Ctags · строки 2520–2525

```
2523 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833982"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2529 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3,__TBB_B4,__TBB_B5>)
```

Границы Ctags · строки 2529–2534

```
2532 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833983"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2539 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3,__TBB_B4,__TBB_B5,__TBB_B6>)
```

Границы Ctags · строки 2539–2544

```
2542 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833984"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2549 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3,__TBB_B4,__TBB_B5,__TBB_B6,__TBB_B7>)
```

Границы Ctags · строки 2549–2554

```
2552 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833985"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2559 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3,__TBB_B4,__TBB_B5,__TBB_B6,__TBB_B7,__TBB_B8>)
```

Границы Ctags · строки 2559–2564

```
2562 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833986"></a>

## tbb::detail::d2::join_node::__TBB_requires

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2569 · function

```
tbb::detail::d2::join_node::__TBB_requires(join_node_functions<OutputTuple,K,__TBB_B0,__TBB_B1,__TBB_B2,__TBB_B3,__TBB_B4,__TBB_B5,__TBB_B6,__TBB_B7,__TBB_B8,__TBB_B9>)
```

Границы Ctags · строки 2569–2574

```
2572 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833987"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2586 · function

```
tbb::detail::d2::join_node::join_node(const node_set<Args...> & nodes,Bodies...bodies)
```

Передаёт управление make_edges_in_order с аргументами nodes, *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2586–2589

```
2588 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833988"></a>

## tbb::detail::d2::join_node::join_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2592 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::join_node::join_node(const join_node & other)
```

Границы Ctags · строки 2592–2595

```
2593 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_JOIN_NODE_TAG_MATCHING, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833989"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2616 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(graph & g)
```

Границы Ctags · строки 2616–2619

```
2617 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833990"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2623 · function

```
tbb::detail::d2::indexer_node::indexer_node(const node_set<Args...> & nodes)
```

AST · строки 2623–2625

```
2623 Инициализирует — : indexer_node(nodes.graph_reference())
2624 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833991"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2629 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(const indexer_node & other)
```

Границы Ctags · строки 2629–2632

```
2630 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833992"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2643 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(graph & g)
```

Границы Ctags · строки 2643–2646

```
2644 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833993"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2650 · function

```
tbb::detail::d2::indexer_node::indexer_node(const node_set<Args...> & nodes)
```

AST · строки 2650–2652

```
2650 Инициализирует — : indexer_node(nodes.graph_reference())
2651 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833994"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2656 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(const indexer_node & other)
```

Границы Ctags · строки 2656–2659

```
2657 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833995"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2671 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(graph & g)
```

Границы Ctags · строки 2671–2674

```
2672 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833996"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2678 · function

```
tbb::detail::d2::indexer_node::indexer_node(const node_set<Args...> & nodes)
```

AST · строки 2678–2680

```
2678 Инициализирует — : indexer_node(nodes.graph_reference())
2679 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1833997"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2684 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(const indexer_node & other)
```

Границы Ctags · строки 2684–2687

```
2685 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833998"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2699 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(graph & g)
```

Границы Ctags · строки 2699–2702

```
2700 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

<a id="sym-1833999"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2706 · function

```
tbb::detail::d2::indexer_node::indexer_node(const node_set<Args...> & nodes)
```

AST · строки 2706–2708

```
2706 Инициализирует — : indexer_node(nodes.graph_reference())
2707 Вызывает make_edges_in_order(nodes, *this)
```

<a id="sym-1834000"></a>

## tbb::detail::d2::indexer_node::indexer_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/flow_graph.h, строка 2712 · function

```
__TBB_NOINLINE_SYM tbb::detail::d2::indexer_node::indexer_node(const indexer_node & other)
```

Границы Ctags · строки 2712–2715

```
2713 Вызывает fgt_multiinput_node<N>( CODEPTR(), FLOW_INDEXER_NODE, &this->my_graph, this->input_ports(), static_cast< sender< output_type > *>(this) )
```

