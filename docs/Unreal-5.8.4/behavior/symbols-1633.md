# Записи 1632001–1633000

[По модулям](README.md) · [Предыдущий том](symbols-1632.md) · [Следующий том](symbols-1634.md)

<a id="sym-1632001"></a>

## boost::container::multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2170 · prototype

```
const_iterator boost::container::multimap::upper_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632002"></a>

## boost::container::multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2175 · prototype

```
std::pair<iterator,iterator> boost::container::multimap::equal_range(const key_type & x)
```

Комментарий исходника

```
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632003"></a>

## boost::container::multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2180 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::multimap::equal_range(const key_type & x) const
```

Комментарий исходника

```
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632004"></a>

## boost::container::multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2189 · prototype

```
std::pair<iterator,iterator> boost::container::multimap::equal_range(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632005"></a>

## boost::container::multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2198 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::multimap::equal_range(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632006"></a>

## boost::container::multimap::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2203 · prototype

```
void boost::container::multimap::rebalance()
```

Комментарий исходника

```
! <b>Effects</b>: Rebalances the tree. It's a no-op for Red-Black and AVL trees.
!
! <b>Complexity</b>: Linear
```

<a id="sym-1632007"></a>

## boost::container::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2248 · prototype

```
boost::container::multimap(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632008"></a>

## boost::container::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2253 · prototype

```
boost::container::multimap(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632009"></a>

## boost::container::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2271 · prototype

```
boost::container::multimap(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632010"></a>

## boost::container::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2278 · prototype

```
boost::container::multimap(ordered_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632011"></a>

## boost::container::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2283 · prototype

```
boost::container::multimap(ordered_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632012"></a>

## boost::container::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2301 · prototype

```
boost::container::multimap(ordered_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632013"></a>

## boost::container::new_allocator::new_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 67 · function

```
boost::container::new_allocator::new_allocator()
```

Границы Ctags · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1632014"></a>

## boost::container::new_allocator::new_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 72 · function

```
boost::container::new_allocator::new_allocator(const new_allocator &)
```

AST · строки 72–73

```
73 Пустое тело функции.
```

<a id="sym-1632015"></a>

## boost::container::new_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 77 · function

```
new_allocator & boost::container::new_allocator::operator =(const new_allocator &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 77–80

```
79 Возвращает *this
```

<a id="sym-1632016"></a>

## boost::container::new_allocator::new_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 85 · function

```
boost::container::new_allocator::new_allocator(const new_allocator<T2> &)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-1632017"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 90 · function

```
void boost::container::swap(new_allocator &,new_allocator &)
```

Границы Ctags · строки 90–91

```
91 Пустое тело функции.
```

<a id="sym-1632018"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 95 · function

```
bool boost::container::operator ==(const new_allocator &,const new_allocator &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 95–96

```
96 Возвращает true
```

<a id="sym-1632019"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 100 · function

```
bool boost::container::operator !=(const new_allocator &,const new_allocator &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 100–101

```
101 Возвращает false
```

<a id="sym-1632020"></a>

## boost::container::new_allocator::new_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 132 · function

```
boost::container::new_allocator::new_allocator()
```

AST · строки 132–133

```
133 Пустое тело функции.
```

<a id="sym-1632021"></a>

## boost::container::new_allocator::new_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 137 · function

```
boost::container::new_allocator::new_allocator(const new_allocator &)
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-1632022"></a>

## boost::container::new_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 142 · function

```
new_allocator & boost::container::new_allocator::operator =(const new_allocator &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 142–143

```
143 Возвращает *this
```

<a id="sym-1632023"></a>

## boost::container::new_allocator::new_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 148 · function

```
boost::container::new_allocator::new_allocator(const new_allocator<T2> &)
```

AST · строки 148–149

```
149 Пустое тело функции.
```

<a id="sym-1632024"></a>

## boost::container::new_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 153 · function

```
pointer boost::container::new_allocator::allocate(size_type count)
```

AST · строки 153–159

```
155 Объявляет — const std::size_t max_count = std::size_t(-1)/(2*sizeof(T));
156 Если (BOOST_UNLIKELY(count > max_count))
157   Вызывает throw_bad_alloc()
158 Возвращает static_cast<T*>(::operator new(count*sizeof(T)))
```

<a id="sym-1632025"></a>

## boost::container::new_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 163 · function

```
void boost::container::new_allocator::deallocate(pointer ptr,size_type n)
```

AST · строки 163–171

```
165 Операция — (void)n
166 Ветка препроцессора — # if __cpp_sized_deallocation
167   Вызывает ::operator delete((void*)ptr, n * sizeof(T))
168   Ветка препроцессора — #else
169     Вызывает ::operator delete((void*)ptr)
```

<a id="sym-1632026"></a>

## boost::container::new_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 175 · function

```
size_type boost::container::new_allocator::max_size() const
```

Границы Ctags · строки 175–176

```
176 Возвращает std::size_t(-1)/(2*sizeof(T))
```

<a id="sym-1632027"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 180 · function

```
void boost::container::swap(new_allocator &,new_allocator &)
```

Границы Ctags · строки 180–181

```
181 Пустое тело функции.
```

<a id="sym-1632028"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 185 · function

```
bool boost::container::operator ==(const new_allocator &,const new_allocator &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 185–186

```
186 Возвращает true
```

<a id="sym-1632029"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/new_allocator.hpp, строка 190 · function

```
bool boost::container::operator !=(const new_allocator &,const new_allocator &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 190–191

```
191 Возвращает false
```

<a id="sym-1632030"></a>

## boost::container::node_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 110 · prototype

```
node_allocator & boost::container::node_allocator::operator =(const node_allocator<T2,N2> &)
```

Комментарий исходника

```
!Not assignable from related node_allocator
```

<a id="sym-1632031"></a>

## boost::container::node_allocator::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 117 · function

```
boost::container::node_allocator::node_allocator()
```

Границы Ctags · строки 117–118

```
118 Пустое тело функции.
```

<a id="sym-1632032"></a>

## boost::container::node_allocator::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 121 · function

```
boost::container::node_allocator::node_allocator(const node_allocator &)
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-1632033"></a>

## boost::container::node_allocator::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 126 · function

```
boost::container::node_allocator::node_allocator(const node_allocator<T2,NodesPerBlock,Version> &)
```

AST · строки 126–132

```
132 Пустое тело функции.
```

<a id="sym-1632034"></a>

## boost::container::node_allocator::~node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 135 · function

```
boost::container::node_allocator::~node_allocator()
```

AST · строки 135–136

```
136 Пустое тело функции.
```

<a id="sym-1632035"></a>

## boost::container::node_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 140 · function

```
size_type boost::container::node_allocator::max_size() const
```

AST · строки 140–141

```
141 Возвращает size_type(-1)/sizeof(T)
```

<a id="sym-1632036"></a>

## boost::container::node_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 145 · function

```
pointer boost::container::node_allocator::allocate(size_type count,const void * =0)
```

AST · строки 145–162

```
147 Если (BOOST_UNLIKELY(count > this->max_size()))
148   Вызывает boost::container::throw_bad_alloc()
150 Если (Version == 1 && count == 1)
151   Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
153   Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
154   Возвращает pointer(static_cast<T*>(singleton_t::instance().allocate_node()))
156 Иначе
157   Объявляет — void *ret = dlmalloc_malloc(count*sizeof(T));
158   Если (BOOST_UNLIKELY(!ret))
159     Вызывает boost::container::throw_bad_alloc()
160   Возвращает static_cast<pointer>(ret)
```

<a id="sym-1632037"></a>

## boost::container::node_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 166 · function

```
void boost::container::node_allocator::deallocate(const pointer & ptr,size_type count)
```

AST · строки 166–178

```
168 Операция — (void)count
169 Если (Version == 1 && count == 1)
170   Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
172   Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
173   Вызывает singleton_t::instance().deallocate_node(ptr)
175 Иначе
176   Вызывает dlmalloc_free(ptr)
```

<a id="sym-1632038"></a>

## boost::container::node_allocator::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 181 · function

```
void boost::container::node_allocator::deallocate_free_blocks()
```

Границы Ctags · строки 181–187

```
183 Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
185 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
186 Вызывает singleton_t::instance().deallocate_free_blocks()
```

<a id="sym-1632039"></a>

## boost::container::node_allocator::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 189 · function

```
pointer boost::container::node_allocator::allocation_command(allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 189–197

```
192 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
193 Объявляет — pointer ret = this->priv_allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse);
194 Если (BOOST_UNLIKELY(!ret && !(command & BOOST_CONTAINER_NOTHROW_ALLOCATION)))
195   Вызывает boost::container::throw_bad_alloc()
196 Возвращает ret
```

<a id="sym-1632040"></a>

## boost::container::node_allocator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 201 · function

```
size_type boost::container::node_allocator::size(pointer p) const
```

Границы Ctags · строки 201–205

```
203 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
204 Возвращает dlmalloc_size(p)
```

<a id="sym-1632041"></a>

## boost::container::node_allocator::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 210 · function

```
pointer boost::container::node_allocator::allocate_one()
```

AST · строки 210–217

```
212 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
213 Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
215 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
216 Возвращает (pointer)singleton_t::instance().allocate_node()
```

<a id="sym-1632042"></a>

## boost::container::node_allocator::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 221 · function

```
void boost::container::node_allocator::allocate_individual(std::size_t num_elements,multiallocation_chain & chain)
```

AST · строки 221–233

```
223 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
224 Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
226 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
227 Объявляет — typename shared_pool_t::multiallocation_chain ch;
228 Вызывает singleton_t::instance().allocate_nodes(num_elements, ch)
229 Вызывает chain.incorporate_after(chain.before_begin() , (T*)boost::movelib::iterator_to_raw_pointer(ch.begin()) , (T*)boost::movelib::iterator_to_raw_pointer(ch.last()) , ch.size())
```

<a id="sym-1632043"></a>

## boost::container::node_allocator::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 238 · function

```
void boost::container::node_allocator::deallocate_one(pointer p)
```

AST · строки 238–245

```
240 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
241 Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
243 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
244 Вызывает singleton_t::instance().deallocate_node(p)
```

<a id="sym-1632044"></a>

## boost::container::node_allocator::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 247 · function

```
void boost::container::node_allocator::deallocate_individual(multiallocation_chain & chain)
```

AST · строки 247–258

```
249 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
250 Операция — typedef dtl::shared_node_pool <sizeof(T), NodesPerBlock> shared_pool_t;
252 Операция — typedef dtl::singleton_default<shared_pool_t> singleton_t;
253 Объявляет — typename shared_pool_t::multiallocation_chain ch ( boost::movelib::iterator_to_raw_pointer(chain.begin()) , boost::movelib::iterator_to_raw_pointer(chain.last()) , chain.size());
257 Вызывает singleton_t::instance().deallocate_nodes(ch)
```

<a id="sym-1632045"></a>

## boost::container::node_allocator::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 262 · function

```
void boost::container::node_allocator::allocate_many(size_type elem_size,std::size_t n_elements,multiallocation_chain & chain)
```

AST · строки 262–274

```
264 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
265 Объявляет — dlmalloc_memchain ch;
266 Вызывает BOOST_CONTAINER_MEMCHAIN_INIT(&ch)
267 Если (BOOST_UNLIKELY(!dlmalloc_multialloc_nodes(n_elements, elem_size*sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS, &ch)))
268   Вызывает boost::container::throw_bad_alloc()
270 Вызывает chain.incorporate_after( chain.before_begin() , (T*)BOOST_CONTAINER_MEMCHAIN_LASTMEM(&ch) , (T*)BOOST_CONTAINER_MEMCHAIN_LASTMEM(&ch) , BOOST_CONTAINER_MEMCHAIN_SIZE(&ch))
```

<a id="sym-1632046"></a>

## boost::container::node_allocator::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 278 · function

```
void boost::container::node_allocator::allocate_many(const size_type * elem_sizes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 278–290

```
280 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
281 Объявляет — dlmalloc_memchain ch;
282 Вызывает dlmalloc_multialloc_arrays(n_elements, elem_sizes, sizeof(T), BOOST_CONTAINER_DL_MULTIALLOC_DEFAULT_CONTIGUOUS, &ch)
283 Если (BOOST_UNLIKELY(BOOST_CONTAINER_MEMCHAIN_EMPTY(&ch)))
284   Вызывает boost::container::throw_bad_alloc()
286 Вызывает chain.incorporate_after( chain.before_begin() , (T*)BOOST_CONTAINER_MEMCHAIN_LASTMEM(&ch) , (T*)BOOST_CONTAINER_MEMCHAIN_LASTMEM(&ch) , BOOST_CONTAINER_MEMCHAIN_SIZE(&ch))
```

<a id="sym-1632047"></a>

## boost::container::node_allocator::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 292 · function

```
void boost::container::node_allocator::deallocate_many(multiallocation_chain & chain)
```

AST · строки 292–301

```
294 Вызывает BOOST_CONTAINER_STATIC_ASSERT(( Version > 1 ))
295 Объявляет — void *first = boost::movelib::iterator_to_raw_pointer(chain.begin());
296 Объявляет — void *last = boost::movelib::iterator_to_raw_pointer(chain.last());
297 Объявляет — size_t num = chain.size();
298 Объявляет — dlmalloc_memchain ch;
299 Вызывает BOOST_CONTAINER_MEMCHAIN_INIT_FROM(&ch, first, last, num)
300 Вызывает dlmalloc_multidealloc(&ch)
```

<a id="sym-1632048"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 305 · function

```
void boost::container::swap(self_t &,self_t &)
```

Границы Ctags · строки 305–306

```
306 Пустое тело функции.
```

<a id="sym-1632049"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 310 · function

```
bool boost::container::operator ==(const node_allocator &,const node_allocator &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 310–311

```
311 Возвращает true
```

<a id="sym-1632050"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 315 · function

```
bool boost::container::operator !=(const node_allocator &,const node_allocator &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 315–316

```
316 Возвращает false
```

<a id="sym-1632051"></a>

## boost::container::node_allocator::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_allocator.hpp, строка 319 · function

```
pointer boost::container::node_allocator::priv_allocation_command(allocation_type command,std::size_t limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 319–339

```
324 Объявляет — std::size_t const preferred_size = prefer_in_recvd_out_size;
325 Объявляет — dlmalloc_command_ret_t ret = {0 , 0};
326 Если ((limit_size > this->max_size()) || (preferred_size > this->max_size()))
327   Возвращает pointer()
329 Объявляет — std::size_t l_size = limit_size*sizeof(T);
330 Объявляет — std::size_t p_size = preferred_size*sizeof(T);
331 Объявляет — std::size_t r_size;
333 Объявляет — void* reuse_ptr_void = reuse;
334 Записывает в ret значение dlmalloc_allocation_command(command, sizeof(T), l_size, p_size, &r_size, reuse_ptr_void)
335 Записывает в reuse значение static_cast<T*>(reuse_ptr_void)
337 Записывает в prefer_in_recvd_out_size значение r_size/sizeof(T)
338 Возвращает (pointer)ret.first
```

<a id="sym-1632052"></a>

## boost::container::node_handle_friend::destroy_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 69 · function

```
void boost::container::node_handle_friend::destroy_alloc(NH & nh)
```

Передаёт управление nh.destroy_alloc без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–70

```
70 Вызывает nh.destroy_alloc()
```

<a id="sym-1632053"></a>

## boost::container::node_handle_friend::get_node_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 73 · function

```
NH::node_pointer & boost::container::node_handle_friend::get_node_pointer(NH & nh)
```

Возвращает результат nh.get_node_pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–74

```
74 Возвращает nh.get_node_pointer()
```

<a id="sym-1632054"></a>

## boost::container::node_handle::move_construct_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 129 · function

```
void boost::container::node_handle::move_construct_alloc(nallocator_type & al)
```

AST · строки 129–130

```
130 Операция — ::new((void*)m_nalloc_storage.data, boost_container_new_t()) nallocator_type(::boost::move(al))
```

<a id="sym-1632055"></a>

## boost::container::node_handle::destroy_deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 132 · function

```
void boost::container::node_handle::destroy_deallocate_node()
```

AST · строки 132–136

```
134 Вызывает boost::movelib::to_raw_pointer(m_ptr)->destructor(this->node_alloc())
135 Вызывает nator_traits::deallocate(this->node_alloc(), m_ptr, 1u)
```

<a id="sym-1632056"></a>

## boost::container::node_handle::move_construct_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 139 · function

```
void boost::container::node_handle::move_construct_end(OtherNodeHandle & nh)
```

AST · строки 139–147

```
141 Если (m_ptr)
142   Операция — ::new ((void*)m_nalloc_storage.data, boost_container_new_t()) nallocator_type(::boost::move(nh.node_alloc()))
143   Вызывает node_handle_friend::destroy_alloc(nh)
144   Записывает в node_handle_friend::get_node_pointer(nh) значение node_pointer()
146 Вызывает BOOST_ASSERT(nh.empty())
```

<a id="sym-1632057"></a>

## boost::container::node_handle::destroy_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 149 · function

```
void boost::container::node_handle::destroy_alloc()
```

AST · строки 149–150

```
150 Вызывает move_detail::launder_cast<nallocator_type*>(&m_nalloc_storage)->~nallocator_type()
```

<a id="sym-1632058"></a>

## boost::container::node_handle::get_node_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 152 · function

```
node_pointer & boost::container::node_handle::get_node_pointer()
```

Границы Ctags · строки 152–153

```
153 Возвращает m_ptr
```

<a id="sym-1632059"></a>

## boost::container::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 161 · function

```
BOOST_CXX14_CONSTEXPR boost::container::node_handle::node_handle()
```

Границы Ctags · строки 161–163

```
163 Пустое тело функции.
```

<a id="sym-1632060"></a>

## boost::container::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 167 · function

```
boost::container::node_handle::node_handle(node_pointer p,const nallocator_type & al)
```

AST · строки 167–173

```
168 Инициализирует — : m_ptr(p)
170 Если (m_ptr)
171   Операция — ::new ((void*)m_nalloc_storage.data, boost_container_new_t()) nallocator_type(al)
```

<a id="sym-1632061"></a>

## boost::container::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 184 · function

```
boost::container::node_handle::node_handle(BOOST_RV_REF_BEG node_handle<NodeAllocator,KeyMapped2> BOOST_RV_REF_END nh,typename dtl::enable_if_c<((unsigned)dtl::is_same<KeyMapped,void>::value+(unsigned)dtl::is_same<KeyMapped2,void>::value)==1u>::type * =0)
```

AST · строки 184–190

```
189 Инициализирует — : m_ptr(nh.get())
190 Вызывает this->move_construct_end(nh)
```

<a id="sym-1632062"></a>

## boost::container::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 197 · function

```
boost::container::node_handle::node_handle(BOOST_RV_REF (node_handle)nh)
```

Передаёт управление this->move_construct_end с аргументами nh. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 197–199

```
199 Вызывает this->move_construct_end(nh)
```

<a id="sym-1632063"></a>

## boost::container::node_handle::~node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 204 · function

```
boost::container::node_handle::~node_handle()
```

AST · строки 204–210

```
206 Если (!this->empty())
207   Вызывает this->destroy_deallocate_node()
208   Вызывает this->destroy_alloc()
```

<a id="sym-1632064"></a>

## boost::container::node_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 224 · function

```
node_handle & boost::container::node_handle::operator =(BOOST_RV_REF (node_handle)nh)
```

Границы Ctags · строки 224–252

```
226 Вызывает BOOST_ASSERT(this->empty() || nator_traits::propagate_on_container_move_assignment::value || nator_traits::equal(node_alloc(), nh.node_alloc()))
229 Объявляет — bool const was_this_non_null = !this->empty();
230 Объявляет — bool const was_nh_non_null = !nh.empty();
232 Если (was_nh_non_null)
233   Если (was_this_non_null)
234     Вызывает this->destroy_deallocate_node()
235     Вложенное определение — BOOST_IF_CONSTEXPR(nator_traits::propagate_on_container_move_assignment::value){
239   Иначе
240     Вызывает this->move_construct_alloc(nh.node_alloc())
242   Записывает в m_ptr значение nh.m_ptr
243   Записывает в nh.m_ptr значение node_pointer()
244   Вызывает nh.destroy_alloc()
246 Иначе
246   Если (was_this_non_null)
247     Вызывает this->destroy_deallocate_node()
248     Вызывает this->destroy_alloc()
249     Записывает в m_ptr значение node_pointer()
251 Возвращает *this
```

<a id="sym-1632065"></a>

## boost::container::node_handle::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 259 · function

```
value_type & boost::container::node_handle::value() const
```

Границы Ctags · строки 259–264

```
261 Вызывает BOOST_CONTAINER_STATIC_ASSERT((dtl::is_same<KeyMapped, void>::value))
262 Вызывает BOOST_ASSERT(!empty())
263 Возвращает m_ptr->get_data()
```

<a id="sym-1632066"></a>

## boost::container::node_handle::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 274 · function

```
key_type & boost::container::node_handle::key() const
```

Границы Ctags · строки 274–279

```
276 Вызывает BOOST_CONTAINER_STATIC_ASSERT((!dtl::is_same<KeyMapped, void>::value))
277 Вызывает BOOST_ASSERT(!empty())
278 Возвращает const_cast<key_type &>(KeyMapped().key_of_value(m_ptr->get_data()))
```

<a id="sym-1632067"></a>

## boost::container::node_handle::mapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 287 · function

```
mapped_type & boost::container::node_handle::mapped() const
```

Границы Ctags · строки 287–292

```
289 Вызывает BOOST_CONTAINER_STATIC_ASSERT((!dtl::is_same<KeyMapped, void>::value))
290 Вызывает BOOST_ASSERT(!empty())
291 Возвращает KeyMapped().mapped_of_value(m_ptr->get_data())
```

<a id="sym-1632068"></a>

## boost::container::node_handle::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 299 · function

```
allocator_type boost::container::node_handle::get_allocator() const
```

AST · строки 299–303

```
301 Вызывает BOOST_ASSERT(!empty())
302 Возвращает this->node_alloc()
```

<a id="sym-1632069"></a>

## boost::container::node_handle::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 308 · function

```
boost::container::node_handle::operator bool() const
```

Границы Ctags · строки 308–314

```
314 Возвращает m_ptr ? &bool_conversion::for_bool : explicit_bool_arg(0)
```

<a id="sym-1632070"></a>

## boost::container::node_handle::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 318 · function

```
bool boost::container::node_handle::empty() const
```

Возвращает результат применения оператора ! к this->m_ptr.

Границы Ctags · строки 318–321

```
320 Возвращает !this->m_ptr
```

<a id="sym-1632071"></a>

## boost::container::node_handle::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 328 · function

```
void boost::container::node_handle::swap(node_handle & nh)
```

Границы Ctags · строки 328–354

```
331 Вызывает BOOST_ASSERT(this->empty() || nh.empty() || nator_traits::propagate_on_container_swap::value || nator_traits::equal(node_alloc(), nh.node_alloc()))
334 Объявляет — bool const was_this_non_null = !this->empty();
335 Объявляет — bool const was_nh_non_null = !nh.empty();
337 Если (was_nh_non_null)
338   Если (was_this_non_null)
339     Вложенное определение — BOOST_IF_CONSTEXPR(nator_traits::propagate_on_container_swap::value){
343   Иначе
344     Вызывает this->move_construct_alloc(nh.node_alloc())
345     Вызывает nh.destroy_alloc()
348 Иначе
348   Если (was_this_non_null)
349     Вызывает nh.move_construct_alloc(this->node_alloc())
350     Вызывает this->destroy_alloc()
353 Вызывает ::boost::adl_move_swap(m_ptr, nh.m_ptr)
```

<a id="sym-1632072"></a>

## boost::container::node_handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 362 · function

```
node_pointer boost::container::node_handle::release()
```

Границы Ctags · строки 362–369

```
364 Объявляет — node_pointer p(m_ptr);
365 Записывает в m_ptr значение node_pointer()
366 Если (p)
367   Вызывает this->destroy_alloc()
368 Возвращает p
```

<a id="sym-1632073"></a>

## boost::container::node_handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 374 · function

```
node_pointer boost::container::node_handle::get() const
```

Границы Ctags · строки 374–377

```
376 Возвращает m_ptr
```

<a id="sym-1632074"></a>

## boost::container::node_handle::node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 382 · function

```
nallocator_type & boost::container::node_handle::node_alloc()
```

Границы Ctags · строки 382–386

```
384 Вызывает BOOST_ASSERT(!empty())
385 Возвращает *move_detail::launder_cast<nallocator_type*>(&m_nalloc_storage)
```

<a id="sym-1632075"></a>

## boost::container::node_handle::node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 392 · function

```
const nallocator_type & boost::container::node_handle::node_alloc() const
```

Границы Ctags · строки 392–396

```
394 Вызывает BOOST_ASSERT(!empty())
395 Возвращает *move_detail::launder_cast<const nallocator_type*>(&m_nalloc_storage)
```

<a id="sym-1632076"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 400 · function

```
void boost::container::swap(node_handle & x,node_handle & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 400–401

```
401 Вызывает x.swap(y)
```

<a id="sym-1632077"></a>

## boost::container::insert_return_type_base::insert_return_type_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 421 · function

```
boost::container::insert_return_type_base::insert_return_type_base()
```

AST · строки 421–423

```
422 Инициализирует — : inserted(false), position(), node()
423 Пустое тело функции.
```

<a id="sym-1632078"></a>

## boost::container::insert_return_type_base::insert_return_type_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 425 · function

```
boost::container::insert_return_type_base::insert_return_type_base(BOOST_RV_REF (insert_return_type_base)other)
```

Границы Ctags · строки 425–427

```
427 Пустое тело функции.
```

<a id="sym-1632079"></a>

## boost::container::insert_return_type_base::insert_return_type_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 430 · function

```
boost::container::insert_return_type_base::insert_return_type_base(bool insert,RelatedIt it,BOOST_RV_REF (RelatedNode)n)
```

AST · строки 430–432

```
431 Инициализирует — : inserted(insert), position(it), node(boost::move(n))
432 Пустое тело функции.
```

<a id="sym-1632080"></a>

## boost::container::insert_return_type_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/node_handle.hpp, строка 434 · function

```
insert_return_type_base & boost::container::insert_return_type_base::operator =(BOOST_RV_REF (insert_return_type_base)other)
```

Границы Ctags · строки 434–440

```
436 Записывает в inserted значение other.inserted
437 Записывает в position значение other.position
438 Записывает в node значение boost::move(other.node)
439 Возвращает *this
```

<a id="sym-1632081"></a>

## boost::container::pmr::new_delete_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/global_resource.hpp, строка 33 · prototype

```
BOOST_CONTAINER_DECL memory_resource * boost::container::pmr::new_delete_resource()
```

Комментарий исходника

```
! <b>Returns</b>: A pointer to a static-duration object of a type derived from
!   memory_resource that can serve as a resource for allocating memory using
!   global `operator new` and global `operator delete`. The same value is returned every time this function
!   is called. For return value p and memory resource r, p->is_equal(r) returns &r == p.
```

<a id="sym-1632082"></a>

## boost::container::pmr::null_memory_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/global_resource.hpp, строка 39 · prototype

```
BOOST_CONTAINER_DECL memory_resource * boost::container::pmr::null_memory_resource()
```

Комментарий исходника

```
! <b>Returns</b>: A pointer to a static-duration object of a type derived from
!   memory_resource for which allocate() always throws bad_alloc and for which
!   deallocate() has no effect. The same value is returned every time this function
!   is called. For return value p and memory resource r, p->is_equal(r) returns &r == p.
```

<a id="sym-1632083"></a>

## boost::container::pmr::set_default_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/global_resource.hpp, строка 51 · prototype

```
BOOST_CONTAINER_DECL memory_resource * boost::container::pmr::set_default_resource(memory_resource * r)
```

Комментарий исходника

```
! <b>Effects</b>: If r is non-null, sets the value of the default memory resource
!   pointer to r, otherwise sets the default memory resource pointer to new_delete_resource().
!
! <b>Postconditions</b>: get_default_resource() == r.
!
! <b>Returns</b>: The previous value of the default memory resource pointer.
!
! <b>Remarks</b>: Calling the set_default_resource and get_default_resource functions shall
!   not incur a data race. A call to the set_default_resource function shall synchronize
!   with subsequent calls to the set_default_resource and get_default_resource functions.
```

<a id="sym-1632084"></a>

## boost::container::pmr::get_default_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/global_resource.hpp, строка 55 · prototype

```
BOOST_CONTAINER_DECL memory_resource * boost::container::pmr::get_default_resource()
```

Комментарий исходника

```
! <b>Returns</b>: The current value of the default
!   memory resource pointer.
```

<a id="sym-1632085"></a>

## boost::container::pmr::memory_resource::~memory_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 40 · function

```
boost::container::pmr::memory_resource::~memory_resource()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1632086"></a>

## boost::container::pmr::memory_resource::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 44 · function

```
void * boost::container::pmr::memory_resource::allocate(std::size_t bytes,std::size_t alignment=max_align)
```

AST · строки 44–49

```
48 Возвращает ::operator new(bytes, this->do_allocate(bytes, alignment), boost_container_new_t())
```

<a id="sym-1632087"></a>

## boost::container::pmr::memory_resource::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 53 · function

```
void boost::container::pmr::memory_resource::deallocate(void * p,std::size_t bytes,std::size_t alignment=max_align)
```

Возвращает результат this->do_deallocate с аргументами p, bytes, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–54

```
54 Возвращает this->do_deallocate(p, bytes, alignment)
```

<a id="sym-1632088"></a>

## boost::container::pmr::memory_resource::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 58 · function

```
bool boost::container::pmr::memory_resource::is_equal(const memory_resource & other) const
```

Возвращает результат this->do_is_equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–59

```
59 Возвращает this->do_is_equal(other)
```

<a id="sym-1632089"></a>

## boost::container::pmr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 65 · function

```
bool boost::container::pmr::operator ==(const memory_resource & a,const memory_resource & b)
```

Границы Ctags · строки 65–66

```
66 Возвращает &a == &b || a.is_equal(b)
```

<a id="sym-1632090"></a>

## boost::container::pmr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 70 · function

```
bool boost::container::pmr::operator !=(const memory_resource & a,const memory_resource & b)
```

Границы Ctags · строки 70–71

```
71 Возвращает !(a == b)
```

<a id="sym-1632091"></a>

## boost::container::pmr::memory_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 95 · prototype

```
void * boost::container::pmr::memory_resource::do_allocate(std::size_t bytes,std::size_t alignment)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1632092"></a>

## boost::container::pmr::memory_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 104 · prototype

```
void boost::container::pmr::memory_resource::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1632093"></a>

## boost::container::pmr::memory_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 112 · prototype

```
bool boost::container::pmr::memory_resource::do_is_equal(const memory_resource & other) const
```

Комментарий исходника

```
! <b>Returns</b>: A derived class shall implement this function to return true if memory
!   allocated from this can be deallocated from other and vice-versa; otherwise it shall
!   return false. <i>[Note: The most-derived type of other might not match the type of this.
!   For a derived class, D, a typical implementation of this function will compute
!   `dynamic_cast<const D*>(&other)` and go no further (i.e., return false)
!   if it returns nullptr. - end note]</i>.
```

<a id="sym-1632094"></a>

## boost::container::pmr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 119 · function

```
bool boost::container::pmr::operator ==(const memory_resource & a,const memory_resource & b)
```

AST · строки 119–120

```
120 Возвращает &a == &b || a.is_equal(b)
```

<a id="sym-1632095"></a>

## boost::container::pmr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/memory_resource.hpp, строка 124 · function

```
bool boost::container::pmr::operator !=(const memory_resource & a,const memory_resource & b)
```

AST · строки 124–125

```
125 Возвращает !(a == b)
```

<a id="sym-1632096"></a>

## boost::container::pmr::monotonic_buffer_resource::increase_next_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 62 · prototype

```
void boost::container::pmr::monotonic_buffer_resource::increase_next_buffer()
```

Комментарий исходника

```
@cond
```

<a id="sym-1632097"></a>

## boost::container::pmr::monotonic_buffer_resource::increase_next_buffer_at_least_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 63 · prototype

```
void boost::container::pmr::monotonic_buffer_resource::increase_next_buffer_at_least_to(std::size_t minimum_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632098"></a>

## boost::container::pmr::monotonic_buffer_resource::allocate_from_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 64 · prototype

```
void * boost::container::pmr::monotonic_buffer_resource::allocate_from_current(std::size_t aligner,std::size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632099"></a>

## boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 89 · prototype

```
boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource(std::size_t initial_size,memory_resource * upstream=0)
```

Комментарий исходника

```
! <b>Requires</b>: `upstream` shall be the address of a valid memory resource or `nullptr`
!   and `initial_size` shall be greater than zero.
!
! <b>Effects</b>: If `upstream` is not nullptr, sets the internal resource to `upstream`,
!   to get_default_resource() otherwise. Sets the internal `current_buffer` to `nullptr` and
!   `next_buffer_size` to at least `initial_size`.
```

<a id="sym-1632100"></a>

## boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 98 · prototype

```
boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource(void * buffer,std::size_t buffer_size,memory_resource * upstream=0)
```

Комментарий исходника

```
! <b>Requires</b>: `upstream` shall be the address of a valid memory resource or `nullptr`,
!   `buffer_size` shall be no larger than the number of bytes in buffer.
!
! <b>Effects</b>: If `upstream` is not nullptr, sets the internal resource to `upstream`,
!   to get_default_resource() otherwise. Sets the internal `current_buffer` to `buffer`,
!   and `next_buffer_size` to `buffer_size` (but not less than an implementation-defined size),
!   then increases `next_buffer_size` by an implementation-defined growth factor (which need not be integral).
```

<a id="sym-1632101"></a>

## boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 101 · prototype

```
boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource(const monotonic_buffer_resource &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1632102"></a>

## boost::container::pmr::monotonic_buffer_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 102 · prototype

```
monotonic_buffer_resource boost::container::pmr::monotonic_buffer_resource::operator =(const monotonic_buffer_resource &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1632103"></a>

## boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 105 · prototype

```
boost::container::pmr::monotonic_buffer_resource::monotonic_buffer_resource(const monotonic_buffer_resource &)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается monotonic_buffer_resource (const monotonic_buffer_resource&). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1632104"></a>

## boost::container::pmr::monotonic_buffer_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 106 · prototype

```
monotonic_buffer_resource boost::container::pmr::monotonic_buffer_resource::operator =(const monotonic_buffer_resource &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632105"></a>

## boost::container::pmr::monotonic_buffer_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 117 · prototype

```
void boost::container::pmr::monotonic_buffer_resource::release()
```

Комментарий исходника

```
! <b>Effects</b>: `upstream_resource()->deallocate()` as necessary to release all allocated memory.
!   [Note: memory is released back to `upstream_resource()` even if some blocks that were allocated
!   from this have not been deallocated from this. - end note]
```

<a id="sym-1632106"></a>

## boost::container::pmr::monotonic_buffer_resource::upstream_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 121 · prototype

```
memory_resource * boost::container::pmr::monotonic_buffer_resource::upstream_resource() const
```

Комментарий исходника

```
! <b>Returns</b>: The value of
!   the internal resource.
```

<a id="sym-1632107"></a>

## boost::container::pmr::monotonic_buffer_resource::remaining_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 128 · prototype

```
std::size_t boost::container::pmr::monotonic_buffer_resource::remaining_storage(std::size_t alignment,std::size_t & wasted_due_to_alignment) const
```

Комментарий исходника

```
! <b>Returns</b>:
!   The number of bytes of storage available for the specified alignment and
!   the number of bytes wasted due to the requested alignment.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632108"></a>

## boost::container::pmr::monotonic_buffer_resource::remaining_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 134 · prototype

```
std::size_t boost::container::pmr::monotonic_buffer_resource::remaining_storage(std::size_t alignment=1u) const
```

Комментарий исходника

```
! <b>Returns</b>:
!   The number of bytes of storage available for the specified alignment.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632109"></a>

## boost::container::pmr::monotonic_buffer_resource::current_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 140 · prototype

```
const void * boost::container::pmr::monotonic_buffer_resource::current_buffer() const
```

Комментарий исходника

```
! <b>Returns</b>:
!   The address pointing to the start of the current free storage.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632110"></a>

## boost::container::pmr::monotonic_buffer_resource::next_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 147 · prototype

```
std::size_t boost::container::pmr::monotonic_buffer_resource::next_buffer_size() const
```

Комментарий исходника

```
! <b>Returns</b>:
!   The number of bytes that will be requested for the next buffer once the
!   current one is exhausted.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632111"></a>

## boost::container::pmr::monotonic_buffer_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 163 · prototype

```
void * boost::container::pmr::monotonic_buffer_resource::do_allocate(std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! <b>Returns</b>: A pointer to allocated storage with a size of at least `bytes`. The size
!   and alignment of the allocated memory shall meet the requirements for a class derived
!   from `memory_resource`.
!
! <b>Effects</b>: If the unused space in the internal `current_buffer` can fit a block with the specified
!   bytes and alignment, then allocate the return block from the internal `current_buffer`; otherwise sets
!   the internal `current_buffer` to `upstream_resource()->allocate(n, m)`, where `n` is not less than
!   `max(bytes, next_buffer_size)` and `m` is not less than alignment, and increase
!   `next_buffer_size` by an implementation-defined growth factor (which need not be integral),
!   then allocate the return block from the newly-allocated internal `current_buffer`.
!
! <b>Throws</b>: Nothing unless `upstream_resource()->allocate()` throws.
```

<a id="sym-1632112"></a>

## boost::container::pmr::monotonic_buffer_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 170 · prototype

```
void boost::container::pmr::monotonic_buffer_resource::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! <b>Effects</b>: None
!
! <b>Throws</b>: Nothing
!
! <b>Remarks</b>: Memory used by this resource increases monotonically until its destruction.
```

<a id="sym-1632113"></a>

## boost::container::pmr::monotonic_buffer_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/monotonic_buffer_resource.hpp, строка 174 · prototype

```
bool boost::container::pmr::monotonic_buffer_resource::do_is_equal(const memory_resource & other) const
```

Комментарий исходника

```
! <b>Returns</b>:
!   `this == dynamic_cast<const monotonic_buffer_resource*>(&other)`.
```

<a id="sym-1632114"></a>

## boost::container::pmr::polymorphic_allocator::polymorphic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 46 · function

```
boost::container::pmr::polymorphic_allocator::polymorphic_allocator()
```

Границы Ctags · строки 46–48

```
48 Пустое тело функции.
```

<a id="sym-1632115"></a>

## boost::container::pmr::polymorphic_allocator::polymorphic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 57 · function

```
boost::container::pmr::polymorphic_allocator::polymorphic_allocator(memory_resource * r)
```

AST · строки 57–59

```
58 Инициализирует — : m_resource(r)
59 Вызывает BOOST_ASSERT(r != 0)
```

<a id="sym-1632116"></a>

## boost::container::pmr::polymorphic_allocator::polymorphic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 63 · function

```
boost::container::pmr::polymorphic_allocator::polymorphic_allocator(const polymorphic_allocator & other)
```

AST · строки 63–65

```
64 Инициализирует — : m_resource(other.m_resource)
65 Пустое тело функции.
```

<a id="sym-1632117"></a>

## boost::container::pmr::polymorphic_allocator::polymorphic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 70 · function

```
boost::container::pmr::polymorphic_allocator::polymorphic_allocator(const polymorphic_allocator<U> & other)
```

AST · строки 70–72

```
71 Инициализирует — : m_resource(other.resource())
72 Пустое тело функции.
```

<a id="sym-1632118"></a>

## boost::container::pmr::polymorphic_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 76 · function

```
polymorphic_allocator & boost::container::pmr::polymorphic_allocator::operator =(const polymorphic_allocator & other)
```

Границы Ctags · строки 76–77

```
77 Записывает в m_resource значение other.m_resource
77 Возвращает *this
```

<a id="sym-1632119"></a>

## boost::container::pmr::polymorphic_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 81 · function

```
T * boost::container::pmr::polymorphic_allocator::allocate(size_t n)
```

AST · строки 81–82

```
82 Возвращает static_cast<T*>(m_resource->allocate(n*sizeof(T), ::boost::move_detail::alignment_of<T>::value))
```

<a id="sym-1632120"></a>

## boost::container::pmr::polymorphic_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 90 · function

```
void boost::container::pmr::polymorphic_allocator::deallocate(T * p,size_t n)
```

AST · строки 90–91

```
91 Вызывает m_resource->deallocate(p, n*sizeof(T), ::boost::move_detail::alignment_of<T>::value)
```

<a id="sym-1632121"></a>

## boost::container::pmr::polymorphic_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 104 · function

```
void boost::container::pmr::polymorphic_allocator::construct(U * p,BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 104–109

```
106 Объявляет — new_allocator<U> na;
107 Вызывает dtl::dispatch_uses_allocator (na, *this, p, ::boost::forward<Args>(args)...)
```

<a id="sym-1632122"></a>

## boost::container::pmr::polymorphic_allocator::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 124 · function

```
boost::container::pmr::polymorphic_allocator::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_PMR_POLYMORPHIC_ALLOCATOR_CONSTRUCT_CODE)
```

Границы Ctags · строки 124–133

```
133 Операция — (void)p
133 Вызывает p->~U()
```

<a id="sym-1632123"></a>

## boost::container::pmr::polymorphic_allocator::select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 137 · function

```
polymorphic_allocator boost::container::pmr::polymorphic_allocator::select_on_container_copy_construction() const
```

Возвращает результат polymorphic_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–138

```
138 Возвращает polymorphic_allocator()
```

<a id="sym-1632124"></a>

## boost::container::pmr::polymorphic_allocator::resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 142 · function

```
memory_resource * boost::container::pmr::polymorphic_allocator::resource() const
```

AST · строки 142–143

```
143 Возвращает m_resource
```

<a id="sym-1632125"></a>

## boost::container::pmr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 152 · function

```
bool boost::container::pmr::operator ==(const polymorphic_allocator<T1> & a,const polymorphic_allocator<T2> & b)
```

AST · строки 152–153

```
153 Возвращает *a.resource() == *b.resource()
```

<a id="sym-1632126"></a>

## boost::container::pmr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/polymorphic_allocator.hpp, строка 159 · function

```
bool boost::container::pmr::operator !=(const polymorphic_allocator<T1> & a,const polymorphic_allocator<T2> & b)
```

AST · строки 159–160

```
160 Возвращает *a.resource() != *b.resource()
```

<a id="sym-1632127"></a>

## boost::container::pmr::pool_options::pool_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/pool_options.hpp, строка 41 · function

```
boost::container::pmr::pool_options::pool_options()
```

AST · строки 41–43

```
42 Инициализирует — : max_blocks_per_chunk(0u), largest_required_pool_block(0u)
43 Пустое тело функции.
```

<a id="sym-1632128"></a>

## boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 99 · function

```
boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp()
```

Передаёт управление this->static_assert_if_not_char_allocator без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–100

```
100 Вызывает this->static_assert_if_not_char_allocator()
```

<a id="sym-1632129"></a>

## boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 104 · function

```
boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp(const resource_adaptor_imp & other)
```

AST · строки 104–106

```
105 Инициализирует — : ebo_alloc_t(other.ebo_alloc_t::get())
106 Пустое тело функции.
```

<a id="sym-1632130"></a>

## boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 110 · function

```
boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp(BOOST_RV_REF (resource_adaptor_imp)other)
```

Границы Ctags · строки 110–112

```
112 Пустое тело функции.
```

<a id="sym-1632131"></a>

## boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 116 · function

```
boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp(const Allocator & a2)
```

AST · строки 116–118

```
117 Инициализирует — : ebo_alloc_t(a2)
118 Вызывает this->static_assert_if_not_char_allocator()
```

<a id="sym-1632132"></a>

## boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 122 · function

```
boost::container::pmr::resource_adaptor_imp::resource_adaptor_imp(BOOST_RV_REF (Allocator)a2)
```

AST · строки 122–124

```
123 Инициализирует — : ebo_alloc_t(::boost::move(a2))
124 Вызывает this->static_assert_if_not_char_allocator()
```

<a id="sym-1632133"></a>

## boost::container::pmr::resource_adaptor_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 128 · function

```
resource_adaptor_imp & boost::container::pmr::resource_adaptor_imp::operator =(BOOST_COPY_ASSIGN_REF (resource_adaptor_imp)other)
```

Границы Ctags · строки 128–129

```
129 Записывает в this->ebo_alloc_t::get() значение other.ebo_alloc_t::get()
129 Возвращает *this
```

<a id="sym-1632134"></a>

## boost::container::pmr::resource_adaptor_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 133 · function

```
resource_adaptor_imp & boost::container::pmr::resource_adaptor_imp::operator =(BOOST_RV_REF (resource_adaptor_imp)other)
```

Границы Ctags · строки 133–134

```
134 Записывает в this->ebo_alloc_t::get() значение ::boost::move(other.ebo_alloc_t::get())
134 Возвращает *this
```

<a id="sym-1632135"></a>

## boost::container::pmr::resource_adaptor_imp::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 137 · function

```
allocator_type & boost::container::pmr::resource_adaptor_imp::get_allocator()
```

Возвращает результат this->ebo_alloc_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–138

```
138 Возвращает this->ebo_alloc_t::get()
```

<a id="sym-1632136"></a>

## boost::container::pmr::resource_adaptor_imp::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 141 · function

```
const allocator_type & boost::container::pmr::resource_adaptor_imp::get_allocator() const
```

Возвращает результат this->ebo_alloc_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 141–142

```
142 Возвращает this->ebo_alloc_t::get()
```

<a id="sym-1632137"></a>

## boost::container::pmr::resource_adaptor_imp::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 147 · function

```
void * boost::container::pmr::resource_adaptor_imp::do_allocate(std::size_t bytes,std::size_t alignment)
```

AST · строки 147–153

```
149 Если (alignment <= priv_guaranteed_allocator_alignment())
150   Возвращает this->ebo_alloc_t::get().allocate(bytes)
151 Иначе
152   Возвращает this->priv_aligned_alloc(bytes, alignment)
```

<a id="sym-1632138"></a>

## boost::container::pmr::resource_adaptor_imp::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 159 · function

```
void boost::container::pmr::resource_adaptor_imp::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

AST · строки 159–165

```
161 Если (alignment <= priv_guaranteed_allocator_alignment())
162   Вызывает this->ebo_alloc_t::get().deallocate((char*)p, bytes)
163 Иначе
164   Вызывает this->priv_aligned_dealloc(p, bytes, alignment)
```

<a id="sym-1632139"></a>

## boost::container::pmr::resource_adaptor_imp::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 170 · function

```
bool boost::container::pmr::resource_adaptor_imp::do_is_equal(const memory_resource & other) const
```

Границы Ctags · строки 170–174

```
172 Объявляет — const resource_adaptor_imp* p = dynamic_cast<const resource_adaptor_imp*>(&other);
173 Возвращает p && p->ebo_alloc_t::get() == this->ebo_alloc_t::get()
```

<a id="sym-1632140"></a>

## boost::container::pmr::resource_adaptor_imp::priv_aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 177 · function

```
void * boost::container::pmr::resource_adaptor_imp::priv_aligned_alloc(std::size_t bytes,std::size_t alignment)
```

AST · строки 177–192

```
180 Объявляет — void *const p = this->ebo_alloc_t::get().allocate(bytes + priv_extra_bytes_for_overalignment(alignment));
182 Если (0 != p)
184   Объявляет — void *const aligned_ptr = (void*)(((std::size_t)p + priv_extra_bytes_for_overalignment(alignment)) & ~(alignment - 1));
188   Вызывает std::memcpy(priv_bookeeping_addr_from_aligned_ptr(aligned_ptr), &p, sizeof(p))
189   Возвращает aligned_ptr
191 Возвращает 0
```

<a id="sym-1632141"></a>

## boost::container::pmr::resource_adaptor_imp::priv_aligned_dealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 194 · function

```
void boost::container::pmr::resource_adaptor_imp::priv_aligned_dealloc(void * aligned_ptr,std::size_t bytes,std::size_t alignment)
```

AST · строки 194–201

```
197 Объявляет — void *p;
198 Вызывает std::memcpy(&p, priv_bookeeping_addr_from_aligned_ptr(aligned_ptr), sizeof(p))
199 Объявляет — std::size_t s = bytes + priv_extra_bytes_for_overalignment(alignment);
200 Вызывает this->ebo_alloc_t::get().deallocate((char*)p, s)
```

<a id="sym-1632142"></a>

## boost::container::pmr::resource_adaptor_imp::priv_bookeeping_addr_from_aligned_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 203 · function

```
BOOST_CONTAINER_FORCEINLINE void * boost::container::pmr::resource_adaptor_imp::priv_bookeeping_addr_from_aligned_ptr(void * aligned_ptr)
```

AST · строки 203–206

```
205 Возвращает reinterpret_cast<void*>(reinterpret_cast<std::size_t>(aligned_ptr) - sizeof(void*))
```

<a id="sym-1632143"></a>

## boost::container::pmr::resource_adaptor_imp::priv_extra_bytes_for_overalignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 208 · function

```
BOOST_CONTAINER_FORCEINLINE std::size_t boost::container::pmr::resource_adaptor_imp::priv_extra_bytes_for_overalignment(std::size_t alignment)
```

Границы Ctags · строки 208–211

```
210 Возвращает alignment - 1 + sizeof(void*)
```

<a id="sym-1632144"></a>

## boost::container::pmr::resource_adaptor_imp::priv_guaranteed_allocator_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 213 · function

```
BOOST_CONTAINER_FORCEINLINE std::size_t boost::container::pmr::resource_adaptor_imp::priv_guaranteed_allocator_alignment()
```

Границы Ctags · строки 213–216

```
215 Возвращает pmr_dtl::max_allocator_alignment<Allocator>::value
```

<a id="sym-1632145"></a>

## boost::container::pmr::resource_adaptor::resource_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 240 · function

```
boost::container::pmr::resource_adaptor::resource_adaptor()
```

AST · строки 240–242

```
241 Инициализирует — : base_t()
242 Пустое тело функции.
```

<a id="sym-1632146"></a>

## boost::container::pmr::resource_adaptor::resource_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 244 · function

```
boost::container::pmr::resource_adaptor::resource_adaptor(const resource_adaptor & other)
```

AST · строки 244–246

```
245 Инициализирует — : base_t(other)
246 Пустое тело функции.
```

<a id="sym-1632147"></a>

## boost::container::pmr::resource_adaptor::resource_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 248 · function

```
boost::container::pmr::resource_adaptor::resource_adaptor(BOOST_RV_REF (resource_adaptor)other)
```

Границы Ctags · строки 248–250

```
250 Пустое тело функции.
```

<a id="sym-1632148"></a>

## boost::container::pmr::resource_adaptor::resource_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 252 · function

```
boost::container::pmr::resource_adaptor::resource_adaptor(const Allocator & a2)
```

AST · строки 252–254

```
253 Инициализирует — : base_t(a2)
254 Пустое тело функции.
```

<a id="sym-1632149"></a>

## boost::container::pmr::resource_adaptor::resource_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 256 · function

```
boost::container::pmr::resource_adaptor::resource_adaptor(BOOST_RV_REF (Allocator)a2)
```

AST · строки 256–258

```
257 Инициализирует — : base_t(::boost::move(a2))
258 Пустое тело функции.
```

<a id="sym-1632150"></a>

## boost::container::pmr::resource_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 260 · function

```
resource_adaptor & boost::container::pmr::resource_adaptor::operator =(BOOST_COPY_ASSIGN_REF (resource_adaptor)other)
```

Границы Ctags с фрагментами · строки 260–261

```
261 Возвращает static_cast<resource_adaptor&>(this->base_t::operator=(other))
```

<a id="sym-1632151"></a>

## boost::container::pmr::resource_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/resource_adaptor.hpp, строка 263 · function

```
resource_adaptor & boost::container::pmr::resource_adaptor::operator =(BOOST_RV_REF (resource_adaptor)other)
```

Границы Ctags с фрагментами · строки 263–264

```
264 Возвращает static_cast<resource_adaptor&>(this->base_t::operator=(BOOST_MOVE_BASE(base_t, other)))
```

<a id="sym-1632152"></a>

## boost::container::pmr::synchronized_pool_resource::synchronized_pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 70 · prototype

```
boost::container::pmr::synchronized_pool_resource::synchronized_pool_resource(const pool_options & opts,memory_resource * upstream)
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource(const pool_options&,memory_resource*)
```

<a id="sym-1632153"></a>

## boost::container::pmr::synchronized_pool_resource::synchronized_pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 82 · prototype

```
boost::container::pmr::synchronized_pool_resource::synchronized_pool_resource(const synchronized_pool_resource &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1632154"></a>

## boost::container::pmr::synchronized_pool_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 83 · prototype

```
synchronized_pool_resource boost::container::pmr::synchronized_pool_resource::operator =(const synchronized_pool_resource &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1632155"></a>

## boost::container::pmr::synchronized_pool_resource::synchronized_pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 86 · prototype

```
boost::container::pmr::synchronized_pool_resource::synchronized_pool_resource(const synchronized_pool_resource &)
```

Вхождение вызова · строки 86–86

```
86 В теле другой функции вызывается synchronized_pool_resource (const synchronized_pool_resource&). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1632156"></a>

## boost::container::pmr::synchronized_pool_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 87 · prototype

```
synchronized_pool_resource boost::container::pmr::synchronized_pool_resource::operator =(const synchronized_pool_resource &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632157"></a>

## boost::container::pmr::synchronized_pool_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 95 · prototype

```
void boost::container::pmr::synchronized_pool_resource::release()
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::release()
```

<a id="sym-1632158"></a>

## boost::container::pmr::synchronized_pool_resource::upstream_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 98 · prototype

```
memory_resource * boost::container::pmr::synchronized_pool_resource::upstream_resource() const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::upstream_resource()const
```

<a id="sym-1632159"></a>

## boost::container::pmr::synchronized_pool_resource::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 101 · prototype

```
pool_options boost::container::pmr::synchronized_pool_resource::options() const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::options()const
```

<a id="sym-1632160"></a>

## boost::container::pmr::synchronized_pool_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 106 · prototype

```
void * boost::container::pmr::synchronized_pool_resource::do_allocate(std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::do_allocate()
```

<a id="sym-1632161"></a>

## boost::container::pmr::synchronized_pool_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 109 · prototype

```
void boost::container::pmr::synchronized_pool_resource::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::do_deallocate(void*,std::size_t,std::size_t)
```

<a id="sym-1632162"></a>

## boost::container::pmr::synchronized_pool_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 112 · prototype

```
bool boost::container::pmr::synchronized_pool_resource::do_is_equal(const memory_resource & other) const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::do_is_equal(const memory_resource&)const
```

<a id="sym-1632163"></a>

## boost::container::pmr::synchronized_pool_resource::pool_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 118 · prototype

```
std::size_t boost::container::pmr::synchronized_pool_resource::pool_count() const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::pool_count()
```

<a id="sym-1632164"></a>

## boost::container::pmr::synchronized_pool_resource::pool_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 121 · prototype

```
std::size_t boost::container::pmr::synchronized_pool_resource::pool_index(std::size_t bytes) const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::pool_index(std::size_t)const
```

<a id="sym-1632165"></a>

## boost::container::pmr::synchronized_pool_resource::pool_next_blocks_per_chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 124 · prototype

```
std::size_t boost::container::pmr::synchronized_pool_resource::pool_next_blocks_per_chunk(std::size_t pool_idx) const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::pool_next_blocks_per_chunk(std::size_t)const
```

<a id="sym-1632166"></a>

## boost::container::pmr::synchronized_pool_resource::pool_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 127 · prototype

```
std::size_t boost::container::pmr::synchronized_pool_resource::pool_block(std::size_t pool_idx) const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::pool_block(std::size_t)const
```

<a id="sym-1632167"></a>

## boost::container::pmr::synchronized_pool_resource::pool_cached_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/synchronized_pool_resource.hpp, строка 130 · prototype

```
std::size_t boost::container::pmr::synchronized_pool_resource::pool_cached_blocks(std::size_t pool_idx) const
```

Комментарий исходника

```
! @copydoc ::boost::container::pmr::unsynchronized_pool_resource::pool_cached_blocks(std::size_t)const
```

<a id="sym-1632168"></a>

## boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 80 · prototype

```
boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource(const pool_options & opts,memory_resource * upstream)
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

<a id="sym-1632169"></a>

## boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 95 · prototype

```
boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource(const unsynchronized_pool_resource &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1632170"></a>

## boost::container::pmr::unsynchronized_pool_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 96 · prototype

```
unsynchronized_pool_resource boost::container::pmr::unsynchronized_pool_resource::operator =(const unsynchronized_pool_resource &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1632171"></a>

## boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 99 · prototype

```
boost::container::pmr::unsynchronized_pool_resource::unsynchronized_pool_resource(const unsynchronized_pool_resource &)
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается unsynchronized_pool_resource (const unsynchronized_pool_resource&). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1632172"></a>

## boost::container::pmr::unsynchronized_pool_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 100 · prototype

```
unsynchronized_pool_resource boost::container::pmr::unsynchronized_pool_resource::operator =(const unsynchronized_pool_resource &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632173"></a>

## boost::container::pmr::unsynchronized_pool_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 112 · prototype

```
void boost::container::pmr::unsynchronized_pool_resource::release()
```

Комментарий исходника

```
! <b>Effects</b>: Calls Calls `upstream_resource()->deallocate()` as necessary
!   to release all allocated memory. [ Note: memory is released back to
!   `upstream_resource()` even if deallocate has not been called for some
!   of the allocated blocks. - end note ]
```

<a id="sym-1632174"></a>

## boost::container::pmr::unsynchronized_pool_resource::upstream_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 116 · prototype

```
memory_resource * boost::container::pmr::unsynchronized_pool_resource::upstream_resource() const
```

Комментарий исходника

```
! <b>Returns</b>: The value of the upstream argument provided to the
!   constructor of this object.
```

<a id="sym-1632175"></a>

## boost::container::pmr::unsynchronized_pool_resource::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 122 · prototype

```
pool_options boost::container::pmr::unsynchronized_pool_resource::options() const
```

Комментарий исходника

```
! <b>Returns</b>: The options that control the pooling behavior of this resource.
!   The values in the returned struct may differ from those supplied to the pool
!   resource constructor in that values of zero will be replaced with
!   implementation-defined defaults and sizes may be rounded to unspecified granularity.
```

<a id="sym-1632176"></a>

## boost::container::pmr::unsynchronized_pool_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 137 · prototype

```
void * boost::container::pmr::unsynchronized_pool_resource::do_allocate(std::size_t bytes,std::size_t alignment)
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

<a id="sym-1632177"></a>

## boost::container::pmr::unsynchronized_pool_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 144 · prototype

```
void boost::container::pmr::unsynchronized_pool_resource::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! <b>Effects</b>: Return the memory at p to the pool. It is unspecified if or under
!   what circumstances this operation will result in a call to
!   `upstream_resource()->deallocate()`.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1632178"></a>

## boost::container::pmr::unsynchronized_pool_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 148 · prototype

```
bool boost::container::pmr::unsynchronized_pool_resource::do_is_equal(const memory_resource & other) const
```

Комментарий исходника

```
! <b>Returns</b>:
!   `this == dynamic_cast<const unsynchronized_pool_resource*>(&other)`.
```

<a id="sym-1632179"></a>

## boost::container::pmr::unsynchronized_pool_resource::pool_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 155 · prototype

```
std::size_t boost::container::pmr::unsynchronized_pool_resource::pool_count() const
```

Комментарий исходника

```
! <b>Returns</b>: The number of pools that will be used in the pool resource.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632180"></a>

## boost::container::pmr::unsynchronized_pool_resource::pool_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 162 · prototype

```
std::size_t boost::container::pmr::unsynchronized_pool_resource::pool_index(std::size_t bytes) const
```

Комментарий исходника

```
! <b>Returns</b>: The index of the pool that will be used to serve the allocation of `bytes`.
!   Returns `pool_count()` if `bytes` is bigger
!   than `options().largest_required_pool_block` (no pool will be used to serve this).
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632181"></a>

## boost::container::pmr::unsynchronized_pool_resource::pool_next_blocks_per_chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 170 · prototype

```
std::size_t boost::container::pmr::unsynchronized_pool_resource::pool_next_blocks_per_chunk(std::size_t pool_idx) const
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

<a id="sym-1632182"></a>

## boost::container::pmr::unsynchronized_pool_resource::pool_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 177 · prototype

```
std::size_t boost::container::pmr::unsynchronized_pool_resource::pool_block(std::size_t pool_idx) const
```

Комментарий исходника

```
! <b>Requires</b>: `pool_idx < pool_index()`
!
! <b>Returns</b>: The number of bytes of the block that the specified `pool_idx` pool manages.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632183"></a>

## boost::container::pmr::unsynchronized_pool_resource::pool_cached_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/pmr/unsynchronized_pool_resource.hpp, строка 185 · prototype

```
std::size_t boost::container::pmr::unsynchronized_pool_resource::pool_cached_blocks(std::size_t pool_idx) const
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

<a id="sym-1632184"></a>

## boost::container::dtl::is_scoped_allocator_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 54 · prototype

```
yes_type boost::container::dtl::is_scoped_allocator_imp::test(typename T::outer_allocator_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632185"></a>

## boost::container::dtl::is_scoped_allocator_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 57 · prototype

```
int boost::container::dtl::is_scoped_allocator_imp::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632186"></a>

## boost::container::dtl::outermost_allocator_imp::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 80 · function

```
type & boost::container::dtl::outermost_allocator_imp::get(MaybeScopedAlloc & a)
```

Границы Ctags · строки 80–81

```
81 Возвращает a
```

<a id="sym-1632187"></a>

## boost::container::dtl::outermost_allocator_imp::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 83 · function

```
const type & boost::container::dtl::outermost_allocator_imp::get(const MaybeScopedAlloc & a)
```

Границы Ctags · строки 83–84

```
84 Возвращает a
```

<a id="sym-1632188"></a>

## boost::container::dtl::outermost_allocator_imp::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 93 · function

```
type & boost::container::dtl::outermost_allocator_imp::get(MaybeScopedAlloc & a)
```

Границы Ctags · строки 93–94

```
94 Возвращает outermost_allocator_imp<outer_type>::get(a.outer_allocator())
```

<a id="sym-1632189"></a>

## boost::container::dtl::outermost_allocator_imp::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 96 · function

```
const type & boost::container::dtl::outermost_allocator_imp::get(const MaybeScopedAlloc & a)
```

Границы Ctags · строки 96–97

```
97 Возвращает outermost_allocator_imp<outer_type>::get(a.outer_allocator())
```

<a id="sym-1632190"></a>

## boost::container::get_outermost_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 114 · function

```
outermost_allocator<Allocator>::type & boost::container::get_outermost_allocator(Allocator & a)
```

AST · строки 114–115

```
115 Возвращает outermost_allocator<Allocator>::get(a)
```

<a id="sym-1632191"></a>

## boost::container::get_outermost_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 119 · function

```
const typename outermost_allocator<Allocator>::type & boost::container::get_outermost_allocator(const Allocator & a)
```

AST · строки 119–120

```
120 Возвращает outermost_allocator<Allocator>::get(a)
```

<a id="sym-1632192"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 162 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base()
```

AST · строки 162–163

```
163 Пустое тело функции.
```

<a id="sym-1632193"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 166 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(BOOST_FWD_REF (OuterA2)outerAlloc,const InnerAllocs &...args)
```

AST · строки 166–169

```
167 Инициализирует — : outer_allocator_type(::boost::forward<OuterA2>(outerAlloc)) , m_inner(args...)
169 Пустое тело функции.
```

<a id="sym-1632194"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 171 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(const scoped_allocator_adaptor_base & other)
```

AST · строки 171–174

```
172 Инициализирует — : outer_allocator_type(other.outer_allocator()) , m_inner(other.inner_allocator())
174 Пустое тело функции.
```

<a id="sym-1632195"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 176 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(BOOST_RV_REF (scoped_allocator_adaptor_base)other)
```

AST · строки 176–179

```
177 Инициализирует — : outer_allocator_type(::boost::move(other.outer_allocator())) , m_inner(::boost::move(other.inner_allocator()))
179 Пустое тело функции.
```

<a id="sym-1632196"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 182 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(const scoped_allocator_adaptor_base<OuterA2,InnerAllocs...> & other)
```

AST · строки 182–186

```
184 Инициализирует — : outer_allocator_type(other.outer_allocator()) , m_inner(other.inner_allocator())
186 Пустое тело функции.
```

<a id="sym-1632197"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 189 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(BOOST_RV_REF_BEG scoped_allocator_adaptor_base<OuterA2,InnerAllocs...> BOOST_RV_REF_END other)
```

AST · строки 189–194

```
192 Инициализирует — : outer_allocator_type(other.outer_allocator()) , m_inner(other.inner_allocator())
194 Пустое тело функции.
```

<a id="sym-1632198"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 200 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(internal_type_t,BOOST_FWD_REF (OuterA2)outerAlloc,const inner_allocator_type & inner)
```

AST · строки 200–206

```
204 Инициализирует — : outer_allocator_type(::boost::forward<OuterA2>(outerAlloc)) , m_inner(inner)
206 Пустое тело функции.
```

<a id="sym-1632199"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 210 · function

```
scoped_allocator_adaptor_base & boost::container::dtl::scoped_allocator_adaptor_base::operator =(BOOST_COPY_ASSIGN_REF (scoped_allocator_adaptor_base)other)
```

Границы Ctags · строки 210–216

```
213 Вызывает outer_allocator_type::operator=(other.outer_allocator())
214 Записывает в m_inner значение other.inner_allocator()
215 Возвращает *this
```

<a id="sym-1632200"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 218 · function

```
scoped_allocator_adaptor_base & boost::container::dtl::scoped_allocator_adaptor_base::operator =(BOOST_RV_REF (scoped_allocator_adaptor_base)other)
```

Границы Ctags · строки 218–223

```
220 Вызывает outer_allocator_type::operator=(boost::move(other.outer_allocator()))
221 Записывает в m_inner значение ::boost::move(other.inner_allocator())
222 Возвращает *this
```

<a id="sym-1632201"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 225 · function

```
void boost::container::dtl::scoped_allocator_adaptor_base::swap(scoped_allocator_adaptor_base & r)
```

AST · строки 225–229

```
227 Вызывает boost::adl_move_swap(this->outer_allocator(), r.outer_allocator())
228 Вызывает boost::adl_move_swap(this->m_inner, r.inner_allocator())
```

<a id="sym-1632202"></a>

## boost::container::dtl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 231 · function

```
void boost::container::dtl::swap(scoped_allocator_adaptor_base & l,scoped_allocator_adaptor_base & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 231–232

```
232 Вызывает l.swap(r)
```

<a id="sym-1632203"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 234 · function

```
inner_allocator_type & boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator()
```

Границы Ctags · строки 234–235

```
235 Возвращает m_inner
```

<a id="sym-1632204"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 237 · function

```
inner_allocator_type const & boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator() const
```

Границы Ctags · строки 237–238

```
238 Возвращает m_inner
```

<a id="sym-1632205"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 240 · function

```
outer_allocator_type & boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator()
```

Границы Ctags · строки 240–241

```
241 Возвращает static_cast<outer_allocator_type&>(*this)
```

<a id="sym-1632206"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 243 · function

```
const outer_allocator_type & boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator() const
```

Границы Ctags · строки 243–244

```
244 Возвращает static_cast<const outer_allocator_type&>(*this)
```

<a id="sym-1632207"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 246 · function

```
scoped_allocator_type boost::container::dtl::scoped_allocator_adaptor_base::select_on_container_copy_construction() const
```

AST · строки 246–253

```
248 Возвращает scoped_allocator_type (internal_type_t() ,outer_traits_type::select_on_container_copy_construction(this->outer_allocator()) ,inner_traits_type::select_on_container_copy_construction(this->inner_allocator()) )
```

<a id="sym-1632208"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 441 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base()
```

AST · строки 441–442

```
442 Пустое тело функции.
```

<a id="sym-1632209"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 445 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(BOOST_FWD_REF (OuterA2)outerAlloc)
```

AST · строки 445–447

```
446 Инициализирует — : outer_allocator_type(::boost::forward<OuterA2>(outerAlloc))
447 Пустое тело функции.
```

<a id="sym-1632210"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 449 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(const scoped_allocator_adaptor_base & other)
```

AST · строки 449–451

```
450 Инициализирует — : outer_allocator_type(other.outer_allocator())
451 Пустое тело функции.
```

<a id="sym-1632211"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 453 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(BOOST_RV_REF (scoped_allocator_adaptor_base)other)
```

AST · строки 453–455

```
454 Инициализирует — : outer_allocator_type(::boost::move(other.outer_allocator()))
455 Пустое тело функции.
```

<a id="sym-1632212"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 458 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(const scoped_allocator_adaptor_base<OuterA2 BOOST_CONTAINER_SCOPEDALLOC_DUMMYTRUE> & other)
```

AST · строки 458–461

```
460 Инициализирует — : outer_allocator_type(other.outer_allocator())
461 Пустое тело функции.
```

<a id="sym-1632213"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 464 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(BOOST_RV_REF_BEG scoped_allocator_adaptor_base<OuterA2 BOOST_CONTAINER_SCOPEDALLOC_DUMMYTRUE> BOOST_RV_REF_END other)
```

AST · строки 464–467

```
466 Инициализирует — : outer_allocator_type(other.outer_allocator())
467 Пустое тело функции.
```

<a id="sym-1632214"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 473 · function

```
boost::container::dtl::scoped_allocator_adaptor_base::scoped_allocator_adaptor_base(internal_type_t,BOOST_FWD_REF (OuterA2)outerAlloc,const inner_allocator_type &)
```

AST · строки 473–475

```
474 Инициализирует — : outer_allocator_type(::boost::forward<OuterA2>(outerAlloc))
475 Пустое тело функции.
```

<a id="sym-1632215"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 478 · function

```
scoped_allocator_adaptor_base & boost::container::dtl::scoped_allocator_adaptor_base::operator =(BOOST_COPY_ASSIGN_REF (scoped_allocator_adaptor_base)other)
```

Границы Ctags · строки 478–482

```
480 Вызывает outer_allocator_type::operator=(other.outer_allocator())
481 Возвращает *this
```

<a id="sym-1632216"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 484 · function

```
scoped_allocator_adaptor_base & boost::container::dtl::scoped_allocator_adaptor_base::operator =(BOOST_RV_REF (scoped_allocator_adaptor_base)other)
```

Границы Ctags · строки 484–488

```
486 Вызывает outer_allocator_type::operator=(boost::move(other.outer_allocator()))
487 Возвращает *this
```

<a id="sym-1632217"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 490 · function

```
void boost::container::dtl::scoped_allocator_adaptor_base::swap(scoped_allocator_adaptor_base & r)
```

AST · строки 490–493

```
492 Вызывает boost::adl_move_swap(this->outer_allocator(), r.outer_allocator())
```

<a id="sym-1632218"></a>

## boost::container::dtl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 495 · function

```
void boost::container::dtl::swap(scoped_allocator_adaptor_base & l,scoped_allocator_adaptor_base & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 495–496

```
496 Вызывает l.swap(r)
```

<a id="sym-1632219"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 498 · function

```
inner_allocator_type & boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator()
```

Границы Ctags · строки 498–499

```
499 Возвращает static_cast<inner_allocator_type&>(*this)
```

<a id="sym-1632220"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 501 · function

```
inner_allocator_type const & boost::container::dtl::scoped_allocator_adaptor_base::inner_allocator() const
```

Границы Ctags · строки 501–502

```
502 Возвращает static_cast<const inner_allocator_type&>(*this)
```

<a id="sym-1632221"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 504 · function

```
outer_allocator_type & boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator()
```

Границы Ctags · строки 504–505

```
505 Возвращает static_cast<outer_allocator_type&>(*this)
```

<a id="sym-1632222"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 507 · function

```
const outer_allocator_type & boost::container::dtl::scoped_allocator_adaptor_base::outer_allocator() const
```

Границы Ctags · строки 507–508

```
508 Возвращает static_cast<const outer_allocator_type&>(*this)
```

<a id="sym-1632223"></a>

## boost::container::dtl::scoped_allocator_adaptor_base::select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 510 · function

```
scoped_allocator_type boost::container::dtl::scoped_allocator_adaptor_base::select_on_container_copy_construction() const
```

AST · строки 510–519

```
512 Возвращает scoped_allocator_type (internal_type_t() ,outer_traits_type::select_on_container_copy_construction(this->outer_allocator()) //Don't use inner_traits_type::select_on_container_copy_construction(this->inner_allocator()) //as inner_allocator() is equal to *this and that would trigger an infinite loop , this->inner_allocator() )
```

<a id="sym-1632224"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 642 · function

```
boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor()
```

AST · строки 642–643

```
643 Пустое тело функции.
```

<a id="sym-1632225"></a>

## boost::container::scoped_allocator_adaptor::~scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 645 · function

```
boost::container::scoped_allocator_adaptor::~scoped_allocator_adaptor()
```

AST · строки 645–646

```
646 Пустое тело функции.
```

<a id="sym-1632226"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 650 · function

```
boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor(const scoped_allocator_adaptor & other)
```

AST · строки 650–652

```
651 Инициализирует — : base_type(other.base())
652 Пустое тело функции.
```

<a id="sym-1632227"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 656 · function

```
boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor(BOOST_RV_REF (scoped_allocator_adaptor)other)
```

AST · строки 656–658

```
657 Инициализирует — : base_type(::boost::move(other.base()))
658 Пустое тело функции.
```

<a id="sym-1632228"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 668 · function

```
boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor(BOOST_FWD_REF (OuterA2)outerAlloc,const InnerAllocs &...innerAllocs)
```

AST · строки 668–670

```
669 Инициализирует — : base_type(::boost::forward<OuterA2>(outerAlloc), innerAllocs...)
670 Пустое тело функции.
```

<a id="sym-1632229"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 688 · function

```
BOOST_CONTAINER_SCOPED_ALLOCATOR_ADAPTOR_RELATED_ALLOCATOR_CONSTRUCTOR_CODE boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor(const scoped_allocator_adaptor<OuterA2,BOOST_CONTAINER_SCOPEDALLOC_ALLINNER> & other)
```

AST · строки 688–690

```
689 Инициализирует — : base_type(other.base())
690 Пустое тело функции.
```

<a id="sym-1632230"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 697 · function

```
boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor(BOOST_RV_REF_BEG scoped_allocator_adaptor<OuterA2,BOOST_CONTAINER_SCOPEDALLOC_ALLINNER> BOOST_RV_REF_END other)
```

AST · строки 697–700

```
699 Инициализирует — : base_type(::boost::move(other.base()))
700 Пустое тело функции.
```

<a id="sym-1632231"></a>

## boost::container::scoped_allocator_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 702 · function

```
scoped_allocator_adaptor & boost::container::scoped_allocator_adaptor::operator =(BOOST_COPY_ASSIGN_REF (scoped_allocator_adaptor)other)
```

Границы Ctags · строки 702–703

```
703 Возвращает static_cast<scoped_allocator_adaptor&>(base_type::operator=(static_cast<const base_type &>(other)))
```

<a id="sym-1632232"></a>

## boost::container::scoped_allocator_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 705 · function

```
scoped_allocator_adaptor & boost::container::scoped_allocator_adaptor::operator =(BOOST_RV_REF (scoped_allocator_adaptor)other)
```

Границы Ctags · строки 705–706

```
706 Возвращает static_cast<scoped_allocator_adaptor&>(base_type::operator=(boost::move(other.base())))
```

<a id="sym-1632233"></a>

## boost::container::scoped_allocator_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 711 · prototype

```
void boost::container::scoped_allocator_adaptor::swap(scoped_allocator_adaptor & r)
```

Комментарий исходника

```
! <b>Effects</b>: swaps *this with r.
!
```

<a id="sym-1632234"></a>

## boost::container::scoped_allocator_adaptor::outer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 719 · prototype

```
outer_allocator_type & boost::container::scoped_allocator_adaptor::outer_allocator()
```

Комментарий исходника

```
! <b>Returns</b>:
!   <code>static_cast<OuterAlloc&>(*this)</code>.
```

<a id="sym-1632235"></a>

## boost::container::scoped_allocator_adaptor::outer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 723 · prototype

```
const outer_allocator_type & boost::container::scoped_allocator_adaptor::outer_allocator() const
```

Комментарий исходника

```
! <b>Returns</b>:
!   <code>static_cast<const OuterAlloc&>(*this)</code>.
```

<a id="sym-1632236"></a>

## boost::container::scoped_allocator_adaptor::inner_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 727 · prototype

```
inner_allocator_type & boost::container::scoped_allocator_adaptor::inner_allocator()
```

Комментарий исходника

```
! <b>Returns</b>:
!   *this if <code>sizeof...(InnerAllocs)</code> is zero; otherwise, inner.
```

<a id="sym-1632237"></a>

## boost::container::scoped_allocator_adaptor::inner_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 731 · prototype

```
inner_allocator_type const & boost::container::scoped_allocator_adaptor::inner_allocator() const
```

Комментарий исходника

```
! <b>Returns</b>:
!   *this if <code>sizeof...(InnerAllocs)</code> is zero; otherwise, inner.
```

<a id="sym-1632238"></a>

## boost::container::scoped_allocator_adaptor::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 737 · function

```
size_type boost::container::scoped_allocator_adaptor::max_size() const
```

Границы Ctags · строки 737–738

```
738 Возвращает outer_traits_type::max_size(this->outer_allocator())
```

<a id="sym-1632239"></a>

## boost::container::scoped_allocator_adaptor::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 743 · function

```
void boost::container::scoped_allocator_adaptor::destroy(T * p)
```

Границы Ctags · строки 743–747

```
745 Вызывает allocator_traits<typename outermost_allocator<OuterAlloc>::type> ::destroy(get_outermost_allocator(this->outer_allocator()), p)
```

<a id="sym-1632240"></a>

## boost::container::scoped_allocator_adaptor::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 751 · function

```
pointer boost::container::scoped_allocator_adaptor::allocate(size_type n)
```

AST · строки 751–752

```
752 Возвращает outer_traits_type::allocate(this->outer_allocator(), n)
```

<a id="sym-1632241"></a>

## boost::container::scoped_allocator_adaptor::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 756 · function

```
pointer boost::container::scoped_allocator_adaptor::allocate(size_type n,const_void_pointer hint)
```

AST · строки 756–757

```
757 Возвращает outer_traits_type::allocate(this->outer_allocator(), n, hint)
```

<a id="sym-1632242"></a>

## boost::container::scoped_allocator_adaptor::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 761 · function

```
void boost::container::scoped_allocator_adaptor::deallocate(pointer p,size_type n)
```

AST · строки 761–762

```
762 Вызывает outer_traits_type::deallocate(this->outer_allocator(), p, n)
```

<a id="sym-1632243"></a>

## boost::container::scoped_allocator_adaptor::select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 769 · prototype

```
scoped_allocator_adaptor boost::container::scoped_allocator_adaptor::select_on_container_copy_construction() const
```

Комментарий исходника

```
! <b>Returns</b>: A new scoped_allocator_adaptor object where each allocator
! Allocator in the adaptor is initialized from the result of calling
! <code>allocator_traits<Allocator>::select_on_container_copy_construction()</code> on
! the corresponding allocator in *this.
```

<a id="sym-1632244"></a>

## boost::container::scoped_allocator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 773 · function

```
base_type & boost::container::scoped_allocator_adaptor::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 773–773

```
773 Возвращает *this
```

<a id="sym-1632245"></a>

## boost::container::scoped_allocator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 775 · function

```
const base_type & boost::container::scoped_allocator_adaptor::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 775–775

```
775 Возвращает *this
```

<a id="sym-1632246"></a>

## boost::container::scoped_allocator_adaptor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 809 · function

```
void boost::container::scoped_allocator_adaptor::construct(T * p,BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 809–814

```
811 Вызывает dtl::dispatch_uses_allocator ( (get_outermost_allocator)(this->outer_allocator()) , this->inner_allocator(), p, ::boost::forward<Args>(args)...)
```

<a id="sym-1632247"></a>

## boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 839 · function

```
boost::container::scoped_allocator_adaptor::scoped_allocator_adaptor(internal_type_t,BOOST_FWD_REF (OuterA2)outer,const inner_allocator_type & inner)
```

AST · строки 839–841

```
840 Инициализирует — : base_type(internal_type_t(), ::boost::forward<OuterA2>(outer), inner)
841 Пустое тело функции.
```

<a id="sym-1632248"></a>

## boost::container::scoped_allocator_operator_equal::equal_outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 854 · function

```
bool boost::container::scoped_allocator_operator_equal::equal_outer(const IA & l,const IA & r)
```

AST · строки 854–855

```
855 Возвращает allocator_traits<IA>::equal(l, r)
```

<a id="sym-1632249"></a>

## boost::container::scoped_allocator_operator_equal::equal_outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 859 · function

```
bool boost::container::scoped_allocator_operator_equal::equal_outer(const IA1 & l,const IA2 & r)
```

Результат определяет оператор == для левого операнда l и правого операнда r.

AST · строки 859–860

```
860 Возвращает l == r
```

<a id="sym-1632250"></a>

## boost::container::scoped_allocator_operator_equal::equal_inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 864 · function

```
bool boost::container::scoped_allocator_operator_equal::equal_inner(const IA & l,const IA & r)
```

AST · строки 864–865

```
865 Возвращает allocator_traits<IA>::equal(l, r)
```

<a id="sym-1632251"></a>

## boost::container::scoped_allocator_operator_equal::equal_inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 876 · function

```
bool boost::container::scoped_allocator_operator_equal::equal_inner(const IA1 &,const IA2 &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 876–877

```
877 Возвращает true
```

<a id="sym-1632252"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 883 · function

```
bool boost::container::operator ==(const scoped_allocator_adaptor<OuterA1,BOOST_CONTAINER_SCOPEDALLOC_ALLINNER> & a,const scoped_allocator_adaptor<OuterA2,BOOST_CONTAINER_SCOPEDALLOC_ALLINNER> & b)
```

AST · строки 883–894

```
886 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) || defined(BOOST_CONTAINER_DOXYGEN_INVOKED)
887   Объявляет — const bool has_zero_inner = sizeof...(InnerAllocs) == 0u;
888   Ветка препроцессора — #else
889     Объявляет — const bool has_zero_inner = boost::container::dtl::is_same<P0, void>::value;
891 Операция — typedef scoped_allocator_operator_equal<has_zero_inner> equal_t;
892 Возвращает equal_t::equal_outer(a.outer_allocator(), b.outer_allocator()) && equal_t::equal_inner(a.inner_allocator(), b.inner_allocator())
```

<a id="sym-1632253"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/scoped_allocator.hpp, строка 897 · function

```
bool boost::container::operator !=(const scoped_allocator_adaptor<OuterA1,BOOST_CONTAINER_SCOPEDALLOC_ALLINNER> & a,const scoped_allocator_adaptor<OuterA2,BOOST_CONTAINER_SCOPEDALLOC_ALLINNER> & b)
```

AST · строки 897–899

```
899 Возвращает !(a == b)
```

<a id="sym-1632254"></a>

## boost::container::set::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 117 · function

```
set () boost::container::set::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 117–120

```
119 Инициализирует — : base_t()
120 Пустое тело функции.
```

<a id="sym-1632255"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 125 · function

```
boost::container::set::set(const allocator_type & a)
```

AST · строки 125–127

```
126 Инициализирует — : base_t(a)
127 Пустое тело функции.
```

<a id="sym-1632256"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 132 · function

```
boost::container::set::set(const Compare & comp)
```

AST · строки 132–134

```
133 Инициализирует — : base_t(comp)
134 Пустое тело функции.
```

<a id="sym-1632257"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 140 · function

```
boost::container::set::set(const Compare & comp,const allocator_type & a)
```

AST · строки 140–142

```
141 Инициализирует — : base_t(comp, a)
142 Пустое тело функции.
```

<a id="sym-1632258"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 150 · function

```
boost::container::set::set(InputIterator first,InputIterator last)
```

AST · строки 150–152

```
151 Инициализирует — : base_t(true, first, last)
152 Пустое тело функции.
```

<a id="sym-1632259"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 160 · function

```
boost::container::set::set(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 160–162

```
161 Инициализирует — : base_t(true, first, last, key_compare(), a)
162 Пустое тело функции.
```

<a id="sym-1632260"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 170 · function

```
boost::container::set::set(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 170–172

```
171 Инициализирует — : base_t(true, first, last, comp)
172 Пустое тело функции.
```

<a id="sym-1632261"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 180 · function

```
boost::container::set::set(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 180–182

```
181 Инициализирует — : base_t(true, first, last, comp, a)
182 Пустое тело функции.
```

<a id="sym-1632262"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 195 · function

```
boost::container::set::set(ordered_unique_range_t,InputIterator first,InputIterator last)
```

AST · строки 195–197

```
196 Инициализирует — : base_t(ordered_range, first, last)
197 Пустое тело функции.
```

<a id="sym-1632263"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 210 · function

```
boost::container::set::set(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 210–212

```
211 Инициализирует — : base_t(ordered_range, first, last, comp)
212 Пустое тело функции.
```

<a id="sym-1632264"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 225 · function

```
boost::container::set::set(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 225–228

```
227 Инициализирует — : base_t(ordered_range, first, last, comp, a)
228 Пустое тело функции.
```

<a id="sym-1632265"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 241 · function

```
boost::container::set::set(ordered_unique_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 241–243

```
242 Инициализирует — : base_t(ordered_range, first, last, Compare(), a)
243 Пустое тело функции.
```

<a id="sym-1632266"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 251 · function

```
boost::container::set::set(std::initializer_list<value_type> il)
```

AST · строки 251–253

```
252 Инициализирует — : base_t(true, il.begin(), il.end())
253 Пустое тело функции.
```

<a id="sym-1632267"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 260 · function

```
boost::container::set::set(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 260–262

```
261 Инициализирует — : base_t(true, il.begin(), il.end(), Compare(), a)
262 Пустое тело функции.
```

<a id="sym-1632268"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 269 · function

```
boost::container::set::set(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 269–271

```
270 Инициализирует — : base_t(true, il.begin(), il.end(), comp)
271 Пустое тело функции.
```

<a id="sym-1632269"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 278 · function

```
boost::container::set::set(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 278–280

```
279 Инициализирует — : base_t(true, il.begin(), il.end(), comp, a)
280 Пустое тело функции.
```

<a id="sym-1632270"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 292 · function

```
boost::container::set::set(ordered_unique_range_t,std::initializer_list<value_type> il)
```

AST · строки 292–294

```
293 Инициализирует — : base_t(ordered_range, il.begin(), il.end())
294 Пустое тело функции.
```

<a id="sym-1632271"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 306 · function

```
boost::container::set::set(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 306–308

```
307 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp)
308 Пустое тело функции.
```

<a id="sym-1632272"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 320 · function

```
boost::container::set::set(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 320–322

```
321 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp, a)
322 Пустое тело функции.
```

<a id="sym-1632273"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 328 · function

```
boost::container::set::set(const set & x)
```

AST · строки 328–330

```
329 Инициализирует — : base_t(static_cast<const base_t&>(x))
330 Пустое тело функции.
```

<a id="sym-1632274"></a>

## boost::container::set::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 338 · function

```
boost::container::set::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 338–340

```
339 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x))
340 Пустое тело функции.
```

<a id="sym-1632275"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 345 · function

```
boost::container::set::set(const set & x,const allocator_type & a)
```

AST · строки 345–347

```
346 Инициализирует — : base_t(static_cast<const base_t&>(x), a)
347 Пустое тело функции.
```

<a id="sym-1632276"></a>

## boost::container::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 353 · function

```
boost::container::set::set(BOOST_RV_REF (set)x,const allocator_type & a)
```

AST · строки 353–355

```
354 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x), a)
355 Пустое тело функции.
```

<a id="sym-1632277"></a>

## boost::container::set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 360 · function

```
set & boost::container::set::operator =(BOOST_COPY_ASSIGN_REF (set)x)
```

Границы Ctags с фрагментами · строки 360–361

```
361 Возвращает static_cast<set&>(this->base_t::operator=(static_cast<const base_t&>(x)))
```

<a id="sym-1632278"></a>

## boost::container::set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 371 · function

```
set & boost::container::set::operator =(BOOST_RV_REF (set)x)
```

Границы Ctags с фрагментами · строки 371–375

```
375 Возвращает static_cast<set&>(this->base_t::operator=(BOOST_MOVE_BASE(base_t, x)))
```

<a id="sym-1632279"></a>

## boost::container::set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 381 · function

```
set & boost::container::set::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 381–386

```
383 Вызывает this->clear()
384 Вызывает insert(il.begin(), il.end())
385 Возвращает *this
```

<a id="sym-1632280"></a>

## boost::container::set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 395 · prototype

```
allocator_type boost::container::set::get_allocator() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a copy of the allocator that
!   was passed to the object's constructor.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632281"></a>

## boost::container::set::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 404 · prototype

```
stored_allocator_type & boost::container::set::get_stored_allocator()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reference to the internal allocator.
!
! <b>Throws</b>: Nothing
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632282"></a>

## boost::container::set::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 413 · prototype

```
const stored_allocator_type & boost::container::set::get_stored_allocator() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reference to the internal allocator.
!
! <b>Throws</b>: Nothing
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1632283"></a>

## boost::container::set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 420 · prototype

```
iterator boost::container::set::begin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1632284"></a>

## boost::container::set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 427 · prototype

```
const_iterator boost::container::set::begin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632285"></a>

## boost::container::set::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 434 · prototype

```
const_iterator boost::container::set::cbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632286"></a>

## boost::container::set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 441 · prototype

```
iterator boost::container::set::end()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632287"></a>

## boost::container::set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 448 · prototype

```
const_iterator boost::container::set::end() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632288"></a>

## boost::container::set::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 455 · prototype

```
const_iterator boost::container::set::cend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632289"></a>

## boost::container::set::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 463 · prototype

```
reverse_iterator boost::container::set::rbegin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632290"></a>

## boost::container::set::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 471 · prototype

```
const_reverse_iterator boost::container::set::rbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632291"></a>

## boost::container::set::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 479 · prototype

```
const_reverse_iterator boost::container::set::crbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632292"></a>

## boost::container::set::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 487 · prototype

```
reverse_iterator boost::container::set::rend()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632293"></a>

## boost::container::set::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 495 · prototype

```
const_reverse_iterator boost::container::set::rend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632294"></a>

## boost::container::set::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 503 · prototype

```
const_reverse_iterator boost::container::set::crend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632295"></a>

## boost::container::set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 510 · prototype

```
bool boost::container::set::empty() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns true if the container contains no elements.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632296"></a>

## boost::container::set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 517 · prototype

```
size_type boost::container::set::size() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the number of the elements contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632297"></a>

## boost::container::set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 524 · prototype

```
size_type boost::container::set::max_size() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the largest possible size of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632298"></a>

## boost::container::set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 544 · function

```
std::pair<iterator,bool> boost::container::set::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 544–545

```
545 Возвращает this->base_t::emplace_unique(boost::forward<Args>(args)...)
```

<a id="sym-1632299"></a>

## boost::container::set::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 557 · function

```
iterator boost::container::set::emplace_hint(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 557–558

```
558 Возвращает this->base_t::emplace_hint_unique(p, boost::forward<Args>(args)...)
```

<a id="sym-1632300"></a>

## boost::container::set::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 571 · prototype

```
boost::container::set::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_SET_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1632301"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 595 · prototype

```
std::pair<iterator,bool> boost::container::set::insert(value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Move constructs a new value from x if and only if there is
!   no element in the container with key equivalent to the key of x.
!
! <b>Returns</b>: The bool component of the returned pair is true if and only
!   if the insertion takes place, and the iterator component of the pair
!   points to the element with key equivalent to the key of x.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1632302"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 614 · prototype

```
iterator boost::container::set::insert(const_iterator p,const value_type & x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x in the container if and only if there is
!   no element in the container with key equivalent to the key of x.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic in general, but amortized constant if t
!   is inserted right before p.
```

<a id="sym-1632303"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 622 · prototype

```
iterator boost::container::set::insert(const_iterator p,value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts an element move constructed from x in the container.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent to the key of x.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1632304"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 635 · function

```
BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG (insert,value_type,iterator,this->base_t::insert_unique_hint_convertible,const_iterator,const_iterator)void boost::container::set::insert(InputIterator first,InputIterator last)
```

Передаёт управление this->base_t::insert_unique_range с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 635–636

```
636 Вызывает this->base_t::insert_unique_range(first, last)
```

<a id="sym-1632305"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 643 · function

```
void boost::container::set::insert(std::initializer_list<value_type> il)
```

AST · строки 643–644

```
644 Вызывает this->base_t::insert_unique_range(il.begin(), il.end())
```

<a id="sym-1632306"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 648 · function

```
insert_return_type boost::container::set::insert(BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 648–649

```
649 Возвращает this->base_t::insert_unique_node(boost::move(nh))
```

<a id="sym-1632307"></a>

## boost::container::set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 652 · function

```
insert_return_type boost::container::set::insert(const_iterator hint,BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 652–653

```
653 Возвращает this->base_t::insert_unique_node(hint, boost::move(nh))
```

<a id="sym-1632308"></a>

## boost::container::set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 657 · function

```
void boost::container::set::merge(set<Key,C2,Allocator,Options> & source)
```

AST · строки 657–662

```
659 Операция — typedef dtl::tree <Key, void, C2, Allocator, Options> base2_t;
661 Вызывает this->base_t::merge_unique(static_cast<base2_t&>(source))
```

<a id="sym-1632309"></a>

## boost::container::set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 666 · function

```
void boost::container::set::merge(BOOST_RV_REF_BEG set<Key,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 666–667

```
667 Возвращает this->merge(static_cast<set<Key, C2, Allocator, Options>&>(source))
```

<a id="sym-1632310"></a>

## boost::container::set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 671 · function

```
void boost::container::set::merge(multiset<Key,C2,Allocator,Options> & source)
```

AST · строки 671–676

```
673 Операция — typedef dtl::tree <Key, void, C2, Allocator, Options> base2_t;
675 Вызывает this->base_t::merge_unique(static_cast<base2_t&>(source))
```

<a id="sym-1632311"></a>

## boost::container::set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 680 · function

```
void boost::container::set::merge(BOOST_RV_REF_BEG multiset<Key,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 680–681

```
681 Возвращает this->merge(static_cast<multiset<Key, C2, Allocator, Options>&>(source))
```

<a id="sym-1632312"></a>

## boost::container::set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 688 · function

```
size_type boost::container::set::erase(const key_type & x)
```

Возвращает результат this->base_t::erase_unique с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–689

```
689 Возвращает this->base_t::erase_unique(x)
```

<a id="sym-1632313"></a>

## boost::container::set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 700 · prototype

```
iterator boost::container::set::erase(const_iterator p)
```

Комментарий исходника

```
! <b>Effects</b>: Erases the element pointed to by p.
!
! <b>Returns</b>: Returns an iterator pointing to the element immediately
!   following q prior to the element being erased. If no such element exists,
!   returns end().
!
! <b>Complexity</b>: Amortized constant time
```

<a id="sym-1632314"></a>

## boost::container::set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 707 · prototype

```
iterator boost::container::set::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! <b>Effects</b>: Erases all the elements in the range [first, last).
!
! <b>Returns</b>: Returns last.
!
! <b>Complexity</b>: log(size())+N where N is the distance from first to last.
```

<a id="sym-1632315"></a>

## boost::container::set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 710 · prototype

```
node_type boost::container::set::extract(const_iterator p)
```

Комментарий исходника

```
! @copydoc ::boost::container::map::extract(const_iterator)
```

<a id="sym-1632316"></a>

## boost::container::set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 713 · prototype

```
node_type boost::container::set::extract(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::map::extract(const key_type&)
```

<a id="sym-1632317"></a>

## boost::container::set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 720 · prototype

```
void boost::container::set::swap(set & x)
```

Комментарий исходника

```
! <b>Effects</b>: Swaps the contents of *this and x.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632318"></a>

## boost::container::set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 729 · prototype

```
void boost::container::set::clear()
```

Комментарий исходника

```
! <b>Effects</b>: erase(begin(),end()).
!
! <b>Postcondition</b>: size() == 0.
!
! <b>Complexity</b>: linear in size().
```

<a id="sym-1632319"></a>

## boost::container::set::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 735 · prototype

```
key_compare boost::container::set::key_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the comparison object out
!   of which a was constructed.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632320"></a>

## boost::container::set::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 741 · prototype

```
value_compare boost::container::set::value_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns an object of value_compare constructed out
!   of the comparison object.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1632321"></a>

## boost::container::set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 747 · prototype

```
iterator boost::container::set::find(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1632322"></a>

## boost::container::set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 753 · prototype

```
const_iterator boost::container::set::find(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1632323"></a>

## boost::container::set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 763 · prototype

```
iterator boost::container::set::find(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1632324"></a>

## boost::container::set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 773 · prototype

```
const_iterator boost::container::set::find(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1632325"></a>

## boost::container::set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 783 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::set::count(const key_type & x) const
```

AST · строки 783–784

```
784 Возвращает static_cast<size_type>(this->base_t::find(x) != this->base_t::cend())
```

<a id="sym-1632326"></a>

## boost::container::set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 794 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::set::count(const K & x) const
```

AST · строки 794–795

```
795 Возвращает static_cast<size_type>(this->find(x) != this->cend())
```

<a id="sym-1632327"></a>

## boost::container::set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 803 · prototype

```
bool boost::container::set::contains(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1632328"></a>

## boost::container::set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 813 · prototype

```
bool boost::container::set::contains(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1632329"></a>

## boost::container::set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 819 · prototype

```
iterator boost::container::set::lower_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632330"></a>

## boost::container::set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 825 · prototype

```
const_iterator boost::container::set::lower_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632331"></a>

## boost::container::set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 835 · prototype

```
iterator boost::container::set::lower_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632332"></a>

## boost::container::set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 845 · prototype

```
const_iterator boost::container::set::lower_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632333"></a>

## boost::container::set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 851 · prototype

```
iterator boost::container::set::upper_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632334"></a>

## boost::container::set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 857 · prototype

```
const_iterator boost::container::set::upper_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632335"></a>

## boost::container::set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 867 · prototype

```
iterator boost::container::set::upper_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632336"></a>

## boost::container::set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 877 · prototype

```
const_iterator boost::container::set::upper_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632337"></a>

## boost::container::set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 884 · function

```
std::pair<iterator,iterator> boost::container::set::equal_range(const key_type & x)
```

Возвращает результат this->base_t::lower_bound_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–885

```
885 Возвращает this->base_t::lower_bound_range(x)
```

<a id="sym-1632338"></a>

## boost::container::set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 890 · function

```
std::pair<const_iterator,const_iterator> boost::container::set::equal_range(const key_type & x) const
```

Возвращает результат this->base_t::lower_bound_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–891

```
891 Возвращает this->base_t::lower_bound_range(x)
```

<a id="sym-1632339"></a>

## boost::container::set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 900 · function

```
std::pair<iterator,iterator> boost::container::set::equal_range(const K & x)
```

Возвращает результат this->base_t::lower_bound_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–901

```
901 Возвращает this->base_t::lower_bound_range(x)
```

<a id="sym-1632340"></a>

## boost::container::set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 910 · function

```
std::pair<const_iterator,const_iterator> boost::container::set::equal_range(const K & x) const
```

Возвращает результат this->base_t::lower_bound_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–911

```
911 Возвращает this->base_t::lower_bound_range(x)
```

<a id="sym-1632341"></a>

## boost::container::set::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 918 · prototype

```
void boost::container::set::rebalance()
```

Комментарий исходника

```
! <b>Effects</b>: Rebalances the tree. It's a no-op for Red-Black and AVL trees.
!
! <b>Complexity</b>: Linear
```

<a id="sym-1632342"></a>

## boost::container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 963 · prototype

```
boost::container::set(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632343"></a>

## boost::container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 967 · prototype

```
boost::container::set(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632344"></a>

## boost::container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 984 · prototype

```
boost::container::set(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632345"></a>

## boost::container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 990 · prototype

```
boost::container::set(ordered_unique_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632346"></a>

## boost::container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 995 · prototype

```
boost::container::set(ordered_unique_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632347"></a>

## boost::container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1012 · prototype

```
boost::container::set(ordered_unique_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632348"></a>

## boost::container::multiset::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1101 · function

```
multiset () boost::container::multiset::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 1101–1104

```
1103 Инициализирует — : base_t()
1104 Пустое тело функции.
```

<a id="sym-1632349"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1107 · function

```
boost::container::multiset::multiset(const allocator_type & a)
```

AST · строки 1107–1109

```
1108 Инициализирует — : base_t(a)
1109 Пустое тело функции.
```

<a id="sym-1632350"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1112 · function

```
boost::container::multiset::multiset(const Compare & comp)
```

AST · строки 1112–1114

```
1113 Инициализирует — : base_t(comp)
1114 Пустое тело функции.
```

<a id="sym-1632351"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1117 · function

```
boost::container::multiset::multiset(const Compare & comp,const allocator_type & a)
```

AST · строки 1117–1119

```
1118 Инициализирует — : base_t(comp, a)
1119 Пустое тело функции.
```

<a id="sym-1632352"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1123 · function

```
boost::container::multiset::multiset(InputIterator first,InputIterator last)
```

AST · строки 1123–1125

```
1124 Инициализирует — : base_t(false, first, last)
1125 Пустое тело функции.
```

<a id="sym-1632353"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1129 · function

```
boost::container::multiset::multiset(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1129–1131

```
1130 Инициализирует — : base_t(false, first, last, key_compare(), a)
1131 Пустое тело функции.
```

<a id="sym-1632354"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1135 · function

```
boost::container::multiset::multiset(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1135–1137

```
1136 Инициализирует — : base_t(false, first, last, comp)
1137 Пустое тело функции.
```

<a id="sym-1632355"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1141 · function

```
boost::container::multiset::multiset(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 1141–1143

```
1142 Инициализирует — : base_t(false, first, last, comp, a)
1143 Пустое тело функции.
```

<a id="sym-1632356"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1155 · function

```
boost::container::multiset::multiset(ordered_range_t,InputIterator first,InputIterator last)
```

AST · строки 1155–1157

```
1156 Инициализирует — : base_t(ordered_range, first, last)
1157 Пустое тело функции.
```

<a id="sym-1632357"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1169 · function

```
boost::container::multiset::multiset(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1169–1171

```
1170 Инициализирует — : base_t(ordered_range, first, last, comp)
1171 Пустое тело функции.
```

<a id="sym-1632358"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1183 · function

```
boost::container::multiset::multiset(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 1183–1185

```
1184 Инициализирует — : base_t(ordered_range, first, last, comp, a)
1185 Пустое тело функции.
```

<a id="sym-1632359"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1197 · function

```
boost::container::multiset::multiset(ordered_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1197–1199

```
1198 Инициализирует — : base_t(ordered_range, first, last, Compare(), a)
1199 Пустое тело функции.
```

<a id="sym-1632360"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1203 · function

```
boost::container::multiset::multiset(std::initializer_list<value_type> il)
```

AST · строки 1203–1205

```
1204 Инициализирует — : base_t(false, il.begin(), il.end())
1205 Пустое тело функции.
```

<a id="sym-1632361"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1208 · function

```
boost::container::multiset::multiset(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 1208–1210

```
1209 Инициализирует — : base_t(false, il.begin(), il.end(), Compare(), a)
1210 Пустое тело функции.
```

<a id="sym-1632362"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1213 · function

```
boost::container::multiset::multiset(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 1213–1215

```
1214 Инициализирует — : base_t(false, il.begin(), il.end(), comp)
1215 Пустое тело функции.
```

<a id="sym-1632363"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1218 · function

```
boost::container::multiset::multiset(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 1218–1220

```
1219 Инициализирует — : base_t(false, il.begin(), il.end(), comp, a)
1220 Пустое тело функции.
```

<a id="sym-1632364"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1223 · function

```
boost::container::multiset::multiset(ordered_range_t,std::initializer_list<value_type> il)
```

AST · строки 1223–1225

```
1224 Инициализирует — : base_t(ordered_range, il.begin(), il.end())
1225 Пустое тело функции.
```

<a id="sym-1632365"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1228 · function

```
boost::container::multiset::multiset(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 1228–1230

```
1229 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp)
1230 Пустое тело функции.
```

<a id="sym-1632366"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1233 · function

```
boost::container::multiset::multiset(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 1233–1235

```
1234 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp, a)
1235 Пустое тело функции.
```

<a id="sym-1632367"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1239 · function

```
boost::container::multiset::multiset(const multiset & x)
```

AST · строки 1239–1241

```
1240 Инициализирует — : base_t(static_cast<const base_t&>(x))
1241 Пустое тело функции.
```

<a id="sym-1632368"></a>

## boost::container::multiset::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1245 · function

```
boost::container::multiset::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 1245–1247

```
1246 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x))
1247 Пустое тело функции.
```

<a id="sym-1632369"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1250 · function

```
boost::container::multiset::multiset(const multiset & x,const allocator_type & a)
```

AST · строки 1250–1252

```
1251 Инициализирует — : base_t(static_cast<const base_t&>(x), a)
1252 Пустое тело функции.
```

<a id="sym-1632370"></a>

## boost::container::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1255 · function

```
boost::container::multiset::multiset(BOOST_RV_REF (multiset)x,const allocator_type & a)
```

AST · строки 1255–1257

```
1256 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x), a)
1257 Пустое тело функции.
```

<a id="sym-1632371"></a>

## boost::container::multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1260 · function

```
multiset & boost::container::multiset::operator =(BOOST_COPY_ASSIGN_REF (multiset)x)
```

Границы Ctags с фрагментами · строки 1260–1261

```
1261 Возвращает static_cast<multiset&>(this->base_t::operator=(static_cast<const base_t&>(x)))
```

<a id="sym-1632372"></a>

## boost::container::multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1264 · function

```
multiset & boost::container::multiset::operator =(BOOST_RV_REF (multiset)x)
```

Границы Ctags с фрагментами · строки 1264–1268

```
1268 Возвращает static_cast<multiset&>(this->base_t::operator=(BOOST_MOVE_BASE(base_t, x)))
```

<a id="sym-1632373"></a>

## boost::container::multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1272 · function

```
multiset & boost::container::multiset::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 1272–1277

```
1274 Вызывает this->clear()
1275 Вызывает insert(il.begin(), il.end())
1276 Возвращает *this
```

<a id="sym-1632374"></a>

## boost::container::multiset::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1282 · prototype

```
allocator_type boost::container::multiset::get_allocator() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::get_allocator()
```

<a id="sym-1632375"></a>

## boost::container::multiset::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1285 · prototype

```
stored_allocator_type & boost::container::multiset::get_stored_allocator()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::get_stored_allocator()
```

<a id="sym-1632376"></a>

## boost::container::multiset::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1288 · prototype

```
const stored_allocator_type & boost::container::multiset::get_stored_allocator() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::get_stored_allocator() const
```

<a id="sym-1632377"></a>

## boost::container::multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1291 · prototype

```
iterator boost::container::multiset::begin()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::begin()
```

<a id="sym-1632378"></a>

## boost::container::multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1294 · prototype

```
const_iterator boost::container::multiset::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::begin() const
```

<a id="sym-1632379"></a>

## boost::container::multiset::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1297 · prototype

```
const_iterator boost::container::multiset::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::cbegin() const
```

<a id="sym-1632380"></a>

## boost::container::multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1300 · prototype

```
iterator boost::container::multiset::end()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::end()
```

<a id="sym-1632381"></a>

## boost::container::multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1303 · prototype

```
const_iterator boost::container::multiset::end() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::end() const
```

<a id="sym-1632382"></a>

## boost::container::multiset::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1306 · prototype

```
const_iterator boost::container::multiset::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::cend() const
```

<a id="sym-1632383"></a>

## boost::container::multiset::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1309 · prototype

```
reverse_iterator boost::container::multiset::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rbegin()
```

<a id="sym-1632384"></a>

## boost::container::multiset::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1312 · prototype

```
const_reverse_iterator boost::container::multiset::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rbegin() const
```

<a id="sym-1632385"></a>

## boost::container::multiset::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1315 · prototype

```
const_reverse_iterator boost::container::multiset::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::crbegin() const
```

<a id="sym-1632386"></a>

## boost::container::multiset::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1318 · prototype

```
reverse_iterator boost::container::multiset::rend()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rend()
```

<a id="sym-1632387"></a>

## boost::container::multiset::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1321 · prototype

```
const_reverse_iterator boost::container::multiset::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rend() const
```

<a id="sym-1632388"></a>

## boost::container::multiset::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1324 · prototype

```
const_reverse_iterator boost::container::multiset::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::crend() const
```

<a id="sym-1632389"></a>

## boost::container::multiset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1327 · prototype

```
bool boost::container::multiset::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::empty() const
```

<a id="sym-1632390"></a>

## boost::container::multiset::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1330 · prototype

```
size_type boost::container::multiset::size() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::size() const
```

<a id="sym-1632391"></a>

## boost::container::multiset::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1333 · prototype

```
size_type boost::container::multiset::max_size() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::max_size() const
```

<a id="sym-1632392"></a>

## boost::container::multiset::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1345 · function

```
iterator boost::container::multiset::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 1345–1346

```
1346 Возвращает this->base_t::emplace_equal(boost::forward<Args>(args)...)
```

<a id="sym-1632393"></a>

## boost::container::multiset::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1357 · function

```
iterator boost::container::multiset::emplace_hint(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 1357–1358

```
1358 Возвращает this->base_t::emplace_hint_equal(p, boost::forward<Args>(args)...)
```

<a id="sym-1632394"></a>

## boost::container::multiset::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1371 · prototype

```
boost::container::multiset::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_MULTISET_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1632395"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1390 · prototype

```
iterator boost::container::multiset::insert(value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x in the container.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic in general, but amortized constant if t
!   is inserted right before p.
```

<a id="sym-1632396"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1404 · prototype

```
iterator boost::container::multiset::insert(const_iterator p,const value_type & x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x in the container.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic in general, but amortized constant if t
!   is inserted right before p.
```

<a id="sym-1632397"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1414 · prototype

```
iterator boost::container::multiset::insert(const_iterator p,value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a value move constructed from x in the container.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic in general, but amortized constant if t
!   is inserted right before p.
```

<a id="sym-1632398"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1426 · function

```
BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG (insert,value_type,iterator,this->base_t::insert_equal_hint_convertible,const_iterator,const_iterator)void boost::container::multiset::insert(InputIterator first,InputIterator last)
```

Передаёт управление this->base_t::insert_equal_range с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1426–1427

```
1427 Вызывает this->base_t::insert_equal_range(first, last)
```

<a id="sym-1632399"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1431 · function

```
void boost::container::multiset::insert(std::initializer_list<value_type> il)
```

AST · строки 1431–1432

```
1432 Вызывает this->base_t::insert_equal_range(il.begin(), il.end())
```

<a id="sym-1632400"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1436 · function

```
iterator boost::container::multiset::insert(BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1436–1437

```
1437 Возвращает this->base_t::insert_equal_node(boost::move(nh))
```

<a id="sym-1632401"></a>

## boost::container::multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1440 · function

```
iterator boost::container::multiset::insert(const_iterator hint,BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1440–1441

```
1441 Возвращает this->base_t::insert_equal_node(hint, boost::move(nh))
```

<a id="sym-1632402"></a>

## boost::container::multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1445 · function

```
void boost::container::multiset::merge(multiset<Key,C2,Allocator,Options> & source)
```

AST · строки 1445–1450

```
1447 Операция — typedef dtl::tree <Key, void, C2, Allocator, Options> base2_t;
1449 Вызывает this->base_t::merge_equal(static_cast<base2_t&>(source))
```

<a id="sym-1632403"></a>

## boost::container::multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1454 · function

```
void boost::container::multiset::merge(BOOST_RV_REF_BEG multiset<Key,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 1454–1455

```
1455 Возвращает this->merge(static_cast<multiset<Key, C2, Allocator, Options>&>(source))
```

<a id="sym-1632404"></a>

## boost::container::multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1459 · function

```
void boost::container::multiset::merge(set<Key,C2,Allocator,Options> & source)
```

AST · строки 1459–1464

```
1461 Операция — typedef dtl::tree <Key, void, C2, Allocator, Options> base2_t;
1463 Вызывает this->base_t::merge_equal(static_cast<base2_t&>(source))
```

<a id="sym-1632405"></a>

## boost::container::multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1468 · function

```
void boost::container::multiset::merge(BOOST_RV_REF_BEG set<Key,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 1468–1469

```
1469 Возвращает this->merge(static_cast<set<Key, C2, Allocator, Options>&>(source))
```

<a id="sym-1632406"></a>

## boost::container::multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1474 · prototype

```
iterator boost::container::multiset::erase(const_iterator p)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::erase(const_iterator)
```

<a id="sym-1632407"></a>

## boost::container::multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1477 · prototype

```
size_type boost::container::multiset::erase(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::erase(const key_type&)
```

<a id="sym-1632408"></a>

## boost::container::multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1480 · prototype

```
iterator boost::container::multiset::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::erase(const_iterator,const_iterator)
```

<a id="sym-1632409"></a>

## boost::container::multiset::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1483 · prototype

```
node_type boost::container::multiset::extract(const_iterator p)
```

Комментарий исходника

```
! @copydoc ::boost::container::multimap::extract(const_iterator)
```

<a id="sym-1632410"></a>

## boost::container::multiset::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1486 · prototype

```
node_type boost::container::multiset::extract(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::multimap::extract(const key_type&)
```

<a id="sym-1632411"></a>

## boost::container::multiset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1489 · prototype

```
void boost::container::multiset::swap(multiset & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::swap
```

<a id="sym-1632412"></a>

## boost::container::multiset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1494 · prototype

```
void boost::container::multiset::clear()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::clear
```

<a id="sym-1632413"></a>

## boost::container::multiset::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1497 · prototype

```
key_compare boost::container::multiset::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::key_comp
```

<a id="sym-1632414"></a>

## boost::container::multiset::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1500 · prototype

```
value_compare boost::container::multiset::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::value_comp
```

<a id="sym-1632415"></a>

## boost::container::multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1503 · prototype

```
iterator boost::container::multiset::find(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::find(const key_type& )
```

<a id="sym-1632416"></a>

## boost::container::multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1506 · prototype

```
const_iterator boost::container::multiset::find(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::find(const key_type& ) const
```

<a id="sym-1632417"></a>

## boost::container::multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1510 · prototype

```
iterator boost::container::multiset::find(const K & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::find(const K& )
```

<a id="sym-1632418"></a>

## boost::container::multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1514 · prototype

```
const_iterator boost::container::multiset::find(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::find(const K& )
```

<a id="sym-1632419"></a>

## boost::container::multiset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1517 · prototype

```
size_type boost::container::multiset::count(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::count(const key_type& ) const
```

<a id="sym-1632420"></a>

## boost::container::multiset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1521 · prototype

```
size_type boost::container::multiset::count(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::count(const K& ) const
```

<a id="sym-1632421"></a>

## boost::container::multiset::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1524 · prototype

```
bool boost::container::multiset::contains(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::contains(const key_type& ) const
```

<a id="sym-1632422"></a>

## boost::container::multiset::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1528 · prototype

```
bool boost::container::multiset::contains(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::contains(const K& ) const
```

<a id="sym-1632423"></a>

## boost::container::multiset::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1531 · prototype

```
iterator boost::container::multiset::lower_bound(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::lower_bound(const key_type& )
```

<a id="sym-1632424"></a>

## boost::container::multiset::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1534 · prototype

```
const_iterator boost::container::multiset::lower_bound(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::lower_bound(const key_type& ) const
```

<a id="sym-1632425"></a>

## boost::container::multiset::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1538 · prototype

```
iterator boost::container::multiset::lower_bound(const K & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::lower_bound(const K& )
```

<a id="sym-1632426"></a>

## boost::container::multiset::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1542 · prototype

```
const_iterator boost::container::multiset::lower_bound(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::lower_bound(const K& ) const
```

<a id="sym-1632427"></a>

## boost::container::multiset::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1545 · prototype

```
iterator boost::container::multiset::upper_bound(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::upper_bound(const key_type& )
```

<a id="sym-1632428"></a>

## boost::container::multiset::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1548 · prototype

```
const_iterator boost::container::multiset::upper_bound(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::upper_bound(const key_type& ) const
```

<a id="sym-1632429"></a>

## boost::container::multiset::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1552 · prototype

```
iterator boost::container::multiset::upper_bound(const K & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::upper_bound(const K& )
```

<a id="sym-1632430"></a>

## boost::container::multiset::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1556 · prototype

```
const_iterator boost::container::multiset::upper_bound(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::upper_bound(const K& ) const
```

<a id="sym-1632431"></a>

## boost::container::multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1559 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::multiset::equal_range(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::equal_range(const key_type& ) const
```

<a id="sym-1632432"></a>

## boost::container::multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1562 · prototype

```
std::pair<iterator,iterator> boost::container::multiset::equal_range(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::equal_range(const key_type& )
```

<a id="sym-1632433"></a>

## boost::container::multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1566 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::multiset::equal_range(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::equal_range(const K& ) const
```

<a id="sym-1632434"></a>

## boost::container::multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1570 · prototype

```
std::pair<iterator,iterator> boost::container::multiset::equal_range(const K & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::equal_range(const K& )
```

<a id="sym-1632435"></a>

## boost::container::multiset::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1573 · prototype

```
void boost::container::multiset::rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rebalance()
```

<a id="sym-1632436"></a>

## boost::container::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1618 · prototype

```
boost::container::multiset(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632437"></a>

## boost::container::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1623 · prototype

```
boost::container::multiset(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632438"></a>

## boost::container::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1640 · prototype

```
boost::container::multiset(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632439"></a>

## boost::container::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1646 · prototype

```
boost::container::multiset(ordered_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632440"></a>

## boost::container::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1650 · prototype

```
boost::container::multiset(ordered_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632441"></a>

## boost::container::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/set.hpp, строка 1667 · prototype

```
boost::container::multiset(ordered_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632442"></a>

## boost::container::slist::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 203 · function

```
slist () boost::container::slist::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<ValueAllocator>::value)
```

AST · строки 203–205

```
204 Инициализирует — : AllocHolder()
205 Пустое тело функции.
```

<a id="sym-1632443"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 212 · function

```
boost::container::slist::slist(const allocator_type & a)
```

AST · строки 212–214

```
213 Инициализирует — : AllocHolder(a)
214 Пустое тело функции.
```

<a id="sym-1632444"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 223 · function

```
boost::container::slist::slist(size_type n)
```

AST · строки 223–225

```
224 Инициализирует — : AllocHolder(allocator_type())
225 Вызывает this->resize(n)
```

<a id="sym-1632445"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 234 · function

```
boost::container::slist::slist(size_type n,const allocator_type & a)
```

AST · строки 234–236

```
235 Инициализирует — : AllocHolder(a)
236 Вызывает this->resize(n)
```

<a id="sym-1632446"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 245 · function

```
boost::container::slist::slist(size_type n,const value_type & x,const allocator_type & a=allocator_type ())
```

AST · строки 245–247

```
246 Инициализирует — : AllocHolder(a)
247 Вызывает this->insert_after(this->cbefore_begin(), n, x)
```

<a id="sym-1632447"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 257 · function

```
boost::container::slist::slist(InpIt first,InpIt last,const allocator_type & a=allocator_type ())
```

AST · строки 257–259

```
258 Инициализирует — : AllocHolder(a)
259 Вызывает this->insert_after(this->cbefore_begin(), first, last)
```

<a id="sym-1632448"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 269 · function

```
boost::container::slist::slist(std::initializer_list<value_type> il,const allocator_type & a=allocator_type ())
```

AST · строки 269–271

```
270 Инициализирует — : AllocHolder(a)
271 Вызывает this->insert_after(this->cbefore_begin(), il.begin(), il.end())
```

<a id="sym-1632449"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 281 · function

```
boost::container::slist::slist(const slist & x)
```

AST · строки 281–283

```
282 Инициализирует — : AllocHolder(x)
283 Вызывает this->insert_after(this->cbefore_begin(), x.begin(), x.end())
```

<a id="sym-1632450"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 290 · function

```
boost::container::slist::slist(BOOST_RV_REF (slist)x)
```

Границы Ctags · строки 290–292

```
292 Пустое тело функции.
```

<a id="sym-1632451"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 301 · function

```
boost::container::slist::slist(const slist & x,const allocator_type & a)
```

AST · строки 301–303

```
302 Инициализирует — : AllocHolder(a)
303 Вызывает this->insert_after(this->cbefore_begin(), x.begin(), x.end())
```

<a id="sym-1632452"></a>

## boost::container::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 311 · function

```
boost::container::slist::slist(BOOST_RV_REF (slist)x,const allocator_type & a)
```

Границы Ctags · строки 311–321

```
314 Объявляет — slist & sr = x;
315 Если (this->node_alloc() == sr.node_alloc())
316   Вызывает this->icont().swap(sr.icont())
318 Иначе
319   Вызывает this->insert_after(this->cbefore_begin(), boost::make_move_iterator(sr.begin()), boost::make_move_iterator(sr.end()))
```

<a id="sym-1632453"></a>

## boost::container::slist::~slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 329 · function

```
boost::container::slist::~slist()
```

AST · строки 329–330

```
330 Пустое тело функции.
```

<a id="sym-1632454"></a>

## boost::container::slist::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 340 · function

```
slist & boost::container::slist::operator =(BOOST_COPY_ASSIGN_REF (slist)x)
```

Границы Ctags · строки 340–354

```
342 Если (BOOST_LIKELY(this != &x))
343   Объявляет — NodeAlloc &this_alloc = this->node_alloc();
344   Объявляет — const NodeAlloc &x_alloc = x.node_alloc();
345   Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_copy_assignment::value> flag;
347   Если (flag && this_alloc != x_alloc)
348     Вызывает this->clear()
350   Вызывает this->AllocHolder::copy_assign_alloc(x)
351   Вызывает this->assign(x.begin(), x.end())
353 Возвращает *this
```

<a id="sym-1632455"></a>

## boost::container::slist::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 367 · function

```
slist & boost::container::slist::operator =(BOOST_RV_REF (slist)x)
```

Границы Ctags · строки 367–381

```
371 Если (BOOST_LIKELY(this != &x))
374   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
377   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
378   Вызывает this->priv_move_assign(boost::move(x), flag)
380 Возвращает *this
```

<a id="sym-1632456"></a>

## boost::container::slist::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 391 · function

```
slist & boost::container::slist::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 391–395

```
393 Вызывает assign(il.begin(), il.end())
394 Возвращает *this
```

<a id="sym-1632457"></a>

## boost::container::slist::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 403 · function

```
void boost::container::slist::assign(size_type n,const T & val)
```

AST · строки 403–407

```
405 Операция — typedef constant_iterator<value_type> cvalue_iterator;
406 Возвращает this->assign(cvalue_iterator(val, n), cvalue_iterator())
```

<a id="sym-1632458"></a>

## boost::container::slist::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 416 · function

```
void boost::container::slist::assign(InpIt first,InpIt last,typename dtl::disable_if_convertible<InpIt,size_type>::type * =0)
```

Границы Ctags · строки 416–435

```
422 Объявляет — iterator end_n(this->end());
423 Объявляет — iterator prev(this->before_begin());
424 Объявляет — iterator node(this->begin());
425 Цикл с условием — while (node != end_n && first != last)
426   Записывает в *node значение *first
427   Записывает в prev значение node
428   Операция — ++node
429   Операция — ++first
431 Если (first != last)
432   Вызывает this->insert_after(prev, first, last)
433 Иначе
434   Вызывает this->erase_after(prev, end_n)
```

<a id="sym-1632459"></a>

## boost::container::slist::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 445 · function

```
void boost::container::slist::assign(std::initializer_list<value_type> il)
```

AST · строки 445–448

```
447 Вызывает assign(il.begin(), il.end())
```

<a id="sym-1632460"></a>

## boost::container::slist::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 456 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::slist::get_allocator() const
```

Границы Ctags · строки 456–457

```
457 Возвращает allocator_type(this->node_alloc())
```

<a id="sym-1632461"></a>

## boost::container::slist::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 467 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::slist::get_stored_allocator()
```

Возвращает результат this->node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 467–468

```
468 Возвращает this->node_alloc()
```

<a id="sym-1632462"></a>

## boost::container::slist::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 478 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::slist::get_stored_allocator() const
```

Возвращает результат this->node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 478–479

```
479 Возвращает this->node_alloc()
```

<a id="sym-1632463"></a>

## boost::container::slist::before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 495 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::slist::before_begin()
```

Границы Ctags · строки 495–496

```
496 Возвращает iterator(end())
```

<a id="sym-1632464"></a>

## boost::container::slist::before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 506 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::before_begin() const
```

Возвращает результат this->cbefore_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 506–507

```
507 Возвращает this->cbefore_begin()
```

<a id="sym-1632465"></a>

## boost::container::slist::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 515 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::slist::begin()
```

Границы Ctags · строки 515–516

```
516 Возвращает iterator(this->icont().begin())
```

<a id="sym-1632466"></a>

## boost::container::slist::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 524 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::begin() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 524–525

```
525 Возвращает this->cbegin()
```

<a id="sym-1632467"></a>

## boost::container::slist::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 533 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::slist::end()
```

Границы Ctags · строки 533–534

```
534 Возвращает iterator(this->icont().end())
```

<a id="sym-1632468"></a>

## boost::container::slist::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 542 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 542–543

```
543 Возвращает this->cend()
```

<a id="sym-1632469"></a>

## boost::container::slist::cbefore_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 553 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::cbefore_begin() const
```

Границы Ctags · строки 553–554

```
554 Возвращает const_iterator(end())
```

<a id="sym-1632470"></a>

## boost::container::slist::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 562 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::cbegin() const
```

Границы Ctags · строки 562–563

```
563 Возвращает const_iterator(this->non_const_icont().begin())
```

<a id="sym-1632471"></a>

## boost::container::slist::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 571 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::cend() const
```

Границы Ctags · строки 571–572

```
572 Возвращает const_iterator(this->non_const_icont().end())
```

<a id="sym-1632472"></a>

## boost::container::slist::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 584 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::slist::previous(iterator p)
```

Границы Ctags · строки 584–585

```
585 Возвращает iterator(this->icont().previous(p.get()))
```

<a id="sym-1632473"></a>

## boost::container::slist::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 597 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::slist::previous(const_iterator p)
```

AST · строки 597–598

```
598 Возвращает const_iterator(this->icont().previous(p.get()))
```

<a id="sym-1632474"></a>

## boost::container::slist::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 612 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::slist::empty() const
```

AST · строки 612–613

```
613 Возвращает !this->size()
```

<a id="sym-1632475"></a>

## boost::container::slist::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 621 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::slist::size() const
```

AST · строки 621–622

```
622 Возвращает this->icont().size()
```

<a id="sym-1632476"></a>

## boost::container::slist::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 630 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::slist::max_size() const
```

Возвращает результат AllocHolder::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–631

```
631 Возвращает AllocHolder::max_size()
```

<a id="sym-1632477"></a>

## boost::container::slist::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 639 · function

```
void boost::container::slist::resize(size_type new_size)
```

AST · строки 639–646

```
641 Объявляет — const_iterator last_pos;
642 Если (!priv_try_shrink(new_size, last_pos))
643   Операция — typedef value_init_construct_iterator<value_type> value_init_iterator;
644   Вызывает this->insert_after(last_pos, value_init_iterator(new_size - this->size()), value_init_iterator())
```

<a id="sym-1632478"></a>

## boost::container::slist::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 654 · function

```
void boost::container::slist::resize(size_type new_size,const T & x)
```

AST · строки 654–660

```
656 Объявляет — const_iterator last_pos;
657 Если (!priv_try_shrink(new_size, last_pos))
658   Вызывает this->insert_after(last_pos, new_size, x)
```

<a id="sym-1632479"></a>

## boost::container::slist::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 677 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::slist::front()
```

AST · строки 677–681

```
679 Вызывает BOOST_ASSERT(!this->empty())
680 Возвращает *this->begin()
```

<a id="sym-1632480"></a>

## boost::container::slist::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 692 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::slist::front() const
```

AST · строки 692–696

```
694 Вызывает BOOST_ASSERT(!this->empty())
695 Возвращает *this->begin()
```

<a id="sym-1632481"></a>

## boost::container::slist::emplace_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 716 · function

```
reference boost::container::slist::emplace_front(BOOST_FWD_REF (Args)...args)
```

AST · строки 716–717

```
717 Возвращает *this->emplace_after(this->cbefore_begin(), boost::forward<Args>(args)...)
```

<a id="sym-1632482"></a>

## boost::container::slist::emplace_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 727 · function

```
iterator boost::container::slist::emplace_after(const_iterator prev,BOOST_FWD_REF (Args)...args)
```

AST · строки 727–731

```
729 Объявляет — NodePtr pnode(AllocHolder::create_node(boost::forward<Args>(args)...));
730 Возвращает iterator(this->icont().insert_after(prev.get(), *pnode))
```

<a id="sym-1632483"></a>

## boost::container::slist::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 747 · prototype

```
boost::container::slist::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_SLIST_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1632484"></a>

## boost::container::slist::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 767 · prototype

```
void boost::container::slist::push_front(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the beginning of the list
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1632485"></a>

## boost::container::slist::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 786 · prototype

```
iterator boost::container::slist::insert_after(const_iterator prev_p,const T & x)
```

Комментарий исходника

```
! <b>Requires</b>: p must be a valid iterator of *this.
!
! <b>Effects</b>: Inserts a copy of the value after prev_p.
!
! <b>Returns</b>: An iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws or T's copy constructor throws.
!
! <b>Complexity</b>: Amortized constant time.
!
! <b>Note</b>: Does not affect the validity of iterators and references of
!   previous values.
```

<a id="sym-1632486"></a>

## boost::container::slist::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 801 · prototype

```
iterator boost::container::slist::insert_after(const_iterator prev_p,T && x)
```

Комментарий исходника

```
! <b>Requires</b>: prev_p must be a valid iterator of *this.
!
! <b>Effects</b>: Inserts a move constructed copy object from the value after the
!    element pointed by prev_p.
!
! <b>Returns</b>: An iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
!
! <b>Note</b>: Does not affect the validity of iterators and references of
!   previous values.
```

<a id="sym-1632487"></a>

## boost::container::slist::BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 803 · function

```
boost::container::slist::BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG(insert_after,T,iterator,priv_insert_after,const_iterator,const_iterator)
```

Границы Ctags · строки 803–823

```
821 Операция — typedef constant_iterator<value_type> cvalue_iterator;
822 Возвращает this->insert_after(prev_p, cvalue_iterator(x, n), cvalue_iterator())
```

<a id="sym-1632488"></a>

## boost::container::slist::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 839 · function

```
iterator boost::container::slist::insert_after(const_iterator prev_p,InpIt first,InpIt last,typename dtl::enable_if_c<!dtl::is_convertible<InpIt,size_type>::value && (dtl::is_input_iterator<InpIt>::value||dtl::is_same<alloc_version,version_1>::value)>::type * =0)
```

Границы Ctags · строки 839–855

```
850 Объявляет — iterator ret_it(prev_p.get());
851 Цикл — for (; first != last; ++first)
852   Записывает в ret_it значение iterator(this->icont().insert_after(ret_it.get(), *this->create_node_from_it(first)))
854 Возвращает ret_it
```

<a id="sym-1632489"></a>

## boost::container::slist::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 871 · function

```
iterator boost::container::slist::insert_after(const_iterator prev_p,std::initializer_list<value_type> il)
```

AST · строки 871–874

```
873 Возвращает insert_after(prev_p, il.begin(), il.end())
```

<a id="sym-1632490"></a>

## boost::container::slist::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 878 · function

```
iterator boost::container::slist::insert_after(const_iterator prev,FwdIt first,FwdIt last,typename dtl::enable_if_c<!dtl::is_convertible<FwdIt,size_type>::value &&!(dtl::is_input_iterator<FwdIt>::value||dtl::is_same<alloc_version,version_1>::value)>::type * =0)
```

AST · строки 878–891

```
888 Объявляет — insertion_functor func(this->icont(), prev.get());
889 Вызывает this->allocate_many_and_construct(first, boost::container::iterator_udistance(first, last), func)
890 Возвращает iterator(func.inserted_first())
```

<a id="sym-1632491"></a>

## boost::container::slist::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 899 · function

```
void boost::container::slist::pop_front()
```

AST · строки 899–903

```
901 Вызывает BOOST_ASSERT(!this->empty())
902 Вызывает this->icont().pop_front_and_dispose(Destroyer(this->node_alloc()))
```

<a id="sym-1632492"></a>

## boost::container::slist::erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 916 · function

```
iterator boost::container::slist::erase_after(const_iterator prev_p)
```

AST · строки 916–919

```
918 Возвращает iterator(this->icont().erase_after_and_dispose(prev_p.get(), Destroyer(this->node_alloc())))
```

<a id="sym-1632493"></a>

## boost::container::slist::erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 932 · function

```
iterator boost::container::slist::erase_after(const_iterator before_first,const_iterator last)
```

AST · строки 932–935

```
934 Возвращает iterator(this->icont().erase_after_and_dispose(before_first.get(), last.get(), Destroyer(this->node_alloc())))
```

<a id="sym-1632494"></a>

## boost::container::slist::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 942 · function

```
void boost::container::slist::swap(slist & x)
```

Границы Ctags · строки 942–950

```
946 Вызывает BOOST_ASSERT(allocator_traits_type::propagate_on_container_swap::value || allocator_traits_type::is_always_equal::value || this->get_stored_allocator() == x.get_stored_allocator())
949 Вызывает AllocHolder::swap(x)
```

<a id="sym-1632495"></a>

## boost::container::slist::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 957 · function

```
void boost::container::slist::clear()
```

AST · строки 957–958

```
958 Вызывает this->icont().clear_and_dispose(Destroyer(this->node_alloc()))
```

<a id="sym-1632496"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 979 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,slist & x)
```

AST · строки 979–984

```
981 Вызывает BOOST_ASSERT(this != &x)
982 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
983 Вызывает this->icont().splice_after(prev_p.get(), x.icont())
```

<a id="sym-1632497"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 999 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,BOOST_RV_REF (slist)x)
```

AST · строки 999–1000

```
1000 Вызывает this->splice_after(prev_p, BOOST_MOVE_TO_LV(x))
```

<a id="sym-1632498"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1016 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,slist & x,const_iterator prev)
```

AST · строки 1016–1020

```
1018 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1019 Вызывает this->icont().splice_after(prev_p.get(), x.icont(), prev.get())
```

<a id="sym-1632499"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1036 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,BOOST_RV_REF (slist)x,const_iterator prev)
```

AST · строки 1036–1037

```
1037 Вызывает this->splice_after(prev_p, BOOST_MOVE_TO_LV(x), prev)
```

<a id="sym-1632500"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1053 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,slist & x,const_iterator before_first,const_iterator before_last)
```

AST · строки 1053–1059

```
1056 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1057 Вызывает this->icont().splice_after (prev_p.get(), x.icont(), before_first.get(), before_last.get())
```

<a id="sym-1632501"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1075 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,BOOST_RV_REF (slist)x,const_iterator before_first,const_iterator before_last)
```

AST · строки 1075–1077

```
1077 Вызывает this->splice_after(prev_p, BOOST_MOVE_TO_LV(x), before_first, before_last)
```

<a id="sym-1632502"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1094 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,slist & x,const_iterator before_first,const_iterator before_last,size_type n)
```

AST · строки 1094–1101

```
1098 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1099 Вызывает this->icont().splice_after (prev_p.get(), x.icont(), before_first.get(), before_last.get(), n)
```

<a id="sym-1632503"></a>

## boost::container::slist::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1118 · function

```
void boost::container::slist::splice_after(const_iterator prev_p,BOOST_RV_REF (slist)x,const_iterator before_first,const_iterator before_last,size_type n)
```

AST · строки 1118–1121

```
1121 Вызывает this->splice_after(prev_p, BOOST_MOVE_TO_LV(x), before_first, before_last, n)
```

<a id="sym-1632504"></a>

## boost::container::slist::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1131 · function

```
void boost::container::slist::remove(const T & value)
```

AST · строки 1131–1132

```
1132 Вызывает this->remove_if(equal_to_value_type(value))
```

<a id="sym-1632505"></a>

## boost::container::slist::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1144 · function

```
void boost::container::slist::remove_if(Pred pred)
```

AST · строки 1144–1148

```
1146 Операция — typedef value_to_node_compare<Node, Pred> value_to_node_compare_type;
1147 Вызывает this->icont().remove_and_dispose_if(value_to_node_compare_type(pred), Destroyer(this->node_alloc()))
```

<a id="sym-1632506"></a>

## boost::container::slist::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1159 · function

```
void boost::container::slist::unique()
```

AST · строки 1159–1160

```
1160 Вызывает this->unique(value_equal_t())
```

<a id="sym-1632507"></a>

## boost::container::slist::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1172 · function

```
void boost::container::slist::unique(Pred pred)
```

AST · строки 1172–1176

```
1174 Операция — typedef value_to_node_compare<Node, Pred> value_to_node_compare_type;
1175 Вызывает this->icont().unique_and_dispose(value_to_node_compare_type(pred), Destroyer(this->node_alloc()))
```

<a id="sym-1632508"></a>

## boost::container::slist::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1189 · function

```
void boost::container::slist::merge(slist & x)
```

AST · строки 1189–1190

```
1190 Вызывает this->merge(x, value_less_t())
```

<a id="sym-1632509"></a>

## boost::container::slist::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1203 · function

```
void boost::container::slist::merge(BOOST_RV_REF (slist)x)
```

AST · строки 1203–1204

```
1204 Вызывает this->merge(BOOST_MOVE_TO_LV(x))
```

<a id="sym-1632510"></a>

## boost::container::slist::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1221 · function

```
void boost::container::slist::merge(slist & x,StrictWeakOrdering comp)
```

AST · строки 1221–1226

```
1223 Операция — typedef value_to_node_compare<Node, StrictWeakOrdering> value_to_node_compare_type;
1224 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1225 Вызывает this->icont().merge(x.icont(), value_to_node_compare_type(comp))
```

<a id="sym-1632511"></a>

## boost::container::slist::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1243 · function

```
void boost::container::slist::merge(BOOST_RV_REF (slist)x,StrictWeakOrdering comp)
```

AST · строки 1243–1244

```
1244 Вызывает this->merge(BOOST_MOVE_TO_LV(x), comp)
```

<a id="sym-1632512"></a>

## boost::container::slist::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1255 · function

```
void boost::container::slist::sort()
```

AST · строки 1255–1256

```
1256 Вызывает this->sort(value_less_t())
```

<a id="sym-1632513"></a>

## boost::container::slist::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1268 · function

```
void boost::container::slist::sort(StrictWeakOrdering comp)
```

AST · строки 1268–1275

```
1270 Операция — typedef value_to_node_compare<Node, StrictWeakOrdering> value_to_node_compare_type;
1272 Если (this->size() < 2)
1273   Завершает вызов без значения
1274 Вызывает this->icont().sort(value_to_node_compare_type(comp))
```

<a id="sym-1632514"></a>

## boost::container::slist::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1284 · function

```
void boost::container::slist::reverse()
```

Границы Ctags · строки 1284–1285

```
1285 Вызывает this->icont().reverse()
```

<a id="sym-1632515"></a>

## boost::container::slist::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1303 · function

```
iterator boost::container::slist::emplace(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 1303–1304

```
1304 Возвращает this->emplace_after(this->previous(p), boost::forward<Args>(args)...)
```

<a id="sym-1632516"></a>

## boost::container::slist::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1315 · prototype

```
boost::container::slist::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_SLIST_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1632517"></a>

## boost::container::slist::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1341 · prototype

```
iterator boost::container::slist::insert(const_iterator prev_p,T && x)
```

Комментарий исходника

```
! <b>Requires</b>: p must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a new element before p with x's resources.
!
! <b>Returns</b>: an iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Linear to the elements before p.
```

<a id="sym-1632518"></a>

## boost::container::slist::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1355 · function

```
iterator boost::container::slist::insert(const_iterator p,size_type n,const value_type & x)
```

AST · строки 1355–1360

```
1357 Объявляет — const_iterator prev(this->previous(p));
1358 Вызывает this->insert_after(prev, n, x)
1359 Возвращает ++iterator(prev.get())
```

<a id="sym-1632519"></a>

## boost::container::slist::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1374 · function

```
iterator boost::container::slist::insert(const_iterator p,InIter first,InIter last)
```

AST · строки 1374–1379

```
1376 Объявляет — const_iterator prev(this->previous(p));
1377 Вызывает this->insert_after(prev, first, last)
1378 Возвращает ++iterator(prev.get())
```

<a id="sym-1632520"></a>

## boost::container::slist::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1393 · function

```
iterator boost::container::slist::insert(const_iterator p,std::initializer_list<value_type> il)
```

AST · строки 1393–1396

```
1395 Возвращает insert(p, il.begin(), il.end())
```

<a id="sym-1632521"></a>

## boost::container::slist::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1406 · function

```
iterator boost::container::slist::erase(const_iterator p)
```

Границы Ctags · строки 1406–1407

```
1407 Возвращает iterator(this->erase_after(previous(p)))
```

<a id="sym-1632522"></a>

## boost::container::slist::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1417 · function

```
iterator boost::container::slist::erase(const_iterator first,const_iterator last)
```

AST · строки 1417–1418

```
1418 Возвращает iterator(this->erase_after(previous(first), last))
```

<a id="sym-1632523"></a>

## boost::container::slist::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1432 · function

```
void boost::container::slist::splice(const_iterator p,slist & x)
```

AST · строки 1432–1433

```
1433 Вызывает this->splice_after(this->previous(p), x)
```

<a id="sym-1632524"></a>

## boost::container::slist::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1447 · function

```
void boost::container::slist::splice(const_iterator p,BOOST_RV_REF (slist)x)
```

AST · строки 1447–1448

```
1448 Вызывает this->splice(p, BOOST_MOVE_TO_LV(x))
```

<a id="sym-1632525"></a>

## boost::container::slist::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1464 · function

```
void boost::container::slist::splice(const_iterator p,slist & x,const_iterator i)
```

AST · строки 1464–1465

```
1465 Вызывает this->splice_after(this->previous(p), x, x.previous(i))
```

<a id="sym-1632526"></a>

## boost::container::slist::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1481 · function

```
void boost::container::slist::splice(const_iterator p,BOOST_RV_REF (slist)x,const_iterator i)
```

AST · строки 1481–1482

```
1482 Вызывает this->splice(p, BOOST_MOVE_TO_LV(x), i)
```

<a id="sym-1632527"></a>

## boost::container::slist::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1498 · function

```
void boost::container::slist::splice(const_iterator p,slist & x,const_iterator first,const_iterator last)
```

AST · строки 1498–1499

```
1499 Вызывает this->splice_after(this->previous(p), x, x.previous(first), x.previous(last))
```

<a id="sym-1632528"></a>

## boost::container::slist::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1515 · function

```
void boost::container::slist::splice(const_iterator p,BOOST_RV_REF (slist)x,const_iterator first,const_iterator last)
```

AST · строки 1515–1516

```
1516 Вызывает this->splice(p, BOOST_MOVE_TO_LV(x), first, last)
```

<a id="sym-1632529"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1521 · function

```
bool boost::container::operator ==(const slist & x,const slist & y)
```

AST · строки 1521–1522

```
1522 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1632530"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1528 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const slist & x,const slist & y)
```

AST · строки 1528–1529

```
1529 Возвращает !(x == y)
```

<a id="sym-1632531"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1535 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const slist & x,const slist & y)
```

AST · строки 1535–1536

```
1536 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1632532"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1542 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const slist & x,const slist & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1542–1543

```
1543 Возвращает y < x
```

<a id="sym-1632533"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1549 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const slist & x,const slist & y)
```

AST · строки 1549–1550

```
1550 Возвращает !(y < x)
```

<a id="sym-1632534"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1556 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const slist & x,const slist & y)
```

AST · строки 1556–1557

```
1557 Возвращает !(x < y)
```

<a id="sym-1632535"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1562 · function

```
void boost::container::swap(slist & x,slist & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1562–1564

```
1564 Вызывает x.swap(y)
```

<a id="sym-1632536"></a>

## boost::container::slist::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1573 · function

```
void boost::container::slist::priv_move_assign(BOOST_RV_REF (slist)x,dtl::bool_<true>)
```

AST · строки 1573–1581

```
1576 Вызывает this->clear()
1578 Вызывает this->AllocHolder::move_assign_alloc(x)
1580 Записывает в this->icont() значение boost::move(x.icont())
```

<a id="sym-1632537"></a>

## boost::container::slist::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1583 · function

```
void boost::container::slist::priv_move_assign(BOOST_RV_REF (slist)x,dtl::bool_<false>)
```

AST · строки 1583–1593

```
1587 Если (this->node_alloc() == x.node_alloc())
1588   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
1590 Иначе
1591   Вызывает this->assign(boost::make_move_iterator(x.begin()), boost::make_move_iterator(x.end()))
```

<a id="sym-1632538"></a>

## boost::container::slist::priv_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1596 · function

```
void boost::container::slist::priv_push_front(BOOST_FWD_REF (U)x)
```

AST · строки 1596–1597

```
1597 Вызывает this->icont().push_front(*this->create_node(::boost::forward<U>(x)))
```

<a id="sym-1632539"></a>

## boost::container::slist::priv_try_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1599 · function

```
bool boost::container::slist::priv_try_shrink(size_type new_size,const_iterator & last_pos)
```

AST · строки 1599–1614

```
1601 Объявляет — typename Icont::iterator end_n(this->icont().end()), cur(this->icont().before_begin()), cur_next;
1602 Цикл с условием — while (++(cur_next = cur) != end_n && new_size > 0)
1603   Операция — --new_size
1604   Записывает в cur значение cur_next
1606 Записывает в last_pos значение const_iterator(cur)
1607 Если (cur_next != end_n)
1608   Вызывает this->erase_after(last_pos, const_iterator(end_n))
1609   Возвращает true
1611 Иначе
1612   Возвращает false
```

<a id="sym-1632540"></a>

## boost::container::slist::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1617 · function

```
iterator boost::container::slist::priv_insert(const_iterator p,BOOST_FWD_REF (U)x)
```

AST · строки 1617–1618

```
1618 Возвращает this->insert_after(previous(p), ::boost::forward<U>(x))
```

<a id="sym-1632541"></a>

## boost::container::slist::priv_insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1621 · function

```
iterator boost::container::slist::priv_insert_after(const_iterator prev_p,BOOST_FWD_REF (U)x)
```

AST · строки 1621–1622

```
1622 Возвращает iterator(this->icont().insert_after(prev_p.get(), *this->create_node(::boost::forward<U>(x))))
```

<a id="sym-1632542"></a>

## boost::container::slist::insertion_functor::insertion_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1636 · function

```
boost::container::slist::insertion_functor::insertion_functor(Icont & icont,typename Icont::const_iterator prev)
```

AST · строки 1636–1638

```
1637 Инициализирует — : icont_(icont), prev_(prev), ret_(prev.unconst())
1638 Пустое тело функции.
```

<a id="sym-1632543"></a>

## boost::container::slist::insertion_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1640 · function

```
void boost::container::slist::insertion_functor::operator ()(Node & n)
```

AST · строки 1640–1643

```
1642 Записывает в ret_ значение this->icont_.insert_after(prev_, n)
```

<a id="sym-1632544"></a>

## boost::container::slist::insertion_functor::inserted_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1645 · function

```
iiterator boost::container::slist::insertion_functor::inserted_first() const
```

AST · строки 1645–1646

```
1646 Возвращает ret_
```

<a id="sym-1632545"></a>

## boost::container::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1659 · prototype

```
boost::container::slist(InpIt,InpIt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632546"></a>

## boost::container::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/slist.hpp, строка 1663 · prototype

```
boost::container::slist(InpIt,InpIt,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632547"></a>

## boost::container::small_vector_allocator::BOOST_COPYABLE_AND_MOVABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 134 · function

```
boost::container::small_vector_allocator::BOOST_COPYABLE_AND_MOVABLE(small_vector_allocator) const
```

Границы Ctags · строки 134–137

```
137 Возвращает static_cast<const allocator_type&>(*this)
```

<a id="sym-1632548"></a>

## boost::container::small_vector_allocator::as_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 139 · function

```
allocator_type & boost::container::small_vector_allocator::as_base()
```

Границы Ctags · строки 139–140

```
140 Возвращает static_cast<allocator_type&>(*this)
```

<a id="sym-1632549"></a>

## boost::container::small_vector_allocator::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 177 · function

```
small_vector_allocator () boost::container::small_vector_allocator::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value)
```

AST · строки 177–178

```
178 Пустое тело функции.
```

<a id="sym-1632550"></a>

## boost::container::small_vector_allocator::small_vector_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 182 · function

```
boost::container::small_vector_allocator::small_vector_allocator(const small_vector_allocator & other)
```

AST · строки 182–185

```
184 Инициализирует — : allocator_type(other.as_base())
185 Пустое тело функции.
```

<a id="sym-1632551"></a>

## boost::container::small_vector_allocator::small_vector_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 189 · function

```
boost::container::small_vector_allocator::small_vector_allocator(BOOST_RV_REF (small_vector_allocator)other)
```

Границы Ctags · строки 189–192

```
192 Пустое тело функции.
```

<a id="sym-1632552"></a>

## boost::container::small_vector_allocator::small_vector_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 197 · function

```
boost::container::small_vector_allocator::small_vector_allocator(const small_vector_allocator<U,OtherVoidAllocator,OtherOptions> & other)
```

AST · строки 197–200

```
199 Инициализирует — : allocator_type(other.as_base())
200 Пустое тело функции.
```

<a id="sym-1632553"></a>

## boost::container::small_vector_allocator::small_vector_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 205 · function

```
boost::container::small_vector_allocator::small_vector_allocator(BOOST_RV_REF (small_vector_allocator<U BOOST_MOVE_I OtherVoidAllocator BOOST_MOVE_I OtherOptions>)other)
```

Границы Ctags · строки 205–208

```
208 Пустое тело функции.
```

<a id="sym-1632554"></a>

## boost::container::small_vector_allocator::small_vector_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 212 · function

```
boost::container::small_vector_allocator::small_vector_allocator(const allocator_type & other)
```

AST · строки 212–215

```
214 Инициализирует — : allocator_type(other)
215 Пустое тело функции.
```

<a id="sym-1632555"></a>

## boost::container::small_vector_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 220 · function

```
small_vector_allocator & boost::container::small_vector_allocator::operator =(BOOST_COPY_ASSIGN_REF (small_vector_allocator)other)
```

AST с фрагментами · строки 220–221

```
221 Возвращает static_cast<small_vector_allocator&>(this->allocator_type::operator=(other.as_base()))
```

<a id="sym-1632556"></a>

## boost::container::small_vector_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 226 · function

```
small_vector_allocator & boost::container::small_vector_allocator::operator =(BOOST_RV_REF (small_vector_allocator)other)
```

AST с фрагментами · строки 226–227

```
227 Возвращает static_cast<small_vector_allocator&>(this->allocator_type::operator=(::boost::move(other.as_base())))
```

<a id="sym-1632557"></a>

## boost::container::small_vector_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 233 · function

```
small_vector_allocator & boost::container::small_vector_allocator::operator =(BOOST_COPY_ASSIGN_REF (small_vector_allocator<U BOOST_MOVE_I OtherVoidAllocator BOOST_MOVE_I Options>)other)
```

AST с фрагментами · строки 233–234

```
234 Возвращает static_cast<small_vector_allocator&>(this->allocator_type::operator=(other.as_base()))
```

<a id="sym-1632558"></a>

## boost::container::small_vector_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 240 · function

```
small_vector_allocator & boost::container::small_vector_allocator::operator =(BOOST_RV_REF (small_vector_allocator<U BOOST_MOVE_I OtherVoidAllocator BOOST_MOVE_I Options>)other)
```

AST с фрагментами · строки 240–241

```
241 Возвращает static_cast<small_vector_allocator&>(this->allocator_type::operator=(::boost::move(other.as_base())))
```

<a id="sym-1632559"></a>

## boost::container::small_vector_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 246 · function

```
small_vector_allocator & boost::container::small_vector_allocator::operator =(const allocator_type & other)
```

AST с фрагментами · строки 246–247

```
247 Возвращает static_cast<small_vector_allocator&>(this->allocator_type::operator=(other))
```

<a id="sym-1632560"></a>

## boost::container::small_vector_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 250 · function

```
pointer boost::container::small_vector_allocator::allocate(size_type count,const_void_pointer hint=const_void_pointer ())
```

AST · строки 250–251

```
251 Возвращает allocator_traits_type::allocate(this->as_base(), count, hint)
```

<a id="sym-1632561"></a>

## boost::container::small_vector_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 255 · function

```
void boost::container::small_vector_allocator::deallocate(pointer ptr,size_type n)
```

AST · строки 255–259

```
257 Если (!this->is_internal_storage(ptr))
258   Вызывает allocator_traits_type::deallocate(this->as_base(), ptr, n)
```

<a id="sym-1632562"></a>

## boost::container::small_vector_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 263 · function

```
size_type boost::container::small_vector_allocator::max_size() const
```

Границы Ctags · строки 263–264

```
264 Возвращает allocator_traits_type::max_size(this->as_base())
```

<a id="sym-1632563"></a>

## boost::container::small_vector_allocator::select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 266 · function

```
small_vector_allocator boost::container::small_vector_allocator::select_on_container_copy_construction() const
```

AST · строки 266–267

```
267 Возвращает small_vector_allocator(allocator_traits_type::select_on_container_copy_construction(this->as_base()))
```

<a id="sym-1632564"></a>

## boost::container::small_vector_allocator::storage_is_unpropagable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 269 · function

```
bool boost::container::small_vector_allocator::storage_is_unpropagable(pointer p) const
```

AST · строки 269–270

```
270 Возвращает this->is_internal_storage(p) || allocator_traits_type::storage_is_unpropagable(this->as_base(), p)
```

<a id="sym-1632565"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 274 · function

```
void boost::container::swap(small_vector_allocator & l,small_vector_allocator & r)
```

Границы Ctags · строки 274–275

```
275 Вызывает boost::adl_move_swap(l.as_base(), r.as_base())
```

<a id="sym-1632566"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 279 · function

```
bool boost::container::operator ==(const small_vector_allocator & l,const small_vector_allocator & r)
```

Границы Ctags · строки 279–280

```
280 Возвращает allocator_traits_type::equal(l.as_base(), r.as_base())
```

<a id="sym-1632567"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 284 · function

```
bool boost::container::operator !=(const small_vector_allocator & l,const small_vector_allocator & r)
```

Границы Ctags · строки 284–285

```
285 Возвращает !(l == r)
```

<a id="sym-1632568"></a>

## boost::container::small_vector_allocator::is_internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 294 · function

```
bool boost::container::small_vector_allocator::is_internal_storage(const_pointer p) const
```

AST · строки 294–295

```
295 Возвращает this->internal_storage() == p
```

<a id="sym-1632569"></a>

## boost::container::small_vector_allocator::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 298 · prototype

```
const_pointer boost::container::small_vector_allocator::internal_storage() const
```

[Разбор связанной реализации](symbols-1633.md#sym-1632587)

<a id="sym-1632570"></a>

## boost::container::small_vector_allocator::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 299 · prototype

```
pointer boost::container::small_vector_allocator::internal_storage()
```

[Разбор связанной реализации](symbols-1633.md#sym-1632588)

<a id="sym-1632571"></a>

## boost::container::small_vector_base::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 373 · function

```
const_pointer boost::container::small_vector_base::internal_storage() const
```

Границы Ctags · строки 373–374

```
374 Возвращает this->base_type::get_stored_allocator().internal_storage()
```

<a id="sym-1632572"></a>

## boost::container::small_vector_base::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 377 · function

```
pointer boost::container::small_vector_base::internal_storage()
```

Границы Ctags · строки 377–378

```
378 Возвращает this->base_type::get_stored_allocator().internal_storage()
```

<a id="sym-1632573"></a>

## boost::container::small_vector_base::as_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 381 · function

```
base_type & boost::container::small_vector_base::as_base()
```

Границы Ctags · строки 381–381

```
381 Возвращает static_cast<base_type&>(*this)
```

<a id="sym-1632574"></a>

## boost::container::small_vector_base::as_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 382 · function

```
const base_type & boost::container::small_vector_base::as_base() const
```

Границы Ctags · строки 382–382

```
382 Возвращает static_cast<const base_type&>(*this)
```

<a id="sym-1632575"></a>

## boost::container::small_vector_base::is_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 386 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::small_vector_base::is_small() const
```

AST · строки 386–387

```
387 Возвращает this->internal_storage() == this->data()
```

<a id="sym-1632576"></a>

## boost::container::small_vector_base::small_vector_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 391 · function

```
boost::container::small_vector_base::small_vector_base(initial_capacity_t,size_type initial_capacity)
```

AST · строки 391–393

```
392 Инициализирует — : base_type(initial_capacity_t(), this->internal_storage(), initial_capacity)
393 Пустое тело функции.
```

<a id="sym-1632577"></a>

## boost::container::small_vector_base::small_vector_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 396 · function

```
boost::container::small_vector_base::small_vector_base(initial_capacity_t,size_type initial_capacity,BOOST_FWD_REF (AllocFwd)a)
```

AST · строки 396–398

```
397 Инициализирует — : base_type(initial_capacity_t(), this->internal_storage(), initial_capacity, ::boost::forward<AllocFwd>(a))
398 Пустое тело функции.
```

<a id="sym-1632578"></a>

## boost::container::small_vector_base::small_vector_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 401 · function

```
boost::container::small_vector_base::small_vector_base(initial_capacity_t,size_type initial_capacity,BOOST_FWD_REF (AllocFwd)a,small_vector_base & x)
```

AST · строки 401–403

```
402 Инициализирует — : base_type(initial_capacity_t(), this->internal_storage(), initial_capacity, ::boost::forward<AllocFwd>(a), x)
403 Пустое тело функции.
```

<a id="sym-1632579"></a>

## boost::container::small_vector_base::small_vector_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 405 · function

```
boost::container::small_vector_base::small_vector_base(maybe_initial_capacity_t,size_type initial_capacity,size_type initial_size)
```

AST · строки 405–410

```
406 Инициализирует — : base_type( maybe_initial_capacity_t() , (initial_capacity >= initial_size) ? this->internal_storage() : pointer() , (initial_capacity >= initial_size) ? initial_capacity : initial_size )
410 Пустое тело функции.
```

<a id="sym-1632580"></a>

## boost::container::small_vector_base::small_vector_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 413 · function

```
boost::container::small_vector_base::small_vector_base(maybe_initial_capacity_t,size_type initial_capacity,size_type initial_size,BOOST_FWD_REF (AllocFwd)a)
```

AST · строки 413–419

```
414 Инициализирует — : base_type(maybe_initial_capacity_t() , (initial_capacity >= initial_size) ? this->internal_storage() : pointer() , (initial_capacity >= initial_size) ? initial_capacity : initial_size , ::boost::forward<AllocFwd>(a) )
419 Пустое тело функции.
```

<a id="sym-1632581"></a>

## boost::container::small_vector_base::prot_shrink_to_fit_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 421 · function

```
void boost::container::small_vector_base::prot_shrink_to_fit_small(const size_type small_capacity)
```

AST · строки 421–422

```
422 Вызывает this->base_type::prot_shrink_to_fit_small(this->internal_storage(), small_capacity)
```

<a id="sym-1632582"></a>

## boost::container::small_vector_base::prot_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 429 · function

```
void boost::container::small_vector_base::prot_swap(small_vector_base & other,size_type internal_capacity_value)
```

Передаёт управление this->base_type::prot_swap_small с аргументами other, internal_capacity_value. Сам вызов записан как отдельная инструкция.

AST · строки 429–430

```
430 Вызывает this->base_type::prot_swap_small(other, internal_capacity_value)
```

<a id="sym-1632583"></a>

## boost::container::small_vector_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 433 · function

```
small_vector_base & boost::container::small_vector_base::operator =(BOOST_COPY_ASSIGN_REF (small_vector_base)other)
```

Границы Ctags с фрагментами · строки 433–434

```
434 Возвращает static_cast<small_vector_base&>(this->base_type::operator=(static_cast<base_type const&>(other)))
```

<a id="sym-1632584"></a>

## boost::container::small_vector_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 436 · function

```
small_vector_base & boost::container::small_vector_base::operator =(BOOST_RV_REF (small_vector_base)other)
```

Границы Ctags с фрагментами · строки 436–437

```
437 Возвращает static_cast<small_vector_base&>(this->base_type::operator=(BOOST_MOVE_BASE(base_type, other)))
```

<a id="sym-1632585"></a>

## boost::container::small_vector_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 439 · function

```
void boost::container::small_vector_base::swap(small_vector_base & other)
```

Возвращает результат this->base_type::prot_swap_small с аргументами other, 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–440

```
440 Возвращает this->base_type::prot_swap_small(other, 0u)
```

<a id="sym-1632586"></a>

## boost::container::get_small_vector_storage_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 477 · function

```
std::size_t boost::container::get_small_vector_storage_offset()
```

AST · строки 477–481

```
479 Операция — typedef small_vector_storage_offset<T, SecAlloc, Options> struct_type;
480 Возвращает offsetof(struct_type, storage)
```

<a id="sym-1632587"></a>

## boost::container::small_vector_allocator::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 492 · function

```
small_vector_allocator<T,VoidAlloc,Options>::const_pointer boost::container::small_vector_allocator::internal_storage() const
```

AST · строки 492–501

```
494 Объявляет — const vector_type& v = *static_cast<const vector_type*>(static_cast<const void *>(this));
495 Вызывает BOOST_ASSERT((std::size_t(this) % dtl::alignment_of< small_vector_storage_offset<T, allocator_type, Options> >::value) == 0)
496 Объявляет — const char *addr = reinterpret_cast<const char*>(&v);
497 Операция — typedef typename boost::intrusive::pointer_traits<pointer>::template rebind_pointer<const char>::type const_char_pointer;
498 Объявляет — const_void_pointer vptr = boost::intrusive::pointer_traits<const_char_pointer>::pointer_to(*addr) + get_small_vector_storage_offset<T, allocator_type, Options>();
500 Возвращает boost::intrusive::pointer_traits<const_pointer>::static_cast_from(vptr)
```

<a id="sym-1632588"></a>

## boost::container::small_vector_allocator::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 505 · function

```
small_vector_allocator<T,VoidAlloc,Options>::pointer boost::container::small_vector_allocator::internal_storage()
```

Границы Ctags · строки 505–514

```
507 Объявляет — vector_type& v = *static_cast<vector_type*>(static_cast<void*>(this));
508 Вызывает BOOST_ASSERT((std::size_t(this) % dtl::alignment_of< small_vector_storage_offset<T, allocator_type, Options> >::value) == 0)
509 Объявляет — char* addr = reinterpret_cast<char*>(&v);
510 Операция — typedef typename boost::intrusive::pointer_traits<pointer>::template rebind_pointer<char>::type char_pointer;
511 Объявляет — void_pointer vptr = boost::intrusive::pointer_traits<char_pointer>::pointer_to(*addr) + get_small_vector_storage_offset<T, allocator_type, Options>();
513 Возвращает boost::intrusive::pointer_traits<pointer>::static_cast_from(vptr)
```

<a id="sym-1632589"></a>

## boost::container::small_vector::internal_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 556 · function

```
size_type boost::container::small_vector::internal_capacity()
```

AST · строки 556–557

```
557 Возвращает static_capacity
```

<a id="sym-1632590"></a>

## boost::container::small_vector::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 568 · function

```
small_vector () boost::container::small_vector::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value)
```

AST · строки 568–570

```
569 Инициализирует — : base_type(initial_capacity_t(), internal_capacity())
570 Пустое тело функции.
```

<a id="sym-1632591"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 572 · function

```
boost::container::small_vector::small_vector(const allocator_type & a)
```

AST · строки 572–574

```
573 Инициализирует — : base_type(initial_capacity_t(), internal_capacity(), a)
574 Пустое тело функции.
```

<a id="sym-1632592"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 576 · function

```
boost::container::small_vector::small_vector(size_type n)
```

AST · строки 576–578

```
577 Инициализирует — : base_type(maybe_initial_capacity_t(), internal_capacity(), n)
578 Вызывает this->protected_init_n(n, value_init)
```

<a id="sym-1632593"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 580 · function

```
boost::container::small_vector::small_vector(size_type n,const allocator_type & a)
```

AST · строки 580–582

```
581 Инициализирует — : base_type(maybe_initial_capacity_t(), internal_capacity(), n, a)
582 Вызывает this->protected_init_n(n, value_init)
```

<a id="sym-1632594"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 584 · function

```
boost::container::small_vector::small_vector(size_type n,default_init_t)
```

AST · строки 584–586

```
585 Инициализирует — : base_type(maybe_initial_capacity_t(), internal_capacity(), n)
586 Вызывает this->protected_init_n(n, default_init_t())
```

<a id="sym-1632595"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 588 · function

```
boost::container::small_vector::small_vector(size_type n,default_init_t,const allocator_type & a)
```

AST · строки 588–590

```
589 Инициализирует — : base_type(maybe_initial_capacity_t(), internal_capacity(), n, a)
590 Вызывает this->protected_init_n(n, default_init_t())
```

<a id="sym-1632596"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 592 · function

```
boost::container::small_vector::small_vector(size_type n,const value_type & v)
```

AST · строки 592–594

```
593 Инициализирует — : base_type(maybe_initial_capacity_t(), internal_capacity(), n)
594 Вызывает this->protected_init_n(n, v)
```

<a id="sym-1632597"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 596 · function

```
boost::container::small_vector::small_vector(size_type n,const value_type & v,const allocator_type & a)
```

AST · строки 596–598

```
597 Инициализирует — : base_type(maybe_initial_capacity_t(), internal_capacity(), n, a)
598 Вызывает this->protected_init_n(n, v)
```

<a id="sym-1632598"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 618 · function

```
boost::container::small_vector::small_vector(const small_vector & other)
```

AST · строки 618–621

```
619 Инициализирует — : base_type( initial_capacity_t(), internal_capacity() , allocator_traits_type::select_on_container_copy_construction(other.get_stored_allocator()))
621 Вызывает this->assign(other.cbegin(), other.cend())
```

<a id="sym-1632599"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 623 · function

```
boost::container::small_vector::small_vector(const small_vector & other,const allocator_type & a)
```

AST · строки 623–625

```
624 Инициализирует — : base_type(initial_capacity_t(), internal_capacity(), a)
625 Вызывает this->assign(other.cbegin(), other.cend())
```

<a id="sym-1632600"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 627 · function

```
boost::container::small_vector::small_vector(const base_type & other)
```

AST · строки 627–630

```
628 Инициализирует — : base_type( initial_capacity_t(), internal_capacity() , allocator_traits_type::select_on_container_copy_construction(other.get_stored_allocator()))
630 Вызывает this->assign(other.cbegin(), other.cend())
```

<a id="sym-1632601"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 632 · function

```
boost::container::small_vector::small_vector(BOOST_RV_REF (base_type)other)
```

AST · строки 632–634

```
633 Инициализирует — : base_type(initial_capacity_t(), internal_capacity(), ::boost::move(other.get_stored_allocator()), other)
634 Пустое тело функции.
```

<a id="sym-1632602"></a>

## boost::container::small_vector::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 637 · function

```
boost::container::small_vector::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<value_type>::value)
```

AST · строки 637–639

```
638 Инициализирует — : base_type(initial_capacity_t(), internal_capacity(), ::boost::move(other.get_stored_allocator()), other)
639 Пустое тело функции.
```

<a id="sym-1632603"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 641 · function

```
boost::container::small_vector::small_vector(BOOST_RV_REF (small_vector)other,const allocator_type & a)
```

AST · строки 641–643

```
642 Инициализирует — : base_type(initial_capacity_t(), internal_capacity(), a, other)
643 Пустое тело функции.
```

<a id="sym-1632604"></a>

## boost::container::small_vector::small_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 646 · function

```
boost::container::small_vector::small_vector(std::initializer_list<value_type> il,const allocator_type & a=allocator_type ())
```

AST · строки 646–650

```
647 Инициализирует — : base_type(initial_capacity_t(), internal_capacity(), a)
649 Вызывает this->assign(il.begin(), il.end())
```

<a id="sym-1632605"></a>

## boost::container::small_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 653 · function

```
small_vector & boost::container::small_vector::operator =(BOOST_COPY_ASSIGN_REF (small_vector)other)
```

Границы Ctags с фрагментами · строки 653–654

```
654 Возвращает static_cast<small_vector&>(this->base_type::operator=(static_cast<base_type const&>(other)))
```

<a id="sym-1632606"></a>

## boost::container::small_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 656 · function

```
small_vector & boost::container::small_vector::operator =(BOOST_RV_REF (small_vector)other)
```

Границы Ctags с фрагментами · строки 656–660

```
660 Возвращает static_cast<small_vector&>(this->base_type::operator=(BOOST_MOVE_BASE(base_type, other)))
```

<a id="sym-1632607"></a>

## boost::container::small_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 662 · function

```
small_vector & boost::container::small_vector::operator =(const base_type & other)
```

Границы Ctags с фрагментами · строки 662–663

```
663 Возвращает static_cast<small_vector&>(this->base_type::operator=(other))
```

<a id="sym-1632608"></a>

## boost::container::small_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 665 · function

```
small_vector & boost::container::small_vector::operator =(BOOST_RV_REF (base_type)other)
```

Границы Ctags с фрагментами · строки 665–666

```
666 Возвращает static_cast<small_vector&>(this->base_type::operator=(boost::move(other)))
```

<a id="sym-1632609"></a>

## boost::container::small_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 668 · function

```
void boost::container::small_vector::swap(small_vector & other)
```

Возвращает результат this->base_type::prot_swap с аргументами other, static_capacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–669

```
669 Возвращает this->base_type::prot_swap(other, static_capacity)
```

<a id="sym-1632610"></a>

## boost::container::small_vector::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/small_vector.hpp, строка 671 · function

```
void boost::container::small_vector::shrink_to_fit()
```

AST · строки 671–672

```
672 Вызывает this->base_type::prot_shrink_to_fit_small(this->internal_capacity())
```

<a id="sym-1632611"></a>

## boost::container::stable_vector_detail::clear_on_destroy::clear_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 84 · function

```
boost::container::stable_vector_detail::clear_on_destroy::clear_on_destroy(C & c)
```

AST · строки 84–86

```
85 Инициализирует — : c_(c), do_clear_(true)
86 Пустое тело функции.
```

<a id="sym-1632612"></a>

## boost::container::stable_vector_detail::clear_on_destroy::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 88 · function

```
void boost::container::stable_vector_detail::clear_on_destroy::release()
```

Выполняет присваивание do_clear_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–89

```
89 Записывает в do_clear_ значение false
```

<a id="sym-1632613"></a>

## boost::container::stable_vector_detail::clear_on_destroy::~clear_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 91 · function

```
boost::container::stable_vector_detail::clear_on_destroy::~clear_on_destroy()
```

AST · строки 91–97

```
93 Если (do_clear_)
94   Вызывает c_.clear()
95   Вызывает c_.priv_clear_pool()
```

<a id="sym-1632614"></a>

## boost::container::stable_vector_detail::clear_on_destroy::clear_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 100 · prototype

```
boost::container::stable_vector_detail::clear_on_destroy::clear_on_destroy(const clear_on_destroy &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632615"></a>

## boost::container::stable_vector_detail::clear_on_destroy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 101 · prototype

```
clear_on_destroy & boost::container::stable_vector_detail::clear_on_destroy::operator =(const clear_on_destroy &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632616"></a>

## boost::container::stable_vector_detail::node_base::node_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 125 · function

```
boost::container::stable_vector_detail::node_base::node_base(const node_base_ptr_ptr & n)
```

AST · строки 125–127

```
126 Инициализирует — : up(n)
127 Пустое тело функции.
```

<a id="sym-1632617"></a>

## boost::container::stable_vector_detail::node_base::node_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 129 · function

```
boost::container::stable_vector_detail::node_base::node_base()
```

AST · строки 129–131

```
130 Инициализирует — : up()
131 Пустое тело функции.
```

<a id="sym-1632618"></a>

## boost::container::stable_vector_detail::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 155 · function

```
boost::container::stable_vector_detail::node::node(const typename hook_type::node_base_ptr_ptr & n)
```

AST · строки 155–157

```
156 Инициализирует — : hook_type(n)
157 Пустое тело функции.
```

<a id="sym-1632619"></a>

## boost::container::stable_vector_detail::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 159 · function

```
boost::container::stable_vector_detail::node::node()
```

AST · строки 159–160

```
160 Пустое тело функции.
```

<a id="sym-1632620"></a>

## boost::container::stable_vector_detail::node::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 168 · function

```
T & boost::container::stable_vector_detail::node::get_data()
```

Границы Ctags · строки 168–169

```
169 Возвращает *boost::move_detail::launder_cast<T*>(&this->m_storage)
```

<a id="sym-1632621"></a>

## boost::container::stable_vector_detail::node::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 171 · function

```
const T & boost::container::stable_vector_detail::node::get_data() const
```

Границы Ctags · строки 171–172

```
172 Возвращает *boost::move_detail::launder_cast<const T*>(&this->m_storage)
```

<a id="sym-1632622"></a>

## boost::container::stable_vector_detail::node::get_data_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 174 · function

```
T * boost::container::stable_vector_detail::node::get_data_ptr()
```

AST · строки 174–175

```
175 Возвращает boost::move_detail::launder_cast<T*>(&this->m_storage)
```

<a id="sym-1632623"></a>

## boost::container::stable_vector_detail::node::get_data_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 177 · function

```
const T * boost::container::stable_vector_detail::node::get_data_ptr() const
```

AST · строки 177–178

```
178 Возвращает boost::move_detail::launder_cast<const T*>(&this->m_storage)
```

<a id="sym-1632624"></a>

## boost::container::stable_vector_detail::node::~node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 180 · function

```
boost::container::stable_vector_detail::node::~node()
```

AST · строки 180–181

```
181 Вызывает boost::move_detail::launder_cast<T*>(&this->m_storage)->~T()
```

<a id="sym-1632625"></a>

## boost::container::stable_vector_detail::node::destroy_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 188 · function

```
void boost::container::stable_vector_detail::node::destroy_header()
```

AST · строки 188–189

```
189 Вызывает static_cast<hook_type*>(this)->~hook_type()
```

<a id="sym-1632626"></a>

## boost::container::stable_vector_detail::index_traits::ptr_to_node_base_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 224 · function

```
node_base_ptr_ptr boost::container::stable_vector_detail::index_traits::ptr_to_node_base_ptr(node_base_ptr & n)
```

Возвращает результат node_base_ptr_ptr_traits::pointer_to с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–225

```
225 Возвращает node_base_ptr_ptr_traits::pointer_to(n)
```

<a id="sym-1632627"></a>

## boost::container::stable_vector_detail::index_traits::fix_up_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 227 · function

```
void boost::container::stable_vector_detail::index_traits::fix_up_pointers(index_iterator first,index_iterator last)
```

AST · строки 227–235

```
229 Цикл с условием — while(first != last)
230   Операция — typedef typename index_type::reference node_base_ptr_ref;
231   Объявляет — node_base_ptr_ref nbp = *first;
232   Записывает в nbp->up значение index_traits::ptr_to_node_base_ptr(nbp)
233   Операция — ++first
```

<a id="sym-1632628"></a>

## boost::container::stable_vector_detail::index_traits::get_fix_up_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 237 · function

```
index_iterator boost::container::stable_vector_detail::index_traits::get_fix_up_end(index_type & index)
```

AST · строки 237–238

```
238 Возвращает index.end() - (ExtraPointers - 1)
```

<a id="sym-1632629"></a>

## boost::container::stable_vector_detail::index_traits::fix_up_pointers_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 240 · function

```
void boost::container::stable_vector_detail::index_traits::fix_up_pointers_from(index_type & index,index_iterator first)
```

AST · строки 240–241

```
241 Вызывает index_traits::fix_up_pointers(first, index_traits::get_fix_up_end(index))
```

<a id="sym-1632630"></a>

## boost::container::stable_vector_detail::index_traits::readjust_end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 243 · function

```
void boost::container::stable_vector_detail::index_traits::readjust_end_node(index_type & index,node_base_type & end_node)
```

AST · строки 243–254

```
245 Если (!index.empty())
246   Объявляет — index_iterator end_node_it(index_traits::get_fix_up_end(index));
247   Объявляет — node_base_ptr &end_node_idx_ref = *(--end_node_it);
248   Записывает в end_node_idx_ref значение node_base_ptr_traits::pointer_to(end_node)
249   Записывает в end_node.up значение node_base_ptr_ptr_traits::pointer_to(end_node_idx_ref)
251 Иначе
252   Записывает в end_node.up значение node_base_ptr_ptr()
```

<a id="sym-1632631"></a>

## boost::container::stable_vector_detail::index_traits::initialize_end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 256 · function

```
void boost::container::stable_vector_detail::index_traits::initialize_end_node(index_type & index,node_base_type & end_node,const size_type index_capacity_if_empty)
```

AST · строки 256–265

```
258 Если (index.empty())
259   Вызывает index.reserve(index_capacity_if_empty + ExtraPointers)
260   Вызывает index.resize(ExtraPointers)
261   Объявляет — node_base_ptr &end_node_ref = *index.data();
262   Записывает в end_node_ref значение node_base_ptr_traits::pointer_to(end_node)
263   Записывает в end_node.up значение index_traits::ptr_to_node_base_ptr(end_node_ref)
```

<a id="sym-1632632"></a>

## boost::container::stable_vector_detail::index_traits::invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 268 · function

```
bool boost::container::stable_vector_detail::index_traits::invariants(index_type & index)
```

AST · строки 268–279

```
270 Цикл — for( index_iterator it = index.begin() , it_end = index_traits::get_fix_up_end(index) ; it != it_end ; ++it)
274   Если ((*it)->up != index_traits::ptr_to_node_base_ptr(*it))
275     Возвращает false
278 Возвращает true
```

<a id="sym-1632633"></a>

## boost::container::stable_vector_iterator::nat::node_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 319 · function

```
node_base_ptr boost::container::stable_vector_iterator::nat::node_pointer() const
```

Возвращает результат node_base_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–320

```
320 Возвращает node_base_ptr()
```

<a id="sym-1632634"></a>

## boost::container::stable_vector_iterator::stable_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 330 · function

```
boost::container::stable_vector_iterator::stable_vector_iterator(node_base_ptr p)
```

AST · строки 330–332

```
331 Инициализирует — : m_pn(p)
332 Пустое тело функции.
```

<a id="sym-1632635"></a>

## boost::container::stable_vector_iterator::stable_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 334 · function

```
boost::container::stable_vector_iterator::stable_vector_iterator()
```

AST · строки 334–336

```
335 Инициализирует — : m_pn()
336 Пустое тело функции.
```

<a id="sym-1632636"></a>

## boost::container::stable_vector_iterator::stable_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 338 · function

```
boost::container::stable_vector_iterator::stable_vector_iterator(const stable_vector_iterator & other)
```

AST · строки 338–340

```
339 Инициализирует — : m_pn(other.node_pointer())
340 Пустое тело функции.
```

<a id="sym-1632637"></a>

## boost::container::stable_vector_iterator::stable_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 342 · function

```
boost::container::stable_vector_iterator::stable_vector_iterator(const nonconst_iterator & other)
```

AST · строки 342–344

```
343 Инициализирует — : m_pn(other.node_pointer())
344 Пустое тело функции.
```

<a id="sym-1632638"></a>

## boost::container::stable_vector_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 346 · function

```
stable_vector_iterator & boost::container::stable_vector_iterator::operator =(const stable_vector_iterator & other)
```

Границы Ctags · строки 346–347

```
347 Записывает в m_pn значение other.node_pointer()
347 Возвращает *this
```

<a id="sym-1632639"></a>

## boost::container::stable_vector_iterator::node_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 350 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD node_ptr boost::container::stable_vector_iterator::node_pointer() const
```

Возвращает результат node_ptr_traits::static_cast_from с аргументами m_pn. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 350–351

```
351 Возвращает node_ptr_traits::static_cast_from(m_pn)
```

<a id="sym-1632640"></a>

## boost::container::stable_vector_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 356 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::stable_vector_iterator::operator *() const
```

Границы Ctags · строки 356–357

```
357 Возвращает node_pointer()->get_data()
```

<a id="sym-1632641"></a>

## boost::container::stable_vector_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 360 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD pointer boost::container::stable_vector_iterator::operator ->() const
```

Границы Ctags с фрагментами · строки 360–361

```
361 Возвращает ptr_traits::pointer_to(this->operator*())
```

<a id="sym-1632642"></a>

## boost::container::stable_vector_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 364 · function

```
stable_vector_iterator & boost::container::stable_vector_iterator::operator ++()
```

Границы Ctags · строки 364–369

```
366 Объявляет — node_base_ptr_ptr p(this->m_pn->up);
367 Записывает в this->m_pn значение *(++p)
368 Возвращает *this
```

<a id="sym-1632643"></a>

## boost::container::stable_vector_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 371 · function

```
stable_vector_iterator boost::container::stable_vector_iterator::operator ++(int)
```

Границы Ctags · строки 371–372

```
372 Объявляет — stable_vector_iterator tmp(*this);
372 Операция — ++*this
372 Возвращает stable_vector_iterator(tmp)
```

<a id="sym-1632644"></a>

## boost::container::stable_vector_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 374 · function

```
stable_vector_iterator & boost::container::stable_vector_iterator::operator --()
```

Границы Ctags · строки 374–379

```
376 Объявляет — node_base_ptr_ptr p(this->m_pn->up);
377 Записывает в this->m_pn значение *(--p)
378 Возвращает *this
```

<a id="sym-1632645"></a>

## boost::container::stable_vector_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 381 · function

```
stable_vector_iterator boost::container::stable_vector_iterator::operator --(int)
```

Границы Ctags · строки 381–382

```
382 Объявляет — stable_vector_iterator tmp(*this);
382 Операция — --*this
382 Возвращает stable_vector_iterator(tmp)
```

<a id="sym-1632646"></a>

## boost::container::stable_vector_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 385 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::stable_vector_iterator::operator [](difference_type off) const
```

AST · строки 385–386

```
386 Возвращает node_ptr_traits::static_cast_from(this->m_pn->up[off])->get_data()
```

<a id="sym-1632647"></a>

## boost::container::stable_vector_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 389 · function

```
stable_vector_iterator & boost::container::stable_vector_iterator::operator +=(difference_type off)
```

Границы Ctags · строки 389–393

```
391 Если (off)
391   Записывает в this->m_pn значение this->m_pn->up[off]
392 Возвращает *this
```

<a id="sym-1632648"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 396 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stable_vector_iterator boost::container::operator +(const stable_vector_iterator & left,difference_type off)
```

AST · строки 396–401

```
398 Объявляет — stable_vector_iterator tmp(left);
399 Обновляет tmp операцией += с off
400 Возвращает tmp
```

<a id="sym-1632649"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 404 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stable_vector_iterator boost::container::operator +(difference_type off,const stable_vector_iterator & right)
```

AST · строки 404–409

```
406 Объявляет — stable_vector_iterator tmp(right);
407 Обновляет tmp операцией += с off
408 Возвращает tmp
```

<a id="sym-1632650"></a>

## boost::container::stable_vector_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 411 · function

```
stable_vector_iterator & boost::container::stable_vector_iterator::operator -=(difference_type off)
```

Границы Ctags · строки 411–412

```
412 Обновляет *this операцией += с -off
412 Возвращает *this
```

<a id="sym-1632651"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 415 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stable_vector_iterator boost::container::operator -(const stable_vector_iterator & left,difference_type off)
```

AST · строки 415–420

```
417 Объявляет — stable_vector_iterator tmp(left);
418 Обновляет tmp операцией -= с off
419 Возвращает tmp
```

<a id="sym-1632652"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 424 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD difference_type boost::container::operator -(const stable_vector_iterator & left,const stable_vector_iterator & right)
```

AST · строки 424–425

```
425 Возвращает left.m_pn->up - right.m_pn->up
```

<a id="sym-1632653"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 429 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const stable_vector_iterator & l,const stable_vector_iterator & r)
```

Результат определяет оператор == для левого операнда l.m_pn и правого операнда r.m_pn.

Границы Ctags · строки 429–430

```
430 Возвращает l.m_pn == r.m_pn
```

<a id="sym-1632654"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 433 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const stable_vector_iterator & l,const stable_vector_iterator & r)
```

Результат определяет оператор != для левого операнда l.m_pn и правого операнда r.m_pn.

Границы Ctags · строки 433–434

```
434 Возвращает l.m_pn != r.m_pn
```

<a id="sym-1632655"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 437 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const stable_vector_iterator & l,const stable_vector_iterator & r)
```

Результат определяет оператор < для левого операнда l.m_pn->up и правого операнда r.m_pn->up.

Границы Ctags · строки 437–438

```
438 Возвращает l.m_pn->up < r.m_pn->up
```

<a id="sym-1632656"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 441 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const stable_vector_iterator & l,const stable_vector_iterator & r)
```

Результат определяет оператор <= для левого операнда l.m_pn->up и правого операнда r.m_pn->up.

Границы Ctags · строки 441–442

```
442 Возвращает l.m_pn->up <= r.m_pn->up
```

<a id="sym-1632657"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 445 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const stable_vector_iterator & l,const stable_vector_iterator & r)
```

Результат определяет оператор > для левого операнда l.m_pn->up и правого операнда r.m_pn->up.

Границы Ctags · строки 445–446

```
446 Возвращает l.m_pn->up > r.m_pn->up
```

<a id="sym-1632658"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 449 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const stable_vector_iterator & l,const stable_vector_iterator & r)
```

Результат определяет оператор >= для левого операнда l.m_pn->up и правого операнда r.m_pn->up.

Границы Ctags · строки 449–450

```
450 Возвращает l.m_pn->up >= r.m_pn->up
```

<a id="sym-1632659"></a>

## boost::container::stable_vector::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 557 · function

```
node_ptr boost::container::stable_vector::allocate_one()
```

AST · строки 557–558

```
558 Возвращает allocator_version_traits_t::allocate_one(this->priv_node_alloc())
```

<a id="sym-1632660"></a>

## boost::container::stable_vector::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 560 · function

```
void boost::container::stable_vector::deallocate_one(const node_ptr & p)
```

AST · строки 560–561

```
561 Вызывает allocator_version_traits_t::deallocate_one(this->priv_node_alloc(), p)
```

<a id="sym-1632661"></a>

## boost::container::stable_vector::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 563 · function

```
void boost::container::stable_vector::allocate_individual(typename allocator_traits_type::size_type n,multiallocation_chain & m)
```

AST · строки 563–564

```
564 Вызывает allocator_version_traits_t::allocate_individual(this->priv_node_alloc(), n, m)
```

<a id="sym-1632662"></a>

## boost::container::stable_vector::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 566 · function

```
void boost::container::stable_vector::deallocate_individual(multiallocation_chain & holder)
```

AST · строки 566–567

```
567 Вызывает allocator_version_traits_t::deallocate_individual(this->priv_node_alloc(), holder)
```

<a id="sym-1632663"></a>

## boost::container::stable_vector::BOOST_COPYABLE_AND_MOVABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 605 · prototype

```
boost::container::stable_vector::BOOST_COPYABLE_AND_MOVABLE(stable_vector)
```

[Одноимённые определения макроса](macros.md#macro-65)

<a id="sym-1632664"></a>

## boost::container::stable_vector::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 627 · function

```
stable_vector () boost::container::stable_vector::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<ValueAllocator>::value)
```

AST · строки 627–631

```
628 Инициализирует — : internal_data(), index()
630 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
```

<a id="sym-1632665"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 638 · function

```
boost::container::stable_vector::stable_vector(const allocator_type & al)
```

AST · строки 638–642

```
639 Инициализирует — : internal_data(al), index(al)
641 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
```

<a id="sym-1632666"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 651 · function

```
boost::container::stable_vector::stable_vector(size_type n)
```

AST · строки 651–658

```
652 Инициализирует — : internal_data(), index()
654 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
655 Вызывает this->resize(n)
656 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
657 Вызывает cod.release()
```

<a id="sym-1632667"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 669 · function

```
boost::container::stable_vector::stable_vector(size_type n,default_init_t)
```

AST · строки 669–676

```
670 Инициализирует — : internal_data(), index()
672 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
673 Вызывает this->resize(n, default_init)
674 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
675 Вызывает cod.release()
```

<a id="sym-1632668"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 685 · function

```
boost::container::stable_vector::stable_vector(size_type n,const allocator_type & a)
```

AST · строки 685–692

```
686 Инициализирует — : internal_data(), index(a)
688 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
689 Вызывает this->resize(n)
690 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
691 Вызывает cod.release()
```

<a id="sym-1632669"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 703 · function

```
boost::container::stable_vector::stable_vector(size_type n,default_init_t,const allocator_type & a)
```

AST · строки 703–710

```
704 Инициализирует — : internal_data(), index(a)
706 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
707 Вызывает this->resize(n, default_init)
708 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
709 Вызывает cod.release()
```

<a id="sym-1632670"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 719 · function

```
boost::container::stable_vector::stable_vector(size_type n,const T & t,const allocator_type & al=allocator_type ())
```

AST · строки 719–726

```
720 Инициализирует — : internal_data(al), index(al)
722 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
723 Вызывает this->insert(this->cend(), n, t)
724 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
725 Вызывает cod.release()
```

<a id="sym-1632671"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 736 · function

```
boost::container::stable_vector::stable_vector(InputIterator first,InputIterator last,const allocator_type & al=allocator_type ())
```

AST · строки 736–743

```
737 Инициализирует — : internal_data(al), index(al)
739 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
740 Вызывает this->insert(this->cend(), first, last)
741 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
742 Вызывает cod.release()
```

<a id="sym-1632672"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 750 · function

```
boost::container::stable_vector::stable_vector(const stable_vector & x)
```

AST · строки 750–760

```
751 Инициализирует — : internal_data(allocator_traits<node_allocator_type>:: select_on_container_copy_construction(x.priv_node_alloc())) , index(allocator_traits<allocator_type>:: select_on_container_copy_construction(x.index.get_stored_allocator()))
756 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
757 Вызывает this->insert(this->cend(), x.begin(), x.end())
758 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
759 Вызывает cod.release()
```

<a id="sym-1632673"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 770 · function

```
boost::container::stable_vector::stable_vector(std::initializer_list<value_type> il,const allocator_type & l=allocator_type ())
```

AST · строки 770–777

```
771 Инициализирует — : internal_data(l), index(l)
773 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
774 Вызывает insert(cend(), il.begin(), il.end())
775 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
776 Вызывает cod.release()
```

<a id="sym-1632674"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 785 · function

```
boost::container::stable_vector::stable_vector(BOOST_RV_REF (stable_vector)x)
```

Передаёт управление this->priv_swap_members с аргументами x. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 785–789

```
788 Вызывает this->priv_swap_members(x)
```

<a id="sym-1632675"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 796 · function

```
boost::container::stable_vector::stable_vector(const stable_vector & x,const allocator_type & a)
```

AST · строки 796–803

```
797 Инициализирует — : internal_data(a), index(a)
799 Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
800 Вызывает this->insert(this->cend(), x.begin(), x.end())
801 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
802 Вызывает cod.release()
```

<a id="sym-1632676"></a>

## boost::container::stable_vector::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 811 · function

```
boost::container::stable_vector::stable_vector(BOOST_RV_REF (stable_vector)x,const allocator_type & a)
```

Границы Ctags · строки 811–824

```
814 Если (this->priv_node_alloc() == x.priv_node_alloc())
815   Вызывает this->index.swap(x.index)
816   Вызывает this->priv_swap_members(x)
818 Иначе
819   Объявляет — stable_vector_detail::clear_on_destroy<stable_vector> cod(*this);
820   Вызывает this->insert(this->cend(), boost::make_move_iterator(x.begin()), boost::make_move_iterator(x.end()))
821   Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
822   Вызывает cod.release()
```

<a id="sym-1632677"></a>

## boost::container::stable_vector::~stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 832 · function

```
boost::container::stable_vector::~stable_vector()
```

AST · строки 832–836

```
834 Вызывает this->clear()
835 Вызывает this->priv_clear_pool()
```

<a id="sym-1632678"></a>

## boost::container::stable_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 846 · function

```
stable_vector & boost::container::stable_vector::operator =(BOOST_COPY_ASSIGN_REF (stable_vector)x)
```

Границы Ctags · строки 846–863

```
848 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
849 Если (BOOST_LIKELY(this != &x))
850   Объявляет — node_allocator_type &this_alloc = this->priv_node_alloc();
851   Объявляет — const node_allocator_type &x_alloc = x.priv_node_alloc();
852   Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_copy_assignment::value> flag;
854   Если (flag && this_alloc != x_alloc)
855     Вызывает this->clear()
856     Вызывает this->shrink_to_fit()
858   Вызывает dtl::assign_alloc(this->priv_node_alloc(), x.priv_node_alloc(), flag)
859   Вызывает dtl::assign_alloc(this->index.get_stored_allocator(), x.index.get_stored_allocator(), flag)
860   Вызывает this->assign(x.begin(), x.end())
862 Возвращает *this
```

<a id="sym-1632679"></a>

## boost::container::stable_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 876 · function

```
stable_vector & boost::container::stable_vector::operator =(BOOST_RV_REF (stable_vector)x)
```

Границы Ctags · строки 876–890

```
880 Если (BOOST_LIKELY(this != &x))
883   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
886   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
887   Вызывает this->priv_move_assign(boost::move(x), flag)
889 Возвращает *this
```

<a id="sym-1632680"></a>

## boost::container::stable_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 896 · function

```
stable_vector & boost::container::stable_vector::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 896–901

```
898 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
899 Вызывает assign(il.begin(), il.end())
900 Возвращает *this
```

<a id="sym-1632681"></a>

## boost::container::stable_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 909 · function

```
void boost::container::stable_vector::assign(size_type n,const T & t)
```

AST · строки 909–913

```
911 Операция — typedef constant_iterator<value_type> cvalue_iterator;
912 Вызывает this->assign(cvalue_iterator(t, n), cvalue_iterator())
```

<a id="sym-1632682"></a>

## boost::container::stable_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 927 · function

```
dtl::disable_if_convertible<InputIterator,size_type>::type boost::container::stable_vector::assign(InputIterator first,InputIterator last)
```

AST · строки 927–940

```
929 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
930 Объявляет — iterator first1 = this->begin();
931 Объявляет — iterator last1 = this->end();
932 Цикл — for ( ; first1 != last1 && first != last; ++first1, ++first)
933   Записывает в *first1 значение *first
934 Если (first == last)
935   Вызывает this->erase(first1, last1)
937 Иначе
938   Вызывает this->insert(last1, first, last)
```

<a id="sym-1632683"></a>

## boost::container::stable_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 948 · function

```
void boost::container::stable_vector::assign(std::initializer_list<value_type> il)
```

AST · строки 948–952

```
950 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
951 Вызывает assign(il.begin(), il.end())
```

<a id="sym-1632684"></a>

## boost::container::stable_vector::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 961 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::stable_vector::get_allocator() const
```

Возвращает результат this->priv_node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–962

```
962 Возвращает this->priv_node_alloc()
```

<a id="sym-1632685"></a>

## boost::container::stable_vector::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 972 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::stable_vector::get_stored_allocator() const
```

Возвращает результат this->priv_node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 972–973

```
973 Возвращает this->priv_node_alloc()
```

<a id="sym-1632686"></a>

## boost::container::stable_vector::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 983 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::stable_vector::get_stored_allocator()
```

Возвращает результат this->priv_node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 983–984

```
984 Возвращает this->priv_node_alloc()
```

<a id="sym-1632687"></a>

## boost::container::stable_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 998 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::stable_vector::begin()
```

Границы Ctags · строки 998–999

```
999 Возвращает (this->index.empty()) ? this->end(): iterator(node_ptr_traits::static_cast_from(this->index.front()))
```

<a id="sym-1632688"></a>

## boost::container::stable_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1007 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::stable_vector::begin() const
```

Границы Ctags · строки 1007–1008

```
1008 Возвращает (this->index.empty()) ? this->cend() : const_iterator(node_ptr_traits::static_cast_from(this->index.front()))
```

<a id="sym-1632689"></a>

## boost::container::stable_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1016 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::stable_vector::end()
```

Границы Ctags · строки 1016–1017

```
1017 Возвращает iterator(this->priv_get_end_node())
```

<a id="sym-1632690"></a>

## boost::container::stable_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1025 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::stable_vector::end() const
```

Границы Ctags · строки 1025–1026

```
1026 Возвращает const_iterator(this->priv_get_end_node())
```

<a id="sym-1632691"></a>

## boost::container::stable_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1035 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::stable_vector::rbegin()
```

Границы Ctags · строки 1035–1036

```
1036 Возвращает reverse_iterator(this->end())
```

<a id="sym-1632692"></a>

## boost::container::stable_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1045 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::stable_vector::rbegin() const
```

Границы Ctags · строки 1045–1046

```
1046 Возвращает const_reverse_iterator(this->end())
```

<a id="sym-1632693"></a>

## boost::container::stable_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1055 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::stable_vector::rend()
```

Границы Ctags · строки 1055–1056

```
1056 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1632694"></a>

## boost::container::stable_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1065 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::stable_vector::rend() const
```

Границы Ctags · строки 1065–1066

```
1066 Возвращает const_reverse_iterator(this->begin())
```

<a id="sym-1632695"></a>

## boost::container::stable_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1074 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::stable_vector::cbegin() const
```

Возвращает результат this->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1074–1075

```
1075 Возвращает this->begin()
```

<a id="sym-1632696"></a>

## boost::container::stable_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1083 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::stable_vector::cend() const
```

Возвращает результат this->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1083–1084

```
1084 Возвращает this->end()
```

<a id="sym-1632697"></a>

## boost::container::stable_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1093 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::stable_vector::crbegin() const
```

Возвращает результат this->rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1093–1094

```
1094 Возвращает this->rbegin()
```

<a id="sym-1632698"></a>

## boost::container::stable_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1103 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::stable_vector::crend() const
```

Возвращает результат this->rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1103–1104

```
1104 Возвращает this->rend()
```

<a id="sym-1632699"></a>

## boost::container::stable_vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1118 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::stable_vector::empty() const
```

Границы Ctags · строки 1118–1119

```
1119 Возвращает this->index.size() <= ExtraPointers
```

<a id="sym-1632700"></a>

## boost::container::stable_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1127 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::stable_vector::size() const
```

Границы Ctags · строки 1127–1131

```
1129 Объявляет — const size_type index_size = this->index.size();
1130 Возвращает (index_size - ExtraPointers) & (size_type(0u) -size_type(index_size != 0))
```

<a id="sym-1632701"></a>

## boost::container::stable_vector::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1139 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::stable_vector::max_size() const
```

Границы Ctags · строки 1139–1140

```
1140 Возвращает this->index.max_size() - ExtraPointers
```

<a id="sym-1632702"></a>

## boost::container::stable_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1148 · function

```
void boost::container::stable_vector::resize(size_type n)
```

AST · строки 1148–1157

```
1150 Операция — typedef value_init_construct_iterator<value_type> value_init_iterator;
1151 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1152 Если (n > this->size())
1153   Вызывает this->insert( this->cend() , value_init_iterator(n - this->size()), value_init_iterator())
1155 Иначе
1155   Если (n < this->size())
1156     Вызывает this->erase(this->cbegin() + difference_type(n), this->cend())
```

<a id="sym-1632703"></a>

## boost::container::stable_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1167 · function

```
void boost::container::stable_vector::resize(size_type n,default_init_t)
```

AST · строки 1167–1175

```
1169 Операция — typedef default_init_construct_iterator<value_type> default_init_iterator;
1170 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1171 Если (n > this->size())
1172   Вызывает this->insert(this->cend(), default_init_iterator(n - this->size()), default_init_iterator())
1173 Иначе
1173   Если (n < this->size())
1174     Вызывает this->erase(this->cbegin() + difference_type(n), this->cend())
```

<a id="sym-1632704"></a>

## boost::container::stable_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1183 · function

```
void boost::container::stable_vector::resize(size_type n,const T & t)
```

AST · строки 1183–1190

```
1185 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1186 Если (n > this->size())
1187   Вызывает this->insert(this->cend(), n - this->size(), t)
1188 Иначе
1188   Если (n < this->size())
1189     Вызывает this->erase(this->cbegin() + difference_type(n), this->cend())
```

<a id="sym-1632705"></a>

## boost::container::stable_vector::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1199 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::stable_vector::capacity() const
```

Границы Ctags · строки 1199–1209

```
1201 Объявляет — const size_type index_size = this->index.size();
1202 Вызывает BOOST_ASSERT(!index_size || index_size >= ExtraPointers)
1203 Объявляет — const size_type node_extra_capacity = this->internal_data.pool_size;
1205 Вызывает BOOST_ASSERT(node_extra_capacity <= (this->index.capacity()- index_size))
1206 Объявляет — const size_type index_offset = (node_extra_capacity - ExtraPointers) & (size_type(0u) - size_type(index_size != 0));
1208 Возвращает index_size + index_offset
```

<a id="sym-1632706"></a>

## boost::container::stable_vector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1217 · function

```
void boost::container::stable_vector::reserve(size_type n)
```

AST · строки 1217–1240

```
1219 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1220 Если (n > this->max_size())
1221   Вызывает throw_length_error("stable_vector::reserve max_size() exceeded")
1224 Объявляет — size_type sz = this->size();
1225 Объявляет — size_type old_capacity = this->capacity();
1226 Если (n > old_capacity)
1227   Вызывает index_traits_type::initialize_end_node(this->index, this->internal_data.end_node, n)
1228   Объявляет — const void * old_ptr = &index[0];
1229   Вызывает this->index.reserve(n + ExtraPointers)
1230   Объявляет — bool realloced = &index[0] != old_ptr;
1232   Если (realloced)
1233     Вызывает index_traits_type::fix_up_pointers_from(this->index, this->index.begin())
1236   Если ((n - sz) > this->internal_data.pool_size)
1237     Вызывает this->priv_increase_pool((n - sz) - this->internal_data.pool_size)
```

<a id="sym-1632707"></a>

## boost::container::stable_vector::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1248 · function

```
void boost::container::stable_vector::shrink_to_fit()
```

AST · строки 1248–1270

```
1250 Если (this->capacity())
1252   Вызывает this->priv_clear_pool()
1254   Если (this->empty())
1255     Вызывает this->index.clear()
1256     Вызывает this->index.shrink_to_fit()
1257     Записывает в this->internal_data.end_node.up значение node_base_ptr_ptr()
1260   Иначе
1261     Объявляет — const void* old_ptr = &index[0];
1262     Вызывает this->index.shrink_to_fit()
1263     Объявляет — bool realloced = &index[0] != old_ptr;
1265     Если (realloced)
1266       Вызывает index_traits_type::fix_up_pointers_from(this->index, this->index.begin())
```

<a id="sym-1632708"></a>

## boost::container::stable_vector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1287 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::stable_vector::front()
```

Границы Ctags · строки 1287–1291

```
1289 Вызывает BOOST_ASSERT(!this->empty())
1290 Возвращает static_cast<node_reference>(*this->index.front()).get_data()
```

<a id="sym-1632709"></a>

## boost::container::stable_vector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1302 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::stable_vector::front() const
```

Границы Ctags · строки 1302–1306

```
1304 Вызывает BOOST_ASSERT(!this->empty())
1305 Возвращает static_cast<const_node_reference>(*this->index.front()).get_data()
```

<a id="sym-1632710"></a>

## boost::container::stable_vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1317 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::stable_vector::back()
```

Границы Ctags · строки 1317–1321

```
1319 Вызывает BOOST_ASSERT(!this->empty())
1320 Возвращает static_cast<node_reference>(*this->index[this->size()-1u]).get_data()
```

<a id="sym-1632711"></a>

## boost::container::stable_vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1332 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::stable_vector::back() const
```

Границы Ctags · строки 1332–1336

```
1334 Вызывает BOOST_ASSERT(!this->empty())
1335 Возвращает static_cast<const_node_reference>(*this->index[this->size()-1u]).get_data()
```

<a id="sym-1632712"></a>

## boost::container::stable_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1347 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::stable_vector::operator [](size_type n)
```

Границы Ctags · строки 1347–1351

```
1349 Вызывает BOOST_ASSERT(this->size() > n)
1350 Возвращает static_cast<node_reference>(*this->index[n]).get_data()
```

<a id="sym-1632713"></a>

## boost::container::stable_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1362 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::stable_vector::operator [](size_type n) const
```

AST · строки 1362–1366

```
1364 Вызывает BOOST_ASSERT(this->size() > n)
1365 Возвращает static_cast<const_node_reference>(*this->index[n]).get_data()
```

<a id="sym-1632714"></a>

## boost::container::stable_vector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1380 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::stable_vector::nth(size_type n)
```

Границы Ctags · строки 1380–1384

```
1382 Вызывает BOOST_ASSERT(this->size() >= n)
1383 Возвращает (this->index.empty()) ? this->end() : iterator(node_ptr_traits::static_cast_from(this->index[n]))
```

<a id="sym-1632715"></a>

## boost::container::stable_vector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1398 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::stable_vector::nth(size_type n) const
```

Границы Ctags · строки 1398–1402

```
1400 Вызывает BOOST_ASSERT(this->size() >= n)
1401 Возвращает (this->index.empty()) ? this->cend() : iterator(node_ptr_traits::static_cast_from(this->index[n]))
```

<a id="sym-1632716"></a>

## boost::container::stable_vector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1415 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::stable_vector::index_of(iterator p)
```

Границы Ctags · строки 1415–1416

```
1416 Возвращает this->priv_index_of(p.node_pointer())
```

<a id="sym-1632717"></a>

## boost::container::stable_vector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1429 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::stable_vector::index_of(const_iterator p) const
```

AST · строки 1429–1430

```
1430 Возвращает this->priv_index_of(p.node_pointer())
```

<a id="sym-1632718"></a>

## boost::container::stable_vector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1441 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::stable_vector::at(size_type n)
```

AST · строки 1441–1447

```
1443 Если (n >= this->size())
1444   Вызывает throw_out_of_range("vector::at invalid subscript")
1446 Возвращает operator[](n)
```

<a id="sym-1632719"></a>

## boost::container::stable_vector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1458 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::stable_vector::at(size_type n) const
```

AST · строки 1458–1464

```
1460 Если (n >= this->size())
1461   Вызывает throw_out_of_range("vector::at invalid subscript")
1463 Возвращает operator[](n)
```

<a id="sym-1632720"></a>

## boost::container::stable_vector::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1483 · function

```
reference boost::container::stable_vector::emplace_back(Args &&...args)
```

AST · строки 1483–1489

```
1485 Операция — typedef emplace_functor<Args...> EmplaceFunctor;
1486 Операция — typedef emplace_iterator<value_type, EmplaceFunctor> EmplaceIterator;
1487 Объявляет — EmplaceFunctor &&ef = EmplaceFunctor(boost::forward<Args>(args)...);
1488 Возвращает *this->insert(this->cend(), EmplaceIterator(ef), EmplaceIterator())
```

<a id="sym-1632721"></a>

## boost::container::stable_vector::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1501 · function

```
iterator boost::container::stable_vector::emplace(const_iterator p,Args &&...args)
```

AST · строки 1501–1510

```
1503 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1504 Объявляет — difference_type pos_n = p - cbegin();
1505 Операция — typedef emplace_functor<Args...> EmplaceFunctor;
1506 Операция — typedef emplace_iterator<value_type, EmplaceFunctor> EmplaceIterator;
1507 Объявляет — EmplaceFunctor &&ef = EmplaceFunctor(boost::forward<Args>(args)...);
1508 Вызывает this->insert(p, EmplaceIterator(ef), EmplaceIterator())
1509 Возвращает iterator(this->begin() + pos_n)
```

<a id="sym-1632722"></a>

## boost::container::stable_vector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1538 · prototype

```
boost::container::stable_vector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_STABLE_VECTOR_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1632723"></a>

## boost::container::stable_vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1558 · prototype

```
void boost::container::stable_vector::push_back(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the end of the stable_vector
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1632724"></a>

## boost::container::stable_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1574 · prototype

```
iterator boost::container::stable_vector::insert(const_iterator p,const T & x)
```

Комментарий исходника

```
! <b>Requires</b>: p must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a copy of x before p.
!
! <b>Returns</b>: An iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws or x's copy constructor throws.
!
! <b>Complexity</b>: If p is end(), amortized constant time
!   Linear time otherwise.
```

<a id="sym-1632725"></a>

## boost::container::stable_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1586 · prototype

```
iterator boost::container::stable_vector::insert(const_iterator p,T && x)
```

Комментарий исходника

```
! <b>Requires</b>: p must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a new element before p with x's resources.
!
! <b>Returns</b>: an iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: If p is end(), amortized constant time
!   Linear time otherwise.
```

<a id="sym-1632726"></a>

## boost::container::stable_vector::BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1588 · function

```
boost::container::stable_vector::BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG(insert,T,iterator,priv_insert,const_iterator,const_iterator)
```

Границы Ctags · строки 1588–1606

```
1602 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1603 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1604 Операция — typedef constant_iterator<value_type> cvalue_iterator;
1605 Возвращает this->insert(p, cvalue_iterator(t, n), cvalue_iterator())
```

<a id="sym-1632727"></a>

## boost::container::stable_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1617 · function

```
iterator boost::container::stable_vector::insert(const_iterator p,std::initializer_list<value_type> il)
```

AST · строки 1617–1622

```
1620 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1621 Возвращает insert(p, il.begin(), il.end())
```

<a id="sym-1632728"></a>

## boost::container::stable_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1636 · function

```
iterator boost::container::stable_vector::insert(const_iterator p,InputIterator first,InputIterator last,typename dtl::disable_if_or<void,dtl::is_convertible<InputIterator,size_type>,dtl::is_not_input_iterator<InputIterator>>::type * =0)
```

Границы Ctags · строки 1636–1655

```
1648 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1649 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1650 Объявляет — const difference_type pos_n = p - this->cbegin();
1651 Цикл — for(; first != last; ++first)
1652   Вызывает this->emplace(p, *first)
1654 Возвращает this->begin() + difference_type(pos_n)
```

<a id="sym-1632729"></a>

## boost::container::stable_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1664 · function

```
dtl::disable_if_or<iterator,dtl::is_convertible<FwdIt,size_type>,dtl::is_input_iterator<FwdIt>>::type boost::container::stable_vector::insert(const_iterator p,FwdIt first,FwdIt last)
```

AST · строки 1664–1696

```
1666 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1667 Объявляет — const size_type num_new = boost::container::iterator_udistance(first, last);
1668 Объявляет — const size_type idx = static_cast<size_type>(p - this->cbegin());
1669 Если (num_new)
1674   Объявляет — index_iterator it_past_newly_constructed(this->priv_insert_forward_non_templated(idx, num_new));
1675   Объявляет — const index_iterator it_past_new(it_past_newly_constructed + difference_type(num_new));
1678   Объявляет — insert_rollback rollback(*this, it_past_newly_constructed, it_past_new);
1679   Цикл с условием — while(first != last)
1680     Объявляет — const node_ptr n = this->priv_get_from_pool();
1681     Вызывает BOOST_ASSERT(!!n)
1683     Записывает в *it_past_newly_constructed значение n
1685     Вызывает this->priv_build_node_from_it(n, it_past_newly_constructed, first)
1686     Операция — ++first
1687     Операция — ++it_past_newly_constructed
1693   Вызывает index_traits_type::fix_up_pointers_from(this->index, it_past_newly_constructed)
1695 Возвращает this->begin() + static_cast<difference_type>(idx)
```

<a id="sym-1632730"></a>

## boost::container::stable_vector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1704 · function

```
void boost::container::stable_vector::pop_back()
```

Границы Ctags · строки 1704–1708

```
1706 Вызывает BOOST_ASSERT(!this->empty())
1707 Вызывает this->erase(--this->cend())
```

<a id="sym-1632731"></a>

## boost::container::stable_vector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1716 · function

```
iterator boost::container::stable_vector::erase(const_iterator p)
```

Границы Ctags · строки 1716–1726

```
1718 Вызывает BOOST_ASSERT(this->priv_in_range(p))
1719 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1720 Объявляет — const difference_type d = p - this->cbegin();
1721 Объявляет — index_iterator it = this->index.begin() + d;
1722 Вызывает this->priv_delete_node(p.node_pointer())
1723 Записывает в it значение this->index.erase(it)
1724 Вызывает index_traits_type::fix_up_pointers_from(this->index, it)
1725 Возвращает iterator(node_ptr_traits::static_cast_from(*it))
```

<a id="sym-1632732"></a>

## boost::container::stable_vector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1734 · function

```
iterator boost::container::stable_vector::erase(const_iterator first,const_iterator last)
```

AST · строки 1734–1761

```
1736 Вызывает BOOST_ASSERT(first == last || (first < last && this->priv_in_range(first) && this->priv_in_range_or_end(last)))
1738 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1739 Объявляет — const const_iterator cbeg(this->cbegin());
1740 Объявляет — const size_type d1 = static_cast<size_type>(first - cbeg), d2 = static_cast<size_type>(last - cbeg);
1742 Объявляет — size_type d_dif = d2 - d1;
1743 Если (d_dif)
1744   Объявляет — multiallocation_chain holder;
1745   Объявляет — const index_iterator it1(this->index.begin() + difference_type(d1));
1746   Объявляет — const index_iterator it2(it1 + difference_type(d_dif));
1747   Объявляет — index_iterator it(it1);
1748   Цикл с условием — while(d_dif)
1749     Операция — --d_dif
1750     Объявляет — node_base_ptr &nb = *it;
1751     Операция — ++it
1752     Объявляет — node_type &n = *node_ptr_traits::static_cast_from(nb);
1753     Вызывает this->priv_destroy_node(n)
1754     Вызывает holder.push_back(node_ptr_traits::pointer_to(n))
1756   Вызывает this->priv_put_in_pool(holder)
1757   Объявляет — const index_iterator e = this->index.erase(it1, it2);
1758   Вызывает index_traits_type::fix_up_pointers_from(this->index, e)
1760 Возвращает iterator(last.node_pointer())
```

<a id="sym-1632733"></a>

## boost::container::stable_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1768 · function

```
void boost::container::stable_vector::swap(stable_vector & x)
```

Границы Ctags · строки 1768–1781

```
1772 Вызывает BOOST_ASSERT(allocator_traits_type::propagate_on_container_swap::value || allocator_traits_type::is_always_equal::value || this->get_stored_allocator() == x.get_stored_allocator())
1775 Операция — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT
1776 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_swap::value> flag;
1777 Вызывает dtl::swap_alloc(this->priv_node_alloc(), x.priv_node_alloc(), flag)
1779 Вызывает this->index.swap(x.index)
1780 Вызывает this->priv_swap_members(x)
```

<a id="sym-1632734"></a>

## boost::container::stable_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1788 · function

```
void boost::container::stable_vector::clear()
```

Границы Ctags · строки 1788–1789

```
1789 Вызывает this->erase(this->cbegin(),this->cend())
```

<a id="sym-1632735"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1795 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const stable_vector & x,const stable_vector & y)
```

AST · строки 1795–1796

```
1796 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1632736"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1802 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const stable_vector & x,const stable_vector & y)
```

AST · строки 1802–1803

```
1803 Возвращает !(x == y)
```

<a id="sym-1632737"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1809 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const stable_vector & x,const stable_vector & y)
```

AST · строки 1809–1810

```
1810 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1632738"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1816 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const stable_vector & x,const stable_vector & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1816–1817

```
1817 Возвращает y < x
```

<a id="sym-1632739"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1823 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const stable_vector & x,const stable_vector & y)
```

AST · строки 1823–1824

```
1824 Возвращает !(y < x)
```

<a id="sym-1632740"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1830 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const stable_vector & x,const stable_vector & y)
```

AST · строки 1830–1831

```
1831 Возвращает !(x < y)
```

<a id="sym-1632741"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1836 · function

```
void boost::container::swap(stable_vector & x,stable_vector & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1836–1838

```
1838 Вызывает x.swap(y)
```

<a id="sym-1632742"></a>

## boost::container::stable_vector::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1843 · function

```
void boost::container::stable_vector::priv_move_assign(BOOST_RV_REF (stable_vector)x,dtl::bool_<true>)
```

AST с фрагментами · строки 1843–1858

```
1847 Объявляет — BOOST_CONTAINER_STABLE_VECTOR_CHECK_INVARIANT //Destroy objects but retain memory in case x reuses it in the future this->clear();
1851 Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_move_assignment::value> flag;
1853 Вызывает dtl::move_alloc(this->priv_node_alloc(), x.priv_node_alloc(), flag)
1856 Записывает в this->index значение boost::move(x.index)
1857 Вызывает this->priv_swap_members(x)
```

<a id="sym-1632743"></a>

## boost::container::stable_vector::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1860 · function

```
void boost::container::stable_vector::priv_move_assign(BOOST_RV_REF (stable_vector)x,dtl::bool_<false>)
```

AST · строки 1860–1870

```
1864 Если (this->priv_node_alloc() == x.priv_node_alloc())
1865   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
1867 Иначе
1868   Вызывает this->assign(boost::make_move_iterator(x.begin()), boost::make_move_iterator(x.end()))
```

<a id="sym-1632744"></a>

## boost::container::stable_vector::priv_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1872 · function

```
bool boost::container::stable_vector::priv_in_range(const_iterator pos) const
```

AST · строки 1872–1875

```
1874 Возвращает (this->begin() <= pos) && (pos < this->end())
```

<a id="sym-1632745"></a>

## boost::container::stable_vector::priv_in_range_or_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1877 · function

```
bool boost::container::stable_vector::priv_in_range_or_end(const_iterator pos) const
```

AST · строки 1877–1880

```
1879 Возвращает (this->begin() <= pos) && (pos <= this->end())
```

<a id="sym-1632746"></a>

## boost::container::stable_vector::priv_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1882 · function

```
size_type boost::container::stable_vector::priv_index_of(node_ptr p) const
```

AST · строки 1882–1888

```
1885 Вызывает BOOST_ASSERT(this->index.empty() || (this->index.data() <= p->up))
1886 Вызывает BOOST_ASSERT(this->index.empty() || p->up <= (this->index.data() + this->index.size()))
1887 Возвращает this->index.empty() ? 0u : size_type(p->up - this->index.data())
```

<a id="sym-1632747"></a>

## boost::container::stable_vector::insert_rollback::insert_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1894 · function

```
boost::container::stable_vector::insert_rollback::insert_rollback(stable_vector & sv,index_iterator & it_past_constructed,const index_iterator & it_past_new)
```

AST · строки 1894–1896

```
1895 Инициализирует — : m_sv(sv), m_it_past_constructed(it_past_constructed), m_it_past_new(it_past_new)
1896 Пустое тело функции.
```

<a id="sym-1632748"></a>

## boost::container::stable_vector::insert_rollback::~insert_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1898 · function

```
boost::container::stable_vector::insert_rollback::~insert_rollback()
```

AST · строки 1898–1905

```
1900 Если (m_it_past_constructed != m_it_past_new)
1901   Вызывает m_sv.priv_put_in_pool(node_ptr_traits::static_cast_from(*m_it_past_constructed))
1902   Объявляет — index_iterator e = m_sv.index.erase(m_it_past_constructed, m_it_past_new);
1903   Вызывает index_traits_type::fix_up_pointers_from(m_sv.index, e)
```

<a id="sym-1632749"></a>

## boost::container::stable_vector::push_back_rollback::push_back_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1916 · function

```
boost::container::stable_vector::push_back_rollback::push_back_rollback(stable_vector & sv,const node_ptr & p)
```

AST · строки 1916–1918

```
1917 Инициализирует — : m_sv(sv), m_p(p)
1918 Пустое тело функции.
```

<a id="sym-1632750"></a>

## boost::container::stable_vector::push_back_rollback::~push_back_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1920 · function

```
boost::container::stable_vector::push_back_rollback::~push_back_rollback()
```

AST · строки 1920–1925

```
1922 Если (m_p)
1923   Вызывает m_sv.priv_put_in_pool(m_p)
```

<a id="sym-1632751"></a>

## boost::container::stable_vector::push_back_rollback::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1927 · function

```
void boost::container::stable_vector::push_back_rollback::release()
```

AST · строки 1927–1928

```
1928 Записывает в m_p значение node_ptr()
```

<a id="sym-1632752"></a>

## boost::container::stable_vector::priv_insert_forward_non_templated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1935 · function

```
index_iterator boost::container::stable_vector::priv_insert_forward_non_templated(size_type idx,size_type num_new)
```

AST · строки 1935–1955

```
1937 Вызывает index_traits_type::initialize_end_node(this->index, this->internal_data.end_node, num_new)
1940 Если (this->internal_data.pool_size < num_new)
1941   Вызывает this->priv_increase_pool(num_new - this->internal_data.pool_size)
1945 Объявляет — const node_base_ptr_ptr old_buffer = this->index.data();
1946 Вызывает this->index.insert(this->index.begin() + (difference_type)idx, num_new, node_ptr())
1947 Объявляет — bool new_buffer = this->index.data() != old_buffer;
1950 Объявляет — const index_iterator index_beg = this->index.begin();
1951 Если (new_buffer)
1952   Вызывает index_traits_type::fix_up_pointers(index_beg, index_beg + (difference_type)idx)
1954 Возвращает index_beg + (difference_type)idx
```

<a id="sym-1632753"></a>

## boost::container::stable_vector::priv_capacity_bigger_than_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1957 · function

```
bool boost::container::stable_vector::priv_capacity_bigger_than_size() const
```

AST · строки 1957–1961

```
1959 Возвращает this->index.capacity() > this->index.size() && this->internal_data.pool_size > 0
```

<a id="sym-1632754"></a>

## boost::container::stable_vector::priv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1964 · function

```
void boost::container::stable_vector::priv_push_back(BOOST_MOVE_CATCH_FWD (U)x)
```

AST · строки 1964–1983

```
1966 Если (BOOST_LIKELY(this->priv_capacity_bigger_than_size()))
1968   Объявляет — const node_ptr p = this->priv_get_from_pool();
1969   Вызывает BOOST_ASSERT(!!p)
1971   Объявляет — push_back_rollback rollback(*this, p);
1973   Вызывает this->priv_build_node_from_convertible(p, ::boost::forward<U>(x))
1974   Вызывает rollback.release()
1977   Объявляет — index_iterator new_index = this->index.insert(this->index.end() - ExtraPointers, p);
1978   Вызывает index_traits_type::fix_up_pointers_from(this->index, new_index)
1980 Иначе
1981   Вызывает this->insert(this->cend(), ::boost::forward<U>(x))
```

<a id="sym-1632755"></a>

## boost::container::stable_vector::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1985 · function

```
iterator boost::container::stable_vector::priv_insert(const_iterator p,const value_type & t)
```

AST · строки 1985–1990

```
1987 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1988 Операция — typedef constant_iterator<value_type> cvalue_iterator;
1989 Возвращает this->insert(p, cvalue_iterator(t, 1), cvalue_iterator())
```

<a id="sym-1632756"></a>

## boost::container::stable_vector::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 1992 · function

```
iterator boost::container::stable_vector::priv_insert(const_iterator p,BOOST_RV_REF (T)x)
```

AST · строки 1992–1999

```
1994 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
1995 Операция — typedef repeat_iterator<T> repeat_it;
1996 Операция — typedef boost::move_iterator<repeat_it> repeat_move_it;
1998 Возвращает this->insert(p, repeat_move_it(repeat_it(x, 1)), repeat_move_it(repeat_it()))
```

<a id="sym-1632757"></a>

## boost::container::stable_vector::priv_clear_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2001 · function

```
void boost::container::stable_vector::priv_clear_pool()
```

AST · строки 2001–2016

```
2003 Если (!this->index.empty() && this->index.back())
2004   Объявляет — node_base_ptr &pool_first_ref = *(this->index.end() - 2);
2005   Объявляет — node_base_ptr &pool_last_ref = this->index.back();
2007   Объявляет — multiallocation_chain holder;
2008   Вызывает holder.incorporate_after( holder.before_begin() , node_ptr_traits::static_cast_from(pool_first_ref) , node_ptr_traits::static_cast_from(pool_last_ref) , internal_data.pool_size)
2012   Вызывает this->deallocate_individual(holder)
2013   Записывает в pool_first_ref значение pool_last_ref = 0
2014   Записывает в this->internal_data.pool_size значение 0
```

<a id="sym-1632758"></a>

## boost::container::stable_vector::priv_increase_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2018 · function

```
void boost::container::stable_vector::priv_increase_pool(size_type n)
```

AST · строки 2018–2034

```
2020 Объявляет — node_base_ptr &pool_first_ref = *(this->index.end() - 2);
2021 Объявляет — node_base_ptr &pool_last_ref = this->index.back();
2022 Объявляет — multiallocation_chain holder;
2023 Вызывает holder.incorporate_after( holder.before_begin() , node_ptr_traits::static_cast_from(pool_first_ref) , node_ptr_traits::static_cast_from(pool_last_ref) , internal_data.pool_size)
2027 Объявляет — multiallocation_chain m;
2028 Вызывает this->allocate_individual(n, m)
2029 Вызывает holder.splice_after(holder.before_begin(), m, m.before_begin(), m.last(), n)
2030 Обновляет this->internal_data.pool_size операцией += с n
2031 Объявляет — typename multiallocation_chain::pointer_pair data(holder.extract_data());
2032 Записывает в pool_first_ref значение data.first
2033 Записывает в pool_last_ref значение data.second
```

<a id="sym-1632759"></a>

## boost::container::stable_vector::priv_put_in_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2036 · function

```
void boost::container::stable_vector::priv_put_in_pool(const node_ptr & p)
```

AST · строки 2036–2050

```
2038 Объявляет — node_base_ptr &pool_first_ref = *(this->index.end()-2);
2039 Объявляет — node_base_ptr &pool_last_ref = this->index.back();
2040 Объявляет — multiallocation_chain holder;
2041 Вызывает holder.incorporate_after( holder.before_begin() , node_ptr_traits::static_cast_from(pool_first_ref) , node_ptr_traits::static_cast_from(pool_last_ref) , internal_data.pool_size)
2045 Вызывает holder.push_front(p)
2046 Операция — ++this->internal_data.pool_size
2047 Объявляет — typename multiallocation_chain::pointer_pair ret(holder.extract_data());
2048 Записывает в pool_first_ref значение ret.first
2049 Записывает в pool_last_ref значение ret.second
```

<a id="sym-1632760"></a>

## boost::container::stable_vector::priv_put_in_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2052 · function

```
void boost::container::stable_vector::priv_put_in_pool(multiallocation_chain & ch)
```

AST · строки 2052–2064

```
2054 Объявляет — node_base_ptr &pool_first_ref = *(this->index.end()-(ExtraPointers-1));
2055 Объявляет — node_base_ptr &pool_last_ref = this->index.back();
2056 Вызывает ch.incorporate_after( ch.before_begin() , node_ptr_traits::static_cast_from(pool_first_ref) , node_ptr_traits::static_cast_from(pool_last_ref) , internal_data.pool_size)
2060 Записывает в this->internal_data.pool_size значение ch.size()
2061 Объявляет — const typename multiallocation_chain::pointer_pair ret(ch.extract_data());
2062 Записывает в pool_first_ref значение ret.first
2063 Записывает в pool_last_ref значение ret.second
```

<a id="sym-1632761"></a>

## boost::container::stable_vector::priv_get_from_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2066 · function

```
node_ptr boost::container::stable_vector::priv_get_from_pool()
```

AST · строки 2066–2088

```
2069 Вызывает BOOST_ASSERT(!this->index.empty())
2070 Объявляет — node_base_ptr &pool_first_ref = *(this->index.end() - (ExtraPointers-1));
2071 Объявляет — node_base_ptr &pool_last_ref = this->index.back();
2072 Объявляет — multiallocation_chain holder;
2073 Вызывает holder.incorporate_after( holder.before_begin() , node_ptr_traits::static_cast_from(pool_first_ref) , node_ptr_traits::static_cast_from(pool_last_ref) , internal_data.pool_size)
2077 Объявляет — node_ptr ret = holder.pop_front();
2078 Операция — --this->internal_data.pool_size
2079 Если (!internal_data.pool_size)
2080   Записывает в pool_first_ref значение pool_last_ref = node_ptr()
2082 Иначе
2083   Объявляет — const typename multiallocation_chain::pointer_pair data(holder.extract_data());
2084   Записывает в pool_first_ref значение data.first
2085   Записывает в pool_last_ref значение data.second
2087 Возвращает ret
```

<a id="sym-1632762"></a>

## boost::container::stable_vector::priv_get_end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2090 · function

```
node_base_ptr boost::container::stable_vector::priv_get_end_node() const
```

AST · строки 2090–2091

```
2091 Возвращает node_base_ptr_traits::pointer_to(const_cast<node_base_type&>(this->internal_data.end_node))
```

<a id="sym-1632763"></a>

## boost::container::stable_vector::priv_destroy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2093 · function

```
void boost::container::stable_vector::priv_destroy_node(const node_type & n)
```

AST · строки 2093–2097

```
2095 Вызывает allocator_traits<node_allocator_type>:: destroy(this->priv_node_alloc(), &n)
```

<a id="sym-1632764"></a>

## boost::container::stable_vector::priv_delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2099 · function

```
void boost::container::stable_vector::priv_delete_node(const node_ptr & n)
```

AST · строки 2099–2103

```
2101 Вызывает this->priv_destroy_node(*n)
2102 Вызывает this->priv_put_in_pool(n)
```

<a id="sym-1632765"></a>

## boost::container::stable_vector::priv_build_node_from_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2106 · function

```
void boost::container::stable_vector::priv_build_node_from_it(const node_ptr & p,const index_iterator & up_index,const Iterator & it)
```

AST с фрагментами · строки 2106–2123

```
2108 Объявляет — node_type *praw = ::new(boost::movelib::iterator_to_raw_pointer(p), boost_container_new_t()) node_type(index_traits_type::ptr_to_node_base_ptr(*up_index));
2110 Операция — BOOST_CONTAINER_TRY{ //This can throw boost::container::construct_in_place ( this->priv_node_alloc() , praw->get_data_ptr() , it)
```

<a id="sym-1632766"></a>

## boost::container::stable_vector::priv_build_node_from_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2126 · function

```
void boost::container::stable_vector::priv_build_node_from_convertible(const node_ptr & p,BOOST_FWD_REF (ValueConvertible)value_convertible)
```

AST с фрагментами · строки 2126–2142

```
2128 Объявляет — node_type *praw = ::new(boost::movelib::iterator_to_raw_pointer(p), boost_container_new_t()) node_type;
2129 Операция — BOOST_CONTAINER_TRY{ //This can throw boost::container::allocator_traits<node_allocator_type>::construct ( this->priv_node_alloc() , p->get_data_ptr() , ::boost::forward<ValueConvertible>(value_convertible))
```

<a id="sym-1632767"></a>

## boost::container::stable_vector::priv_swap_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2144 · function

```
void boost::container::stable_vector::priv_swap_members(stable_vector & x)
```

AST · строки 2144–2149

```
2146 Вызывает boost::adl_move_swap(this->internal_data.pool_size, x.internal_data.pool_size)
2147 Вызывает index_traits_type::readjust_end_node(this->index, this->internal_data.end_node)
2148 Вызывает index_traits_type::readjust_end_node(x.index, x.internal_data.end_node)
```

<a id="sym-1632768"></a>

## boost::container::stable_vector::priv_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2152 · function

```
bool boost::container::stable_vector::priv_invariant() const
```

AST · строки 2152–2192

```
2154 Объявляет — index_type & index_ref = const_cast<index_type&>(this->index);
2156 Объявляет — const size_type index_size = this->index.size();
2157 Если (!index_size)
2158   Возвращает !this->capacity() && !this->size()
2160 Если (index_size < ExtraPointers)
2161   Возвращает false
2163 Объявляет — const size_type bucket_extra_capacity = this->index.capacity()- index_size;
2164 Объявляет — const size_type node_extra_capacity = this->internal_data.pool_size;
2165 Если (bucket_extra_capacity < node_extra_capacity)
2166   Возвращает false
2169 Если (this->priv_get_end_node() != *(index.end() - ExtraPointers))
2170   Возвращает false
2173 Если (!index_traits_type::invariants(index_ref))
2174   Возвращает false
2177 Объявляет — size_type n = this->capacity() - this->size();
2178 Объявляет — node_base_ptr &pool_first_ref = *(index_ref.end() - (ExtraPointers-1));
2179 Объявляет — node_base_ptr &pool_last_ref = index_ref.back();
2180 Объявляет — multiallocation_chain holder;
2181 Вызывает holder.incorporate_after( holder.before_begin() , node_ptr_traits::static_cast_from(pool_first_ref) , node_ptr_traits::static_cast_from(pool_last_ref) , internal_data.pool_size)
2185 Объявляет — typename multiallocation_chain::iterator b(holder.begin()), e(holder.end());
2186 Объявляет — size_type num_pool = 0;
2187 Цикл с условием — while(b != e)
2188   Операция — ++num_pool
2189   Операция — ++b
2191 Возвращает n >= num_pool && num_pool == internal_data.pool_size
```

<a id="sym-1632769"></a>

## boost::container::stable_vector::invariant_checker::invariant_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2196 · prototype

```
boost::container::stable_vector::invariant_checker::invariant_checker(const invariant_checker &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632770"></a>

## boost::container::stable_vector::invariant_checker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2197 · prototype

```
invariant_checker & boost::container::stable_vector::invariant_checker::operator =(const invariant_checker &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632771"></a>

## boost::container::stable_vector::invariant_checker::invariant_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2201 · function

```
boost::container::stable_vector::invariant_checker::invariant_checker(const stable_vector & v)
```

AST · строки 2201–2201

```
2201 Инициализирует — :p(&v)
2201 Пустое тело функции.
```

<a id="sym-1632772"></a>

## boost::container::stable_vector::invariant_checker::~invariant_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2202 · function

```
boost::container::stable_vector::invariant_checker::~invariant_checker()
```

AST · строки 2202–2202

```
2202 Вызывает BOOST_ASSERT(p->priv_invariant())
```

<a id="sym-1632773"></a>

## boost::container::stable_vector::invariant_checker::touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2203 · function

```
void boost::container::stable_vector::invariant_checker::touch()
```

AST · строки 2203–2203

```
2203 Пустое тело функции.
```

<a id="sym-1632774"></a>

## boost::container::stable_vector::ebo_holder::ebo_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2215 · function

```
boost::container::stable_vector::ebo_holder::ebo_holder(BOOST_FWD_REF (AllocatorRLValue)a)
```

AST · строки 2215–2219

```
2216 Инициализирует — : node_allocator_type(boost::forward<AllocatorRLValue>(a)) , pool_size(0) , end_node()
2219 Пустое тело функции.
```

<a id="sym-1632775"></a>

## boost::container::stable_vector::ebo_holder::ebo_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2221 · function

```
boost::container::stable_vector::ebo_holder::ebo_holder()
```

AST · строки 2221–2225

```
2222 Инициализирует — : node_allocator_type() , pool_size(0) , end_node()
2225 Пустое тело функции.
```

<a id="sym-1632776"></a>

## boost::container::stable_vector::priv_node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2231 · function

```
node_allocator_type & boost::container::stable_vector::priv_node_alloc()
```

Границы Ctags · строки 2231–2231

```
2231 Возвращает internal_data
```

<a id="sym-1632777"></a>

## boost::container::stable_vector::priv_node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2232 · function

```
const node_allocator_type & boost::container::stable_vector::priv_node_alloc() const
```

Границы Ctags · строки 2232–2232

```
2232 Возвращает internal_data
```

<a id="sym-1632778"></a>

## boost::container::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2241 · prototype

```
boost::container::stable_vector(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632779"></a>

## boost::container::stable_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/stable_vector.hpp, строка 2245 · prototype

```
boost::container::stable_vector(InputIterator,InputIterator,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632780"></a>

## boost::container::dtl::static_storage_allocator::on_capacity_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 44 · function

```
BOOST_NORETURN void boost::container::dtl::static_storage_allocator::on_capacity_overflow(true_type)
```

AST · строки 44–47

```
46 Вызывает (throw_bad_alloc)()
```

<a id="sym-1632781"></a>

## boost::container::dtl::static_storage_allocator::on_capacity_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 49 · function

```
void boost::container::dtl::static_storage_allocator::on_capacity_overflow(false_type)
```

Передаёт управление BOOST_ASSERT_MSG с аргументами false, "ERROR: static vector capacity overflow". Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает BOOST_ASSERT_MSG(false, "ERROR: static vector capacity overflow")
```

<a id="sym-1632782"></a>

## boost::container::dtl::static_storage_allocator::static_storage_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 57 · function

```
boost::container::dtl::static_storage_allocator::static_storage_allocator()
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-1632783"></a>

## boost::container::dtl::static_storage_allocator::static_storage_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 60 · function

```
boost::container::dtl::static_storage_allocator::static_storage_allocator(const static_storage_allocator &)
```

AST · строки 60–61

```
61 Пустое тело функции.
```

<a id="sym-1632784"></a>

## boost::container::dtl::static_storage_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 63 · function

```
static_storage_allocator & boost::container::dtl::static_storage_allocator::operator =(const static_storage_allocator &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 63–64

```
64 Возвращает *this
```

<a id="sym-1632785"></a>

## boost::container::dtl::static_storage_allocator::internal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 66 · function

```
T * boost::container::dtl::static_storage_allocator::internal_storage() const
```

Границы Ctags · строки 66–67

```
67 Возвращает move_detail::launder_cast<T*>(&storage)
```

<a id="sym-1632786"></a>

## boost::container::dtl::static_storage_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 71 · function

```
std::size_t boost::container::dtl::static_storage_allocator::max_size() const
```

AST · строки 71–72

```
72 Возвращает N
```

<a id="sym-1632787"></a>

## boost::container::dtl::static_storage_allocator::on_capacity_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 74 · function

```
void boost::container::dtl::static_storage_allocator::on_capacity_overflow()
```

AST · строки 74–77

```
76 Вызывает (on_capacity_overflow)(throw_on_overflow_t())
```

<a id="sym-1632788"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 81 · function

```
bool boost::container::dtl::operator ==(const static_storage_allocator &,const static_storage_allocator &)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 81–82

```
82 Возвращает false
```

<a id="sym-1632789"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 84 · function

```
bool boost::container::dtl::operator !=(const static_storage_allocator &,const static_storage_allocator &)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 84–85

```
85 Возвращает true
```

<a id="sym-1632790"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 218 · function

```
boost::container::static_vector::static_vector()
```

AST · строки 218–220

```
219 Инициализирует — : base_t()
220 Пустое тело функции.
```

<a id="sym-1632791"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 234 · function

```
boost::container::static_vector::static_vector(size_type count)
```

AST · строки 234–236

```
235 Инициализирует — : base_t(count)
236 Пустое тело функции.
```

<a id="sym-1632792"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 253 · function

```
boost::container::static_vector::static_vector(size_type count,default_init_t)
```

AST · строки 253–255

```
254 Инициализирует — : base_t(count, default_init_t())
255 Пустое тело функции.
```

<a id="sym-1632793"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 270 · function

```
boost::container::static_vector::static_vector(size_type count,value_type const & value)
```

AST · строки 270–272

```
271 Инициализирует — : base_t(count, value)
272 Пустое тело функции.
```

<a id="sym-1632794"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 290 · function

```
boost::container::static_vector::static_vector(Iterator first,Iterator last)
```

AST · строки 290–292

```
291 Инициализирует — : base_t(first, last)
292 Пустое тело функции.
```

<a id="sym-1632795"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 308 · function

```
boost::container::static_vector::static_vector(std::initializer_list<value_type> il)
```

AST · строки 308–310

```
309 Инициализирует — : base_t(il)
310 Пустое тело функции.
```

<a id="sym-1632796"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 322 · function

```
boost::container::static_vector::static_vector(static_vector const & other)
```

AST · строки 322–324

```
323 Инициализирует — : base_t(other)
324 Пустое тело функции.
```

<a id="sym-1632797"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 326 · function

```
boost::container::static_vector::static_vector(static_vector const & other,const allocator_type &)
```

AST · строки 326–328

```
327 Инициализирует — : base_t(other)
328 Пустое тело функции.
```

<a id="sym-1632798"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 330 · function

```
boost::container::static_vector::static_vector(BOOST_RV_REF (static_vector)other,const allocator_type &)
```

Границы Ctags · строки 330–333

```
333 Пустое тело функции.
```

<a id="sym-1632799"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 335 · function

```
boost::container::static_vector::static_vector(const allocator_type &)
```

AST · строки 335–337

```
336 Инициализирует — : base_t()
337 Пустое тело функции.
```

<a id="sym-1632800"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 352 · function

```
boost::container::static_vector::static_vector(static_vector<T,C,O> const & other)
```

AST · строки 352–354

```
353 Инициализирует — : base_t(other)
354 Пустое тело функции.
```

<a id="sym-1632801"></a>

## boost::container::static_vector::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 367 · function

```
boost::container::static_vector::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<value_type>::value)
```

AST · строки 367–369

```
368 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, other))
369 Пустое тело функции.
```

<a id="sym-1632802"></a>

## boost::container::static_vector::static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 385 · function

```
boost::container::static_vector::static_vector(BOOST_RV_REF_BEG static_vector<T,C,O> BOOST_RV_REF_END other)
```

AST · строки 385–387

```
386 Инициализирует — : base_t(BOOST_MOVE_BASE(typename static_vector<T BOOST_MOVE_I C>::base_t, other))
387 Пустое тело функции.
```

<a id="sym-1632803"></a>

## boost::container::static_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 398 · function

```
static_vector & boost::container::static_vector::operator =(BOOST_COPY_ASSIGN_REF (static_vector)other)
```

Границы Ctags · строки 398–401

```
400 Возвращает static_cast<static_vector&>(base_t::operator=(static_cast<base_t const&>(other)))
```

<a id="sym-1632804"></a>

## boost::container::static_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 414 · function

```
static_vector & boost::container::static_vector::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 414–415

```
415 Возвращает static_cast<static_vector&>(base_t::operator=(il))
```

<a id="sym-1632805"></a>

## boost::container::static_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 431 · function

```
static_vector & boost::container::static_vector::operator =(static_vector<T,C,O> const & other)
```

Границы Ctags · строки 431–435

```
433 Возвращает static_cast<static_vector&>(base_t::operator= (static_cast<typename static_vector<T, C, O>::base_t const&>(other)))
```

<a id="sym-1632806"></a>

## boost::container::static_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 447 · function

```
static_vector & boost::container::static_vector::operator =(BOOST_RV_REF (static_vector)other)
```

Границы Ctags · строки 447–451

```
450 Возвращает static_cast<static_vector&>(base_t::operator=(BOOST_MOVE_BASE(base_t, other)))
```

<a id="sym-1632807"></a>

## boost::container::static_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 467 · function

```
static_vector & boost::container::static_vector::operator =(BOOST_RV_REF_BEG static_vector<T,C,O> BOOST_RV_REF_END other)
```

Границы Ctags с фрагментами · строки 467–471

```
469 Возвращает static_cast<static_vector&>(base_t::operator= (BOOST_MOVE_BASE(typename static_vector<T BOOST_MOVE_I C>::base_t, other)))
```

<a id="sym-1632808"></a>

## boost::container::static_vector::~static_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 482 · prototype

```
boost::container::static_vector::~static_vector()
```

Комментарий исходника

```
! @brief Destructor. Destroys Values stored in this container.
!
! @par Throws
!   Nothing
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632809"></a>

## boost::container::static_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 494 · prototype

```
void boost::container::static_vector::swap(static_vector & other)
```

Комментарий исходника

```
! @brief Swaps contents of the other static_vector and this one.
!
! @param other    The static_vector which content will be swapped with this one's content.
!
! @par Throws
!   @li If \c has_nothrow_move<T>::value is \c true and T's move constructor or move assignment throws,
!   @li If \c has_nothrow_move<T>::value is \c false and T's copy constructor or copy assignment throws,
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632810"></a>

## boost::container::static_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 510 · prototype

```
void boost::container::static_vector::swap(static_vector<T,C,O> & other)
```

Комментарий исходника

```
! @pre <tt>other.size() <= capacity() && size() <= other.capacity()</tt>
!
! @brief Swaps contents of the other static_vector and this one.
!
! @param other    The static_vector which content will be swapped with this one's content.
!
! @par Throws
!   @li If \c has_nothrow_move<T>::value is \c true and T's move constructor or move assignment throws,
!   @li If \c has_nothrow_move<T>::value is \c false and T's copy constructor or copy assignment throws,
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632811"></a>

## boost::container::static_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 525 · prototype

```
void boost::container::static_vector::resize(size_type count)
```

Комментарий исходника

```
! @pre <tt>count <= capacity()</tt>
!
! @brief Inserts or erases elements at the end such that
!   the size becomes count. New elements are value initialized.
!
! @param count    The number of elements which will be stored in the container.
!
! @par Throws
!   @li If T's value initialization throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632812"></a>

## boost::container::static_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 543 · prototype

```
void boost::container::static_vector::resize(size_type count,default_init_t)
```

Комментарий исходника

```
! @pre <tt>count <= capacity()</tt>
!
! @brief Inserts or erases elements at the end such that
!   the size becomes count. New elements are default initialized.
!
! @param count    The number of elements which will be stored in the container.
!
! @par Throws
!   @li If T's default initialization throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
!
! @par Note
!   Non-standard extension
```

<a id="sym-1632813"></a>

## boost::container::static_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 559 · prototype

```
void boost::container::static_vector::resize(size_type count,value_type const & value)
```

Комментарий исходника

```
! @pre <tt>count <= capacity()</tt>
!
! @brief Inserts or erases elements at the end such that
!   the size becomes count. New elements are copy constructed from value.
!
! @param count    The number of elements which will be stored in the container.
! @param value    The value used to copy construct the new element.
!
! @par Throws
!   @li If T's copy constructor throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632814"></a>

## boost::container::static_vector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 572 · prototype

```
void boost::container::static_vector::reserve(size_type count)
```

Комментарий исходника

```
! @pre <tt>count <= capacity()</tt>
!
! @brief This call has no effect because the Capacity of this container is constant.
!
! @param count    The number of elements which the container should be able to contain.
!
! @par Throws
!   If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632815"></a>

## boost::container::static_vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 586 · prototype

```
void boost::container::static_vector::push_back(value_type const & value)
```

Комментарий исходника

```
! @pre <tt>size() < capacity()</tt>
!
! @brief Adds a copy of value at the end.
!
! @param value    The value used to copy construct the new element.
!
! @par Throws
!   @li If T's copy constructor throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632816"></a>

## boost::container::static_vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 600 · prototype

```
void boost::container::static_vector::push_back(BOOST_RV_REF (value_type)value)
```

Комментарий исходника

```
! @pre <tt>size() < capacity()</tt>
!
! @brief Moves value to the end.
!
! @param value    The value to move construct the new element.
!
! @par Throws
!   @li If T's move constructor throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632817"></a>

## boost::container::static_vector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 611 · prototype

```
void boost::container::static_vector::pop_back()
```

Комментарий исходника

```
! @pre <tt>!empty()</tt>
!
! @brief Destroys last value and decreases the size.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632818"></a>

## boost::container::static_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 629 · prototype

```
iterator boost::container::static_vector::insert(const_iterator p,value_type const & value)
```

Комментарий исходника

```
! @pre
!  @li \c p must be a valid iterator of \c *this in range <tt>[begin(), end()]</tt>.
!  @li <tt>size() < capacity()</tt>
!
! @brief Inserts a copy of element at p.
!
! @param p     The position at which the new value will be inserted.
! @param value The value used to copy construct the new element.
!
! @par Throws
!   @li If T's copy constructor or copy assignment throws
!   @li If T's move constructor or move assignment throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant or linear.
```

<a id="sym-1632819"></a>

## boost::container::static_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 646 · prototype

```
iterator boost::container::static_vector::insert(const_iterator p,BOOST_RV_REF (value_type)value)
```

Комментарий исходника

```
! @pre
!  @li \c p must be a valid iterator of \c *this in range <tt>[begin(), end()]</tt>.
!  @li <tt>size() < capacity()</tt>
!
! @brief Inserts a move-constructed element at p.
!
! @param p     The position at which the new value will be inserted.
! @param value The value used to move construct the new element.
!
! @par Throws
!   @li If T's move constructor or move assignment throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant or linear.
```

<a id="sym-1632820"></a>

## boost::container::static_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 665 · prototype

```
iterator boost::container::static_vector::insert(const_iterator p,size_type count,value_type const & value)
```

Комментарий исходника

```
! @pre
!  @li \c p must be a valid iterator of \c *this in range <tt>[begin(), end()]</tt>.
!  @li <tt>size() + count <= capacity()</tt>
!
! @brief Inserts a count copies of value at p.
!
! @param p     The position at which new elements will be inserted.
! @param count The number of new elements which will be inserted.
! @param value The value used to copy construct new elements.
!
! @par Throws
!   @li If T's copy constructor or copy assignment throws.
!   @li If T's move constructor or move assignment throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632821"></a>

## boost::container::static_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 686 · prototype

```
iterator boost::container::static_vector::insert(const_iterator p,Iterator first,Iterator last)
```

Комментарий исходника

```
! @pre
!  @li \c p must be a valid iterator of \c *this in range <tt>[begin(), end()]</tt>.
!  @li <tt>distance(first, last) <= capacity()</tt>
!  @li \c Iterator must meet the \c ForwardTraversalIterator concept.
!
! @brief Inserts a copy of a range <tt>[first, last)</tt> at p.
!
! @param p     The position at which new elements will be inserted.
! @param first The iterator to the first element of a range used to construct new elements.
! @param last  The iterator to the one after the last element of a range used to construct new elements.
!
! @par Throws
!   @li If T's constructor and assignment taking a dereferenced \c Iterator.
!   @li If T's move constructor or move assignment throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632822"></a>

## boost::container::static_vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 703 · prototype

```
iterator boost::container::static_vector::insert(const_iterator p,std::initializer_list<value_type> il)
```

Комментарий исходника

```
! @pre
!  @li \c p must be a valid iterator of \c *this in range <tt>[begin(), end()]</tt>.
!  @li <tt>distance(il.begin(), il.end()) <= capacity()</tt>
!
! @brief Inserts a copy of a range <tt>[il.begin(), il.end())</tt> at p.
!
! @param p     The position at which new elements will be inserted.
! @param il    The std::initializer_list which contains elements that will be inserted.
!
! @par Throws
!   @li If T's constructor and assignment taking a dereferenced std::initializer_list iterator.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632823"></a>

## boost::container::static_vector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 716 · prototype

```
iterator boost::container::static_vector::erase(const_iterator p)
```

Комментарий исходника

```
! @pre \c p must be a valid iterator of \c *this in range <tt>[begin(), end())</tt>
!
! @brief Erases T from p.
!
! @param p    The position of the element which will be erased from the container.
!
! @par Throws
!   If T's move assignment throws.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632824"></a>

## boost::container::static_vector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 732 · prototype

```
iterator boost::container::static_vector::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! @pre
!  @li \c first and \c last must define a valid range
!  @li iterators must be in range <tt>[begin(), end()]</tt>
!
! @brief Erases Values from a range <tt>[first, last)</tt>.
!
! @param first    The position of the first element of a range which will be erased from the container.
! @param last     The position of the one after the last element of a range which will be erased from the container.
!
! @par Throws
!   If T's move assignment throws.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632825"></a>

## boost::container::static_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 748 · prototype

```
void boost::container::static_vector::assign(Iterator first,Iterator last)
```

Комментарий исходника

```
! @pre <tt>distance(first, last) <= capacity()</tt>
!
! @brief Assigns a range <tt>[first, last)</tt> of Values to this container.
!
! @param first       The iterator to the first element of a range used to construct new content of this container.
! @param last        The iterator to the one after the last element of a range used to construct new content of this container.
!
! @par Throws
!   @li If T's copy constructor or copy assignment throws,
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632826"></a>

## boost::container::static_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 762 · prototype

```
void boost::container::static_vector::assign(std::initializer_list<value_type> il)
```

Комментарий исходника

```
! @pre <tt>distance(il.begin(), il.end()) <= capacity()</tt>
!
! @brief Assigns a range <tt>[il.begin(), il.end())</tt> of Values to this container.
!
! @param il       std::initializer_list with values used to construct new content of this container.
!
! @par Throws
!   @li If T's copy constructor or copy assignment throws,
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632827"></a>

## boost::container::static_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 777 · prototype

```
void boost::container::static_vector::assign(size_type count,value_type const & value)
```

Комментарий исходника

```
! @pre <tt>count <= capacity()</tt>
!
! @brief Assigns a count copies of value to this container.
!
! @param count       The new number of elements which will be container in the container.
! @param value       The value which will be used to copy construct the new content.
!
! @par Throws
!   @li If T's copy constructor or copy assignment throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632828"></a>

## boost::container::static_vector::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 795 · prototype

```
reference boost::container::static_vector::emplace_back(Args &&...args)
```

Комментарий исходника

```
! @pre <tt>size() < capacity()</tt>
!
! @brief Inserts a T constructed with
!   \c std::forward<Args>(args)... in the end of the container.
!
! @return A reference to the created object.
!
! @param args     The arguments of the constructor of the new element which will be created at the end of the container.
!
! @par Throws
!   @li If in-place constructor throws or T's move constructor throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632829"></a>

## boost::container::static_vector::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 814 · prototype

```
iterator boost::container::static_vector::emplace(const_iterator p,Args &&...args)
```

Комментарий исходника

```
! @pre
!  @li \c p must be a valid iterator of \c *this in range <tt>[begin(), end()]</tt>
!  @li <tt>size() < capacity()</tt>
!
! @brief Inserts a T constructed with
!   \c std::forward<Args>(args)... before p
!
! @param p     The position at which new elements will be inserted.
! @param args  The arguments of the constructor of the new element.
!
! @par Throws
!   @li If in-place constructor throws or if T's move constructor or move assignment throws.
!   @li If \c throw_on_overflow<true> option is set and the container runs out of capacity.
!
! @par Complexity
!   Constant or linear.
```

<a id="sym-1632830"></a>

## boost::container::static_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 823 · prototype

```
void boost::container::static_vector::clear()
```

Комментарий исходника

```
! @brief Removes all elements from the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632831"></a>

## boost::container::static_vector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 839 · prototype

```
reference boost::container::static_vector::at(size_type i)
```

Комментарий исходника

```
! @pre <tt>i < size()</tt>
!
! @brief Returns reference to the i-th element.
!
! @param i    The element's index.
!
! @return reference to the i-th element
!   from the beginning of the container.
!
! @par Throws
!   \c out_of_range exception by default.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632832"></a>

## boost::container::static_vector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 855 · prototype

```
const_reference boost::container::static_vector::at(size_type i) const
```

Комментарий исходника

```
! @pre <tt>i < size()</tt>
!
! @brief Returns const reference to the i-th element.
!
! @param i    The element's index.
!
! @return const reference to the i-th element
!   from the beginning of the container.
!
! @par Throws
!   \c out_of_range exception by default.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632833"></a>

## boost::container::static_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 871 · prototype

```
reference boost::container::static_vector::operator [](size_type i)
```

Комментарий исходника

```
! @pre <tt>i < size()</tt>
!
! @brief Returns reference to the i-th element.
!
! @param i    The element's index.
!
! @return reference to the i-th element
!   from the beginning of the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632834"></a>

## boost::container::static_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 887 · prototype

```
const_reference boost::container::static_vector::operator [](size_type i) const
```

Комментарий исходника

```
! @pre <tt>i < size()</tt>
!
! @brief Returns const reference to the i-th element.
!
! @param i    The element's index.
!
! @return const reference to the i-th element
!   from the beginning of the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632835"></a>

## boost::container::static_vector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 902 · prototype

```
iterator boost::container::static_vector::nth(size_type i)
```

Комментарий исходника

```
! @pre <tt>i =< size()</tt>
!
! @brief Returns a iterator to the i-th element.
!
! @param i    The element's index.
!
! @return a iterator to the i-th element.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632836"></a>

## boost::container::static_vector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 917 · prototype

```
const_iterator boost::container::static_vector::nth(size_type i) const
```

Комментарий исходника

```
! @pre <tt>i =< size()</tt>
!
! @brief Returns a const_iterator to the i-th element.
!
! @param i    The element's index.
!
! @return a const_iterator to the i-th element.
!
! @par Throws
!   Nothing by default.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632837"></a>

## boost::container::static_vector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 932 · prototype

```
size_type boost::container::static_vector::index_of(iterator p)
```

Комментарий исходника

```
! @pre <tt>begin() <= p <= end()</tt>
!
! @brief Returns the index of the element pointed by p.
!
! @param p    An iterator to the element.
!
! @return The index of the element pointed by p.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632838"></a>

## boost::container::static_vector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 947 · prototype

```
size_type boost::container::static_vector::index_of(const_iterator p) const
```

Комментарий исходника

```
! @pre <tt>begin() <= p <= end()</tt>
!
! @brief Returns the index of the element pointed by p.
!
! @param p    A const_iterator to the element.
!
! @return a const_iterator to the i-th element.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632839"></a>

## boost::container::static_vector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 961 · prototype

```
reference boost::container::static_vector::front()
```

Комментарий исходника

```
! @pre \c !empty()
!
! @brief Returns reference to the first element.
!
! @return reference to the first element
!   from the beginning of the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632840"></a>

## boost::container::static_vector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 975 · prototype

```
const_reference boost::container::static_vector::front() const
```

Комментарий исходника

```
! @pre \c !empty()
!
! @brief Returns const reference to the first element.
!
! @return const reference to the first element
!   from the beginning of the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632841"></a>

## boost::container::static_vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 989 · prototype

```
reference boost::container::static_vector::back()
```

Комментарий исходника

```
! @pre \c !empty()
!
! @brief Returns reference to the last element.
!
! @return reference to the last element
!   from the beginning of the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632842"></a>

## boost::container::static_vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1003 · prototype

```
const_reference boost::container::static_vector::back() const
```

Комментарий исходника

```
! @pre \c !empty()
!
! @brief Returns const reference to the first element.
!
! @return const reference to the last element
!   from the beginning of the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632843"></a>

## boost::container::static_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1013 · prototype

```
T * boost::container::static_vector::data()
```

Комментарий исходника

```
! @brief Pointer such that <tt>[data(), data() + size())</tt> is a valid range.
!   For a non-empty vector <tt>data() == &front()</tt>.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632844"></a>

## boost::container::static_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1023 · prototype

```
const T * boost::container::static_vector::data() const
```

Комментарий исходника

```
! @brief Const pointer such that <tt>[data(), data() + size())</tt> is a valid range.
!   For a non-empty vector <tt>data() == &front()</tt>.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632845"></a>

## boost::container::static_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1034 · prototype

```
iterator boost::container::static_vector::begin()
```

Комментарий исходника

```
! @brief Returns iterator to the first element.
!
! @return iterator to the first element contained in the vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632846"></a>

## boost::container::static_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1045 · prototype

```
const_iterator boost::container::static_vector::begin() const
```

Комментарий исходника

```
! @brief Returns const iterator to the first element.
!
! @return const_iterator to the first element contained in the vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632847"></a>

## boost::container::static_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1056 · prototype

```
const_iterator boost::container::static_vector::cbegin() const
```

Комментарий исходника

```
! @brief Returns const iterator to the first element.
!
! @return const_iterator to the first element contained in the vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632848"></a>

## boost::container::static_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1067 · prototype

```
iterator boost::container::static_vector::end()
```

Комментарий исходника

```
! @brief Returns iterator to the one after the last element.
!
! @return iterator pointing to the one after the last element contained in the vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632849"></a>

## boost::container::static_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1078 · prototype

```
const_iterator boost::container::static_vector::end() const
```

Комментарий исходника

```
! @brief Returns const iterator to the one after the last element.
!
! @return const_iterator pointing to the one after the last element contained in the vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632850"></a>

## boost::container::static_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1089 · prototype

```
const_iterator boost::container::static_vector::cend() const
```

Комментарий исходника

```
! @brief Returns const iterator to the one after the last element.
!
! @return const_iterator pointing to the one after the last element contained in the vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632851"></a>

## boost::container::static_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1101 · prototype

```
reverse_iterator boost::container::static_vector::rbegin()
```

Комментарий исходника

```
! @brief Returns reverse iterator to the first element of the reversed container.
!
! @return reverse_iterator pointing to the beginning
! of the reversed static_vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632852"></a>

## boost::container::static_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1113 · prototype

```
const_reverse_iterator boost::container::static_vector::rbegin() const
```

Комментарий исходника

```
! @brief Returns const reverse iterator to the first element of the reversed container.
!
! @return const_reverse_iterator pointing to the beginning
! of the reversed static_vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632853"></a>

## boost::container::static_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1125 · prototype

```
const_reverse_iterator boost::container::static_vector::crbegin() const
```

Комментарий исходника

```
! @brief Returns const reverse iterator to the first element of the reversed container.
!
! @return const_reverse_iterator pointing to the beginning
! of the reversed static_vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632854"></a>

## boost::container::static_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1137 · prototype

```
reverse_iterator boost::container::static_vector::rend()
```

Комментарий исходника

```
! @brief Returns reverse iterator to the one after the last element of the reversed container.
!
! @return reverse_iterator pointing to the one after the last element
! of the reversed static_vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632855"></a>

## boost::container::static_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1149 · prototype

```
const_reverse_iterator boost::container::static_vector::rend() const
```

Комментарий исходника

```
! @brief Returns const reverse iterator to the one after the last element of the reversed container.
!
! @return const_reverse_iterator pointing to the one after the last element
! of the reversed static_vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632856"></a>

## boost::container::static_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1161 · prototype

```
const_reverse_iterator boost::container::static_vector::crend() const
```

Комментарий исходника

```
! @brief Returns const reverse iterator to the one after the last element of the reversed container.
!
! @return const_reverse_iterator pointing to the one after the last element
! of the reversed static_vector.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632857"></a>

## boost::container::static_vector::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1174 · function

```
size_type boost::container::static_vector::capacity()
```

Границы Ctags · строки 1174–1175

```
1175 Возвращает static_capacity
```

<a id="sym-1632858"></a>

## boost::container::static_vector::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1186 · function

```
size_type boost::container::static_vector::max_size()
```

Границы Ctags · строки 1186–1187

```
1187 Возвращает static_capacity
```

<a id="sym-1632859"></a>

## boost::container::static_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1200 · prototype

```
size_type boost::container::static_vector::size() const
```

Комментарий исходника

```
! @brief Returns the number of stored elements.
!
! @return Number of elements contained in the container.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632860"></a>

## boost::container::static_vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1212 · prototype

```
bool boost::container::static_vector::empty() const
```

Комментарий исходника

```
! @brief Queries if the container contains elements.
!
! @return true if the number of elements contained in the
!   container is equal to 0.
!
! @par Throws
!   Nothing.
!
! @par Complexity
!   Constant O(1).
```

<a id="sym-1632861"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1215 · function

```
void boost::container::swap(static_vector & x,static_vector & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1215–1219

```
1218 Вызывает x.swap(y)
```

<a id="sym-1632862"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1239 · prototype

```
bool boost::container::operator ==(static_vector<V,C1,O1> const & x,static_vector<V,C2,O2> const & y)
```

Комментарий исходника

```
! @brief Checks if contents of two static_vectors are equal.
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @return     \c true if containers have the same size and elements in both containers are equal.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632863"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1253 · prototype

```
bool boost::container::operator !=(static_vector<V,C1,O1> const & x,static_vector<V,C2,O2> const & y)
```

Комментарий исходника

```
! @brief Checks if contents of two static_vectors are not equal.
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @return     \c true if containers have different size or elements in both containers are not equal.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632864"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1267 · prototype

```
bool boost::container::operator <(static_vector<V,C1,O1> const & x,static_vector<V,C2,O2> const & y)
```

Комментарий исходника

```
! @brief Lexicographically compares static_vectors.
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @return     \c true if x compares lexicographically less than y.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632865"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1281 · prototype

```
bool boost::container::operator >(static_vector<V,C1,O1> const & x,static_vector<V,C2,O2> const & y)
```

Комментарий исходника

```
! @brief Lexicographically compares static_vectors.
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @return     \c true if y compares lexicographically less than x.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632866"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1295 · prototype

```
bool boost::container::operator <=(static_vector<V,C1,O1> const & x,static_vector<V,C2,O2> const & y)
```

Комментарий исходника

```
! @brief Lexicographically compares static_vectors.
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @return     \c true if y don't compare lexicographically less than x.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632867"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1309 · prototype

```
bool boost::container::operator >=(static_vector<V,C1,O1> const & x,static_vector<V,C2,O2> const & y)
```

Комментарий исходника

```
! @brief Lexicographically compares static_vectors.
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @return     \c true if x don't compare lexicographically less than y.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632868"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1323 · prototype

```
void boost::container::swap(static_vector<V,C1,O1> & x,static_vector<V,C2,O2> & y)
```

Комментарий исходника

```
! @brief Swaps contents of two static_vectors.
!
! This function calls static_vector::swap().
!
! @ingroup static_vector_non_member
!
! @param x    The first static_vector.
! @param y    The second static_vector.
!
! @par Complexity
!   Linear O(N).
```

<a id="sym-1632869"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/static_vector.hpp, строка 1329 · function

```
void boost::container::swap(static_vector<V,C1,O1> & x,static_vector<V,C2,O2> & y,typename dtl::enable_if_c<C1!=C2>::type * =0)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1329–1334

```
1333 Вызывает x.swap(y)
```

<a id="sym-1632870"></a>

## boost::container::dtl::basic_string_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 90 · prototype

```
basic_string_base & boost::container::dtl::basic_string_base::operator =(const basic_string_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632871"></a>

## boost::container::dtl::basic_string_base::basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 91 · prototype

```
boost::container::dtl::basic_string_base::basic_string_base(const basic_string_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1632872"></a>

## boost::container::dtl::basic_string_base::basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 104 · function

```
boost::container::dtl::basic_string_base::basic_string_base()
```

AST · строки 104–106

```
105 Инициализирует — : members_()
106 Пустое тело функции.
```

<a id="sym-1632873"></a>

## boost::container::dtl::basic_string_base::basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 108 · function

```
boost::container::dtl::basic_string_base::basic_string_base(const allocator_type & a)
```

AST · строки 108–110

```
109 Инициализирует — : members_(a)
110 Пустое тело функции.
```

<a id="sym-1632874"></a>

## boost::container::dtl::basic_string_base::basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 112 · function

```
boost::container::dtl::basic_string_base::basic_string_base(BOOST_RV_REF (allocator_type)a)
```

AST · строки 112–114

```
113 Инициализирует — : members_(boost::move(a))
114 Пустое тело функции.
```

<a id="sym-1632875"></a>

## boost::container::dtl::basic_string_base::basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 116 · function

```
boost::container::dtl::basic_string_base::basic_string_base(const allocator_type & a,size_type n)
```

AST · строки 116–120

```
117 Инициализирует — : members_(a)
119 Вызывает this->allocate_initial_block(n)
```

<a id="sym-1632876"></a>

## boost::container::dtl::basic_string_base::basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 122 · function

```
boost::container::dtl::basic_string_base::basic_string_base(size_type n)
```

AST · строки 122–126

```
123 Инициализирует — : members_()
125 Вызывает this->allocate_initial_block(n)
```

<a id="sym-1632877"></a>

## boost::container::dtl::basic_string_base::~basic_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 128 · function

```
boost::container::dtl::basic_string_base::~basic_string_base()
```

AST · строки 128–133

```
130 Если (!this->is_short())
131   Вызывает this->deallocate(this->priv_long_addr(), this->priv_long_storage())
```

<a id="sym-1632878"></a>

## boost::container::dtl::basic_string_base::long_t::long_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 150 · function

```
boost::container::dtl::basic_string_base::long_t::long_t()
```

AST · строки 150–152

```
151 Инициализирует — : is_short(0)
152 Пустое тело функции.
```

<a id="sym-1632879"></a>

## boost::container::dtl::basic_string_base::long_t::long_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 154 · function

```
boost::container::dtl::basic_string_base::long_t::long_t(size_type len,size_type stor,pointer ptr)
```

AST · строки 154–156

```
155 Инициализирует — : is_short(0), length(len), storage(stor), start(ptr)
156 Пустое тело функции.
```

<a id="sym-1632880"></a>

## boost::container::dtl::basic_string_base::long_t::long_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 158 · function

```
boost::container::dtl::basic_string_base::long_t::long_t(const long_t & other)
```

AST · строки 158–164

```
160 Записывает в this->is_short значение false
161 Записывает в length значение other.length
162 Записывает в storage значение other.storage
163 Записывает в start значение other.start
```

<a id="sym-1632881"></a>

## boost::container::dtl::basic_string_base::long_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 166 · function

```
long_t & boost::container::dtl::basic_string_base::long_t::operator =(const long_t & other)
```

Границы Ctags · строки 166–172

```
168 Записывает в length значение other.length
169 Записывает в storage значение other.storage
170 Записывает в start значение other.start
171 Возвращает *this
```

<a id="sym-1632882"></a>

## boost::container::dtl::basic_string_base::members_holder::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 227 · function

```
void boost::container::dtl::basic_string_base::members_holder::init()
```

AST · строки 227–232

```
229 Объявляет — short_t &s = *::new(&this->m_repr) short_t;
230 Записывает в s.h.is_short значение 1
231 Записывает в s.h.length значение 0
```

<a id="sym-1632883"></a>

## boost::container::dtl::basic_string_base::members_holder::members_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 234 · function

```
boost::container::dtl::basic_string_base::members_holder::members_holder()
```

AST · строки 234–236

```
235 Инициализирует — : allocator_type()
236 Вызывает this->init()
```

<a id="sym-1632884"></a>

## boost::container::dtl::basic_string_base::members_holder::members_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 239 · function

```
boost::container::dtl::basic_string_base::members_holder::members_holder(BOOST_FWD_REF (AllocatorConvertible)a)
```

AST · строки 239–241

```
240 Инициализирует — : allocator_type(boost::forward<AllocatorConvertible>(a))
241 Вызывает this->init()
```

<a id="sym-1632885"></a>

## boost::container::dtl::basic_string_base::members_holder::pshort_repr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 243 · function

```
const short_t * boost::container::dtl::basic_string_base::members_holder::pshort_repr() const
```

AST · строки 243–244

```
244 Возвращает move_detail::launder_cast<const short_t*>(&m_repr)
```

<a id="sym-1632886"></a>

## boost::container::dtl::basic_string_base::members_holder::plong_repr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 246 · function

```
const long_t * boost::container::dtl::basic_string_base::members_holder::plong_repr() const
```

AST · строки 246–247

```
247 Возвращает move_detail::launder_cast<const long_t*>(&m_repr)
```

<a id="sym-1632887"></a>

## boost::container::dtl::basic_string_base::members_holder::pshort_repr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 249 · function

```
short_t * boost::container::dtl::basic_string_base::members_holder::pshort_repr()
```

AST · строки 249–250

```
250 Возвращает move_detail::launder_cast<short_t*>(&m_repr)
```

<a id="sym-1632888"></a>

## boost::container::dtl::basic_string_base::members_holder::plong_repr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 252 · function

```
long_t * boost::container::dtl::basic_string_base::members_holder::plong_repr()
```

AST · строки 252–253

```
253 Возвращает move_detail::launder_cast<long_t*>(&m_repr)
```

<a id="sym-1632889"></a>

## boost::container::dtl::basic_string_base::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 258 · function

```
const allocator_type & boost::container::dtl::basic_string_base::alloc() const
```

Границы Ctags · строки 258–259

```
259 Возвращает members_
```

<a id="sym-1632890"></a>

## boost::container::dtl::basic_string_base::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 261 · function

```
allocator_type & boost::container::dtl::basic_string_base::alloc()
```

Границы Ctags · строки 261–262

```
262 Возвращает members_
```

<a id="sym-1632891"></a>

## boost::container::dtl::basic_string_base::is_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 271 · function

```
bool boost::container::dtl::basic_string_base::is_short() const
```

AST · строки 271–279

```
275 Объявляет — short_header hdr;
276 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(short_header) == 1))
277 Записывает в *(unsigned char*)&hdr значение *(unsigned char*)&this->members_.m_repr
278 Возвращает hdr.is_short != 0
```

<a id="sym-1632892"></a>

## boost::container::dtl::basic_string_base::construct_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 281 · function

```
short_t * boost::container::dtl::basic_string_base::construct_short()
```

AST · строки 281–286

```
283 Объявляет — short_t *ps = ::new(&this->members_.m_repr) short_t;
284 Записывает в ps->h.is_short значение 1
285 Возвращает ps
```

<a id="sym-1632893"></a>

## boost::container::dtl::basic_string_base::destroy_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 288 · function

```
void boost::container::dtl::basic_string_base::destroy_short()
```

AST · строки 288–292

```
290 Вызывает BOOST_ASSERT(this->is_short())
291 Вызывает this->members_.pshort_repr()->~short_t()
```

<a id="sym-1632894"></a>

## boost::container::dtl::basic_string_base::assure_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 294 · function

```
short_t * boost::container::dtl::basic_string_base::assure_short()
```

AST · строки 294–301

```
296 Если (!this->is_short())
297   Вызывает this->destroy_long()
298   Возвращает construct_short()
300 Возвращает this->members_.pshort_repr()
```

<a id="sym-1632895"></a>

## boost::container::dtl::basic_string_base::construct_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 303 · function

```
long_t * boost::container::dtl::basic_string_base::construct_long()
```

AST · строки 303–308

```
305 Объявляет — long_t *pl = ::new(&this->members_.m_repr) long_t;
307 Возвращает pl
```

<a id="sym-1632896"></a>

## boost::container::dtl::basic_string_base::destroy_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 310 · function

```
void boost::container::dtl::basic_string_base::destroy_long()
```

AST · строки 310–314

```
312 Вызывает BOOST_ASSERT(!this->is_short())
313 Вызывает this->members_.plong_repr()->~long_t()
```

<a id="sym-1632897"></a>

## boost::container::dtl::basic_string_base::assure_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 316 · function

```
long_t * boost::container::dtl::basic_string_base::assure_long()
```

AST · строки 316–323

```
318 Если (this->is_short())
319   Вызывает this->destroy_short()
320   Возвращает this->construct_long()
322 Возвращает this->members_.plong_repr()
```

<a id="sym-1632898"></a>

## boost::container::dtl::basic_string_base::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 331 · function

```
pointer boost::container::dtl::basic_string_base::allocation_command(allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 331–342

```
336 Если (this->is_short() && (command & (expand_fwd | expand_bwd)) )
337   Записывает в reuse значение 0
338   Обновляет command операцией &= с ~(expand_fwd | expand_bwd)
340 Возвращает dtl::allocator_version_traits<allocator_type>::allocation_command (this->alloc(), command, limit_size, prefer_in_recvd_out_size, reuse)
```

<a id="sym-1632899"></a>

## boost::container::dtl::basic_string_base::next_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 344 · function

```
size_type boost::container::dtl::basic_string_base::next_capacity(size_type additional_objects) const
```

AST · строки 344–348

```
346 Возвращает growth_factor_100() ( this->priv_storage(), additional_objects, allocator_traits_type::max_size(this->alloc()))
```

<a id="sym-1632900"></a>

## boost::container::dtl::basic_string_base::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 350 · function

```
void boost::container::dtl::basic_string_base::deallocate(pointer p,size_type n)
```

AST · строки 350–354

```
352 Если (p && (n > InternalBufferChars))
353   Вызывает this->alloc().deallocate(p, n)
```

<a id="sym-1632901"></a>

## boost::container::dtl::basic_string_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 356 · function

```
void boost::container::dtl::basic_string_base::destroy(pointer p,size_type n)
```

AST · строки 356–362

```
358 Объявляет — value_type *raw_p = boost::movelib::to_raw_pointer(p);
359 Цикл — for(; n--; ++raw_p)
360   Вызывает allocator_traits_type::destroy( this->alloc(), raw_p)
```

<a id="sym-1632902"></a>

## boost::container::dtl::basic_string_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 364 · function

```
void boost::container::dtl::basic_string_base::destroy(pointer p)
```

AST · строки 364–370

```
366 Вызывает allocator_traits_type::destroy ( this->alloc() , boost::movelib::to_raw_pointer(p) )
```

<a id="sym-1632903"></a>

## boost::container::dtl::basic_string_base::allocate_initial_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 372 · function

```
void boost::container::dtl::basic_string_base::allocate_initial_block(size_type n)
```

AST · строки 372–389

```
374 Если (n <= this->max_size())
375   Если (n > InternalBufferChars)
376     Объявляет — size_type new_cap = this->next_capacity(n);
377     Объявляет — pointer reuse = 0;
378     Объявляет — pointer p = this->allocation_command(allocate_new, n, new_cap, reuse);
379     Вызывает BOOST_ASSERT(this->is_short())
380     Вызывает this->construct_long()
381     Вызывает this->priv_long_addr(p)
382     Вызывает this->priv_long_size(0)
383     Вызывает this->priv_storage(new_cap)
386 Иначе
387   Вызывает throw_length_error("basic_string::allocate_initial_block max_size() exceeded")
```

<a id="sym-1632904"></a>

## boost::container::dtl::basic_string_base::deallocate_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 391 · function

```
void boost::container::dtl::basic_string_base::deallocate_block()
```

AST · строки 391–392

```
392 Вызывает this->deallocate(this->priv_addr(), this->priv_storage())
```

<a id="sym-1632905"></a>

## boost::container::dtl::basic_string_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 394 · function

```
size_type boost::container::dtl::basic_string_base::max_size() const
```

AST · строки 394–395

```
395 Возвращает allocator_traits_type::max_size(this->alloc()) - 1
```

<a id="sym-1632906"></a>

## boost::container::dtl::basic_string_base::priv_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 398 · function

```
size_type boost::container::dtl::basic_string_base::priv_capacity() const
```

AST · строки 398–399

```
399 Возвращает this->priv_storage() - 1
```

<a id="sym-1632907"></a>

## boost::container::dtl::basic_string_base::priv_short_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 401 · function

```
pointer boost::container::dtl::basic_string_base::priv_short_addr() const
```

AST · строки 401–402

```
402 Возвращает pointer_traits::pointer_to(const_cast<value_type&>(this->members_.pshort_repr()->data[0]))
```

<a id="sym-1632908"></a>

## boost::container::dtl::basic_string_base::priv_long_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 410 · function

```
pointer boost::container::dtl::basic_string_base::priv_long_addr() const
```

AST · строки 410–411

```
411 Возвращает this->members_.plong_repr()->start
```

<a id="sym-1632909"></a>

## boost::container::dtl::basic_string_base::priv_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 413 · function

```
pointer boost::container::dtl::basic_string_base::priv_addr() const
```

AST · строки 413–419

```
415 Возвращает this->is_short() ? priv_short_addr() : priv_long_addr()
```

<a id="sym-1632910"></a>

## boost::container::dtl::basic_string_base::priv_end_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 421 · function

```
pointer boost::container::dtl::basic_string_base::priv_end_addr() const
```

AST · строки 421–427

```
423 Возвращает this->is_short() ? this->priv_short_addr() + difference_type(this->priv_short_size()) : this->priv_long_addr() + difference_type(this->priv_long_size())
```

<a id="sym-1632911"></a>

## boost::container::dtl::basic_string_base::priv_long_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 429 · function

```
void boost::container::dtl::basic_string_base::priv_long_addr(pointer addr)
```

AST · строки 429–430

```
430 Записывает в this->members_.plong_repr()->start значение addr
```

<a id="sym-1632912"></a>

## boost::container::dtl::basic_string_base::priv_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 432 · function

```
size_type boost::container::dtl::basic_string_base::priv_storage() const
```

AST · строки 432–433

```
433 Возвращает this->is_short() ? priv_short_storage() : priv_long_storage()
```

<a id="sym-1632913"></a>

## boost::container::dtl::basic_string_base::priv_short_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 435 · function

```
size_type boost::container::dtl::basic_string_base::priv_short_storage() const
```

AST · строки 435–436

```
436 Возвращает InternalBufferChars
```

<a id="sym-1632914"></a>

## boost::container::dtl::basic_string_base::priv_long_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 438 · function

```
size_type boost::container::dtl::basic_string_base::priv_long_storage() const
```

AST · строки 438–439

```
439 Возвращает this->members_.plong_repr()->storage
```

<a id="sym-1632915"></a>

## boost::container::dtl::basic_string_base::priv_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 441 · function

```
void boost::container::dtl::basic_string_base::priv_storage(size_type storage)
```

AST · строки 441–445

```
443 Если (!this->is_short())
444   Вызывает this->priv_long_storage(storage)
```

<a id="sym-1632916"></a>

## boost::container::dtl::basic_string_base::priv_long_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 447 · function

```
void boost::container::dtl::basic_string_base::priv_long_storage(size_type storage)
```

AST · строки 447–450

```
449 Записывает в this->members_.plong_repr()->storage значение storage
```

<a id="sym-1632917"></a>

## boost::container::dtl::basic_string_base::priv_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 452 · function

```
size_type boost::container::dtl::basic_string_base::priv_size() const
```

AST · строки 452–453

```
453 Возвращает this->is_short() ? this->priv_short_size() : this->priv_long_size()
```

<a id="sym-1632918"></a>

## boost::container::dtl::basic_string_base::priv_short_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 455 · function

```
size_type boost::container::dtl::basic_string_base::priv_short_size() const
```

AST · строки 455–456

```
456 Возвращает this->members_.pshort_repr()->h.length
```

<a id="sym-1632919"></a>

## boost::container::dtl::basic_string_base::priv_long_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 458 · function

```
size_type boost::container::dtl::basic_string_base::priv_long_size() const
```

AST · строки 458–459

```
459 Возвращает this->members_.plong_repr()->length
```

<a id="sym-1632920"></a>

## boost::container::dtl::basic_string_base::priv_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 461 · function

```
void boost::container::dtl::basic_string_base::priv_size(size_type sz)
```

AST · строки 461–467

```
463 Если (this->is_short())
464   Вызывает this->priv_short_size(sz)
465 Иначе
466   Вызывает this->priv_long_size(sz)
```

<a id="sym-1632921"></a>

## boost::container::dtl::basic_string_base::priv_short_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 469 · function

```
void boost::container::dtl::basic_string_base::priv_short_size(size_type sz)
```

AST с фрагментами · строки 469–476

```
471 Операция — typedef unsigned char uchar_type;
472 Объявляет — BOOST_STATIC_CONSTEXPR uchar_type mask = uchar_type(uchar_type(-1) >> 1U);
473 Вызывает BOOST_ASSERT( sz <= mask )
475 Записывает в this->members_.pshort_repr()->h.length значение uchar_type(uchar_type(sz) & mask)
```

<a id="sym-1632922"></a>

## boost::container::dtl::basic_string_base::priv_long_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 478 · function

```
void boost::container::dtl::basic_string_base::priv_long_size(size_type sz)
```

AST с фрагментами · строки 478–484

```
480 Объявляет — BOOST_STATIC_CONSTEXPR size_type mask = size_type(-1) >> 1U;
481 Вызывает BOOST_ASSERT( sz <= mask )
483 Записывает в this->members_.plong_repr()->length значение sz & mask
```

<a id="sym-1632923"></a>

## boost::container::dtl::basic_string_base::swap_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 489 · function

```
void boost::container::dtl::basic_string_base::swap_data(basic_string_base & other)
```

AST · строки 489–517

```
491 Если (this->is_short())
492   Если (other.is_short())
493     Объявляет — repr_t tmp(this->members_.m_repr);
494     Записывает в this->members_.m_repr значение other.members_.m_repr
495     Записывает в other.members_.m_repr значение tmp
497   Иначе
498     Объявляет — short_t short_backup(*this->members_.pshort_repr());
499     Вызывает this->members_.pshort_repr()->~short_t()
500     Операция — ::new(this->members_.plong_repr()) long_t(*other.members_.plong_repr())
501     Вызывает other.members_.plong_repr()->~long_t()
502     Операция — ::new(other.members_.pshort_repr()) short_t(short_backup)
505 Иначе
506   Если (other.is_short())
507     Объявляет — short_t short_backup(*other.members_.pshort_repr());
508     Вызывает other.members_.pshort_repr()->~short_t()
509     Операция — ::new(other.members_.plong_repr()) long_t(*this->members_.plong_repr())
510     Вызывает this->members_.plong_repr()->~long_t()
511     Операция — ::new(this->members_.pshort_repr()) short_t(short_backup)
513   Иначе
514     Вызывает boost::adl_move_swap(*this->members_.plong_repr(), *other.members_.plong_repr())
```

<a id="sym-1632924"></a>

## boost::container::basic_string::Eq_traits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 582 · function

```
bool boost::container::basic_string::Eq_traits::operator ()(const first_argument_type & x,const second_argument_type & y) const
```

Возвращает результат Tr::eq с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–583

```
583 Возвращает Tr::eq(x, y)
```

<a id="sym-1632925"></a>

## boost::container::basic_string::Not_within_traits::Not_within_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 596 · function

```
boost::container::basic_string::Not_within_traits::Not_within_traits(Pointer f,Pointer l)
```

AST · строки 596–597

```
597 Инициализирует — : m_first(f), m_last(l)
597 Пустое тело функции.
```

<a id="sym-1632926"></a>

## boost::container::basic_string::Not_within_traits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 599 · function

```
bool boost::container::basic_string::Not_within_traits::operator ()(const typename Tr::char_type & x) const
```

AST · строки 599–603

```
601 Возвращает boost::container::find_if(m_first, m_last, boost::container::bind1st(Eq_traits<Tr>(), x)) == m_last
```

<a id="sym-1632927"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 650 · function

```
boost::container::basic_string::basic_string(reserve_t,size_type n,const allocator_type & a=allocator_type ())
```

AST · строки 650–656

```
654 Инициализирует — : base_t( allocator_traits_type::select_on_container_copy_construction(a) , n + 1)
656 Вызывает this->priv_terminate_string()
```

<a id="sym-1632928"></a>

## boost::container::basic_string::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 663 · function

```
basic_string () boost::container::basic_string::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value)
```

AST · строки 663–665

```
664 Инициализирует — : base_t()
665 Вызывает this->priv_terminate_string()
```

<a id="sym-1632929"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 671 · function

```
boost::container::basic_string::basic_string(const allocator_type & a)
```

AST · строки 671–673

```
672 Инициализирует — : base_t(a)
673 Вызывает this->priv_terminate_string()
```

<a id="sym-1632930"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 680 · function

```
boost::container::basic_string::basic_string(const basic_string & s)
```

AST · строки 680–685

```
681 Инициализирует — : base_t(allocator_traits_type::select_on_container_copy_construction(s.alloc()))
683 Вызывает this->priv_terminate_string()
684 Вызывает this->assign(s.begin(), s.end())
```

<a id="sym-1632931"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 691 · function

```
boost::container::basic_string::basic_string(BasicStringView<CharT,Traits> sv,const allocator_type & a=allocator_type ())
```

AST · строки 691–696

```
692 Инициализирует — : base_t(allocator_traits_type::select_on_container_copy_construction(a))
694 Вызывает this->priv_terminate_string()
695 Вызывает this->assign(sv)
```

<a id="sym-1632932"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 703 · function

```
boost::container::basic_string::basic_string(BOOST_RV_REF (basic_string)s)
```

Границы Ctags · строки 703–712

```
706 Если (s.alloc() == this->alloc())
707   Вызывает this->swap_data(s)
709 Иначе
710   Вызывает this->assign(s.begin(), s.end())
```

<a id="sym-1632933"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 719 · function

```
boost::container::basic_string::basic_string(const basic_string & s,const allocator_type & a)
```

AST · строки 719–724

```
720 Инициализирует — : base_t(a)
722 Вызывает this->priv_terminate_string()
723 Вызывает this->assign(s.begin(), s.end())
```

<a id="sym-1632934"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 732 · function

```
boost::container::basic_string::basic_string(BOOST_RV_REF (basic_string)s,const allocator_type & a)
```

Границы Ctags · строки 732–742

```
735 Вызывает this->priv_terminate_string()
736 Если (s.alloc() == this->alloc())
737   Вызывает this->swap_data(s)
739 Иначе
740   Вызывает this->assign(s.begin(), s.end())
```

<a id="sym-1632935"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 746 · function

```
boost::container::basic_string::basic_string(const basic_string & s,size_type pos,size_type n=npos)
```

AST · строки 746–755

```
747 Инициализирует — : base_t()
749 Вызывает this->priv_terminate_string()
750 Если (pos > s.size())
751   Вызывает throw_out_of_range("basic_string::basic_string out of range position")
752 Иначе
753   Вызывает this->assign (s.begin() + pos, s.begin() + pos + dtl::min_value(n, s.size() - pos))
```

<a id="sym-1632936"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 759 · function

```
boost::container::basic_string::basic_string(const basic_string & s,size_type pos,size_type n,const allocator_type & a)
```

AST · строки 759–768

```
760 Инициализирует — : base_t(a)
762 Вызывает this->priv_terminate_string()
763 Если (pos > s.size())
764   Вызывает throw_out_of_range("basic_string::basic_string out of range position")
765 Иначе
766   Вызывает this->assign (s.begin() + pos, s.begin() + pos + dtl::min_value(n, s.size() - pos))
```

<a id="sym-1632937"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 772 · function

```
boost::container::basic_string::basic_string(const CharT * s,size_type n)
```

AST · строки 772–777

```
773 Инициализирует — : base_t()
775 Вызывает this->priv_terminate_string()
776 Вызывает this->assign(s, s + difference_type(n))
```

<a id="sym-1632938"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 781 · function

```
boost::container::basic_string::basic_string(const CharT * s,size_type n,const allocator_type & a)
```

AST · строки 781–786

```
782 Инициализирует — : base_t(a)
784 Вызывает this->priv_terminate_string()
785 Вызывает this->assign(s, s + difference_type(n))
```

<a id="sym-1632939"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 790 · function

```
boost::container::basic_string::basic_string(const CharT * s)
```

AST · строки 790–795

```
791 Инициализирует — : base_t()
793 Вызывает this->priv_terminate_string()
794 Вызывает this->assign(s, s + Traits::length(s))
```

<a id="sym-1632940"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 799 · function

```
boost::container::basic_string::basic_string(const CharT * s,const allocator_type & a)
```

AST · строки 799–804

```
800 Инициализирует — : base_t(a)
802 Вызывает this->priv_terminate_string()
803 Вызывает this->assign(s, s + Traits::length(s))
```

<a id="sym-1632941"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 809 · function

```
boost::container::basic_string::basic_string(size_type n,CharT c)
```

AST · строки 809–814

```
810 Инициализирует — : base_t()
812 Вызывает this->priv_terminate_string()
813 Вызывает this->assign(n, c)
```

<a id="sym-1632942"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 818 · function

```
boost::container::basic_string::basic_string(size_type n,CharT c,const allocator_type & a)
```

AST · строки 818–823

```
819 Инициализирует — : base_t(a)
821 Вызывает this->priv_terminate_string()
822 Вызывает this->assign(n, c)
```

<a id="sym-1632943"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 827 · function

```
boost::container::basic_string::basic_string(size_type n,default_init_t)
```

AST · строки 827–832

```
828 Инициализирует — : base_t(n + 1)
830 Вызывает this->priv_size(n)
831 Вызывает this->priv_terminate_string()
```

<a id="sym-1632944"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 836 · function

```
boost::container::basic_string::basic_string(size_type n,default_init_t,const allocator_type & a)
```

AST · строки 836–841

```
837 Инициализирует — : base_t(a, n + 1)
839 Вызывает this->priv_size(n)
840 Вызывает this->priv_terminate_string()
```

<a id="sym-1632945"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 846 · function

```
boost::container::basic_string::basic_string(InputIterator f,InputIterator l)
```

AST · строки 846–851

```
847 Инициализирует — : base_t()
849 Вызывает this->priv_terminate_string()
850 Вызывает this->assign(f, l)
```

<a id="sym-1632946"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 856 · function

```
boost::container::basic_string::basic_string(InputIterator f,InputIterator l,const allocator_type & a)
```

AST · строки 856–861

```
857 Инициализирует — : base_t(a)
859 Вызывает this->priv_terminate_string()
860 Вызывает this->assign(f, l)
```

<a id="sym-1632947"></a>

## boost::container::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 866 · function

```
boost::container::basic_string::basic_string(std::initializer_list<value_type> il,const allocator_type & a=allocator_type ())
```

AST · строки 866–871

```
867 Инициализирует — : base_t(a)
869 Вызывает this->priv_terminate_string()
870 Вызывает this->assign(il.begin(), il.end())
```

<a id="sym-1632948"></a>

## boost::container::basic_string::~basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 879 · function

```
boost::container::basic_string::~basic_string()
```

AST · строки 879–880

```
880 Пустое тело функции.
```

<a id="sym-1632949"></a>

## boost::container::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 887 · function

```
basic_string & boost::container::basic_string::operator =(BOOST_COPY_ASSIGN_REF (basic_string)x)
```

Границы Ctags · строки 887–906

```
889 Если (BOOST_LIKELY(this != &x))
890   Объявляет — allocator_type &this_alloc = this->alloc();
891   Объявляет — const allocator_type &x_alloc = x.alloc();
892   Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_copy_assignment::value> flag;
894   Если (flag && this_alloc != x_alloc)
895     Если (!this->is_short())
896       Вызывает this->deallocate_block()
897       Вызывает this->assure_short()
898       Вызывает Traits::assign(*this->priv_addr(), CharT(0))
899       Вызывает this->priv_short_size(0)
902   Вызывает dtl::assign_alloc(this->alloc(), x.alloc(), flag)
903   Вызывает this->assign(x.begin(), x.end())
905 Возвращает *this
```

<a id="sym-1632950"></a>

## boost::container::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 916 · function

```
basic_string & boost::container::basic_string::operator =(BOOST_RV_REF (basic_string)x)
```

Границы Ctags · строки 916–930

```
920 Если (BOOST_LIKELY(this != &x))
923   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
926   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
927   Вызывает this->priv_move_assign(boost::move(x), flag)
929 Возвращает *this
```

<a id="sym-1632951"></a>

## boost::container::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 934 · function

```
basic_string & boost::container::basic_string::operator =(const CharT * s)
```

Границы Ctags · строки 934–935

```
935 Возвращает this->assign(s, s + Traits::length(s))
```

<a id="sym-1632952"></a>

## boost::container::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 939 · function

```
basic_string & boost::container::basic_string::operator =(CharT c)
```

Границы Ctags · строки 939–940

```
940 Возвращает this->assign(static_cast<size_type>(1), c)
```

<a id="sym-1632953"></a>

## boost::container::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 945 · function

```
basic_string & boost::container::basic_string::operator =(BasicStringView<CharT,Traits> sv)
```

Границы Ctags · строки 945–946

```
946 Возвращает this->assign(sv.data(), sv.size())
```

<a id="sym-1632954"></a>

## boost::container::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 951 · function

```
basic_string & boost::container::basic_string::operator =(std::initializer_list<CharT> il)
```

Границы Ctags · строки 951–954

```
953 Возвращает this->assign(il.begin(), il.end())
```

<a id="sym-1632955"></a>

## boost::container::basic_string::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 963 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::basic_string::get_allocator() const
```

Возвращает результат this->alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 963–964

```
964 Возвращает this->alloc()
```

<a id="sym-1632956"></a>

## boost::container::basic_string::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 974 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::basic_string::get_stored_allocator()
```

Возвращает результат this->alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 974–975

```
975 Возвращает this->alloc()
```

<a id="sym-1632957"></a>

## boost::container::basic_string::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 985 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::basic_string::get_stored_allocator() const
```

Возвращает результат this->alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 985–986

```
986 Возвращает this->alloc()
```

<a id="sym-1632958"></a>

## boost::container::basic_string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1000 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::basic_string::begin()
```

Возвращает результат this->priv_addr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1000–1001

```
1001 Возвращает this->priv_addr()
```

<a id="sym-1632959"></a>

## boost::container::basic_string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1009 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::basic_string::begin() const
```

Возвращает результат this->priv_addr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1009–1010

```
1010 Возвращает this->priv_addr()
```

<a id="sym-1632960"></a>

## boost::container::basic_string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1018 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::basic_string::end()
```

Возвращает результат this->priv_end_addr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1018–1019

```
1019 Возвращает this->priv_end_addr()
```

<a id="sym-1632961"></a>

## boost::container::basic_string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1027 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::basic_string::end() const
```

Возвращает результат this->priv_end_addr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1027–1028

```
1028 Возвращает this->priv_end_addr()
```

<a id="sym-1632962"></a>

## boost::container::basic_string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1037 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::basic_string::rbegin()
```

Границы Ctags · строки 1037–1038

```
1038 Возвращает reverse_iterator(this->priv_end_addr())
```

<a id="sym-1632963"></a>

## boost::container::basic_string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1047 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::basic_string::rbegin() const
```

Возвращает результат this->crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1047–1048

```
1048 Возвращает this->crbegin()
```

<a id="sym-1632964"></a>

## boost::container::basic_string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1057 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::basic_string::rend()
```

Границы Ctags · строки 1057–1058

```
1058 Возвращает reverse_iterator(this->priv_addr())
```

<a id="sym-1632965"></a>

## boost::container::basic_string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1067 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::basic_string::rend() const
```

Возвращает результат this->crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1067–1068

```
1068 Возвращает this->crend()
```

<a id="sym-1632966"></a>

## boost::container::basic_string::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1076 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::basic_string::cbegin() const
```

Возвращает результат this->priv_addr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1076–1077

```
1077 Возвращает this->priv_addr()
```

<a id="sym-1632967"></a>

## boost::container::basic_string::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1085 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::basic_string::cend() const
```

Возвращает результат this->priv_end_addr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1085–1086

```
1086 Возвращает this->priv_end_addr()
```

<a id="sym-1632968"></a>

## boost::container::basic_string::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1095 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::basic_string::crbegin() const
```

Границы Ctags · строки 1095–1096

```
1096 Возвращает const_reverse_iterator(this->priv_end_addr())
```

<a id="sym-1632969"></a>

## boost::container::basic_string::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1105 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::basic_string::crend() const
```

Границы Ctags · строки 1105–1106

```
1106 Возвращает const_reverse_iterator(this->priv_addr())
```

<a id="sym-1632970"></a>

## boost::container::basic_string::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1120 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::basic_string::empty() const
```

Границы Ctags · строки 1120–1121

```
1121 Возвращает !this->priv_size()
```

<a id="sym-1632971"></a>

## boost::container::basic_string::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1129 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::size() const
```

Возвращает результат this->priv_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1129–1130

```
1130 Возвращает this->priv_size()
```

<a id="sym-1632972"></a>

## boost::container::basic_string::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1138 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::length() const
```

Возвращает результат this->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1138–1139

```
1139 Возвращает this->size()
```

<a id="sym-1632973"></a>

## boost::container::basic_string::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1147 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::max_size() const
```

Возвращает результат base_t::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1147–1148

```
1148 Возвращает base_t::max_size()
```

<a id="sym-1632974"></a>

## boost::container::basic_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1156 · function

```
void boost::container::basic_string::resize(size_type n,CharT c)
```

AST · строки 1156–1162

```
1158 Если (n <= this->size())
1159   Вызывает this->erase(this->begin() + difference_type(n), this->end())
1160 Иначе
1161   Вызывает this->append(n - this->size(), c)
```

<a id="sym-1632975"></a>

## boost::container::basic_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1170 · function

```
void boost::container::basic_string::resize(size_type n)
```

AST · строки 1170–1171

```
1171 Вызывает resize(n, CharT())
```

<a id="sym-1632976"></a>

## boost::container::basic_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1181 · function

```
void boost::container::basic_string::resize(size_type n,default_init_t)
```

AST · строки 1181–1190

```
1183 Если (n <= this->size())
1184   Вызывает this->erase(this->begin() + difference_type(n), this->end())
1185 Иначе
1186   Вызывает this->priv_reserve_no_null_end(n)
1187   Вызывает this->priv_size(n)
1188   Вызывает this->priv_terminate_string()
```

<a id="sym-1632977"></a>

## boost::container::basic_string::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1199 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::capacity() const
```

Возвращает результат this->priv_capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1199–1200

```
1200 Возвращает this->priv_capacity()
```

<a id="sym-1632978"></a>

## boost::container::basic_string::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1208 · function

```
void boost::container::basic_string::reserve(size_type res_arg)
```

Передаёт управление this->priv_reserve с аргументами res_arg. Сам вызов записан как отдельная инструкция.

AST · строки 1208–1209

```
1209 Вызывает this->priv_reserve(res_arg)
```

<a id="sym-1632979"></a>

## boost::container::basic_string::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1217 · function

```
void boost::container::basic_string::shrink_to_fit()
```

AST · строки 1217–1242

```
1220 Если (this->priv_storage() > InternalBufferChars)
1223   Если (this->priv_size() < InternalBufferChars)
1225     Объявляет — pointer long_addr = this->priv_long_addr();
1226     Объявляет — size_type long_storage = this->priv_long_storage();
1227     Объявляет — size_type long_size = this->priv_long_size();
1229     Вызывает Traits::copy( boost::movelib::to_raw_pointer(this->priv_short_addr()) , boost::movelib::to_raw_pointer(long_addr) , long_size+1)
1232     Вызывает BOOST_ASSERT(!this->is_short())
1233     Вызывает this->destroy_long()
1234     Вызывает this->construct_short()
1235     Вызывает this->alloc().deallocate(long_addr, long_storage)
1237   Иначе
1239     Вызывает this->priv_shrink_to_fit_dynamic_buffer(alloc_version())
```

<a id="sym-1632980"></a>

## boost::container::basic_string::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1259 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::basic_string::front()
```

Границы Ctags · строки 1259–1263

```
1261 Вызывает BOOST_ASSERT(!this->empty())
1262 Возвращает *this->priv_addr()
```

<a id="sym-1632981"></a>

## boost::container::basic_string::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1274 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::basic_string::front() const
```

Границы Ctags · строки 1274–1278

```
1276 Вызывает BOOST_ASSERT(!this->empty())
1277 Возвращает *this->priv_addr()
```

<a id="sym-1632982"></a>

## boost::container::basic_string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1289 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::basic_string::back()
```

Границы Ctags · строки 1289–1293

```
1291 Вызывает BOOST_ASSERT(!this->empty())
1292 Возвращает *(this->priv_addr() + (this->size() - 1u) )
```

<a id="sym-1632983"></a>

## boost::container::basic_string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1304 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::basic_string::back() const
```

Границы Ctags · строки 1304–1308

```
1306 Вызывает BOOST_ASSERT(!this->empty())
1307 Возвращает *(this->priv_addr() + (this->size() - 1u) )
```

<a id="sym-1632984"></a>

## boost::container::basic_string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1319 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::basic_string::operator [](size_type n)
```

Границы Ctags · строки 1319–1323

```
1321 Вызывает BOOST_ASSERT(this->size() > n)
1322 Возвращает *(this->priv_addr() + difference_type(n))
```

<a id="sym-1632985"></a>

## boost::container::basic_string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1334 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::basic_string::operator [](size_type n) const
```

AST · строки 1334–1338

```
1336 Вызывает BOOST_ASSERT(this->size() > n)
1337 Возвращает *(this->priv_addr() + difference_type(n))
```

<a id="sym-1632986"></a>

## boost::container::basic_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1349 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::basic_string::at(size_type n)
```

AST · строки 1349–1354

```
1351 Если (n >= this->size())
1352   Вызывает throw_out_of_range("basic_string::at invalid subscript")
1353 Возвращает *(this->priv_addr() + difference_type(n))
```

<a id="sym-1632987"></a>

## boost::container::basic_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1365 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::basic_string::at(size_type n) const
```

AST · строки 1365–1369

```
1366 Если (n >= this->size())
1367   Вызывает throw_out_of_range("basic_string::at invalid subscript")
1368 Возвращает *(this->priv_addr() + difference_type(n))
```

<a id="sym-1632988"></a>

## boost::container::basic_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1380 · function

```
basic_string & boost::container::basic_string::operator +=(const basic_string & s)
```

Возвращает результат this->append с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1380–1381

```
1381 Возвращает this->append(s)
```

<a id="sym-1632989"></a>

## boost::container::basic_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1386 · function

```
basic_string & boost::container::basic_string::operator +=(BasicStringView<CharT,Traits> sv)
```

Возвращает результат this->append с аргументами sv. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1386–1389

```
1388 Возвращает this->append(sv)
```

<a id="sym-1632990"></a>

## boost::container::basic_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1394 · function

```
basic_string & boost::container::basic_string::operator +=(const CharT * s)
```

Возвращает результат this->append с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1394–1395

```
1395 Возвращает this->append(s)
```

<a id="sym-1632991"></a>

## boost::container::basic_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1400 · function

```
basic_string & boost::container::basic_string::operator +=(CharT c)
```

Границы Ctags · строки 1400–1401

```
1401 Вызывает this->push_back(c)
1401 Возвращает *this
```

<a id="sym-1632992"></a>

## boost::container::basic_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1406 · function

```
basic_string & boost::container::basic_string::operator +=(std::initializer_list<CharT> il)
```

Возвращает результат this->append с аргументами il. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1406–1409

```
1408 Возвращает this->append(il)
```

<a id="sym-1632993"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1415 · function

```
basic_string & boost::container::basic_string::append(const basic_string & s)
```

Границы Ctags · строки 1415–1416

```
1416 Возвращает this->append(s.begin(), s.end())
```

<a id="sym-1632994"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1421 · function

```
basic_string & boost::container::basic_string::append(BasicStringView<CharT,Traits> sv)
```

Границы Ctags · строки 1421–1422

```
1422 Возвращает this->append(sv.data(), sv.size())
```

<a id="sym-1632995"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1432 · function

```
basic_string & boost::container::basic_string::append(const basic_string & s,size_type pos,size_type n=npos)
```

Границы Ctags · строки 1432–1438

```
1434 Если (pos > s.size())
1435   Вызывает throw_out_of_range("basic_string::append out of range position")
1436 Возвращает this->append(s.begin() + pos, s.begin() + pos + dtl::min_value(n, s.size() - pos))
```

<a id="sym-1632996"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1450 · function

```
basic_string & boost::container::basic_string::append(const CharT * s,size_type n)
```

Границы Ctags · строки 1450–1451

```
1451 Возвращает this->append(s, s + difference_type(n))
```

<a id="sym-1632997"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1458 · function

```
basic_string & boost::container::basic_string::append(const CharT * s)
```

Границы Ctags · строки 1458–1459

```
1459 Возвращает this->append(s, s + Traits::length(s))
```

<a id="sym-1632998"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1464 · function

```
basic_string & boost::container::basic_string::append(size_type n,CharT c)
```

Границы Ctags · строки 1464–1465

```
1465 Возвращает this->append(cvalue_iterator(c, n), cvalue_iterator())
```

<a id="sym-1632999"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1473 · function

```
basic_string & boost::container::basic_string::append(InputIter first,InputIter last)
```

Границы Ctags · строки 1473–1474

```
1474 Вызывает this->insert(this->end(), first, last)
1474 Возвращает *this
```

<a id="sym-1633000"></a>

## boost::container::basic_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1479 · function

```
basic_string & boost::container::basic_string::append(std::initializer_list<CharT> il)
```

Границы Ctags · строки 1479–1482

```
1481 Возвращает this->append(il.begin(), il.size())
```

