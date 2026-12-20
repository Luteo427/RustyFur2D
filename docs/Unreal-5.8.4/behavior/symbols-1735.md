# Записи 1734001–1735000

[По модулям](README.md) · [Предыдущий том](symbols-1734.md) · [Следующий том](symbols-1736.md)

<a id="sym-1734001"></a>

## boost::ptr_container_detail::associative_ptr_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 151 · function

```
associative_ptr_container & boost::ptr_container_detail::associative_ptr_container::operator =(associative_ptr_container r)
```

Границы Ctags · строки 151–155

```
153 Вызывает this->swap( r )
154 Возвращает *this
```

<a id="sym-1734002"></a>

## boost::ptr_container_detail::associative_ptr_container::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 158 · function

```
key_compare boost::ptr_container_detail::associative_ptr_container::key_comp() const
```

AST · строки 158–161

```
160 Возвращает this->base().key_comp()
```

<a id="sym-1734003"></a>

## boost::ptr_container_detail::associative_ptr_container::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 163 · function

```
value_compare boost::ptr_container_detail::associative_ptr_container::value_comp() const
```

AST · строки 163–166

```
165 Возвращает this->base().value_comp()
```

<a id="sym-1734004"></a>

## boost::ptr_container_detail::associative_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 168 · function

```
iterator boost::ptr_container_detail::associative_ptr_container::erase(iterator before)
```

AST · строки 168–178

```
170 Вызывает BOOST_ASSERT( !this->empty() )
171 Вызывает BOOST_ASSERT( before != this->end() )
173 Вызывает this->remove( before )
174 Объявляет — iterator res( before );
175 Операция — ++res
176 Вызывает this->base().erase( before.base() )
177 Возвращает res
```

<a id="sym-1734005"></a>

## boost::ptr_container_detail::associative_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 180 · function

```
size_type boost::ptr_container_detail::associative_ptr_container::erase(const key_type & x)
```

AST · строки 180–188

```
182 Объявляет — iterator i( this->base().find( x ) );
184 Если ( i == this->end() )
185   Возвращает 0u
186 Вызывает this->remove( i )
187 Возвращает this->base().erase( x )
```

<a id="sym-1734006"></a>

## boost::ptr_container_detail::associative_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 190 · function

```
iterator boost::ptr_container_detail::associative_ptr_container::erase(iterator first,iterator last)
```

AST · строки 190–200

```
193 Объявляет — iterator res( last );
194 Если ( res != this->end() )
195   Операция — ++res
197 Вызывает this->remove( first, last )
198 Вызывает this->base().erase( first.base(), last.base() )
199 Возвращает res
```

<a id="sym-1734007"></a>

## boost::ptr_container_detail::associative_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 207 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_convertible<Range &,key_type &>,iterator>::type boost::ptr_container_detail::associative_ptr_container::erase(const Range & r)
```

AST · строки 207–210

```
209 Возвращает erase( boost::begin(r), boost::end(r) )
```

<a id="sym-1734008"></a>

## boost::ptr_container_detail::associative_ptr_container::multi_transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 217 · function

```
void boost::ptr_container_detail::associative_ptr_container::multi_transfer(BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator object,AssociatePtrCont & from)
```

AST · строки 217–225

```
220 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
221 Вызывает BOOST_ASSERT( !from.empty() && "Cannot transfer from empty container" )
223 Вызывает this->base().insert( *object.base() )
224 Вызывает from.base().erase( object.base() )
```

<a id="sym-1734009"></a>

## boost::ptr_container_detail::associative_ptr_container::multi_transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 228 · function

```
size_type boost::ptr_container_detail::associative_ptr_container::multi_transfer(BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator first,BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator last,AssociatePtrCont & from)
```

AST с фрагментами · строки 228–247

```
232 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
234 Объявляет — size_type res = 0;
235 Цикл — for( ; first != last; )
237   Вызывает BOOST_ASSERT( first != from.end() )
238   Вызывает this->base().insert( *first.base() )
239   Объявляет — BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator to_delete( first );
241   Операция — ++first
242   Вызывает from.base().erase( to_delete.base() )
243   Операция — ++res
246 Возвращает res
```

<a id="sym-1734010"></a>

## boost::ptr_container_detail::associative_ptr_container::single_transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 250 · function

```
bool boost::ptr_container_detail::associative_ptr_container::single_transfer(BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator object,AssociatePtrCont & from)
```

AST с фрагментами · строки 250–262

```
253 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
254 Вызывает BOOST_ASSERT( !from.empty() && "Cannot transfer from empty container" )
256 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator,bool> p = this->base().insert( *object.base() );
258 Если ( p.second )
259   Вызывает from.base().erase( object.base() )
261 Возвращает p.second
```

<a id="sym-1734011"></a>

## boost::ptr_container_detail::associative_ptr_container::single_transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 265 · function

```
size_type boost::ptr_container_detail::associative_ptr_container::single_transfer(BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator first,BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator last,AssociatePtrCont & from)
```

AST с фрагментами · строки 265–287

```
269 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
271 Объявляет — size_type res = 0;
272 Цикл — for( ; first != last; )
274   Вызывает BOOST_ASSERT( first != from.end() )
275   Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator,bool> p = this->base().insert( *first.base() );
277   Объявляет — BOOST_DEDUCED_TYPENAME AssociatePtrCont::iterator to_delete( first );
279   Операция — ++first
280   Если ( p.second )
282     Вызывает from.base().erase( to_delete.base() )
283     Операция — ++res
286 Возвращает res
```

<a id="sym-1734012"></a>

## boost::ptr_container_detail::associative_ptr_container::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 289 · function

```
reference boost::ptr_container_detail::associative_ptr_container::front()
```

AST · строки 289–294

```
291 Вызывает BOOST_ASSERT( !this->empty() )
292 Вызывает BOOST_ASSERT( *this->begin().base() != 0 )
293 Возвращает *this->begin()
```

<a id="sym-1734013"></a>

## boost::ptr_container_detail::associative_ptr_container::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 296 · function

```
const_reference boost::ptr_container_detail::associative_ptr_container::front() const
```

AST · строки 296–299

```
298 Возвращает const_cast<associative_ptr_container*>(this)->front()
```

<a id="sym-1734014"></a>

## boost::ptr_container_detail::associative_ptr_container::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 301 · function

```
reference boost::ptr_container_detail::associative_ptr_container::back()
```

AST · строки 301–306

```
303 Вызывает BOOST_ASSERT( !this->empty() )
304 Вызывает BOOST_ASSERT( *(--this->end()).base() != 0 )
305 Возвращает *--this->end()
```

<a id="sym-1734015"></a>

## boost::ptr_container_detail::associative_ptr_container::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 308 · function

```
const_reference boost::ptr_container_detail::associative_ptr_container::back() const
```

AST · строки 308–311

```
310 Возвращает const_cast<associative_ptr_container*>(this)->back()
```

<a id="sym-1734016"></a>

## boost::ptr_container_detail::associative_ptr_container::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 314 · function

```
hasher boost::ptr_container_detail::associative_ptr_container::hash_function() const
```

AST · строки 314–317

```
316 Возвращает this->base().hash_function()
```

<a id="sym-1734017"></a>

## boost::ptr_container_detail::associative_ptr_container::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 319 · function

```
key_equal boost::ptr_container_detail::associative_ptr_container::key_eq() const
```

AST · строки 319–322

```
321 Возвращает this->base().key_eq()
```

<a id="sym-1734018"></a>

## boost::ptr_container_detail::associative_ptr_container::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 324 · function

```
size_type boost::ptr_container_detail::associative_ptr_container::bucket_count() const
```

AST · строки 324–327

```
326 Возвращает this->base().bucket_count()
```

<a id="sym-1734019"></a>

## boost::ptr_container_detail::associative_ptr_container::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 329 · function

```
size_type boost::ptr_container_detail::associative_ptr_container::max_bucket_count() const
```

AST · строки 329–332

```
331 Возвращает this->base().max_bucket_count()
```

<a id="sym-1734020"></a>

## boost::ptr_container_detail::associative_ptr_container::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 334 · function

```
size_type boost::ptr_container_detail::associative_ptr_container::bucket_size(size_type n) const
```

AST · строки 334–337

```
336 Возвращает this->base().bucket_size( n )
```

<a id="sym-1734021"></a>

## boost::ptr_container_detail::associative_ptr_container::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 339 · function

```
float boost::ptr_container_detail::associative_ptr_container::load_factor() const
```

AST · строки 339–342

```
341 Возвращает this->base().load_factor()
```

<a id="sym-1734022"></a>

## boost::ptr_container_detail::associative_ptr_container::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 344 · function

```
float boost::ptr_container_detail::associative_ptr_container::max_load_factor() const
```

AST · строки 344–347

```
346 Возвращает this->base().max_load_factor()
```

<a id="sym-1734023"></a>

## boost::ptr_container_detail::associative_ptr_container::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 349 · function

```
void boost::ptr_container_detail::associative_ptr_container::max_load_factor(float factor)
```

AST · строки 349–352

```
351 Возвращает this->base().max_load_factor( factor )
```

<a id="sym-1734024"></a>

## boost::ptr_container_detail::associative_ptr_container::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 354 · function

```
void boost::ptr_container_detail::associative_ptr_container::rehash(size_type n)
```

AST · строки 354–357

```
356 Вызывает this->base().rehash( n )
```

<a id="sym-1734025"></a>

## boost::ptr_container_detail::associative_ptr_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 361 · function

```
iterator boost::ptr_container_detail::associative_ptr_container::begin()
```

Возвращает результат base_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает base_type::begin()
```

<a id="sym-1734026"></a>

## boost::ptr_container_detail::associative_ptr_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 366 · function

```
const_iterator boost::ptr_container_detail::associative_ptr_container::begin() const
```

Возвращает результат base_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает base_type::begin()
```

<a id="sym-1734027"></a>

## boost::ptr_container_detail::associative_ptr_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 371 · function

```
iterator boost::ptr_container_detail::associative_ptr_container::end()
```

Возвращает результат base_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает base_type::end()
```

<a id="sym-1734028"></a>

## boost::ptr_container_detail::associative_ptr_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 376 · function

```
const_iterator boost::ptr_container_detail::associative_ptr_container::end() const
```

Возвращает результат base_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает base_type::end()
```

<a id="sym-1734029"></a>

## boost::ptr_container_detail::associative_ptr_container::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 381 · function

```
const_iterator boost::ptr_container_detail::associative_ptr_container::cbegin() const
```

Возвращает результат base_type::cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает base_type::cbegin()
```

<a id="sym-1734030"></a>

## boost::ptr_container_detail::associative_ptr_container::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 386 · function

```
const_iterator boost::ptr_container_detail::associative_ptr_container::cend() const
```

Возвращает результат base_type::cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает base_type::cend()
```

<a id="sym-1734031"></a>

## boost::ptr_container_detail::associative_ptr_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 398 · function

```
local_iterator boost::ptr_container_detail::associative_ptr_container::begin(size_type n)
```

AST · строки 398–401

```
400 Возвращает local_iterator( this->base().begin( n ) )
```

<a id="sym-1734032"></a>

## boost::ptr_container_detail::associative_ptr_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 403 · function

```
const_local_iterator boost::ptr_container_detail::associative_ptr_container::begin(size_type n) const
```

AST · строки 403–406

```
405 Возвращает const_local_iterator( this->base().begin( n ) )
```

<a id="sym-1734033"></a>

## boost::ptr_container_detail::associative_ptr_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 408 · function

```
local_iterator boost::ptr_container_detail::associative_ptr_container::end(size_type n)
```

AST · строки 408–411

```
410 Возвращает local_iterator( this->base().end( n ) )
```

<a id="sym-1734034"></a>

## boost::ptr_container_detail::associative_ptr_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 413 · function

```
const_local_iterator boost::ptr_container_detail::associative_ptr_container::end(size_type n) const
```

AST · строки 413–416

```
415 Возвращает const_local_iterator( this->base().end( n ) )
```

<a id="sym-1734035"></a>

## boost::ptr_container_detail::associative_ptr_container::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 418 · function

```
const_local_iterator boost::ptr_container_detail::associative_ptr_container::cbegin(size_type n) const
```

AST · строки 418–421

```
420 Возвращает const_local_iterator( this->base().cbegin( n ) )
```

<a id="sym-1734036"></a>

## boost::ptr_container_detail::associative_ptr_container::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 423 · function

```
const_local_iterator boost::ptr_container_detail::associative_ptr_container::cend(size_type n)
```

AST · строки 423–426

```
425 Возвращает const_local_iterator( this->base().cend( n ) )
```

<a id="sym-1734037"></a>

## boost::ptr_container_detail::move_ptrs::ptr_container_detail::deleter_base::deleter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 26 · function

```
boost::ptr_container_detail::move_ptrs::ptr_container_detail::deleter_base::deleter_base(deleter d)
```

Выполняет присваивание delete_ из d. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в delete_ значение d
```

<a id="sym-1734038"></a>

## boost::ptr_container_detail::move_ptrs::ptr_container_detail::deleter_base::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 27 · function

```
void boost::ptr_container_detail::move_ptrs::ptr_container_detail::deleter_base::operator () (T * t) const
```

Передаёт управление delete_ с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает delete_(t)
```

<a id="sym-1734039"></a>

## boost::ptr_container_detail::move_ptrs::ptr_container_detail::scalar_deleter::scalar_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 38 · function

```
boost::ptr_container_detail::move_ptrs::ptr_container_detail::scalar_deleter::scalar_deleter()
```

AST · строки 38–38

```
38 Инициализирует — : base(do_delete)
38 Пустое тело функции.
```

<a id="sym-1734040"></a>

## boost::ptr_container_detail::move_ptrs::ptr_container_detail::scalar_deleter::do_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 39 · function

```
void boost::ptr_container_detail::move_ptrs::ptr_container_detail::scalar_deleter::do_delete(T * t)
```

Передаёт управление checked_delete с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает checked_delete(t)
```

<a id="sym-1734041"></a>

## boost::ptr_container_detail::move_ptrs::ptr_container_detail::array_deleter::array_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 48 · function

```
boost::ptr_container_detail::move_ptrs::ptr_container_detail::array_deleter::array_deleter()
```

AST · строки 48–48

```
48 Инициализирует — : base(do_delete)
48 Пустое тело функции.
```

<a id="sym-1734042"></a>

## boost::ptr_container_detail::move_ptrs::ptr_container_detail::array_deleter::do_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 49 · function

```
void boost::ptr_container_detail::move_ptrs::ptr_container_detail::array_deleter::do_delete(element_type * t)
```

Передаёт управление checked_array_delete с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает checked_array_delete(t)
```

<a id="sym-1734043"></a>

## boost::ptr_container_detail::move_ptrs::default_deleter::default_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 62 · function

```
boost::ptr_container_detail::move_ptrs::default_deleter::default_deleter()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1734044"></a>

## boost::ptr_container_detail::move_ptrs::default_deleter::default_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/default_deleter.hpp, строка 64 · function

```
boost::ptr_container_detail::move_ptrs::default_deleter::default_deleter(default_deleter<TT>)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1734045"></a>

## boost::ptr_container_detail::move_ptrs::is_array_convertible::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/is_convertible.hpp, строка 45 · prototype

```
boost::ptr_container_detail::move_ptrs::is_array_convertible::BOOST_STATIC_CONSTANT(bool,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734046"></a>

## boost::ptr_container_detail::ref_pair::ref_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 43 · function

```
boost::ptr_container_detail::ref_pair::ref_pair(const std::pair<F2,S2> & p)
```

AST · строки 43–45

```
44 Инициализирует — : first(p.first), second(static_cast<S>(p.second))
45 Пустое тело функции.
```

<a id="sym-1734047"></a>

## boost::ptr_container_detail::ref_pair::ref_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 48 · function

```
boost::ptr_container_detail::ref_pair::ref_pair(const RP * rp)
```

AST · строки 48–50

```
49 Инициализирует — : first(rp->first), second(rp->second)
50 Пустое тело функции.
```

<a id="sym-1734048"></a>

## boost::ptr_container_detail::ref_pair::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 52 · function

```
const ref_pair * boost::ptr_container_detail::ref_pair::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 52–55

```
54 Возвращает this
```

<a id="sym-1734049"></a>

## boost::ptr_container_detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 57 · function

```
bool boost::ptr_container_detail::operator ==(ref_pair l,ref_pair r)
```

AST · строки 57–61

```
59 Возвращает l.first == r.first && boost::equal_pointees( l.second, r.second )
```

<a id="sym-1734050"></a>

## boost::ptr_container_detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 63 · function

```
bool boost::ptr_container_detail::operator !=(ref_pair l,ref_pair r)
```

AST · строки 63–66

```
65 Возвращает !( l == r )
```

<a id="sym-1734051"></a>

## boost::ptr_container_detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 68 · function

```
bool boost::ptr_container_detail::operator <(ref_pair l,ref_pair r)
```

AST · строки 68–74

```
70 Если ( l.first == r.first )
71   Возвращает boost::less_pointees( l.second, r.second )
72 Иначе
73   Возвращает l.first < r.first
```

<a id="sym-1734052"></a>

## boost::ptr_container_detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 76 · function

```
bool boost::ptr_container_detail::operator >(ref_pair l,ref_pair r)
```

Результат определяет оператор < для левого операнда r и правого операнда l.

AST · строки 76–79

```
78 Возвращает r < l
```

<a id="sym-1734053"></a>

## boost::ptr_container_detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 81 · function

```
bool boost::ptr_container_detail::operator <=(ref_pair l,ref_pair r)
```

AST · строки 81–84

```
83 Возвращает !(r < l)
```

<a id="sym-1734054"></a>

## boost::ptr_container_detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 86 · function

```
bool boost::ptr_container_detail::operator >=(ref_pair l,ref_pair r)
```

AST · строки 86–89

```
88 Возвращает !(l < r)
```

<a id="sym-1734055"></a>

## boost::ptr_map_iterator::ptr_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 113 · function

```
boost::ptr_map_iterator::ptr_map_iterator()
```

AST · строки 113–114

```
113 Инициализирует — : base_type()
114 Пустое тело функции.
```

<a id="sym-1734056"></a>

## boost::ptr_map_iterator::ptr_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 116 · function

```
boost::ptr_map_iterator::ptr_map_iterator(const I & i)
```

AST · строки 116–117

```
116 Инициализирует — : base_type(i)
117 Пустое тело функции.
```

<a id="sym-1734057"></a>

## boost::ptr_map_iterator::ptr_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/map_iterator.hpp, строка 120 · function

```
boost::ptr_map_iterator::ptr_map_iterator(const ptr_map_iterator<I2,F2,S2> & r)
```

AST · строки 120–122

```
121 Инициализирует — : base_type(r.base())
122 Пустое тело функции.
```

<a id="sym-1734058"></a>

## boost::ptr_container_detail::move_ptrs::move_source::move_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/move.hpp, строка 23 · function

```
boost::ptr_container_detail::move_ptrs::move_source::move_source(Ptr & ptr)
```

AST · строки 23–23

```
23 Инициализирует — : ptr_(ptr)
23 Пустое тело функции.
```

<a id="sym-1734059"></a>

## boost::ptr_container_detail::move_ptrs::move_source::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/move.hpp, строка 24 · function

```
Ptr & boost::ptr_container_detail::move_ptrs::move_source::ptr() const
```

Границы Ctags · строки 24–24

```
24 Возвращает ptr_
```

<a id="sym-1734060"></a>

## boost::ptr_container_detail::move_ptrs::move_source::move_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/move.hpp, строка 27 · prototype

```
boost::ptr_container_detail::move_ptrs::move_source::move_source(const Ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734061"></a>

## boost::ptr_container_detail::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/move.hpp, строка 38 · function

```
move_ptrs::move_source<T> boost::ptr_container_detail::move(T & x)
```

AST · строки 38–39

```
39 Возвращает move_ptrs::move_source<T>(x)
```

<a id="sym-1734062"></a>

## boost::ptr_container_detail::dynamic_clone_deleter::dynamic_clone_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 62 · function

```
boost::ptr_container_detail::dynamic_clone_deleter::dynamic_clone_deleter()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1734063"></a>

## boost::ptr_container_detail::dynamic_clone_deleter::dynamic_clone_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 63 · function

```
boost::ptr_container_detail::dynamic_clone_deleter::dynamic_clone_deleter(Container & cont)
```

AST · строки 63–63

```
63 Инициализирует — : cont(&cont)
63 Пустое тело функции.
```

<a id="sym-1734064"></a>

## boost::ptr_container_detail::dynamic_clone_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 67 · function

```
void boost::ptr_container_detail::dynamic_clone_deleter::operator ()(const T * p) const
```

AST · строки 67–71

```
70 Вызывает cont->get_clone_allocator().deallocate_clone( p )
```

<a id="sym-1734065"></a>

## boost::ptr_container_detail::static_clone_deleter::static_clone_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 77 · function

```
boost::ptr_container_detail::static_clone_deleter::static_clone_deleter()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1734066"></a>

## boost::ptr_container_detail::static_clone_deleter::static_clone_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 79 · function

```
boost::ptr_container_detail::static_clone_deleter::static_clone_deleter(const Dummy &)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1734067"></a>

## boost::ptr_container_detail::static_clone_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 82 · function

```
void boost::ptr_container_detail::static_clone_deleter::operator ()(const T * p) const
```

Передаёт управление CloneAllocator::deallocate_clone с аргументами  p . Сам вызов записан как отдельная инструкция.

AST · строки 82–86

```
85 Вызывает CloneAllocator::deallocate_clone( p )
```

<a id="sym-1734068"></a>

## boost::ptr_container_detail::is_pointer_or_integral::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 92 · prototype

```
boost::ptr_container_detail::is_pointer_or_integral::BOOST_STATIC_CONSTANT(bool,value=is_pointer<T>::value||is_integral<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734069"></a>

## boost::ptr_container_detail::reversible_ptr_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 113 · prototype

```
boost::ptr_container_detail::reversible_ptr_container::BOOST_STATIC_CONSTANT(bool,allow_null=Config::allow_null)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734070"></a>

## boost::ptr_container_detail::reversible_ptr_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 114 · prototype

```
boost::ptr_container_detail::reversible_ptr_container::BOOST_STATIC_CONSTANT(bool,is_clone_allocator_empty=sizeof (CloneAllocator)<sizeof (void *))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734071"></a>

## boost::ptr_container_detail::reversible_ptr_container::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 124 · function

```
container_type & boost::ptr_container_detail::reversible_ptr_container::base()
```

Границы Ctags · строки 124–124

```
124 Возвращает c_
```

<a id="sym-1734072"></a>

## boost::ptr_container_detail::reversible_ptr_container::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 126 · function

```
const container_type & boost::ptr_container_detail::reversible_ptr_container::base() const
```

Границы Ctags · строки 126–126

```
126 Возвращает c_
```

<a id="sym-1734073"></a>

## boost::ptr_container_detail::reversible_ptr_container::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 168 · function

```
void boost::ptr_container_detail::reversible_ptr_container::copy(InputIterator first,InputIterator last)
```

AST · строки 168–171

```
170 Вызывает std::copy( first, last, begin() )
```

<a id="sym-1734074"></a>

## boost::ptr_container_detail::reversible_ptr_container::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 173 · function

```
void boost::ptr_container_detail::reversible_ptr_container::copy(const reversible_ptr_container & r)
```

AST · строки 173–176

```
175 Вызывает this->copy( r.begin(), r.end() )
```

<a id="sym-1734075"></a>

## boost::ptr_container_detail::reversible_ptr_container::copy_clones_and_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 178 · function

```
void boost::ptr_container_detail::reversible_ptr_container::copy_clones_and_release(scoped_deleter & sd)
```

AST · строки 178–183

```
180 Вызывает BOOST_ASSERT( size_type( std::distance( sd.begin(), sd.end() ) ) == c_.size() )
181 Вызывает std::copy( sd.begin(), sd.end(), c_.begin() )
182 Вызывает sd.release()
```

<a id="sym-1734076"></a>

## boost::ptr_container_detail::reversible_ptr_container::clone_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 186 · function

```
void boost::ptr_container_detail::reversible_ptr_container::clone_assign(ForwardIterator first,ForwardIterator last)
```

AST · строки 186–192

```
189 Вызывает BOOST_ASSERT( first != last )
190 Объявляет — scoped_deleter sd( *this, first, last );
191 Вызывает copy_clones_and_release( sd )
```

<a id="sym-1734077"></a>

## boost::ptr_container_detail::reversible_ptr_container::clone_back_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 195 · function

```
void boost::ptr_container_detail::reversible_ptr_container::clone_back_insert(ForwardIterator first,ForwardIterator last)
```

AST · строки 195–201

```
198 Вызывает BOOST_ASSERT( first != last )
199 Объявляет — scoped_deleter sd( *this, first, last );
200 Вызывает insert_clones_and_release( sd, end() )
```

<a id="sym-1734078"></a>

## boost::ptr_container_detail::reversible_ptr_container::remove_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 203 · function

```
void boost::ptr_container_detail::reversible_ptr_container::remove_all()
```

AST · строки 203–206

```
205 Вызывает this->remove( begin(), end() )
```

<a id="sym-1734079"></a>

## boost::ptr_container_detail::reversible_ptr_container::insert_clones_and_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 210 · function

```
void boost::ptr_container_detail::reversible_ptr_container::insert_clones_and_release(scoped_deleter & sd,iterator where)
```

AST · строки 210–220

```
217 Вызывает c_.insert( where.base(), sd.begin(), sd.end() )
219 Вызывает sd.release()
```

<a id="sym-1734080"></a>

## boost::ptr_container_detail::reversible_ptr_container::insert_clones_and_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 222 · function

```
void boost::ptr_container_detail::reversible_ptr_container::insert_clones_and_release(scoped_deleter & sd)
```

AST · строки 222–226

```
224 Вызывает c_.insert( sd.begin(), sd.end() )
225 Вызывает sd.release()
```

<a id="sym-1734081"></a>

## boost::ptr_container_detail::reversible_ptr_container::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 229 · function

```
void boost::ptr_container_detail::reversible_ptr_container::remove(U * ptr)
```

Передаёт управление this->deallocate_clone с аргументами  ptr . Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает this->deallocate_clone( ptr )
```

<a id="sym-1734082"></a>

## boost::ptr_container_detail::reversible_ptr_container::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 235 · function

```
void boost::ptr_container_detail::reversible_ptr_container::remove(I i)
```

AST · строки 235–238

```
237 Вызывает this->deallocate_clone( Config::get_const_pointer(i) )
```

<a id="sym-1734083"></a>

## boost::ptr_container_detail::reversible_ptr_container::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 241 · function

```
void boost::ptr_container_detail::reversible_ptr_container::remove(I first,I last)
```

AST · строки 241–245

```
243 Цикл — for( ; first != last; ++first )
244   Вызывает this->remove( first )
```

<a id="sym-1734084"></a>

## boost::ptr_container_detail::reversible_ptr_container::enforce_null_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 247 · function

```
void boost::ptr_container_detail::reversible_ptr_container::enforce_null_policy(const Ty_ * x,const char * msg)
```

AST · строки 247–254

```
249 Если ( !allow_null )
251   Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( 0 == x && "null not allowed", bad_pointer, msg )
```

<a id="sym-1734085"></a>

## boost::ptr_container_detail::reversible_ptr_container::null_policy_allocate_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 257 · function

```
Ty_ * boost::ptr_container_detail::reversible_ptr_container::null_policy_allocate_clone(const Ty_ * x)
```

AST · строки 257–275

```
259 Если ( allow_null )
261   Если ( x == 0 )
262     Возвращает 0
264 Иначе
266   Вызывает BOOST_ASSERT( x != 0 && "Cannot insert clone of null!" )
269 Объявляет — Ty_* res = this->get_clone_allocator().allocate_clone( *x );
270 Вызывает BOOST_ASSERT( typeid(*res) == typeid(*x) && "CloneAllocator::allocate_clone() does not clone the " "object properly. Check that new_clone() is implemented" " correctly" )
274 Возвращает res
```

<a id="sym-1734086"></a>

## boost::ptr_container_detail::reversible_ptr_container::null_policy_allocate_clone_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 278 · function

```
Ty_ * boost::ptr_container_detail::reversible_ptr_container::null_policy_allocate_clone_from_iterator(Iterator i)
```

AST · строки 278–281

```
280 Возвращает this->null_policy_allocate_clone(Config::get_const_pointer(i))
```

<a id="sym-1734087"></a>

## boost::ptr_container_detail::reversible_ptr_container::null_policy_deallocate_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 283 · function

```
void boost::ptr_container_detail::reversible_ptr_container::null_policy_deallocate_clone(const Ty_ * x)
```

AST · строки 283–292

```
285 Если ( allow_null )
287   Если ( x == 0 )
288     Завершает вызов без значения
291 Вызывает this->get_clone_allocator().deallocate_clone( x )
```

<a id="sym-1734088"></a>

## boost::ptr_container_detail::reversible_ptr_container::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 296 · function

```
ForwardIterator boost::ptr_container_detail::reversible_ptr_container::advance(ForwardIterator begin,size_type n)
```

AST · строки 296–301

```
298 Объявляет — ForwardIterator iter = begin;
299 Вызывает std::advance( iter, n )
300 Возвращает iter
```

<a id="sym-1734089"></a>

## boost::ptr_container_detail::reversible_ptr_container::constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 304 · function

```
void boost::ptr_container_detail::reversible_ptr_container::constructor_impl(I first,I last,std::input_iterator_tag)
```

AST · строки 304–311

```
306 Цикл с условием — while( first != last )
308   Вызывает insert( end(), this->allocate_clone_from_iterator(first) )
309   Операция — ++first
```

<a id="sym-1734090"></a>

## boost::ptr_container_detail::reversible_ptr_container::constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 314 · function

```
void boost::ptr_container_detail::reversible_ptr_container::constructor_impl(I first,I last,std::forward_iterator_tag)
```

AST · строки 314–319

```
316 Если ( first == last )
317   Завершает вызов без значения
318 Вызывает clone_back_insert( first, last )
```

<a id="sym-1734091"></a>

## boost::ptr_container_detail::reversible_ptr_container::associative_constructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 322 · function

```
void boost::ptr_container_detail::reversible_ptr_container::associative_constructor_impl(I first,I last)
```

AST · строки 322–329

```
324 Если ( first == last )
325   Завершает вызов без значения
327 Объявляет — scoped_deleter sd( *this, first, last );
328 Вызывает insert_clones_and_release( sd )
```

<a id="sym-1734092"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 332 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container()
```

AST · строки 332–333

```
333 Пустое тело функции.
```

<a id="sym-1734093"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 336 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(SizeType n,unordered_associative_container_tag)
```

AST · строки 336–338

```
337 Инициализирует — : c_( n )
338 Пустое тело функции.
```

<a id="sym-1734094"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 341 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(SizeType n,fixed_length_sequence_tag)
```

AST · строки 341–343

```
342 Инициализирует — : c_( n )
343 Пустое тело функции.
```

<a id="sym-1734095"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 346 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(SizeType n,const allocator_type & a,fixed_length_sequence_tag)
```

AST · строки 346–349

```
348 Инициализирует — : c_( n, a )
349 Пустое тело функции.
```

<a id="sym-1734096"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 351 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(const allocator_type & a)
```

AST · строки 351–353

```
352 Инициализирует — : c_( a )
353 Пустое тело функции.
```

<a id="sym-1734097"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 357 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(std::auto_ptr<PtrContainer> clone)
```

Передаёт управление swap с аргументами  *clone . Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает swap( *clone )
```

<a id="sym-1734098"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 364 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(std::unique_ptr<PtrContainer> clone)
```

Передаёт управление swap с аргументами  *clone . Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает swap( *clone )
```

<a id="sym-1734099"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 370 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(const reversible_ptr_container & r)
```

AST · строки 370–373

```
372 Вызывает constructor_impl( r.begin(), r.end(), std::forward_iterator_tag() )
```

<a id="sym-1734100"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 376 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(const reversible_ptr_container<C,V> & r)
```

AST · строки 376–379

```
378 Вызывает constructor_impl( r.begin(), r.end(), std::forward_iterator_tag() )
```

<a id="sym-1734101"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 383 · function

```
reversible_ptr_container & boost::ptr_container_detail::reversible_ptr_container::operator =(std::auto_ptr<PtrContainer> clone)
```

Границы Ctags · строки 383–387

```
385 Вызывает swap( *clone )
386 Возвращает *this
```

<a id="sym-1734102"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 391 · function

```
reversible_ptr_container & boost::ptr_container_detail::reversible_ptr_container::operator =(std::unique_ptr<PtrContainer> clone)
```

Границы Ctags · строки 391–395

```
393 Вызывает swap( *clone )
394 Возвращает *this
```

<a id="sym-1734103"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 398 · function

```
reversible_ptr_container & boost::ptr_container_detail::reversible_ptr_container::operator =(reversible_ptr_container r)
```

Границы Ctags · строки 398–402

```
400 Вызывает swap( r )
401 Возвращает *this
```

<a id="sym-1734104"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 407 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(InputIterator first,InputIterator last,const allocator_type & a=allocator_type ())
```

AST с фрагментами · строки 407–418

```
410 Инициализирует — : c_( a )
412 Вызывает constructor_impl( first, last, #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564)) #else BOOST_DEDUCED_TYPENAME #endif iterator_category<InputIterator>::type() )
```

<a id="sym-1734105"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 421 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(const Compare & comp,const allocator_type & a)
```

AST · строки 421–423

```
423 Инициализирует — : c_( comp, a )
423 Пустое тело функции.
```

<a id="sym-1734106"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 426 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(ForwardIterator first,ForwardIterator last,fixed_length_sequence_tag)
```

AST · строки 426–433

```
429 Инициализирует — : c_( std::distance(first,last) )
431 Вызывает constructor_impl( first, last, std::forward_iterator_tag() )
```

<a id="sym-1734107"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 436 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(SizeType n,InputIterator first,InputIterator last,fixed_length_sequence_tag)
```

AST с фрагментами · строки 436–448

```
440 Инициализирует — : c_( n )
442 Вызывает constructor_impl( first, last, #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x564)) #else BOOST_DEDUCED_TYPENAME #endif iterator_category<InputIterator>::type() )
```

<a id="sym-1734108"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 451 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(const Compare & comp,const allocator_type & a,associative_container_tag)
```

AST · строки 451–455

```
454 Инициализирует — : c_( comp, a )
455 Пустое тело функции.
```

<a id="sym-1734109"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 458 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(InputIterator first,InputIterator last,associative_container_tag)
```

Передаёт управление associative_constructor_impl с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 458–463

```
462 Вызывает associative_constructor_impl( first, last )
```

<a id="sym-1734110"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 466 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a,associative_container_tag)
```

AST · строки 466–474

```
471 Инициализирует — : c_( comp, a )
473 Вызывает associative_constructor_impl( first, last )
```

<a id="sym-1734111"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 476 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(size_type n)
```

AST · строки 476–477

```
477 Инициализирует — : c_( n )
477 Пустое тело функции.
```

<a id="sym-1734112"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 480 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(const Hash & h,const Pred & pred,const allocator_type & a)
```

AST · строки 480–483

```
483 Инициализирует — : c_( h, pred, a )
483 Пустое тело функции.
```

<a id="sym-1734113"></a>

## boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 486 · function

```
boost::ptr_container_detail::reversible_ptr_container::reversible_ptr_container(InputIterator first,InputIterator last,const Hash & h,const Pred & pred,const allocator_type & a)
```

AST · строки 486–494

```
491 Инициализирует — : c_( h, pred, a )
493 Вызывает associative_constructor_impl( first, last )
```

<a id="sym-1734114"></a>

## boost::ptr_container_detail::reversible_ptr_container::~reversible_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 497 · function

```
boost::ptr_container_detail::reversible_ptr_container::~reversible_ptr_container()
```

Передаёт управление remove_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает remove_all()
```

<a id="sym-1734115"></a>

## boost::ptr_container_detail::reversible_ptr_container::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 504 · function

```
allocator_type boost::ptr_container_detail::reversible_ptr_container::get_allocator() const
```

Возвращает результат c_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает c_.get_allocator()
```

<a id="sym-1734116"></a>

## boost::ptr_container_detail::reversible_ptr_container::get_clone_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 509 · function

```
clone_allocator_type & boost::ptr_container_detail::reversible_ptr_container::get_clone_allocator()
```

Границы Ctags · строки 509–512

```
511 Возвращает static_cast<clone_allocator_type&>(*this)
```

<a id="sym-1734117"></a>

## boost::ptr_container_detail::reversible_ptr_container::get_clone_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 514 · function

```
const clone_allocator_type & boost::ptr_container_detail::reversible_ptr_container::get_clone_allocator() const
```

Границы Ctags · строки 514–517

```
516 Возвращает static_cast<const clone_allocator_type&>(*this)
```

<a id="sym-1734118"></a>

## boost::ptr_container_detail::reversible_ptr_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 520 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::begin()
```

AST · строки 520–521

```
521 Возвращает iterator( c_.begin() )
```

<a id="sym-1734119"></a>

## boost::ptr_container_detail::reversible_ptr_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 522 · function

```
const_iterator boost::ptr_container_detail::reversible_ptr_container::begin() const
```

AST · строки 522–523

```
523 Возвращает const_iterator( c_.begin() )
```

<a id="sym-1734120"></a>

## boost::ptr_container_detail::reversible_ptr_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 524 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::end()
```

AST · строки 524–525

```
525 Возвращает iterator( c_.end() )
```

<a id="sym-1734121"></a>

## boost::ptr_container_detail::reversible_ptr_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 526 · function

```
const_iterator boost::ptr_container_detail::reversible_ptr_container::end() const
```

AST · строки 526–527

```
527 Возвращает const_iterator( c_.end() )
```

<a id="sym-1734122"></a>

## boost::ptr_container_detail::reversible_ptr_container::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 529 · function

```
reverse_iterator boost::ptr_container_detail::reversible_ptr_container::rbegin()
```

AST · строки 529–530

```
530 Возвращает reverse_iterator( this->end() )
```

<a id="sym-1734123"></a>

## boost::ptr_container_detail::reversible_ptr_container::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 531 · function

```
const_reverse_iterator boost::ptr_container_detail::reversible_ptr_container::rbegin() const
```

AST · строки 531–532

```
532 Возвращает const_reverse_iterator( this->end() )
```

<a id="sym-1734124"></a>

## boost::ptr_container_detail::reversible_ptr_container::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 533 · function

```
reverse_iterator boost::ptr_container_detail::reversible_ptr_container::rend()
```

AST · строки 533–534

```
534 Возвращает reverse_iterator( this->begin() )
```

<a id="sym-1734125"></a>

## boost::ptr_container_detail::reversible_ptr_container::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 535 · function

```
const_reverse_iterator boost::ptr_container_detail::reversible_ptr_container::rend() const
```

AST · строки 535–536

```
536 Возвращает const_reverse_iterator( this->begin() )
```

<a id="sym-1734126"></a>

## boost::ptr_container_detail::reversible_ptr_container::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 538 · function

```
const_iterator boost::ptr_container_detail::reversible_ptr_container::cbegin() const
```

AST · строки 538–539

```
539 Возвращает const_iterator( c_.begin() )
```

<a id="sym-1734127"></a>

## boost::ptr_container_detail::reversible_ptr_container::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 540 · function

```
const_iterator boost::ptr_container_detail::reversible_ptr_container::cend() const
```

AST · строки 540–541

```
541 Возвращает const_iterator( c_.end() )
```

<a id="sym-1734128"></a>

## boost::ptr_container_detail::reversible_ptr_container::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 543 · function

```
const_reverse_iterator boost::ptr_container_detail::reversible_ptr_container::crbegin() const
```

AST · строки 543–544

```
544 Возвращает const_reverse_iterator( this->end() )
```

<a id="sym-1734129"></a>

## boost::ptr_container_detail::reversible_ptr_container::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 545 · function

```
const_reverse_iterator boost::ptr_container_detail::reversible_ptr_container::crend() const
```

AST · строки 545–546

```
546 Возвращает const_reverse_iterator( this->begin() )
```

<a id="sym-1734130"></a>

## boost::ptr_container_detail::reversible_ptr_container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 548 · function

```
void boost::ptr_container_detail::reversible_ptr_container::swap(reversible_ptr_container & r)
```

AST · строки 548–552

```
550 Вызывает boost::core::invoke_swap( get_clone_allocator(), r.get_clone_allocator() )
551 Вызывает c_.swap( r.c_ )
```

<a id="sym-1734131"></a>

## boost::ptr_container_detail::reversible_ptr_container::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 554 · function

```
size_type boost::ptr_container_detail::reversible_ptr_container::size() const
```

Возвращает результат c_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает c_.size()
```

<a id="sym-1734132"></a>

## boost::ptr_container_detail::reversible_ptr_container::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 559 · function

```
size_type boost::ptr_container_detail::reversible_ptr_container::max_size() const
```

Возвращает результат c_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает c_.max_size()
```

<a id="sym-1734133"></a>

## boost::ptr_container_detail::reversible_ptr_container::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 564 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::empty() const
```

Возвращает результат c_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает c_.empty()
```

<a id="sym-1734134"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 571 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::operator ==(const reversible_ptr_container & r) const
```

AST · строки 571–577

```
573 Если ( size() != r.size() )
574   Возвращает false
575 Иначе
576   Возвращает std::equal( begin(), end(), r.begin() )
```

<a id="sym-1734135"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 579 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::operator !=(const reversible_ptr_container & r) const
```

AST · строки 579–582

```
581 Возвращает !(*this == r)
```

<a id="sym-1734136"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 584 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::operator <(const reversible_ptr_container & r) const
```

AST · строки 584–587

```
586 Возвращает std::lexicographical_compare( begin(), end(), r.begin(), r.end() )
```

<a id="sym-1734137"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 589 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::operator <=(const reversible_ptr_container & r) const
```

AST · строки 589–592

```
591 Возвращает !(r < *this)
```

<a id="sym-1734138"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 594 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::operator >(const reversible_ptr_container & r) const
```

AST · строки 594–597

```
596 Возвращает r < *this
```

<a id="sym-1734139"></a>

## boost::ptr_container_detail::reversible_ptr_container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 599 · function

```
bool boost::ptr_container_detail::reversible_ptr_container::operator >=(const reversible_ptr_container & r) const
```

AST · строки 599–602

```
601 Возвращает !(*this < r)
```

<a id="sym-1734140"></a>

## boost::ptr_container_detail::reversible_ptr_container::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 606 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::insert(iterator before,Ty_ * x)
```

AST · строки 606–614

```
608 Вызывает enforce_null_policy( x, "Null pointer in 'insert()'" )
610 Объявляет — auto_type ptr( x, *this );
611 Объявляет — iterator res( c_.insert( before.base(), x ) );
612 Вызывает ptr.release()
613 Возвращает res
```

<a id="sym-1734141"></a>

## boost::ptr_container_detail::reversible_ptr_container::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 618 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::insert(iterator before,std::auto_ptr<U> x)
```

AST · строки 618–621

```
620 Возвращает insert( before, x.release() )
```

<a id="sym-1734142"></a>

## boost::ptr_container_detail::reversible_ptr_container::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 625 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::insert(iterator before,std::unique_ptr<U> x)
```

AST · строки 625–628

```
627 Возвращает insert( before, x.release() )
```

<a id="sym-1734143"></a>

## boost::ptr_container_detail::reversible_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 631 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::erase(iterator x)
```

AST · строки 631–638

```
633 Вызывает BOOST_ASSERT( !empty() )
634 Вызывает BOOST_ASSERT( x != end() )
636 Вызывает remove( x )
637 Возвращает iterator( c_.erase( x.base() ) )
```

<a id="sym-1734144"></a>

## boost::ptr_container_detail::reversible_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 640 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::erase(iterator first,iterator last)
```

AST · строки 640–645

```
642 Вызывает remove( first, last )
643 Возвращает iterator( c_.erase( first.base(), last.base() ) )
```

<a id="sym-1734145"></a>

## boost::ptr_container_detail::reversible_ptr_container::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 648 · function

```
iterator boost::ptr_container_detail::reversible_ptr_container::erase(const Range & r)
```

AST · строки 648–651

```
650 Возвращает erase( boost::begin(r), boost::end(r) )
```

<a id="sym-1734146"></a>

## boost::ptr_container_detail::reversible_ptr_container::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 653 · function

```
void boost::ptr_container_detail::reversible_ptr_container::clear()
```

AST · строки 653–657

```
655 Вызывает remove_all()
656 Вызывает c_.clear()
```

<a id="sym-1734147"></a>

## boost::ptr_container_detail::reversible_ptr_container::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 661 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::release(iterator where)
```

AST · строки 661–671

```
663 Вызывает BOOST_ASSERT( where != end() )
665 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( empty(), bad_ptr_container_operation, "'release()' on empty container" )
668 Объявляет — auto_type ptr( Config::get_pointer(where), *this );
669 Вызывает c_.erase( where.base() )
670 Возвращает boost::ptr_container_detail::move( ptr )
```

<a id="sym-1734148"></a>

## boost::ptr_container_detail::reversible_ptr_container::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 673 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::replace(iterator where,Ty_ * x)
```

AST · строки 673–685

```
675 Вызывает BOOST_ASSERT( where != end() )
676 Вызывает enforce_null_policy( x, "Null pointer in 'replace()'" )
678 Объявляет — auto_type ptr( x, *this );
679 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( empty(), bad_ptr_container_operation, "'replace()' on empty container" )
682 Объявляет — auto_type old( Config::get_pointer(where), *this );
683 Записывает в const_cast<void*&>(*where.base()) значение ptr.release()
684 Возвращает boost::ptr_container_detail::move( old )
```

<a id="sym-1734149"></a>

## boost::ptr_container_detail::reversible_ptr_container::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 689 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::replace(iterator where,std::auto_ptr<U> x)
```

AST · строки 689–692

```
691 Возвращает replace( where, x.release() )
```

<a id="sym-1734150"></a>

## boost::ptr_container_detail::reversible_ptr_container::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 696 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::replace(iterator where,std::unique_ptr<U> x)
```

AST · строки 696–699

```
698 Возвращает replace( where, x.release() )
```

<a id="sym-1734151"></a>

## boost::ptr_container_detail::reversible_ptr_container::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 702 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::replace(size_type idx,Ty_ * x)
```

AST · строки 702–713

```
704 Вызывает enforce_null_policy( x, "Null pointer in 'replace()'" )
706 Объявляет — auto_type ptr( x, *this );
707 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( idx >= size(), bad_index, "'replace()' out of bounds" )
710 Объявляет — auto_type old( static_cast<Ty_*>(c_[idx]), *this );
711 Записывает в c_[idx] значение ptr.release()
712 Возвращает boost::ptr_container_detail::move( old )
```

<a id="sym-1734152"></a>

## boost::ptr_container_detail::reversible_ptr_container::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 717 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::replace(size_type idx,std::auto_ptr<U> x)
```

AST · строки 717–720

```
719 Возвращает replace( idx, x.release() )
```

<a id="sym-1734153"></a>

## boost::ptr_container_detail::reversible_ptr_container::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/reversible_ptr_container.hpp, строка 724 · function

```
auto_type boost::ptr_container_detail::reversible_ptr_container::replace(size_type idx,std::unique_ptr<U> x)
```

AST · строки 724–727

```
726 Возвращает replace( idx, x.release() )
```

<a id="sym-1734154"></a>

## boost::ptr_container_detail::scoped_deleter::scoped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 40 · function

```
boost::ptr_container_detail::scoped_deleter::scoped_deleter(Container & cont,T ** a,size_type size)
```

AST · строки 40–47

```
41 Инициализирует — : cont_(cont), ptrs_( a ), stored_( size ), released_( false )
46 Вызывает BOOST_ASSERT( a )
```

<a id="sym-1734155"></a>

## boost::ptr_container_detail::scoped_deleter::scoped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 49 · function

```
boost::ptr_container_detail::scoped_deleter::scoped_deleter(Container & cont,size_type size)
```

AST · строки 49–56

```
50 Инициализирует — : cont_(cont), ptrs_( new T*[size] ), stored_( 0 ), released_( false )
55 Вызывает BOOST_ASSERT( size > 0 )
```

<a id="sym-1734156"></a>

## boost::ptr_container_detail::scoped_deleter::scoped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 60 · function

```
boost::ptr_container_detail::scoped_deleter::scoped_deleter(Container & cont,size_type n,const T & x)
```

AST · строки 60–69

```
61 Инициализирует — : cont_(cont), ptrs_( new T*[n] ), stored_(0), released_( false )
66 Цикл — for( size_type i = 0; i != n; i++ )
67   Вызывает add( cont_.null_policy_allocate_clone( &x ) )
68 Вызывает BOOST_ASSERT( stored_ > 0 )
```

<a id="sym-1734157"></a>

## boost::ptr_container_detail::scoped_deleter::scoped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 74 · function

```
boost::ptr_container_detail::scoped_deleter::scoped_deleter(Container & cont,InputIterator first,InputIterator last)
```

AST · строки 74–83

```
75 Инициализирует — : cont_(cont), ptrs_( new T*[ std::distance(first,last) ] ), stored_(0), released_( false )
80 Цикл — for( ; first != last; ++first )
81   Вызывает add( cont_.null_policy_allocate_clone_from_iterator( first ) )
82 Вызывает BOOST_ASSERT( stored_ > 0 )
```

<a id="sym-1734158"></a>

## boost::ptr_container_detail::scoped_deleter::~scoped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 87 · function

```
boost::ptr_container_detail::scoped_deleter::~scoped_deleter()
```

AST · строки 87–94

```
89 Если ( !released_ )
91   Цикл — for( size_type i = 0u; i != stored_; ++i )
92     Вызывает cont_.null_policy_deallocate_clone( ptrs_[i] )
```

<a id="sym-1734159"></a>

## boost::ptr_container_detail::scoped_deleter::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 98 · function

```
void boost::ptr_container_detail::scoped_deleter::add(T * t)
```

AST · строки 98–103

```
100 Вызывает BOOST_ASSERT( ptrs_.get() != 0 )
101 Записывает в ptrs_[stored_] значение t
102 Операция — ++stored_
```

<a id="sym-1734160"></a>

## boost::ptr_container_detail::scoped_deleter::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 107 · function

```
void boost::ptr_container_detail::scoped_deleter::release()
```

Выполняет присваивание released_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в released_ значение true
```

<a id="sym-1734161"></a>

## boost::ptr_container_detail::scoped_deleter::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 114 · function

```
T ** boost::ptr_container_detail::scoped_deleter::begin()
```

AST · строки 114–118

```
116 Вызывает BOOST_ASSERT( ptrs_.get() != 0 )
117 Возвращает &ptrs_[0]
```

<a id="sym-1734162"></a>

## boost::ptr_container_detail::scoped_deleter::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/scoped_deleter.hpp, строка 122 · function

```
T ** boost::ptr_container_detail::scoped_deleter::end()
```

AST · строки 122–126

```
124 Вызывает BOOST_ASSERT( ptrs_.get() != 0 )
125 Возвращает &ptrs_[stored_]
```

<a id="sym-1734163"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_ptr_map_adapter.hpp, строка 20 · function

```
void boost::serialization::save(Archive & ar,const ptr_container_detail::ptr_map_adapter_base<T,VoidPtrMap,CloneAllocator,Ordered> & c,unsigned int)
```

AST с фрагментами · строки 20–35

```
22 Операция — typedef ptr_container_detail::ptr_map_adapter_base<T, VoidPtrMap, CloneAllocator,Ordered> container;
23 Операция — typedef BOOST_DEDUCED_TYPENAME container::const_iterator const_iterator;
25 Операция — ar << boost::serialization::make_nvp( ptr_container_detail::count(), ptr_container_detail::serialize_as_const(c.size()) )
28 Объявляет — const_iterator i = c.begin(), e = c.end();
29 Цикл — for(; i != e; ++i)
31   Операция — ar << boost::serialization::make_nvp( ptr_container_detail::first(), i->first )
32   Операция — ar << boost::serialization::make_nvp( ptr_container_detail::second(), ptr_container_detail::serialize_as_const(i->second) )
```

<a id="sym-1734164"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_ptr_map_adapter.hpp, строка 38 · function

```
void boost::serialization::load(Archive & ar,ptr_map_adapter<T,VoidPtrMap,CloneAllocator,Ordered> & c,unsigned int)
```

AST с фрагментами · строки 38–58

```
40 Операция — typedef ptr_map_adapter<T, VoidPtrMap, CloneAllocator,Ordered> container;
41 Операция — typedef BOOST_DEDUCED_TYPENAME container::key_type key_type;
42 Операция — typedef BOOST_DEDUCED_TYPENAME container::size_type size_type;
43 Операция — typedef BOOST_DEDUCED_TYPENAME container::iterator iterator;
45 Вызывает c.clear()
46 Объявляет — size_type n;
47 Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::count(), n )
49 Цикл — for(size_type i = 0u; i != n; ++i)
51   Объявляет — key_type key;
52   Объявляет — T* value;
53   Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::first(), key )
54   Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::second(), value )
55   Объявляет — std::pair<iterator, bool> p = c.insert(key, value);
56   Вызывает ar.reset_object_address(&p.first->first, &key)
```

<a id="sym-1734165"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_ptr_map_adapter.hpp, строка 61 · function

```
void boost::serialization::load(Archive & ar,ptr_multimap_adapter<T,VoidPtrMap,CloneAllocator,Ordered> & c,unsigned int)
```

AST с фрагментами · строки 61–81

```
63 Операция — typedef ptr_multimap_adapter<T, VoidPtrMap, CloneAllocator,Ordered> container;
64 Операция — typedef BOOST_DEDUCED_TYPENAME container::key_type key_type;
65 Операция — typedef BOOST_DEDUCED_TYPENAME container::size_type size_type;
66 Операция — typedef BOOST_DEDUCED_TYPENAME container::iterator iterator;
68 Вызывает c.clear()
69 Объявляет — size_type n;
70 Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::count(), n )
72 Цикл — for(size_type i = 0u; i != n; ++i)
74   Объявляет — key_type key;
75   Объявляет — T* value;
76   Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::first(), key )
77   Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::second(), value )
78   Объявляет — iterator p = c.insert(key, value);
79   Вызывает ar.reset_object_address(&p->first, &key)
```

<a id="sym-1734166"></a>

## boost::ptr_container_detail::save_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_reversible_cont.hpp, строка 20 · function

```
void boost::ptr_container_detail::save_helper(Archive & ar,const ptr_container_detail::reversible_ptr_container<Config,CloneAllocator> & c)
```

AST с фрагментами · строки 20–30

```
22 Операция — typedef ptr_container_detail::reversible_ptr_container<Config, CloneAllocator> container_type;
23 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::const_iterator const_iterator;
24 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::value_type value_type;
26 Объявляет — const_iterator i = c.begin(), e = c.end();
27 Цикл — for(; i != e; ++i)
28   Операция — ar << boost::serialization::make_nvp( ptr_container_detail::item(), ptr_container_detail::serialize_as_const(static_cast<value_type>(*i.base())))
```

<a id="sym-1734167"></a>

## boost::ptr_container_detail::load_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_reversible_cont.hpp, строка 33 · function

```
void boost::ptr_container_detail::load_helper(Archive & ar,ptr_container_detail::reversible_ptr_container<Config,CloneAllocator> & c,BOOST_DEDUCED_TYPENAME ptr_container_detail::reversible_ptr_container<Config,CloneAllocator>::size_type n)
```

AST с фрагментами · строки 33–55

```
36 Операция — typedef ptr_container_detail::reversible_ptr_container<Config, CloneAllocator> container_type;
37 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::size_type size_type;
38 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::value_type value_type;
44 Вызывает c.clear()
45 Цикл — for(size_type i = 0u; i != n; ++i)
51   Объявляет — value_type ptr;
52   Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::item(), ptr )
53   Вызывает c.insert(c.end(), ptr)
```

<a id="sym-1734168"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_reversible_cont.hpp, строка 63 · function

```
void boost::serialization::save(Archive & ar,const ptr_container_detail::reversible_ptr_container<Config,CloneAllocator> & c,unsigned int)
```

AST · строки 63–68

```
65 Операция — ar << boost::serialization::make_nvp( ptr_container_detail::count(), ptr_container_detail::serialize_as_const(c.size()) )
67 Вызывает ptr_container_detail::save_helper(ar, c)
```

<a id="sym-1734169"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_reversible_cont.hpp, строка 71 · function

```
void boost::serialization::load(Archive & ar,ptr_container_detail::reversible_ptr_container<Config,CloneAllocator> & c,unsigned int)
```

AST с фрагментами · строки 71–80

```
73 Операция — typedef ptr_container_detail::reversible_ptr_container<Config, CloneAllocator> container_type;
74 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::size_type size_type;
76 Объявляет — size_type n;
77 Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::count(), n )
78 Вызывает ptr_container_detail::load_helper(ar, c, n)
```

<a id="sym-1734170"></a>

## boost::ptr_container_detail::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_xml_names.hpp, строка 19 · function

```
const char * boost::ptr_container_detail::count()
```

AST · строки 19–19

```
19 Возвращает "count"
```

<a id="sym-1734171"></a>

## boost::ptr_container_detail::item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_xml_names.hpp, строка 20 · function

```
const char * boost::ptr_container_detail::item()
```

AST · строки 20–20

```
20 Возвращает "item"
```

<a id="sym-1734172"></a>

## boost::ptr_container_detail::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_xml_names.hpp, строка 21 · function

```
const char * boost::ptr_container_detail::first()
```

AST · строки 21–21

```
21 Возвращает "first"
```

<a id="sym-1734173"></a>

## boost::ptr_container_detail::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_xml_names.hpp, строка 22 · function

```
const char * boost::ptr_container_detail::second()
```

AST · строки 22–22

```
22 Возвращает "second"
```

<a id="sym-1734174"></a>

## boost::ptr_container_detail::serialize_as_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/serialize_xml_names.hpp, строка 25 · function

```
T const & boost::ptr_container_detail::serialize_as_const(T const & r)
```

Границы Ctags · строки 25–28

```
27 Возвращает r
```

<a id="sym-1734175"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 60 · function

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr()
```

AST · строки 60–60

```
60 Инициализирует — : impl_(0)
60 Пустое тело функции.
```

<a id="sym-1734176"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 62 · function

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr(const static_move_ptr & p)
```

AST · строки 62–66

```
63 Инициализирует — : impl_(p.get(), p.get_deleter())
65 Вызывает const_cast<static_move_ptr&>(p).release()
```

<a id="sym-1734177"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 69 · function

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr(const move_ptrs::move_source<static_move_ptr<T,Deleter>> & src)
```

AST · строки 69–76

```
73 Инициализирует — : impl_(src.ptr().get(), src.ptr().get_deleter())
75 Вызывает src.ptr().release()
```

<a id="sym-1734178"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 79 · function

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr(TT * tt,Deleter del)
```

AST · строки 79–81

```
80 Инициализирует — : impl_(tt, del)
81 Пустое тело функции.
```

<a id="sym-1734179"></a>

## boost::ptr_container_detail::static_move_ptr::~static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 85 · function

```
boost::ptr_container_detail::static_move_ptr::~static_move_ptr()
```

AST · строки 85–85

```
85 Если (ptr())
85   Вызывает get_deleter()(ptr())
```

<a id="sym-1734180"></a>

## boost::ptr_container_detail::static_move_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 89 · function

```
static_move_ptr & boost::ptr_container_detail::static_move_ptr::operator =(static_move_ptr rhs)
```

Границы Ctags · строки 89–93

```
91 Вызывает rhs.swap(*this)
92 Возвращает *this
```

<a id="sym-1734181"></a>

## boost::ptr_container_detail::static_move_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 97 · function

```
element_type * boost::ptr_container_detail::static_move_ptr::get() const
```

Возвращает результат ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает ptr()
```

<a id="sym-1734182"></a>

## boost::ptr_container_detail::static_move_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 99 · function

```
element_type & boost::ptr_container_detail::static_move_ptr::operator *()
```

Границы Ctags · строки 99–102

```
101 Возвращает *ptr()
```

<a id="sym-1734183"></a>

## boost::ptr_container_detail::static_move_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 104 · function

```
const element_type & boost::ptr_container_detail::static_move_ptr::operator *() const
```

Границы Ctags · строки 104–107

```
106 Возвращает *ptr()
```

<a id="sym-1734184"></a>

## boost::ptr_container_detail::static_move_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 109 · function

```
element_type * boost::ptr_container_detail::static_move_ptr::operator ->()
```

Возвращает результат ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает ptr()
```

<a id="sym-1734185"></a>

## boost::ptr_container_detail::static_move_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 114 · function

```
const element_type * boost::ptr_container_detail::static_move_ptr::operator ->() const
```

Возвращает результат ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает ptr()
```

<a id="sym-1734186"></a>

## boost::ptr_container_detail::static_move_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 120 · function

```
element_type * boost::ptr_container_detail::static_move_ptr::release()
```

AST · строки 120–125

```
122 Объявляет — element_type* result = ptr();
123 Вложенное определение — ptr() = 0;
124 Возвращает result
```

<a id="sym-1734187"></a>

## boost::ptr_container_detail::static_move_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 127 · function

```
void boost::ptr_container_detail::static_move_ptr::reset()
```

AST · строки 127–131

```
129 Если (ptr())
129   Вызывает get_deleter()(ptr())
130 Вложенное определение — ptr() = 0;
```

<a id="sym-1734188"></a>

## boost::ptr_container_detail::static_move_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 134 · function

```
void boost::ptr_container_detail::static_move_ptr::reset(TT * tt,Deleter dd)
```

AST · строки 134–137

```
136 Вызывает static_move_ptr(tt, dd).swap(*this)
```

<a id="sym-1734189"></a>

## boost::ptr_container_detail::static_move_ptr::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 139 · function

```
boost::ptr_container_detail::static_move_ptr::operator safe_bool() const
```

Границы Ctags · строки 139–139

```
139 Возвращает ptr() ? &safe_bool_helper::x : 0
```

<a id="sym-1734190"></a>

## boost::ptr_container_detail::static_move_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 141 · function

```
void boost::ptr_container_detail::static_move_ptr::swap(static_move_ptr & p)
```

Передаёт управление impl_.swap с аргументами p.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает impl_.swap(p.impl_)
```

<a id="sym-1734191"></a>

## boost::ptr_container_detail::static_move_ptr::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 143 · function

```
deleter_reference boost::ptr_container_detail::static_move_ptr::get_deleter()
```

Возвращает результат impl_.second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает impl_.second()
```

<a id="sym-1734192"></a>

## boost::ptr_container_detail::static_move_ptr::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 145 · function

```
deleter_const_reference boost::ptr_container_detail::static_move_ptr::get_deleter() const
```

Возвращает результат impl_.second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает impl_.second()
```

<a id="sym-1734193"></a>

## boost::ptr_container_detail::static_move_ptr::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 148 · function

```
void boost::ptr_container_detail::static_move_ptr::check(const static_move_ptr<TT,DD> &)
```

AST · строки 148–152

```
150 Операция — typedef move_ptrs::is_smart_ptr_convertible<TT, T> convertible;
151 Вызывает BOOST_STATIC_ASSERT(convertible::value)
```

<a id="sym-1734194"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 166 · prototype

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr(Ptr &,typename cant_move_from_const<Ptr>::type=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1735.md#sym-1734188)

<a id="sym-1734195"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 170 · prototype

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr(static_move_ptr &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1735.md#sym-1734188)

<a id="sym-1734196"></a>

## boost::ptr_container_detail::static_move_ptr::static_move_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 175 · prototype

```
boost::ptr_container_detail::static_move_ptr::static_move_ptr(static_move_ptr<TT,DD> &,typename move_ptrs::enable_if_convertible<TT,T,static_move_ptr &>::type::type * =0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1735.md#sym-1734188)

<a id="sym-1734197"></a>

## boost::ptr_container_detail::static_move_ptr::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 190 · function

```
impl_type::first_reference boost::ptr_container_detail::static_move_ptr::ptr()
```

Возвращает результат impl_.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает impl_.first()
```

<a id="sym-1734198"></a>

## boost::ptr_container_detail::static_move_ptr::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/static_move_ptr.hpp, строка 193 · function

```
impl_type::first_const_reference boost::ptr_container_detail::static_move_ptr::ptr() const
```

Возвращает результат impl_.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает impl_.first()
```

<a id="sym-1734199"></a>

## boost::void_ptr_iterator::void_ptr_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 47 · function

```
boost::void_ptr_iterator::void_ptr_iterator()
```

AST · строки 47–48

```
47 Инициализирует — : iter_()
48 Пустое тело функции.
```

<a id="sym-1734200"></a>

## boost::void_ptr_iterator::void_ptr_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 50 · function

```
boost::void_ptr_iterator::void_ptr_iterator(VoidIter r)
```

AST · строки 50–51

```
50 Инициализирует — : iter_(r)
51 Пустое тело функции.
```

<a id="sym-1734201"></a>

## boost::void_ptr_iterator::void_ptr_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 57 · function

```
boost::void_ptr_iterator::void_ptr_iterator(const void_ptr_iterator<MutableIterator,MutableT> & r)
```

Границы Ctags · строки 57–64

```
64 Пустое тело функции.
```

<a id="sym-1734202"></a>

## boost::void_ptr_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 66 · function

```
T & boost::void_ptr_iterator::operator *() const
```

Границы Ctags · строки 66–69

```
68 Возвращает *static_cast<T*>( *iter_ )
```

<a id="sym-1734203"></a>

## boost::void_ptr_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 71 · function

```
T * boost::void_ptr_iterator::operator ->() const
```

AST · строки 71–74

```
73 Возвращает static_cast<T*>( *iter_ )
```

<a id="sym-1734204"></a>

## boost::void_ptr_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 76 · function

```
void_ptr_iterator & boost::void_ptr_iterator::operator ++()
```

Границы Ctags · строки 76–80

```
78 Операция — ++iter_
79 Возвращает *this
```

<a id="sym-1734205"></a>

## boost::void_ptr_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 82 · function

```
void_ptr_iterator boost::void_ptr_iterator::operator ++(int)
```

AST · строки 82–87

```
84 Объявляет — void_ptr_iterator res = *this;
85 Операция — ++iter_
86 Возвращает res
```

<a id="sym-1734206"></a>

## boost::void_ptr_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 89 · function

```
void_ptr_iterator & boost::void_ptr_iterator::operator --()
```

Границы Ctags · строки 89–93

```
91 Операция — --iter_
92 Возвращает *this
```

<a id="sym-1734207"></a>

## boost::void_ptr_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 95 · function

```
void_ptr_iterator boost::void_ptr_iterator::operator --(int)
```

AST · строки 95–100

```
97 Объявляет — void_ptr_iterator res = *this;
98 Операция — --iter_
99 Возвращает res
```

<a id="sym-1734208"></a>

## boost::void_ptr_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 102 · function

```
void_ptr_iterator & boost::void_ptr_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 102–106

```
104 Обновляет iter_ операцией += с n
105 Возвращает *this
```

<a id="sym-1734209"></a>

## boost::void_ptr_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 108 · function

```
void_ptr_iterator & boost::void_ptr_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 108–112

```
110 Обновляет iter_ операцией -= с n
111 Возвращает *this
```

<a id="sym-1734210"></a>

## boost::void_ptr_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 114 · function

```
T & boost::void_ptr_iterator::operator [](difference_type n) const
```

Границы Ctags · строки 114–117

```
116 Возвращает *static_cast<T*>( *(iter_ + n) )
```

<a id="sym-1734211"></a>

## boost::void_ptr_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 119 · function

```
VoidIter boost::void_ptr_iterator::base() const
```

AST · строки 119–122

```
121 Возвращает iter_
```

<a id="sym-1734212"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 128 · function

```
void_ptr_iterator<VoidIter,T> boost::operator +(void_ptr_iterator<VoidIter,T> l,BOOST_DEDUCED_TYPENAME void_ptr_iterator<VoidIter,T>::difference_type n)
```

AST · строки 128–133

```
131 Обновляет l операцией += с n
132 Возвращает l
```

<a id="sym-1734213"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 137 · function

```
void_ptr_iterator<VoidIter,T> boost::operator +(BOOST_DEDUCED_TYPENAME void_ptr_iterator<VoidIter,T>::difference_type n,void_ptr_iterator<VoidIter,T> r)
```

AST · строки 137–143

```
141 Обновляет r операцией += с n
142 Возвращает r
```

<a id="sym-1734214"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 147 · function

```
void_ptr_iterator<VoidIter,T> boost::operator -(void_ptr_iterator<VoidIter,T> l,BOOST_DEDUCED_TYPENAME void_ptr_iterator<VoidIter,T>::difference_type n)
```

AST · строки 147–152

```
150 Обновляет l операцией -= с n
151 Возвращает l
```

<a id="sym-1734215"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 156 · function

```
void_ptr_iterator<VoidIter,T> boost::operator -(BOOST_DEDUCED_TYPENAME void_ptr_iterator<VoidIter,T>::difference_type n,void_ptr_iterator<VoidIter,T> r)
```

AST · строки 156–162

```
160 Обновляет r операцией -= с n
161 Возвращает r
```

<a id="sym-1734216"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 180 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,BOOST_DEDUCED_TYPENAME void_ptr_iterator<VoidIter,T>::difference_type>::type boost::operator -(void_ptr_iterator<VoidIter,T> l,void_ptr_iterator<VoidIterU,U> r)
```

AST · строки 180–185

```
184 Возвращает l.base() - r.base()
```

<a id="sym-1734217"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 194 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,bool>::type boost::operator ==(const void_ptr_iterator<VoidIterT,T> & l,const void_ptr_iterator<VoidIterU,U> & r)
```

AST · строки 194–198

```
197 Возвращает l.base() == r.base()
```

<a id="sym-1734218"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 207 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,bool>::type boost::operator !=(const void_ptr_iterator<VoidIterT,T> & l,const void_ptr_iterator<VoidIterU,U> & r)
```

AST · строки 207–211

```
210 Возвращает l.base() != r.base()
```

<a id="sym-1734219"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 220 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,bool>::type boost::operator <(const void_ptr_iterator<VoidIterT,T> & l,const void_ptr_iterator<VoidIterU,U> & r)
```

AST · строки 220–224

```
223 Возвращает l.base() < r.base()
```

<a id="sym-1734220"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 233 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,bool>::type boost::operator <=(const void_ptr_iterator<VoidIterT,T> & l,const void_ptr_iterator<VoidIterU,U> & r)
```

AST · строки 233–237

```
236 Возвращает l.base() <= r.base()
```

<a id="sym-1734221"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 246 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,bool>::type boost::operator >(const void_ptr_iterator<VoidIterT,T> & l,const void_ptr_iterator<VoidIterU,U> & r)
```

AST · строки 246–250

```
249 Возвращает l.base() > r.base()
```

<a id="sym-1734222"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/void_ptr_iterator.hpp, строка 259 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<ptr_container_detail::is_compatible<T,U>,bool>::type boost::operator >=(const void_ptr_iterator<VoidIterT,T> & l,const void_ptr_iterator<VoidIterU,U> & r)
```

AST · строки 259–263

```
262 Возвращает l.base() >= r.base()
```

<a id="sym-1734223"></a>

## boost::bad_ptr_container_operation::bad_ptr_container_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/exception.hpp, строка 27 · function

```
boost::bad_ptr_container_operation::bad_ptr_container_operation(const char * what)
```

AST · строки 27–28

```
27 Инициализирует — : what_( what )
28 Пустое тело функции.
```

<a id="sym-1734224"></a>

## boost::bad_ptr_container_operation::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/exception.hpp, строка 30 · function

```
const char * boost::bad_ptr_container_operation::what() const
```

AST · строки 30–33

```
32 Возвращает what_
```

<a id="sym-1734225"></a>

## boost::bad_index::bad_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/exception.hpp, строка 41 · function

```
boost::bad_index::bad_index(const char * what)
```

AST · строки 41–42

```
41 Инициализирует — : bad_ptr_container_operation( what )
42 Пустое тело функции.
```

<a id="sym-1734226"></a>

## boost::bad_pointer::bad_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/exception.hpp, строка 50 · function

```
boost::bad_pointer::bad_pointer()
```

AST · строки 50–51

```
50 Инициализирует — : bad_ptr_container_operation( "Null pointer not allowed in a pointer container!" )
51 Пустое тело функции.
```

<a id="sym-1734227"></a>

## boost::bad_pointer::bad_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/exception.hpp, строка 53 · function

```
boost::bad_pointer::bad_pointer(const char * text)
```

AST · строки 53–54

```
53 Инициализирует — : bad_ptr_container_operation( text )
54 Пустое тело функции.
```

<a id="sym-1734228"></a>

## boost::indirect_fun::indirect_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 56 · function

```
boost::indirect_fun::indirect_fun()
```

AST · строки 56–57

```
56 Инициализирует — : fun(Fun())
57 Пустое тело функции.
```

<a id="sym-1734229"></a>

## boost::indirect_fun::indirect_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 59 · function

```
boost::indirect_fun::indirect_fun(Fun f)
```

AST · строки 59–60

```
59 Инициализирует — : fun(f)
60 Пустое тело функции.
```

<a id="sym-1734230"></a>

## boost::indirect_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 68 · function

```
Result boost::indirect_fun::operator ()(const T & r) const
```

Возвращает результат fun с аргументами  *r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает fun( *r )
```

<a id="sym-1734231"></a>

## boost::indirect_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 80 · function

```
Result boost::indirect_fun::operator ()(const T & r,const U & r2) const
```

Возвращает результат fun с аргументами  *r, *r2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает fun( *r, *r2 )
```

<a id="sym-1734232"></a>

## boost::make_indirect_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 87 · function

```
indirect_fun<Fun> boost::make_indirect_fun(Fun f)
```

AST · строки 87–90

```
89 Возвращает indirect_fun<Fun>( f )
```

<a id="sym-1734233"></a>

## boost::void_ptr_indirect_fun::void_ptr_indirect_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 108 · function

```
boost::void_ptr_indirect_fun::void_ptr_indirect_fun()
```

AST · строки 108–109

```
108 Инициализирует — : fun(Fun())
109 Пустое тело функции.
```

<a id="sym-1734234"></a>

## boost::void_ptr_indirect_fun::void_ptr_indirect_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 111 · function

```
boost::void_ptr_indirect_fun::void_ptr_indirect_fun(Fun f)
```

AST · строки 111–112

```
111 Инициализирует — : fun(f)
112 Пустое тело функции.
```

<a id="sym-1734235"></a>

## boost::void_ptr_indirect_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 121 · function

```
Result boost::void_ptr_indirect_fun::operator ()(const Void * r) const
```

AST · строки 121–126

```
123 Вызывает BOOST_STATIC_ASSERT(boost::is_void<Void>::value)
124 Вызывает BOOST_ASSERT( r != 0 )
125 Возвращает fun( * static_cast<const Arg1*>( r ) )
```

<a id="sym-1734236"></a>

## boost::void_ptr_indirect_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 135 · function

```
Result boost::void_ptr_indirect_fun::operator ()(const Void * l,const Void * r) const
```

AST · строки 135–140

```
137 Вызывает BOOST_STATIC_ASSERT(boost::is_void<Void>::value)
138 Вызывает BOOST_ASSERT( l != 0 && r != 0 )
139 Возвращает fun( * static_cast<const Arg1*>( l ), * static_cast<const Arg2*>( r ) )
```

<a id="sym-1734237"></a>

## boost::make_void_ptr_indirect_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/indirect_fun.hpp, строка 144 · function

```
void_ptr_indirect_fun<Fun,Arg> boost::make_void_ptr_indirect_fun(Fun f)
```

AST · строки 144–147

```
146 Возвращает void_ptr_indirect_fun<Fun,Arg>( f )
```

<a id="sym-1734238"></a>

## boost::ptr_container_detail::is_nullable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/nullable.hpp, строка 38 · prototype

```
type_traits::yes_type boost::ptr_container_detail::is_nullable(const nullable<T> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734239"></a>

## boost::ptr_container_detail::is_nullable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/nullable.hpp, строка 40 · prototype

```
type_traits::no_type boost::ptr_container_detail::is_nullable(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734240"></a>

## boost::is_nullable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/nullable.hpp, строка 47 · prototype

```
boost::is_nullable::BOOST_STATIC_CONSTANT(T *,var)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734241"></a>

## boost::is_nullable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/nullable.hpp, строка 55 · prototype

```
boost::is_nullable::BOOST_STATIC_CONSTANT(bool,value=sizeof (ptr_container_detail::is_nullable (var))==sizeof (type_traits::yes_type))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734242"></a>

## boost::ptr_container_detail::ptr_array_impl::ptr_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 45 · function

```
boost::ptr_container_detail::ptr_array_impl::ptr_array_impl(Allocator=Allocator ())
```

Передаёт управление this->assign с аргументами  0 . Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает this->assign( 0 )
```

<a id="sym-1734243"></a>

## boost::ptr_container_detail::ptr_array_impl::ptr_array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 50 · function

```
boost::ptr_container_detail::ptr_array_impl::ptr_array_impl(size_t,T *,Allocator=Allocator ())
```

Передаёт управление this->assign с аргументами  0 . Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает this->assign( 0 )
```

<a id="sym-1734244"></a>

## boost::ptr_array::ptr_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 91 · function

```
boost::ptr_array::ptr_array()
```

AST · строки 91–92

```
91 Инициализирует — : base_class()
92 Пустое тело функции.
```

<a id="sym-1734245"></a>

## boost::ptr_array::ptr_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 94 · function

```
boost::ptr_array::ptr_array(const ptr_array & r)
```

AST · строки 94–100

```
96 Объявляет — size_t i = 0;
97 Цикл — for( ; i != N; ++i )
98   Записывает в this->base()[i] значение this->null_policy_allocate_clone( static_cast<const U*>( &r[i] ) )
```

<a id="sym-1734246"></a>

## boost::ptr_array::ptr_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 103 · function

```
boost::ptr_array::ptr_array(const ptr_array<U,N> & r)
```

AST · строки 103–109

```
105 Объявляет — size_t i = 0;
106 Цикл — for( ; i != N; ++i )
107   Записывает в this->base()[i] значение this->null_policy_allocate_clone( static_cast<const T*>( &r[i] ) )
```

<a id="sym-1734247"></a>

## boost::ptr_array::ptr_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 112 · function

```
boost::ptr_array::ptr_array(std::auto_ptr<this_type> r)
```

AST · строки 112–113

```
113 Инициализирует — : base_class( r )
113 Пустое тело функции.
```

<a id="sym-1734248"></a>

## boost::ptr_array::ptr_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 116 · function

```
boost::ptr_array::ptr_array(std::unique_ptr<this_type> r)
```

AST · строки 116–117

```
117 Инициализирует — : base_class( std::move( r ) )
117 Пустое тело функции.
```

<a id="sym-1734249"></a>

## boost::ptr_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 120 · function

```
ptr_array & boost::ptr_array::operator =(ptr_array r)
```

Границы Ctags · строки 120–124

```
122 Вызывает this->swap( r )
123 Возвращает *this
```

<a id="sym-1734250"></a>

## boost::ptr_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 127 · function

```
ptr_array & boost::ptr_array::operator =(std::auto_ptr<this_type> r)
```

Границы Ctags · строки 127–131

```
129 Вызывает base_class::operator=(r)
130 Возвращает *this
```

<a id="sym-1734251"></a>

## boost::ptr_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 134 · function

```
ptr_array & boost::ptr_array::operator =(std::unique_ptr<this_type> r)
```

Границы Ctags · строки 134–138

```
136 Вызывает base_class::operator=(std::move(r))
137 Возвращает *this
```

<a id="sym-1734252"></a>

## boost::ptr_array::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 142 · function

```
std::auto_ptr<this_type> boost::ptr_array::release()
```

AST · строки 142–147

```
144 Объявляет — std::auto_ptr<this_type> ptr( new this_type );
145 Вызывает this->swap( *ptr )
146 Возвращает ptr
```

<a id="sym-1734253"></a>

## boost::ptr_array::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 149 · function

```
std::auto_ptr<this_type> boost::ptr_array::clone() const
```

AST · строки 149–154

```
151 Объявляет — std::auto_ptr<this_type> pa( new this_type );
152 Вызывает clone_array_elements( *pa )
153 Возвращает pa
```

<a id="sym-1734254"></a>

## boost::ptr_array::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 156 · function

```
std::unique_ptr<this_type> boost::ptr_array::release()
```

AST · строки 156–161

```
158 Объявляет — std::unique_ptr<this_type> ptr( new this_type );
159 Вызывает this->swap( *ptr )
160 Возвращает ptr
```

<a id="sym-1734255"></a>

## boost::ptr_array::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 163 · function

```
std::unique_ptr<this_type> boost::ptr_array::clone() const
```

AST · строки 163–168

```
165 Объявляет — std::unique_ptr<this_type> pa( new this_type );
166 Вызывает clone_array_elements( *pa )
167 Возвращает pa
```

<a id="sym-1734256"></a>

## boost::ptr_array::clone_array_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 171 · function

```
void boost::ptr_array::clone_array_elements(this_type & pa) const
```

AST · строки 171–178

```
173 Цикл — for( size_t i = 0; i != N; ++i )
175   Если ( !this->is_null(i) )
176     Вызывает pa.replace( i, pa.null_policy_allocate_clone( &(*this)[i] ) )
```

<a id="sym-1734257"></a>

## boost::ptr_array::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 193 · function

```
auto_type boost::ptr_array::replace(U * r)
```

AST · строки 193–201

```
195 Вызывает BOOST_STATIC_ASSERT( idx < N )
197 Вызывает this->enforce_null_policy( r, "Null pointer in 'ptr_array::replace()'" )
198 Объявляет — auto_type res( static_cast<U*>(this->base()[idx]), *this );
199 Записывает в this->base()[idx] значение r
200 Возвращает boost::ptr_container::move(res)
```

<a id="sym-1734258"></a>

## boost::ptr_array::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 205 · function

```
auto_type boost::ptr_array::replace(std::auto_ptr<V> r)
```

AST · строки 205–208

```
207 Возвращает replace<idx>( r.release() )
```

<a id="sym-1734259"></a>

## boost::ptr_array::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 212 · function

```
auto_type boost::ptr_array::replace(std::unique_ptr<V> r)
```

AST · строки 212–215

```
214 Возвращает replace<idx>( r.release() )
```

<a id="sym-1734260"></a>

## boost::ptr_array::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 218 · function

```
auto_type boost::ptr_array::replace(size_t idx,U * r)
```

AST · строки 218–229

```
220 Вызывает this->enforce_null_policy( r, "Null pointer in 'ptr_array::replace()'" )
222 Объявляет — auto_type ptr( r, *this );
223 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( idx >= N, bad_index, "'replace()' aout of bounds" )
226 Объявляет — auto_type res( static_cast<U*>(this->base()[idx]), *this );
227 Записывает в this->base()[idx] значение ptr.release()
228 Возвращает boost::ptr_container::move(res)
```

<a id="sym-1734261"></a>

## boost::ptr_array::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 233 · function

```
auto_type boost::ptr_array::replace(size_t idx,std::auto_ptr<V> r)
```

AST · строки 233–236

```
235 Возвращает replace( idx, r.release() )
```

<a id="sym-1734262"></a>

## boost::ptr_array::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 240 · function

```
auto_type boost::ptr_array::replace(size_t idx,std::unique_ptr<V> r)
```

AST · строки 240–243

```
242 Возвращает replace( idx, r.release() )
```

<a id="sym-1734263"></a>

## boost::ptr_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 249 · function

```
T & boost::ptr_array::at()
```

Границы Ctags · строки 249–253

```
251 Вызывает BOOST_STATIC_ASSERT( idx < N )
252 Возвращает (*this)[idx]
```

<a id="sym-1734264"></a>

## boost::ptr_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 256 · function

```
const T & boost::ptr_array::at() const
```

Границы Ctags · строки 256–260

```
258 Вызывает BOOST_STATIC_ASSERT( idx < N )
259 Возвращает (*this)[idx]
```

<a id="sym-1734265"></a>

## boost::ptr_array::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 262 · function

```
bool boost::ptr_array::is_null(size_t idx) const
```

Возвращает результат base_class::is_null с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает base_class::is_null(idx)
```

<a id="sym-1734266"></a>

## boost::ptr_array::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 268 · function

```
bool boost::ptr_array::is_null() const
```

AST · строки 268–272

```
270 Вызывает BOOST_STATIC_ASSERT( idx < N )
271 Возвращает this->base()[idx] == 0
```

<a id="sym-1734267"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 279 · function

```
ptr_array<T,size,CA> * boost::new_clone(const ptr_array<T,size,CA> & r)
```

AST · строки 279–282

```
281 Возвращает r.clone().release()
```

<a id="sym-1734268"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_array.hpp, строка 288 · function

```
void boost::swap(ptr_array<T,size,CA> & l,ptr_array<T,size,CA> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает l.swap(r)
```

<a id="sym-1734269"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 67 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer()
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1734270"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 70 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer(capacity_type n)
```

AST · строки 70–72

```
71 Инициализирует — : base_type( n, ptr_container_detail::fixed_length_sequence_tag() )
72 Пустое тело функции.
```

<a id="sym-1734271"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 74 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer(capacity_type n,const allocator_type & alloc)
```

AST · строки 74–77

```
76 Инициализирует — : base_type( n, alloc, ptr_container_detail::fixed_length_sequence_tag() )
77 Пустое тело функции.
```

<a id="sym-1734272"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 80 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer(ForwardIterator first,ForwardIterator last)
```

AST · строки 80–82

```
81 Инициализирует — : base_type( first, last, ptr_container_detail::fixed_length_sequence_tag() )
82 Пустое тело функции.
```

<a id="sym-1734273"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 85 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer(capacity_type n,InputIterator first,InputIterator last)
```

AST · строки 85–87

```
86 Инициализирует — : base_type( n, first, last, ptr_container_detail::fixed_length_sequence_tag() )
87 Пустое тело функции.
```

<a id="sym-1734274"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 89 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer(const ptr_circular_buffer & r)
```

AST · строки 89–92

```
90 Инициализирует — : base_type( r.size(), r.begin(), r.end(), ptr_container_detail::fixed_length_sequence_tag() )
92 Пустое тело функции.
```

<a id="sym-1734275"></a>

## boost::ptr_circular_buffer::ptr_circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 95 · function

```
boost::ptr_circular_buffer::ptr_circular_buffer(const ptr_circular_buffer<U> & r)
```

AST · строки 95–98

```
96 Инициализирует — : base_type( r.size(), r.begin(), r.end(), ptr_container_detail::fixed_length_sequence_tag() )
98 Пустое тело функции.
```

<a id="sym-1734276"></a>

## boost::ptr_circular_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 100 · function

```
ptr_circular_buffer & boost::ptr_circular_buffer::operator =(ptr_circular_buffer r)
```

Границы Ctags · строки 100–104

```
102 Вызывает this->swap( r )
103 Возвращает *this
```

<a id="sym-1734277"></a>

## boost::ptr_circular_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 110 · function

```
allocator_type & boost::ptr_circular_buffer::get_allocator()
```

Границы Ctags · строки 110–113

```
112 Возвращает this->base().get_allocator()
```

<a id="sym-1734278"></a>

## boost::ptr_circular_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 115 · function

```
allocator_type boost::ptr_circular_buffer::get_allocator() const
```

AST · строки 115–118

```
117 Возвращает this->base().get_allocator()
```

<a id="sym-1734279"></a>

## boost::ptr_circular_buffer::array_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 121 · function

```
array_range boost::ptr_circular_buffer::array_one()
```

AST · строки 121–125

```
123 Объявляет — typename circular_buffer_type::array_range r = this->base().array_one();
124 Возвращает array_range( reinterpret_cast<pointer>(r.first), r.second )
```

<a id="sym-1734280"></a>

## boost::ptr_circular_buffer::array_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 127 · function

```
const_array_range boost::ptr_circular_buffer::array_one() const
```

AST · строки 127–131

```
129 Объявляет — typename circular_buffer_type::const_array_range r = this->base().array_one();
130 Возвращает const_array_range( reinterpret_cast<const_pointer>(r.first), r.second )
```

<a id="sym-1734281"></a>

## boost::ptr_circular_buffer::array_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 133 · function

```
array_range boost::ptr_circular_buffer::array_two()
```

AST · строки 133–137

```
135 Объявляет — typename circular_buffer_type::array_range r = this->base().array_two();
136 Возвращает array_range( reinterpret_cast<pointer>(r.first), r.second )
```

<a id="sym-1734282"></a>

## boost::ptr_circular_buffer::array_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 139 · function

```
const_array_range boost::ptr_circular_buffer::array_two() const
```

AST · строки 139–143

```
141 Объявляет — typename circular_buffer_type::const_array_range r = this->base().array_two();
142 Возвращает const_array_range( reinterpret_cast<const_pointer>(r.first), r.second )
```

<a id="sym-1734283"></a>

## boost::ptr_circular_buffer::linearize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 145 · function

```
pointer boost::ptr_circular_buffer::linearize()
```

AST · строки 145–148

```
147 Возвращает reinterpret_cast<pointer>(this->base().linearize())
```

<a id="sym-1734284"></a>

## boost::ptr_circular_buffer::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 150 · function

```
bool boost::ptr_circular_buffer::full() const
```

AST · строки 150–153

```
152 Возвращает this->base().full()
```

<a id="sym-1734285"></a>

## boost::ptr_circular_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 155 · function

```
size_type boost::ptr_circular_buffer::reserve() const
```

AST · строки 155–158

```
157 Возвращает this->base().reserve()
```

<a id="sym-1734286"></a>

## boost::ptr_circular_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 160 · function

```
void boost::ptr_circular_buffer::reserve(size_type n)
```

AST · строки 160–164

```
162 Если ( capacity() < n )
163   Вызывает set_capacity( n )
```

<a id="sym-1734287"></a>

## boost::ptr_circular_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 166 · function

```
capacity_type boost::ptr_circular_buffer::capacity() const
```

AST · строки 166–169

```
168 Возвращает this->base().capacity()
```

<a id="sym-1734288"></a>

## boost::ptr_circular_buffer::set_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 171 · function

```
void boost::ptr_circular_buffer::set_capacity(capacity_type new_capacity)
```

AST · строки 171–178

```
173 Если ( this->size() > new_capacity )
175   Вызывает this->erase( this->begin() + new_capacity, this->end() )
177 Вызывает this->base().set_capacity( new_capacity )
```

<a id="sym-1734289"></a>

## boost::ptr_circular_buffer::rset_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 180 · function

```
void boost::ptr_circular_buffer::rset_capacity(capacity_type new_capacity)
```

AST · строки 180–188

```
182 Если ( this->size() > new_capacity )
184   Вызывает this->erase( this->begin(), this->begin() + (this->size()-new_capacity) )
187 Вызывает this->base().rset_capacity( new_capacity )
```

<a id="sym-1734290"></a>

## boost::ptr_circular_buffer::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 190 · function

```
void boost::ptr_circular_buffer::resize(size_type size)
```

AST с фрагментами · строки 190–205

```
192 Объявляет — size_type old_size = this->size();
193 Если ( old_size > size )
195   Вызывает this->erase( boost::next( this->begin(), size ), this->end() )
197 Иначе
197   Если ( size > old_size )
199     Цикл — for( ; old_size != size; ++old_size )
200       Вызывает this->push_back( new BOOST_DEDUCED_TYPENAME boost::remove_pointer<value_type>::type() )
204 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734291"></a>

## boost::ptr_circular_buffer::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 207 · function

```
void boost::ptr_circular_buffer::resize(size_type size,value_type to_clone)
```

AST · строки 207–221

```
209 Объявляет — size_type old_size = this->size();
210 Если ( old_size > size )
212   Вызывает this->erase( boost::next( this->begin(), size ), this->end() )
214 Иначе
214   Если ( size > old_size )
216     Цикл — for( ; old_size != size; ++old_size )
217       Вызывает this->push_back( this->null_policy_allocate_clone( to_clone ) )
220 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734292"></a>

## boost::ptr_circular_buffer::rresize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 223 · function

```
void boost::ptr_circular_buffer::rresize(size_type size)
```

AST с фрагментами · строки 223–239

```
225 Объявляет — size_type old_size = this->size();
226 Если ( old_size > size )
228   Вызывает this->erase( this->begin(), boost::next( this->begin(), old_size - size ) )
231 Иначе
231   Если ( size > old_size )
233     Цикл — for( ; old_size != size; ++old_size )
234       Вызывает this->push_front( new BOOST_DEDUCED_TYPENAME boost::remove_pointer<value_type>::type() )
238 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734293"></a>

## boost::ptr_circular_buffer::rresize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 241 · function

```
void boost::ptr_circular_buffer::rresize(size_type size,value_type to_clone)
```

AST · строки 241–256

```
243 Объявляет — size_type old_size = this->size();
244 Если ( old_size > size )
246   Вызывает this->erase( this->begin(), boost::next( this->begin(), old_size - size ) )
249 Иначе
249   Если ( size > old_size )
251     Цикл — for( ; old_size != size; ++old_size )
252       Вызывает this->push_front( this->null_policy_allocate_clone( to_clone ) )
255 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734294"></a>

## boost::ptr_circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 259 · function

```
void boost::ptr_circular_buffer::assign(InputIterator first,InputIterator last)
```

AST · строки 259–263

```
261 Объявляет — ptr_circular_buffer temp( first, last );
262 Вызывает this->swap( temp )
```

<a id="sym-1734295"></a>

## boost::ptr_circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 266 · function

```
void boost::ptr_circular_buffer::assign(const Range & r)
```

AST · строки 266–269

```
268 Вызывает assign( boost::begin(r), boost::end(r ) )
```

<a id="sym-1734296"></a>

## boost::ptr_circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 271 · function

```
void boost::ptr_circular_buffer::assign(size_type n,value_type to_clone)
```

AST · строки 271–277

```
273 Объявляет — ptr_circular_buffer temp( n );
274 Цикл — for( size_type i = 0u; i != n; ++i )
275   Вызывает temp.push_back( temp.null_policy_allocate_clone( to_clone ) )
276 Вызывает this->swap( temp )
```

<a id="sym-1734297"></a>

## boost::ptr_circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 279 · function

```
void boost::ptr_circular_buffer::assign(capacity_type capacity,size_type n,value_type to_clone)
```

AST · строки 279–283

```
282 Вызывает this->assign( (std::min)(n,capacity), to_clone )
```

<a id="sym-1734298"></a>

## boost::ptr_circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 286 · function

```
void boost::ptr_circular_buffer::assign(capacity_type capacity,InputIterator first,InputIterator last)
```

AST · строки 286–291

```
289 Вызывает this->assign( first, last )
290 Вызывает this->set_capacity( capacity )
```

<a id="sym-1734299"></a>

## boost::ptr_circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 293 · function

```
void boost::ptr_circular_buffer::push_back(value_type ptr)
```

AST · строки 293–302

```
295 Вызывает BOOST_ASSERT( capacity() > 0 )
296 Вызывает this->enforce_null_policy( ptr, "Null pointer in 'push_back()'" )
298 Объявляет — auto_type old_ptr( value_type(), *this );
299 Если ( full() )
300   Вызывает old_ptr.reset( &*this->begin(), *this )
301 Вызывает this->base().push_back( ptr )
```

<a id="sym-1734300"></a>

## boost::ptr_circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 306 · function

```
void boost::ptr_circular_buffer::push_back(std::auto_ptr<U> ptr)
```

AST · строки 306–309

```
308 Вызывает push_back( ptr.release() )
```

<a id="sym-1734301"></a>

## boost::ptr_circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 313 · function

```
void boost::ptr_circular_buffer::push_back(std::unique_ptr<U> ptr)
```

AST · строки 313–316

```
315 Вызывает push_back( ptr.release() )
```

<a id="sym-1734302"></a>

## boost::ptr_circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 319 · function

```
void boost::ptr_circular_buffer::push_front(value_type ptr)
```

AST · строки 319–328

```
321 Вызывает BOOST_ASSERT( capacity() > 0 )
322 Вызывает this->enforce_null_policy( ptr, "Null pointer in 'push_front()'" )
324 Объявляет — auto_type old_ptr( value_type(), *this );
325 Если ( full() )
326   Вызывает old_ptr.reset( &*(--this->end()), *this )
327 Вызывает this->base().push_front( ptr )
```

<a id="sym-1734303"></a>

## boost::ptr_circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 332 · function

```
void boost::ptr_circular_buffer::push_front(std::auto_ptr<U> ptr)
```

AST · строки 332–335

```
334 Вызывает push_front( ptr.release() )
```

<a id="sym-1734304"></a>

## boost::ptr_circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 339 · function

```
void boost::ptr_circular_buffer::push_front(std::unique_ptr<U> ptr)
```

AST · строки 339–342

```
341 Вызывает push_front( ptr.release() )
```

<a id="sym-1734305"></a>

## boost::ptr_circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 345 · function

```
iterator boost::ptr_circular_buffer::insert(iterator pos,value_type ptr)
```

AST · строки 345–361

```
347 Вызывает BOOST_ASSERT( capacity() > 0 )
348 Вызывает this->enforce_null_policy( ptr, "Null pointer in 'insert()'" )
350 Объявляет — auto_type new_ptr( ptr, *this );
351 Объявляет — iterator b = this->begin();
352 Если ( full() && pos == b )
353   Возвращает b
355 Вызывает new_ptr.release()
356 Объявляет — auto_type old_ptr( value_type(), *this );
357 Если ( full() )
358   Вызывает old_ptr.reset( &*this->begin(), *this )
360 Возвращает this->base().insert( pos.base(), ptr )
```

<a id="sym-1734306"></a>

## boost::ptr_circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 365 · function

```
iterator boost::ptr_circular_buffer::insert(iterator pos,std::auto_ptr<U> ptr)
```

AST · строки 365–368

```
367 Возвращает insert( pos, ptr.release() )
```

<a id="sym-1734307"></a>

## boost::ptr_circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 372 · function

```
iterator boost::ptr_circular_buffer::insert(iterator pos,std::unique_ptr<U> ptr)
```

AST · строки 372–375

```
374 Возвращает insert( pos, ptr.release() )
```

<a id="sym-1734308"></a>

## boost::ptr_circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 379 · function

```
void boost::ptr_circular_buffer::insert(iterator pos,InputIterator first,InputIterator last)
```

AST · строки 379–383

```
381 Цикл — for( ; first != last; ++first, ++pos )
382   Записывает в pos значение insert( pos, this->null_policy_allocate_clone( &*first ) )
```

<a id="sym-1734309"></a>

## boost::ptr_circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 390 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<ptr_container_detail::is_pointer_or_integral<Range>>::type boost::ptr_circular_buffer::insert(iterator before,const Range & r)
```

AST · строки 390–393

```
392 Вызывает insert( before, boost::begin(r), boost::end(r) )
```

<a id="sym-1734310"></a>

## boost::ptr_circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 397 · function

```
iterator boost::ptr_circular_buffer::rinsert(iterator pos,value_type ptr)
```

AST · строки 397–413

```
399 Вызывает BOOST_ASSERT( capacity() > 0 )
400 Вызывает this->enforce_null_policy( ptr, "Null pointer in 'rinsert()'" )
402 Объявляет — auto_type new_ptr( ptr, *this );
403 Объявляет — iterator b = this->end();
404 Если (full() && pos == b)
405   Возвращает b
407 Вызывает new_ptr.release()
408 Объявляет — auto_type old_ptr( value_type(), *this );
409 Если ( full() )
410   Вызывает old_ptr.reset( &this->back(), *this )
412 Возвращает this->base().rinsert( pos.base(), ptr )
```

<a id="sym-1734311"></a>

## boost::ptr_circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 417 · function

```
iterator boost::ptr_circular_buffer::rinsert(iterator pos,std::auto_ptr<U> ptr)
```

AST · строки 417–420

```
419 Возвращает rinsert( pos, ptr.release() )
```

<a id="sym-1734312"></a>

## boost::ptr_circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 424 · function

```
iterator boost::ptr_circular_buffer::rinsert(iterator pos,std::unique_ptr<U> ptr)
```

AST · строки 424–427

```
426 Возвращает rinsert( pos, ptr.release() )
```

<a id="sym-1734313"></a>

## boost::ptr_circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 432 · function

```
void boost::ptr_circular_buffer::rinsert(iterator pos,InputIterator first,InputIterator last)
```

AST · строки 432–436

```
434 Цикл — for( ; first != last; ++first, ++pos )
435   Записывает в pos значение rinsert( pos, this->null_policy_allocate_clone( &*first ) )
```

<a id="sym-1734314"></a>

## boost::ptr_circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 443 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<ptr_container_detail::is_pointer_or_integral<Range>>::type boost::ptr_circular_buffer::rinsert(iterator before,const Range & r)
```

AST · строки 443–446

```
445 Вызывает rinsert( before, boost::begin(r), boost::end(r) )
```

<a id="sym-1734315"></a>

## boost::ptr_circular_buffer::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 450 · function

```
iterator boost::ptr_circular_buffer::rerase(iterator pos)
```

AST · строки 450–457

```
452 Вызывает BOOST_ASSERT( !this->empty() )
453 Вызывает BOOST_ASSERT( pos != this->end() )
455 Вызывает this->remove( pos )
456 Возвращает iterator( this->base().rerase( pos.base() ) )
```

<a id="sym-1734316"></a>

## boost::ptr_circular_buffer::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 459 · function

```
iterator boost::ptr_circular_buffer::rerase(iterator first,iterator last)
```

AST · строки 459–464

```
461 Вызывает this->remove( first, last )
462 Возвращает iterator( this->base().rerase( first.base(), last.base() ) )
```

<a id="sym-1734317"></a>

## boost::ptr_circular_buffer::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 467 · function

```
iterator boost::ptr_circular_buffer::rerase(const Range & r)
```

AST · строки 467–470

```
469 Возвращает rerase( boost::begin(r), boost::end(r) )
```

<a id="sym-1734318"></a>

## boost::ptr_circular_buffer::rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 472 · function

```
void boost::ptr_circular_buffer::rotate(const_iterator new_begin)
```

AST · строки 472–475

```
474 Вызывает this->base().rotate( new_begin.base() )
```

<a id="sym-1734319"></a>

## boost::ptr_circular_buffer::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 479 · function

```
void boost::ptr_circular_buffer::transfer(iterator before,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator first,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator last,PtrSeqAdapter & from)
```

AST с фрагментами · строки 479–491

```
484 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
485 Если ( from.empty() )
486   Завершает вызов без значения
487 Цикл — for( BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator begin = first; begin != last; ++begin, ++before )
489   Записывает в before значение insert( before, &*begin )
490 Вызывает from.base().erase( first.base(), last.base() )
```

<a id="sym-1734320"></a>

## boost::ptr_circular_buffer::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 494 · function

```
void boost::ptr_circular_buffer::transfer(iterator before,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator object,PtrSeqAdapter & from)
```

AST · строки 494–503

```
498 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
499 Если ( from.empty() )
500   Завершает вызов без значения
501 Вызывает insert( before, &*object )
502 Вызывает from.base().erase( object.base() )
```

<a id="sym-1734321"></a>

## boost::ptr_circular_buffer::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 511 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_same<Range,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator>>::type boost::ptr_circular_buffer::transfer(iterator before,const Range & r,PtrSeqAdapter & from)
```

AST · строки 511–514

```
513 Вызывает transfer( before, boost::begin(r), boost::end(r), from )
```

<a id="sym-1734322"></a>

## boost::ptr_circular_buffer::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 518 · function

```
void boost::ptr_circular_buffer::transfer(iterator before,PtrSeqAdapter & from)
```

AST · строки 518–521

```
520 Вызывает transfer( before, from.begin(), from.end(), from )
```

<a id="sym-1734323"></a>

## boost::ptr_circular_buffer::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 525 · function

```
void boost::ptr_circular_buffer::transfer(iterator before,value_type * from,size_type size,bool delete_from=true)
```

AST с фрагментами · строки 525–542

```
528 Вызывает BOOST_ASSERT( from != 0 )
529 Если ( delete_from )
531   Объявляет — BOOST_DEDUCED_TYPENAME base_type::scoped_deleter deleter( *this, from, size );
533   Цикл — for( size_type i = 0u; i != size; ++i, ++before )
534     Записывает в before значение insert( before, *(from+i) )
535   Вызывает deleter.release()
537 Иначе
539   Цикл — for( size_type i = 0u; i != size; ++i, ++before )
540     Записывает в before значение insert( before, *(from+i) )
```

<a id="sym-1734324"></a>

## boost::ptr_circular_buffer::c_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 544 · function

```
value_type * boost::ptr_circular_buffer::c_array()
```

AST · строки 544–551

```
546 Если ( this->empty() )
547   Возвращает 0
548 Вызывает this->linearize()
549 Объявляет — T** res = reinterpret_cast<T**>( &this->begin().base()[0] );
550 Возвращает res
```

<a id="sym-1734325"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 559 · function

```
ptr_circular_buffer<T,CA,A> * boost::new_clone(const ptr_circular_buffer<T,CA,A> & r)
```

AST · строки 559–562

```
561 Возвращает r.clone().release()
```

<a id="sym-1734326"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_circular_buffer.hpp, строка 568 · function

```
void boost::swap(ptr_circular_buffer<T,CA,A> & l,ptr_circular_buffer<T,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает l.swap(r)
```

<a id="sym-1734327"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_deque.hpp, строка 60 · function

```
ptr_deque<T,CA,A> * boost::new_clone(const ptr_deque<T,CA,A> & r)
```

AST · строки 60–63

```
62 Возвращает r.clone().release()
```

<a id="sym-1734328"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_deque.hpp, строка 69 · function

```
void boost::swap(ptr_deque<T,CA,A> & l,ptr_deque<T,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает l.swap(r)
```

<a id="sym-1734329"></a>

## boost::ptr_container::ptr_back_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 44 · prototype

```
ptr_back_insert_iterator<PtrContainer> boost::ptr_container::ptr_back_inserter(PtrContainer & cont)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734356)

<a id="sym-1734330"></a>

## boost::ptr_container::ptr_front_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 48 · prototype

```
ptr_front_insert_iterator<PtrContainer> boost::ptr_container::ptr_front_inserter(PtrContainer & cont)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734357)

<a id="sym-1734331"></a>

## boost::ptr_container::ptr_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 52 · prototype

```
ptr_insert_iterator<PtrContainer> boost::ptr_container::ptr_inserter(PtrContainer & cont,typename PtrContainer::iterator before)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734358)

<a id="sym-1734332"></a>

## boost::ptr_container::ptr_back_insert_iterator::ptr_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 71 · function

```
boost::ptr_container::ptr_back_insert_iterator::ptr_back_insert_iterator(PtrContainer & cont)
```

AST · строки 71–73

```
72 Инициализирует — : container(&cont)
73 Пустое тело функции.
```

<a id="sym-1734333"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 76 · function

```
ptr_back_insert_iterator & boost::ptr_container::ptr_back_insert_iterator::operator =(typename PtrContainer::value_type r)
```

AST · строки 76–82

```
78 Объявляет — typename PtrContainer::value_type obj = container->null_policy_allocate_clone(r);
80 Вызывает container->push_back( obj )
81 Возвращает *this
```

<a id="sym-1734334"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 87 · function

```
ptr_back_insert_iterator & boost::ptr_container::ptr_back_insert_iterator::operator =(std::auto_ptr<T> r)
```

AST · строки 87–91

```
89 Вызывает container->push_back( r )
90 Возвращает *this
```

<a id="sym-1734335"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 96 · function

```
ptr_back_insert_iterator & boost::ptr_container::ptr_back_insert_iterator::operator =(std::unique_ptr<T> r)
```

AST · строки 96–100

```
98 Вызывает container->push_back( std::move( r ) )
99 Возвращает *this
```

<a id="sym-1734336"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 104 · function

```
ptr_back_insert_iterator & boost::ptr_container::ptr_back_insert_iterator::operator =(typename PtrContainer::const_reference r)
```

AST · строки 104–108

```
106 Вызывает container->push_back( container->null_policy_allocate_clone(&r) )
107 Возвращает *this
```

<a id="sym-1734337"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 110 · function

```
ptr_back_insert_iterator & boost::ptr_container::ptr_back_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 110–113

```
112 Возвращает *this
```

<a id="sym-1734338"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 115 · function

```
ptr_back_insert_iterator & boost::ptr_container::ptr_back_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 115–118

```
117 Возвращает *this
```

<a id="sym-1734339"></a>

## boost::ptr_container::ptr_back_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 120 · function

```
ptr_back_insert_iterator boost::ptr_container::ptr_back_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 120–123

```
122 Возвращает *this
```

<a id="sym-1734340"></a>

## boost::ptr_container::ptr_front_insert_iterator::ptr_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 143 · function

```
boost::ptr_container::ptr_front_insert_iterator::ptr_front_insert_iterator(PtrContainer & cont)
```

AST · строки 143–145

```
144 Инициализирует — : container(&cont)
145 Пустое тело функции.
```

<a id="sym-1734341"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 148 · function

```
ptr_front_insert_iterator & boost::ptr_container::ptr_front_insert_iterator::operator =(typename PtrContainer::value_type r)
```

AST · строки 148–154

```
150 Объявляет — typename PtrContainer::value_type obj = container->null_policy_allocate_clone(r);
152 Вызывает container->push_front( obj )
153 Возвращает *this
```

<a id="sym-1734342"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 159 · function

```
ptr_front_insert_iterator & boost::ptr_container::ptr_front_insert_iterator::operator =(std::auto_ptr<T> r)
```

AST · строки 159–163

```
161 Вызывает container->push_front( r )
162 Возвращает *this
```

<a id="sym-1734343"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 168 · function

```
ptr_front_insert_iterator & boost::ptr_container::ptr_front_insert_iterator::operator =(std::unique_ptr<T> r)
```

AST · строки 168–172

```
170 Вызывает container->push_front( std::move( r ) )
171 Возвращает *this
```

<a id="sym-1734344"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 176 · function

```
ptr_front_insert_iterator & boost::ptr_container::ptr_front_insert_iterator::operator =(typename PtrContainer::const_reference r)
```

AST · строки 176–180

```
178 Вызывает container->push_front( container->null_policy_allocate_clone(&r) )
179 Возвращает *this
```

<a id="sym-1734345"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 182 · function

```
ptr_front_insert_iterator & boost::ptr_container::ptr_front_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 182–185

```
184 Возвращает *this
```

<a id="sym-1734346"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 187 · function

```
ptr_front_insert_iterator & boost::ptr_container::ptr_front_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 187–190

```
189 Возвращает *this
```

<a id="sym-1734347"></a>

## boost::ptr_container::ptr_front_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 192 · function

```
ptr_front_insert_iterator boost::ptr_container::ptr_front_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 192–195

```
194 Возвращает *this
```

<a id="sym-1734348"></a>

## boost::ptr_container::ptr_insert_iterator::ptr_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 215 · function

```
boost::ptr_container::ptr_insert_iterator::ptr_insert_iterator(PtrContainer & cont,typename PtrContainer::iterator before)
```

AST · строки 215–218

```
217 Инициализирует — : container(&cont), iter(before)
218 Пустое тело функции.
```

<a id="sym-1734349"></a>

## boost::ptr_container::ptr_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 221 · function

```
ptr_insert_iterator & boost::ptr_container::ptr_insert_iterator::operator =(typename PtrContainer::value_type r)
```

AST · строки 221–228

```
223 Объявляет — typename PtrContainer::value_type obj = container->null_policy_allocate_clone(r);
226 Записывает в iter значение container->insert( iter, obj )
227 Возвращает *this
```

<a id="sym-1734350"></a>

## boost::ptr_container::ptr_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 233 · function

```
ptr_insert_iterator & boost::ptr_container::ptr_insert_iterator::operator =(std::auto_ptr<T> r)
```

AST · строки 233–237

```
235 Записывает в iter значение container->insert( iter, r )
236 Возвращает *this
```

<a id="sym-1734351"></a>

## boost::ptr_container::ptr_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 242 · function

```
ptr_insert_iterator & boost::ptr_container::ptr_insert_iterator::operator =(std::unique_ptr<T> r)
```

AST · строки 242–246

```
244 Записывает в iter значение container->insert( iter, std::move( r ) )
245 Возвращает *this
```

<a id="sym-1734352"></a>

## boost::ptr_container::ptr_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 250 · function

```
ptr_insert_iterator & boost::ptr_container::ptr_insert_iterator::operator =(typename PtrContainer::const_reference r)
```

AST · строки 250–255

```
252 Записывает в iter значение container->insert( iter, container->null_policy_allocate_clone(&r) )
254 Возвращает *this
```

<a id="sym-1734353"></a>

## boost::ptr_container::ptr_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 257 · function

```
ptr_insert_iterator & boost::ptr_container::ptr_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 257–260

```
259 Возвращает *this
```

<a id="sym-1734354"></a>

## boost::ptr_container::ptr_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 262 · function

```
ptr_insert_iterator & boost::ptr_container::ptr_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 262–265

```
264 Возвращает *this
```

<a id="sym-1734355"></a>

## boost::ptr_container::ptr_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 267 · function

```
ptr_insert_iterator boost::ptr_container::ptr_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 267–270

```
269 Возвращает *this
```

<a id="sym-1734356"></a>

## boost::ptr_container::ptr_back_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 279 · function

```
ptr_back_insert_iterator<PtrContainer> boost::ptr_container::ptr_back_inserter(PtrContainer & cont)
```

AST · строки 279–282

```
281 Возвращает ptr_back_insert_iterator<PtrContainer>( cont )
```

<a id="sym-1734357"></a>

## boost::ptr_container::ptr_front_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 286 · function

```
ptr_front_insert_iterator<PtrContainer> boost::ptr_container::ptr_front_inserter(PtrContainer & cont)
```

AST · строки 286–289

```
288 Возвращает ptr_front_insert_iterator<PtrContainer>( cont )
```

<a id="sym-1734358"></a>

## boost::ptr_container::ptr_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_inserter.hpp, строка 293 · function

```
ptr_insert_iterator<PtrContainer> boost::ptr_container::ptr_inserter(PtrContainer & cont,typename PtrContainer::iterator before)
```

AST · строки 293–297

```
296 Возвращает ptr_insert_iterator<PtrContainer>( cont, before )
```

<a id="sym-1734359"></a>

## boost::ptr_list::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 60 · function

```
void boost::ptr_list::merge(ptr_list & x)
```

AST · строки 60–63

```
62 Вызывает merge( x, std::less<U>() )
```

<a id="sym-1734360"></a>

## boost::ptr_list::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 66 · function

```
void boost::ptr_list::merge(ptr_list & x,Compare comp)
```

AST · строки 66–68

```
68 Вызывает this->base().merge( x.base(), void_ptr_indirect_fun<Compare,U>( comp ) )
```

<a id="sym-1734361"></a>

## boost::ptr_list::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 70 · function

```
void boost::ptr_list::sort()
```

AST · строки 70–73

```
72 Вызывает sort( std::less<U>() )
```

<a id="sym-1734362"></a>

## boost::ptr_list::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 76 · function

```
void boost::ptr_list::sort(Compare comp)
```

AST · строки 76–79

```
78 Вызывает this->base().sort( void_ptr_indirect_fun<Compare,U>( comp ) )
```

<a id="sym-1734363"></a>

## boost::ptr_list::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 82 · function

```
void boost::ptr_list::erase_if(iterator first,iterator last,Pred pred)
```

Передаёт управление base_class::erase_if с аргументами  first, last, pred . Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает base_class::erase_if( first, last, pred )
```

<a id="sym-1734364"></a>

## boost::ptr_list::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 88 · function

```
void boost::ptr_list::erase_if(Pred pred)
```

AST с фрагментами · строки 88–93

```
90 Вызывает this->base().remove_if( BOOST_DEDUCED_TYPENAME base_class:: BOOST_NESTED_TEMPLATE void_ptr_delete_if<Pred,value_type> (pred) )
```

<a id="sym-1734365"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 101 · function

```
ptr_list<T,CA,A> * boost::new_clone(const ptr_list<T,CA,A> & r)
```

AST · строки 101–104

```
103 Возвращает r.clone().release()
```

<a id="sym-1734366"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_list.hpp, строка 110 · function

```
void boost::swap(ptr_list<T,CA,A> & l,ptr_list<T,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает l.swap(r)
```

<a id="sym-1734367"></a>

## boost::ptr_map::ptr_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 52 · function

```
boost::ptr_map::ptr_map()
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-1734368"></a>

## boost::ptr_map::ptr_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 55 · function

```
boost::ptr_map::ptr_map(const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 55–57

```
57 Инициализирует — : base_type( comp, a )
57 Пустое тело функции.
```

<a id="sym-1734369"></a>

## boost::ptr_map::ptr_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 60 · function

```
boost::ptr_map::ptr_map(InputIterator first,InputIterator last)
```

AST · строки 60–62

```
61 Инициализирует — : base_type( first, last )
62 Пустое тело функции.
```

<a id="sym-1734370"></a>

## boost::ptr_map::ptr_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 65 · function

```
boost::ptr_map::ptr_map(InputIterator first,InputIterator last,const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 65–69

```
68 Инициализирует — : base_type( first, last, comp, a )
69 Пустое тело функции.
```

<a id="sym-1734371"></a>

## boost::ptr_map::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 71 · function

```
boost::ptr_map::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE(ptr_map,base_type,this_type)
```

Границы Ctags · строки 71–76

```
76 Пустое тело функции.
```

<a id="sym-1734372"></a>

## boost::ptr_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 78 · function

```
ptr_map & boost::ptr_map::operator =(ptr_map r)
```

Границы Ctags · строки 78–82

```
80 Вызывает this->swap( r )
81 Возвращает *this
```

<a id="sym-1734373"></a>

## boost::ptr_multimap::ptr_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 106 · function

```
boost::ptr_multimap::ptr_multimap()
```

AST · строки 106–107

```
107 Пустое тело функции.
```

<a id="sym-1734374"></a>

## boost::ptr_multimap::ptr_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 109 · function

```
boost::ptr_multimap::ptr_multimap(const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 109–111

```
111 Инициализирует — : base_type( comp, a )
111 Пустое тело функции.
```

<a id="sym-1734375"></a>

## boost::ptr_multimap::ptr_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 114 · function

```
boost::ptr_multimap::ptr_multimap(InputIterator first,InputIterator last)
```

AST · строки 114–116

```
115 Инициализирует — : base_type( first, last )
116 Пустое тело функции.
```

<a id="sym-1734376"></a>

## boost::ptr_multimap::ptr_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 119 · function

```
boost::ptr_multimap::ptr_multimap(InputIterator first,InputIterator last,const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 119–123

```
122 Инициализирует — : base_type( first, last, comp, a )
123 Пустое тело функции.
```

<a id="sym-1734377"></a>

## boost::ptr_multimap::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 125 · function

```
boost::ptr_multimap::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE(ptr_multimap,base_type,this_type)
```

Границы Ctags · строки 125–131

```
131 Пустое тело функции.
```

<a id="sym-1734378"></a>

## boost::ptr_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 133 · function

```
ptr_multimap & boost::ptr_multimap::operator =(ptr_multimap r)
```

Границы Ctags · строки 133–137

```
135 Вызывает this->swap( r )
136 Возвращает *this
```

<a id="sym-1734379"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 144 · function

```
ptr_map<K,T,C,CA,A> * boost::new_clone(const ptr_map<K,T,C,CA,A> & r)
```

AST · строки 144–147

```
146 Возвращает r.clone().release()
```

<a id="sym-1734380"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 150 · function

```
ptr_multimap<K,T,C,CA,A> * boost::new_clone(const ptr_multimap<K,T,C,CA,A> & r)
```

AST · строки 150–153

```
152 Возвращает r.clone().release()
```

<a id="sym-1734381"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 159 · function

```
void boost::swap(ptr_map<K,T,C,CA,A> & l,ptr_map<K,T,C,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает l.swap(r)
```

<a id="sym-1734382"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map.hpp, строка 165 · function

```
void boost::swap(ptr_multimap<K,T,C,CA,A> & l,ptr_multimap<K,T,C,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает l.swap(r)
```

<a id="sym-1734383"></a>

## boost::ptr_container_detail::map_config::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 110 · function

```
U * boost::ptr_container_detail::map_config::get_pointer(Iter i)
```

AST · строки 110–113

```
112 Возвращает i->second
```

<a id="sym-1734384"></a>

## boost::ptr_container_detail::map_config::get_const_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 116 · function

```
const U * boost::ptr_container_detail::map_config::get_const_pointer(Iter i)
```

AST · строки 116–119

```
118 Возвращает i->second
```

<a id="sym-1734385"></a>

## boost::ptr_container_detail::map_config::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 121 · prototype

```
boost::ptr_container_detail::map_config::BOOST_STATIC_CONSTANT(bool,allow_null=boost::is_nullable<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734386"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 176 · function

```
const_mapped_reference boost::ptr_container_detail::ptr_map_adapter_base::lookup(const key_type & key) const
```

AST · строки 176–183

```
178 Объявляет — const_iterator i = this->find( key );
179 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( i == this->end(), bad_ptr_container_operation, "'ptr_map/multimap::at()' could" " not find key" )
182 Возвращает *i->second
```

<a id="sym-1734387"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::eraser::eraser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 191 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::eraser::eraser(VoidPtrMap * m,const key_type & key)
```

AST · строки 191–193

```
192 Инициализирует — : released_(false), m_(m), key_(key)
193 Пустое тело функции.
```

<a id="sym-1734388"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::eraser::~eraser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 195 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::eraser::~eraser()
```

AST · строки 195–199

```
197 Если ( !released_ )
198   Вызывает m_->erase(key_)
```

<a id="sym-1734389"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::eraser::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 201 · function

```
void boost::ptr_container_detail::ptr_map_adapter_base::eraser::release()
```

Выполняет присваивание released_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в released_ значение true
```

<a id="sym-1734390"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::eraser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 204 · prototype

```
eraser & boost::ptr_container_detail::ptr_map_adapter_base::eraser::operator =(const eraser &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734391"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::insert_lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 207 · function

```
mapped_reference boost::ptr_container_detail::ptr_map_adapter_base::insert_lookup(const key_type & key)
```

AST · строки 207–222

```
209 Объявляет — void*& ref = this->base()[key];
210 Если ( ref )
212   Возвращает *static_cast<mapped_type>(ref)
214 Иначе
216   Объявляет — eraser e(&this->base(),key);
217   Объявляет — mapped_type res = new T();
218   Записывает в ref значение res
219   Вызывает e.release()
220   Возвращает *res
```

<a id="sym-1734392"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 226 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base()
```

AST · строки 226–227

```
227 Пустое тело функции.
```

<a id="sym-1734393"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 230 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(SizeType n,ptr_container_detail::unordered_associative_container_tag tag)
```

AST · строки 230–233

```
232 Инициализирует — : base_type( n, tag )
233 Пустое тело функции.
```

<a id="sym-1734394"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 236 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(const Compare & comp,const Allocator & a)
```

AST · строки 236–239

```
238 Инициализирует — : base_type( comp, a )
239 Пустое тело функции.
```

<a id="sym-1734395"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 242 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 242–246

```
245 Инициализирует — : base_type( hash, pred, a )
246 Пустое тело функции.
```

<a id="sym-1734396"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 249 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(InputIterator first,InputIterator last)
```

AST · строки 249–251

```
250 Инициализирует — : base_type( first, last )
251 Пустое тело функции.
```

<a id="sym-1734397"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 254 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(InputIterator first,InputIterator last,const Comp & comp,const allocator_type & a=allocator_type ())
```

AST · строки 254–258

```
257 Инициализирует — : base_type( first, last, comp, a )
258 Пустое тело функции.
```

<a id="sym-1734398"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 261 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 261–266

```
265 Инициализирует — : base_type( first, last, hash, pred, a )
266 Пустое тело функции.
```

<a id="sym-1734399"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 270 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(std::auto_ptr<PtrContainer> clone)
```

AST · строки 270–272

```
271 Инициализирует — : base_type( clone )
272 Пустое тело функции.
```

<a id="sym-1734400"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 275 · function

```
ptr_map_adapter_base & boost::ptr_container_detail::ptr_map_adapter_base::operator =(std::auto_ptr<PtrContainer> clone)
```

Границы Ctags · строки 275–279

```
277 Вызывает base_type::operator=( clone )
278 Возвращает *this
```

<a id="sym-1734401"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 283 · function

```
boost::ptr_container_detail::ptr_map_adapter_base::ptr_map_adapter_base(std::unique_ptr<PtrContainer> clone)
```

AST · строки 283–285

```
284 Инициализирует — : base_type( std::move( clone ) )
285 Пустое тело функции.
```

<a id="sym-1734402"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 288 · function

```
ptr_map_adapter_base & boost::ptr_container_detail::ptr_map_adapter_base::operator =(std::unique_ptr<PtrContainer> clone)
```

Границы Ctags · строки 288–292

```
290 Вызывает base_type::operator=( std::move( clone ) )
291 Возвращает *this
```

<a id="sym-1734403"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 295 · function

```
iterator boost::ptr_container_detail::ptr_map_adapter_base::find(const key_type & x)
```

AST · строки 295–298

```
297 Возвращает iterator( this->base().find( x ) )
```

<a id="sym-1734404"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 300 · function

```
const_iterator boost::ptr_container_detail::ptr_map_adapter_base::find(const key_type & x) const
```

AST · строки 300–303

```
302 Возвращает const_iterator( this->base().find( x ) )
```

<a id="sym-1734405"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 305 · function

```
size_type boost::ptr_container_detail::ptr_map_adapter_base::count(const key_type & x) const
```

AST · строки 305–308

```
307 Возвращает this->base().count( x )
```

<a id="sym-1734406"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 310 · function

```
iterator boost::ptr_container_detail::ptr_map_adapter_base::lower_bound(const key_type & x)
```

AST · строки 310–313

```
312 Возвращает iterator( this->base().lower_bound( x ) )
```

<a id="sym-1734407"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 315 · function

```
const_iterator boost::ptr_container_detail::ptr_map_adapter_base::lower_bound(const key_type & x) const
```

AST · строки 315–318

```
317 Возвращает const_iterator( this->base().lower_bound( x ) )
```

<a id="sym-1734408"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 320 · function

```
iterator boost::ptr_container_detail::ptr_map_adapter_base::upper_bound(const key_type & x)
```

AST · строки 320–323

```
322 Возвращает iterator( this->base().upper_bound( x ) )
```

<a id="sym-1734409"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 325 · function

```
const_iterator boost::ptr_container_detail::ptr_map_adapter_base::upper_bound(const key_type & x) const
```

AST · строки 325–328

```
327 Возвращает const_iterator( this->base().upper_bound( x ) )
```

<a id="sym-1734410"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 330 · function

```
iterator_range<iterator> boost::ptr_container_detail::ptr_map_adapter_base::equal_range(const key_type & x)
```

AST с фрагментами · строки 330–336

```
332 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator, BOOST_DEDUCED_TYPENAME base_type::ptr_iterator> p = this->base().equal_range( x );
335 Возвращает make_iterator_range( iterator( p.first ), iterator( p.second ) )
```

<a id="sym-1734411"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 338 · function

```
iterator_range<const_iterator> boost::ptr_container_detail::ptr_map_adapter_base::equal_range(const key_type & x) const
```

AST с фрагментами · строки 338–345

```
340 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_const_iterator, BOOST_DEDUCED_TYPENAME base_type::ptr_const_iterator> p = this->base().equal_range( x );
343 Возвращает make_iterator_range( const_iterator( p.first ), const_iterator( p.second ) )
```

<a id="sym-1734412"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 347 · function

```
mapped_reference boost::ptr_container_detail::ptr_map_adapter_base::at(const key_type & key)
```

AST · строки 347–350

```
349 Возвращает const_cast<mapped_reference>( lookup( key ) )
```

<a id="sym-1734413"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 352 · function

```
const_mapped_reference boost::ptr_container_detail::ptr_map_adapter_base::at(const key_type & key) const
```

Возвращает результат lookup с аргументами  key . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает lookup( key )
```

<a id="sym-1734414"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 357 · function

```
mapped_reference boost::ptr_container_detail::ptr_map_adapter_base::operator [](const key_type & key)
```

Возвращает результат insert_lookup с аргументами  key . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает insert_lookup( key )
```

<a id="sym-1734415"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 362 · function

```
auto_type boost::ptr_container_detail::ptr_map_adapter_base::replace(iterator where,mapped_type x)
```

AST · строки 362–375

```
364 Вызывает BOOST_ASSERT( where != this->end() )
365 Вызывает this->enforce_null_policy( x, "Null pointer in 'replace()'" )
367 Объявляет — auto_type ptr( x, *this );
368 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( this->empty(), bad_ptr_container_operation, "'replace()' on empty container" )
372 Объявляет — auto_type old( where->second, *this );
373 Записывает в where.base()->second значение ptr.release()
374 Возвращает boost::ptr_container::move( old )
```

<a id="sym-1734416"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 379 · function

```
auto_type boost::ptr_container_detail::ptr_map_adapter_base::replace(iterator where,std::auto_ptr<U> x)
```

AST · строки 379–382

```
381 Возвращает replace( where, x.release() )
```

<a id="sym-1734417"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 386 · function

```
auto_type boost::ptr_container_detail::ptr_map_adapter_base::replace(iterator where,std::unique_ptr<U> x)
```

AST · строки 386–389

```
388 Возвращает replace( where, x.release() )
```

<a id="sym-1734418"></a>

## boost::ptr_container_detail::ptr_map_adapter_base::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 393 · function

```
size_type boost::ptr_container_detail::ptr_map_adapter_base::bucket(const key_type & key) const
```

AST · строки 393–396

```
395 Возвращает this->base().bucket( key )
```

<a id="sym-1734419"></a>

## boost::ptr_map_adapter::safe_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 437 · function

```
void boost::ptr_map_adapter::safe_insert(const key_type & key,auto_type ptr)
```

AST с фрагментами · строки 437–444

```
439 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator,bool> res = this->base().insert( std::make_pair( key, ptr.get() ) );
442 Если ( res.second )
443   Вызывает ptr.release()
```

<a id="sym-1734420"></a>

## boost::ptr_map_adapter::map_basic_clone_and_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 447 · function

```
void boost::ptr_map_adapter::map_basic_clone_and_insert(II first,II last)
```

AST · строки 447–462

```
449 Цикл с условием — while( first != last )
451   Если ( this->find( first->first ) == this->end() )
453     Объявляет — const_reference p = *first.base();
454     Объявляет — auto_type ptr( this->null_policy_allocate_clone(p.second), *this );
456     Вызывает this->safe_insert( p.first, boost::ptr_container::move( ptr ) )
460   Операция — ++first
```

<a id="sym-1734421"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 465 · function

```
boost::ptr_map_adapter::ptr_map_adapter()
```

AST · строки 465–466

```
466 Пустое тело функции.
```

<a id="sym-1734422"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 469 · function

```
boost::ptr_map_adapter::ptr_map_adapter(const Comp & comp,const allocator_type & a)
```

AST · строки 469–471

```
471 Инициализирует — : base_type( comp, a )
471 Пустое тело функции.
```

<a id="sym-1734423"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 474 · function

```
boost::ptr_map_adapter::ptr_map_adapter(SizeType n,ptr_container_detail::unordered_associative_container_tag tag)
```

AST · строки 474–476

```
476 Инициализирует — : base_type( n, tag )
476 Пустое тело функции.
```

<a id="sym-1734424"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 479 · function

```
boost::ptr_map_adapter::ptr_map_adapter(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 479–483

```
482 Инициализирует — : base_type( hash, pred, a )
483 Пустое тело функции.
```

<a id="sym-1734425"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 486 · function

```
boost::ptr_map_adapter::ptr_map_adapter(InputIterator first,InputIterator last)
```

Передаёт управление map_basic_clone_and_insert с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734426"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 492 · function

```
boost::ptr_map_adapter::ptr_map_adapter(InputIterator first,InputIterator last,const Comp & comp,const allocator_type & a=allocator_type ())
```

AST · строки 492–498

```
495 Инициализирует — : base_type( comp, a )
497 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734427"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 501 · function

```
boost::ptr_map_adapter::ptr_map_adapter(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 501–508

```
505 Инициализирует — : base_type( hash, pred, a )
507 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734428"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 510 · function

```
boost::ptr_map_adapter::ptr_map_adapter(const ptr_map_adapter & r)
```

AST · строки 510–513

```
512 Вызывает map_basic_clone_and_insert( r.begin(), r.end() )
```

<a id="sym-1734429"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 516 · function

```
boost::ptr_map_adapter::ptr_map_adapter(const ptr_map_adapter<Key,U,CA,b> & r)
```

AST · строки 516–519

```
518 Вызывает map_basic_clone_and_insert( r.begin(), r.end() )
```

<a id="sym-1734430"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 523 · function

```
boost::ptr_map_adapter::ptr_map_adapter(std::auto_ptr<U> r)
```

AST · строки 523–524

```
523 Инициализирует — : base_type( r )
524 Пустое тело функции.
```

<a id="sym-1734431"></a>

## boost::ptr_map_adapter::ptr_map_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 528 · function

```
boost::ptr_map_adapter::ptr_map_adapter(std::unique_ptr<U> r)
```

AST · строки 528–529

```
528 Инициализирует — : base_type( std::move( r ) )
529 Пустое тело функции.
```

<a id="sym-1734432"></a>

## boost::ptr_map_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 532 · function

```
ptr_map_adapter & boost::ptr_map_adapter::operator =(ptr_map_adapter r)
```

Границы Ctags · строки 532–536

```
534 Вызывает this->swap( r )
535 Возвращает *this
```

<a id="sym-1734433"></a>

## boost::ptr_map_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 540 · function

```
ptr_map_adapter & boost::ptr_map_adapter::operator =(std::auto_ptr<U> r)
```

Границы Ctags · строки 540–544

```
542 Вызывает base_type::operator=( r )
543 Возвращает *this
```

<a id="sym-1734434"></a>

## boost::ptr_map_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 548 · function

```
ptr_map_adapter & boost::ptr_map_adapter::operator =(std::unique_ptr<U> r)
```

Границы Ctags · строки 548–552

```
550 Вызывает base_type::operator=( std::move( r ) )
551 Возвращает *this
```

<a id="sym-1734435"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 558 · function

```
void boost::ptr_map_adapter::insert(InputIterator first,InputIterator last)
```

Передаёт управление map_basic_clone_and_insert с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734436"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 564 · function

```
void boost::ptr_map_adapter::insert(const Range & r)
```

AST · строки 564–567

```
566 Вызывает insert( boost::begin(r), boost::end(r) )
```

<a id="sym-1734437"></a>

## boost::ptr_map_adapter::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 570 · function

```
std::pair<iterator,bool> boost::ptr_map_adapter::insert_impl(const key_type & key,mapped_type x)
```

AST с фрагментами · строки 570–580

```
572 Вызывает this->enforce_null_policy( x, "Null pointer in ptr_map_adapter::insert()" )
574 Объявляет — auto_type ptr( x, *this );
575 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator,bool> res = this->base().insert( std::make_pair( key, x ) );
577 Если ( res.second )
578   Вызывает ptr.release()
579 Возвращает std::make_pair( iterator( res.first ), res.second )
```

<a id="sym-1734438"></a>

## boost::ptr_map_adapter::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 582 · function

```
iterator boost::ptr_map_adapter::insert_impl(iterator before,const key_type & key,mapped_type x)
```

AST с фрагментами · строки 582–593

```
584 Вызывает this->enforce_null_policy( x, "Null pointer in 'ptr_map_adapter::insert()'" )
587 Объявляет — auto_type ptr( x, *this );
588 Объявляет — BOOST_DEDUCED_TYPENAME base_type::ptr_iterator res = this->base().insert( before.base(), std::make_pair( key, x ) );
591 Вызывает ptr.release()
592 Возвращает iterator( res )
```

<a id="sym-1734439"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 597 · function

```
std::pair<iterator,bool> boost::ptr_map_adapter::insert(key_type & key,mapped_type x)
```

Возвращает результат insert_impl с аргументами  key, x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает insert_impl( key, x )
```

<a id="sym-1734440"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 604 · function

```
std::pair<iterator,bool> boost::ptr_map_adapter::insert(const key_type & key,std::auto_ptr<U> x)
```

AST · строки 604–607

```
606 Возвращает insert_impl( key, x.release() )
```

<a id="sym-1734441"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 611 · function

```
std::pair<iterator,bool> boost::ptr_map_adapter::insert(const key_type & key,std::unique_ptr<U> x)
```

AST · строки 611–614

```
613 Возвращает insert_impl( key, x.release() )
```

<a id="sym-1734442"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 618 · function

```
iterator boost::ptr_map_adapter::insert(iterator before,ptr_container_detail::ref_pair<F,S> p)
```

AST с фрагментами · строки 618–631

```
620 Вызывает this->enforce_null_policy( p.second, "Null pointer in 'ptr_map_adapter::insert()'" )
623 Объявляет — auto_type ptr( this->null_policy_allocate_clone(p.second), *this );
624 Объявляет — BOOST_DEDUCED_TYPENAME base_type::ptr_iterator result = this->base().insert( before.base(), std::make_pair(p.first,ptr.get()) );
627 Если ( ptr.get() == result->second )
628   Вызывает ptr.release()
630 Возвращает iterator( result )
```

<a id="sym-1734443"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 633 · function

```
iterator boost::ptr_map_adapter::insert(iterator before,key_type & key,mapped_type x)
```

Возвращает результат insert_impl с аргументами  before, key, x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–636

```
635 Возвращает insert_impl( before, key, x )
```

<a id="sym-1734444"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 640 · function

```
iterator boost::ptr_map_adapter::insert(iterator before,const key_type & key,std::auto_ptr<U> x)
```

AST · строки 640–643

```
642 Возвращает insert_impl( before, key, x.release() )
```

<a id="sym-1734445"></a>

## boost::ptr_map_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 647 · function

```
iterator boost::ptr_map_adapter::insert(iterator before,const key_type & key,std::unique_ptr<U> x)
```

AST · строки 647–650

```
649 Возвращает insert_impl( before, key, x.release() )
```

<a id="sym-1734446"></a>

## boost::ptr_map_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 654 · function

```
bool boost::ptr_map_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator object,PtrMapAdapter & from)
```

Возвращает результат this->single_transfer с аргументами  object, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–658

```
657 Возвращает this->single_transfer( object, from )
```

<a id="sym-1734447"></a>

## boost::ptr_map_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 661 · function

```
size_type boost::ptr_map_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator first,BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator last,PtrMapAdapter & from)
```

Возвращает результат this->single_transfer с аргументами  first, last, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–666

```
665 Возвращает this->single_transfer( first, last, from )
```

<a id="sym-1734448"></a>

## boost::ptr_map_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 675 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_same<Range,BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator>,size_type>::type boost::ptr_map_adapter::transfer(const Range & r,PtrMapAdapter & from)
```

AST · строки 675–678

```
677 Возвращает transfer( boost::begin(r), boost::end(r), from )
```

<a id="sym-1734449"></a>

## boost::ptr_map_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 683 · function

```
size_type boost::ptr_map_adapter::transfer(PtrMapAdapter & from)
```

AST · строки 683–686

```
685 Возвращает transfer( from.begin(), from.end(), from )
```

<a id="sym-1734450"></a>

## boost::ptr_multimap_adapter::safe_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 725 · function

```
void boost::ptr_multimap_adapter::safe_insert(const key_type & key,auto_type ptr)
```

AST · строки 725–730

```
727 Вызывает this->base().insert( std::make_pair( key, ptr.get() ) )
729 Вызывает ptr.release()
```

<a id="sym-1734451"></a>

## boost::ptr_multimap_adapter::map_basic_clone_and_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 733 · function

```
void boost::ptr_multimap_adapter::map_basic_clone_and_insert(II first,II last)
```

AST · строки 733–745

```
735 Цикл с условием — while( first != last )
737   Объявляет — const_reference pair = *first.base();
738   Объявляет — auto_type ptr( this->null_policy_allocate_clone(pair.second), *this );
740   Вызывает safe_insert( pair.first, boost::ptr_container::move( ptr ) )
743   Операция — ++first
```

<a id="sym-1734452"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 749 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter()
```

AST · строки 749–750

```
750 Пустое тело функции.
```

<a id="sym-1734453"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 753 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(SizeType n,ptr_container_detail::unordered_associative_container_tag tag)
```

AST · строки 753–756

```
755 Инициализирует — : base_type( n, tag )
756 Пустое тело функции.
```

<a id="sym-1734454"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 759 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(const Comp & comp,const allocator_type & a)
```

AST · строки 759–761

```
761 Инициализирует — : base_type( comp, a )
761 Пустое тело функции.
```

<a id="sym-1734455"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 764 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 764–768

```
767 Инициализирует — : base_type( hash, pred, a )
768 Пустое тело функции.
```

<a id="sym-1734456"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 771 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(InputIterator first,InputIterator last)
```

Передаёт управление map_basic_clone_and_insert с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 771–774

```
773 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734457"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 777 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(InputIterator first,InputIterator last,const Comp & comp,const allocator_type & a)
```

AST · строки 777–783

```
780 Инициализирует — : base_type( comp, a )
782 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734458"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 786 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 786–793

```
790 Инициализирует — : base_type( hash, pred, a )
792 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734459"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 795 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(const ptr_multimap_adapter & r)
```

AST · строки 795–798

```
797 Вызывает map_basic_clone_and_insert( r.begin(), r.end() )
```

<a id="sym-1734460"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 801 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(const ptr_multimap_adapter<Key,U,CA,b> & r)
```

AST · строки 801–804

```
803 Вызывает map_basic_clone_and_insert( r.begin(), r.end() )
```

<a id="sym-1734461"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 808 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(std::auto_ptr<U> r)
```

AST · строки 808–809

```
808 Инициализирует — : base_type( r )
809 Пустое тело функции.
```

<a id="sym-1734462"></a>

## boost::ptr_multimap_adapter::ptr_multimap_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 813 · function

```
boost::ptr_multimap_adapter::ptr_multimap_adapter(std::unique_ptr<U> r)
```

AST · строки 813–814

```
813 Инициализирует — : base_type( std::move( r ) )
814 Пустое тело функции.
```

<a id="sym-1734463"></a>

## boost::ptr_multimap_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 817 · function

```
ptr_multimap_adapter & boost::ptr_multimap_adapter::operator =(ptr_multimap_adapter r)
```

Границы Ctags · строки 817–821

```
819 Вызывает this->swap( r )
820 Возвращает *this
```

<a id="sym-1734464"></a>

## boost::ptr_multimap_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 825 · function

```
ptr_multimap_adapter & boost::ptr_multimap_adapter::operator =(std::auto_ptr<U> r)
```

Границы Ctags · строки 825–829

```
827 Вызывает base_type::operator=( r )
828 Возвращает *this
```

<a id="sym-1734465"></a>

## boost::ptr_multimap_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 833 · function

```
ptr_multimap_adapter & boost::ptr_multimap_adapter::operator =(std::unique_ptr<U> r)
```

Границы Ctags · строки 833–837

```
835 Вызывает base_type::operator=( std::move( r ) )
836 Возвращает *this
```

<a id="sym-1734466"></a>

## boost::ptr_multimap_adapter::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 843 · function

```
iterator boost::ptr_multimap_adapter::insert_impl(const key_type & key,mapped_type x)
```

AST с фрагментами · строки 843–854

```
845 Вызывает this->enforce_null_policy( x, "Null pointer in 'ptr_multimap_adapter::insert()'" )
848 Объявляет — auto_type ptr( x, *this );
849 Объявляет — BOOST_DEDUCED_TYPENAME base_type::ptr_iterator res = this->base().insert( std::make_pair( key, x ) );
852 Вызывает ptr.release()
853 Возвращает iterator( res )
```

<a id="sym-1734467"></a>

## boost::ptr_multimap_adapter::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 856 · function

```
iterator boost::ptr_multimap_adapter::insert_impl(iterator before,const key_type & key,mapped_type x)
```

AST с фрагментами · строки 856–868

```
858 Вызывает this->enforce_null_policy( x, "Null pointer in 'ptr_multimap_adapter::insert()'" )
861 Объявляет — auto_type ptr( x, *this );
862 Объявляет — BOOST_DEDUCED_TYPENAME base_type::ptr_iterator res = this->base().insert( before.base(), std::make_pair( key, x ) );
866 Вызывает ptr.release()
867 Возвращает iterator( res )
```

<a id="sym-1734468"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 872 · function

```
void boost::ptr_multimap_adapter::insert(InputIterator first,InputIterator last)
```

Передаёт управление map_basic_clone_and_insert с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 872–875

```
874 Вызывает map_basic_clone_and_insert( first, last )
```

<a id="sym-1734469"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 878 · function

```
void boost::ptr_multimap_adapter::insert(const Range & r)
```

AST · строки 878–881

```
880 Вызывает insert( boost::begin(r), boost::end(r) )
```

<a id="sym-1734470"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 883 · function

```
iterator boost::ptr_multimap_adapter::insert(key_type & key,mapped_type x)
```

Возвращает результат insert_impl с аргументами  key, x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает insert_impl( key, x )
```

<a id="sym-1734471"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 890 · function

```
iterator boost::ptr_multimap_adapter::insert(const key_type & key,std::auto_ptr<U> x)
```

AST · строки 890–893

```
892 Возвращает insert_impl( key, x.release() )
```

<a id="sym-1734472"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 897 · function

```
iterator boost::ptr_multimap_adapter::insert(const key_type & key,std::unique_ptr<U> x)
```

AST · строки 897–900

```
899 Возвращает insert_impl( key, x.release() )
```

<a id="sym-1734473"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 904 · function

```
iterator boost::ptr_multimap_adapter::insert(iterator before,ptr_container_detail::ref_pair<F,S> p)
```

AST · строки 904–911

```
906 Вызывает this->enforce_null_policy( p.second, "Null pointer in 'ptr_multimap_adapter::insert()'" )
908 Объявляет — iterator res = insert_impl( before, p.first, this->null_policy_allocate_clone( p.second ) );
910 Возвращает res
```

<a id="sym-1734474"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 913 · function

```
iterator boost::ptr_multimap_adapter::insert(iterator before,key_type & key,mapped_type x)
```

Возвращает результат insert_impl с аргументами  before, key, x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–916

```
915 Возвращает insert_impl( before, key, x )
```

<a id="sym-1734475"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 920 · function

```
iterator boost::ptr_multimap_adapter::insert(iterator before,const key_type & key,std::auto_ptr<U> x)
```

AST · строки 920–923

```
922 Возвращает insert_impl( before, key, x.release() )
```

<a id="sym-1734476"></a>

## boost::ptr_multimap_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 927 · function

```
iterator boost::ptr_multimap_adapter::insert(iterator before,const key_type & key,std::unique_ptr<U> x)
```

AST · строки 927–930

```
929 Возвращает insert_impl( before, key, x.release() )
```

<a id="sym-1734477"></a>

## boost::ptr_multimap_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 934 · function

```
void boost::ptr_multimap_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator object,PtrMapAdapter & from)
```

Передаёт управление this->multi_transfer с аргументами  object, from . Сам вызов записан как отдельная инструкция.

AST · строки 934–938

```
937 Вызывает this->multi_transfer( object, from )
```

<a id="sym-1734478"></a>

## boost::ptr_multimap_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 941 · function

```
size_type boost::ptr_multimap_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator first,BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator last,PtrMapAdapter & from)
```

Возвращает результат this->multi_transfer с аргументами  first, last, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–946

```
945 Возвращает this->multi_transfer( first, last, from )
```

<a id="sym-1734479"></a>

## boost::ptr_multimap_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 955 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_same<Range,BOOST_DEDUCED_TYPENAME PtrMapAdapter::iterator>,size_type>::type boost::ptr_multimap_adapter::transfer(const Range & r,PtrMapAdapter & from)
```

AST · строки 955–958

```
957 Возвращает transfer( boost::begin(r), boost::end(r), from )
```

<a id="sym-1734480"></a>

## boost::ptr_multimap_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 962 · function

```
void boost::ptr_multimap_adapter::transfer(PtrMapAdapter & from)
```

AST · строки 962–966

```
964 Вызывает transfer( from.begin(), from.end(), from )
965 Вызывает BOOST_ASSERT( from.empty() )
```

<a id="sym-1734481"></a>

## boost::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_map_adapter.hpp, строка 971 · function

```
bool boost::is_null(const ptr_map_iterator<I,F,S> & i)
```

Результат определяет оператор == для левого операнда i->second и правого операнда 0.

AST · строки 971–974

```
973 Возвращает i->second == 0
```

<a id="sym-1734482"></a>

## boost::ptr_container_detail::sequence_config::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 65 · function

```
U * boost::ptr_container_detail::sequence_config::get_pointer(Iter i)
```

AST · строки 65–68

```
67 Возвращает static_cast<U*>( *i.base() )
```

<a id="sym-1734483"></a>

## boost::ptr_container_detail::sequence_config::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 72 · function

```
U * boost::ptr_container_detail::sequence_config::get_pointer(void_ptr_iterator<Iter,U> i)
```

AST · строки 72–75

```
74 Возвращает static_cast<U*>( *i.base() )
```

<a id="sym-1734484"></a>

## boost::ptr_container_detail::sequence_config::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 78 · function

```
U * boost::ptr_container_detail::sequence_config::get_pointer(Iter i)
```

AST · строки 78–81

```
80 Возвращает &*i
```

<a id="sym-1734485"></a>

## boost::ptr_container_detail::sequence_config::get_const_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 87 · function

```
const U * boost::ptr_container_detail::sequence_config::get_const_pointer(Iter i)
```

AST · строки 87–90

```
89 Возвращает static_cast<const U*>( *i.base() )
```

<a id="sym-1734486"></a>

## boost::ptr_container_detail::sequence_config::get_const_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 95 · function

```
const U * boost::ptr_container_detail::sequence_config::get_const_pointer(void_ptr_iterator<Iter,U> i)
```

AST · строки 95–98

```
97 Возвращает static_cast<const U*>( *i.base() )
```

<a id="sym-1734487"></a>

## boost::ptr_container_detail::sequence_config::get_const_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 101 · function

```
const U * boost::ptr_container_detail::sequence_config::get_const_pointer(Iter i)
```

AST · строки 101–104

```
103 Возвращает &*i
```

<a id="sym-1734488"></a>

## boost::ptr_container_detail::sequence_config::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 108 · prototype

```
boost::ptr_container_detail::sequence_config::BOOST_STATIC_CONSTANT(bool,allow_null=boost::is_nullable<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734489"></a>

## boost::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 115 · function

```
bool boost::is_null(void_ptr_iterator<Iterator,T> i)
```

AST · строки 115–118

```
117 Возвращает *i.base() == 0
```

<a id="sym-1734490"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 155 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter()
```

AST · строки 155–156

```
156 Пустое тело функции.
```

<a id="sym-1734491"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 159 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(const Allocator & a)
```

AST · строки 159–161

```
160 Инициализирует — : base_type( a )
161 Пустое тело функции.
```

<a id="sym-1734492"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 164 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(SizeType n,ptr_container_detail::fixed_length_sequence_tag tag)
```

AST · строки 164–167

```
166 Инициализирует — : base_type( n, tag )
167 Пустое тело функции.
```

<a id="sym-1734493"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 170 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(SizeType n,const Allocator & a,ptr_container_detail::fixed_length_sequence_tag tag)
```

AST · строки 170–173

```
172 Инициализирует — : base_type( n, a, tag )
173 Пустое тело функции.
```

<a id="sym-1734494"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 176 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(InputIterator first,InputIterator last)
```

AST · строки 176–178

```
177 Инициализирует — : base_type( first, last )
178 Пустое тело функции.
```

<a id="sym-1734495"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 181 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(InputIterator first,InputIterator last,const Allocator & a)
```

AST · строки 181–184

```
183 Инициализирует — : base_type( first, last, a )
184 Пустое тело функции.
```

<a id="sym-1734496"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 187 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(ForwardIterator first,ForwardIterator last,ptr_container_detail::fixed_length_sequence_tag tag)
```

AST · строки 187–191

```
190 Инициализирует — : base_type( first, last, tag )
191 Пустое тело функции.
```

<a id="sym-1734497"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 194 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(SizeType n,ForwardIterator first,ForwardIterator last,ptr_container_detail::fixed_length_sequence_tag tag)
```

AST · строки 194–199

```
198 Инициализирует — : base_type( n, first, last, tag )
199 Пустое тело функции.
```

<a id="sym-1734498"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 201 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(const ptr_sequence_adapter & r)
```

AST · строки 201–203

```
202 Инициализирует — : base_type( r )
203 Пустое тело функции.
```

<a id="sym-1734499"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 206 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(const ptr_sequence_adapter<U,VoidPtrSeq,CloneAllocator> & r)
```

AST · строки 206–208

```
207 Инициализирует — : base_type( r )
208 Пустое тело функции.
```

<a id="sym-1734500"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 210 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(const ptr_sequence_adapter & r,ptr_container_detail::fixed_length_sequence_tag tag)
```

AST · строки 210–213

```
212 Инициализирует — : base_type( r, tag )
213 Пустое тело функции.
```

<a id="sym-1734501"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 216 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(const ptr_sequence_adapter<U,VoidPtrSeq,CloneAllocator> & r,ptr_container_detail::fixed_length_sequence_tag tag)
```

AST · строки 216–219

```
218 Инициализирует — : base_type( r, tag )
219 Пустое тело функции.
```

<a id="sym-1734502"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 223 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(std::auto_ptr<PtrContainer> clone)
```

AST · строки 223–225

```
224 Инициализирует — : base_type( clone )
225 Пустое тело функции.
```

<a id="sym-1734503"></a>

## boost::ptr_sequence_adapter::ptr_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 229 · function

```
boost::ptr_sequence_adapter::ptr_sequence_adapter(std::unique_ptr<PtrContainer> clone)
```

AST · строки 229–231

```
230 Инициализирует — : base_type( std::move( clone ) )
231 Пустое тело функции.
```

<a id="sym-1734504"></a>

## boost::ptr_sequence_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 234 · function

```
ptr_sequence_adapter & boost::ptr_sequence_adapter::operator =(const ptr_sequence_adapter r)
```

Границы Ctags · строки 234–238

```
236 Вызывает this->swap( r )
237 Возвращает *this
```

<a id="sym-1734505"></a>

## boost::ptr_sequence_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 242 · function

```
ptr_sequence_adapter & boost::ptr_sequence_adapter::operator =(std::auto_ptr<PtrContainer> clone)
```

Границы Ctags · строки 242–246

```
244 Вызывает base_type::operator=( clone )
245 Возвращает *this
```

<a id="sym-1734506"></a>

## boost::ptr_sequence_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 250 · function

```
ptr_sequence_adapter & boost::ptr_sequence_adapter::operator =(std::unique_ptr<PtrContainer> clone)
```

Границы Ctags · строки 250–254

```
252 Вызывает base_type::operator=( std::move( clone ) )
253 Возвращает *this
```

<a id="sym-1734507"></a>

## boost::ptr_sequence_adapter::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 261 · function

```
void boost::ptr_sequence_adapter::push_back(value_type x)
```

AST · строки 261–267

```
263 Вызывает this->enforce_null_policy( x, "Null pointer in 'push_back()'" )
264 Объявляет — auto_type ptr( x, *this );
265 Вызывает this->base().push_back( x )
266 Вызывает ptr.release()
```

<a id="sym-1734508"></a>

## boost::ptr_sequence_adapter::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 271 · function

```
void boost::ptr_sequence_adapter::push_back(std::auto_ptr<U> x)
```

AST · строки 271–274

```
273 Вызывает push_back( x.release() )
```

<a id="sym-1734509"></a>

## boost::ptr_sequence_adapter::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 278 · function

```
void boost::ptr_sequence_adapter::push_back(std::unique_ptr<U> x)
```

AST · строки 278–281

```
280 Вызывает push_back( x.release() )
```

<a id="sym-1734510"></a>

## boost::ptr_sequence_adapter::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 284 · function

```
void boost::ptr_sequence_adapter::push_front(value_type x)
```

AST · строки 284–290

```
286 Вызывает this->enforce_null_policy( x, "Null pointer in 'push_front()'" )
287 Объявляет — auto_type ptr( x, *this );
288 Вызывает this->base().push_front( x )
289 Вызывает ptr.release()
```

<a id="sym-1734511"></a>

## boost::ptr_sequence_adapter::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 294 · function

```
void boost::ptr_sequence_adapter::push_front(std::auto_ptr<U> x)
```

AST · строки 294–297

```
296 Вызывает push_front( x.release() )
```

<a id="sym-1734512"></a>

## boost::ptr_sequence_adapter::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 301 · function

```
void boost::ptr_sequence_adapter::push_front(std::unique_ptr<U> x)
```

AST · строки 301–304

```
303 Вызывает push_front( x.release() )
```

<a id="sym-1734513"></a>

## boost::ptr_sequence_adapter::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 307 · function

```
auto_type boost::ptr_sequence_adapter::pop_back()
```

AST · строки 307–315

```
309 Вызывает BOOST_ASSERT( !this->empty() && "'pop_back()' on empty container" )
311 Объявляет — auto_type ptr( static_cast<value_type>(this->base().back()), *this );
313 Вызывает this->base().pop_back()
314 Возвращает ptr_container_detail::move( ptr )
```

<a id="sym-1734514"></a>

## boost::ptr_sequence_adapter::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 317 · function

```
auto_type boost::ptr_sequence_adapter::pop_front()
```

AST · строки 317–325

```
319 Вызывает BOOST_ASSERT( !this->empty() && "'pop_front()' on empty container" )
321 Объявляет — auto_type ptr( static_cast<value_type>(this->base().front()), *this );
323 Вызывает this->base().pop_front()
324 Возвращает ptr_container_detail::move( ptr )
```

<a id="sym-1734515"></a>

## boost::ptr_sequence_adapter::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 327 · function

```
reference boost::ptr_sequence_adapter::front()
```

AST · строки 327–334

```
329 Вызывает BOOST_ASSERT( !this->empty() && "accessing 'front()' on empty container" )
332 Вызывает BOOST_ASSERT( !::boost::is_null( this->begin() ) )
333 Возвращает *this->begin()
```

<a id="sym-1734516"></a>

## boost::ptr_sequence_adapter::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 336 · function

```
const_reference boost::ptr_sequence_adapter::front() const
```

AST · строки 336–339

```
338 Возвращает const_cast<ptr_sequence_adapter*>(this)->front()
```

<a id="sym-1734517"></a>

## boost::ptr_sequence_adapter::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 341 · function

```
reference boost::ptr_sequence_adapter::back()
```

AST · строки 341–347

```
343 Вызывает BOOST_ASSERT( !this->empty() && "accessing 'back()' on empty container" )
345 Вызывает BOOST_ASSERT( !::boost::is_null( --this->end() ) )
346 Возвращает *--this->end()
```

<a id="sym-1734518"></a>

## boost::ptr_sequence_adapter::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 349 · function

```
const_reference boost::ptr_sequence_adapter::back() const
```

AST · строки 349–352

```
351 Возвращает const_cast<ptr_sequence_adapter*>(this)->back()
```

<a id="sym-1734519"></a>

## boost::ptr_sequence_adapter::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 356 · function

```
reference boost::ptr_sequence_adapter::operator [](size_type n)
```

AST · строки 356–361

```
358 Вызывает BOOST_ASSERT( n < this->size() )
359 Вызывает BOOST_ASSERT( !this->is_null( n ) )
360 Возвращает *static_cast<value_type>( this->base()[n] )
```

<a id="sym-1734520"></a>

## boost::ptr_sequence_adapter::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 363 · function

```
const_reference boost::ptr_sequence_adapter::operator [](size_type n) const
```

AST · строки 363–368

```
365 Вызывает BOOST_ASSERT( n < this->size() )
366 Вызывает BOOST_ASSERT( !this->is_null( n ) )
367 Возвращает *static_cast<value_type>( this->base()[n] )
```

<a id="sym-1734521"></a>

## boost::ptr_sequence_adapter::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 370 · function

```
reference boost::ptr_sequence_adapter::at(size_type n)
```

AST · строки 370–376

```
372 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( n >= this->size(), bad_index, "'at()' out of bounds" )
374 Вызывает BOOST_ASSERT( !this->is_null( n ) )
375 Возвращает (*this)[n]
```

<a id="sym-1734522"></a>

## boost::ptr_sequence_adapter::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 378 · function

```
const_reference boost::ptr_sequence_adapter::at(size_type n) const
```

AST · строки 378–384

```
380 Вызывает BOOST_PTR_CONTAINER_THROW_EXCEPTION( n >= this->size(), bad_index, "'at()' out of bounds" )
382 Вызывает BOOST_ASSERT( !this->is_null( n ) )
383 Возвращает (*this)[n]
```

<a id="sym-1734523"></a>

## boost::ptr_sequence_adapter::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 388 · function

```
size_type boost::ptr_sequence_adapter::capacity() const
```

AST · строки 388–391

```
390 Возвращает this->base().capacity()
```

<a id="sym-1734524"></a>

## boost::ptr_sequence_adapter::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 393 · function

```
void boost::ptr_sequence_adapter::reserve(size_type n)
```

AST · строки 393–396

```
395 Вызывает this->base().reserve( n )
```

<a id="sym-1734525"></a>

## boost::ptr_sequence_adapter::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 398 · function

```
void boost::ptr_sequence_adapter::reverse()
```

AST · строки 398–401

```
400 Вызывает this->base().reverse()
```

<a id="sym-1734526"></a>

## boost::ptr_sequence_adapter::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 407 · function

```
void boost::ptr_sequence_adapter::assign(InputIterator first,InputIterator last)
```

AST · строки 407–411

```
409 Объявляет — base_type temp( first, last );
410 Вызывает this->swap( temp )
```

<a id="sym-1734527"></a>

## boost::ptr_sequence_adapter::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 414 · function

```
void boost::ptr_sequence_adapter::assign(const Range & r)
```

AST · строки 414–417

```
416 Вызывает assign( boost::begin(r), boost::end(r ) )
```

<a id="sym-1734528"></a>

## boost::ptr_sequence_adapter::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 421 · function

```
void boost::ptr_sequence_adapter::insert_impl(iterator before,I first,I last,std::input_iterator_tag)
```

AST · строки 421–425

```
423 Объявляет — ptr_sequence_adapter temp(first,last);
424 Вызывает transfer( before, temp )
```

<a id="sym-1734529"></a>

## boost::ptr_sequence_adapter::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 428 · function

```
void boost::ptr_sequence_adapter::insert_impl(iterator before,I first,I last,std::forward_iterator_tag)
```

AST · строки 428–434

```
430 Если ( first == last )
431   Завершает вызов без значения
432 Объявляет — scoped_deleter sd( *this, first, last );
433 Вызывает this->insert_clones_and_release( sd, before )
```

<a id="sym-1734530"></a>

## boost::ptr_sequence_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 441 · function

```
void boost::ptr_sequence_adapter::insert(iterator before,InputIterator first,InputIterator last)
```

AST с фрагментами · строки 441–445

```
443 Фрагмент с неоднозначным синтаксисом — insert_impl( before, first, last, BOOST_DEDUCED_TYPENAME iterator_category<InputIterator>::type() )
444 Операция — ;
```

<a id="sym-1734531"></a>

## boost::ptr_sequence_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 452 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<ptr_container_detail::is_pointer_or_integral<Range>>::type boost::ptr_sequence_adapter::insert(iterator before,const Range & r)
```

AST · строки 452–455

```
454 Вызывает insert( before, boost::begin(r), boost::end(r) )
```

<a id="sym-1734532"></a>

## boost::ptr_sequence_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 460 · function

```
void boost::ptr_sequence_adapter::transfer(iterator before,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator first,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator last,PtrSeqAdapter & from)
```

AST · строки 460–471

```
465 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
466 Если ( from.empty() )
467   Завершает вызов без значения
468 Вызывает this->base(). insert( before.base(), first.base(), last.base() )
470 Вызывает from.base().erase( first.base(), last.base() )
```

<a id="sym-1734533"></a>

## boost::ptr_sequence_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 474 · function

```
void boost::ptr_sequence_adapter::transfer(iterator before,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator object,PtrSeqAdapter & from)
```

AST · строки 474–483

```
478 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
479 Если ( from.empty() )
480   Завершает вызов без значения
481 Вызывает this->base().insert( before.base(), *object.base() )
482 Вызывает from.base().erase( object.base() )
```

<a id="sym-1734534"></a>

## boost::ptr_sequence_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 491 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_same<Range,BOOST_DEDUCED_TYPENAME PtrSeqAdapter::iterator>>::type boost::ptr_sequence_adapter::transfer(iterator before,const Range & r,PtrSeqAdapter & from)
```

AST · строки 491–494

```
493 Вызывает transfer( before, boost::begin(r), boost::end(r), from )
```

<a id="sym-1734535"></a>

## boost::ptr_sequence_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 498 · function

```
void boost::ptr_sequence_adapter::transfer(iterator before,PtrSeqAdapter & from)
```

AST · строки 498–507

```
500 Вызывает BOOST_ASSERT( (void*)&from != (void*)this )
501 Если ( from.empty() )
502   Завершает вызов без значения
503 Вызывает this->base(). insert( before.base(), from.begin().base(), from.end().base() )
506 Вызывает from.base().clear()
```

<a id="sym-1734536"></a>

## boost::ptr_sequence_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 511 · function

```
void boost::ptr_sequence_adapter::transfer(iterator before,value_type * from,size_type size,bool delete_from=true)
```

AST с фрагментами · строки 511–526

```
514 Вызывает BOOST_ASSERT( from != 0 )
515 Если ( delete_from )
517   Объявляет — BOOST_DEDUCED_TYPENAME base_type::scoped_deleter deleter( *this, from, size );
519   Вызывает this->base().insert( before.base(), from, from + size )
520   Вызывает deleter.release()
522 Иначе
524   Вызывает this->base().insert( before.base(), from, from + size )
```

<a id="sym-1734537"></a>

## boost::ptr_sequence_adapter::c_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 528 · function

```
value_type * boost::ptr_sequence_adapter::c_array()
```

AST · строки 528–534

```
530 Если ( this->empty() )
531   Возвращает 0
532 Объявляет — T** res = reinterpret_cast<T**>( &this->begin().base()[0] );
533 Возвращает res
```

<a id="sym-1734538"></a>

## boost::ptr_sequence_adapter::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 538 · function

```
bool boost::ptr_sequence_adapter::is_null(size_type idx) const
```

AST · строки 538–542

```
540 Вызывает BOOST_ASSERT( idx < this->size() )
541 Возвращает this->base()[idx] == 0
```

<a id="sym-1734539"></a>

## boost::ptr_sequence_adapter::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 546 · function

```
void boost::ptr_sequence_adapter::resize(size_type size)
```

AST с фрагментами · строки 546–561

```
548 Объявляет — size_type old_size = this->size();
549 Если ( old_size > size )
551   Вызывает this->erase( boost::next( this->begin(), size ), this->end() )
553 Иначе
553   Если ( size > old_size )
555     Цикл — for( ; old_size != size; ++old_size )
556       Вызывает this->push_back( new BOOST_DEDUCED_TYPENAME boost::remove_pointer<value_type>::type() )
560 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734540"></a>

## boost::ptr_sequence_adapter::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 563 · function

```
void boost::ptr_sequence_adapter::resize(size_type size,value_type to_clone)
```

AST · строки 563–577

```
565 Объявляет — size_type old_size = this->size();
566 Если ( old_size > size )
568   Вызывает this->erase( boost::next( this->begin(), size ), this->end() )
570 Иначе
570   Если ( size > old_size )
572     Цикл — for( ; old_size != size; ++old_size )
573       Вызывает this->push_back( this->null_policy_allocate_clone( to_clone ) )
576 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734541"></a>

## boost::ptr_sequence_adapter::rresize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 579 · function

```
void boost::ptr_sequence_adapter::rresize(size_type size)
```

AST с фрагментами · строки 579–595

```
581 Объявляет — size_type old_size = this->size();
582 Если ( old_size > size )
584   Вызывает this->erase( this->begin(), boost::next( this->begin(), old_size - size ) )
587 Иначе
587   Если ( size > old_size )
589     Цикл — for( ; old_size != size; ++old_size )
590       Вызывает this->push_front( new BOOST_DEDUCED_TYPENAME boost::remove_pointer<value_type>::type() )
594 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734542"></a>

## boost::ptr_sequence_adapter::rresize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 597 · function

```
void boost::ptr_sequence_adapter::rresize(size_type size,value_type to_clone)
```

AST · строки 597–612

```
599 Объявляет — size_type old_size = this->size();
600 Если ( old_size > size )
602   Вызывает this->erase( this->begin(), boost::next( this->begin(), old_size - size ) )
605 Иначе
605   Если ( size > old_size )
607     Цикл — for( ; old_size != size; ++old_size )
608       Вызывает this->push_front( this->null_policy_allocate_clone( to_clone ) )
611 Вызывает BOOST_ASSERT( this->size() == size )
```

<a id="sym-1734543"></a>

## boost::ptr_sequence_adapter::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 616 · function

```
void boost::ptr_sequence_adapter::sort(iterator first,iterator last)
```

AST · строки 616–619

```
618 Вызывает sort( first, last, std::less<T>() )
```

<a id="sym-1734544"></a>

## boost::ptr_sequence_adapter::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 621 · function

```
void boost::ptr_sequence_adapter::sort()
```

AST · строки 621–624

```
623 Вызывает sort( this->begin(), this->end() )
```

<a id="sym-1734545"></a>

## boost::ptr_sequence_adapter::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 627 · function

```
void boost::ptr_sequence_adapter::sort(iterator first,iterator last,Compare comp)
```

AST · строки 627–635

```
629 Вызывает BOOST_ASSERT( first <= last && "out of range sort()" )
630 Вызывает BOOST_ASSERT( this->begin() <= first && "out of range sort()" )
631 Вызывает BOOST_ASSERT( last <= this->end() && "out of range sort()" )
633 Вызывает std::sort( first.base(), last.base(), void_ptr_indirect_fun<Compare,T>(comp) )
```

<a id="sym-1734546"></a>

## boost::ptr_sequence_adapter::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 638 · function

```
void boost::ptr_sequence_adapter::sort(Compare comp)
```

AST · строки 638–641

```
640 Вызывает sort( this->begin(), this->end(), comp )
```

<a id="sym-1734547"></a>

## boost::ptr_sequence_adapter::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 643 · function

```
void boost::ptr_sequence_adapter::unique(iterator first,iterator last)
```

AST · строки 643–646

```
645 Вызывает unique( first, last, std::equal_to<T>() )
```

<a id="sym-1734548"></a>

## boost::ptr_sequence_adapter::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 648 · function

```
void boost::ptr_sequence_adapter::unique()
```

AST · строки 648–651

```
650 Вызывает unique( this->begin(), this->end() )
```

<a id="sym-1734549"></a>

## boost::ptr_sequence_adapter::is_not_zero_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 657 · function

```
bool boost::ptr_sequence_adapter::is_not_zero_ptr::operator ()(const U * r) const
```

Результат определяет оператор != для левого операнда r и правого операнда 0.

AST · строки 657–660

```
659 Возвращает r != 0
```

<a id="sym-1734550"></a>

## boost::ptr_sequence_adapter::void_ptr_delete_if::void_ptr_delete_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 670 · function

```
boost::ptr_sequence_adapter::void_ptr_delete_if::void_ptr_delete_if()
```

AST · строки 670–671

```
670 Инициализирует — : fun(Fun())
671 Пустое тело функции.
```

<a id="sym-1734551"></a>

## boost::ptr_sequence_adapter::void_ptr_delete_if::void_ptr_delete_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 673 · function

```
boost::ptr_sequence_adapter::void_ptr_delete_if::void_ptr_delete_if(Fun f)
```

AST · строки 673–674

```
673 Инициализирует — : fun(f)
674 Пустое тело функции.
```

<a id="sym-1734552"></a>

## boost::ptr_sequence_adapter::void_ptr_delete_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 676 · function

```
bool boost::ptr_sequence_adapter::void_ptr_delete_if::operator ()(void * r) const
```

AST · строки 676–686

```
678 Вызывает BOOST_ASSERT( r != 0 )
679 Объявляет — Arg1 arg1 = static_cast<Arg1>(r);
680 Если ( fun( *arg1 ) )
682   Вызывает clone_allocator_type::deallocate_clone( arg1 )
683   Возвращает true
685 Возвращает false
```

<a id="sym-1734553"></a>

## boost::ptr_sequence_adapter::compact_and_erase_nulls

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 690 · function

```
void boost::ptr_sequence_adapter::compact_and_erase_nulls(iterator first,iterator last)
```

AST · строки 690–698

```
692 Объявляет — typename base_type::ptr_iterator p = std::stable_partition( first.base(), last.base(), is_not_zero_ptr() );
696 Вызывает this->base().erase( p, this->end().base() )
```

<a id="sym-1734554"></a>

## boost::ptr_sequence_adapter::range_check_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 700 · function

```
void boost::ptr_sequence_adapter::range_check_impl(iterator,iterator,std::bidirectional_iterator_tag)
```

AST · строки 700–702

```
702 Пустое тело функции.
```

<a id="sym-1734555"></a>

## boost::ptr_sequence_adapter::range_check_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 704 · function

```
void boost::ptr_sequence_adapter::range_check_impl(iterator first,iterator last,std::random_access_iterator_tag)
```

AST · строки 704–710

```
707 Вызывает BOOST_ASSERT( first <= last && "out of range unique()/erase_if()" )
708 Вызывает BOOST_ASSERT( this->begin() <= first && "out of range unique()/erase_if()" )
709 Вызывает BOOST_ASSERT( last <= this->end() && "out of range unique()/erase_if)(" )
```

<a id="sym-1734556"></a>

## boost::ptr_sequence_adapter::range_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 712 · function

```
void boost::ptr_sequence_adapter::range_check(iterator first,iterator last)
```

AST с фрагментами · строки 712–716

```
714 Фрагмент с неоднозначным синтаксисом — range_check_impl( first, last, BOOST_DEDUCED_TYPENAME iterator_category<iterator>::type() )
715 Операция — ;
```

<a id="sym-1734557"></a>

## boost::ptr_sequence_adapter::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 721 · function

```
void boost::ptr_sequence_adapter::unique(iterator first,iterator last,Compare comp)
```

AST · строки 721–745

```
723 Вызывает range_check(first,last)
725 Объявляет — iterator prev = first;
726 Объявляет — iterator next = first;
727 Операция — ++next
728 Цикл — for( ; next != last; ++next )
730   Вызывает BOOST_ASSERT( !::boost::is_null(prev) )
731   Вызывает BOOST_ASSERT( !::boost::is_null(next) )
732   Если ( comp( *prev, *next ) )
734     Вызывает this->remove( next )
735     Записывает в *next.base() значение 0
737   Иначе
739     Записывает в prev значение next
744 Вызывает compact_and_erase_nulls( first, last )
```

<a id="sym-1734558"></a>

## boost::ptr_sequence_adapter::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 748 · function

```
void boost::ptr_sequence_adapter::unique(Compare comp)
```

AST · строки 748–751

```
750 Вызывает unique( this->begin(), this->end(), comp )
```

<a id="sym-1734559"></a>

## boost::ptr_sequence_adapter::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 754 · function

```
void boost::ptr_sequence_adapter::erase_if(iterator first,iterator last,Pred pred)
```

AST · строки 754–760

```
756 Вызывает range_check(first,last)
757 Вызывает this->base().erase( std::remove_if( first.base(), last.base(), void_ptr_delete_if<Pred,value_type>(pred) ), last.base() )
```

<a id="sym-1734560"></a>

## boost::ptr_sequence_adapter::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 763 · function

```
void boost::ptr_sequence_adapter::erase_if(Pred pred)
```

AST · строки 763–766

```
765 Вызывает erase_if( this->begin(), this->end(), pred )
```

<a id="sym-1734561"></a>

## boost::ptr_sequence_adapter::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 769 · function

```
void boost::ptr_sequence_adapter::merge(iterator first,iterator last,ptr_sequence_adapter & from)
```

AST · строки 769–773

```
772 Вызывает merge( first, last, from, std::less<T>() )
```

<a id="sym-1734562"></a>

## boost::ptr_sequence_adapter::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 776 · function

```
void boost::ptr_sequence_adapter::merge(iterator first,iterator last,ptr_sequence_adapter & from,BinPred pred)
```

AST · строки 776–788

```
779 Объявляет — void_ptr_indirect_fun<BinPred,T> bin_pred(pred);
780 Объявляет — size_type current_size = this->size();
781 Вызывает this->transfer( this->end(), first, last, from )
782 Объявляет — typename base_type::ptr_iterator middle = this->begin().base();
783 Вызывает std::advance(middle,current_size)
784 Вызывает std::inplace_merge( this->begin().base(), middle, this->end().base(), bin_pred )
```

<a id="sym-1734563"></a>

## boost::ptr_sequence_adapter::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 790 · function

```
void boost::ptr_sequence_adapter::merge(ptr_sequence_adapter & r)
```

AST · строки 790–794

```
792 Вызывает merge( r, std::less<T>() )
793 Вызывает BOOST_ASSERT( r.empty() )
```

<a id="sym-1734564"></a>

## boost::ptr_sequence_adapter::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_sequence_adapter.hpp, строка 797 · function

```
void boost::ptr_sequence_adapter::merge(ptr_sequence_adapter & r,BinPred pred)
```

AST · строки 797–801

```
799 Вызывает merge( r.begin(), r.end(), r, pred )
800 Вызывает BOOST_ASSERT( r.empty() )
```

<a id="sym-1734565"></a>

## boost::ptr_set::ptr_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 54 · function

```
boost::ptr_set::ptr_set()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1734566"></a>

## boost::ptr_set::ptr_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 57 · function

```
boost::ptr_set::ptr_set(const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 57–60

```
59 Инициализирует — : base_type( comp, a )
60 Пустое тело функции.
```

<a id="sym-1734567"></a>

## boost::ptr_set::ptr_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 63 · function

```
boost::ptr_set::ptr_set(InputIterator first,InputIterator last)
```

AST · строки 63–65

```
64 Инициализирует — : base_type( first, last )
65 Пустое тело функции.
```

<a id="sym-1734568"></a>

## boost::ptr_set::ptr_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 68 · function

```
boost::ptr_set::ptr_set(InputIterator first,InputIterator last,const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 68–72

```
71 Инициализирует — : base_type( first, last, comp, a )
72 Пустое тело функции.
```

<a id="sym-1734569"></a>

## boost::ptr_multiset::ptr_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 103 · function

```
boost::ptr_multiset::ptr_multiset()
```

AST · строки 103–104

```
104 Пустое тело функции.
```

<a id="sym-1734570"></a>

## boost::ptr_multiset::ptr_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 106 · function

```
boost::ptr_multiset::ptr_multiset(const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 106–109

```
108 Инициализирует — : base_type( comp, a )
109 Пустое тело функции.
```

<a id="sym-1734571"></a>

## boost::ptr_multiset::ptr_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 112 · function

```
boost::ptr_multiset::ptr_multiset(InputIterator first,InputIterator last)
```

AST · строки 112–114

```
113 Инициализирует — : base_type( first, last )
114 Пустое тело функции.
```

<a id="sym-1734572"></a>

## boost::ptr_multiset::ptr_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 117 · function

```
boost::ptr_multiset::ptr_multiset(InputIterator first,InputIterator last,const Compare & comp,const Allocator & a=Allocator ())
```

AST · строки 117–121

```
120 Инициализирует — : base_type( first, last, comp, a )
121 Пустое тело функции.
```

<a id="sym-1734573"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 136 · function

```
ptr_set<K,C,CA,A> * boost::new_clone(const ptr_set<K,C,CA,A> & r)
```

AST · строки 136–139

```
138 Возвращает r.clone().release()
```

<a id="sym-1734574"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 142 · function

```
ptr_multiset<K,C,CA,A> * boost::new_clone(const ptr_multiset<K,C,CA,A> & r)
```

AST · строки 142–145

```
144 Возвращает r.clone().release()
```

<a id="sym-1734575"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 151 · function

```
void boost::swap(ptr_set<K,C,CA,A> & l,ptr_set<K,C,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает l.swap(r)
```

<a id="sym-1734576"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set.hpp, строка 157 · function

```
void boost::swap(ptr_multiset<K,C,CA,A> & l,ptr_multiset<K,C,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает l.swap(r)
```

<a id="sym-1734577"></a>

## boost::ptr_container_detail::set_config::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 105 · function

```
Key * boost::ptr_container_detail::set_config::get_pointer(Iter i)
```

AST · строки 105–108

```
107 Возвращает static_cast<Key*>( *i.base() )
```

<a id="sym-1734578"></a>

## boost::ptr_container_detail::set_config::get_const_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 111 · function

```
const Key * boost::ptr_container_detail::set_config::get_const_pointer(Iter i)
```

AST · строки 111–114

```
113 Возвращает static_cast<const Key*>( *i.base() )
```

<a id="sym-1734579"></a>

## boost::ptr_container_detail::set_config::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 116 · prototype

```
boost::ptr_container_detail::set_config::BOOST_STATIC_CONSTANT(bool,allow_null=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734580"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 145 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base()
```

AST · строки 145–146

```
146 Пустое тело функции.
```

<a id="sym-1734581"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 149 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(SizeType n,ptr_container_detail::unordered_associative_container_tag tag)
```

AST · строки 149–152

```
151 Инициализирует — : base_type( n, tag )
152 Пустое тело функции.
```

<a id="sym-1734582"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 155 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(const Compare & comp,const Allocator & a)
```

AST · строки 155–158

```
157 Инициализирует — : base_type( comp, a )
158 Пустое тело функции.
```

<a id="sym-1734583"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 161 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 161–165

```
164 Инициализирует — : base_type( hash, pred, a )
165 Пустое тело функции.
```

<a id="sym-1734584"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 168 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(InputIterator first,InputIterator last,const Compare & comp,const Allocator & a)
```

AST · строки 168–172

```
171 Инициализирует — : base_type( first, last, comp, a )
172 Пустое тело функции.
```

<a id="sym-1734585"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 175 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 175–180

```
179 Инициализирует — : base_type( first, last, hash, pred, a )
180 Пустое тело функции.
```

<a id="sym-1734586"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 183 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(const ptr_set_adapter_base<U,Set,CA,b> & r)
```

AST · строки 183–185

```
184 Инициализирует — : base_type( r )
185 Пустое тело функции.
```

<a id="sym-1734587"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 187 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(const ptr_set_adapter_base & r)
```

AST · строки 187–189

```
188 Инициализирует — : base_type( r )
189 Пустое тело функции.
```

<a id="sym-1734588"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 193 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(std::auto_ptr<PtrContainer> clone)
```

AST · строки 193–195

```
194 Инициализирует — : base_type( clone )
195 Пустое тело функции.
```

<a id="sym-1734589"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 199 · function

```
boost::ptr_container_detail::ptr_set_adapter_base::ptr_set_adapter_base(std::unique_ptr<PtrContainer> clone)
```

AST · строки 199–201

```
200 Инициализирует — : base_type( std::move( clone ) )
201 Пустое тело функции.
```

<a id="sym-1734590"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 204 · function

```
ptr_set_adapter_base & boost::ptr_container_detail::ptr_set_adapter_base::operator =(ptr_set_adapter_base r)
```

Границы Ctags · строки 204–208

```
206 Вызывает this->swap( r )
207 Возвращает *this
```

<a id="sym-1734591"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 212 · function

```
ptr_set_adapter_base & boost::ptr_container_detail::ptr_set_adapter_base::operator =(std::auto_ptr<PtrContainer> clone)
```

Границы Ctags · строки 212–216

```
214 Вызывает base_type::operator=( clone )
215 Возвращает *this
```

<a id="sym-1734592"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 220 · function

```
ptr_set_adapter_base & boost::ptr_container_detail::ptr_set_adapter_base::operator =(std::unique_ptr<PtrContainer> clone)
```

Границы Ctags · строки 220–224

```
222 Вызывает base_type::operator=( std::move( clone ) )
223 Возвращает *this
```

<a id="sym-1734593"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 229 · function

```
size_type boost::ptr_container_detail::ptr_set_adapter_base::erase(const key_type & x)
```

AST · строки 229–239

```
231 Объявляет — key_type* key = const_cast<key_type*>(&x);
232 Объявляет — iterator i( this->base().find( key ) );
233 Если ( i == this->end() )
234   Возвращает 0u
235 Записывает в key значение static_cast<key_type*>(*i.base())
236 Объявляет — size_type res = this->base().erase( key );
237 Вызывает this->remove( key )
238 Возвращает res
```

<a id="sym-1734594"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 242 · function

```
iterator boost::ptr_container_detail::ptr_set_adapter_base::find(const key_type & x)
```

AST · строки 242–246

```
244 Возвращает iterator( this->base(). find( const_cast<key_type*>(&x) ) )
```

<a id="sym-1734595"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 248 · function

```
const_iterator boost::ptr_container_detail::ptr_set_adapter_base::find(const key_type & x) const
```

AST · строки 248–252

```
250 Возвращает const_iterator( this->base(). find( const_cast<key_type*>(&x) ) )
```

<a id="sym-1734596"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 254 · function

```
size_type boost::ptr_container_detail::ptr_set_adapter_base::count(const key_type & x) const
```

AST · строки 254–257

```
256 Возвращает this->base().count( const_cast<key_type*>(&x) )
```

<a id="sym-1734597"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 259 · function

```
iterator boost::ptr_container_detail::ptr_set_adapter_base::lower_bound(const key_type & x)
```

AST · строки 259–263

```
261 Возвращает iterator( this->base(). lower_bound( const_cast<key_type*>(&x) ) )
```

<a id="sym-1734598"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 265 · function

```
const_iterator boost::ptr_container_detail::ptr_set_adapter_base::lower_bound(const key_type & x) const
```

AST · строки 265–269

```
267 Возвращает const_iterator( this->base(). lower_bound( const_cast<key_type*>(&x) ) )
```

<a id="sym-1734599"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 271 · function

```
iterator boost::ptr_container_detail::ptr_set_adapter_base::upper_bound(const key_type & x)
```

AST · строки 271–275

```
273 Возвращает iterator( this->base(). upper_bound( const_cast<key_type*>(&x) ) )
```

<a id="sym-1734600"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 277 · function

```
const_iterator boost::ptr_container_detail::ptr_set_adapter_base::upper_bound(const key_type & x) const
```

AST · строки 277–281

```
279 Возвращает const_iterator( this->base(). upper_bound( const_cast<key_type*>(&x) ) )
```

<a id="sym-1734601"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 283 · function

```
iterator_range<iterator> boost::ptr_container_detail::ptr_set_adapter_base::equal_range(const key_type & x)
```

AST с фрагментами · строки 283–291

```
285 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator, BOOST_DEDUCED_TYPENAME base_type::ptr_iterator> p = this->base(). equal_range( const_cast<key_type*>(&x) );
289 Возвращает make_iterator_range( iterator( p.first ), iterator( p.second ) )
```

<a id="sym-1734602"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 293 · function

```
iterator_range<const_iterator> boost::ptr_container_detail::ptr_set_adapter_base::equal_range(const key_type & x) const
```

AST с фрагментами · строки 293–301

```
295 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_const_iterator, BOOST_DEDUCED_TYPENAME base_type::ptr_const_iterator> p = this->base(). equal_range( const_cast<key_type*>(&x) );
299 Возвращает make_iterator_range( const_iterator( p.first ), const_iterator( p.second ) )
```

<a id="sym-1734603"></a>

## boost::ptr_container_detail::ptr_set_adapter_base::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 304 · function

```
size_type boost::ptr_container_detail::ptr_set_adapter_base::bucket(const key_type & key) const
```

AST · строки 304–307

```
306 Возвращает this->base().bucket( const_cast<key_type*>(&key) )
```

<a id="sym-1734604"></a>

## boost::ptr_set_adapter::set_basic_clone_and_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 345 · function

```
void boost::ptr_set_adapter::set_basic_clone_and_insert(II first,II last)
```

AST · строки 345–353

```
347 Цикл с условием — while( first != last )
349   Если ( this->find( *first ) == this->end() )
350     Вызывает insert( this->null_policy_allocate_clone_from_iterator( first ) )
351   Операция — ++first
```

<a id="sym-1734605"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 356 · function

```
boost::ptr_set_adapter::ptr_set_adapter()
```

AST · строки 356–357

```
357 Пустое тело функции.
```

<a id="sym-1734606"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 360 · function

```
boost::ptr_set_adapter::ptr_set_adapter(SizeType n,ptr_container_detail::unordered_associative_container_tag tag)
```

AST · строки 360–363

```
362 Инициализирует — : base_type( n, tag )
363 Пустое тело функции.
```

<a id="sym-1734607"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 366 · function

```
boost::ptr_set_adapter::ptr_set_adapter(const Comp & comp,const allocator_type & a)
```

AST · строки 366–371

```
368 Инициализирует — : base_type( comp, a )
370 Вызывает BOOST_ASSERT( this->empty() )
```

<a id="sym-1734608"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 374 · function

```
boost::ptr_set_adapter::ptr_set_adapter(SizeType n,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 374–379

```
378 Инициализирует — : base_type( n, hash, pred, a )
379 Пустое тело функции.
```

<a id="sym-1734609"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 382 · function

```
boost::ptr_set_adapter::ptr_set_adapter(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 382–386

```
385 Инициализирует — : base_type( hash, pred, a )
386 Пустое тело функции.
```

<a id="sym-1734610"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 389 · function

```
boost::ptr_set_adapter::ptr_set_adapter(InputIterator first,InputIterator last)
```

AST · строки 389–391

```
390 Инициализирует — : base_type( first, last )
391 Пустое тело функции.
```

<a id="sym-1734611"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 394 · function

```
boost::ptr_set_adapter::ptr_set_adapter(InputIterator first,InputIterator last,const Compare & comp,const Allocator a=Allocator ())
```

AST · строки 394–401

```
397 Инициализирует — : base_type( comp, a )
399 Вызывает BOOST_ASSERT( this->empty() )
400 Вызывает set_basic_clone_and_insert( first, last )
```

<a id="sym-1734612"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 404 · function

```
boost::ptr_set_adapter::ptr_set_adapter(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 404–409

```
408 Инициализирует — : base_type( first, last, hash, pred, a )
409 Пустое тело функции.
```

<a id="sym-1734613"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 411 · function

```
boost::ptr_set_adapter::ptr_set_adapter(const ptr_set_adapter & r)
```

AST · строки 411–413

```
412 Инициализирует — : base_type( r )
413 Пустое тело функции.
```

<a id="sym-1734614"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 416 · function

```
boost::ptr_set_adapter::ptr_set_adapter(const ptr_set_adapter<U,Set,CA,b> & r)
```

AST · строки 416–418

```
417 Инициализирует — : base_type( r )
418 Пустое тело функции.
```

<a id="sym-1734615"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 422 · function

```
boost::ptr_set_adapter::ptr_set_adapter(std::auto_ptr<PtrContainer> clone)
```

AST · строки 422–424

```
423 Инициализирует — : base_type( clone )
424 Пустое тело функции.
```

<a id="sym-1734616"></a>

## boost::ptr_set_adapter::ptr_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 428 · function

```
boost::ptr_set_adapter::ptr_set_adapter(std::unique_ptr<PtrContainer> clone)
```

AST · строки 428–430

```
429 Инициализирует — : base_type( std::move( clone ) )
430 Пустое тело функции.
```

<a id="sym-1734617"></a>

## boost::ptr_set_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 434 · function

```
ptr_set_adapter & boost::ptr_set_adapter::operator =(const ptr_set_adapter<U,Set,CA,b> & r)
```

Границы Ctags · строки 434–438

```
436 Вызывает base_type::operator=( r )
437 Возвращает *this
```

<a id="sym-1734618"></a>

## boost::ptr_set_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 442 · function

```
void boost::ptr_set_adapter::operator =(std::auto_ptr<T> r)
```

AST · строки 442–445

```
444 Вызывает base_type::operator=( r )
```

<a id="sym-1734619"></a>

## boost::ptr_set_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 449 · function

```
void boost::ptr_set_adapter::operator =(std::unique_ptr<T> r)
```

AST · строки 449–452

```
451 Вызывает base_type::operator=( std::move( r ) )
```

<a id="sym-1734620"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 455 · function

```
std::pair<iterator,bool> boost::ptr_set_adapter::insert(key_type * x)
```

AST с фрагментами · строки 455–465

```
457 Вызывает this->enforce_null_policy( x, "Null pointer in 'ptr_set::insert()'" )
459 Объявляет — auto_type ptr( x, *this );
460 Объявляет — std::pair<BOOST_DEDUCED_TYPENAME base_type::ptr_iterator,bool> res = this->base().insert( x );
462 Если ( res.second )
463   Вызывает ptr.release()
464 Возвращает std::make_pair( iterator( res.first ), res.second )
```

<a id="sym-1734621"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 469 · function

```
std::pair<iterator,bool> boost::ptr_set_adapter::insert(std::auto_ptr<U> x)
```

AST · строки 469–472

```
471 Возвращает insert( x.release() )
```

<a id="sym-1734622"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 476 · function

```
std::pair<iterator,bool> boost::ptr_set_adapter::insert(std::unique_ptr<U> x)
```

AST · строки 476–479

```
478 Возвращает insert( x.release() )
```

<a id="sym-1734623"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 483 · function

```
iterator boost::ptr_set_adapter::insert(iterator where,key_type * x)
```

AST с фрагментами · строки 483–493

```
485 Вызывает this->enforce_null_policy( x, "Null pointer in 'ptr_set::insert()'" )
487 Объявляет — auto_type ptr( x, *this );
488 Объявляет — BOOST_DEDUCED_TYPENAME base_type::ptr_iterator res = this->base().insert( where.base(), x );
490 Если ( *res == x )
491   Вызывает ptr.release()
492 Возвращает iterator( res)
```

<a id="sym-1734624"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 497 · function

```
iterator boost::ptr_set_adapter::insert(iterator where,std::auto_ptr<U> x)
```

AST · строки 497–500

```
499 Возвращает insert( where, x.release() )
```

<a id="sym-1734625"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 504 · function

```
iterator boost::ptr_set_adapter::insert(iterator where,std::unique_ptr<U> x)
```

AST · строки 504–507

```
506 Возвращает insert( where, x.release() )
```

<a id="sym-1734626"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 511 · function

```
void boost::ptr_set_adapter::insert(InputIterator first,InputIterator last)
```

Передаёт управление set_basic_clone_and_insert с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает set_basic_clone_and_insert( first, last )
```

<a id="sym-1734627"></a>

## boost::ptr_set_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 522 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<ptr_container_detail::is_pointer_or_integral<Range>>::type boost::ptr_set_adapter::insert(const Range & r)
```

AST · строки 522–525

```
524 Вызывает insert( boost::begin(r), boost::end(r) )
```

<a id="sym-1734628"></a>

## boost::ptr_set_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 530 · function

```
bool boost::ptr_set_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator object,PtrSetAdapter & from)
```

Возвращает результат this->single_transfer с аргументами  object, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–534

```
533 Возвращает this->single_transfer( object, from )
```

<a id="sym-1734629"></a>

## boost::ptr_set_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 538 · function

```
size_type boost::ptr_set_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator first,BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator last,PtrSetAdapter & from)
```

Возвращает результат this->single_transfer с аргументами  first, last, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–543

```
542 Возвращает this->single_transfer( first, last, from )
```

<a id="sym-1734630"></a>

## boost::ptr_set_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 552 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_same<Range,BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator>,size_type>::type boost::ptr_set_adapter::transfer(const Range & r,PtrSetAdapter & from)
```

AST · строки 552–555

```
554 Возвращает transfer( boost::begin(r), boost::end(r), from )
```

<a id="sym-1734631"></a>

## boost::ptr_set_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 560 · function

```
size_type boost::ptr_set_adapter::transfer(PtrSetAdapter & from)
```

AST · строки 560–563

```
562 Возвращает transfer( from.begin(), from.end(), from )
```

<a id="sym-1734632"></a>

## boost::ptr_multiset_adapter::set_basic_clone_and_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 596 · function

```
void boost::ptr_multiset_adapter::set_basic_clone_and_insert(II first,II last)
```

AST · строки 596–603

```
598 Цикл с условием — while( first != last )
600   Вызывает insert( this->null_policy_allocate_clone_from_iterator( first ) )
601   Операция — ++first
```

<a id="sym-1734633"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 606 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter()
```

AST · строки 606–607

```
607 Пустое тело функции.
```

<a id="sym-1734634"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 610 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(SizeType n,ptr_container_detail::unordered_associative_container_tag tag)
```

AST · строки 610–613

```
612 Инициализирует — : base_type( n, tag )
613 Пустое тело функции.
```

<a id="sym-1734635"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 616 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(const Comp & comp,const allocator_type & a)
```

AST · строки 616–619

```
618 Инициализирует — : base_type( comp, a )
619 Пустое тело функции.
```

<a id="sym-1734636"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 622 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 622–626

```
625 Инициализирует — : base_type( hash, pred, a )
626 Пустое тело функции.
```

<a id="sym-1734637"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 629 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(InputIterator first,InputIterator last)
```

AST · строки 629–631

```
630 Инициализирует — : base_type( first, last )
631 Пустое тело функции.
```

<a id="sym-1734638"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 634 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(InputIterator first,InputIterator last,const Comp & comp,const allocator_type & a=allocator_type ())
```

AST · строки 634–640

```
637 Инициализирует — : base_type( comp, a )
639 Вызывает set_basic_clone_and_insert( first, last )
```

<a id="sym-1734639"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 643 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 643–648

```
647 Инициализирует — : base_type( first, last, hash, pred, a )
648 Пустое тело функции.
```

<a id="sym-1734640"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 651 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(const ptr_multiset_adapter<U,Set,CA,b> & r)
```

AST · строки 651–653

```
652 Инициализирует — : base_type( r )
653 Пустое тело функции.
```

<a id="sym-1734641"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 657 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(std::auto_ptr<PtrContainer> clone)
```

AST · строки 657–659

```
658 Инициализирует — : base_type( clone )
659 Пустое тело функции.
```

<a id="sym-1734642"></a>

## boost::ptr_multiset_adapter::ptr_multiset_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 663 · function

```
boost::ptr_multiset_adapter::ptr_multiset_adapter(std::unique_ptr<PtrContainer> clone)
```

AST · строки 663–665

```
664 Инициализирует — : base_type( std::move( clone ) )
665 Пустое тело функции.
```

<a id="sym-1734643"></a>

## boost::ptr_multiset_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 669 · function

```
ptr_multiset_adapter & boost::ptr_multiset_adapter::operator =(const ptr_multiset_adapter<U,Set,CA,b> & r)
```

Границы Ctags · строки 669–673

```
671 Вызывает base_type::operator=( r )
672 Возвращает *this
```

<a id="sym-1734644"></a>

## boost::ptr_multiset_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 677 · function

```
void boost::ptr_multiset_adapter::operator =(std::auto_ptr<T> r)
```

AST · строки 677–680

```
679 Вызывает base_type::operator=( r )
```

<a id="sym-1734645"></a>

## boost::ptr_multiset_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 684 · function

```
void boost::ptr_multiset_adapter::operator =(std::unique_ptr<T> r)
```

AST · строки 684–687

```
686 Вызывает base_type::operator=( std::move( r ) )
```

<a id="sym-1734646"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 690 · function

```
iterator boost::ptr_multiset_adapter::insert(iterator before,key_type * x)
```

Возвращает результат base_type::insert с аргументами  before, x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает base_type::insert( before, x )
```

<a id="sym-1734647"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 697 · function

```
iterator boost::ptr_multiset_adapter::insert(iterator before,std::auto_ptr<U> x)
```

AST · строки 697–700

```
699 Возвращает insert( before, x.release() )
```

<a id="sym-1734648"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 704 · function

```
iterator boost::ptr_multiset_adapter::insert(iterator before,std::unique_ptr<U> x)
```

AST · строки 704–707

```
706 Возвращает insert( before, x.release() )
```

<a id="sym-1734649"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 710 · function

```
iterator boost::ptr_multiset_adapter::insert(key_type * x)
```

AST с фрагментами · строки 710–719

```
712 Вызывает this->enforce_null_policy( x, "Null pointer in 'ptr_multiset::insert()'" )
714 Объявляет — auto_type ptr( x, *this );
715 Объявляет — BOOST_DEDUCED_TYPENAME base_type::ptr_iterator res = this->base().insert( x );
717 Вызывает ptr.release()
718 Возвращает iterator( res )
```

<a id="sym-1734650"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 723 · function

```
iterator boost::ptr_multiset_adapter::insert(std::auto_ptr<U> x)
```

AST · строки 723–726

```
725 Возвращает insert( x.release() )
```

<a id="sym-1734651"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 730 · function

```
iterator boost::ptr_multiset_adapter::insert(std::unique_ptr<U> x)
```

AST · строки 730–733

```
732 Возвращает insert( x.release() )
```

<a id="sym-1734652"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 737 · function

```
void boost::ptr_multiset_adapter::insert(InputIterator first,InputIterator last)
```

Передаёт управление set_basic_clone_and_insert с аргументами  first, last . Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает set_basic_clone_and_insert( first, last )
```

<a id="sym-1734653"></a>

## boost::ptr_multiset_adapter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 748 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<ptr_container_detail::is_pointer_or_integral<Range>>::type boost::ptr_multiset_adapter::insert(const Range & r)
```

AST · строки 748–751

```
750 Вызывает insert( boost::begin(r), boost::end(r) )
```

<a id="sym-1734654"></a>

## boost::ptr_multiset_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 756 · function

```
void boost::ptr_multiset_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator object,PtrSetAdapter & from)
```

Передаёт управление this->multi_transfer с аргументами  object, from . Сам вызов записан как отдельная инструкция.

AST · строки 756–760

```
759 Вызывает this->multi_transfer( object, from )
```

<a id="sym-1734655"></a>

## boost::ptr_multiset_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 763 · function

```
size_type boost::ptr_multiset_adapter::transfer(BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator first,BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator last,PtrSetAdapter & from)
```

Возвращает результат this->multi_transfer с аргументами  first, last, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–768

```
767 Возвращает this->multi_transfer( first, last, from )
```

<a id="sym-1734656"></a>

## boost::ptr_multiset_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 776 · function

```
BOOST_DEDUCED_TYPENAME boost::disable_if<boost::is_same<Range,BOOST_DEDUCED_TYPENAME PtrSetAdapter::iterator>,size_type>::type boost::ptr_multiset_adapter::transfer(const Range & r,PtrSetAdapter & from)
```

AST · строки 776–779

```
778 Возвращает transfer( boost::begin(r), boost::end(r), from )
```

<a id="sym-1734657"></a>

## boost::ptr_multiset_adapter::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_set_adapter.hpp, строка 784 · function

```
void boost::ptr_multiset_adapter::transfer(PtrSetAdapter & from)
```

AST · строки 784–788

```
786 Вызывает transfer( from.begin(), from.end(), from )
787 Вызывает BOOST_ASSERT( from.empty() )
```

<a id="sym-1734658"></a>

## boost::ptr_unordered_map::ptr_unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 84 · function

```
boost::ptr_unordered_map::ptr_unordered_map()
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-1734659"></a>

## boost::ptr_unordered_map::ptr_unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 87 · function

```
boost::ptr_unordered_map::ptr_unordered_map(size_type n)
```

AST · строки 87–89

```
88 Инициализирует — : base_type( n, ptr_container_detail::unordered_associative_container_tag() )
89 Пустое тело функции.
```

<a id="sym-1734660"></a>

## boost::ptr_unordered_map::ptr_unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 91 · function

```
boost::ptr_unordered_map::ptr_unordered_map(size_type n,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 91–96

```
95 Инициализирует — : base_type( n, comp, pred, a )
96 Пустое тело функции.
```

<a id="sym-1734661"></a>

## boost::ptr_unordered_map::ptr_unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 99 · function

```
boost::ptr_unordered_map::ptr_unordered_map(InputIterator first,InputIterator last)
```

AST · строки 99–101

```
100 Инициализирует — : base_type( first, last )
101 Пустое тело функции.
```

<a id="sym-1734662"></a>

## boost::ptr_unordered_map::ptr_unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 104 · function

```
boost::ptr_unordered_map::ptr_unordered_map(InputIterator first,InputIterator last,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 104–109

```
108 Инициализирует — : base_type( first, last, comp, pred, a )
109 Пустое тело функции.
```

<a id="sym-1734663"></a>

## boost::ptr_unordered_map::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 111 · function

```
boost::ptr_unordered_map::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE(ptr_unordered_map,base_type,this_type)
```

Границы Ctags · строки 111–117

```
117 Пустое тело функции.
```

<a id="sym-1734664"></a>

## boost::ptr_unordered_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 119 · function

```
ptr_unordered_map & boost::ptr_unordered_map::operator =(ptr_unordered_map r)
```

Границы Ctags · строки 119–123

```
121 Вызывает this->swap( r )
122 Возвращает *this
```

<a id="sym-1734665"></a>

## boost::ptr_unordered_multimap::ptr_unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 178 · function

```
boost::ptr_unordered_multimap::ptr_unordered_multimap()
```

AST · строки 178–179

```
179 Пустое тело функции.
```

<a id="sym-1734666"></a>

## boost::ptr_unordered_multimap::ptr_unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 181 · function

```
boost::ptr_unordered_multimap::ptr_unordered_multimap(size_type n)
```

AST · строки 181–183

```
182 Инициализирует — : base_type( n, ptr_container_detail::unordered_associative_container_tag() )
183 Пустое тело функции.
```

<a id="sym-1734667"></a>

## boost::ptr_unordered_multimap::ptr_unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 185 · function

```
boost::ptr_unordered_multimap::ptr_unordered_multimap(size_type n,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 185–190

```
189 Инициализирует — : base_type( n, comp, pred, a )
190 Пустое тело функции.
```

<a id="sym-1734668"></a>

## boost::ptr_unordered_multimap::ptr_unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 193 · function

```
boost::ptr_unordered_multimap::ptr_unordered_multimap(InputIterator first,InputIterator last)
```

AST · строки 193–195

```
194 Инициализирует — : base_type( first, last )
195 Пустое тело функции.
```

<a id="sym-1734669"></a>

## boost::ptr_unordered_multimap::ptr_unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 198 · function

```
boost::ptr_unordered_multimap::ptr_unordered_multimap(InputIterator first,InputIterator last,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 198–203

```
202 Инициализирует — : base_type( first, last, comp, pred, a )
203 Пустое тело функции.
```

<a id="sym-1734670"></a>

## boost::ptr_unordered_multimap::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 205 · function

```
boost::ptr_unordered_multimap::BOOST_PTR_CONTAINER_DEFINE_RELEASE_AND_CLONE(ptr_unordered_multimap,base_type,this_type)
```

Границы Ctags · строки 205–211

```
211 Пустое тело функции.
```

<a id="sym-1734671"></a>

## boost::ptr_unordered_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 213 · function

```
ptr_unordered_multimap & boost::ptr_unordered_multimap::operator =(ptr_unordered_multimap r)
```

Границы Ctags · строки 213–217

```
215 Вызывает this->swap( r )
216 Возвращает *this
```

<a id="sym-1734672"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 225 · function

```
ptr_unordered_map<K,T,H,P,CA,A> * boost::new_clone(const ptr_unordered_map<K,T,H,P,CA,A> & r)
```

AST · строки 225–228

```
227 Возвращает r.clone().release()
```

<a id="sym-1734673"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 232 · function

```
ptr_unordered_multimap<K,T,H,P,CA,A> * boost::new_clone(const ptr_unordered_multimap<K,T,H,P,CA,A> & r)
```

AST · строки 232–235

```
234 Возвращает r.clone().release()
```

<a id="sym-1734674"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 241 · function

```
void boost::swap(ptr_unordered_map<K,T,H,P,CA,A> & l,ptr_unordered_map<K,T,H,P,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 241–245

```
244 Вызывает l.swap(r)
```

<a id="sym-1734675"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_map.hpp, строка 248 · function

```
void boost::swap(ptr_unordered_multimap<K,T,H,P,CA,A> & l,ptr_unordered_multimap<K,T,H,P,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 248–252

```
251 Вызывает l.swap(r)
```

<a id="sym-1734676"></a>

## boost::ptr_unordered_set::ptr_unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 87 · function

```
boost::ptr_unordered_set::ptr_unordered_set()
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-1734677"></a>

## boost::ptr_unordered_set::ptr_unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 90 · function

```
boost::ptr_unordered_set::ptr_unordered_set(size_type n)
```

AST · строки 90–92

```
91 Инициализирует — : base_type( n, ptr_container_detail::unordered_associative_container_tag() )
92 Пустое тело функции.
```

<a id="sym-1734678"></a>

## boost::ptr_unordered_set::ptr_unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 94 · function

```
boost::ptr_unordered_set::ptr_unordered_set(size_type n,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 94–99

```
98 Инициализирует — : base_type( n, comp, pred, a )
99 Пустое тело функции.
```

<a id="sym-1734679"></a>

## boost::ptr_unordered_set::ptr_unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 102 · function

```
boost::ptr_unordered_set::ptr_unordered_set(InputIterator first,InputIterator last)
```

AST · строки 102–104

```
103 Инициализирует — : base_type( first, last )
104 Пустое тело функции.
```

<a id="sym-1734680"></a>

## boost::ptr_unordered_set::ptr_unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 107 · function

```
boost::ptr_unordered_set::ptr_unordered_set(InputIterator first,InputIterator last,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 107–112

```
111 Инициализирует — : base_type( first, last, comp, pred, a )
112 Пустое тело функции.
```

<a id="sym-1734681"></a>

## boost::ptr_unordered_multiset::ptr_unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 176 · function

```
boost::ptr_unordered_multiset::ptr_unordered_multiset()
```

AST · строки 176–177

```
177 Пустое тело функции.
```

<a id="sym-1734682"></a>

## boost::ptr_unordered_multiset::ptr_unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 179 · function

```
boost::ptr_unordered_multiset::ptr_unordered_multiset(size_type n)
```

AST · строки 179–181

```
180 Инициализирует — : base_type( n, ptr_container_detail::unordered_associative_container_tag() )
181 Пустое тело функции.
```

<a id="sym-1734683"></a>

## boost::ptr_unordered_multiset::ptr_unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 183 · function

```
boost::ptr_unordered_multiset::ptr_unordered_multiset(size_type n,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 183–188

```
187 Инициализирует — : base_type( n, comp, pred, a )
188 Пустое тело функции.
```

<a id="sym-1734684"></a>

## boost::ptr_unordered_multiset::ptr_unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 191 · function

```
boost::ptr_unordered_multiset::ptr_unordered_multiset(InputIterator first,InputIterator last)
```

AST · строки 191–193

```
192 Инициализирует — : base_type( first, last )
193 Пустое тело функции.
```

<a id="sym-1734685"></a>

## boost::ptr_unordered_multiset::ptr_unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 196 · function

```
boost::ptr_unordered_multiset::ptr_unordered_multiset(InputIterator first,InputIterator last,const Hash & comp,const Pred & pred=Pred (),const Allocator & a=Allocator ())
```

AST · строки 196–201

```
200 Инициализирует — : base_type( first, last, comp, pred, a )
201 Пустое тело функции.
```

<a id="sym-1734686"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 217 · function

```
ptr_unordered_set<K,H,P,CA,A> * boost::new_clone(const ptr_unordered_set<K,H,P,CA,A> & r)
```

AST · строки 217–220

```
219 Возвращает r.clone().release()
```

<a id="sym-1734687"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 224 · function

```
ptr_unordered_multiset<K,H,P,CA,A> * boost::new_clone(const ptr_unordered_multiset<K,H,P,CA,A> & r)
```

AST · строки 224–227

```
226 Возвращает r.clone().release()
```

<a id="sym-1734688"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 233 · function

```
void boost::swap(ptr_unordered_set<K,H,P,CA,A> & l,ptr_unordered_set<K,H,P,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 233–237

```
236 Вызывает l.swap(r)
```

<a id="sym-1734689"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_unordered_set.hpp, строка 240 · function

```
void boost::swap(ptr_unordered_multiset<K,H,P,CA,A> & l,ptr_unordered_multiset<K,H,P,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 240–244

```
243 Вызывает l.swap(r)
```

<a id="sym-1734690"></a>

## boost::ptr_vector::BOOST_PTR_CONTAINER_DEFINE_SEQEUENCE_MEMBERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_vector.hpp, строка 64 · function

```
boost::ptr_vector::BOOST_PTR_CONTAINER_DEFINE_SEQEUENCE_MEMBERS(ptr_vector,base_class,this_type)
```

Границы Ctags · строки 64–73

```
72 Вызывает this->base().reserve( n )
```

<a id="sym-1734691"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_vector.hpp, строка 80 · function

```
ptr_vector<T,CA,A> * boost::new_clone(const ptr_vector<T,CA,A> & r)
```

AST · строки 80–83

```
82 Возвращает r.clone().release()
```

<a id="sym-1734692"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/ptr_vector.hpp, строка 89 · function

```
void boost::swap(ptr_vector<T,CA,A> & l,ptr_vector<T,CA,A> & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает l.swap(r)
```

<a id="sym-1734693"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_array.hpp, строка 19 · function

```
void boost::serialization::save(Archive & ar,const ptr_array<T,N,CloneAllocator> & c,unsigned int)
```

Передаёт управление ptr_container_detail::save_helper с аргументами ar, c. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает ptr_container_detail::save_helper(ar, c)
```

<a id="sym-1734694"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_array.hpp, строка 25 · function

```
void boost::serialization::load(Archive & ar,ptr_array<T,N,CloneAllocator> & c,unsigned int)
```

AST с фрагментами · строки 25–36

```
27 Операция — typedef ptr_array<T, N, CloneAllocator> container_type;
28 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::size_type size_type;
30 Цикл — for(size_type i = 0u; i != N; ++i)
32   Объявляет — T* p;
33   Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::item(), p )
34   Вызывает c.replace(i, p)
```

<a id="sym-1734695"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_array.hpp, строка 39 · function

```
void boost::serialization::serialize(Archive & ar,ptr_array<T,N,CloneAllocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734696"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_circular_buffer.hpp, строка 25 · function

```
void boost::serialization::load(Archive & ar,ptr_circular_buffer<T,CloneAllocator,Allocator> & c,unsigned int version)
```

AST с фрагментами · строки 25–35

```
27 Операция — typedef ptr_circular_buffer<T, CloneAllocator, Allocator> container_type;
28 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::size_type size_type;
30 Объявляет — size_type n;
31 Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::count(), n )
32 Вызывает c.reserve(n)
34 Вызывает ptr_container_detail::load_helper(ar, c, n)
```

<a id="sym-1734697"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_circular_buffer.hpp, строка 38 · function

```
void boost::serialization::serialize(Archive & ar,ptr_circular_buffer<T,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734698"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_deque.hpp, строка 19 · function

```
void boost::serialization::serialize(Archive & ar,ptr_deque<T,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734699"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_list.hpp, строка 19 · function

```
void boost::serialization::serialize(Archive & ar,ptr_list<T,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734700"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_map.hpp, строка 19 · function

```
void boost::serialization::serialize(Archive & ar,ptr_map<Key,T,Compare,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734701"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_map.hpp, строка 25 · function

```
void boost::serialization::serialize(Archive & ar,ptr_multimap<Key,T,Compare,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734702"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_set.hpp, строка 19 · function

```
void boost::serialization::serialize(Archive & ar,ptr_set<T,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734703"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_set.hpp, строка 25 · function

```
void boost::serialization::serialize(Archive & ar,ptr_multiset<T,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734704"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_unordered_map.hpp, строка 25 · function

```
void boost::serialization::serialize(Archive & ar,ptr_unordered_map<Key,T,Hash,Pred,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734705"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_unordered_map.hpp, строка 31 · function

```
void boost::serialization::serialize(Archive & ar,ptr_unordered_multimap<Key,T,Hash,Pred,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734706"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_unordered_set.hpp, строка 25 · function

```
void boost::serialization::serialize(Archive & ar,ptr_unordered_set<T,Hash,Pred,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734707"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_unordered_set.hpp, строка 31 · function

```
void boost::serialization::serialize(Archive & ar,ptr_unordered_multiset<T,Hash,Pred,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734708"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_vector.hpp, строка 19 · function

```
void boost::serialization::load(Archive & ar,ptr_vector<T,CloneAllocator,Allocator> & c,unsigned int)
```

AST с фрагментами · строки 19–29

```
21 Операция — typedef ptr_vector<T, CloneAllocator, Allocator> container_type;
22 Операция — typedef BOOST_DEDUCED_TYPENAME container_type::size_type size_type;
24 Объявляет — size_type n;
25 Операция — ar >> boost::serialization::make_nvp( ptr_container_detail::count(), n )
26 Вызывает c.reserve(n)
28 Вызывает ptr_container_detail::load_helper(ar, c, n)
```

<a id="sym-1734709"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/serialize_ptr_vector.hpp, строка 32 · function

```
void boost::serialization::serialize(Archive & ar,ptr_vector<T,CloneAllocator,Allocator> & c,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает core::split_free(ar, c, version)
```

<a id="sym-1734710"></a>

## boost::python::arg_from_python::arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 37 · prototype

```
boost::python::arg_from_python::arg_from_python(PyObject *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1717.md#sym-1716494) · [вариант 2](symbols-1735.md#sym-1734711) · [вариант 3](symbols-1735.md#sym-1734714) · [вариант 4](symbols-1735.md#sym-1734717)

<a id="sym-1734711"></a>

## boost::python::arg_from_python::arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 46 · function

```
boost::python::arg_from_python::arg_from_python(PyObject * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ARG_FROM_PYTHON_DWA2002128_HPP
```

AST · строки 46–46

```
46 Инициализирует — : m_source(p)
46 Пустое тело функции.
```

<a id="sym-1734712"></a>

## boost::python::arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 47 · function

```
bool boost::python::arg_from_python::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1734713"></a>

## boost::python::arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 48 · function

```
PyObject * boost::python::arg_from_python::operator ()() const
```

AST · строки 48–48

```
48 Возвращает m_source
```

<a id="sym-1734714"></a>

## boost::python::arg_from_python::arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 58 · function

```
boost::python::arg_from_python::arg_from_python(PyObject * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ARG_FROM_PYTHON_DWA2002128_HPP
```

AST · строки 58–58

```
58 Инициализирует — : m_source(p)
58 Пустое тело функции.
```

<a id="sym-1734715"></a>

## boost::python::arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 59 · function

```
bool boost::python::arg_from_python::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1734716"></a>

## boost::python::arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 60 · function

```
PyObject * const & boost::python::arg_from_python::operator ()() const
```

Границы Ctags · строки 60–60

```
60 Возвращает m_source
```

<a id="sym-1734717"></a>

## boost::python::arg_from_python::arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/arg_from_python.hpp, строка 69 · function

```
boost::python::arg_from_python::arg_from_python(PyObject * source)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ARG_FROM_PYTHON_DWA2002128_HPP
```

AST · строки 69–72

```
70 Инициализирует — : base(source)
71 Пустое тело функции.
```

<a id="sym-1734718"></a>

## boost::python::detail::keywords_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 39 · prototype

```
boost::python::detail::keywords_base::BOOST_STATIC_CONSTANT(std::size_t,size=nkeywords)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734719"></a>

## boost::python::detail::keywords_base::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 41 · function

```
keyword_range boost::python::detail::keywords_base::range() const
```

Возвращает результат keyword_range с аргументами elements, elements + nkeywords. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает keyword_range(elements, elements + nkeywords)
```

<a id="sym-1734720"></a>

## boost::python::detail::keywords_base::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 49 · prototype

```
keywords<nkeywords+1> boost::python::detail::keywords_base::operator ,(python::arg const & k) const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734725)

<a id="sym-1734721"></a>

## boost::python::detail::keywords_base::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 52 · prototype

```
keywords<nkeywords+1> boost::python::detail::keywords_base::operator ,(char const * name) const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734726)

<a id="sym-1734722"></a>

## boost::python::detail::keywords::keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 63 · function

```
boost::python::detail::keywords::keywords(char const * name)
```

AST · строки 63–66

```
65 Записывает в elements[0].name значение name
```

<a id="sym-1734723"></a>

## boost::python::detail::keywords::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 69 · function

```
python::arg & boost::python::detail::keywords::operator =(T const & value)
```

Границы Ctags · строки 69–74

```
71 Объявляет — object z(value);
72 Записывает в elements[0].default_value значение handle<>(python::borrowed(object(value).ptr()))
73 Возвращает *this
```

<a id="sym-1734724"></a>

## boost::python::detail::keywords::operator detail::keyword const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 76 · function

```
boost::python::detail::keywords::operator detail::keyword const&() const
```

Возвращает результат индексирования elements значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа elements.

Границы Ctags · строки 76–79

```
78 Возвращает elements[0]
```

<a id="sym-1734725"></a>

## boost::python::detail::keywords_base::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 85 · function

```
keywords<nkeywords+1> boost::python::detail::keywords_base::operator ,(python::arg const & k) const
```

AST · строки 85–92

```
87 Объявляет — keywords<nkeywords> const& l = *static_cast<keywords<nkeywords> const*>(this);
88 Объявляет — python::detail::keywords<nkeywords+1> res;
89 Вызывает std::copy(l.elements, l.elements+nkeywords, res.elements)
90 Записывает в res.elements[nkeywords] значение k.elements[0]
91 Возвращает res
```

<a id="sym-1734726"></a>

## boost::python::detail::keywords_base::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 97 · function

```
keywords<nkeywords+1> boost::python::detail::keywords_base::operator ,(char const * name) const
```

AST с фрагментами · строки 97–100

```
99 Возвращает this->operator,(python::arg(name))
```

<a id="sym-1734727"></a>

## boost::python::detail::is_keywords::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 105 · prototype

```
boost::python::detail::is_keywords::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734728"></a>

## boost::python::detail::is_keywords::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 111 · prototype

```
boost::python::detail::is_keywords::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734729"></a>

## boost::python::detail::is_reference_to_keywords::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 116 · prototype

```
boost::python::detail::is_reference_to_keywords::BOOST_STATIC_CONSTANT(bool,is_ref=detail::is_reference<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734730"></a>

## boost::python::detail::is_reference_to_keywords::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 119 · prototype

```
boost::python::detail::is_reference_to_keywords::BOOST_STATIC_CONSTANT(bool,is_key=is_keywords<key_t>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734731"></a>

## boost::python::detail::is_reference_to_keywords::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 120 · prototype

```
boost::python::detail::is_reference_to_keywords::BOOST_STATIC_CONSTANT(bool,value=(is_ref & is_key))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734732"></a>

## boost::python::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args.hpp, строка 127 · function

```
detail::keywords<1> boost::python::args(char const * name)
```

AST · строки 127–130

```
129 Возвращает detail::keywords<1>(name)
```

<a id="sym-1734733"></a>

## boost::python::detail::keyword::keyword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args_fwd.hpp, строка 21 · function

```
boost::python::detail::keyword::keyword(char const * name_=0)
```

AST · строки 21–23

```
22 Инициализирует — : name(name_)
23 Пустое тело функции.
```

<a id="sym-1734734"></a>

## boost::python::detail::keywords::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args_fwd.hpp, строка 36 · prototype

```
boost::python::detail::keywords::BOOST_STATIC_CONSTANT(std::size_t,size=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734735"></a>

## boost::python::detail::keywords::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/args_fwd.hpp, строка 37 · function

```
keyword_range boost::python::detail::keywords::range()
```

Возвращает результат keyword_range без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает keyword_range()
```

<a id="sym-1734736"></a>

## boost::python::back_reference::back_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 24 · prototype

```
boost::python::back_reference::back_reference(PyObject *,T)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734741)

<a id="sym-1734737"></a>

## boost::python::back_reference::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 25 · prototype

```
source_t const & boost::python::back_reference::source() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734742)

<a id="sym-1734738"></a>

## boost::python::back_reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 26 · prototype

```
T boost::python::back_reference::get() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734743)

<a id="sym-1734739"></a>

## boost::python::is_back_reference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 36 · prototype

```
boost::python::is_back_reference::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734740"></a>

## boost::python::is_back_reference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 43 · prototype

```
boost::python::is_back_reference::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734741"></a>

## boost::python::back_reference::back_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 51 · function

```
boost::python::back_reference::back_reference(PyObject * p,T x)
```

AST · строки 51–55

```
52 Инициализирует — : m_source(detail::borrowed_reference(p)) , m_value(x)
54 Пустое тело функции.
```

<a id="sym-1734742"></a>

## boost::python::back_reference::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 58 · function

```
back_reference<T>::source_t const & boost::python::back_reference::source() const
```

Границы Ctags · строки 58–61

```
60 Возвращает m_source
```

<a id="sym-1734743"></a>

## boost::python::back_reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/back_reference.hpp, строка 64 · function

```
T boost::python::back_reference::get() const
```

AST · строки 64–67

```
66 Возвращает m_value
```

<a id="sym-1734744"></a>

## boost::python::borrowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/borrowed.hpp, строка 14 · function

```
python::detail::borrowed<T> * boost::python::borrowed(T * p)
```

AST · строки 14–17

```
16 Возвращает (detail::borrowed<T>*)p
```

<a id="sym-1734745"></a>

## boost::python::detail::upcast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 19 · prototype

```
Target * boost::python::detail::upcast_impl(Source *,Target *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734753)

<a id="sym-1734746"></a>

## boost::python::detail::upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 22 · function

```
Target * boost::python::detail::upcast(Source * p,yes_convertible,no_convertible,Target *)
```

AST · строки 22–25

```
24 Возвращает p
```

<a id="sym-1734747"></a>

## boost::python::detail::upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 28 · function

```
Target * boost::python::detail::upcast(Source * p,no_convertible,no_convertible,Target *)
```

AST · строки 28–33

```
30 Операция — typedef typename base_type_traits<Source>::type base;
32 Возвращает detail::upcast_impl((base*)p, (Target*)0)
```

<a id="sym-1734748"></a>

## boost::python::detail::upcaster::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 39 · function

```
T * boost::python::detail::upcaster::execute(T * x,T *)
```

AST · строки 39–39

```
39 Возвращает x
```

<a id="sym-1734749"></a>

## boost::python::detail::upcaster::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 46 · function

```
Target * boost::python::detail::upcaster::execute(Source * x,Target *)
```

AST · строки 46–52

```
48 Возвращает detail::upcast( x, detail::convertible<Target*>::check(x) , detail::convertible<Source*>::check((Target*)0) , (Target*)0)
```

<a id="sym-1734750"></a>

## boost::python::detail::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 57 · function

```
Target * boost::python::detail::downcast(Source * p,yes_convertible)
```

AST · строки 57–60

```
59 Возвращает static_cast<Target*>(p)
```

<a id="sym-1734751"></a>

## boost::python::detail::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 63 · function

```
Target * boost::python::detail::downcast(Source * p,no_convertible,boost::type<Target> * =0)
```

AST · строки 63–67

```
65 Операция — typedef typename base_type_traits<Source>::type base;
66 Возвращает (Target*)detail::downcast<base>(p, convertible<Source*>::check((base*)0))
```

<a id="sym-1734752"></a>

## boost::python::detail::assert_castable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 70 · function

```
void boost::python::detail::assert_castable(boost::type<T> * =0)
```

Границы Ctags с фрагментами · строки 70–73

```
72 Операция — typedef char must_be_a_complete_type[sizeof(T)]
72 Операция — BOOST_ATTRIBUTE_UNUSED
```

<a id="sym-1734753"></a>

## boost::python::detail::upcast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 76 · function

```
Target * boost::python::detail::upcast_impl(Source * x,Target *)
```

AST · строки 76–83

```
78 Операция — typedef typename detail::add_cv<Source>::type src_t;
79 Операция — typedef typename detail::add_cv<Target>::type target_t;
80 Объявляет — bool const same = detail::is_same<src_t,target_t>::value;
82 Возвращает detail::upcaster<same>::execute(x, (Target*)0)
```

<a id="sym-1734754"></a>

## boost::python::upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 87 · function

```
Target * boost::python::upcast(Source * x,Target * =0)
```

AST · строки 87–93

```
89 Вызывает detail::assert_castable<Source>()
90 Вызывает detail::assert_castable<Target>()
91 Возвращает detail::upcast_impl(x, (Target*)0)
```

<a id="sym-1734755"></a>

## boost::python::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/cast.hpp, строка 96 · function

```
Target * boost::python::downcast(Source * x,Target * =0)
```

AST · строки 96–101

```
98 Вызывает detail::assert_castable<Source>()
99 Вызывает detail::assert_castable<Target>()
100 Возвращает detail::downcast<Target>(x, detail::convertible<Source*>::check((Target*)0))
```

<a id="sym-1734756"></a>

## boost::python::detail::write_type_id::write_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 68 · function

```
boost::python::detail::write_type_id::write_type_id(type_info ** p)
```

AST · строки 68–68

```
68 Инициализирует — : p(p)
68 Пустое тело функции.
```

<a id="sym-1734757"></a>

## boost::python::detail::write_type_id::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 72 · function

```
void boost::python::detail::write_type_id::operator ()(T *) const
```

AST · строки 72–75

```
74 Записывает в *(*p)++ значение type_id<T>()
```

<a id="sym-1734758"></a>

## boost::python::detail::error::not_a_derived_class_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 127 · function

```
void boost::python::detail::error::not_a_derived_class_member(Default)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1734759"></a>

## boost::python::detail::error::virtual_function_default::must_be_derived_class_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 134 · function

```
void boost::python::detail::error::virtual_function_default::must_be_derived_class_member(Default const &)
```

AST с фрагментами · строки 134–143

```
138 Ветка препроцессора — # if !BOOST_WORKAROUND(__MWERKS__, <= 0x2407)
139   Операция — typedef typename assertion<detail::is_polymorphic<T> >::failed test1 BOOST_ATTRIBUTE_UNUSED;
141 Операция — typedef typename assertion<detail::is_member_function_pointer<Fn> >::failed test2 BOOST_ATTRIBUTE_UNUSED;
142 Вызывает not_a_derived_class_member<Default>(Fn())
```

<a id="sym-1734760"></a>

## boost::python::class_::id_vector::id_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 172 · function

```
boost::python::class_::id_vector::id_vector()
```

AST · строки 172–180

```
175 Записывает в ids[0] значение detail::unwrap_type_id((W*)0, (W*)0)
178 Объявляет — type_info* p = ids + 1;
179 Вызывает mpl::for_each(detail::write_type_id(&p), (bases*)0, (add_pointer<mpl::_>*)0)
```

<a id="sym-1734761"></a>

## boost::python::class_::id_vector::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 182 · prototype

```
boost::python::class_::id_vector::BOOST_STATIC_CONSTANT(std::size_t,size=mpl::size<bases>::value+1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734762"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 191 · prototype

```
boost::python::class_::class_(char const * name,char const * doc=0)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734802)

Комментарий исходника

```
Construct with the class name, with or without docstring, and default __init__() function
```

<a id="sym-1734763"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 194 · prototype

```
boost::python::class_::class_(char const * name,no_init_t)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734803)

Комментарий исходника

```
Construct with class name, no docstring, and an uncallable __init__ function
```

<a id="sym-1734764"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 197 · prototype

```
boost::python::class_::class_(char const * name,char const * doc,no_init_t)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734804)

Комментарий исходника

```
Construct with class name, docstring, and an uncallable __init__ function
```

<a id="sym-1734765"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 201 · function

```
boost::python::class_::class_(char const * name,init_base<DerivedT> const & i)
```

AST · строки 201–205

```
202 Инициализирует — : base(name, id_vector::size, id_vector().ids)
204 Вызывает this->initialize(i)
```

<a id="sym-1734766"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 209 · function

```
boost::python::class_::class_(char const * name,char const * doc,init_base<DerivedT> const & i)
```

AST · строки 209–213

```
210 Инициализирует — : base(name, id_vector::size, id_vector().ids, doc)
212 Вызывает this->initialize(i)
```

<a id="sym-1734767"></a>

## boost::python::class_::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 219 · function

```
self & boost::python::class_::def(def_visitor<Derived> const & visitor)
```

Границы Ctags · строки 219–223

```
221 Вызывает visitor.visit(*this)
222 Возвращает *this
```

<a id="sym-1734768"></a>

## boost::python::class_::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 229 · function

```
self & boost::python::class_::def(char const * name,F f)
```

Границы Ctags · строки 229–235

```
231 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name, f, detail::def_helper<char const*>(0), &f)
234 Возвращает *this
```

<a id="sym-1734769"></a>

## boost::python::class_::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 238 · function

```
self & boost::python::class_::def(char const * name,A1 a1,A2 const & a2)
```

Границы Ctags · строки 238–242

```
240 Вызывает this->def_maybe_overloads(name, a1, a2, &a2)
241 Возвращает *this
```

<a id="sym-1734770"></a>

## boost::python::class_::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 245 · function

```
self & boost::python::class_::def(char const * name,Fn fn,A1 const & a1,A2 const & a2)
```

Границы Ctags · строки 245–258

```
251 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name, fn , detail::def_helper<A1,A2>(a1,a2) , &fn)
257 Возвращает *this
```

<a id="sym-1734771"></a>

## boost::python::class_::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 261 · function

```
self & boost::python::class_::def(char const * name,Fn fn,A1 const & a1,A2 const & a2,A3 const & a3)
```

Границы Ctags · строки 261–270

```
263 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name, fn , detail::def_helper<A1,A2,A3>(a1,a2,a3) , &fn)
269 Возвращает *this
```

<a id="sym-1734772"></a>

## boost::python::class_::def_readonly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 276 · function

```
self & boost::python::class_::def_readonly(char const * name,D const & d,char const * doc=0)
```

Границы Ctags с фрагментами · строки 276–279

```
278 Возвращает this->def_readonly_impl(name, d, doc BOOST_PYTHON_DATA_MEMBER_HELPER(D))
```

<a id="sym-1734773"></a>

## boost::python::class_::def_readwrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 282 · function

```
self & boost::python::class_::def_readwrite(char const * name,D const & d,char const * doc=0)
```

Границы Ctags с фрагментами · строки 282–285

```
284 Возвращает this->def_readwrite_impl(name, d, doc BOOST_PYTHON_DATA_MEMBER_HELPER(D))
```

<a id="sym-1734774"></a>

## boost::python::class_::def_readonly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 288 · function

```
self & boost::python::class_::def_readonly(char const * name,D & d,char const * doc=0)
```

Границы Ctags с фрагментами · строки 288–291

```
290 Возвращает this->def_readonly_impl(name, d, doc BOOST_PYTHON_DATA_MEMBER_HELPER(D))
```

<a id="sym-1734775"></a>

## boost::python::class_::def_readwrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 294 · function

```
self & boost::python::class_::def_readwrite(char const * name,D & d,char const * doc=0)
```

Границы Ctags с фрагментами · строки 294–297

```
296 Возвращает this->def_readwrite_impl(name, d, doc BOOST_PYTHON_DATA_MEMBER_HELPER(D))
```

<a id="sym-1734776"></a>

## boost::python::class_::add_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 301 · function

```
self & boost::python::class_::add_property(char const * name,Get fget,char const * docstr=0)
```

Границы Ctags · строки 301–305

```
303 Вызывает base::add_property(name, this->make_getter(fget), docstr)
304 Возвращает *this
```

<a id="sym-1734777"></a>

## boost::python::class_::add_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 308 · function

```
self & boost::python::class_::add_property(char const * name,Get fget,Set fset,char const * docstr=0)
```

Границы Ctags · строки 308–313

```
310 Вызывает base::add_property( name, this->make_getter(fget), this->make_setter(fset), docstr)
312 Возвращает *this
```

<a id="sym-1734778"></a>

## boost::python::class_::add_static_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 316 · function

```
self & boost::python::class_::add_static_property(char const * name,Get fget)
```

Границы Ctags · строки 316–320

```
318 Вызывает base::add_static_property(name, object(fget))
319 Возвращает *this
```

<a id="sym-1734779"></a>

## boost::python::class_::add_static_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 323 · function

```
self & boost::python::class_::add_static_property(char const * name,Get fget,Set fset)
```

Границы Ctags · строки 323–327

```
325 Вызывает base::add_static_property(name, object(fget), object(fset))
326 Возвращает *this
```

<a id="sym-1734780"></a>

## boost::python::class_::setattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 330 · function

```
self & boost::python::class_::setattr(char const * name,U const & x)
```

Границы Ctags · строки 330–334

```
332 Вызывает this->base::setattr(name, object(x))
333 Возвращает *this
```

<a id="sym-1734781"></a>

## boost::python::class_::def_pickle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 338 · function

```
self & boost::python::class_::def_pickle(PickleSuiteType const & x)
```

Границы Ctags · строки 338–348

```
340 Вызывает error_messages::must_be_derived_from_pickle_suite(x)
341 Вызывает detail::pickle_suite_finalize<PickleSuiteType>::register_( *this, &PickleSuiteType::getinitargs, &PickleSuiteType::getstate, &PickleSuiteType::setstate, PickleSuiteType::getstate_manages_dict())
347 Возвращает *this
```

<a id="sym-1734782"></a>

## boost::python::class_::enable_pickling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 350 · function

```
self & boost::python::class_::enable_pickling()
```

Границы Ctags · строки 350–354

```
352 Вызывает this->base::enable_pickling_(false)
353 Возвращает *this
```

<a id="sym-1734783"></a>

## boost::python::class_::staticmethod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 356 · function

```
self & boost::python::class_::staticmethod(char const * name)
```

Границы Ctags · строки 356–360

```
358 Вызывает this->make_method_static(name)
359 Возвращает *this
```

<a id="sym-1734784"></a>

## boost::python::class_::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 371 · function

```
object boost::python::class_::make_getter(F f)
```

AST · строки 371–380

```
373 Операция — typedef typename api::is_object_operators<F>::type is_obj_or_proxy;
375 Возвращает objects::add_doc( this->make_fn_impl( detail::unwrap_wrapper((W*)0) , f, is_obj_or_proxy(), (char*)0, detail::is_data_member_pointer<F>() ), NULL)
```

<a id="sym-1734785"></a>

## boost::python::class_::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 383 · function

```
object boost::python::class_::make_setter(F f)
```

AST · строки 383–392

```
385 Операция — typedef typename api::is_object_operators<F>::type is_obj_or_proxy;
387 Возвращает objects::add_doc( this->make_fn_impl( detail::unwrap_wrapper((W*)0) , f, is_obj_or_proxy(), (int*)0, detail::is_data_member_pointer<F>() ), NULL)
```

<a id="sym-1734786"></a>

## boost::python::class_::make_fn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 395 · function

```
object boost::python::class_::make_fn_impl(T *,F const & f,mpl::false_,void *,mpl::false_)
```

AST · строки 395–398

```
397 Возвращает python::make_function(f, default_call_policies(), detail::get_signature(f, (T*)0))
```

<a id="sym-1734787"></a>

## boost::python::class_::make_fn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 401 · function

```
object boost::python::class_::make_fn_impl(T *,D B::* pm_,mpl::false_,char *,mpl::true_)
```

AST · строки 401–405

```
403 Объявляет — D T::*pm = pm_;
404 Возвращает python::make_getter(pm)
```

<a id="sym-1734788"></a>

## boost::python::class_::make_fn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 408 · function

```
object boost::python::class_::make_fn_impl(T *,D B::* pm_,mpl::false_,int *,mpl::true_)
```

AST · строки 408–412

```
410 Объявляет — D T::*pm = pm_;
411 Возвращает python::make_setter(pm)
```

<a id="sym-1734789"></a>

## boost::python::class_::make_fn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 415 · function

```
object boost::python::class_::make_fn_impl(T *,F const & x,mpl::true_,void *,mpl::false_)
```

AST · строки 415–418

```
417 Возвращает x
```

<a id="sym-1734790"></a>

## boost::python::class_::def_readonly_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 422 · function

```
self & boost::python::class_::def_readonly_impl(char const * name,D B::* pm_,char const * doc BOOST_PYTHON_YES_DATA_MEMBER)
```

Возвращает результат this->add_property с аргументами name, pm_, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 422–426

```
425 Возвращает this->add_property(name, pm_, doc)
```

<a id="sym-1734791"></a>

## boost::python::class_::def_readwrite_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 429 · function

```
self & boost::python::class_::def_readwrite_impl(char const * name,D B::* pm_,char const * doc BOOST_PYTHON_YES_DATA_MEMBER)
```

Возвращает результат this->add_property с аргументами name, pm_, pm_, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 429–433

```
432 Возвращает this->add_property(name, pm_, pm_, doc)
```

<a id="sym-1734792"></a>

## boost::python::class_::def_readonly_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 436 · function

```
self & boost::python::class_::def_readonly_impl(char const * name,D & d,char const * BOOST_PYTHON_NO_DATA_MEMBER)
```

Границы Ctags · строки 436–440

```
439 Возвращает this->add_static_property(name, python::make_getter(d))
```

<a id="sym-1734793"></a>

## boost::python::class_::def_readwrite_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 443 · function

```
self & boost::python::class_::def_readwrite_impl(char const * name,D & d,char const * BOOST_PYTHON_NO_DATA_MEMBER)
```

Границы Ctags · строки 443–447

```
446 Возвращает this->add_static_property(name, python::make_getter(d), python::make_setter(d))
```

<a id="sym-1734794"></a>

## boost::python::class_::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 450 · function

```
void boost::python::class_::initialize(DefVisitor const & i)
```

AST · строки 450–458

```
452 Вызывает metadata::register_()
454 Операция — typedef typename metadata::holder holder;
455 Вызывает this->set_instance_size( objects::additional_instance_size<holder>::value )
457 Вызывает this->def(i)
```

<a id="sym-1734795"></a>

## boost::python::class_::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 460 · function

```
void boost::python::class_::initialize(no_init_t)
```

AST · строки 460–464

```
462 Вызывает metadata::register_()
463 Вызывает this->def_no_init()
```

<a id="sym-1734796"></a>

## boost::python::class_::def_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 472 · function

```
void boost::python::class_::def_impl(T *,char const * name,LeafVisitor,Helper const & helper,def_visitor<Visitor> const * v)
```

Передаёт управление v->visit с аргументами *this, name, helper. Сам вызов записан как отдельная инструкция.

AST · строки 472–481

```
480 Вызывает v->visit(*this, name, helper)
```

<a id="sym-1734797"></a>

## boost::python::class_::def_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 484 · function

```
void boost::python::class_::def_impl(T *,char const * name,Fn fn,Helper const & helper,...)
```

AST · строки 484–505

```
492 Вызывает objects::add_to_namespace( *this , name , make_function( fn , helper.policies() , helper.keywords() , detail::get_signature(fn, (T*)0) ) , helper.doc() )
504 Вызывает this->def_default(name, fn, helper, mpl::bool_<Helper::has_default_implementation>())
```

<a id="sym-1734798"></a>

## boost::python::class_::def_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 515 · function

```
void boost::python::class_::def_default(char const * name,Fn,Helper const & helper,mpl::bool_<true>)
```

AST · строки 515–529

```
521 Вызывает detail::error::virtual_function_default<W,Fn>::must_be_derived_class_member( helper.default_implementation())
524 Вызывает objects::add_to_namespace( *this, name, make_function( helper.default_implementation(), helper.policies(), helper.keywords()) )
```

<a id="sym-1734799"></a>

## boost::python::class_::def_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 532 · function

```
void boost::python::class_::def_default(char const *,Fn,Helper const &,mpl::bool_<false>)
```

AST · строки 532–533

```
533 Пустое тело функции.
```

<a id="sym-1734800"></a>

## boost::python::class_::def_maybe_overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 544 · function

```
void boost::python::class_::def_maybe_overloads(char const * name,SigT sig,OverloadsT const & overloads,detail::overloads_base const *)
```

AST · строки 544–555

```
553 Вызывает detail::define_with_defaults( name, overloads, *this, detail::get_signature(sig))
```

<a id="sym-1734801"></a>

## boost::python::class_::def_maybe_overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 558 · function

```
void boost::python::class_::def_maybe_overloads(char const * name,Fn fn,A1 const & a1,...)
```

AST · строки 558–572

```
564 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name , fn , detail::def_helper<A1>(a1) , &fn )
```

<a id="sym-1734802"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 582 · function

```
boost::python::class_::class_(char const * name,char const * doc)
```

AST · строки 582–587

```
583 Инициализирует — : base(name, id_vector::size, id_vector().ids, doc)
585 Вызывает this->initialize(init<>())
```

<a id="sym-1734803"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 590 · function

```
boost::python::class_::class_(char const * name,no_init_t)
```

AST · строки 590–594

```
591 Инициализирует — : base(name, id_vector::size, id_vector().ids)
593 Вызывает this->initialize(no_init)
```

<a id="sym-1734804"></a>

## boost::python::class_::class_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/class.hpp, строка 597 · function

```
boost::python::class_::class_(char const * name,char const * doc,no_init_t)
```

AST · строки 597–601

```
598 Инициализирует — : base(name, id_vector::size, id_vector().ids, doc)
600 Вызывает this->initialize(no_init)
```

<a id="sym-1734805"></a>

## boost::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 49 · prototype

```
boost::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734824)

<a id="sym-1734806"></a>

## boost::python::converter::pointer_cref_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 50 · prototype

```
T boost::python::converter::pointer_cref_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734826)

<a id="sym-1734807"></a>

## boost::python::converter::pointer_cref_arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 51 · prototype

```
bool boost::python::converter::pointer_cref_arg_from_python::convertible() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734825)

<a id="sym-1734808"></a>

## boost::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 63 · prototype

```
boost::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base(void * result)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734820)

<a id="sym-1734809"></a>

## boost::python::converter::arg_lvalue_from_python_base::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 64 · prototype

```
bool boost::python::converter::arg_lvalue_from_python_base::convertible() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734821)

<a id="sym-1734810"></a>

## boost::python::converter::arg_lvalue_from_python_base::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 67 · prototype

```
void * const & boost::python::converter::arg_lvalue_from_python_base::result() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734822)

<a id="sym-1734811"></a>

## boost::python::converter::pointer_arg_from_python::pointer_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 79 · prototype

```
boost::python::converter::pointer_arg_from_python::pointer_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734827)

<a id="sym-1734812"></a>

## boost::python::converter::pointer_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 80 · prototype

```
T boost::python::converter::pointer_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734828)

<a id="sym-1734813"></a>

## boost::python::converter::reference_arg_from_python::reference_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 89 · prototype

```
boost::python::converter::reference_arg_from_python::reference_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734829)

<a id="sym-1734814"></a>

## boost::python::converter::reference_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 90 · prototype

```
T boost::python::converter::reference_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734830)

<a id="sym-1734815"></a>

## boost::python::converter::arg_rvalue_from_python::arg_rvalue_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 114 · prototype

```
boost::python::converter::arg_rvalue_from_python::arg_rvalue_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734831)

<a id="sym-1734816"></a>

## boost::python::converter::arg_rvalue_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 115 · prototype

```
bool boost::python::converter::arg_rvalue_from_python::convertible() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734832)

<a id="sym-1734817"></a>

## boost::python::converter::arg_rvalue_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 120 · prototype

```
arg_rvalue_from_python<T>::result_type boost::python::converter::arg_rvalue_from_python::operator ()()
```

[Разбор связанной реализации](symbols-1735.md#sym-1734833)

<a id="sym-1734818"></a>

## boost::python::converter::back_reference_arg_from_python::back_reference_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 138 · prototype

```
boost::python::converter::back_reference_arg_from_python::back_reference_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734834)

<a id="sym-1734819"></a>

## boost::python::converter::back_reference_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 139 · prototype

```
T boost::python::converter::back_reference_arg_from_python::operator ()()
```

[Разбор связанной реализации](symbols-1735.md#sym-1734835)

<a id="sym-1734820"></a>

## boost::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 201 · function

```
boost::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base(void * result)
```

AST · строки 201–204

```
202 Инициализирует — : m_result(result)
203 Пустое тело функции.
```

<a id="sym-1734821"></a>

## boost::python::converter::arg_lvalue_from_python_base::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 206 · function

```
bool boost::python::converter::arg_lvalue_from_python_base::convertible() const
```

Результат определяет оператор != для левого операнда m_result и правого операнда 0.

AST · строки 206–209

```
208 Возвращает m_result != 0
```

<a id="sym-1734822"></a>

## boost::python::converter::arg_lvalue_from_python_base::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 211 · function

```
void * const & boost::python::converter::arg_lvalue_from_python_base::result() const
```

Границы Ctags · строки 211–214

```
213 Возвращает m_result
```

<a id="sym-1734823"></a>

## boost::python::converter::detail::null_ptr_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 231 · function

```
U & boost::python::converter::detail::null_ptr_reference(U & (*)())
```

Границы Ctags · строки 231–234

```
233 Возвращает null_ptr_owner<U>::value
```

<a id="sym-1734824"></a>

## boost::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 238 · function

```
boost::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python(PyObject * p)
```

AST · строки 238–247

```
243 Вызывает python::detail::write_void_ptr_reference( m_result.bytes , p == Py_None ? p : converter::get_lvalue_from_python(p, registered_pointee<T>::converters) , (T(*)())0)
```

<a id="sym-1734825"></a>

## boost::python::converter::pointer_cref_arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 250 · function

```
bool boost::python::converter::pointer_cref_arg_from_python::convertible() const
```

AST · строки 250–253

```
252 Возвращает python::detail::void_ptr_to_reference(m_result.bytes, (T(*)())0) != 0
```

<a id="sym-1734826"></a>

## boost::python::converter::pointer_cref_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 255 · function

```
T boost::python::converter::pointer_cref_arg_from_python::operator ()() const
```

AST · строки 255–261

```
257 Возвращает (*(void**)m_result.bytes == Py_None) // None ==> 0 ? detail::null_ptr_reference((T(*)())0) // Otherwise, return a U*const& to the m_result storage. : python::detail::void_ptr_to_reference(m_result.bytes, (T(*)())0)
```

<a id="sym-1734827"></a>

## boost::python::converter::pointer_arg_from_python::pointer_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 266 · function

```
boost::python::converter::pointer_arg_from_python::pointer_arg_from_python(PyObject * p)
```

AST · строки 266–270

```
267 Инициализирует — : arg_lvalue_from_python_base( p == Py_None ? p : converter::get_lvalue_from_python(p, registered_pointee<T>::converters))
269 Пустое тело функции.
```

<a id="sym-1734828"></a>

## boost::python::converter::pointer_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 273 · function

```
T boost::python::converter::pointer_arg_from_python::operator ()() const
```

AST · строки 273–276

```
275 Возвращает (result() == Py_None) ? 0 : T(result())
```

<a id="sym-1734829"></a>

## boost::python::converter::reference_arg_from_python::reference_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 281 · function

```
boost::python::converter::reference_arg_from_python::reference_arg_from_python(PyObject * p)
```

AST · строки 281–284

```
282 Инициализирует — : arg_lvalue_from_python_base(converter::get_lvalue_from_python(p,registered<T>::converters))
283 Пустое тело функции.
```

<a id="sym-1734830"></a>

## boost::python::converter::reference_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 287 · function

```
T boost::python::converter::reference_arg_from_python::operator ()() const
```

AST · строки 287–290

```
289 Возвращает python::detail::void_ptr_to_reference(result(), (T(*)())0)
```

<a id="sym-1734831"></a>

## boost::python::converter::arg_rvalue_from_python::arg_rvalue_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 296 · function

```
boost::python::converter::arg_rvalue_from_python::arg_rvalue_from_python(PyObject * obj)
```

AST · строки 296–300

```
297 Инициализирует — : m_data(converter::rvalue_from_python_stage1(obj, registered<T>::converters)) , m_source(obj)
299 Пустое тело функции.
```

<a id="sym-1734832"></a>

## boost::python::converter::arg_rvalue_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 303 · function

```
bool boost::python::converter::arg_rvalue_from_python::convertible() const
```

Результат определяет оператор != для левого операнда m_data.stage1.convertible и правого операнда 0.

AST · строки 303–306

```
305 Возвращает m_data.stage1.convertible != 0
```

<a id="sym-1734833"></a>

## boost::python::converter::arg_rvalue_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 310 · function

```
arg_rvalue_from_python<T>::result_type boost::python::converter::arg_rvalue_from_python::operator ()()
```

AST · строки 310–316

```
312 Если (m_data.stage1.construct != 0)
313   Вызывает m_data.stage1.construct(m_source, &m_data.stage1)
315 Возвращает python::detail::void_ptr_to_reference(m_data.stage1.convertible, (result_type(*)())0)
```

<a id="sym-1734834"></a>

## boost::python::converter::back_reference_arg_from_python::back_reference_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 321 · function

```
boost::python::converter::back_reference_arg_from_python::back_reference_arg_from_python(PyObject * x)
```

AST · строки 321–324

```
322 Инициализирует — : base(x), m_source(x)
323 Пустое тело функции.
```

<a id="sym-1734835"></a>

## boost::python::converter::back_reference_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_from_python.hpp, строка 328 · function

```
T boost::python::converter::back_reference_arg_from_python::operator ()()
```

AST · строки 328–331

```
330 Возвращает T(m_source, base::operator()())
```

<a id="sym-1734836"></a>

## boost::python::converter::detail::function_arg_to_python::function_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 40 · prototype

```
boost::python::converter::detail::function_arg_to_python::function_arg_to_python(T const & x)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734851)

<a id="sym-1734837"></a>

## boost::python::converter::detail::reference_arg_to_python::reference_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 46 · prototype

```
boost::python::converter::detail::reference_arg_to_python::reference_arg_to_python(T & x)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734855)

<a id="sym-1734838"></a>

## boost::python::converter::detail::reference_arg_to_python::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 48 · prototype

```
PyObject * boost::python::converter::detail::reference_arg_to_python::get_object(T & x)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734854)

<a id="sym-1734839"></a>

## boost::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 54 · prototype

```
boost::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python(T const & x)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734856)

<a id="sym-1734840"></a>

## boost::python::converter::detail::shared_ptr_arg_to_python::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 56 · prototype

```
PyObject * boost::python::converter::detail::shared_ptr_arg_to_python::get_object(T & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734841"></a>

## boost::python::converter::detail::value_arg_to_python::value_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 63 · prototype

```
boost::python::converter::detail::value_arg_to_python::value_arg_to_python(T const &)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734852)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-1734842"></a>

## boost::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 70 · prototype

```
boost::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python(Ptr)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734853)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-1734843"></a>

## boost::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 77 · prototype

```
boost::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python(Ptr)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734857)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-1734844"></a>

## boost::python::converter::detail::pointer_shallow_arg_to_python::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 79 · prototype

```
PyObject * boost::python::converter::detail::pointer_shallow_arg_to_python::get_object(Ptr p)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734858)

<a id="sym-1734845"></a>

## boost::python::converter::detail::object_manager_arg_to_python::object_manager_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 86 · function

```
boost::python::converter::detail::object_manager_arg_to_python::object_manager_arg_to_python(T const & x)
```

AST · строки 86–86

```
86 Инициализирует — : m_src(x)
86 Пустое тело функции.
```

<a id="sym-1734846"></a>

## boost::python::converter::detail::object_manager_arg_to_python::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 88 · function

```
PyObject * boost::python::converter::detail::object_manager_arg_to_python::get() const
```

AST · строки 88–91

```
90 Возвращает python::upcast<PyObject>(get_managed_object(m_src, tag))
```

<a id="sym-1734847"></a>

## boost::python::converter::arg_to_python::arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 156 · prototype

```
boost::python::converter::arg_to_python::arg_to_python(T const & x)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734859)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-1734848"></a>

## boost::python::converter::detail::reject_raw_object_helper::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 175 · function

```
void boost::python::converter::detail::reject_raw_object_helper::error(Convertibility)
```

AST · строки 175–178

```
177 Вызывает cannot_convert_raw_PyObject<T*>::to_python_use_handle_instead()
```

<a id="sym-1734849"></a>

## boost::python::converter::detail::reject_raw_object_helper::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 179 · function

```
void boost::python::converter::detail::reject_raw_object_helper::error(...)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1734850"></a>

## boost::python::converter::detail::reject_raw_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 183 · function

```
void boost::python::converter::detail::reject_raw_object_ptr(T *)
```

AST · строки 183–194

```
185 Вызывает reject_raw_object_helper<T,yes_convertible>::error( python::detail::convertible<PyObject const volatile*>::check((T*)0))
188 Операция — typedef typename remove_cv<T>::type value_type;
190 Вызывает reject_raw_object_helper<T,no_convertible>::error( python::detail::convertible<unspecialized*>::check( (base_type_traits<value_type>*)0 ))
```

<a id="sym-1734851"></a>

## boost::python::converter::detail::function_arg_to_python::function_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 198 · function

```
boost::python::converter::detail::function_arg_to_python::function_arg_to_python(T const & x)
```

AST · строки 198–201

```
199 Инициализирует — : handle<>(python::objects::make_function_handle(x))
200 Пустое тело функции.
```

<a id="sym-1734852"></a>

## boost::python::converter::detail::value_arg_to_python::value_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 204 · function

```
boost::python::converter::detail::value_arg_to_python::value_arg_to_python(T const & x)
```

AST · строки 204–207

```
205 Инициализирует — : arg_to_python_base(&x, registered<T>::converters)
206 Пустое тело функции.
```

<a id="sym-1734853"></a>

## boost::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 210 · function

```
boost::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python(Ptr x)
```

AST · строки 210–214

```
211 Инициализирует — : arg_to_python_base(x, registered_pointee<Ptr>::converters)
213 Вызывает detail::reject_raw_object_ptr((Ptr)0)
```

<a id="sym-1734854"></a>

## boost::python::converter::detail::reference_arg_to_python::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 217 · function

```
PyObject * boost::python::converter::detail::reference_arg_to_python::get_object(T & x)
```

AST · строки 217–221

```
219 Объявляет — to_python_indirect<T&,python::detail::make_reference_holder> convert;
220 Возвращает convert(x)
```

<a id="sym-1734855"></a>

## boost::python::converter::detail::reference_arg_to_python::reference_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 224 · function

```
boost::python::converter::detail::reference_arg_to_python::reference_arg_to_python(T & x)
```

AST · строки 224–227

```
225 Инициализирует — : handle<>(reference_arg_to_python<T>::get_object(x))
226 Пустое тело функции.
```

<a id="sym-1734856"></a>

## boost::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 230 · function

```
boost::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python(T const & x)
```

AST · строки 230–233

```
231 Инициализирует — : handle<>(shared_ptr_to_python(x))
232 Пустое тело функции.
```

<a id="sym-1734857"></a>

## boost::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 236 · function

```
boost::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python(Ptr x)
```

AST · строки 236–240

```
237 Инициализирует — : handle<>(pointer_shallow_arg_to_python<Ptr>::get_object(x))
239 Вызывает detail::reject_raw_object_ptr((Ptr)0)
```

<a id="sym-1734858"></a>

## boost::python::converter::detail::pointer_shallow_arg_to_python::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 243 · function

```
PyObject * boost::python::converter::detail::pointer_shallow_arg_to_python::get_object(Ptr x)
```

AST · строки 243–247

```
245 Объявляет — to_python_indirect<Ptr,python::detail::make_reference_holder> convert;
246 Возвращает convert(x)
```

<a id="sym-1734859"></a>

## boost::python::converter::arg_to_python::arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python.hpp, строка 251 · function

```
boost::python::converter::arg_to_python::arg_to_python(T const & x)
```

AST · строки 251–253

```
252 Инициализирует — : base(x)
253 Пустое тело функции.
```

<a id="sym-1734860"></a>

## boost::python::converter::detail::arg_to_python_base::arg_to_python_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/arg_to_python_base.hpp, строка 18 · prototype

```
boost::python::converter::detail::arg_to_python_base::arg_to_python_base(void const volatile * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734861"></a>

## boost::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/as_to_python_function.hpp, строка 21 · function

```
void boost::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference(U (*)(T),int,T * =0)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1734862"></a>

## boost::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/as_to_python_function.hpp, строка 23 · function

```
void boost::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference(U (*)(T const &),long...)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1734863"></a>

## boost::python::converter::as_to_python_function::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/as_to_python_function.hpp, строка 25 · function

```
PyObject * boost::python::converter::as_to_python_function::convert(void const * x)
```

AST · строки 25–41

```
27 Вызывает convert_function_must_take_value_or_const_reference(&ToPython::convert, 1L)
40 Возвращает ToPython::convert(*const_cast<T*>(static_cast<T const*>(x)))
```

<a id="sym-1734864"></a>

## boost::python::converter::as_to_python_function::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/as_to_python_function.hpp, строка 43 · function

```
PyTypeObject const * boost::python::converter::as_to_python_function::get_pytype()
```

Возвращает результат ToPython::get_pytype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает ToPython::get_pytype()
```

<a id="sym-1734865"></a>

## boost::python::converter::do_return_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/builtin_converters.hpp, строка 27 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::converter::do_return_to_python(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734866"></a>

## boost::python::converter::do_return_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/builtin_converters.hpp, строка 28 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::converter::do_return_to_python(char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734867"></a>

## boost::python::converter::do_return_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/builtin_converters.hpp, строка 29 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::converter::do_return_to_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734868"></a>

## boost::python::converter::do_arg_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/builtin_converters.hpp, строка 30 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::converter::do_arg_to_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734869"></a>

## boost::python::detail::builtin_to_python::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/builtin_converters.hpp, строка 45 · prototype

```
boost::python::detail::builtin_to_python::BOOST_STATIC_CONSTANT(bool,uses_registry=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
This information helps make_getter() decide whether to try to
return an internal reference or not. I don't like it much,
but it will have to serve for now.
```

<a id="sym-1734870"></a>

## boost::python::converter::initialize_builtin_converters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/builtin_converters.hpp, строка 184 · prototype

```
void boost::python::converter::initialize_builtin_converters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1734871"></a>

## boost::python::converter::get_lvalue_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 16 · prototype

```
BOOST_PYTHON_DECL void * boost::python::converter::get_lvalue_from_python(PyObject * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734872"></a>

## boost::python::converter::implicit_rvalue_convertible_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 19 · prototype

```
BOOST_PYTHON_DECL bool boost::python::converter::implicit_rvalue_convertible_from_python(PyObject * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734873"></a>

## boost::python::converter::rvalue_from_python_stage1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 22 · prototype

```
BOOST_PYTHON_DECL rvalue_from_python_stage1_data boost::python::converter::rvalue_from_python_stage1(PyObject * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734874"></a>

## boost::python::converter::rvalue_from_python_stage2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 25 · prototype

```
BOOST_PYTHON_DECL void * boost::python::converter::rvalue_from_python_stage2(PyObject * source,rvalue_from_python_stage1_data &,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734875"></a>

## boost::python::converter::rvalue_result_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 28 · prototype

```
BOOST_PYTHON_DECL void * boost::python::converter::rvalue_result_from_python(PyObject *,rvalue_from_python_stage1_data &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734876"></a>

## boost::python::converter::reference_result_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 31 · prototype

```
BOOST_PYTHON_DECL void * boost::python::converter::reference_result_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734877"></a>

## boost::python::converter::pointer_result_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 32 · prototype

```
BOOST_PYTHON_DECL void * boost::python::converter::pointer_result_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734878"></a>

## boost::python::converter::void_result_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 34 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::void_result_from_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734879"></a>

## boost::python::converter::throw_no_pointer_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 36 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::throw_no_pointer_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734880"></a>

## boost::python::converter::throw_no_reference_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/from_python.hpp, строка 37 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::throw_no_reference_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734881"></a>

## boost::python::converter::implicit::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/implicit.hpp, строка 19 · function

```
void * boost::python::converter::implicit::convertible(PyObject * obj)
```

AST · строки 19–27

```
25 Возвращает implicit_rvalue_convertible_from_python(obj, registered<Source>::converters) ? obj : 0
```

<a id="sym-1734882"></a>

## boost::python::converter::implicit::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/implicit.hpp, строка 29 · function

```
void boost::python::converter::implicit::construct(PyObject * obj,rvalue_from_python_stage1_data * data)
```

AST · строки 29–41

```
31 Объявляет — void* storage = ((rvalue_from_python_storage<Target>*)data)->storage.bytes;
33 Объявляет — arg_from_python<Source> get_source(obj);
34 Объявляет — bool convertible = get_source.convertible();
35 Вызывает BOOST_VERIFY(convertible)
37 Операция — new (storage) Target(get_source())
40 Записывает в data->convertible значение storage
```

<a id="sym-1734883"></a>

## boost::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 27 · prototype

```
boost::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734890)

<a id="sym-1734884"></a>

## boost::python::converter::object_manager_value_arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 28 · prototype

```
bool boost::python::converter::object_manager_value_arg_from_python::convertible() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734891)

<a id="sym-1734885"></a>

## boost::python::converter::object_manager_value_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 29 · prototype

```
T boost::python::converter::object_manager_value_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734892)

<a id="sym-1734886"></a>

## boost::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 48 · prototype

```
boost::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734893)

<a id="sym-1734887"></a>

## boost::python::converter::object_manager_ref_arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 49 · prototype

```
bool boost::python::converter::object_manager_ref_arg_from_python::convertible() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734896)

<a id="sym-1734888"></a>

## boost::python::converter::object_manager_ref_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 50 · prototype

```
Ref boost::python::converter::object_manager_ref_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734897)

<a id="sym-1734889"></a>

## boost::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 51 · prototype

```
boost::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python()
```

[Разбор связанной реализации](symbols-1735.md#sym-1734894)

<a id="sym-1734890"></a>

## boost::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 61 · function

```
boost::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python(PyObject * x)
```

AST · строки 61–64

```
62 Инициализирует — : m_source(x)
63 Пустое тело функции.
```

<a id="sym-1734891"></a>

## boost::python::converter::object_manager_value_arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 67 · function

```
bool boost::python::converter::object_manager_value_arg_from_python::convertible() const
```

AST · строки 67–70

```
69 Возвращает object_manager_traits<T>::check(m_source)
```

<a id="sym-1734892"></a>

## boost::python::converter::object_manager_value_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 73 · function

```
T boost::python::converter::object_manager_value_arg_from_python::operator ()() const
```

AST · строки 73–76

```
75 Возвращает T(python::detail::borrowed_reference(m_source))
```

<a id="sym-1734893"></a>

## boost::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 79 · function

```
boost::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python(PyObject * x)
```

AST · строки 79–88

```
81 Ветка препроцессора — # if defined(__EDG_VERSION__) && __EDG_VERSION__ <= 243
83   Объявляет — python::detail::borrowed_reference x_ = python::detail::borrowed_reference(x);
84   Вызывает python::detail::construct_referent<Ref>(m_result.bytes, x_)
85   Ветка препроцессора — # else
86     Вызывает python::detail::construct_referent<Ref>(m_result.bytes, (python::detail::borrowed_reference)x)
```

<a id="sym-1734894"></a>

## boost::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 91 · function

```
boost::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python()
```

AST · строки 91–94

```
93 Вызывает python::detail::destroy_referent<Ref>(this->m_result.bytes)
```

<a id="sym-1734895"></a>

## boost::python::converter::detail::object_manager_ref_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 99 · function

```
bool boost::python::converter::detail::object_manager_ref_check(T const & x)
```

AST · строки 99–102

```
101 Возвращает object_manager_traits<T>::check(get_managed_object(x, tag))
```

<a id="sym-1734896"></a>

## boost::python::converter::object_manager_ref_arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 106 · function

```
bool boost::python::converter::object_manager_ref_arg_from_python::convertible() const
```

AST · строки 106–110

```
108 Возвращает detail::object_manager_ref_check( python::detail::void_ptr_to_reference(this->m_result.bytes, (Ref(*)())0))
```

<a id="sym-1734897"></a>

## boost::python::converter::object_manager_ref_arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 113 · function

```
Ref boost::python::converter::object_manager_ref_arg_from_python::operator ()() const
```

AST · строки 113–117

```
115 Возвращает python::detail::void_ptr_to_reference( this->m_result.bytes, (Ref(*)())0)
```

<a id="sym-1734898"></a>

## boost::python::converter::handle_object_manager_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/object_manager.hpp, строка 85 · prototype

```
boost::python::converter::handle_object_manager_traits::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734899"></a>

## boost::python::converter::handle_object_manager_traits::adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/object_manager.hpp, строка 89 · function

```
null_ok<typename T::element_type> * boost::python::converter::handle_object_manager_traits::adopt(PyObject * p)
```

AST · строки 89–92

```
91 Возвращает python::allow_null(base::checked_downcast(p))
```

<a id="sym-1734900"></a>

## boost::python::converter::default_object_manager_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/object_manager.hpp, строка 98 · prototype

```
boost::python::converter::default_object_manager_traits::BOOST_STATIC_CONSTANT(bool,is_specialized=python::detail::is_borrowed_ptr<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734901"></a>

## boost::python::converter::detail::pointer_typeid_select::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pointer_type_id.hpp, строка 19 · function

```
type_info boost::python::converter::detail::pointer_typeid_select::execute(T * (*)()=0)
```

AST · строки 19–22

```
21 Возвращает type_id<T>()
```

<a id="sym-1734902"></a>

## boost::python::converter::detail::pointer_typeid_select::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pointer_type_id.hpp, строка 29 · function

```
type_info boost::python::converter::detail::pointer_typeid_select::execute(T * const volatile & (*)()=0)
```

AST · строки 29–32

```
31 Возвращает type_id<T>()
```

<a id="sym-1734903"></a>

## boost::python::converter::detail::pointer_typeid_select::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pointer_type_id.hpp, строка 35 · function

```
type_info boost::python::converter::detail::pointer_typeid_select::execute(T * volatile & (*)()=0)
```

AST · строки 35–38

```
37 Возвращает type_id<T>()
```

<a id="sym-1734904"></a>

## boost::python::converter::detail::pointer_typeid_select::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pointer_type_id.hpp, строка 41 · function

```
type_info boost::python::converter::detail::pointer_typeid_select::execute(T * const & (*)()=0)
```

AST · строки 41–44

```
43 Возвращает type_id<T>()
```

<a id="sym-1734905"></a>

## boost::python::converter::detail::pointer_typeid_select::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pointer_type_id.hpp, строка 47 · function

```
type_info boost::python::converter::detail::pointer_typeid_select::execute(T * & (*)()=0)
```

AST · строки 47–50

```
49 Возвращает type_id<T>()
```

<a id="sym-1734906"></a>

## boost::python::converter::pointer_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pointer_type_id.hpp, строка 59 · function

```
type_info boost::python::converter::pointer_type_id(T (*)()=0)
```

AST · строки 59–64

```
61 Возвращает detail::pointer_typeid_select< boost::python::detail::is_lvalue_reference<T>::value >::execute((T(*)())0)
```

<a id="sym-1734907"></a>

## boost::python::converter::pyobject_traits::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 19 · function

```
bool boost::python::converter::pyobject_traits::check(PyObject *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1734908"></a>

## boost::python::converter::pyobject_traits::checked_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 20 · function

```
PyObject * boost::python::converter::pyobject_traits::checked_downcast(PyObject * x)
```

AST · строки 20–20

```
20 Возвращает x
```

<a id="sym-1734909"></a>

## boost::python::converter::pyobject_traits::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 22 · function

```
PyTypeObject const * boost::python::converter::pyobject_traits::get_pytype()
```

AST · строки 22–22

```
22 Возвращает 0
```

<a id="sym-1734910"></a>

## boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 35 · prototype

```
boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Type)
```

[Одноимённые определения макроса](macros.md#macro-125)

Комментарий исходника

```
This is not an exhaustive list; should be expanded.
```

<a id="sym-1734911"></a>

## boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 36 · prototype

```
boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(List)
```

[Одноимённые определения макроса](macros.md#macro-125)

<a id="sym-1734912"></a>

## boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 38 · prototype

```
boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Int)
```

[Одноимённые определения макроса](macros.md#macro-125)

<a id="sym-1734913"></a>

## boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 40 · prototype

```
boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Long)
```

[Одноимённые определения макроса](macros.md#macro-125)

<a id="sym-1734914"></a>

## boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 41 · prototype

```
boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Dict)
```

[Одноимённые определения макроса](macros.md#macro-125)

<a id="sym-1734915"></a>

## boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_traits.hpp, строка 42 · prototype

```
boost::python::converter::BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Tuple)
```

[Одноимённые определения макроса](macros.md#macro-125)

<a id="sym-1734916"></a>

## boost::python::converter::checked_downcast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_type.hpp, строка 13 · function

```
BOOST_PYTHON_DECL PyObject * boost::python::converter::checked_downcast_impl(PyObject * obj,PyTypeObject * type)
```

AST · строки 13–16

```
15 Возвращает (PyType_IsSubtype(Py_TYPE(obj), type) ? obj : NULL)
```

<a id="sym-1734917"></a>

## boost::python::converter::pyobject_type::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_type.hpp, строка 22 · function

```
bool boost::python::converter::pyobject_type::check(PyObject * x)
```

AST · строки 22–25

```
24 Возвращает ::PyObject_IsInstance(x, (PyObject*)pytype)
```

<a id="sym-1734918"></a>

## boost::python::converter::pyobject_type::checked_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_type.hpp, строка 27 · function

```
Object * boost::python::converter::pyobject_type::checked_downcast(PyObject * x)
```

AST · строки 27–32

```
29 Возвращает python::downcast<Object>( (checked_downcast_impl)(x, pytype) )
```

<a id="sym-1734919"></a>

## boost::python::converter::pyobject_type::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pyobject_type.hpp, строка 34 · function

```
PyTypeObject const * boost::python::converter::pyobject_type::get_pytype()
```

AST · строки 34–34

```
34 Возвращает pytype
```

<a id="sym-1734920"></a>

## boost::python::converter::wrap_pytype::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 21 · function

```
PyTypeObject const * boost::python::converter::wrap_pytype::get_pytype()
```

AST · строки 21–24

```
23 Возвращает python_type
```

<a id="sym-1734921"></a>

## boost::python::converter::detail::unwind_type_id_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 38 · function

```
result_type boost::python::converter::detail::unwind_type_id_helper::execute(U *)
```

AST · строки 38–40

```
39 Возвращает python::type_id<U>()
```

<a id="sym-1734922"></a>

## boost::python::converter::detail::unwind_type_id_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 44 · function

```
python::type_info boost::python::converter::detail::unwind_type_id_(boost::type<T> * =0,mpl::false_ * =0)
```

Границы Ctags · строки 44–47

```
46 Возвращает boost::python::detail::unwind_type<unwind_type_id_helper, T> ()
```

<a id="sym-1734923"></a>

## boost::python::converter::detail::unwind_type_id_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 50 · function

```
python::type_info boost::python::converter::detail::unwind_type_id_(boost::type<back_reference<T>> * =0,mpl::false_ * =0)
```

Границы Ctags · строки 50–53

```
52 Возвращает boost::python::detail::unwind_type<unwind_type_id_helper, T> ()
```

<a id="sym-1734924"></a>

## boost::python::converter::detail::unwind_type_id_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 55 · function

```
python::type_info boost::python::converter::detail::unwind_type_id_(boost::type<void> * =0,mpl::true_ * =0)
```

Границы Ctags · строки 55–58

```
57 Возвращает type_id<void>()
```

<a id="sym-1734925"></a>

## boost::python::converter::detail::unwind_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 61 · function

```
python::type_info boost::python::converter::detail::unwind_type_id(boost::type<T> * p=0)
```

AST · строки 61–64

```
63 Возвращает unwind_type_id_(p, (mpl::bool_<boost::python::detail::is_void<T>::value >*)0 )
```

<a id="sym-1734926"></a>

## boost::python::converter::expected_pytype_for_arg::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 71 · function

```
PyTypeObject const * boost::python::converter::expected_pytype_for_arg::get_pytype()
```

AST · строки 71–77

```
73 Объявляет — const converter::registration *r=converter::registry::query( detail::unwind_type_id_((boost::type<T>*)0, (mpl::bool_<boost::python::detail::is_void<T>::value >*)0 ) );
76 Возвращает r ? r->expected_from_python_type(): 0
```

<a id="sym-1734927"></a>

## boost::python::converter::registered_pytype::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 84 · function

```
PyTypeObject const * boost::python::converter::registered_pytype::get_pytype()
```

AST · строки 84–90

```
86 Объявляет — const converter::registration *r=converter::registry::query( detail::unwind_type_id_((boost::type<T>*) 0, (mpl::bool_<boost::python::detail::is_void<T>::value >*)0 ) );
89 Возвращает r ? r->m_class_object: 0
```

<a id="sym-1734928"></a>

## boost::python::converter::registered_pytype_direct::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 97 · function

```
PyTypeObject const * boost::python::converter::registered_pytype_direct::get_pytype()
```

AST · строки 97–100

```
99 Возвращает registered<T>::converters.m_class_object
```

<a id="sym-1734929"></a>

## boost::python::converter::expected_from_python_type_direct::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 109 · function

```
PyTypeObject const * boost::python::converter::expected_from_python_type_direct::get_pytype()
```

AST · строки 109–112

```
111 Возвращает registered<T>::converters.expected_from_python_type()
```

<a id="sym-1734930"></a>

## boost::python::converter::to_python_target_type::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 118 · function

```
PyTypeObject const * boost::python::converter::to_python_target_type::get_pytype()
```

AST · строки 118–124

```
120 Объявляет — const converter::registration *r=converter::registry::query( detail::unwind_type_id_((boost::type<T>*)0, (mpl::bool_<boost::python::detail::is_void<T>::value >*)0 ) );
123 Возвращает r ? r->to_python_target_type(): 0
```

<a id="sym-1734931"></a>

## boost::python::converter::to_python_target_type_direct::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_function.hpp, строка 130 · function

```
PyTypeObject const * boost::python::converter::to_python_target_type_direct::get_pytype()
```

AST · строки 130–133

```
132 Возвращает registered<T>::converters.to_python_target_type()
```

<a id="sym-1734932"></a>

## boost::python::converter::pytype_object_manager_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_object_mgr_traits.hpp, строка 27 · prototype

```
boost::python::converter::pytype_object_manager_traits::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734933"></a>

## boost::python::converter::pytype_object_manager_traits::adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_object_mgr_traits.hpp, строка 28 · prototype

```
python::detail::new_reference boost::python::converter::pytype_object_manager_traits::adopt(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734934)

<a id="sym-1734934"></a>

## boost::python::converter::pytype_object_manager_traits::adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/pytype_object_mgr_traits.hpp, строка 35 · function

```
python::detail::new_reference boost::python::converter::pytype_object_manager_traits::adopt(PyObject * x)
```

AST · строки 35–38

```
37 Возвращает python::detail::new_reference(python::pytype_check(pytype, x))
```

<a id="sym-1734935"></a>

## boost::python::converter::detail::register_shared_ptr0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 68 · function

```
void boost::python::converter::detail::register_shared_ptr0(...)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1734936"></a>

## boost::python::converter::detail::register_shared_ptr0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 74 · function

```
void boost::python::converter::detail::register_shared_ptr0(shared_ptr<T> *)
```

AST · строки 74–77

```
76 Вызывает registry::lookup_shared_ptr(type_id<shared_ptr<T> >())
```

<a id="sym-1734937"></a>

## boost::python::converter::detail::register_shared_ptr0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 82 · function

```
void boost::python::converter::detail::register_shared_ptr0(std::shared_ptr<T> *)
```

AST · строки 82–85

```
84 Вызывает registry::lookup_shared_ptr(type_id<std::shared_ptr<T> >())
```

<a id="sym-1734938"></a>

## boost::python::converter::detail::register_shared_ptr1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 90 · function

```
void boost::python::converter::detail::register_shared_ptr1(T const volatile *)
```

AST · строки 90–93

```
92 Вызывает detail::register_shared_ptr0((T*)0)
```

<a id="sym-1734939"></a>

## boost::python::converter::detail::registry_lookup2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 97 · function

```
registration const & boost::python::converter::detail::registry_lookup2(T & (*)())
```

AST · строки 97–101

```
99 Вызывает detail::register_shared_ptr1((T*)0)
100 Возвращает registry::lookup(type_id<T&>())
```

<a id="sym-1734940"></a>

## boost::python::converter::detail::registry_lookup1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 105 · function

```
registration const & boost::python::converter::detail::registry_lookup1(type<T>)
```

AST · строки 105–108

```
107 Возвращает registry_lookup2((T(*)())0)
```

<a id="sym-1734941"></a>

## boost::python::converter::detail::registry_lookup1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registered.hpp, строка 111 · function

```
registration const & boost::python::converter::detail::registry_lookup1(type<const volatile void>)
```

AST · строки 111–115

```
113 Вызывает detail::register_shared_ptr1((void*)0)
114 Возвращает registry::lookup(type_id<void>())
```

<a id="sym-1734942"></a>

## boost::python::converter::registration::registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 37 · prototype

```
boost::python::converter::registration::registration(type_info target,bool is_shared_ptr=false)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734949)

<a id="sym-1734943"></a>

## boost::python::converter::registration::~registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 38 · prototype

```
boost::python::converter::registration::~registration()
```

Реализация для этой записи пока не установлена.

<a id="sym-1734944"></a>

## boost::python::converter::registration::to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 41 · prototype

```
PyObject * boost::python::converter::registration::to_python(void const volatile *) const
```

Комментарий исходника

```
Convert the appropriately-typed data to Python
```

<a id="sym-1734945"></a>

## boost::python::converter::registration::get_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 45 · prototype

```
PyTypeObject * boost::python::converter::registration::get_class_object() const
```

Комментарий исходника

```
Return the class object, or raise an appropriate Python
exception if no class has been registered.
```

<a id="sym-1734946"></a>

## boost::python::converter::registration::expected_from_python_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 49 · prototype

```
PyTypeObject const * boost::python::converter::registration::expected_from_python_type() const
```

Комментарий исходника

```
Return common denominator of the python class objects,
convertable to target. Inspects the m_class_object and the value_chains.
```

<a id="sym-1734947"></a>

## boost::python::converter::registration::to_python_target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 50 · prototype

```
PyTypeObject const * boost::python::converter::registration::to_python_target_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1734948"></a>

## boost::python::converter::registration::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 75 · prototype

```
void boost::python::converter::registration::operator =(registration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734949"></a>

## boost::python::converter::registration::registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 82 · function

```
boost::python::converter::registration::registration(type_info target_type,bool is_shared_ptr)
```

AST · строки 82–90

```
83 Инициализирует — : target_type(target_type) , lvalue_chain(0) , rvalue_chain(0) , m_class_object(0) , m_to_python(0) , m_to_python_target_type(0) , is_shared_ptr(is_shared_ptr)
90 Пустое тело функции.
```

<a id="sym-1734950"></a>

## boost::python::converter::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registrations.hpp, строка 92 · function

```
bool boost::python::converter::operator <(registration const & lhs,registration const & rhs)
```

Результат определяет оператор < для левого операнда lhs.target_type и правого операнда rhs.target_type.

AST · строки 92–95

```
94 Возвращает lhs.target_type < rhs.target_type
```

<a id="sym-1734951"></a>

## boost::python::converter::registry::lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 21 · prototype

```
BOOST_PYTHON_DECL registration const & boost::python::converter::registry::lookup(type_info)
```

Комментарий исходника

```
Get the registration corresponding to the type, creating it if necessary
```

<a id="sym-1734952"></a>

## boost::python::converter::registry::lookup_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 25 · prototype

```
BOOST_PYTHON_DECL registration const & boost::python::converter::registry::lookup_shared_ptr(type_info)
```

Комментарий исходника

```
Get the registration corresponding to the type, creating it if
necessary.  Use this first when the type is a shared_ptr.
```

<a id="sym-1734953"></a>

## boost::python::converter::registry::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 28 · prototype

```
BOOST_PYTHON_DECL registration const * boost::python::converter::registry::query(type_info)
```

Комментарий исходника

```
Return a pointer to the corresponding registration, if one exists
```

<a id="sym-1734954"></a>

## boost::python::converter::registry::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 30 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::registry::insert(to_python_function_t,type_info,PyTypeObject const * (* to_python_target_type)()=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734955"></a>

## boost::python::converter::registry::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 33 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::registry::insert(convertible_function,type_info,PyTypeObject const * (* expected_pytype)()=0)
```

Комментарий исходника

```
Insert an lvalue from_python converter
```

<a id="sym-1734956"></a>

## boost::python::converter::registry::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 36 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::registry::insert(convertible_function,constructor_function,type_info,PyTypeObject const * (* expected_pytype)()=0)
```

Комментарий исходника

```
Insert an rvalue from_python converter
```

<a id="sym-1734957"></a>

## boost::python::converter::registry::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/registry.hpp, строка 45 · prototype

```
BOOST_PYTHON_DECL void boost::python::converter::registry::push_back(convertible_function,constructor_function,type_info,PyTypeObject const * (* expected_pytype)()=0)
```

Комментарий исходника

```
Insert an rvalue from_python converter at the tail of the
chain. Used for implicit conversions
```

<a id="sym-1734958"></a>

## boost::python::converter::detail::return_pointer_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 31 · prototype

```
T boost::python::converter::detail::return_pointer_from_python::operator ()(PyObject *) const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734970)

<a id="sym-1734959"></a>

## boost::python::converter::detail::return_reference_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 38 · prototype

```
T boost::python::converter::detail::return_reference_from_python::operator ()(PyObject *) const
```

[Разбор связанной реализации](symbols-1735.md#sym-1734969)

<a id="sym-1734960"></a>

## boost::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 46 · prototype

```
boost::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python()
```

[Разбор связанной реализации](symbols-1735.md#sym-1734967)

<a id="sym-1734961"></a>

## boost::python::converter::detail::return_rvalue_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 47 · prototype

```
result_type boost::python::converter::detail::return_rvalue_from_python::operator ()(PyObject *)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734968)

<a id="sym-1734962"></a>

## boost::python::converter::detail::return_object_manager_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 56 · prototype

```
result_type boost::python::converter::detail::return_object_manager_from_python::operator ()(PyObject *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1734963"></a>

## boost::python::converter::detail::select_return_from_python::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 62 · prototype

```
boost::python::converter::detail::select_return_from_python::BOOST_STATIC_CONSTANT(bool,obj_mgr=is_object_manager<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734964"></a>

## boost::python::converter::detail::select_return_from_python::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 65 · prototype

```
boost::python::converter::detail::select_return_from_python::BOOST_STATIC_CONSTANT(bool,ptr=is_pointer<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734965"></a>

## boost::python::converter::detail::select_return_from_python::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 68 · prototype

```
boost::python::converter::detail::select_return_from_python::BOOST_STATIC_CONSTANT(bool,ref=is_reference<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1734966"></a>

## boost::python::converter::return_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 99 · function

```
result_type boost::python::converter::return_from_python::operator ()(PyObject * x) const
```

AST · строки 99–105

```
101 Вызывает (void_result_from_python)(x)
102 Ветка препроцессора — # ifdef BOOST_NO_VOID_RETURNS
103   Возвращает result_type()
```

<a id="sym-1734967"></a>

## boost::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 114 · function

```
boost::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python()
```

AST · строки 114–119

```
115 Инициализирует — : m_data( const_cast<registration*>(&registered<T>::converters) )
118 Пустое тело функции.
```

<a id="sym-1734968"></a>

## boost::python::converter::detail::return_rvalue_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 123 · function

```
return_rvalue_from_python<T>::result_type boost::python::converter::detail::return_rvalue_from_python::operator ()(PyObject * obj)
```

AST · строки 123–133

```
129 Объявляет — handle<> holder(obj);
131 Возвращает *(T*) (rvalue_result_from_python)(obj, m_data.stage1)
```

<a id="sym-1734969"></a>

## boost::python::converter::detail::return_reference_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 136 · function

```
T boost::python::converter::detail::return_reference_from_python::operator ()(PyObject * obj) const
```

AST · строки 136–141

```
138 Возвращает python::detail::void_ptr_to_reference( (reference_result_from_python)(obj, registered<T>::converters) , (T(*)())0)
```

<a id="sym-1734970"></a>

## boost::python::converter::detail::return_pointer_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 144 · function

```
T boost::python::converter::detail::return_pointer_from_python::operator ()(PyObject * obj) const
```

AST · строки 144–149

```
146 Возвращает T( (pointer_result_from_python)(obj, registered_pointee<T>::converters) )
```

<a id="sym-1734971"></a>

## boost::python::converter::detail::return_object_manager_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/return_from_python.hpp, строка 152 · function

```
T boost::python::converter::detail::return_object_manager_from_python::operator ()(PyObject * obj) const
```

AST · строки 152–157

```
154 Возвращает T( object_manager_traits<T>::adopt(expect_non_null(obj)) )
```

<a id="sym-1734972"></a>

## boost::python::converter::rvalue_from_python_data::BOOST_PYTHON_OFFSETOF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 99 · prototype

```
BOOST_STATIC_ASSERT (==0) boost::python::converter::rvalue_from_python_data::BOOST_PYTHON_OFFSETOF(rvalue_from_python_storage<T>,stage1)
```

[Одноимённые определения макроса](macros.md#macro-127)

Комментарий исходника

```
This must always be a POD struct with m_data its first member.
```

<a id="sym-1734973"></a>

## boost::python::converter::rvalue_from_python_data::rvalue_from_python_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 103 · prototype

```
boost::python::converter::rvalue_from_python_data::rvalue_from_python_data(rvalue_from_python_stage1_data const &)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734976)

Комментарий исходника

```
The usual constructor
```

<a id="sym-1734974"></a>

## boost::python::converter::rvalue_from_python_data::rvalue_from_python_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 108 · prototype

```
boost::python::converter::rvalue_from_python_data::rvalue_from_python_data(void * convertible)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734977)

Комментарий исходника

```
This constructor just sets m_convertible -- used by
implicitly_convertible<> to perform the final step of the
conversion, where the construct() function is already known.
```

<a id="sym-1734975"></a>

## boost::python::converter::rvalue_from_python_data::~rvalue_from_python_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 111 · prototype

```
boost::python::converter::rvalue_from_python_data::~rvalue_from_python_data()
```

[Разбор связанной реализации](symbols-1735.md#sym-1734978)

Комментарий исходника

```
Destroys any object constructed in the storage.
```

<a id="sym-1734976"></a>

## boost::python::converter::rvalue_from_python_data::rvalue_from_python_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 121 · function

```
boost::python::converter::rvalue_from_python_data::rvalue_from_python_data(rvalue_from_python_stage1_data const & _stage1)
```

Выполняет присваивание this->stage1 из _stage1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в this->stage1 значение _stage1
```

<a id="sym-1734977"></a>

## boost::python::converter::rvalue_from_python_data::rvalue_from_python_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 127 · function

```
boost::python::converter::rvalue_from_python_data::rvalue_from_python_data(void * convertible)
```

Выполняет присваивание this->stage1.convertible из convertible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в this->stage1.convertible значение convertible
```

<a id="sym-1734978"></a>

## boost::python::converter::rvalue_from_python_data::~rvalue_from_python_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/rvalue_from_python_data.hpp, строка 133 · function

```
boost::python::converter::rvalue_from_python_data::~rvalue_from_python_data()
```

AST · строки 133–143

```
135 Если (this->stage1.convertible == this->storage.bytes)
137   Объявляет — size_t allocated = sizeof(this->storage);
138   Объявляет — void *ptr = this->storage.bytes;
139   Объявляет — void *aligned_storage = ::boost::alignment::align(boost::python::detail::alignment_of<T>::value, 0, ptr, allocated);
141   Вызывает python::detail::destroy_referent<ref_type>(aligned_storage)
```

<a id="sym-1734979"></a>

## boost::python::converter::shared_ptr_deleter::shared_ptr_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_deleter.hpp, строка 12 · prototype

```
boost::python::converter::shared_ptr_deleter::shared_ptr_deleter(handle<> owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734980"></a>

## boost::python::converter::shared_ptr_deleter::~shared_ptr_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_deleter.hpp, строка 13 · prototype

```
boost::python::converter::shared_ptr_deleter::~shared_ptr_deleter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1734981"></a>

## boost::python::converter::shared_ptr_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_deleter.hpp, строка 15 · prototype

```
void boost::python::converter::shared_ptr_deleter::operator ()(void const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1734982"></a>

## boost::python::converter::shared_ptr_from_python::shared_ptr_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_from_python.hpp, строка 26 · function

```
boost::python::converter::shared_ptr_from_python::shared_ptr_from_python()
```

AST с фрагментами · строки 26–33

```
28 Вызывает converter::registry::insert(&convertible, &construct, type_id<SP<T> >() #ifndef BOOST_PYTHON_NO_PY_SIGNATURES , &converter::expected_from_python_type_direct<T>::get_pytype #endif )
```

<a id="sym-1734983"></a>

## boost::python::converter::shared_ptr_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_from_python.hpp, строка 36 · function

```
void * boost::python::converter::shared_ptr_from_python::convertible(PyObject * p)
```

AST · строки 36–42

```
38 Если (p == Py_None)
39   Возвращает p
41 Возвращает converter::get_lvalue_from_python(p, registered<T>::converters)
```

<a id="sym-1734984"></a>

## boost::python::converter::shared_ptr_from_python::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_from_python.hpp, строка 44 · function

```
void boost::python::converter::shared_ptr_from_python::construct(PyObject * source,rvalue_from_python_stage1_data * data)
```

AST · строки 44–64

```
46 Объявляет — void* const storage = ((converter::rvalue_from_python_storage<SP<T> >*)data)->storage.bytes;
48 Если (data->convertible == source)
49   Операция — new (storage) SP<T>()
50 Иначе
52   Объявляет — void *const storage = ((converter::rvalue_from_python_storage<SP<T> >*)data)->storage.bytes;
54   Если (data->convertible == source)
55     Операция — new (storage) SP<T>()
56   Иначе
58     Объявляет — SP<void> hold_convertible_ref_count((void*)0, shared_ptr_deleter(handle<>(borrowed(source))) );
60     Операция — new (storage) SP<T>(hold_convertible_ref_count, static_cast<T*>(data->convertible))
63 Записывает в data->convertible значение storage
```

<a id="sym-1734985"></a>

## boost::python::converter::shared_ptr_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_to_python.hpp, строка 18 · function

```
PyObject * boost::python::converter::shared_ptr_to_python(shared_ptr<T> const & x)
```

AST · строки 18–26

```
20 Если (!x)
21   Возвращает python::detail::none()
22 Иначе
22   Если (shared_ptr_deleter* d = boost::get_deleter<shared_ptr_deleter>(x))
23     Возвращает incref( get_pointer( d->owner ) )
24   Иначе
25     Возвращает converter::registered<shared_ptr<T> const&>::converters.to_python(&x)
```

<a id="sym-1734986"></a>

## boost::python::converter::shared_ptr_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/converter/shared_ptr_to_python.hpp, строка 30 · function

```
PyObject * boost::python::converter::shared_ptr_to_python(std::shared_ptr<T> const & x)
```

AST · строки 30–38

```
32 Если (!x)
33   Возвращает python::detail::none()
34 Иначе
34   Если (shared_ptr_deleter* d = std::get_deleter<shared_ptr_deleter>(x))
35     Возвращает incref(get_pointer(d->owner))
36   Иначе
37     Возвращает converter::registered<std::shared_ptr<T> const&>::converters.to_python(&x)
```

<a id="sym-1734987"></a>

## boost::python::detail::member::member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 48 · function

```
boost::python::detail::member::member(Data Class::* which)
```

AST · строки 48–48

```
48 Инициализирует — : m_which(which)
48 Пустое тело функции.
```

<a id="sym-1734988"></a>

## boost::python::detail::member::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 50 · function

```
Data & boost::python::detail::member::operator ()(Class & c) const
```

Границы Ctags · строки 50–53

```
52 Возвращает c.*m_which
```

<a id="sym-1734989"></a>

## boost::python::detail::member::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 55 · function

```
void boost::python::detail::member::operator ()(Class & c,typename value_arg<Data>::type d) const
```

AST · строки 55–58

```
57 Записывает в c.*m_which значение d
```

<a id="sym-1734990"></a>

## boost::python::detail::datum::datum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 69 · function

```
boost::python::detail::datum::datum(Data * which)
```

AST · строки 69–69

```
69 Инициализирует — : m_which(which)
69 Пустое тело функции.
```

<a id="sym-1734991"></a>

## boost::python::detail::datum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 71 · function

```
Data & boost::python::detail::datum::operator ()() const
```

Границы Ctags · строки 71–74

```
73 Возвращает *m_which
```

<a id="sym-1734992"></a>

## boost::python::detail::datum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 76 · function

```
void boost::python::detail::datum::operator ()(typename value_arg<Data>::type d) const
```

AST · строки 76–79

```
78 Записывает в *m_which значение d
```

<a id="sym-1734993"></a>

## boost::python::detail::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 151 · prototype

```
object boost::python::detail::make_getter(D & d,P & p,detail::false_,...)
```

[Разбор связанной реализации](symbols-1735.md#sym-1734998)

<a id="sym-1734994"></a>

## boost::python::detail::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 156 · function

```
object boost::python::detail::make_getter(D * d,Policies const & policies,detail::false_,int)
```

AST · строки 156–161

```
158 Возвращает python::make_function( detail::datum<D>(d), policies, mpl::vector1<D&>() )
```

<a id="sym-1734995"></a>

## boost::python::detail::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 165 · function

```
object boost::python::detail::make_getter(D * d,not_specified,detail::false_,long)
```

AST · строки 165–169

```
167 Операция — typedef typename default_datum_getter_policy<D>::type policies;
168 Возвращает detail::make_getter(d, policies(), detail::false_(), 0)
```

<a id="sym-1734996"></a>

## boost::python::detail::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 173 · function

```
object boost::python::detail::make_getter(D C::* pm,Policies const & policies,detail::true_,int)
```

AST · строки 173–185

```
175 Ветка препроцессора — #if BOOST_WORKAROUND(__MWERKS__, BOOST_TESTED_AT(0x3003))
176   Операция — typedef typename detail::remove_cv<C>::type Class;
177   Ветка препроцессора — #else
178     Операция — typedef C Class;
180 Возвращает python::make_function( detail::member<D,Class>(pm) , policies , mpl::vector2<D&,Class&>() )
```

<a id="sym-1734997"></a>

## boost::python::detail::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 189 · function

```
object boost::python::detail::make_getter(D C::* pm,not_specified,detail::true_,long)
```

AST · строки 189–193

```
191 Операция — typedef typename default_member_getter_policy<D>::type policies;
192 Возвращает detail::make_getter(pm, policies(), detail::true_(), 0)
```

<a id="sym-1734998"></a>

## boost::python::detail::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 197 · function

```
object boost::python::detail::make_getter(D & d,P & p,detail::false_,...)
```

AST · строки 197–201

```
200 Возвращает detail::make_getter(&d, p, detail::false_(), 0L)
```

<a id="sym-1734999"></a>

## boost::python::detail::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 213 · function

```
object boost::python::detail::make_setter(D * p,Policies const & policies,detail::false_,int)
```

AST · строки 213–218

```
215 Возвращает python::make_function( detail::datum<D>(p), policies, mpl::vector2<void,D const&>() )
```

<a id="sym-1735000"></a>

## boost::python::detail::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 222 · function

```
object boost::python::detail::make_setter(D C::* pm,Policies const & policies,detail::true_,int)
```

AST · строки 222–229

```
224 Возвращает python::make_function( detail::member<D,C>(pm) , policies , mpl::vector3<void, C&, D const&>() )
```

