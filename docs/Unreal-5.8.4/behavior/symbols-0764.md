# Записи 763001–764000

[По модулям](README.md) · [Предыдущий том](symbols-0763.md) · [Следующий том](symbols-0765.md)

<a id="sym-763001"></a>

## TfSingleton::SetInstanceConstructed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/singleton.h, строка 166 · prototype

```
void TfSingleton::SetInstanceConstructed(T & instance)
```

Комментарий исходника

```
Indicate that the sole instance object has already been created.

This function is public, but can only be called usefully from within
the class T itself. This function is used to allow the constructor of
T to indicate that the sole instance of T has been created, and that
future calls to \c GetInstance() can immediately return \p instance.

The need for this function occurs when the constructor of \c T
generates a call chain that leads to calling \c
TfSingleton<T>::GetInstance(). Until the constructor for \c T has
finished, however, \c TfSingleton<T>::GetInstance() is unable to
return a value. Calling \c SetInstanceConstructed() allows future
calls to \c TfSingleton<T>::GetInstance() to return before \c T's
constructor has finished.

Be sure that \c T has been constructed (enough) before calling this
function. Calling this function anyplace but within the call chain of
\c T's constructor will generate a fatal coding error.
```

<a id="sym-763002"></a>

## TfSingleton::DeleteInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/singleton.h, строка 176 · prototype

```
void TfSingleton::DeleteInstance()
```

Комментарий исходника

```
Destroy the sole instance object of type \c T, if it exists.

A singleton can be destroyed by a call to \c DeleteInstance. This call
is threadsafe in the sense that competing simultaneous calls will not
result in double deletion; however, it is up to the user to ensure
that the instance is not being used in one thread during an attempt to
delete the instance from another thread.  After being destroyed, a
call to \c GetInstance() will create a new instance.
```

<a id="sym-763003"></a>

## TfSingleton::_CreateInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/singleton.h, строка 179 · prototype

```
T * TfSingleton::_CreateInstance(std::atomic<T * > & instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-763004"></a>

## TfSmallVectorBase::ComputeSerendipitousLocalCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 58 · function

```
size_type TfSmallVectorBase::ComputeSerendipitousLocalCapacity()
```

AST · строки 58–62

```
59 Возвращает (alignof(U) <= alignof(_Data<U, 0>)) ? sizeof(_Data<U, 0>) / sizeof(U) : 0
```

<a id="sym-763005"></a>

## TfSmallVectorBase::_UninitializedMove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 82 · function

```
Iterator TfSmallVectorBase::_UninitializedMove(Iterator first,Iterator last,Iterator dest)
```

AST · строки 82–88

```
84 Возвращает std::uninitialized_copy( std::make_move_iterator(first), std::make_move_iterator(last), dest)
```

<a id="sym-763006"></a>

## TfSmallVectorBase::_MoveConstruct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 93 · function

```
void TfSmallVectorBase::_MoveConstruct(U * p,U * src)
```

AST · строки 93–95

```
94 Операция — new (p) U(std::move(*src))
```

<a id="sym-763007"></a>

## TfSmallVectorBase::_DataUnion::GetLocalStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 107 · function

```
void * TfSmallVectorBase::_DataUnion::GetLocalStorage()
```

Выбирает возвращаемое выражение по условию HasLocal. При истинном условии вычисляется _local, при ложном — nullptr.

AST · строки 107–109

```
108 Возвращает HasLocal ? _local : nullptr
```

<a id="sym-763008"></a>

## TfSmallVectorBase::_DataUnion::GetLocalStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 110 · function

```
const void * TfSmallVectorBase::_DataUnion::GetLocalStorage() const
```

Выбирает возвращаемое выражение по условию HasLocal. При истинном условии вычисляется _local, при ложном — nullptr.

AST · строки 110–112

```
111 Возвращает HasLocal ? _local : nullptr
```

<a id="sym-763009"></a>

## TfSmallVectorBase::_DataUnion::GetRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 114 · function

```
void * TfSmallVectorBase::_DataUnion::GetRemoteStorage()
```

AST · строки 114–116

```
115 Возвращает _remote
```

<a id="sym-763010"></a>

## TfSmallVectorBase::_DataUnion::GetRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 117 · function

```
const void * TfSmallVectorBase::_DataUnion::GetRemoteStorage() const
```

AST · строки 117–119

```
118 Возвращает _remote
```

<a id="sym-763011"></a>

## TfSmallVectorBase::_DataUnion::SetRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 121 · function

```
void TfSmallVectorBase::_DataUnion::SetRemoteStorage(void * p)
```

Выполняет присваивание _remote из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–123

```
122 Записывает в _remote значение p
```

<a id="sym-763012"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 188 · function

```
TfSmallVector::TfSmallVector()
```

AST · строки 188–188

```
188 Инициализирует — : _size(0), _capacity(N)
188 Пустое тело функции.
```

<a id="sym-763013"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 192 · function

```
TfSmallVector::TfSmallVector(size_type n)
```

AST · строки 192–199

```
192 Инициализирует — : _capacity(N)
194 Вызывает _InitStorage(n)
195 Объявляет — value_type *d = data();
196 Цикл — for (size_type i = 0; i < n; ++i)
197   Операция — new (d + i) value_type()
```

<a id="sym-763014"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 203 · function

```
TfSmallVector::TfSmallVector(size_type n,const value_type & v)
```

AST · строки 203–207

```
203 Инициализирует — : _capacity(N)
205 Вызывает _InitStorage(n)
206 Вызывает std::uninitialized_fill_n(data(), n, v)
```

<a id="sym-763015"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 212 · function

```
TfSmallVector::TfSmallVector(size_type n,DefaultInitTag)
```

AST · строки 212–219

```
212 Инициализирует — : _capacity(N)
214 Вызывает _InitStorage(n)
215 Объявляет — value_type *d = data();
216 Цикл — for (size_type i = 0; i < n; ++i)
217   Операция — new (d + i) value_type
```

<a id="sym-763016"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 223 · function

```
TfSmallVector::TfSmallVector(const TfSmallVector & rhs)
```

AST · строки 223–226

```
223 Инициализирует — : _capacity(N)
224 Вызывает _InitStorage(rhs.size())
225 Вызывает std::uninitialized_copy(rhs.begin(), rhs.end(), begin())
```

<a id="sym-763017"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 230 · function

```
TfSmallVector::TfSmallVector(TfSmallVector && rhs)
```

AST · строки 230–247

```
230 Инициализирует — : _size(0), _capacity(N)
233 Если (rhs.size() > N)
234   Вызывает _SetRemoteStorage(rhs._GetRemoteStorage())
235   Вызывает std::swap(_capacity, rhs._capacity)
242 Иначе
243   Вызывает _UninitializedMove(rhs.begin(), rhs.end(), begin())
244   Вызывает rhs._Destruct()
246 Вызывает std::swap(_size, rhs._size)
```

<a id="sym-763018"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 250 · function

```
TfSmallVector::TfSmallVector(std::initializer_list<T> values)
```

AST · строки 250–252

```
251 Инициализирует — : TfSmallVector(values.begin(), values.end())
251 Пустое тело функции.
```

<a id="sym-763019"></a>

## TfSmallVector::TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 258 · function

```
TfSmallVector::TfSmallVector(ForwardIterator first,ForwardIterator last)
```

AST · строки 258–262

```
258 Инициализирует — : _capacity(N)
260 Вызывает _InitStorage(std::distance(first, last))
261 Вызывает std::uninitialized_copy(first, last, begin())
```

<a id="sym-763020"></a>

## TfSmallVector::~TfSmallVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 266 · function

```
TfSmallVector::~TfSmallVector()
```

AST · строки 266–269

```
267 Вызывает _Destruct()
268 Вызывает _FreeStorage()
```

<a id="sym-763021"></a>

## TfSmallVector::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 273 · function

```
TfSmallVector & TfSmallVector::operator =(const TfSmallVector & rhs)
```

Границы Ctags · строки 273–278

```
274 Если (this != &rhs)
275   Вызывает assign(rhs.begin(), rhs.end())
277 Возвращает *this
```

<a id="sym-763022"></a>

## TfSmallVector::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 282 · function

```
TfSmallVector & TfSmallVector::operator =(TfSmallVector && rhs)
```

Границы Ctags · строки 282–287

```
283 Если (this != &rhs)
284   Вызывает swap(rhs)
286 Возвращает *this
```

<a id="sym-763023"></a>

## TfSmallVector::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 291 · function

```
TfSmallVector & TfSmallVector::operator =(std::initializer_list<T> ilist)
```

Границы Ctags · строки 291–294

```
292 Вызывает assign(ilist.begin(), ilist.end())
293 Возвращает *this
```

<a id="sym-763024"></a>

## TfSmallVector::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 298 · function

```
void TfSmallVector::swap(TfSmallVector & rhs)
```

AST · строки 298–359

```
300 Если (_IsLocal() && rhs._IsLocal())
301   Объявляет — TfSmallVector *smaller = size() < rhs.size() ? this : &rhs;
302   Объявляет — TfSmallVector *larger = size() < rhs.size() ? &rhs : this;
305   Вызывает std::swap_ranges(smaller->begin(), smaller->end(), larger->begin())
309   Цикл — for (size_type i = smaller->size(); i < larger->size(); ++i)
310     Вызывает _MoveConstruct(smaller->data() + i, &(*larger)[i])
311     Вызывает (*larger)[i].~value_type()
315   Вызывает std::swap(smaller->_size, larger->_size)
320 Иначе
320   Если (!_IsLocal() && !rhs._IsLocal())
321     Объявляет — value_type *tmp = _GetRemoteStorage();
322     Вызывает _SetRemoteStorage(rhs._GetRemoteStorage())
323     Вызывает rhs._SetRemoteStorage(tmp)
325     Вызывает std::swap(_size, rhs._size)
326     Вызывает std::swap(_capacity, rhs._capacity)
331   Иначе
332     Объявляет — TfSmallVector *remote = _IsLocal() ? &rhs : this;
333     Объявляет — TfSmallVector *local = _IsLocal() ? this : &rhs;
337     Объявляет — value_type *remoteStorage = remote->_GetStorage();
345     Цикл — for (size_type i = 0; i < local->size(); ++i)
346       Вызывает _MoveConstruct(remote->_GetLocalStorage() + i, &(*local)[i])
347       Вызывает (*local)[i].~value_type()
352     Вызывает local->_SetRemoteStorage(remoteStorage)
355     Вызывает std::swap(remote->_size, local->_size)
356     Вызывает std::swap(remote->_capacity, local->_capacity)
```

<a id="sym-763025"></a>

## TfSmallVector::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 363 · function

```
iterator TfSmallVector::insert(const_iterator it,value_type && v)
```

AST · строки 363–365

```
364 Возвращает _Insert(it, std::move(v))
```

<a id="sym-763026"></a>

## TfSmallVector::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 369 · function

```
iterator TfSmallVector::insert(const_iterator it,const value_type & v)
```

Возвращает результат _Insert с аргументами it, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–371

```
370 Возвращает _Insert(it, v)
```

<a id="sym-763027"></a>

## TfSmallVector::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 375 · function

```
iterator TfSmallVector::erase(const_iterator it)
```

Возвращает результат erase с аргументами it, it + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–377

```
376 Возвращает erase(it, it + 1)
```

<a id="sym-763028"></a>

## TfSmallVector::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 381 · function

```
iterator TfSmallVector::erase(const_iterator it,const_iterator last)
```

AST · строки 381–406

```
382 Объявляет — value_type *p = const_cast<value_type *>(&*it);
383 Объявляет — value_type *q = const_cast<value_type *>(&*last);
386 Если (p == q)
387   Возвращает iterator(p)
390 Объявляет — const size_type num = std::distance(p, q);
393 Объявляет — value_type *e = data() + size();
394 Вызывает std::move(q, e, p)
397 Цикл — for (value_type *i = (e - num); i != e; ++i)
398   Вызывает i->~value_type()
402 Обновляет _size операцией -= с num
405 Возвращает iterator(p)
```

<a id="sym-763029"></a>

## TfSmallVector::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 410 · function

```
void TfSmallVector::reserve(size_type newCapacity)
```

AST · строки 410–417

```
414 Если (newCapacity > capacity())
415   Вызывает _GrowStorage(newCapacity)
```

<a id="sym-763030"></a>

## TfSmallVector::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 421 · function

```
void TfSmallVector::resize(size_type newSize,const value_type & v=value_type ())
```

AST · строки 421–436

```
424 Если (newSize < size())
425   Вызывает erase(const_iterator(data() + newSize), const_iterator(data() + size()))
431 Иначе
431   Если (newSize > size())
432     Вызывает reserve(newSize)
433     Вызывает std::uninitialized_fill(data() + size(), data() + newSize, v)
434     Записывает в _size значение newSize
```

<a id="sym-763031"></a>

## TfSmallVector::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 441 · function

```
void TfSmallVector::clear()
```

AST · строки 441–444

```
442 Вызывает _Destruct()
443 Записывает в _size значение 0
```

<a id="sym-763032"></a>

## TfSmallVector::assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 451 · function

```
void TfSmallVector::assign(ForwardIterator first,ForwardIterator last)
```

AST · строки 451–457

```
452 Вызывает clear()
453 Объявляет — const size_type newSize = std::distance(first, last);
454 Вызывает reserve(newSize)
455 Вызывает std::uninitialized_copy(first, last, begin())
456 Записывает в _size значение newSize
```

<a id="sym-763033"></a>

## TfSmallVector::assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 461 · function

```
void TfSmallVector::assign(std::initializer_list<T> ilist)
```

AST · строки 461–463

```
462 Вызывает assign(ilist.begin(), ilist.end())
```

<a id="sym-763034"></a>

## TfSmallVector::emplace_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 468 · function

```
void TfSmallVector::emplace_back(Args &&...args)
```

AST · строки 468–474

```
469 Если (size() == capacity())
470   Вызывает _GrowStorage(_NextCapacity())
472 Операция — new (data() + size()) value_type(std::forward<Args>(args)...)
473 Обновляет _size операцией += с 1
```

<a id="sym-763035"></a>

## TfSmallVector::push_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 478 · function

```
void TfSmallVector::push_back(const value_type & v)
```

Передаёт управление emplace_back с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 478–480

```
479 Вызывает emplace_back(v)
```

<a id="sym-763036"></a>

## TfSmallVector::push_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 484 · function

```
void TfSmallVector::push_back(value_type && v)
```

AST · строки 484–486

```
485 Вызывает emplace_back(std::move(v))
```

<a id="sym-763037"></a>

## TfSmallVector::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 492 · function

```
void TfSmallVector::insert(iterator pos,ForwardIterator first,ForwardIterator last)
```

AST · строки 492–579

```
494 Операция — static_assert( std::is_convertible< typename std::iterator_traits<ForwardIterator>::iterator_category, std::forward_iterator_tag>::value, "Input Iterators not supported.");
503 Объявляет — const bool insertAtEnd = pos == end();
505 Объявляет — const long numNewElems = std::distance(first, last);
506 Объявляет — const size_type neededCapacity = size() + numNewElems;
507 Объявляет — const size_type nextCapacity = std::max(_NextCapacity(), neededCapacity);
515 Если (insertAtEnd)
519   Если (neededCapacity > capacity())
520     Вызывает _GrowStorage(nextCapacity)
522   Вызывает std::uninitialized_copy(first, last, end())
523   Обновляет _size операцией += с numNewElems
524   Завершает вызов без значения
527 Если (neededCapacity > capacity())
532   Объявляет — const size_type posI = std::distance(begin(), pos);
533   Объявляет — value_type *newStorage = _Allocate(nextCapacity);
535   Объявляет — iterator newPrefixBegin = iterator(newStorage);
536   Объявляет — iterator newPos = newPrefixBegin + posI;
537   Объявляет — iterator newSuffixBegin = newPos + numNewElems;
538   Вызывает _UninitializedMove(begin(), pos, newPrefixBegin)
539   Вызывает std::uninitialized_copy(first, last, newPos)
540   Вызывает _UninitializedMove(pos, end(), newSuffixBegin)
543   Вызывает _Destruct()
544   Вызывает _FreeStorage()
545   Вызывает _SetRemoteStorage(newStorage)
546   Записывает в _capacity значение nextCapacity
548 Иначе
559   Объявляет — const long numMoveElems = std::distance(pos, end());
560   Объявляет — const long numUninitMoves = std::min(numNewElems, numMoveElems);
561   Объявляет — const long numInitMoves = numMoveElems - numUninitMoves;
562   Объявляет — const long numUninitNews = numNewElems - numUninitMoves;
563   Объявляет — const long numInitNews = numNewElems - numUninitNews;
566   Объявляет — iterator umSrc = pos + numInitMoves;
567   Объявляет — iterator umDst = end() + numUninitNews;
568   Вызывает _UninitializedMove(umSrc, end(), umDst)
569   Вызывает std::copy_backward(pos, umSrc, umDst)
572   Цикл — for (long i=0; i<numInitNews; ++i, ++first, ++pos)
573     Записывает в *pos значение *first
575   Вызывает std::uninitialized_copy(first, last, end())
578 Обновляет _size операцией += с numNewElems
```

<a id="sym-763038"></a>

## TfSmallVector::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 583 · function

```
void TfSmallVector::insert(iterator pos,std::initializer_list<T> ilist)
```

AST · строки 583–585

```
584 Вызывает insert(pos, ilist.begin(), ilist.end())
```

<a id="sym-763039"></a>

## TfSmallVector::pop_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 589 · function

```
void TfSmallVector::pop_back()
```

AST · строки 589–592

```
590 Вызывает back().~value_type()
591 Обновляет _size операцией -= с 1
```

<a id="sym-763040"></a>

## TfSmallVector::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 596 · function

```
size_type TfSmallVector::size() const
```

AST · строки 596–598

```
597 Возвращает _size
```

<a id="sym-763041"></a>

## TfSmallVector::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 602 · function

```
size_type TfSmallVector::max_size()
```

AST · строки 602–604

```
603 Возвращает std::numeric_limits<_SizeMemberType>::max()
```

<a id="sym-763042"></a>

## TfSmallVector::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 608 · function

```
bool TfSmallVector::empty() const
```

AST · строки 608–610

```
609 Возвращает size() == 0
```

<a id="sym-763043"></a>

## TfSmallVector::capacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 617 · function

```
size_type TfSmallVector::capacity() const
```

AST · строки 617–619

```
618 Возвращает _capacity
```

<a id="sym-763044"></a>

## TfSmallVector::internal_capacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 625 · function

```
size_type TfSmallVector::internal_capacity()
```

AST · строки 625–627

```
626 Возвращает N
```

<a id="sym-763045"></a>

## TfSmallVector::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 632 · function

```
iterator TfSmallVector::begin()
```

AST · строки 632–634

```
633 Возвращает iterator(_GetStorage())
```

<a id="sym-763046"></a>

## TfSmallVector::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 636 · function

```
const_iterator TfSmallVector::begin() const
```

AST · строки 636–638

```
637 Возвращает const_iterator(_GetStorage())
```

<a id="sym-763047"></a>

## TfSmallVector::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 640 · function

```
const_iterator TfSmallVector::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–642

```
641 Возвращает begin()
```

<a id="sym-763048"></a>

## TfSmallVector::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 649 · function

```
iterator TfSmallVector::end()
```

AST · строки 649–651

```
650 Возвращает iterator(_GetStorage() + size())
```

<a id="sym-763049"></a>

## TfSmallVector::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 653 · function

```
const_iterator TfSmallVector::end() const
```

AST · строки 653–655

```
654 Возвращает const_iterator(_GetStorage() + size())
```

<a id="sym-763050"></a>

## TfSmallVector::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 657 · function

```
const_iterator TfSmallVector::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–659

```
658 Возвращает end()
```

<a id="sym-763051"></a>

## TfSmallVector::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 666 · function

```
reverse_iterator TfSmallVector::rbegin()
```

AST · строки 666–668

```
667 Возвращает reverse_iterator(end())
```

<a id="sym-763052"></a>

## TfSmallVector::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 670 · function

```
const_reverse_iterator TfSmallVector::rbegin() const
```

AST · строки 670–672

```
671 Возвращает const_reverse_iterator(end())
```

<a id="sym-763053"></a>

## TfSmallVector::crbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 674 · function

```
const_reverse_iterator TfSmallVector::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–676

```
675 Возвращает rbegin()
```

<a id="sym-763054"></a>

## TfSmallVector::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 683 · function

```
reverse_iterator TfSmallVector::rend()
```

AST · строки 683–685

```
684 Возвращает reverse_iterator(begin())
```

<a id="sym-763055"></a>

## TfSmallVector::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 687 · function

```
const_reverse_iterator TfSmallVector::rend() const
```

AST · строки 687–689

```
688 Возвращает const_reverse_iterator(begin())
```

<a id="sym-763056"></a>

## TfSmallVector::crend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 691 · function

```
const_reverse_iterator TfSmallVector::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–693

```
692 Возвращает rend()
```

<a id="sym-763057"></a>

## TfSmallVector::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 699 · function

```
reference TfSmallVector::front()
```

AST · строки 699–701

```
700 Возвращает *begin()
```

<a id="sym-763058"></a>

## TfSmallVector::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 705 · function

```
const_reference TfSmallVector::front() const
```

AST · строки 705–707

```
706 Возвращает *begin()
```

<a id="sym-763059"></a>

## TfSmallVector::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 711 · function

```
reference TfSmallVector::back()
```

AST · строки 711–713

```
712 Возвращает data()[size() - 1]
```

<a id="sym-763060"></a>

## TfSmallVector::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 717 · function

```
const_reference TfSmallVector::back() const
```

AST · строки 717–719

```
718 Возвращает data()[size() - 1]
```

<a id="sym-763061"></a>

## TfSmallVector::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 723 · function

```
reference TfSmallVector::operator [](size_type i)
```

AST · строки 723–725

```
724 Возвращает data()[i]
```

<a id="sym-763062"></a>

## TfSmallVector::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 729 · function

```
const_reference TfSmallVector::operator [](size_type i) const
```

AST · строки 729–731

```
730 Возвращает data()[i]
```

<a id="sym-763063"></a>

## TfSmallVector::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 735 · function

```
value_type * TfSmallVector::data()
```

Возвращает результат _GetStorage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–737

```
736 Возвращает _GetStorage()
```

<a id="sym-763064"></a>

## TfSmallVector::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 741 · function

```
const value_type * TfSmallVector::data() const
```

Возвращает результат _GetStorage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–743

```
742 Возвращает _GetStorage()
```

<a id="sym-763065"></a>

## TfSmallVector::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 747 · function

```
bool TfSmallVector::operator ==(const TfSmallVector & rhs) const
```

AST · строки 747–749

```
748 Возвращает size() == rhs.size() && std::equal(begin(), end(), rhs.begin())
```

<a id="sym-763066"></a>

## TfSmallVector::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 753 · function

```
bool TfSmallVector::operator !=(const TfSmallVector & rhs) const
```

AST · строки 753–755

```
754 Возвращает !operator==(rhs)
```

<a id="sym-763067"></a>

## TfSmallVector::_GetLocalStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 760 · function

```
value_type * TfSmallVector::_GetLocalStorage()
```

AST · строки 760–762

```
761 Возвращает static_cast<value_type *>(_data.GetLocalStorage())
```

<a id="sym-763068"></a>

## TfSmallVector::_GetLocalStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 763 · function

```
const value_type * TfSmallVector::_GetLocalStorage() const
```

AST · строки 763–765

```
764 Возвращает static_cast<const value_type *>(_data.GetLocalStorage())
```

<a id="sym-763069"></a>

## TfSmallVector::_GetRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 767 · function

```
value_type * TfSmallVector::_GetRemoteStorage()
```

AST · строки 767–769

```
768 Возвращает static_cast<value_type *>(_data.GetRemoteStorage())
```

<a id="sym-763070"></a>

## TfSmallVector::_GetRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 770 · function

```
const value_type * TfSmallVector::_GetRemoteStorage() const
```

AST · строки 770–772

```
771 Возвращает static_cast<const value_type *>(_data.GetRemoteStorage())
```

<a id="sym-763071"></a>

## TfSmallVector::_SetRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 774 · function

```
void TfSmallVector::_SetRemoteStorage(value_type * p)
```

AST · строки 774–776

```
775 Вызывает _data.SetRemoteStorage(static_cast<void *>(p))
```

<a id="sym-763072"></a>

## TfSmallVector::_IsLocal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 779 · function

```
bool TfSmallVector::_IsLocal() const
```

Результат определяет оператор <= для левого операнда _capacity и правого операнда N.

AST · строки 779–781

```
780 Возвращает _capacity <= N
```

<a id="sym-763073"></a>

## TfSmallVector::_GetStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 785 · function

```
value_type * TfSmallVector::_GetStorage()
```

AST · строки 785–787

```
786 Возвращает _IsLocal() ? _GetLocalStorage() : _GetRemoteStorage()
```

<a id="sym-763074"></a>

## TfSmallVector::_GetStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 791 · function

```
const value_type * TfSmallVector::_GetStorage() const
```

AST · строки 791–793

```
792 Возвращает _IsLocal() ? _GetLocalStorage() : _GetRemoteStorage()
```

<a id="sym-763075"></a>

## TfSmallVector::_FreeStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 796 · function

```
void TfSmallVector::_FreeStorage()
```

AST · строки 796–800

```
797 Если (!_IsLocal())
798   Вызывает free(_GetRemoteStorage())
```

<a id="sym-763076"></a>

## TfSmallVector::_Destruct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 803 · function

```
void TfSmallVector::_Destruct()
```

AST · строки 803–809

```
804 Объявляет — value_type *b = data();
805 Объявляет — value_type *e = b + size();
806 Цикл — for (value_type *p = b; p != e; ++p)
807   Вызывает p->~value_type()
```

<a id="sym-763077"></a>

## TfSmallVector::_Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 812 · function

```
value_type * TfSmallVector::_Allocate(size_type size)
```

AST · строки 812–814

```
813 Возвращает static_cast<value_type *>(malloc(sizeof(value_type) * size))
```

<a id="sym-763078"></a>

## TfSmallVector::_InitStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 817 · function

```
void TfSmallVector::_InitStorage(size_type size)
```

AST с фрагментами · строки 817–835

```
818 Если (size > capacity())
819   Вызывает _SetRemoteStorage(_Allocate(size))
820   Записывает в _capacity значение size
822 Ветка препроцессора — #if defined(ARCH_COMPILER_GCC) && ARCH_COMPILER_GCC_MAJOR < 11
823   Объявляет — else if constexpr (!_data.HasLocal)
831   Вызывает _data.SetRemoteStorage(nullptr)
834 Записывает в _size значение size
```

<a id="sym-763079"></a>

## TfSmallVector::_GrowStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 839 · function

```
void TfSmallVector::_GrowStorage(const size_type newCapacity)
```

AST · строки 839–846

```
840 Объявляет — value_type *newStorage = _Allocate(newCapacity);
841 Вызывает _UninitializedMove(begin(), end(), iterator(newStorage))
842 Вызывает _Destruct()
843 Вызывает _FreeStorage()
844 Вызывает _SetRemoteStorage(newStorage)
845 Записывает в _capacity значение newCapacity
```

<a id="sym-763080"></a>

## TfSmallVector::_NextCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 851 · function

```
size_type TfSmallVector::_NextCapacity() const
```

AST · строки 851–854

```
852 Объявляет — const size_type cap = capacity();
853 Возвращает cap + (cap / 2) + 1
```

<a id="sym-763081"></a>

## TfSmallVector::_Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 863 · function

```
iterator TfSmallVector::_Insert(const_iterator it,U && v)
```

AST · строки 863–911

```
864 Объявляет — value_type *newEntry;
867 Если (it == end())
868   Вызывает push_back(std::forward<U>(v))
869   Возвращает end() - 1
875 Иначе
875   Если (size() == capacity())
876     Объявляет — const size_type newCapacity = _NextCapacity();
877     Объявляет — value_type *newStorage = _Allocate(newCapacity);
879     Объявляет — value_type *i = const_cast<value_type *>(&*it);
880     Объявляет — value_type *curData = data();
881     Записывает в newEntry значение _UninitializedMove(curData, i, newStorage)
883     Операция — new (newEntry) value_type(std::forward<U>(v))
885     Вызывает _UninitializedMove(i, curData + size(), newEntry + 1)
887     Вызывает _Destruct()
888     Вызывает _FreeStorage()
890     Вызывает _SetRemoteStorage(newStorage)
891     Записывает в _capacity значение newCapacity
896   Иначе
898     Записывает в newEntry значение const_cast<value_type *>(&*it)
899     Объявляет — value_type *last = const_cast<value_type *>(&back());
900     Операция — new (data() + size()) value_type(std::move(*last))
901     Вызывает std::move_backward(newEntry, last, last + 1)
904     Вызывает newEntry->~value_type()
905     Операция — new (newEntry) value_type(std::forward<U>(v))
909 Операция — ++_size
910 Возвращает iterator(newEntry)
```

<a id="sym-763082"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/smallVector.h, строка 928 · function

```
void swap(TfSmallVector<T,N> & a,TfSmallVector<T,N> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 928–931

```
930 Вызывает a.swap(b)
```

<a id="sym-763083"></a>

## TfSpan::TfSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 85 · prototype

```
TfSpan::TfSpan()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763084"></a>

## TfSpan::TfSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 90 · function

```
TfSpan::TfSpan(pointer ptr,index_type count)
```

AST · строки 90–94

```
91 Инициализирует — : _data(ptr), _size(count)
93 Вызывает TF_DEV_AXIOM(count == 0 || ptr)
```

<a id="sym-763085"></a>

## TfSpan::TfSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 97 · function

```
TfSpan::TfSpan(pointer first,pointer last)
```

AST · строки 97–101

```
98 Инициализирует — : TfSpan(first, index_type(last-first))
100 Вызывает TF_DEV_AXIOM(last >= first)
```

<a id="sym-763086"></a>

## TfSpan::TfSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 107 · function

```
TfSpan::TfSpan(Container & cont,typename std::enable_if<!std::is_const<element_type>::value && std::is_same<typename Container::value_type,value_type>::value,Container>::type * =0)
```

AST · строки 107–116

```
113 Инициализирует — : _data(cont.data()), _size(cont.size())
115 Вызывает TF_DEV_AXIOM(_size == 0 || _data)
```

<a id="sym-763087"></a>

## TfSpan::TfSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 122 · function

```
TfSpan::TfSpan(const Container & cont,typename std::enable_if<std::is_same<typename Container::value_type,value_type>::value,Container>::type * =0)
```

AST · строки 122–130

```
127 Инициализирует — : _data(cont.data()), _size(cont.size())
129 Вызывает TF_DEV_AXIOM(_size == 0 || _data)
```

<a id="sym-763088"></a>

## TfSpan::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 133 · function

```
pointer TfSpan::data() const
```

AST · строки 133–133

```
133 Возвращает _data
```

<a id="sym-763089"></a>

## TfSpan::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 136 · function

```
index_type TfSpan::size() const
```

AST · строки 136–136

```
136 Возвращает _size
```

<a id="sym-763090"></a>

## TfSpan::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 139 · function

```
bool TfSpan::empty() const
```

Результат определяет оператор == для левого операнда _size и правого операнда 0.

AST · строки 139–139

```
139 Возвращает _size == 0
```

<a id="sym-763091"></a>

## TfSpan::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 144 · function

```
reference TfSpan::operator [](index_type idx) const
```

AST · строки 144–147

```
145 Вызывает TF_DEV_AXIOM(idx < _size)
146 Возвращает _data[idx]
```

<a id="sym-763092"></a>

## TfSpan::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 150 · function

```
reference TfSpan::front() const
```

AST · строки 150–153

```
151 Вызывает TF_DEV_AXIOM(!empty())
152 Возвращает *begin()
```

<a id="sym-763093"></a>

## TfSpan::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 156 · function

```
reference TfSpan::back() const
```

AST · строки 156–159

```
157 Вызывает TF_DEV_AXIOM(!empty())
158 Возвращает *(end() - 1)
```

<a id="sym-763094"></a>

## TfSpan::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 162 · function

```
iterator TfSpan::begin() const
```

AST · строки 162–162

```
162 Возвращает _data
```

<a id="sym-763095"></a>

## TfSpan::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 165 · function

```
const_iterator TfSpan::cbegin() const
```

AST · строки 165–165

```
165 Возвращает _data
```

<a id="sym-763096"></a>

## TfSpan::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 168 · function

```
iterator TfSpan::end() const
```

AST · строки 168–168

```
168 Возвращает _data + _size
```

<a id="sym-763097"></a>

## TfSpan::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 171 · function

```
const_iterator TfSpan::cend() const
```

AST · строки 171–171

```
171 Возвращает _data + _size
```

<a id="sym-763098"></a>

## TfSpan::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 174 · function

```
reverse_iterator TfSpan::rbegin() const
```

AST · строки 174–175

```
175 Возвращает reverse_iterator(end())
```

<a id="sym-763099"></a>

## TfSpan::crbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 178 · function

```
const_reverse_iterator TfSpan::crbegin() const
```

AST · строки 178–179

```
179 Возвращает const_reverse_iterator(cend())
```

<a id="sym-763100"></a>

## TfSpan::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 182 · function

```
reverse_iterator TfSpan::rend() const
```

AST · строки 182–183

```
183 Возвращает reverse_iterator(begin())
```

<a id="sym-763101"></a>

## TfSpan::crend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 186 · function

```
const_reverse_iterator TfSpan::crend() const
```

AST · строки 186–187

```
187 Возвращает const_reverse_iterator(cbegin())
```

<a id="sym-763102"></a>

## TfSpan::subspan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 193 · function

```
TfSpan<T> TfSpan::subspan(difference_type offset,difference_type count=-1) const
```

AST · строки 193–202

```
194 Вызывает TF_DEV_AXIOM(offset >= 0 && (index_type)offset < _size)
195 Если (count == -1)
196   Возвращает TfSpan<T>(_data + offset, _size - offset)
197 Иначе
198   Вызывает TF_DEV_AXIOM(count >= 0)
199   Вызывает TF_DEV_AXIOM(((index_type)offset+(index_type)count) <= _size)
200   Возвращает TfSpan<T>(_data + offset, count)
```

<a id="sym-763103"></a>

## TfSpan::first

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 205 · function

```
TfSpan<T> TfSpan::first(size_t count) const
```

Возвращает результат subspan с аргументами 0, count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает subspan(0, count)
```

<a id="sym-763104"></a>

## TfSpan::last

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 210 · function

```
TfSpan<T> TfSpan::last(size_t count) const
```

AST · строки 210–213

```
211 Вызывает TF_DEV_AXIOM(_size >= count)
212 Возвращает TfSpan<T>(end() - count, count)
```

<a id="sym-763105"></a>

## TfMakeSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 224 · function

```
TfSpan<typename Container::value_type> TfMakeSpan(Container & cont)
```

AST · строки 224–227

```
226 Возвращает TfSpan<typename Container::value_type>(cont)
```

<a id="sym-763106"></a>

## TfMakeConstSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/span.h, строка 233 · function

```
TfSpan<const typename Container::value_type> TfMakeConstSpan(const Container & cont)
```

AST · строки 233–236

```
235 Возвращает TfSpan<const typename Container::value_type>(cont)
```

<a id="sym-763107"></a>

## TfSpinMutex::TfSpinMutex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 46 · function

```
TfSpinMutex::TfSpinMutex()
```

AST · строки 46–46

```
46 Инициализирует — : _lockState(false)
46 Пустое тело функции.
```

<a id="sym-763108"></a>

## TfSpinMutex::ScopedLock::ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 53 · function

```
TfSpinMutex::ScopedLock::ScopedLock(TfSpinMutex & m)
```

AST · строки 53–55

```
53 Инициализирует — : _mutex(&m)
54 Вызывает Acquire()
```

<a id="sym-763109"></a>

## TfSpinMutex::ScopedLock::ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 58 · prototype

```
TfSpinMutex::ScopedLock::ScopedLock()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763110"></a>

## TfSpinMutex::ScopedLock::~ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 61 · function

```
TfSpinMutex::ScopedLock::~ScopedLock()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает Release()
```

<a id="sym-763111"></a>

## TfSpinMutex::ScopedLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 67 · function

```
void TfSpinMutex::ScopedLock::Acquire(TfSpinMutex & m)
```

AST · строки 67–71

```
68 Вызывает Release()
69 Записывает в _mutex значение &m
70 Вызывает Acquire()
```

<a id="sym-763112"></a>

## TfSpinMutex::ScopedLock::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 75 · function

```
void TfSpinMutex::ScopedLock::Release()
```

AST · строки 75–79

```
76 Если (_acquired)
77   Вызывает _Release()
```

<a id="sym-763113"></a>

## TfSpinMutex::ScopedLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 83 · function

```
void TfSpinMutex::ScopedLock::Acquire()
```

AST · строки 83–88

```
84 Вызывает TF_DEV_AXIOM(_mutex)
85 Вызывает TF_DEV_AXIOM(!_acquired)
86 Вызывает _mutex->Acquire()
87 Записывает в _acquired значение true
```

<a id="sym-763114"></a>

## TfSpinMutex::ScopedLock::TryAcquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 93 · function

```
bool TfSpinMutex::ScopedLock::TryAcquire(TfSpinMutex & m)
```

AST · строки 93–97

```
94 Вызывает Release()
95 Записывает в _mutex значение &m
96 Возвращает TryAcquire()
```

<a id="sym-763115"></a>

## TfSpinMutex::ScopedLock::TryAcquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 102 · function

```
bool TfSpinMutex::ScopedLock::TryAcquire()
```

AST · строки 102–107

```
103 Вызывает TF_DEV_AXIOM(_mutex)
104 Вызывает TF_DEV_AXIOM(!_acquired)
105 Записывает в _acquired значение _mutex->TryAcquire()
106 Возвращает _acquired
```

<a id="sym-763116"></a>

## TfSpinMutex::ScopedLock::_Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 111 · function

```
void TfSpinMutex::ScopedLock::_Release()
```

AST · строки 111–115

```
112 Вызывает TF_DEV_AXIOM(_acquired)
113 Вызывает _mutex->Release()
114 Записывает в _acquired значение false
```

<a id="sym-763117"></a>

## TfSpinMutex::TryAcquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 125 · function

```
bool TfSpinMutex::TryAcquire()
```

AST · строки 125–127

```
126 Возвращает _lockState.exchange(true, std::memory_order_acquire) == false
```

<a id="sym-763118"></a>

## TfSpinMutex::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 132 · function

```
void TfSpinMutex::Acquire()
```

AST · строки 132–137

```
133 Если (ARCH_LIKELY(TryAcquire()))
134   Завершает вызов без значения
136 Вызывает _AcquireContended()
```

<a id="sym-763119"></a>

## TfSpinMutex::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 140 · function

```
void TfSpinMutex::Release()
```

Передаёт управление _lockState.store с аргументами false, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 140–142

```
141 Вызывает _lockState.store(false, std::memory_order_release)
```

<a id="sym-763120"></a>

## TfSpinMutex::_AcquireContended

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinMutex.h, строка 146 · prototype

```
TF_API void TfSpinMutex::_AcquireContended()
```

Реализация для этой записи пока не установлена.

<a id="sym-763121"></a>

## TfSpinRWMutex::TfSpinRWMutex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 58 · function

```
TfSpinRWMutex::TfSpinRWMutex()
```

AST · строки 58–58

```
58 Инициализирует — : _lockState(0)
58 Пустое тело функции.
```

<a id="sym-763122"></a>

## TfSpinRWMutex::ScopedLock::ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 71 · function

```
TfSpinRWMutex::ScopedLock::ScopedLock(TfSpinRWMutex & m,bool write=true)
```

AST · строки 71–75

```
72 Инициализирует — : _mutex(&m) , _acqState(NotAcquired)
74 Вызывает Acquire(write)
```

<a id="sym-763123"></a>

## TfSpinRWMutex::ScopedLock::ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 78 · function

```
TfSpinRWMutex::ScopedLock::ScopedLock()
```

AST · строки 78–78

```
78 Инициализирует — : _mutex(nullptr), _acqState(NotAcquired)
78 Пустое тело функции.
```

<a id="sym-763124"></a>

## TfSpinRWMutex::ScopedLock::~ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 82 · function

```
TfSpinRWMutex::ScopedLock::~ScopedLock()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает Release()
```

<a id="sym-763125"></a>

## TfSpinRWMutex::ScopedLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 89 · function

```
void TfSpinRWMutex::ScopedLock::Acquire(TfSpinRWMutex & m,bool write=true)
```

AST · строки 89–93

```
90 Вызывает Release()
91 Записывает в _mutex значение &m
92 Вызывает Acquire(write)
```

<a id="sym-763126"></a>

## TfSpinRWMutex::ScopedLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 100 · function

```
void TfSpinRWMutex::ScopedLock::Acquire(bool write=true)
```

AST · строки 100–107

```
101 Если (write)
102   Вызывает AcquireWrite()
104 Иначе
105   Вызывает AcquireRead()
```

<a id="sym-763127"></a>

## TfSpinRWMutex::ScopedLock::TryAcquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 113 · function

```
bool TfSpinRWMutex::ScopedLock::TryAcquire(TfSpinRWMutex & m,bool write=true)
```

AST · строки 113–117

```
114 Вызывает Release()
115 Записывает в _mutex значение &m
116 Возвращает TryAcquire(write)
```

<a id="sym-763128"></a>

## TfSpinRWMutex::ScopedLock::TryAcquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 123 · function

```
bool TfSpinRWMutex::ScopedLock::TryAcquire(bool write=true)
```

AST · строки 123–125

```
124 Возвращает write ? TryAcquireWrite() : TryAcquireRead()
```

<a id="sym-763129"></a>

## TfSpinRWMutex::ScopedLock::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 129 · function

```
void TfSpinRWMutex::ScopedLock::Release()
```

AST · строки 129–141

```
130 Выбор ветви — switch (_acqState)
131   Ветка default
132   Ветка NotAcquired
133     Выходит из ближайшего цикла или switch — break;
134   Ветка ReadAcquired
135     Вызывает _ReleaseRead()
136     Выходит из ближайшего цикла или switch — break;
137   Ветка WriteAcquired
138     Вызывает _ReleaseWrite()
139     Выходит из ближайшего цикла или switch — break;
140 Операция — ;
```

<a id="sym-763130"></a>

## TfSpinRWMutex::ScopedLock::AcquireRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 145 · function

```
void TfSpinRWMutex::ScopedLock::AcquireRead()
```

AST · строки 145–150

```
146 Вызывает TF_DEV_AXIOM(_mutex)
147 Вызывает TF_DEV_AXIOM(_acqState == NotAcquired)
148 Вызывает _mutex->AcquireRead()
149 Записывает в _acqState значение ReadAcquired
```

<a id="sym-763131"></a>

## TfSpinRWMutex::ScopedLock::TryAcquireRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 155 · function

```
bool TfSpinRWMutex::ScopedLock::TryAcquireRead()
```

AST · строки 155–163

```
156 Вызывает TF_DEV_AXIOM(_mutex)
157 Вызывает TF_DEV_AXIOM(_acqState == NotAcquired)
158 Если (_mutex->TryAcquireRead())
159   Записывает в _acqState значение ReadAcquired
160   Возвращает true
162 Возвращает false
```

<a id="sym-763132"></a>

## TfSpinRWMutex::ScopedLock::AcquireWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 167 · function

```
void TfSpinRWMutex::ScopedLock::AcquireWrite()
```

AST · строки 167–172

```
168 Вызывает TF_DEV_AXIOM(_mutex)
169 Вызывает TF_DEV_AXIOM(_acqState == NotAcquired)
170 Вызывает _mutex->AcquireWrite()
171 Записывает в _acqState значение WriteAcquired
```

<a id="sym-763133"></a>

## TfSpinRWMutex::ScopedLock::TryAcquireWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 177 · function

```
bool TfSpinRWMutex::ScopedLock::TryAcquireWrite()
```

AST · строки 177–185

```
178 Вызывает TF_DEV_AXIOM(_mutex)
179 Вызывает TF_DEV_AXIOM(_acqState == NotAcquired)
180 Если (_mutex->TryAcquireWrite())
181   Записывает в _acqState значение WriteAcquired
182   Возвращает true
184 Возвращает false
```

<a id="sym-763134"></a>

## TfSpinRWMutex::ScopedLock::UpgradeToWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 191 · function

```
bool TfSpinRWMutex::ScopedLock::UpgradeToWriter()
```

AST · строки 191–196

```
192 Вызывает TF_DEV_AXIOM(_mutex)
193 Вызывает TF_DEV_AXIOM(_acqState == ReadAcquired)
194 Записывает в _acqState значение WriteAcquired
195 Возвращает _mutex->UpgradeToWriter()
```

<a id="sym-763135"></a>

## TfSpinRWMutex::ScopedLock::DowngradeToReader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 203 · function

```
bool TfSpinRWMutex::ScopedLock::DowngradeToReader()
```

AST · строки 203–208

```
204 Вызывает TF_DEV_AXIOM(_mutex)
205 Вызывает TF_DEV_AXIOM(_acqState == WriteAcquired)
206 Записывает в _acqState значение ReadAcquired
207 Возвращает _mutex->DowngradeToReader()
```

<a id="sym-763136"></a>

## TfSpinRWMutex::ScopedLock::_ReleaseRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 212 · function

```
void TfSpinRWMutex::ScopedLock::_ReleaseRead()
```

AST · строки 212–216

```
213 Вызывает TF_DEV_AXIOM(_acqState == ReadAcquired)
214 Вызывает _mutex->ReleaseRead()
215 Записывает в _acqState значение NotAcquired
```

<a id="sym-763137"></a>

## TfSpinRWMutex::ScopedLock::_ReleaseWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 218 · function

```
void TfSpinRWMutex::ScopedLock::_ReleaseWrite()
```

AST · строки 218–222

```
219 Вызывает TF_DEV_AXIOM(_acqState == WriteAcquired)
220 Вызывает _mutex->ReleaseWrite()
221 Записывает в _acqState значение NotAcquired
```

<a id="sym-763138"></a>

## TfSpinRWMutex::TryAcquireRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 231 · function

```
bool TfSpinRWMutex::TryAcquireRead()
```

AST · строки 231–243

```
233 Если (ARCH_LIKELY(!(_lockState.fetch_add(OneReader) & WriterFlag)))
236   Возвращает true
241 Обновляет _lockState операцией -= с OneReader
242 Возвращает false
```

<a id="sym-763139"></a>

## TfSpinRWMutex::AcquireRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 248 · function

```
void TfSpinRWMutex::AcquireRead()
```

AST · строки 248–257

```
249 Цикл с условием — while (true)
250   Если (TryAcquireRead())
251     Завершает вызов без значения
255   Вызывает _WaitForWriter()
```

<a id="sym-763140"></a>

## TfSpinRWMutex::ReleaseRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 260 · function

```
void TfSpinRWMutex::ReleaseRead()
```

AST · строки 260–263

```
262 Обновляет _lockState операцией -= с OneReader
```

<a id="sym-763141"></a>

## TfSpinRWMutex::TryAcquireWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 268 · function

```
bool TfSpinRWMutex::TryAcquireWrite()
```

AST · строки 268–279

```
269 Объявляет — int state = _lockState.fetch_or(WriterFlag);
270 Если (!(state & WriterFlag))
272   Если (state != 0)
274     Вызывает _WaitForReaders()
276   Возвращает true
278 Возвращает false
```

<a id="sym-763142"></a>

## TfSpinRWMutex::AcquireWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 284 · function

```
void TfSpinRWMutex::AcquireWrite()
```

AST · строки 284–293

```
287 Цикл с условием — while (true)
288   Если (TryAcquireWrite())
289     Завершает вызов без значения
291   Вызывает _WaitForWriter()
```

<a id="sym-763143"></a>

## TfSpinRWMutex::ReleaseWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 296 · function

```
void TfSpinRWMutex::ReleaseWrite()
```

AST · строки 296–298

```
297 Обновляет _lockState операцией &= с ~WriterFlag
```

<a id="sym-763144"></a>

## TfSpinRWMutex::UpgradeToWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 306 · function

```
bool TfSpinRWMutex::UpgradeToWriter()
```

AST · строки 306–327

```
310 Объявляет — bool atomic = true;
311 Цикл с условием — while (true)
312   Объявляет — int state = _lockState.fetch_or(WriterFlag);
313   Если (!(state & WriterFlag))
316     Если (_lockState.fetch_sub( OneReader) != (OneReader | WriterFlag))
318       Вызывает _WaitForReaders()
320     Возвращает atomic
324   Записывает в atomic значение false
325   Вызывает _WaitForWriter()
```

<a id="sym-763145"></a>

## TfSpinRWMutex::DowngradeToReader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 334 · function

```
bool TfSpinRWMutex::DowngradeToReader()
```

AST · строки 334–339

```
337 Обновляет _lockState операцией += с (OneReader-1)
338 Возвращает true
```

<a id="sym-763146"></a>

## TfSpinRWMutex::_StagedAcquireWriteStep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 359 · function

```
_StagedAcquireWriteState TfSpinRWMutex::_StagedAcquireWriteStep(_StagedAcquireWriteState curState)
```

AST · строки 359–379

```
360 Объявляет — int state;
361 Выбор ветви — switch (curState)
362   Ветка _StageNotAcquired
363     Записывает в state значение _lockState.fetch_or(WriterFlag)
364     Если (!(state & WriterFlag))
367       Возвращает state == 0 ? _StageAcquired : _StageAcquiring
370     Возвращает _StageNotAcquired
371   Ветка _StageAcquiring
373     Вызывает _WaitForReaders()
374     Возвращает _StageAcquired
375   Ветка _StageAcquired
376   Ветка default
377     Возвращает _StageAcquired
378 Операция — ;
```

<a id="sym-763147"></a>

## TfSpinRWMutex::_WaitForReaders

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 381 · prototype

```
TF_API void TfSpinRWMutex::_WaitForReaders() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763148"></a>

## TfSpinRWMutex::_WaitForWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/spinRWMutex.h, строка 382 · prototype

```
TF_API void TfSpinRWMutex::_WaitForWriter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763149"></a>

## TfGetStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stackTrace.h, строка 23 · prototype

```
TF_API std::string TfGetStackTrace()
```

Комментарий исходника

```
Gets both the C++ and the python stack and returns it as a string.
```

<a id="sym-763150"></a>

## TfPrintStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stackTrace.h, строка 27 · prototype

```
TF_API void TfPrintStackTrace(FILE * file,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-763151"></a>

## TfPrintStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stackTrace.h, строка 31 · prototype

```
TF_API void TfPrintStackTrace(std::ostream & out,std::string const & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-763152"></a>

## TfLogStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stackTrace.h, строка 39 · prototype

```
TF_API void TfLogStackTrace(const std::string & reason,bool logtodb=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-763153"></a>

## TfLogCrash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stackTrace.h, строка 51 · prototype

```
TF_API void TfLogCrash(const std::string & reason,const std::string & message,const std::string & additionalInfo,TfCallContext const & context,bool logToDB)
```

Реализация для этой записи пока не установлена.

<a id="sym-763154"></a>

## TfGetAppLaunchTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stackTrace.h, строка 57 · prototype

```
TF_API time_t TfGetAppLaunchTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-763155"></a>

## TfStackedAccess::InitializeStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 32 · function

```
void TfStackedAccess::InitializeStack()
```

Возвращает результат Derived::_InitializeStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–34

```
33 Возвращает Derived::_InitializeStack()
```

<a id="sym-763156"></a>

## Tf_StackedStorageType::_StackHolder::_StackHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 48 · function

```
Tf_StackedStorageType::_StackHolder::_StackHolder()
```

AST · строки 48–48

```
48 Инициализирует — : _initialized(false)
48 Пустое тело функции.
```

<a id="sym-763157"></a>

## Tf_StackedStorageType::_StackHolder::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 50 · function

```
Stack & Tf_StackedStorageType::_StackHolder::Get()
```

Границы Ctags · строки 50–56

```
51 Если (!_initialized)
52   Записывает в _initialized значение true
53   Вызывает TfStackedAccess::InitializeStack<T>()
55 Возвращает _stack
```

<a id="sym-763158"></a>

## Tf_StackedStorageType::_PerThreadStackStorage::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 65 · function

```
Stack & Tf_StackedStorageType::_PerThreadStackStorage::Get()
```

Границы Ctags · строки 65–67

```
66 Возвращает stack.local().Get()
```

<a id="sym-763159"></a>

## Tf_StackedStorageType::_GlobalStackStorage::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 72 · function

```
Stack & Tf_StackedStorageType::_GlobalStackStorage::Get()
```

Возвращает результат stack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–74

```
73 Возвращает stack.Get()
```

<a id="sym-763160"></a>

## TfStacked::TfStacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 121 · prototype

```
TfStacked::TfStacked(TfStacked const &)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763161"></a>

## TfStacked::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 122 · prototype

```
TfStacked & TfStacked::operator =(TfStacked const &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763162"></a>

## TfStacked::TfStacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 129 · function

```
TfStacked::TfStacked()
```

AST · строки 129–131

```
130 Вызывает _Push(_AsDerived())
```

<a id="sym-763163"></a>

## TfStacked::~TfStacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 134 · function

```
TfStacked::~TfStacked()
```

AST · строки 134–136

```
135 Вызывает _Pop(_AsDerived())
```

<a id="sym-763164"></a>

## TfStacked::GetStackTop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 142 · function

```
Derived const * TfStacked::GetStackTop()
```

AST · строки 142–145

```
143 Объявляет — Stack const &stack = GetStack();
144 Возвращает stack.empty() ? 0 : stack.back()
```

<a id="sym-763165"></a>

## TfStacked::GetStackPrevious

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 152 · function

```
Derived const * TfStacked::GetStackPrevious()
```

AST · строки 152–156

```
153 Объявляет — Stack const &stack = GetStack();
154 Объявляет — size_t size = stack.size();
155 Возвращает size <= 1 ? 0 : stack[size-2]
```

<a id="sym-763166"></a>

## TfStacked::GetStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 159 · function

```
Stack const & TfStacked::GetStack()
```

Возвращает результат _GetStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–161

```
160 Возвращает _GetStack()
```

<a id="sym-763167"></a>

## TfStacked::IsStackTop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 164 · function

```
bool TfStacked::IsStackTop(Derived const * p)
```

AST · строки 164–166

```
165 Возвращает GetStackTop() == p
```

<a id="sym-763168"></a>

## TfStacked::_InitializeStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 175 · function

```
void TfStacked::_InitializeStack()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-763169"></a>

## TfStacked::_Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 178 · function

```
void TfStacked::_Push(Derived const * p)
```

AST · строки 178–180

```
179 Вызывает _GetStack().push_back(p)
```

<a id="sym-763170"></a>

## TfStacked::_Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 183 · function

```
void TfStacked::_Pop(Derived const * p)
```

AST · строки 183–193

```
185 Если (ARCH_LIKELY(IsStackTop(p)))
186   Вызывает _GetStack().pop_back()
187 Иначе
189   Вызывает TF_FATAL_ERROR("Destroyed %s out of stack order.", ArchGetDemangled<Derived>().c_str())
```

<a id="sym-763171"></a>

## TfStacked::_GetStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 195 · function

```
Stack & TfStacked::_GetStack()
```

Границы Ctags · строки 195–208

```
197 Если (ARCH_UNLIKELY(Storage::value.load() == nullptr))
199   Объявляет — _StorageType *old = nullptr;
200   Объявляет — _StorageType *tmp = new _StorageType;
202   Если (!Storage::value.compare_exchange_strong(old, tmp))
204     Операция — delete tmp
207 Возвращает Storage::value.load(std::memory_order_relaxed)->Get()
```

<a id="sym-763172"></a>

## TfStacked::_AsDerived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 210 · function

```
Derived * TfStacked::_AsDerived()
```

AST · строки 210–212

```
211 Возвращает static_cast<Derived *>(this)
```

<a id="sym-763173"></a>

## TfStacked::_AsDerived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stacked.h, строка 214 · function

```
Derived const * TfStacked::_AsDerived() const
```

AST · строки 214–216

```
215 Возвращает static_cast<Derived const *>(this)
```

<a id="sym-763174"></a>

## Tf_StaticDataDefaultFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/staticData.h, строка 92 · function

```
T * Tf_StaticDataDefaultFactory::New()
```

AST · строки 92–92

```
92 Возвращает new T
```

<a id="sym-763175"></a>

## TfStaticData::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/staticData.h, строка 100 · function

```
T * TfStaticData::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает Get()
```

<a id="sym-763176"></a>

## TfStaticData::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/staticData.h, строка 104 · function

```
T & TfStaticData::operator *() const
```

Границы Ctags · строки 104–104

```
104 Возвращает *Get()
```

<a id="sym-763177"></a>

## TfStaticData::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/staticData.h, строка 108 · function

```
T * TfStaticData::Get() const
```

AST · строки 108–111

```
109 Объявляет — T *p = _data;
110 Возвращает ARCH_LIKELY(p) ? p : _TryToCreateData()
```

<a id="sym-763178"></a>

## TfStaticData::IsInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/staticData.h, строка 115 · function

```
bool TfStaticData::IsInitialized() const
```

AST · строки 115–115

```
115 Возвращает _data.load() != nullptr
```

<a id="sym-763179"></a>

## TfStaticData::_TryToCreateData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/staticData.h, строка 118 · function

```
T * TfStaticData::_TryToCreateData() const
```

AST · строки 118–130

```
120 Объявляет — T *tmp = Factory::New();
123 Объявляет — T *n = nullptr;
124 Если (ARCH_LIKELY(_data.compare_exchange_strong(n, tmp)))
125   Возвращает tmp
128 Операция — delete tmp
129 Возвращает _data
```

<a id="sym-763180"></a>

## TfStatus::TfStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/status.h, строка 30 · function

```
TfStatus::TfStatus(TfEnum statusCode,char const * statusCodeString,TfCallContext const & context,const std::string & commentary,TfDiagnosticInfo info,bool quiet)
```

AST · строки 30–35

```
33 Инициализирует — : TfDiagnosticBase(statusCode, statusCodeString, context, commentary, info, quiet)
35 Пустое тело функции.
```

<a id="sym-763181"></a>

## Tf_MapLookupHelper::Lookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 35 · function

```
bool Tf_MapLookupHelper::Lookup(Container const & map,Key const & key,Result * valuePtr)
```

AST · строки 35–45

```
37 Объявляет — typename Container::const_iterator i = map.find(key);
38 Если (i == map.end())
39   Возвращает false
41 Иначе
42   Записывает в *valuePtr значение i->second
43   Возвращает true
```

<a id="sym-763182"></a>

## TfMapLookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 69 · function

```
bool TfMapLookup(Container const & map,Key const & key,Result * valuePtr)
```

AST · строки 69–72

```
71 Возвращает Tf_MapLookupHelper<Container>::Lookup(map, key, valuePtr)
```

<a id="sym-763183"></a>

## TfMapLookupByValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 95 · function

```
const Result TfMapLookupByValue(Container const & map,Key const & key,const Result & defaultValue)
```

AST · строки 95–104

```
98 Объявляет — typename Container::const_iterator i = map.find(key);
99 Если (i == map.end())
100   Возвращает defaultValue
101 Иначе
102   Возвращает i->second
```

<a id="sym-763184"></a>

## TfMapLookupPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 124 · function

```
Container::mapped_type * TfMapLookupPtr(Container & map,Key const & key)
```

AST · строки 124–128

```
126 Объявляет — typename Container::iterator i = map.find(key);
127 Возвращает (i != map.end()) ? &(i->second) : NULL
```

<a id="sym-763185"></a>

## TfMapLookupPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 132 · function

```
Container::mapped_type const * TfMapLookupPtr(Container const & map,Key const & key)
```

AST · строки 132–136

```
134 Объявляет — typename Container::const_iterator i = map.find(key);
135 Возвращает (i != map.end()) ? &(i->second) : NULL
```

<a id="sym-763186"></a>

## TfOrderedPair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 148 · function

```
std::pair<T,T> TfOrderedPair(T a,T b)
```

AST · строки 148–150

```
149 Возвращает (a < b) ? std::pair<T,T>(a,b) : std::pair<T,T>(b,a)
```

<a id="sym-763187"></a>

## TfReset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 170 · function

```
void TfReset(T & obj)
```

AST · строки 170–172

```
171 Вызывает T().swap(obj)
```

<a id="sym-763188"></a>

## Tf_GetEmptyHashMapBucketCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 174 · prototype

```
TF_API size_t Tf_GetEmptyHashMapBucketCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-763189"></a>

## TfReset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 178 · function

```
void TfReset(TfHashMap<Key,Value,Hash,Equal,Alloc> & hash)
```

AST · строки 178–191

```
185 Объявляет — static size_t emptyCount = Tf_GetEmptyHashMapBucketCount();
187 Если (hash.bucket_count() > emptyCount)
188   Вызывает TfHashMap<Key, Value, Hash, Equal, Alloc>(0).swap(hash)
189 Иначе
189   Если (!hash.empty())
190     Вызывает hash.clear()
```

<a id="sym-763190"></a>

## Tf_GetEmptyHashSetBucketCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 193 · prototype

```
TF_API size_t Tf_GetEmptyHashSetBucketCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-763191"></a>

## TfReset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 197 · function

```
void TfReset(TfHashSet<Value,Hash,Equal,Alloc> & hash)
```

AST · строки 197–205

```
198 Объявляет — static size_t emptyCount = Tf_GetEmptyHashSetBucketCount();
201 Если (hash.bucket_count() > emptyCount)
202   Вызывает TfHashSet<Value, Hash, Equal, Alloc>(0).swap(hash)
203 Иначе
203   Если (!hash.empty())
204     Вызывает hash.clear()
```

<a id="sym-763192"></a>

## TfOrderedSetDifference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 220 · function

```
void TfOrderedSetDifference(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result)
```

AST · строки 220–236

```
224 Операция — typedef std::multiset<typename InputIterator2::value_type> SetType;
225 Объявляет — SetType set2(first2, last2);
229 Цикл — for (InputIterator1 i = first1; i != last1; ++i)
230   Объявляет — typename SetType::iterator j = set2.find(*i);
231   Если (j != set2.end())
232     Вызывает set2.erase(j)
233   Иначе
234     Записывает в *result++ значение *i
```

<a id="sym-763193"></a>

## TfOrderedSetDifferenceToContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 252 · function

```
BackInsertionSequence TfOrderedSetDifferenceToContainer(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2)
```

AST · строки 252–259

```
255 Объявляет — BackInsertionSequence result;
256 Вызывает TfOrderedSetDifference(first1, last1, first2, last2, std::back_inserter(result))
258 Возвращает result
```

<a id="sym-763194"></a>

## TfOrderedUniquingSetDifference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 274 · function

```
void TfOrderedUniquingSetDifference(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result)
```

AST · строки 274–289

```
278 Операция — typedef std::set<typename InputIterator1::value_type> Set1Type;
279 Операция — typedef std::set<typename InputIterator2::value_type> Set2Type;
281 Объявляет — Set1Type set1;
282 Объявляет — Set2Type set2(first2, last2);
286 Цикл — for (InputIterator1 i = first1; i != last1; ++i)
287   Если (set1.insert(*i).second && !set2.count(*i))
288     Записывает в *result++ значение *i
```

<a id="sym-763195"></a>

## TfOrderedUniquingSetDifferenceToContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 305 · function

```
BackInsertionSequence TfOrderedUniquingSetDifferenceToContainer(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2)
```

AST · строки 305–314

```
310 Объявляет — BackInsertionSequence result;
311 Вызывает TfOrderedUniquingSetDifference(first1, last1, first2, last2, std::back_inserter(result))
313 Возвращает result
```

<a id="sym-763196"></a>

## TfFindBoundary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 326 · function

```
ForwardIterator TfFindBoundary(ForwardIterator first,ForwardIterator last,Predicate const & pred)
```

AST · строки 326–346

```
329 Объявляет — size_t len = std::distance(first, last);
330 Объявляет — size_t half;
331 Объявляет — ForwardIterator middle;
333 Цикл с условием — while (len > 0)
334   Записывает в half значение len >> 1
335   Записывает в middle значение first
336   Вызывает std::advance(middle, half)
337   Если (pred(*middle))
338     Записывает в first значение middle
339     Операция — ++first
340     Записывает в len значение len - half - 1
342   Иначе
343     Записывает в len значение half
345 Возвращает first
```

<a id="sym-763197"></a>

## TfGet::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 368 · function

```
return_type<PairOrTuple> & TfGet::operator ()(PairOrTuple & p) const
```

Границы Ctags · строки 368–371

```
370 Возвращает std::get<N>(p)
```

<a id="sym-763198"></a>

## TfGet::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 374 · function

```
const return_type<PairOrTuple> & TfGet::operator ()(const PairOrTuple & p) const
```

Границы Ctags · строки 374–378

```
377 Возвращает std::get<N>(p)
```

<a id="sym-763199"></a>

## TfGet::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stl.h, строка 381 · function

```
return_type<PairOrTuple> && TfGet::operator ()(PairOrTuple && p) const
```

Границы Ctags · строки 381–384

```
383 Возвращает std::get<N>(std::move(p))
```

<a id="sym-763200"></a>

## TfStopwatch::Start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 48 · function

```
void TfStopwatch::Start()
```

AST · строки 48–50

```
49 Записывает в _startTick значение ArchGetStartTickTime()
```

<a id="sym-763201"></a>

## TfStopwatch::Stop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 62 · function

```
void TfStopwatch::Stop()
```

AST · строки 62–65

```
63 Обновляет _nTicks операцией += с ArchGetStopTickTime() - _startTick
64 Операция — _sampleCount++
```

<a id="sym-763202"></a>

## TfStopwatch::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 68 · function

```
void TfStopwatch::Reset()
```

AST · строки 68–71

```
69 Записывает в _nTicks значение 0
70 Записывает в _sampleCount значение 0
```

<a id="sym-763203"></a>

## TfStopwatch::AddFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 80 · function

```
void TfStopwatch::AddFrom(const TfStopwatch & t)
```

AST · строки 80–83

```
81 Обновляет _nTicks операцией += с t._nTicks
82 Обновляет _sampleCount операцией += с t._sampleCount
```

<a id="sym-763204"></a>

## TfStopwatch::GetNanoseconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 90 · function

```
int64_t TfStopwatch::GetNanoseconds() const
```

Возвращает результат ArchTicksToNanoseconds с аргументами _nTicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает ArchTicksToNanoseconds(_nTicks)
```

<a id="sym-763205"></a>

## TfStopwatch::GetMicroseconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 98 · function

```
int64_t TfStopwatch::GetMicroseconds() const
```

AST · строки 98–100

```
99 Возвращает GetNanoseconds() / 1000
```

<a id="sym-763206"></a>

## TfStopwatch::GetMilliseconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 103 · function

```
int64_t TfStopwatch::GetMilliseconds() const
```

AST · строки 103–105

```
104 Возвращает GetMicroseconds() / 1000
```

<a id="sym-763207"></a>

## TfStopwatch::GetSampleCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 112 · function

```
size_t TfStopwatch::GetSampleCount() const
```

AST · строки 112–114

```
113 Возвращает _sampleCount
```

<a id="sym-763208"></a>

## TfStopwatch::GetSeconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 117 · function

```
double TfStopwatch::GetSeconds() const
```

Возвращает результат ArchTicksToSeconds с аргументами _nTicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает ArchTicksToSeconds(_nTicks)
```

<a id="sym-763209"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stopwatch.h, строка 133 · prototype

```
TF_API std::ostream & operator <<(std::ostream & out,const TfStopwatch & s)
```

Комментарий исходника

```
Output a TfStopwatch, using the format seconds.

The elapsed time in the stopwatch is output in seconds.  Note that the
timer need not be stopped.

\ingroup group_tf_DebuggingOutput
```

<a id="sym-763210"></a>

## TfStringPrintf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 57 · prototype

```
TF_API std::string TfStringPrintf(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-763211"></a>

## TfVStringPrintf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 73 · prototype

```
TF_API std::string TfVStringPrintf(const std::string & fmt,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-763212"></a>

## TfVStringPrintf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 78 · prototype

```
TF_API std::string TfVStringPrintf(const char * fmt,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-763213"></a>

## TfSafeString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 87 · function

```
std::string TfSafeString(const char * ptr)
```

AST · строки 87–89

```
88 Возвращает ptr ? std::string(ptr) : std::string()
```

<a id="sym-763214"></a>

## TfIntToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 92 · function

```
std::string TfIntToString(int i)
```

Возвращает результат TfStringPrintf с аргументами "%d", i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает TfStringPrintf("%d", i)
```

<a id="sym-763215"></a>

## TfStringToDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 115 · prototype

```
TF_API double TfStringToDouble(const std::string & txt)
```

Комментарий исходника

```
Converts text string to double

This method converts strings to floating point numbers.  It is similar to
libc's atof(), but performs the conversion much more quickly.

It expects somewhat valid input: it will continue parsing the input until
it hits an unrecognized character, as described by the regexp below, and
at that point will return the results up to that point.

(-?[0-9]+(\.[0-9]*)?|-?\.[0-9]+)([eE][-+]?[0-9]+)?

It will not check to see if there is any input at all, or whitespace
after the digits.  Ie:
TfStringToDouble("") == 0.0
TfStringToDouble("blah") == 0.0
TfStringToDouble("-") == -0.0
TfStringToDouble("1.2foo") == 1.2

\note \c TfStringToDouble is a wrapper around the extern-c TfStringToDouble
```

<a id="sym-763216"></a>

## TfStringToDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 118 · prototype

```
TF_API double TfStringToDouble(const char * text)
```

Комментарий исходника

```
\overload
```

<a id="sym-763217"></a>

## TfStringToDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 121 · prototype

```
TF_API double TfStringToDouble(const char * text,int len)
```

Комментарий исходника

```
\overload
```

<a id="sym-763218"></a>

## TfStringToLong

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 135 · prototype

```
TF_API long TfStringToLong(const std::string & txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763219"></a>

## TfStringToLong

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 140 · prototype

```
TF_API long TfStringToLong(const char * txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763220"></a>

## TfStringToULong

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 153 · prototype

```
TF_API unsigned long TfStringToULong(const std::string & txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763221"></a>

## TfStringToULong

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 158 · prototype

```
TF_API unsigned long TfStringToULong(const char * txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763222"></a>

## TfStringToInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 172 · prototype

```
TF_API int64_t TfStringToInt64(const std::string & txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763223"></a>

## TfStringToInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 176 · prototype

```
TF_API int64_t TfStringToInt64(const char * txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763224"></a>

## TfStringToUInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 189 · prototype

```
TF_API uint64_t TfStringToUInt64(const std::string & txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763225"></a>

## TfStringToUInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 193 · prototype

```
TF_API uint64_t TfStringToUInt64(const char * txt,bool * outOfRange=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763226"></a>

## Tf_StringStartsWithImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 196 · function

```
bool Tf_StringStartsWithImpl(char const * s,size_t slen,char const * prefix,size_t prelen)
```

AST · строки 196–200

```
199 Возвращает slen >= prelen && strncmp(s, prefix, prelen) == 0
```

<a id="sym-763227"></a>

## TfStringStartsWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 204 · function

```
bool TfStringStartsWith(const std::string & s,const char * prefix)
```

AST · строки 204–208

```
206 Возвращает Tf_StringStartsWithImpl( s.c_str(), s.length(), prefix, strlen(prefix))
```

<a id="sym-763228"></a>

## TfStringStartsWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 212 · function

```
bool TfStringStartsWith(const std::string & s,const std::string & prefix)
```

AST · строки 212–214

```
213 Возвращает TfStringStartsWith(s, prefix.c_str())
```

<a id="sym-763229"></a>

## Tf_StringEndsWithImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 217 · function

```
bool Tf_StringEndsWithImpl(char const * s,size_t slen,char const * suffix,size_t suflen)
```

AST · строки 217–221

```
220 Возвращает slen >= suflen && strcmp(s + (slen - suflen), suffix) == 0
```

<a id="sym-763230"></a>

## TfStringEndsWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 224 · function

```
bool TfStringEndsWith(const std::string & s,const char * suffix)
```

AST · строки 224–228

```
226 Возвращает Tf_StringEndsWithImpl(s.c_str(), s.length(), suffix, strlen(suffix))
```

<a id="sym-763231"></a>

## TfStringEndsWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 232 · function

```
bool TfStringEndsWith(const std::string & s,const std::string & suffix)
```

AST · строки 232–235

```
234 Возвращает TfStringEndsWith(s, suffix.c_str())
```

<a id="sym-763232"></a>

## TfStringContains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 240 · prototype

```
TF_API bool TfStringContains(const std::string & s,const char * substring)
```

Реализация для этой записи пока не установлена.

<a id="sym-763233"></a>

## TfStringContains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 244 · function

```
bool TfStringContains(const std::string & s,const std::string & substring)
```

AST · строки 244–246

```
245 Возвращает TfStringContains(s, substring.c_str())
```

<a id="sym-763234"></a>

## TfStringContains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 250 · prototype

```
TF_API bool TfStringContains(const std::string & s,const TfToken & substring)
```

Реализация для этой записи пока не установлена.

<a id="sym-763235"></a>

## TfStringToLower

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 254 · prototype

```
TF_API std::string TfStringToLower(const std::string & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-763236"></a>

## TfStringToUpper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 258 · prototype

```
TF_API std::string TfStringToUpper(const std::string & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-763237"></a>

## TfStringCapitalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 263 · prototype

```
TF_API std::string TfStringCapitalize(const std::string & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-763238"></a>

## TfStringToLowerAscii

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 277 · prototype

```
TF_API std::string TfStringToLowerAscii(const std::string & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-763239"></a>

## TfStringTrimLeft

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 284 · prototype

```
TF_API std::string TfStringTrimLeft(const std::string & s,const char * trimChars=" \n\t\r")
```

Реализация для этой записи пока не установлена.

<a id="sym-763240"></a>

## TfStringTrimRight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 292 · prototype

```
TF_API std::string TfStringTrimRight(const std::string & s,const char * trimChars=" \n\t\r")
```

Реализация для этой записи пока не установлена.

<a id="sym-763241"></a>

## TfStringTrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 301 · prototype

```
TF_API std::string TfStringTrim(const std::string & s,const char * trimChars=" \n\t\r")
```

Реализация для этой записи пока не установлена.

<a id="sym-763242"></a>

## TfStringGetCommonPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 310 · prototype

```
TF_API std::string TfStringGetCommonPrefix(std::string a,std::string b)
```

Реализация для этой записи пока не установлена.

<a id="sym-763243"></a>

## TfStringGetSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 318 · prototype

```
TF_API std::string TfStringGetSuffix(const std::string & name,char delimiter='.')
```

Реализация для этой записи пока не установлена.

<a id="sym-763244"></a>

## TfStringGetBeforeSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 327 · prototype

```
TF_API std::string TfStringGetBeforeSuffix(const std::string & name,char delimiter='.')
```

Реализация для этой записи пока не установлена.

<a id="sym-763245"></a>

## TfGetBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 333 · prototype

```
TF_API std::string TfGetBaseName(const std::string & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-763246"></a>

## TfGetPathName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 347 · prototype

```
TF_API std::string TfGetPathName(const std::string & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-763247"></a>

## TfStringReplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 355 · prototype

```
TF_API std::string TfStringReplace(const std::string & source,const std::string & from,const std::string & to)
```

Реализация для этой записи пока не установлена.

<a id="sym-763248"></a>

## TfStringJoin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 364 · function

```
std::string TfStringJoin(ForwardIterator begin,ForwardIterator end,const char * separator=" ")
```

AST · строки 364–391

```
368 Если (begin == end)
369   Возвращает std::string()
371 Объявляет — size_t distance = std::distance(begin, end);
372 Если (distance == 1)
373   Возвращает *begin
375 Объявляет — std::string retVal;
377 Объявляет — size_t sum = 0;
378 Объявляет — ForwardIterator i = begin;
379 Цикл — for (i = begin; i != end; ++i)
380   Обновляет sum операцией += с i->size()
381 Вызывает retVal.reserve(sum + strlen(separator) * (distance - 1))
383 Записывает в i значение begin
384 Вызывает retVal.append(*i)
385 Цикл с условием — while (++i != end)
386   Вызывает retVal.append(separator)
387   Вызывает retVal.append(*i)
390 Возвращает retVal
```

<a id="sym-763249"></a>

## TfStringJoin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 398 · prototype

```
TF_API std::string TfStringJoin(const std::vector<std::string> & strings,const char * separator=" ")
```

Реализация для этой записи пока не установлена.

<a id="sym-763250"></a>

## TfStringJoin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 406 · prototype

```
TF_API std::string TfStringJoin(const std::set<std::string> & strings,const char * separator=" ")
```

Реализация для этой записи пока не установлена.

<a id="sym-763251"></a>

## TfStringSplit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 415 · prototype

```
TF_API std::vector<std::string> TfStringSplit(std::string const & src,std::string const & separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-763252"></a>

## TfStringTokenize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 428 · prototype

```
TF_API std::vector<std::string> TfStringTokenize(const std::string & source,const char * delimiters=" \t\n")
```

Реализация для этой записи пока не установлена.

<a id="sym-763253"></a>

## TfStringTokenizeToSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 435 · prototype

```
TF_API std::set<std::string> TfStringTokenizeToSet(const std::string & source,const char * delimiters=" \t\n")
```

Реализация для этой записи пока не установлена.

<a id="sym-763254"></a>

## TfQuotedStringTokenize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 449 · prototype

```
TF_API std::vector<std::string> TfQuotedStringTokenize(const std::string & source,const char * delimiters=" \t\n",std::string * errors=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763255"></a>

## TfMatchedStringTokenize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 465 · prototype

```
TF_API std::vector<std::string> TfMatchedStringTokenize(const std::string & source,char openDelimiter,char closeDelimiter,char escapeCharacter='\0',std::string * errors=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-763256"></a>

## TfMatchedStringTokenize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 479 · function

```
std::vector<std::string> TfMatchedStringTokenize(const std::string & source,char openDelimiter,char closeDelimiter,std::string * errors)
```

Возвращает результат TfMatchedStringTokenize с аргументами source, openDelimiter, closeDelimiter, '\0', errors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–486

```
484 Возвращает TfMatchedStringTokenize(source, openDelimiter, closeDelimiter, '\0', errors)
```

<a id="sym-763257"></a>

## TfDictionaryLessThan::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 531 · function

```
bool TfDictionaryLessThan::operator ()(const std::string & lhs,const std::string & rhs) const
```

AST · строки 531–549

```
537 Объявляет — const unsigned char l = lhs.c_str()[0], r = rhs.c_str()[0];
538 Объявляет — const bool bothAscii = l < 0x80 && r < 0x80;
539 Объявляет — const bool differsIgnoringCase = (l & ~0x20) != (r & ~0x20);
540 Объявляет — const bool inLetterZone = (l >= 0x40) && (r >= 0x40);
541 Если (ARCH_LIKELY(bothAscii && differsIgnoringCase && inLetterZone))
544   Возвращает ((l + 5) & 31) < ((r + 5) & 31)
546 Иначе
547   Возвращает _LessImpl(lhs, rhs)
```

<a id="sym-763258"></a>

## TfDictionaryLessThan::_LessImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 551 · prototype

```
TF_API bool TfDictionaryLessThan::_LessImpl(const std::string & lhs,const std::string & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763259"></a>

## TfStringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 562 · function

```
std::string TfStringify(const T & v)
```

AST · строки 562–573

```
564 Если (std::is_enum<T>::value)
565   Возвращает TfEnum::GetName(v)
567 Иначе
568   Объявляет — std::ostringstream stream;
569   Вызывает stream.imbue(std::locale::classic())
570   Операция — stream << v
571   Возвращает stream.str()
```

<a id="sym-763260"></a>

## TfStringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 576 · prototype

```
TF_API std::string TfStringify(bool v)
```

Комментарий исходника

```
\overload
```

<a id="sym-763261"></a>

## TfStringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 578 · prototype

```
TF_API std::string TfStringify(std::string const &)
```

Комментарий исходника

```
\overload
```

<a id="sym-763262"></a>

## TfStringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 580 · prototype

```
TF_API std::string TfStringify(float)
```

Комментарий исходника

```
\overload
```

<a id="sym-763263"></a>

## TfStringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 582 · prototype

```
TF_API std::string TfStringify(double)
```

Комментарий исходника

```
\overload
```

<a id="sym-763264"></a>

## TfDoubleToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 590 · prototype

```
TF_API bool TfDoubleToString(double d,char * buffer,int len,bool emitTrailingZero)
```

Комментарий исходника

```
Writes the string representation of \c d to \c buffer of length \c len.
If \c emitTrailingZero is true, the string representation will end with .0
in the case where d is an integer otherwise it will be omitted.
The buffer length must be at least 25 in order to ensure that all doubles
values can be represented.
Returns whether the conversion was successful.
```

<a id="sym-763265"></a>

## TfStreamFloat::TfStreamFloat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 598 · function

```
TfStreamFloat::TfStreamFloat(float f)
```

AST · строки 598–598

```
598 Инициализирует — : value(f)
598 Пустое тело функции.
```

<a id="sym-763266"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 602 · prototype

```
TF_API std::ostream & operator <<(std::ostream & o,TfStreamFloat t)
```

Реализация для этой записи пока не установлена.

<a id="sym-763267"></a>

## TfStreamDouble::TfStreamDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 609 · function

```
TfStreamDouble::TfStreamDouble(double d)
```

AST · строки 609–609

```
609 Инициализирует — : value(d)
609 Пустое тело функции.
```

<a id="sym-763268"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 613 · prototype

```
TF_API std::ostream & operator <<(std::ostream & o,TfStreamDouble t)
```

Реализация для этой записи пока не установлена.

<a id="sym-763269"></a>

## TfUnstringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 622 · function

```
T TfUnstringify(const std::string & instring,bool * status=NULL)
```

AST · строки 622–630

```
624 Объявляет — T v = T();
625 Объявляет — std::istringstream stream(instring);
626 Операция — stream >> v
627 Если (status && !stream)
628   Записывает в *status значение false
629 Возвращает v
```

<a id="sym-763270"></a>

## TfUnstringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 635 · prototype

```
TF_API bool TfUnstringify(const std::string & instring,bool * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-763271"></a>

## TfUnstringify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 639 · prototype

```
TF_API std::string TfUnstringify(const std::string & instring,bool * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-763272"></a>

## TfStringGlobToRegex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 647 · prototype

```
TF_API std::string TfStringGlobToRegex(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-763273"></a>

## TfEscapeString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 680 · prototype

```
TF_API std::string TfEscapeString(const std::string & in)
```

Комментарий исходника

```
Process escape sequences in ANSI C string constants.

The following escape sequences are accepted:

\li `\\`:    backslash
\li `\a`:     ring the bell
\li `\b`:     backspace
\li `\f`:     form feed
\li `\n`:     new line
\li `\r`:     carriage return
\li `\t`:     tab
\li `\v`:     vertical tab
\li `\xdd`:   hex constant
\li `\ddd`:   octal constant

So, if the two-character sequence `\n` appears in the string, it is
replaced by an actual newline.  Each hex and octal constant translates into
one character in the output string.  Hex constants can be up to 2 digits,
octal constants can be up to 3 digits.  Both are terminated by a character
that is not a valid constant.  Note that it is good practice to encode hex
and octal constants with maximum width (2 and 3 digits, respectively) using
leading zeroes if necessary.  This avoids problems where characters after
the hex/octal constant that shouldn't be part of the constant get
interpreted as part of it.  For example, the sequence `\x2defaced` will
produce the characters "-efaced" when what was probably intended was the
character 0x02 (STX) followed by "defaced".

Illegal escape sequences are replaced by the character following the
backslash, so the two character sequence `\c` would become "c".  Processing
continues until the input hits a NUL character in the input string -
anything appearing after the NUL will be ignored.
```

<a id="sym-763274"></a>

## TfEscapeStringReplaceChar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 681 · prototype

```
TF_API void TfEscapeStringReplaceChar(const char ** in,char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-763275"></a>

## TfStringCatPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 700 · prototype

```
TF_API std::string TfStringCatPaths(const std::string & prefix,const std::string & suffix)
```

Реализация для этой записи пока не установлена.

<a id="sym-763276"></a>

## TfIsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 709 · function

```
bool TfIsValidIdentifier(std::string const & identifier)
```

AST · строки 709–723

```
711 Объявляет — char const *p = identifier.c_str();
712 Объявляет — auto letter = [](unsigned c) { return ((c-'A') < 26) || ((c-'a') < 26); };
713 Объявляет — auto number = [](unsigned c) { return (c-'0') < 10; };
714 Объявляет — auto under = [](unsigned c) { return c == '_'; };
715 Объявляет — unsigned x = *p;
716 Если (!x || number(x))
717   Возвращает false
719 Цикл с условием — while (letter(x) || number(x) || under(x))
720   Записывает в x значение *p++
721 Операция — ;
722 Возвращает x == 0
```

<a id="sym-763277"></a>

## TfIsValidIdentifier::__anon3fecec4f0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 712 · function

```
TfIsValidIdentifier::__anon3fecec4f0102(unsigned c)
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — []
712 Возвращает ((c-'A') < 26) || ((c-'a') < 26)
```

<a id="sym-763278"></a>

## TfIsValidIdentifier::__anon3fecec4f0202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 713 · function

```
TfIsValidIdentifier::__anon3fecec4f0202(unsigned c)
```

Лямбда AST · строки 713–713

```
713 Захват лямбды — []
713 Возвращает (c-'0') < 10
```

<a id="sym-763279"></a>

## TfIsValidIdentifier::__anon3fecec4f0302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 714 · function

```
TfIsValidIdentifier::__anon3fecec4f0302(unsigned c)
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — []
714 Возвращает c == '_'
```

<a id="sym-763280"></a>

## TfMakeValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 729 · prototype

```
TF_API std::string TfMakeValidIdentifier(const std::string & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-763281"></a>

## TfGetXmlEscapedString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/stringUtils.h, строка 736 · prototype

```
TF_API std::string TfGetXmlEscapedString(const std::string & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-763282"></a>

## TfAbs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/tf.h, строка 44 · function

```
PXR_NAMESPACE_OPEN_SCOPE int TfAbs(int v)
```

AST · строки 44–46

```
45 Возвращает (v < 0 ? -v : v)
```

<a id="sym-763283"></a>

## TfAbs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/tf.h, строка 49 · function

```
double TfAbs(double v)
```

Возвращает результат fabs с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает fabs(v)
```

<a id="sym-763284"></a>

## TfMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/tf.h, строка 55 · function

```
T TfMin(const T & v1,const T & v2)
```

AST · строки 55–57

```
56 Возвращает (v1 < v2 ? v1 : v2)
```

<a id="sym-763285"></a>

## TfMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/tf.h, строка 61 · function

```
T TfMax(const T & v1,const T & v2)
```

AST · строки 61–63

```
62 Возвращает (v1 > v2 ? v1 : v2)
```

<a id="sym-763286"></a>

## TfDeleter::operator () 

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/tf.h, строка 100 · function

```
void TfDeleter::operator () (T * t) const
```

AST · строки 100–102

```
101 Операция — delete t
```

<a id="sym-763287"></a>

## TfDeleter::operator () 

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/tf.h, строка 105 · function

```
void TfDeleter::operator () (std::pair<T1,T2 * > p) const
```

AST · строки 105–107

```
106 Операция — delete p.second
```

<a id="sym-763288"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 76 · prototype

```
TfToken::TfToken()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763289"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 79 · function

```
TfToken::TfToken(TfToken const & rhs)
```

AST · строки 79–79

```
79 Инициализирует — : _rep(rhs._rep)
79 Вызывает _AddRef()
```

<a id="sym-763290"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 82 · function

```
TfToken::TfToken(TfToken && rhs)
```

AST · строки 82–84

```
82 Инициализирует — : _rep(rhs._rep)
83 Записывает в rhs._rep значение TfPointerAndBits<const _Rep>()
```

<a id="sym-763291"></a>

## TfToken::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 87 · function

```
TfToken & TfToken::operator =(TfToken const & rhs)
```

Границы Ctags · строки 87–94

```
88 Если (&rhs != this)
89   Вызывает rhs._AddRef()
90   Вызывает _RemoveRef()
91   Записывает в _rep значение rhs._rep
93 Возвращает *this
```

<a id="sym-763292"></a>

## TfToken::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 97 · function

```
TfToken & TfToken::operator =(TfToken && rhs)
```

Границы Ctags · строки 97–104

```
98 Если (&rhs != this)
99   Вызывает _RemoveRef()
100   Записывает в _rep значение rhs._rep
101   Записывает в rhs._rep значение TfPointerAndBits<const _Rep>()
103 Возвращает *this
```

<a id="sym-763293"></a>

## TfToken::~TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 107 · function

```
TfToken::~TfToken()
```

Передаёт управление _RemoveRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает _RemoveRef()
```

<a id="sym-763294"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 114 · prototype

```
TF_API TfToken::TfToken(std::string const & s)
```

Комментарий исходника

```
Acquire a token for the given string.

This constructor involves a string hash and a lookup in the global
table, and so should not be done more often than necessary.  When
possible, create a token once and reuse it many times.
```

<a id="sym-763295"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 120 · prototype

```
TF_API TfToken::TfToken(std::string const & s,_ImmortalTag)
```

Комментарий исходника

```
\overload
Create a token for \p s, and make it immortal.  If \p s exists in the
token table already and is not immortal, make it immortal.  Immortal
tokens are faster to copy than mortal tokens, but they will never expire
and release their memory.
```

<a id="sym-763296"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 127 · prototype

```
TF_API TfToken::TfToken(char const * s)
```

Комментарий исходника

```
Acquire a token for the given string.

This constructor involves a string hash and a lookup in the global
table, and so should not be done more often than necessary.  When
possible, create a token once and reuse it many times.
```

<a id="sym-763297"></a>

## TfToken::TfToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 133 · prototype

```
TF_API TfToken::TfToken(char const * s,_ImmortalTag)
```

Комментарий исходника

```
\overload
Create a token for \p s, and make it immortal.  If \p s exists in the
token table already and is not immortal, make it immortal.  Immortal
tokens are faster to copy than mortal tokens, but they will never expire
and release their memory.
```

<a id="sym-763298"></a>

## TfToken::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 139 · prototype

```
TF_API TfToken TfToken::Find(std::string const & s)
```

Комментарий исходника

```
Find the token for the given string, if one exists.

If a token has previous been created for the given string, this
will return it.  Otherwise, the empty token will be returned.
```

<a id="sym-763299"></a>

## TfToken::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 146 · prototype

```
size_t TfToken::Hash() const
```

[Разбор связанной реализации](symbols-0764.md#sym-763336)

Комментарий исходника

```
Return a size_t hash for this token.

The hash is based on the token's storage identity; this is immutable
as long as the token is in use anywhere in the process.
```

<a id="sym-763300"></a>

## TfToken::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 150 · function

```
size_t TfToken::HashFunctor::operator ()(TfToken const & token) const
```

Возвращает результат token.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает token.Hash()
```

<a id="sym-763301"></a>

## TfToken::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 169 · function

```
size_t TfToken::size() const
```

AST · строки 169–172

```
170 Объявляет — _Rep const *rep = _rep.Get();
171 Возвращает rep ? rep->_str.size() : 0
```

<a id="sym-763302"></a>

## TfToken::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 179 · function

```
char const * TfToken::GetText() const
```

AST · строки 179–182

```
180 Объявляет — _Rep const *rep = _rep.Get();
181 Возвращает rep ? rep->_str.c_str() : ""
```

<a id="sym-763303"></a>

## TfToken::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 185 · function

```
char const * TfToken::data() const
```

Возвращает результат GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает GetText()
```

<a id="sym-763304"></a>

## TfToken::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 190 · function

```
std::string const & TfToken::GetString() const
```

Границы Ctags · строки 190–193

```
191 Объявляет — _Rep const *rep = _rep.Get();
192 Возвращает rep ? rep->_str : _GetEmptyString()
```

<a id="sym-763305"></a>

## TfToken::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 196 · function

```
void TfToken::Swap(TfToken & other)
```

Передаёт управление std::swap с аргументами _rep, other._rep. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает std::swap(_rep, other._rep)
```

<a id="sym-763306"></a>

## TfToken::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 201 · function

```
bool TfToken::operator ==(TfToken const & o) const
```

AST · строки 201–204

```
203 Возвращает _rep.Get() == o._rep.Get()
```

<a id="sym-763307"></a>

## TfToken::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 207 · function

```
bool TfToken::operator !=(TfToken const & o) const
```

AST · строки 207–209

```
208 Возвращает !(*this == o)
```

<a id="sym-763308"></a>

## TfToken::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 213 · prototype

```
TF_API bool TfToken::operator ==(std::string const & o) const
```

Комментарий исходника

```
Equality operator for \c char strings.  Not as fast as direct
token to token equality testing
```

<a id="sym-763309"></a>

## TfToken::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 217 · prototype

```
TF_API bool TfToken::operator ==(const char *) const
```

Комментарий исходника

```
Equality operator for \c char strings.  Not as fast as direct
token to token equality testing
```

<a id="sym-763310"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 220 · function

```
bool operator ==(std::string const & o,TfToken const & t)
```

Результат определяет оператор == для левого операнда t и правого операнда o.

AST · строки 220–222

```
221 Возвращает t == o
```

<a id="sym-763311"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 225 · function

```
bool operator ==(const char * o,TfToken const & t)
```

Результат определяет оператор == для левого операнда t и правого операнда o.

AST · строки 225–227

```
226 Возвращает t == o
```

<a id="sym-763312"></a>

## TfToken::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 231 · function

```
bool TfToken::operator !=(std::string const & o) const
```

AST · строки 231–233

```
232 Возвращает !(*this == o)
```

<a id="sym-763313"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 236 · function

```
bool operator !=(std::string const & o,TfToken const & t)
```

AST · строки 236–238

```
237 Возвращает !(t == o)
```

<a id="sym-763314"></a>

## TfToken::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 242 · function

```
bool TfToken::operator !=(char const * o) const
```

AST · строки 242–244

```
243 Возвращает !(*this == o)
```

<a id="sym-763315"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 247 · function

```
bool operator !=(char const * o,TfToken const & t)
```

AST · строки 247–249

```
248 Возвращает !(t == o)
```

<a id="sym-763316"></a>

## TfToken::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 253 · function

```
bool TfToken::operator <(TfToken const & r) const
```

AST · строки 253–265

```
254 Объявляет — auto ll = _rep.GetLiteral(), rl = r._rep.GetLiteral();
255 Если (!ll || !rl)
257   Возвращает !ll && rl
259 Если (ll == rl)
260   Возвращает false
262 Объявляет — auto lrep = _rep.Get(), rrep = r._rep.Get();
263 Объявляет — uint64_t lcc = lrep->_compareCode, rcc = rrep->_compareCode;
264 Возвращает lcc < rcc || (lcc == rcc && lrep->_str < rrep->_str)
```

<a id="sym-763317"></a>

## TfToken::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 268 · function

```
bool TfToken::operator >(TfToken const & o) const
```

AST · строки 268–270

```
269 Возвращает o < *this
```

<a id="sym-763318"></a>

## TfToken::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 274 · function

```
bool TfToken::operator >=(TfToken const & o) const
```

AST · строки 274–276

```
275 Возвращает !(*this < o)
```

<a id="sym-763319"></a>

## TfToken::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 280 · function

```
bool TfToken::operator <=(TfToken const & o) const
```

AST · строки 280–282

```
281 Возвращает !(*this > o)
```

<a id="sym-763320"></a>

## TfToken::operator std::string const&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 285 · function

```
TfToken::operator std::string const&() const
```

Возвращает результат GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 285–285

```
285 Возвращает GetString()
```

<a id="sym-763321"></a>

## TfToken::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 288 · function

```
bool TfToken::IsEmpty() const
```

AST · строки 288–288

```
288 Возвращает _rep.GetLiteral() == 0
```

<a id="sym-763322"></a>

## TfToken::IsImmortal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 294 · function

```
bool TfToken::IsImmortal() const
```

AST · строки 294–306

```
295 Если (!_rep.BitsAs<bool>())
296   Возвращает true
300 Объявляет — bool immortal = !(_rep->_refCount.load(std::memory_order_relaxed) & 1);
301 Если (immortal)
303   Вызывает _rep.SetBits(false)
305 Возвращает immortal
```

<a id="sym-763323"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 314 · function

```
void TfHashAppend(HashState & h,TfToken const & token)
```

AST · строки 314–316

```
315 Вызывает h.Append(token._rep.Get())
```

<a id="sym-763324"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 320 · function

```
void swap(TfToken & lhs,TfToken & rhs)
```

Передаёт управление lhs.Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 320–322

```
321 Вызывает lhs.Swap(rhs)
```

<a id="sym-763325"></a>

## TfToken::_AddRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 324 · function

```
void TfToken::_AddRef() const
```

AST · строки 324–334

```
325 Если (!_rep.BitsAs<bool>())
327   Завершает вызов без значения
330 Если (!_rep->IncrementAndCheckCounted())
332   Вызывает _rep.SetBits(false)
```

<a id="sym-763326"></a>

## TfToken::_RemoveRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 336 · function

```
void TfToken::_RemoveRef() const
```

AST · строки 336–343

```
337 Если (!_rep.BitsAs<bool>())
339   Завершает вызов без значения
342 Вызывает _rep->Decrement()
```

<a id="sym-763327"></a>

## TfToken::_Rep::_Rep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 346 · prototype

```
TfToken::_Rep::_Rep()
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763328"></a>

## TfToken::_Rep::_Rep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 348 · function

```
TfToken::_Rep::_Rep(std::string && str,unsigned setNum,uint64_t compareCode)
```

AST · строки 348–354

```
351 Инициализирует — : _setNum(setNum) , _compareCode(compareCode) , _str(std::move(str)) , _cstr(_str.c_str())
354 Пустое тело функции.
```

<a id="sym-763329"></a>

## TfToken::_Rep::_Rep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 356 · function

```
TfToken::_Rep::_Rep(std::string const & str,unsigned setNum,uint64_t compareCode)
```

AST · строки 356–359

```
359 Инициализирует — : _Rep(std::string(str), setNum, compareCode)
359 Пустое тело функции.
```

<a id="sym-763330"></a>

## TfToken::_Rep::_Rep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 361 · function

```
TfToken::_Rep::_Rep(char const * str,unsigned setNum,uint64_t compareCode)
```

AST · строки 361–364

```
364 Инициализирует — : _Rep(std::string(str), setNum, compareCode)
364 Пустое тело функции.
```

<a id="sym-763331"></a>

## TfToken::_Rep::_Rep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 371 · function

```
TfToken::_Rep::_Rep(_Rep const & rhs)
```

AST · строки 371–376

```
372 Инициализирует — : _refCount(rhs._refCount.load(std::memory_order_relaxed)) , _setNum(rhs._setNum) , _compareCode(rhs._compareCode) , _str(rhs._str) , _cstr(rhs._str.c_str() == rhs._cstr ? _str.c_str() : rhs._cstr)
376 Пустое тело функции.
```

<a id="sym-763332"></a>

## TfToken::_Rep::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 378 · function

```
_Rep & TfToken::_Rep::operator =(_Rep const & rhs)
```

Границы Ctags · строки 378–385

```
379 Записывает в _refCount значение rhs._refCount.load(std::memory_order_relaxed)
380 Записывает в _setNum значение rhs._setNum
381 Записывает в _compareCode значение rhs._compareCode
382 Записывает в _str значение rhs._str
383 Записывает в _cstr значение (rhs._str.c_str() == rhs._cstr ? _str.c_str() : rhs._cstr)
384 Возвращает *this
```

<a id="sym-763333"></a>

## TfToken::_Rep::IncrementAndCheckCounted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 387 · function

```
bool TfToken::_Rep::IncrementAndCheckCounted() const
```

AST · строки 387–391

```
390 Возвращает _refCount.fetch_add(2, std::memory_order_relaxed) & 1
```

<a id="sym-763334"></a>

## TfToken::_Rep::Decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 393 · function

```
void TfToken::_Rep::Decrement() const
```

Передаёт управление _refCount.fetch_sub с аргументами 2, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 393–397

```
396 Вызывает _refCount.fetch_sub(2, std::memory_order_release)
```

<a id="sym-763335"></a>

## TfToken::_GetEmptyString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 409 · prototype

```
TF_API std::string const & TfToken::_GetEmptyString()
```

Реализация для этой записи пока не установлена.

<a id="sym-763336"></a>

## TfToken::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 415 · function

```
size_t TfToken::Hash() const
```

AST · строки 415–418

```
417 Возвращает TfHash()(*this)
```

<a id="sym-763337"></a>

## TfTokenFastArbitraryLessThan::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 423 · function

```
bool TfTokenFastArbitraryLessThan::operator ()(TfToken const & lhs,TfToken const & rhs) const
```

AST · строки 423–425

```
424 Возвращает lhs._rep.Get() < rhs._rep.Get()
```

<a id="sym-763338"></a>

## TfToTokenVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 430 · prototype

```
TF_API std::vector<TfToken> TfToTokenVector(const std::vector<std::string> & sv)
```

Реализация для этой записи пока не установлена.

<a id="sym-763339"></a>

## TfToStringVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 434 · prototype

```
TF_API std::vector<std::string> TfToStringVector(const std::vector<TfToken> & tv)
```

Реализация для этой записи пока не установлена.

<a id="sym-763340"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/token.h, строка 437 · function

```
size_t hash_value(const TfToken & x)
```

Возвращает результат x.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает x.Hash()
```

<a id="sym-763341"></a>

## TfType::FactoryBase::~FactoryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 58 · prototype

```
TF_API TfType::FactoryBase::~FactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-763342"></a>

## TfType::PyPolymorphicBase::~PyPolymorphicBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 75 · prototype

```
TF_API TfType::PyPolymorphicBase::~PyPolymorphicBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-763343"></a>

## TfType::TfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 97 · prototype

```
TF_API TfType::TfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-763344"></a>

## TfType::GetUnknownType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 108 · prototype

```
TF_API TfType const & TfType::GetUnknownType()
```

Реализация для этой записи пока не установлена.

<a id="sym-763345"></a>

## TfType::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 115 · function

```
bool TfType::operator ==(const TfType & t) const
```

Результат определяет оператор == для левого операнда _info и правого операнда t._info.

AST · строки 115–115

```
115 Возвращает _info == t._info
```

<a id="sym-763346"></a>

## TfType::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 116 · function

```
bool TfType::operator !=(const TfType & t) const
```

Результат определяет оператор != для левого операнда _info и правого операнда t._info.

AST · строки 116–116

```
116 Возвращает _info != t._info
```

<a id="sym-763347"></a>

## TfType::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 119 · function

```
bool TfType::operator <(const TfType & t) const
```

Результат определяет оператор < для левого операнда _info и правого операнда t._info.

AST · строки 119–119

```
119 Возвращает _info < t._info
```

<a id="sym-763348"></a>

## TfType::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 120 · function

```
bool TfType::operator >(const TfType & t) const
```

Результат определяет оператор > для левого операнда _info и правого операнда t._info.

AST · строки 120–120

```
120 Возвращает _info > t._info
```

<a id="sym-763349"></a>

## TfType::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 121 · function

```
bool TfType::operator <=(const TfType & t) const
```

Результат определяет оператор <= для левого операнда _info и правого операнда t._info.

AST · строки 121–121

```
121 Возвращает _info <= t._info
```

<a id="sym-763350"></a>

## TfType::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 122 · function

```
bool TfType::operator >=(const TfType & t) const
```

Результат определяет оператор >= для левого операнда _info и правого операнда t._info.

AST · строки 122–122

```
122 Возвращает _info >= t._info
```

<a id="sym-763351"></a>

## TfType::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 136 · function

```
TfType const & TfType::Find()
```

Границы Ctags · строки 136–138

```
137 Возвращает Find(typeid(T))
```

<a id="sym-763352"></a>

## TfType::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 156 · function

```
TfType const & TfType::Find(const T & obj)
```

Границы Ctags · строки 156–164

```
161 Если (auto const *rawPtr = TfTypeFunctions<T>::GetRawPtr(obj))
162   Возвращает _FindImpl(rawPtr)
163 Возвращает GetUnknownType()
```

<a id="sym-763353"></a>

## TfType::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 169 · function

```
TfType const & TfType::Find(const std::type_info & t)
```

Возвращает результат _FindByTypeid с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169–171

```
170 Возвращает _FindByTypeid(t)
```

<a id="sym-763354"></a>

## TfType::FindByTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 176 · function

```
TfType const & TfType::FindByTypeid(const std::type_info & t)
```

Возвращает результат _FindByTypeid с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–178

```
177 Возвращает _FindByTypeid(t)
```

<a id="sym-763355"></a>

## TfType::FindByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 199 · prototype

```
TF_API TfType const & TfType::FindByName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-763356"></a>

## TfType::FindDerivedByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 207 · prototype

```
TF_API TfType const & TfType::FindDerivedByName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763357"></a>

## TfType::FindDerivedByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 218 · function

```
TfType const & TfType::FindDerivedByName(const std::string & name)
```

Границы Ctags · строки 218–221

```
220 Возвращает TfType::Find<BASE>().FindDerivedByName(name)
```

<a id="sym-763358"></a>

## TfType::FindByPythonClass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 228 · prototype

```
TF_API TfType const & TfType::FindByPythonClass(const TfPyObjWrapper & classObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-763359"></a>

## TfType::GetRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 244 · prototype

```
TF_API TfType const & TfType::GetRoot()
```

Реализация для этой записи пока не установлена.

<a id="sym-763360"></a>

## TfType::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 251 · prototype

```
TF_API const std::string & TfType::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763361"></a>

## TfType::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 264 · prototype

```
TF_API const std::type_info & TfType::GetTypeid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763362"></a>

## TfType::GetCanonicalTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 274 · prototype

```
TF_API std::string TfType::GetCanonicalTypeName(const std::type_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-763363"></a>

## TfType::GetAliases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 281 · prototype

```
TF_API std::vector<std::string> TfType::GetAliases(TfType derivedType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763364"></a>

## TfType::GetPythonClass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 293 · prototype

```
TF_API TfPyObjWrapper TfType::GetPythonClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763365"></a>

## TfType::GetBaseTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 299 · prototype

```
TF_API std::vector<TfType> TfType::GetBaseTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763366"></a>

## TfType::GetNBaseTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 312 · prototype

```
TF_API size_t TfType::GetNBaseTypes(TfType * out,size_t maxBases) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763367"></a>

## TfType::GetDirectlyDerivedTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 317 · prototype

```
TF_API std::vector<TfType> TfType::GetDirectlyDerivedTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763368"></a>

## TfType::GetCanonicalType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 321 · prototype

```
TF_API TfType const & TfType::GetCanonicalType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763369"></a>

## TfType::GetAllDerivedTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 327 · prototype

```
TF_API void TfType::GetAllDerivedTypes(std::set<TfType> * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763370"></a>

## TfType::GetAllAncestorTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 351 · prototype

```
TF_API void TfType::GetAllAncestorTypes(std::vector<TfType> * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763371"></a>

## TfType::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 357 · prototype

```
TF_API bool TfType::IsA(TfType queryType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763372"></a>

## TfType::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 366 · function

```
bool TfType::IsA() const
```

AST · строки 366–366

```
366 Возвращает IsA(Find<T>())
```

<a id="sym-763373"></a>

## TfType::IsUnknown

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 374 · function

```
bool TfType::IsUnknown() const
```

AST · строки 374–374

```
374 Возвращает *this == TfType()
```

<a id="sym-763374"></a>

## TfType::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 380 · function

```
TfType::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 380–382

```
381 Возвращает IsUnknown() ? NULL : &TfType::_info
```

<a id="sym-763375"></a>

## TfType::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 386 · function

```
bool TfType::operator !() const
```

AST · строки 386–386

```
386 Возвращает !bool(*this)
```

<a id="sym-763376"></a>

## TfType::IsRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 390 · function

```
bool TfType::IsRoot() const
```

AST · строки 390–390

```
390 Возвращает *this == GetRoot()
```

<a id="sym-763377"></a>

## TfType::IsEnumType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 395 · prototype

```
TF_API bool TfType::IsEnumType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763378"></a>

## TfType::IsPlainOldDataType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 400 · prototype

```
TF_API bool TfType::IsPlainOldDataType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763379"></a>

## TfType::GetSizeof

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 410 · prototype

```
TF_API size_t TfType::GetSizeof() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763380"></a>

## TfType::Declare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 425 · prototype

```
TF_API TfType const & TfType::Declare(const std::string & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-763381"></a>

## TfType::Declare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 443 · prototype

```
TF_API TfType const & TfType::Declare(const std::string & typeName,const std::vector<TfType> & bases,DefinitionCallback definitionCallback=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-763382"></a>

## TfType::Declare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 453 · prototype

```
TfType const & TfType::Declare()
```

Комментарий исходника

```
Declares a TfType with the given C++ type T and C++ base types Bases.
Each of the base types will be declared (but not defined) as TfTypes if
they have not already been.  See the other Declare() methods for more
details.
```

<a id="sym-763383"></a>

## TfType::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 466 · prototype

```
TfType const & TfType::Define()
```

Комментарий исходника

```
Define a TfType with the given C++ type T and C++ base types
B.  Each of the base types will be declared (but not defined)
as TfTypes if they have not already been.

The typeName of the created TfType will be the canonical
demangled RTTI type name, as defined by GetCanonicalTypeName().

It is an error to attempt to define a type that has already
been defined.
```

<a id="sym-763384"></a>

## TfType::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 476 · prototype

```
TfType const & TfType::Define()
```

Комментарий исходника

```
Define a TfType with the given C++ type T and no bases.
See the other Define() template for more details.

\note C++ does not allow default template arguments for function
templates, so we provide this separate definition for the case of
no bases.
```

<a id="sym-763385"></a>

## TfType::DefinePythonClass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 482 · prototype

```
TF_API void TfType::DefinePythonClass(const TfPyObjWrapper & classObj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763386"></a>

## TfType::AddAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 491 · function

```
void TfType::AddAlias(const std::string & name)
```

AST · строки 491–495

```
492 Объявляет — TfType b = Declare(GetCanonicalTypeName(typeid(Base)));
493 Объявляет — TfType d = Declare(GetCanonicalTypeName(typeid(Derived)));
494 Вызывает d.AddAlias(b, name)
```

<a id="sym-763387"></a>

## TfType::AddAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 506 · prototype

```
TF_API void TfType::AddAlias(TfType base,const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763388"></a>

## TfType::Alias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 510 · function

```
const TfType & TfType::Alias(TfType base,const std::string & name) const
```

Границы Ctags · строки 510–513

```
511 Вызывает AddAlias(base, name)
512 Возвращает *this
```

<a id="sym-763389"></a>

## TfType::CastToAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 539 · prototype

```
TF_API void * TfType::CastToAncestor(TfType ancestor,void * addr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763390"></a>

## TfType::CastToAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 541 · function

```
const void * TfType::CastToAncestor(TfType ancestor,const void * addr) const
```

AST · строки 541–544

```
543 Возвращает CastToAncestor(ancestor, const_cast<void*>(addr))
```

<a id="sym-763391"></a>

## TfType::CastFromAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 561 · prototype

```
TF_API void * TfType::CastFromAncestor(TfType ancestor,void * addr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763392"></a>

## TfType::CastFromAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 563 · function

```
const void * TfType::CastFromAncestor(TfType ancestor,const void * addr) const
```

AST · строки 563–566

```
565 Возвращает CastFromAncestor(ancestor, const_cast<void*>(addr))
```

<a id="sym-763393"></a>

## TfType::SetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 577 · prototype

```
TF_API void TfType::SetFactory(std::unique_ptr<FactoryBase> && factory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763394"></a>

## TfType::SetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 583 · function

```
void TfType::SetFactory(std::unique_ptr<T> && factory) const
```

AST · строки 583–585

```
584 Вызывает SetFactory(std::unique_ptr<FactoryBase>(std::move(factory)))
```

<a id="sym-763395"></a>

## TfType::SetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 590 · function

```
void TfType::SetFactory() const
```

AST · строки 590–590

```
590 Вызывает SetFactory(std::unique_ptr<FactoryBase>(new T))
```

<a id="sym-763396"></a>

## TfType::Factory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 595 · function

```
const TfType & TfType::Factory(std::unique_ptr<FactoryBase> && factory) const
```

Границы Ctags · строки 595–598

```
596 Вызывает SetFactory(std::move(factory))
597 Возвращает *this
```

<a id="sym-763397"></a>

## TfType::Factory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 604 · function

```
const TfType & TfType::Factory(std::unique_ptr<T> && factory) const
```

Границы Ctags · строки 604–608

```
606 Вызывает SetFactory(std::unique_ptr<FactoryBase>(std::move(factory)))
607 Возвращает *this
```

<a id="sym-763398"></a>

## TfType::Factory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 613 · function

```
const TfType & TfType::Factory() const
```

Границы Ctags · строки 613–616

```
614 Вызывает SetFactory(std::unique_ptr<FactoryBase>(new T))
615 Возвращает *this
```

<a id="sym-763399"></a>

## TfType::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 623 · function

```
T * TfType::GetFactory() const
```

AST · строки 623–623

```
623 Возвращает dynamic_cast<T*>(_GetFactory())
```

<a id="sym-763400"></a>

## TfType::_GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 629 · prototype

```
TF_API FactoryBase * TfType::_GetFactory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763401"></a>

## TfType::_FindImplPyPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 633 · prototype

```
TF_API TfType const & TfType::_FindImplPyPolymorphic(PyPolymorphicBase const * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-763402"></a>

## TfType::_FindImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 637 · function

```
TfType const & TfType::_FindImpl(PyPolymorphicBase const * rawPtr)
```

Возвращает результат _FindImplPyPolymorphic с аргументами rawPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–639

```
638 Возвращает _FindImplPyPolymorphic(rawPtr)
```

<a id="sym-763403"></a>

## TfType::_FindImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 644 · function

```
TfType const & TfType::_FindImpl(T const * rawPtr)
```

AST · строки 644–656

```
645 Если (std::is_polymorphic<T>::value)
646   Если (auto ptr = dynamic_cast<PyPolymorphicBase const *>(rawPtr))
647     Возвращает _FindImplPyPolymorphic(ptr)
649   Иначе
650     Возвращает Find(typeid(*rawPtr))
653 Иначе
654   Возвращает Find(typeid(T))
```

<a id="sym-763404"></a>

## TfType::_FindImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 660 · function

```
TfType const & TfType::_FindImpl(T const * rawPtr)
```

AST · строки 660–662

```
661 Возвращает Find(typeid(*rawPtr))
```

<a id="sym-763405"></a>

## TfType::_IsAImplNoLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 667 · prototype

```
bool TfType::_IsAImplNoLock(TfType queryType) const
```

Комментарий исходника

```
Callers must hold at least a read lock on the type registry's mutex.
```

<a id="sym-763406"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 679 · function

```
void TfHashAppend(HashState & h,TfType const & type)
```

Передаёт управление h.Append с аргументами type._info. Сам вызов записан как отдельная инструкция.

AST · строки 679–681

```
680 Вызывает h.Append(type._info)
```

<a id="sym-763407"></a>

## TfType::TfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 684 · function

```
TfType::TfType(_TypeInfo * info)
```

AST · строки 684–684

```
684 Инициализирует — : _info(info)
684 Пустое тело функции.
```

<a id="sym-763408"></a>

## TfType::_AddBasesNoLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 688 · prototype

```
void TfType::_AddBasesNoLock(const std::vector<TfType> & bases,std::vector<std::string> * errorToEmit) const
```

Комментарий исходника

```
Add base type(s), and link as a derived type of the bases.  Callers
must hold a registry write lock.
```

<a id="sym-763409"></a>

## TfType::_AddCppCastFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 694 · prototype

```
TF_API void TfType::_AddCppCastFunc(const std::type_info & baseTypeInfo,_CastFunction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763410"></a>

## TfType::_DefineCppType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 699 · prototype

```
TF_API void TfType::_DefineCppType(const std::type_info &,size_t sizeofType,bool isPodType,bool isEnumType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763411"></a>

## TfType::_DeclareImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 705 · prototype

```
TF_API TfType const & TfType::_DeclareImpl(const std::type_info & thisTypeInfo,const std::type_info ** baseTypeInfos,size_t numBaseTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-763412"></a>

## TfType::_DefineImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 711 · prototype

```
TF_API TfType const & TfType::_DefineImpl(const std::type_info & thisTypeInfo,const std::type_info ** baseTypeInfos,_CastFunction * castFunctions,size_t numBaseTypes,size_t sizeofThisType,bool isPod,bool isEnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-763413"></a>

## TfType::_ExecuteDefinitionCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 719 · prototype

```
void TfType::_ExecuteDefinitionCallback() const
```

Комментарий исходника

```
Execute the definition callback if one exists.
```

<a id="sym-763414"></a>

## TfType::_FindByTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 724 · prototype

```
TF_API TfType const & TfType::_FindByTypeid(const std::type_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-763415"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type.h, строка 733 · prototype

```
TF_API std::ostream & operator <<(std::ostream & out,const TfType & t)
```

Комментарий исходника

```
Output a TfType, using the machine-independent type name.
\ingroup group_tf_DebuggingOutput
```

<a id="sym-763416"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 44 · function

```
const T * TfTypeFunctions::GetRawPtr(const T & t)
```

Применяет унарный оператор & к t и возвращает результат.

AST · строки 44–46

```
45 Возвращает &t
```

<a id="sym-763417"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 48 · function

```
T & TfTypeFunctions::ConstructFromRawPtr(T * ptr)
```

Границы Ctags · строки 48–48

```
48 Возвращает *ptr
```

<a id="sym-763418"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 50 · function

```
bool TfTypeFunctions::IsNull(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–52

```
51 Возвращает false
```

<a id="sym-763419"></a>

## TfTypeFunctions::Class_Object_MUST_Not_Be_Const

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 54 · function

```
void TfTypeFunctions::Class_Object_MUST_Not_Be_Const()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-763420"></a>

## TfTypeFunctions::Object_CANNOT_Be_a_Pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 55 · function

```
void TfTypeFunctions::Object_CANNOT_Be_a_Pointer()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-763421"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 60 · function

```
T * TfTypeFunctions::GetRawPtr(T * t)
```

AST · строки 60–62

```
61 Возвращает t
```

<a id="sym-763422"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 64 · function

```
T * TfTypeFunctions::ConstructFromRawPtr(T * ptr)
```

AST · строки 64–64

```
64 Возвращает ptr
```

<a id="sym-763423"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 66 · function

```
bool TfTypeFunctions::IsNull(T * ptr)
```

Возвращает результат применения оператора ! к ptr.

AST · строки 66–68

```
67 Возвращает !ptr
```

<a id="sym-763424"></a>

## TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 70 · function

```
void TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-763425"></a>

## TfTypeFunctions::Class_Object_MUST_Not_Be_Const

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 71 · function

```
void TfTypeFunctions::Class_Object_MUST_Not_Be_Const()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-763426"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 76 · function

```
const T * TfTypeFunctions::GetRawPtr(const T * t)
```

AST · строки 76–78

```
77 Возвращает t
```

<a id="sym-763427"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 80 · function

```
bool TfTypeFunctions::IsNull(const T * ptr)
```

Возвращает результат применения оператора ! к ptr.

AST · строки 80–82

```
81 Возвращает !ptr
```

<a id="sym-763428"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 84 · function

```
const T * TfTypeFunctions::ConstructFromRawPtr(T * ptr)
```

AST · строки 84–84

```
84 Возвращает ptr
```

<a id="sym-763429"></a>

## TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeFunctions.h, строка 85 · function

```
void TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-763430"></a>

## TfTypeInfoMap::TfTypeInfoMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 46 · prototype

```
TfTypeInfoMap::TfTypeInfoMap(const TfTypeInfoMap &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763431"></a>

## TfTypeInfoMap::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 47 · prototype

```
TfTypeInfoMap & TfTypeInfoMap::operator =(const TfTypeInfoMap &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763432"></a>

## TfTypeInfoMap::TfTypeInfoMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 52 · function

```
TfTypeInfoMap::TfTypeInfoMap()
```

AST · строки 52–52

```
52 Инициализирует — : _nameMap(0), _stringCache(0)
52 Пустое тело функции.
```

<a id="sym-763433"></a>

## TfTypeInfoMap::Exists

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 55 · function

```
bool TfTypeInfoMap::Exists(const std::type_info & key) const
```

AST · строки 55–57

```
56 Возвращает Find(key) != NULL
```

<a id="sym-763434"></a>

## TfTypeInfoMap::Exists

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 62 · function

```
bool TfTypeInfoMap::Exists(const std::string & key) const
```

AST · строки 62–64

```
63 Возвращает Find(key) != NULL
```

<a id="sym-763435"></a>

## TfTypeInfoMap::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 68 · function

```
VALUE * TfTypeInfoMap::Find(const std::type_info & key) const
```

AST · строки 68–76

```
69 Объявляет — typename _TypeInfoCache::const_iterator i = _typeInfoCache.find(&key);
70 Если (i != _typeInfoCache.end())
71   Возвращает &i->second->value
72 Иначе
72   Если (VALUE* v = Find(key.name()))
73     Возвращает v
75 Возвращает NULL
```

<a id="sym-763436"></a>

## TfTypeInfoMap::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 84 · function

```
VALUE * TfTypeInfoMap::Find(const std::type_info & key,Upgrader & upgrader)
```

AST · строки 84–94

```
85 Объявляет — typename _TypeInfoCache::const_iterator i = _typeInfoCache.find(&key);
86 Если (i != _typeInfoCache.end())
87   Возвращает &i->second->value
88 Иначе
88   Если (VALUE* v = Find(key.name()))
89     Вызывает upgrader()
90     Вызывает _CreateAlias(key, key.name())
91     Возвращает v
93 Возвращает NULL
```

<a id="sym-763437"></a>

## TfTypeInfoMap::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 100 · function

```
VALUE * TfTypeInfoMap::Find(const std::string & key) const
```

AST · строки 100–103

```
101 Объявляет — typename _StringCache::const_iterator i = _stringCache.find(key);
102 Возвращает (i == _stringCache.end()) ? NULL : &i->second->value
```

<a id="sym-763438"></a>

## TfTypeInfoMap::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 111 · function

```
void TfTypeInfoMap::Set(const std::type_info & key,const VALUE & value)
```

AST · строки 111–118

```
112 Если (VALUE* v = Find(key))
113   Записывает в *v значение value
114 Иначе
115   Вызывает Set(key.name(), value)
116   Вызывает _CreateAlias(key, key.name())
```

<a id="sym-763439"></a>

## TfTypeInfoMap::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 125 · function

```
void TfTypeInfoMap::Set(const std::string & key,const VALUE & value)
```

AST · строки 125–138

```
126 Объявляет — typename _StringCache::iterator i = _stringCache.find(key);
128 Если (i != _stringCache.end())
129   Записывает в i->second->value значение value
130 Иначе
131   Объявляет — _Entry* e = &_nameMap[key];
132   Записывает в e->primaryKey значение key
133   Записывает в e->value значение value
135   Записывает в _stringCache[key] значение e
136   Вызывает e->stringAliases.push_back(key)
```

<a id="sym-763440"></a>

## TfTypeInfoMap::CreateAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 147 · function

```
bool TfTypeInfoMap::CreateAlias(const std::string & alias,const std::string & key)
```

AST · строки 147–153

```
148 Объявляет — typename _StringCache::iterator i = _stringCache.find(key);
149 Если (i != _stringCache.end())
150   Возвращает (_CreateAlias(alias, i->second), true)
151 Иначе
152   Возвращает false
```

<a id="sym-763441"></a>

## TfTypeInfoMap::CreateAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 156 · function

```
bool TfTypeInfoMap::CreateAlias(const std::string & alias,const std::type_info & key)
```

AST · строки 156–162

```
157 Объявляет — typename _TypeInfoCache::iterator i = _typeInfoCache.find(&key);
158 Если (i != _typeInfoCache.end())
159   Возвращает (_CreateAlias(alias, i->second), true)
160 Иначе
161   Возвращает false
```

<a id="sym-763442"></a>

## TfTypeInfoMap::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 165 · function

```
void TfTypeInfoMap::Remove(const std::type_info & key)
```

AST · строки 165–167

```
166 Вызывает Remove(key.name())
```

<a id="sym-763443"></a>

## TfTypeInfoMap::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 170 · function

```
void TfTypeInfoMap::Remove(const std::string & key)
```

AST · строки 170–192

```
171 Объявляет — typename _StringCache::iterator i = _stringCache.find(key);
172 Если (i == _stringCache.end())
173   Завершает вызов без значения
175 Объявляет — _Entry* e = i->second;
177 Цикл — for (TfIterator<_TypeInfoList> j = e->typeInfoAliases; j; ++j)
178   Вызывает _typeInfoCache.erase(*j)
181 Цикл — for (TfIterator<std::list<std::string> > j = e->stringAliases; j; ++j)
182   Вызывает _stringCache.erase(*j)
190 Объявляет — const std::string primaryKey = std::move(e->primaryKey);
191 Вызывает _nameMap.erase(primaryKey)
```

<a id="sym-763444"></a>

## TfTypeInfoMap::_CreateAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 204 · function

```
void TfTypeInfoMap::_CreateAlias(const std::type_info & alias,const std::string & key)
```

AST · строки 204–208

```
205 Объявляет — typename _StringCache::iterator i = _stringCache.find(key);
206 Если (i != _stringCache.end())
207   Вызывает _CreateAlias(alias, i->second)
```

<a id="sym-763445"></a>

## TfTypeInfoMap::_CreateAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 210 · function

```
void TfTypeInfoMap::_CreateAlias(const std::type_info & alias,_Entry * e)
```

AST · строки 210–215

```
211 Если (_typeInfoCache.find(&alias) == _typeInfoCache.end())
212   Записывает в _typeInfoCache[&alias] значение e
213   Вызывает e->typeInfoAliases.push_back(&alias)
```

<a id="sym-763446"></a>

## TfTypeInfoMap::_CreateAlias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeInfoMap.h, строка 217 · function

```
void TfTypeInfoMap::_CreateAlias(const std::string & alias,_Entry * e)
```

AST · строки 217–222

```
218 Если (_stringCache.find(alias) == _stringCache.end())
219   Записывает в _stringCache[alias] значение e
220   Вызывает e->stringAliases.push_back(alias)
```

<a id="sym-763447"></a>

## TfTypeWasDeclaredNotice::TfTypeWasDeclaredNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeNotice.h, строка 23 · prototype

```
TfTypeWasDeclaredNotice::TfTypeWasDeclaredNotice(TfType t)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается TfTypeWasDeclaredNotice( TfType t ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-763448"></a>

## TfTypeWasDeclaredNotice::~TfTypeWasDeclaredNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeNotice.h, строка 24 · prototype

```
TfTypeWasDeclaredNotice::~TfTypeWasDeclaredNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-763449"></a>

## TfTypeWasDeclaredNotice::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/typeNotice.h, строка 27 · function

```
TfType TfTypeWasDeclaredNotice::GetType() const
```

AST · строки 27–27

```
27 Возвращает _type
```

<a id="sym-763450"></a>

## Tf_CastToParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type_Impl.h, строка 14 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE void * Tf_CastToParent(void * addr,bool derivedToBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-763451"></a>

## TfType::Declare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type_Impl.h, строка 53 · function

```
TfType const & TfType::Declare()
```

AST · строки 53–57

```
55 Объявляет — Tf_BaseTypeInfos<BaseTypes> btis;
56 Возвращает _DeclareImpl(typeid(T), btis.baseTypeInfos, btis.NumBases)
```

<a id="sym-763452"></a>

## TfType::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type_Impl.h, строка 61 · function

```
TfType const & TfType::Define()
```

AST · строки 61–68

```
63 Объявляет — Tf_BaseTypeInfos<BaseTypes> btis;
64 Объявляет — Tf_TypeCastFunctions<T, BaseTypes> tcfs;
65 Возвращает _DefineImpl( typeid(T), btis.baseTypeInfos, tcfs.castFunctions, btis.NumBases, TfSizeofType<T>::value, std::is_pod_v<T>, std::is_enum_v<T>)
```

<a id="sym-763453"></a>

## TfType::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type_Impl.h, строка 72 · function

```
TfType const & TfType::Define()
```

AST · строки 72–75

```
74 Возвращает Define<T, Bases<>>()
```

<a id="sym-763454"></a>

## Tf_CastToParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/type_Impl.h, строка 81 · function

```
void * Tf_CastToParent(void * addr,bool derivedToBase)
```

AST · строки 81–94

```
83 Если (derivedToBase)
85   Объявляет — DERIVED* derived = reinterpret_cast<DERIVED*>(addr);
86   Объявляет — BASE* base = derived;
87   Возвращает base
88 Иначе
90   Объявляет — BASE* base = reinterpret_cast<BASE*>(addr);
91   Объявляет — DERIVED* derived = static_cast<DERIVED*>(base);
92   Возвращает derived
```

<a id="sym-763455"></a>

## TfUtf8CodePoint::TfUtf8CodePoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 52 · prototype

```
TfUtf8CodePoint::TfUtf8CodePoint()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763456"></a>

## TfUtf8CodePoint::TfUtf8CodePoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 56 · function

```
TfUtf8CodePoint::TfUtf8CodePoint(uint32_t value)
```

AST · строки 56–60

```
56 Инициализирует — : _value(((value <= MaximumValue) && ((value < SurrogateRange.first) || (value > SurrogateRange.second))) ? value : ReplacementValue)
60 Пустое тело функции.
```

<a id="sym-763457"></a>

## TfUtf8CodePoint::AsUInt32

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 62 · function

```
uint32_t TfUtf8CodePoint::AsUInt32() const
```

AST · строки 62–62

```
62 Возвращает _value
```

<a id="sym-763458"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 64 · function

```
bool operator ==(const TfUtf8CodePoint left,const TfUtf8CodePoint right)
```

Результат определяет оператор == для левого операнда left._value и правого операнда right._value.

AST · строки 64–67

```
66 Возвращает left._value == right._value
```

<a id="sym-763459"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 68 · function

```
bool operator !=(const TfUtf8CodePoint left,const TfUtf8CodePoint right)
```

Результат определяет оператор != для левого операнда left._value и правого операнда right._value.

AST · строки 68–71

```
70 Возвращает left._value != right._value
```

<a id="sym-763460"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 77 · prototype

```
TF_API std::ostream & operator <<(std::ostream &,const TfUtf8CodePoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-763461"></a>

## TfUtf8CodePointFromAscii

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 85 · function

```
TfUtf8CodePoint TfUtf8CodePointFromAscii(const char value)
```

AST · строки 85–90

```
87 Возвращает static_cast<unsigned char>(value) < 128 ? TfUtf8CodePoint(static_cast<unsigned char>(value)) : TfUtf8InvalidCodePoint
```

<a id="sym-763462"></a>

## TfUtf8CodePointIterator::TfUtf8CodePointIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 118 · function

```
TfUtf8CodePointIterator::TfUtf8CodePointIterator(const std::string_view::const_iterator & it,const std::string_view::const_iterator & end)
```

AST · строки 118–122

```
120 Инициализирует — : _it(it), _end(end)
121 Вызывает TF_DEV_AXIOM(_it <= _end)
```

<a id="sym-763463"></a>

## TfUtf8CodePointIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 130 · function

```
value_type TfUtf8CodePointIterator::operator *() const
```

AST · строки 130–133

```
132 Возвращает TfUtf8CodePoint{_GetCodePoint()}
```

<a id="sym-763464"></a>

## TfUtf8CodePointIterator::GetBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 136 · function

```
std::string_view::const_iterator TfUtf8CodePointIterator::GetBase() const
```

AST · строки 136–139

```
138 Возвращает this->_it
```

<a id="sym-763465"></a>

## TfUtf8CodePointIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 145 · function

```
bool TfUtf8CodePointIterator::operator ==(const TfUtf8CodePointIterator & rhs) const
```

AST · строки 145–148

```
147 Возвращает (this->_it == rhs._it)
```

<a id="sym-763466"></a>

## TfUtf8CodePointIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 154 · function

```
bool TfUtf8CodePointIterator::operator !=(const TfUtf8CodePointIterator & rhs) const
```

AST · строки 154–157

```
156 Возвращает (this->_it != rhs._it)
```

<a id="sym-763467"></a>

## TfUtf8CodePointIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 164 · function

```
TfUtf8CodePointIterator & TfUtf8CodePointIterator::operator ++()
```

Границы Ctags · строки 164–189

```
169 Вызывает TF_DEV_AXIOM(!_IsPastTheEnd())
170 Объявляет — _EncodingLength increment = _GetEncodingLength();
176 Операция — ++_it
179 Объявляет — auto isContinuation = [](const char c) { const auto uc = static_cast<unsigned char>(c); return (uc >= static_cast<unsigned char>('\x80')) && (uc < static_cast<unsigned char>('\xc0')); };
184 Цикл с условием — while ((increment > 1) && !_IsPastTheEnd() && isContinuation(*_it))
185   Операция — ++_it
186   Операция — --increment
188 Возвращает *this
```

<a id="sym-763468"></a>

## TfUtf8CodePointIterator::operator ++::__anon30eb167f0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 179 · function

```
TfUtf8CodePointIterator::operator ++::__anon30eb167f0102(const char c)
```

Лямбда AST · строки 179–183

```
179 Захват лямбды — []
180 Объявляет — const auto uc = static_cast<unsigned char>(c);
181 Возвращает (uc >= static_cast<unsigned char>('\x80')) && (uc < static_cast<unsigned char>('\xc0'))
```

<a id="sym-763469"></a>

## TfUtf8CodePointIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 196 · function

```
TfUtf8CodePointIterator TfUtf8CodePointIterator::operator ++(int)
```

AST · строки 196–201

```
198 Объявляет — auto temp = *this;
199 Операция — ++(*this)
200 Возвращает temp
```

<a id="sym-763470"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 205 · function

```
bool operator ==(const TfUtf8CodePointIterator & lhs,PastTheEndSentinel)
```

Возвращает результат lhs._IsPastTheEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–209

```
208 Возвращает lhs._IsPastTheEnd()
```

<a id="sym-763471"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 211 · function

```
bool operator ==(PastTheEndSentinel lhs,const TfUtf8CodePointIterator & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 211–215

```
214 Возвращает rhs == lhs
```

<a id="sym-763472"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 217 · function

```
bool operator !=(const TfUtf8CodePointIterator & lhs,PastTheEndSentinel rhs)
```

AST · строки 217–221

```
220 Возвращает !(lhs == rhs)
```

<a id="sym-763473"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 222 · function

```
bool operator !=(PastTheEndSentinel lhs,const TfUtf8CodePointIterator & rhs)
```

AST · строки 222–226

```
225 Возвращает !(lhs == rhs)
```

<a id="sym-763474"></a>

## TfUtf8CodePointIterator::_GetEncodingLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 235 · function

```
_EncodingLength TfUtf8CodePointIterator::_GetEncodingLength() const
```

AST · строки 235–269

```
238 Если (_IsPastTheEnd())
240   Возвращает 0
247 Объявляет — unsigned char x = static_cast<unsigned char>(*_it);
248 Если (x < 0x80)
250   Возвращает 1
252 Иначе
252   Если ((x >= 0xc0) && (x < 0xe0))
254     Возвращает 2
256   Иначе
256     Если ((x >= 0xe0) && (x < 0xf0))
258       Возвращает 3
260     Иначе
260       Если ((x >= 0xf0) && (x < 0xf8))
262         Возвращает 4
264       Иначе
267         Возвращает 0
```

<a id="sym-763475"></a>

## TfUtf8CodePointIterator::_GetCodePoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 276 · prototype

```
TF_API uint32_t TfUtf8CodePointIterator::_GetCodePoint() const
```

Комментарий исходника

```
Retrieves the Unicode code point of the next character in the UTF-8
encoded sequence (defined by \a begin) and returns the value in
\a codePoint. This method will return \a true if the encoded
sequence is valid. If the encoding is invalid, this method will
return \a false and \a codePoint will be set to 0.
```

<a id="sym-763476"></a>

## TfUtf8CodePointIterator::_IsPastTheEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 280 · function

```
bool TfUtf8CodePointIterator::_IsPastTheEnd() const
```

Результат определяет оператор >= для левого операнда _it и правого операнда _end.

AST · строки 280–283

```
282 Возвращает _it >= _end
```

<a id="sym-763477"></a>

## TfUtf8CodePointView::TfUtf8CodePointView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 325 · prototype

```
TfUtf8CodePointView::TfUtf8CodePointView()
```

Явное объявление · строки 325–325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763478"></a>

## TfUtf8CodePointView::TfUtf8CodePointView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 326 · function

```
TfUtf8CodePointView::TfUtf8CodePointView(const std::string_view & view)
```

AST · строки 326–326

```
326 Инициализирует — : _view(view)
326 Пустое тело функции.
```

<a id="sym-763479"></a>

## TfUtf8CodePointView::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 328 · function

```
const_iterator TfUtf8CodePointView::begin() const
```

AST · строки 328–331

```
330 Возвращает const_iterator{std::cbegin(_view), std::cend(_view)}
```

<a id="sym-763480"></a>

## TfUtf8CodePointView::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 335 · function

```
TfUtf8CodePointIterator::PastTheEndSentinel TfUtf8CodePointView::end() const
```

AST · строки 335–338

```
337 Возвращает TfUtf8CodePointIterator::PastTheEndSentinel{}
```

<a id="sym-763481"></a>

## TfUtf8CodePointView::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 340 · function

```
const_iterator TfUtf8CodePointView::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает begin()
```

<a id="sym-763482"></a>

## TfUtf8CodePointView::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 347 · function

```
TfUtf8CodePointIterator::PastTheEndSentinel TfUtf8CodePointView::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает end()
```

<a id="sym-763483"></a>

## TfUtf8CodePointView::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 353 · function

```
bool TfUtf8CodePointView::empty() const
```

Возвращает результат _view.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает _view.empty()
```

<a id="sym-763484"></a>

## TfUtf8CodePointView::EndAsIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 368 · function

```
const_iterator TfUtf8CodePointView::EndAsIterator() const
```

AST · строки 368–371

```
370 Возвращает const_iterator(std::cend(_view), std::cend(_view))
```

<a id="sym-763485"></a>

## TfIsUtf8CodePointXidStart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 387 · prototype

```
TF_API bool TfIsUtf8CodePointXidStart(uint32_t codePoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-763486"></a>

## TfIsUtf8CodePointXidStart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 393 · function

```
bool TfIsUtf8CodePointXidStart(const TfUtf8CodePoint codePoint)
```

AST · строки 393–396

```
395 Возвращает TfIsUtf8CodePointXidStart(codePoint.AsUInt32())
```

<a id="sym-763487"></a>

## TfIsUtf8CodePointXidContinue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 408 · prototype

```
TF_API bool TfIsUtf8CodePointXidContinue(uint32_t codePoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-763488"></a>

## TfIsUtf8CodePointXidContinue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/unicodeUtils.h, строка 414 · function

```
bool TfIsUtf8CodePointXidContinue(const TfUtf8CodePoint codePoint)
```

AST · строки 414–417

```
416 Возвращает TfIsUtf8CodePointXidContinue(codePoint.AsUInt32())
```

<a id="sym-763489"></a>

## TfWarning::TfWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/warning.h, строка 30 · function

```
TfWarning::TfWarning(TfEnum warningCode,char const * warningCodeString,TfCallContext const & context,const std::string & commentary,TfDiagnosticInfo info,bool quiet)
```

AST · строки 30–35

```
33 Инициализирует — : TfDiagnosticBase(warningCode, warningCodeString, context, commentary, info, quiet)
35 Пустое тело функции.
```

<a id="sym-763490"></a>

## Tf_Remnant::~Tf_Remnant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 31 · prototype

```
TF_API Tf_Remnant::~Tf_Remnant()
```

Реализация для этой записи пока не установлена.

<a id="sym-763491"></a>

## Tf_Remnant::_Forget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 33 · function

```
void Tf_Remnant::_Forget()
```

AST · строки 33–38

```
34 Записывает в _alive значение false
36 Если (_notify2)
37   Вызывает Tf_ExpiryNotifier::Invoke2(this)
```

<a id="sym-763492"></a>

## Tf_Remnant::_IsAlive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 41 · function

```
bool Tf_Remnant::_IsAlive() const
```

AST · строки 41–43

```
42 Возвращает _alive
```

<a id="sym-763493"></a>

## Tf_Remnant::_GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 47 · prototype

```
TF_API void const * Tf_Remnant::_GetUniqueIdentifier() const
```

Комментарий исходника

```
Must return an object's address whose lifetime is as long or longer than
this object.  Default implementation returns 'this'.
```

<a id="sym-763494"></a>

## Tf_Remnant::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 52 · function

```
TfRefPtr<Tf_Remnant> Tf_Remnant::Register(std::atomic<Tf_Remnant * > & remnantPtr)
```

AST · строки 52–60

```
53 Если (Tf_Remnant *remnant = remnantPtr.load())
55   Возвращает TfRefPtr<Tf_Remnant>(remnant)
56 Иначе
58   Возвращает Register(remnantPtr, new Tf_Remnant)
```

<a id="sym-763495"></a>

## Tf_Remnant::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 66 · function

```
TfRefPtr<Tf_Remnant> Tf_Remnant::Register(std::atomic<Tf_Remnant * > & remnantPtr,T * candidate)
```

AST · строки 66–79

```
67 Объявляет — Tf_Remnant *existing = nullptr;
68 Если (remnantPtr.compare_exchange_strong( existing, static_cast<Tf_Remnant*>(candidate)))
72   Возвращает TfRefPtr<Tf_Remnant>(candidate)
73 Иначе
76   Операция — delete candidate
77   Возвращает TfRefPtr<Tf_Remnant>(existing)
```

<a id="sym-763496"></a>

## Tf_Remnant::EnableNotification

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 83 · prototype

```
TF_API void Tf_Remnant::EnableNotification() const
```

Комментарий исходника

```
Mark this remnant to call the expiry notification callback function when
it dies.  See ExpiryNotifier.h
```

<a id="sym-763497"></a>

## Tf_Remnant::Tf_Remnant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 88 · function

```
Tf_Remnant::Tf_Remnant()
```

AST · строки 88–93

```
89 Инициализирует — : _notify(false), _notify2(false), _alive(true)
92 Пустое тело функции.
```

<a id="sym-763498"></a>

## TfWeakBase::TfWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 126 · function

```
TfWeakBase::TfWeakBase()
```

AST · строки 126–126

```
126 Инициализирует — : _remnantPtr(nullptr)
126 Пустое тело функции.
```

<a id="sym-763499"></a>

## TfWeakBase::TfWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 128 · function

```
TfWeakBase::TfWeakBase(const TfWeakBase &)
```

AST · строки 128–130

```
128 Инициализирует — : _remnantPtr(nullptr)
128 Пустое тело функции.
```

<a id="sym-763500"></a>

## TfWeakBase::__GetTfWeakBase__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 136 · function

```
const TfWeakBase & TfWeakBase::__GetTfWeakBase__() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 136–138

```
137 Возвращает *this
```

<a id="sym-763501"></a>

## TfWeakBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 140 · function

```
const TfWeakBase & TfWeakBase::operator =(const TfWeakBase &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 140–145

```
144 Возвращает *this
```

<a id="sym-763502"></a>

## TfWeakBase::EnableNotification2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 148 · prototype

```
void TfWeakBase::EnableNotification2() const
```

Комментарий исходника

```
Don't call this.  Really.
```

<a id="sym-763503"></a>

## TfWeakBase::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 150 · prototype

```
TF_API void const * TfWeakBase::GetUniqueIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763504"></a>

## TfWeakBase::~TfWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 157 · function

```
TfWeakBase::~TfWeakBase()
```

AST · строки 157–164

```
158 Если (Tf_Remnant *remnant = _remnantPtr.load(std::memory_order_relaxed))
159   Вызывает remnant->_Forget()
162   Объявляет — TfRefPtr<Tf_Remnant> lastRef = TfCreateRefPtr(remnant);
```

<a id="sym-763505"></a>

## TfWeakBase::_Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 169 · function

```
TfRefPtr<Tf_Remnant> TfWeakBase::_Register() const
```

Возвращает результат Tf_Remnant::Register с аргументами _remnantPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает Tf_Remnant::Register(_remnantPtr)
```

<a id="sym-763506"></a>

## TfWeakBase::_Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 174 · function

```
TfRefPtr<Tf_Remnant> TfWeakBase::_Register(T * tempRmnt) const
```

AST · строки 174–176

```
175 Возвращает Tf_Remnant::Register<T>(_remnantPtr, tempRmnt)
```

<a id="sym-763507"></a>

## TfWeakBase::_HasRemnant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 178 · function

```
bool TfWeakBase::_HasRemnant() const
```

AST · строки 178–180

```
179 Возвращает _remnantPtr.load(std::memory_order_relaxed) ? true : false
```

<a id="sym-763508"></a>

## Tf_WeakBaseAccess::GetRemnant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 195 · function

```
TfRefPtr<Tf_Remnant> Tf_WeakBaseAccess::GetRemnant(TfWeakBase const & wb)
```

Возвращает результат wb._Register без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает wb._Register()
```

<a id="sym-763509"></a>

## Tf_WeakBaseAccess::Tf_WeakBaseAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakBase.h, строка 199 · prototype

```
Tf_WeakBaseAccess::Tf_WeakBaseAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-763510"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 138 · function

```
TfWeakPtr::TfWeakPtr()
```

AST · строки 138–138

```
138 Инициализирует — : _rawPtr(0)
138 Пустое тело функции.
```

<a id="sym-763511"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 141 · function

```
TfWeakPtr::TfWeakPtr(TfNullPtrType)
```

AST · строки 141–141

```
141 Инициализирует — : _rawPtr(0)
141 Пустое тело функции.
```

<a id="sym-763512"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 144 · function

```
TfWeakPtr::TfWeakPtr(std::nullptr_t)
```

AST · строки 144–144

```
144 Инициализирует — : _rawPtr(nullptr)
144 Пустое тело функции.
```

<a id="sym-763513"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 147 · prototype

```
TfWeakPtr::TfWeakPtr(TfWeakPtr const & p)
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763514"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 150 · function

```
TfWeakPtr::TfWeakPtr(TfWeakPtr && p)
```

AST · строки 150–153

```
151 Инициализирует — : _rawPtr(p._rawPtr), _remnant(std::move(p._remnant))
152 Записывает в p._rawPtr значение nullptr
```

<a id="sym-763515"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 158 · function

```
TfWeakPtr::TfWeakPtr(TfRefPtr<U> const & p,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * dummy=0)
```

AST · строки 158–167

```
161 Инициализирует — : _rawPtr(get_pointer(p))
163 Вызывает TF_UNUSED(dummy)
164 Если (ARCH_LIKELY(_rawPtr))
165   Записывает в _remnant значение Tf_WeakBaseAccess:: GetRemnant(_rawPtr->__GetTfWeakBase__())
```

<a id="sym-763516"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 171 · function

```
TfWeakPtr::TfWeakPtr(U * p,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * dummy=nullptr)
```

AST · строки 171–178

```
172 Инициализирует — : _rawPtr(p)
174 Вызывает TF_UNUSED(dummy)
175 Если (ARCH_LIKELY(_rawPtr))
176   Записывает в _remnant значение Tf_WeakBaseAccess:: GetRemnant(_rawPtr->__GetTfWeakBase__())
```

<a id="sym-763517"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 181 · function

```
TfWeakPtr::TfWeakPtr(TfWeakPtr<U> const & p,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * dummy=0)
```

AST · строки 181–186

```
184 Инициализирует — : _rawPtr(p._rawPtr), _remnant(p._remnant)
185 Пустое тело функции.
```

<a id="sym-763518"></a>

## TfWeakPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 189 · prototype

```
TfWeakPtr & TfWeakPtr::operator =(TfWeakPtr const & p)
```

Явное объявление · строки 189–189

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-763519"></a>

## TfWeakPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 192 · function

```
TfWeakPtr & TfWeakPtr::operator =(TfWeakPtr && p)
```

Границы Ctags · строки 192–197

```
193 Записывает в _rawPtr значение p._rawPtr
194 Записывает в _remnant значение std::move(p._remnant)
195 Записывает в p._rawPtr значение nullptr
196 Возвращает *this
```

<a id="sym-763520"></a>

## TfWeakPtr::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 199 · function

```
bool TfWeakPtr::IsExpired() const
```

Возвращает результат this->IsInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–201

```
200 Возвращает this->IsInvalid()
```

<a id="sym-763521"></a>

## TfWeakPtr::_FetchPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 205 · function

```
T * TfWeakPtr::_FetchPointer() const
```

AST · строки 205–209

```
206 Если (ARCH_LIKELY(_remnant && _remnant->_IsAlive()))
207   Возвращает _rawPtr
208 Возвращает 0
```

<a id="sym-763522"></a>

## TfWeakPtr::_IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 211 · function

```
bool TfWeakPtr::_IsInvalid() const
```

AST · строки 211–213

```
212 Возвращает _remnant && !_remnant->_IsAlive()
```

<a id="sym-763523"></a>

## TfWeakPtr::_GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 215 · function

```
void const * TfWeakPtr::_GetUniqueIdentifier() const
```

AST · строки 215–217

```
216 Возвращает _remnant ? _remnant->_GetUniqueIdentifier() : 0
```

<a id="sym-763524"></a>

## TfWeakPtr::_EnableExtraNotification

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 219 · function

```
void TfWeakPtr::_EnableExtraNotification() const
```

Передаёт управление _remnant->EnableNotification без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–221

```
220 Вызывает _remnant->EnableNotification()
```

<a id="sym-763525"></a>

## TfCreateWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 230 · function

```
TfWeakPtr<U> TfCreateWeakPtr(U * p)
```

AST · строки 230–232

```
231 Возвращает TfWeakPtr<U>(p)
```

<a id="sym-763526"></a>

## TfCreateNonConstWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 235 · function

```
TfWeakPtr<U> TfCreateNonConstWeakPtr(U const * p)
```

AST · строки 235–237

```
236 Возвращает TfWeakPtr<U>(const_cast<U *>(p))
```

<a id="sym-763527"></a>

## TfCreateRefPtrFromProtectedWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 260 · function

```
TfRefPtr<T> TfCreateRefPtrFromProtectedWeakPtr(TfWeakPtr<T> const & p)
```

AST · строки 260–274

```
261 Операция — typedef typename TfRefPtr<T>::_Counter Counter;
262 Если (T *rawPtr = get_pointer(p))
264   Если (Counter::AddRefIfNonzero(rawPtr))
268     Возвращает TfCreateRefPtr(rawPtr)
273 Возвращает TfNullPtr
```

<a id="sym-763528"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 285 · function

```
TfWeakPtr::TfWeakPtr()
```

AST · строки 285–286

```
285 Пустое тело функции.
```

<a id="sym-763529"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 289 · function

```
TfWeakPtr::TfWeakPtr(TfWeakPtr<U> const & wp)
```

AST · строки 289–291

```
290 Инициализирует — : _remnant(wp._remnant)
290 Пустое тело функции.
```

<a id="sym-763530"></a>

## TfWeakPtr::TfWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 294 · function

```
TfWeakPtr::TfWeakPtr(TfWeakPtrFacade<PtrTemplate,Type> const & wpf)
```

AST · строки 294–296

```
295 Инициализирует — : _remnant(_GetRemnant(wpf))
295 Пустое тело функции.
```

<a id="sym-763531"></a>

## TfWeakPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 300 · function

```
TfWeakPtr<void> & TfWeakPtr::operator =(TfWeakPtr<U> const & wp)
```

AST · строки 300–303

```
301 Записывает в _remnant значение wp._remnant
302 Возвращает *this
```

<a id="sym-763532"></a>

## TfWeakPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 307 · function

```
TfWeakPtr<void> & TfWeakPtr::operator =(TfWeakPtrFacade<PtrTemplate,Type> const & wpf)
```

AST · строки 307–310

```
308 Записывает в _remnant значение _GetRemnant(wpf)
309 Возвращает *this
```

<a id="sym-763533"></a>

## TfWeakPtr::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 313 · function

```
bool TfWeakPtr::operator ==(TfWeakPtr<U> const & wp) const
```

Результат определяет оператор == для левого операнда wp._remnant и правого операнда _remnant.

AST · строки 313–315

```
314 Возвращает wp._remnant == _remnant
```

<a id="sym-763534"></a>

## TfWeakPtr::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 318 · function

```
bool TfWeakPtr::operator ==(TfWeakPtrFacade<PtrTemplate,Type> const & wpf) const
```

AST · строки 318–320

```
319 Возвращает _GetRemnant(wpf) == _remnant
```

<a id="sym-763535"></a>

## TfWeakPtr::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 323 · function

```
bool TfWeakPtr::operator !=(TfWeakPtr<U> const & wp) const
```

Результат определяет оператор != для левого операнда wp._remnant и правого операнда _remnant.

AST · строки 323–325

```
324 Возвращает wp._remnant != _remnant
```

<a id="sym-763536"></a>

## TfWeakPtr::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 328 · function

```
bool TfWeakPtr::operator !=(TfWeakPtrFacade<PtrTemplate,Type> const & wpf) const
```

AST · строки 328–330

```
329 Возвращает _GetRemnant(wpf) != _remnant
```

<a id="sym-763537"></a>

## TfWeakPtr::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 333 · function

```
bool TfWeakPtr::operator <(TfWeakPtr<U> const & wp)
```

Результат определяет оператор < для левого операнда wp._remnant и правого операнда _remnant.

AST · строки 333–335

```
334 Возвращает wp._remnant < _remnant
```

<a id="sym-763538"></a>

## TfWeakPtr::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 338 · function

```
bool TfWeakPtr::operator <(TfWeakPtrFacade<PtrTemplate,Type> const & wpf)
```

AST · строки 338–340

```
339 Возвращает _GetRemnant(wpf) < _remnant
```

<a id="sym-763539"></a>

## TfWeakPtr::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 344 · function

```
TfWeakPtr::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 344–347

```
345 Возвращает (_remnant && _remnant->_IsAlive()) ? &TfWeakPtr::_remnant : nullptr
```

<a id="sym-763540"></a>

## TfWeakPtr::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 349 · function

```
bool TfWeakPtr::operator !() const
```

AST · строки 349–351

```
350 Возвращает !bool(*this)
```

<a id="sym-763541"></a>

## TfWeakPtr::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 353 · function

```
bool TfWeakPtr::IsExpired() const
```

AST · строки 353–355

```
354 Возвращает _remnant && !_remnant->_IsAlive()
```

<a id="sym-763542"></a>

## TfWeakPtr::_GetRemnant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 360 · function

```
TfRefPtr<Tf_Remnant> TfWeakPtr::_GetRemnant(TfWeakPtrFacade<PtrTemplate,Type> const & wpf)
```

AST · строки 360–366

```
361 Объявляет — TfWeakBase const *weakBase = wpf.GetWeakBase();
362 Если (ARCH_LIKELY(weakBase))
363   Возвращает Tf_WeakBaseAccess::GetRemnant(*weakBase)
365 Возвращает TfNullPtr
```

<a id="sym-763543"></a>

## Tf_HasGetWeakBase::_HasSig

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 400 · prototype

```
std::true_type Tf_HasGetWeakBase::_HasSig(_SignatureOf__GetTfWeakBase__<U>)
```

Реализация для этой записи пока не установлена.

<a id="sym-763544"></a>

## Tf_HasGetWeakBase::_Deduce

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 404 · prototype

```
decltype(_HasSig (& U::__GetTfWeakBase__)) Tf_HasGetWeakBase::_Deduce(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-763545"></a>

## Tf_HasGetWeakBase::_Deduce

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtr.h, строка 407 · prototype

```
std::false_type Tf_HasGetWeakBase::_Deduce(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-763546"></a>

## TfWeakPtrFacadeAccess::FetchPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 39 · function

```
Facade::DataType * TfWeakPtrFacadeAccess::FetchPointer(Facade const & f)
```

Возвращает результат f._FetchPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–41

```
40 Возвращает f._FetchPointer()
```

<a id="sym-763547"></a>

## TfWeakPtrFacadeAccess::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 44 · function

```
void const * TfWeakPtrFacadeAccess::GetUniqueIdentifier(Facade const & f)
```

Возвращает результат f._GetUniqueIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает f._GetUniqueIdentifier()
```

<a id="sym-763548"></a>

## TfWeakPtrFacadeAccess::EnableExtraNotification

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 49 · function

```
void TfWeakPtrFacadeAccess::EnableExtraNotification(Facade const & f)
```

Возвращает результат f._EnableExtraNotification без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает f._EnableExtraNotification()
```

<a id="sym-763549"></a>

## TfWeakPtrFacadeAccess::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 54 · function

```
bool TfWeakPtrFacadeAccess::IsInvalid(Facade const & f)
```

Возвращает результат f._IsInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает f._IsInvalid()
```

<a id="sym-763550"></a>

## TfWeakPtrFacadeAccess::TfWeakPtrFacadeAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 59 · prototype

```
TfWeakPtrFacadeAccess::TfWeakPtrFacadeAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-763551"></a>

## get_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 63 · function

```
Y * get_pointer(TfWeakPtrFacade<X,Y> const & p)
```

Возвращает результат TfWeakPtrFacadeAccess::FetchPointer с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает TfWeakPtrFacadeAccess::FetchPointer(p)
```

<a id="sym-763552"></a>

## TfWeakPtrFacade::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 84 · function

```
bool TfWeakPtrFacade::operator ==(PtrTemplate<Other> const & p) const
```

AST · строки 84–88

```
85 Если (false)
86   Возвращает _FetchPointer() == TfWeakPtrFacadeAccess::FetchPointer(p)
87 Возвращает GetUniqueIdentifier() == p.GetUniqueIdentifier()
```

<a id="sym-763553"></a>

## TfWeakPtrFacade::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 91 · function

```
bool TfWeakPtrFacade::operator !=(PtrTemplate<Other> const & p) const
```

AST · строки 91–93

```
92 Возвращает !(*this == p)
```

<a id="sym-763554"></a>

## TfWeakPtrFacade::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 96 · function

```
bool TfWeakPtrFacade::operator ==(TfRefPtr<T> const & p) const
```

AST · строки 96–101

```
97 Если (!GetUniqueIdentifier())
98   Возвращает !p
99 Объявляет — DataType *ptr = _FetchPointer();
100 Возвращает ptr && ptr == get_pointer(p)
```

<a id="sym-763555"></a>

## TfWeakPtrFacade::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 104 · function

```
bool TfWeakPtrFacade::operator !=(TfRefPtr<T> const & p) const
```

AST · строки 104–106

```
105 Возвращает !(*this == p)
```

<a id="sym-763556"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 109 · function

```
bool operator ==(const TfRefPtr<T> & p1,Derived const & p2)
```

AST · строки 109–124

```
121 Если (!p2.GetUniqueIdentifier())
122   Возвращает !p1
123 Возвращает get_pointer(p1) == get_pointer(p2)
```

<a id="sym-763557"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 127 · function

```
bool operator !=(const TfRefPtr<T> & p1,Derived const & p2)
```

AST · строки 127–129

```
128 Возвращает !(p1 == p2)
```

<a id="sym-763558"></a>

## TfWeakPtrFacade::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 132 · function

```
bool TfWeakPtrFacade::operator <(PtrTemplate<Other> const & p) const
```

AST · строки 132–136

```
133 Если (false)
134   Возвращает _FetchPointer() < TfWeakPtrFacadeAccess::FetchPointer(p)
135 Возвращает GetUniqueIdentifier() < p.GetUniqueIdentifier()
```

<a id="sym-763559"></a>

## TfWeakPtrFacade::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 139 · function

```
bool TfWeakPtrFacade::operator >(PtrTemplate<Other> const & p) const
```

AST · строки 139–141

```
140 Возвращает !(*this < p) && !(*this == p)
```

<a id="sym-763560"></a>

## TfWeakPtrFacade::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 144 · function

```
bool TfWeakPtrFacade::operator <=(PtrTemplate<Other> const & p) const
```

AST · строки 144–146

```
145 Возвращает (*this < p) || (*this == p)
```

<a id="sym-763561"></a>

## TfWeakPtrFacade::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 149 · function

```
bool TfWeakPtrFacade::operator >=(PtrTemplate<Other> const & p) const
```

AST · строки 149–151

```
150 Возвращает !(*this < p)
```

<a id="sym-763562"></a>

## TfWeakPtrFacade::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 155 · function

```
TfWeakPtrFacade::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 155–157

```
156 Возвращает _FetchPointer() ? &TfWeakPtrFacade::_FetchPointer : nullptr
```

<a id="sym-763563"></a>

## TfWeakPtrFacade::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 159 · function

```
bool TfWeakPtrFacade::operator !() const
```

AST · строки 159–161

```
160 Возвращает !(bool(*this))
```

<a id="sym-763564"></a>

## TfWeakPtrFacade::PointsTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 164 · function

```
bool TfWeakPtrFacade::PointsTo(T const & obj) const
```

AST · строки 164–166

```
165 Возвращает _FetchPointer() == &obj
```

<a id="sym-763565"></a>

## TfWeakPtrFacade::PointsToA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 172 · function

```
bool TfWeakPtrFacade::PointsToA() const
```

AST · строки 172–174

```
173 Возвращает dynamic_cast<T *>(_FetchPointer())
```

<a id="sym-763566"></a>

## TfWeakPtrFacade::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 176 · function

```
bool TfWeakPtrFacade::IsInvalid() const
```

AST · строки 176–178

```
177 Возвращает Access::IsInvalid(_Derived())
```

<a id="sym-763567"></a>

## TfWeakPtrFacade::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 180 · function

```
void const * TfWeakPtrFacade::GetUniqueIdentifier() const
```

AST · строки 180–182

```
181 Возвращает Access::GetUniqueIdentifier(_Derived())
```

<a id="sym-763568"></a>

## TfWeakPtrFacade::GetWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 184 · function

```
TfWeakBase const * TfWeakPtrFacade::GetWeakBase() const
```

AST · строки 184–186

```
185 Возвращает &_Derived()->__GetTfWeakBase__()
```

<a id="sym-763569"></a>

## TfWeakPtrFacade::EnableExtraNotification

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 188 · function

```
void TfWeakPtrFacade::EnableExtraNotification() const
```

AST · строки 188–190

```
189 Вызывает Access::EnableExtraNotification(_Derived())
```

<a id="sym-763570"></a>

## TfWeakPtrFacade::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 192 · function

```
DataType * TfWeakPtrFacade::operator ->() const
```

AST · строки 192–199

```
193 Объявляет — DataType *ptr = _FetchPointer();
194 Если (ptr)
195   Возвращает ptr
197 Вызывает Tf_PostNullSmartPtrDereferenceFatalError( TF_CALL_CONTEXT, typeid(Derived).name())
```

<a id="sym-763571"></a>

## TfWeakPtrFacade::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 201 · function

```
DataType & TfWeakPtrFacade::operator *() const
```

Границы Ctags с фрагментами · строки 201–203

```
202 Возвращает * operator->()
```

<a id="sym-763572"></a>

## TfWeakPtrFacade::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 207 · function

```
void TfWeakPtrFacade::Reset()
```

AST · строки 207–209

```
208 Записывает в _Derived() значение TfNullPtr
```

<a id="sym-763573"></a>

## TfTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 213 · function

```
std::type_info const & TfTypeid(Derived const & p)
```

Границы Ctags · строки 213–218

```
214 Если (ARCH_UNLIKELY(!p))
215   Вызывает TF_FATAL_ERROR("Called TfTypeid on invalid %s", ArchGetDemangled(typeid(Derived)).c_str())
217 Возвращает typeid(*get_pointer(p))
```

<a id="sym-763574"></a>

## TfWeakPtrFacade::_FetchPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 220 · function

```
DataType * TfWeakPtrFacade::_FetchPointer() const
```

AST · строки 220–222

```
221 Возвращает Access::FetchPointer(_Derived())
```

<a id="sym-763575"></a>

## TfWeakPtrFacade::_Derived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 224 · function

```
Derived & TfWeakPtrFacade::_Derived()
```

Границы Ctags · строки 224–226

```
225 Возвращает static_cast<Derived &>(*this)
```

<a id="sym-763576"></a>

## TfWeakPtrFacade::_Derived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 228 · function

```
Derived const & TfWeakPtrFacade::_Derived() const
```

Границы Ctags · строки 228–230

```
229 Возвращает static_cast<Derived const &>(*this)
```

<a id="sym-763577"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 245 · function

```
bool operator ==(TfWeakPtrFacade<X,Y> const & p,std::nullptr_t)
```

Возвращает результат применения оператора ! к p.

AST · строки 245–248

```
247 Возвращает !p
```

<a id="sym-763578"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 250 · function

```
bool operator ==(std::nullptr_t,TfWeakPtrFacade<X,Y> const & p)
```

Возвращает результат применения оператора ! к p.

AST · строки 250–253

```
252 Возвращает !p
```

<a id="sym-763579"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 256 · function

```
bool operator !=(TfWeakPtrFacade<X,Y> const & p,std::nullptr_t)
```

AST · строки 256–259

```
258 Возвращает !(p == nullptr)
```

<a id="sym-763580"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 261 · function

```
bool operator !=(std::nullptr_t,TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 261–264

```
263 Возвращает !(nullptr == p)
```

<a id="sym-763581"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 267 · function

```
bool operator <(TfWeakPtrFacade<X,Y> const & p,std::nullptr_t)
```

AST · строки 267–270

```
269 Возвращает std::less<void const *>()(p.GetUniqueIdentifier(), nullptr)
```

<a id="sym-763582"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 272 · function

```
bool operator <(std::nullptr_t,TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 272–275

```
274 Возвращает std::less<void const *>()(nullptr, p.GetUniqueIdentifier())
```

<a id="sym-763583"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 278 · function

```
bool operator <=(TfWeakPtrFacade<X,Y> const & p,std::nullptr_t)
```

AST · строки 278–281

```
280 Возвращает !(nullptr < p)
```

<a id="sym-763584"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 283 · function

```
bool operator <=(std::nullptr_t,TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 283–286

```
285 Возвращает !(p < nullptr)
```

<a id="sym-763585"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 289 · function

```
bool operator >(TfWeakPtrFacade<X,Y> const & p,std::nullptr_t)
```

Результат определяет оператор < для левого операнда nullptr и правого операнда p.

AST · строки 289–292

```
291 Возвращает nullptr < p
```

<a id="sym-763586"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 294 · function

```
bool operator >(std::nullptr_t,TfWeakPtrFacade<X,Y> const & p)
```

Результат определяет оператор < для левого операнда p и правого операнда nullptr.

AST · строки 294–297

```
296 Возвращает p < nullptr
```

<a id="sym-763587"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 300 · function

```
bool operator >=(TfWeakPtrFacade<X,Y> const & p,std::nullptr_t)
```

AST · строки 300–303

```
302 Возвращает !(p < nullptr)
```

<a id="sym-763588"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 305 · function

```
bool operator >=(std::nullptr_t,TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 305–308

```
307 Возвращает !(nullptr < p)
```

<a id="sym-763589"></a>

## TfDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 313 · function

```
ToPtr TfDynamic_cast(TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 313–316

```
314 Возвращает ToPtr(dynamic_cast<typename ToPtr::DataType *> (get_pointer(p)))
```

<a id="sym-763590"></a>

## TfSafeDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 319 · function

```
ToPtr TfSafeDynamic_cast(TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 319–322

```
320 Возвращает ToPtr(TfSafeDynamic_cast<typename ToPtr::DataType *> (get_pointer(p)))
```

<a id="sym-763591"></a>

## TfStatic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 325 · function

```
ToPtr TfStatic_cast(TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 325–328

```
326 Возвращает ToPtr(static_cast<typename ToPtr::DataType *> (get_pointer(p)))
```

<a id="sym-763592"></a>

## TfConst_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 331 · function

```
ToPtr TfConst_cast(TfWeakPtrFacade<X,Y> const & p)
```

AST · строки 331–334

```
332 Возвращает ToPtr(const_cast<typename ToPtr::DataType *> (get_pointer(p)))
```

<a id="sym-763593"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 345 · function

```
TfRefPtr::TfRefPtr(const TfWeakPtrFacade<X,U> & p,typename std::enable_if<std::is_convertible<U *,T * >::value>::type *)
```

AST · строки 345–353

```
349 Инициализирует — : _refBase(get_pointer(p))
351 Вызывает _AddRef()
352 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-763594"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 364 · function

```
T * TfTypeFunctions::GetRawPtr(const Ptr<T> & t)
```

Возвращает результат get_pointer с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–366

```
365 Возвращает get_pointer(t)
```

<a id="sym-763595"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 368 · function

```
Ptr<T> TfTypeFunctions::ConstructFromRawPtr(T * ptr)
```

AST · строки 368–370

```
369 Возвращает Ptr<T>(ptr)
```

<a id="sym-763596"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 372 · function

```
bool TfTypeFunctions::IsNull(const Ptr<T> & t)
```

Возвращает результат применения оператора ! к t.

AST · строки 372–374

```
373 Возвращает !t
```

<a id="sym-763597"></a>

## TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 376 · function

```
void TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address()
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-763598"></a>

## TfTypeFunctions::Class_Object_MUST_Not_Be_Const

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 377 · function

```
void TfTypeFunctions::Class_Object_MUST_Not_Be_Const()
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-763599"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 386 · function

```
const T * TfTypeFunctions::GetRawPtr(const Ptr<const T> & t)
```

Возвращает результат get_pointer с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–388

```
387 Возвращает get_pointer(t)
```

<a id="sym-763600"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 390 · function

```
Ptr<const T> TfTypeFunctions::ConstructFromRawPtr(const T * ptr)
```

AST · строки 390–392

```
391 Возвращает Ptr<const T>(ptr)
```

<a id="sym-763601"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 394 · function

```
bool TfTypeFunctions::IsNull(const Ptr<const T> & t)
```

Возвращает результат применения оператора ! к t.

AST · строки 394–396

```
395 Возвращает !t
```

<a id="sym-763602"></a>

## TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 398 · function

```
void TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address()
```

AST · строки 398–398

```
398 Пустое тело функции.
```

<a id="sym-763603"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 404 · function

```
void TfHashAppend(HashState & h,TfWeakPtrFacade<X,T> const & ptr)
```

AST · строки 404–407

```
406 Возвращает h.Append(ptr.GetUniqueIdentifier())
```

<a id="sym-763604"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/weakPtrFacade.h, строка 412 · function

```
size_t hash_value(TfWeakPtrFacade<X,T> const & ptr)
```

AST · строки 412–415

```
414 Возвращает TfHash()(ptr)
```

<a id="sym-763605"></a>

## TfType_WrapHelpers::_PythonClass::_Visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/wrapTypeHelpers.h, строка 31 · function

```
void TfType_WrapHelpers::_PythonClass::_Visit(CLS & c,T *) const
```

AST · строки 31–34

```
32 Если (TfType t = TfType::Find<T>())
33   Вызывает t.DefinePythonClass(c)
```

<a id="sym-763606"></a>

## TfType_WrapHelpers::_PythonClass::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/wrapTypeHelpers.h, строка 38 · function

```
void TfType_WrapHelpers::_PythonClass::visit(CLS & c) const
```

AST · строки 38–44

```
42 Операция — typedef typename CLS::wrapped_type Type;
43 Вызывает _Visit(c, detail::unwrap_wrapper((Type*)0))
```

<a id="sym-763607"></a>

## TfType_DefinePythonTypeAndBases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/wrapTypeHelpers.h, строка 65 · prototype

```
TF_API TfType TfType_DefinePythonTypeAndBases(const pxr_boost::python::object & classObj)
```

Комментарий исходника

```
A helper for wrapping C++ types.
This method defines a TfType for the given python class object, and also
recursively defines TfTypes for all the Python bases if necessary.
```

<a id="sym-763608"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(TraceAggregateNode)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763609"></a>

## TraceAggregateNode::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 49 · function

```
ThisRefPtr TraceAggregateNode::New()
```

AST · строки 49–51

```
50 Возвращает This::New(TfToken("root"), 0, 0)
```

<a id="sym-763610"></a>

## TraceAggregateNode::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 53 · function

```
ThisRefPtr TraceAggregateNode::New(const TfToken & key,const TimeStamp ts,const int count=1,const int exclusiveCount=1)
```

AST · строки 53–58

```
57 Возвращает TfCreateRefPtr(new This(key, ts, count, exclusiveCount))
```

<a id="sym-763611"></a>

## TraceAggregateNode::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 61 · prototype

```
TRACE_API TraceAggregateNodeRefPtr TraceAggregateNode::Append(const TfToken & key,TimeStamp ts,int c=1,int xc=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-763612"></a>

## TraceAggregateNode::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 64 · prototype

```
TRACE_API void TraceAggregateNode::Append(TraceAggregateNodeRefPtr child)
```

Реализация для этой записи пока не установлена.

<a id="sym-763613"></a>

## TraceAggregateNode::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 67 · function

```
const TfToken & TraceAggregateNode::GetKey()
```

Границы Ctags · строки 67–67

```
67 Возвращает _key
```

<a id="sym-763614"></a>

## TraceAggregateNode::GetInclusiveTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 73 · function

```
TimeStamp TraceAggregateNode::GetInclusiveTime()
```

AST · строки 73–73

```
73 Возвращает _ts
```

<a id="sym-763615"></a>

## TraceAggregateNode::GetExclusiveTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 76 · prototype

```
TRACE_API TimeStamp TraceAggregateNode::GetExclusiveTime(bool recursive=false)
```

Комментарий исходника

```
Returns the time spent in this node but not its children.
```

<a id="sym-763616"></a>

## TraceAggregateNode::GetCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 80 · function

```
int TraceAggregateNode::GetCount(bool recursive=false) const
```

Выбирает возвращаемое выражение по условию recursive. При истинном условии вычисляется _recursiveCount, при ложном — _count.

AST · строки 80–82

```
81 Возвращает recursive ? _recursiveCount : _count
```

<a id="sym-763617"></a>

## TraceAggregateNode::GetExclusiveCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 85 · function

```
int TraceAggregateNode::GetExclusiveCount() const
```

AST · строки 85–85

```
85 Возвращает _exclusiveCount
```

<a id="sym-763618"></a>

## TraceAggregateNode::AppendInclusiveCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 93 · prototype

```
TRACE_API void TraceAggregateNode::AppendInclusiveCounterValue(int index,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-763619"></a>

## TraceAggregateNode::GetInclusiveCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 95 · prototype

```
TRACE_API double TraceAggregateNode::GetInclusiveCounterValue(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763620"></a>

## TraceAggregateNode::AppendExclusiveCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 97 · prototype

```
TRACE_API void TraceAggregateNode::AppendExclusiveCounterValue(int index,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-763621"></a>

## TraceAggregateNode::GetExclusiveCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 99 · prototype

```
TRACE_API double TraceAggregateNode::GetExclusiveCounterValue(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763622"></a>

## TraceAggregateNode::CalculateInclusiveCounterValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 105 · prototype

```
TRACE_API void TraceAggregateNode::CalculateInclusiveCounterValues()
```

Комментарий исходника

```
Recursively calculates the inclusive counter values from the inclusive
and exclusive counts of child nodes.
```

<a id="sym-763623"></a>

## TraceAggregateNode::GetChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 110 · function

```
const TraceAggregateNodePtrVector TraceAggregateNode::GetChildren()
```

AST · строки 110–113

```
112 Возвращает TraceAggregateNodePtrVector( _children.begin(),_children.end() )
```

<a id="sym-763624"></a>

## TraceAggregateNode::GetChildrenRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 115 · function

```
const TraceAggregateNodeRefPtrVector & TraceAggregateNode::GetChildrenRef()
```

Границы Ctags · строки 115–117

```
116 Возвращает _children
```

<a id="sym-763625"></a>

## TraceAggregateNode::GetChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 119 · prototype

```
TRACE_API TraceAggregateNodeRefPtr TraceAggregateNode::GetChild(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-763626"></a>

## TraceAggregateNode::GetChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 120 · function

```
TraceAggregateNodeRefPtr TraceAggregateNode::GetChild(const std::string & key)
```

AST · строки 120–122

```
121 Возвращает GetChild(TfToken(key))
```

<a id="sym-763627"></a>

## TraceAggregateNode::SetExpanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 128 · function

```
void TraceAggregateNode::SetExpanded(bool expanded)
```

Выполняет присваивание _expanded из expanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–130

```
129 Записывает в _expanded значение expanded
```

<a id="sym-763628"></a>

## TraceAggregateNode::IsExpanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 133 · function

```
bool TraceAggregateNode::IsExpanded()
```

AST · строки 133–135

```
134 Возвращает _expanded
```

<a id="sym-763629"></a>

## TraceAggregateNode::AdjustForOverheadAndNoise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 145 · prototype

```
TRACE_API void TraceAggregateNode::AdjustForOverheadAndNoise(TimeStamp scopeOverhead,TimeStamp timerQuantum,uint64_t * numDescendantNodes=nullptr)
```

Комментарий исходника

```
Subtract \p scopeOverhead cost times the number of descendant nodes from
the inclusive time of each node.  If \p numDescendantNodes is not null,
add the number of nodes descendant to this node (not including this
node) to *numDescendantNodes.  Also for any nodes with descendants that
are "noisy" wrt \p timerQuantum, do not subtract their times from the
parent's exclusive time, but instead set their times to zero.  This way
we retain the sample count, but do not pollute the parent node's
exclusive time with noise.
```

<a id="sym-763630"></a>

## TraceAggregateNode::MarkRecursiveChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 157 · prototype

```
TRACE_API void TraceAggregateNode::MarkRecursiveChildren()
```

Комментарий исходника

```
Scans the tree for recursive calls and updates the recursive counts.

This call leaves the tree topology intact, and only updates the
recursion-related data in the node.  Prior to this call, recursion
data is invalid in the node.
```

<a id="sym-763631"></a>

## TraceAggregateNode::IsRecursionMarker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 164 · function

```
bool TraceAggregateNode::IsRecursionMarker() const
```

AST · строки 164–164

```
164 Возвращает _isRecursionMarker
```

<a id="sym-763632"></a>

## TraceAggregateNode::IsRecursionHead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 171 · function

```
bool TraceAggregateNode::IsRecursionHead() const
```

AST · строки 171–171

```
171 Возвращает _isRecursionHead
```

<a id="sym-763633"></a>

## TraceAggregateNode::TraceAggregateNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 178 · function

```
TraceAggregateNode::TraceAggregateNode(const TfToken & key,TimeStamp ts,int count,int exclusiveCount)
```

AST · строки 178–184

```
179 Инициализирует — : _key(key), _ts(ts), _exclusiveTs(ts), _count(count), _exclusiveCount(exclusiveCount), _recursiveCount(count), _recursiveExclusiveTs(ts), _expanded(false), _isRecursionMarker(false), _isRecursionHead(false), _isRecursionProcessed(false)
184 Пустое тело функции.
```

<a id="sym-763634"></a>

## TraceAggregateNode::_MergeRecursive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 188 · prototype

```
void TraceAggregateNode::_MergeRecursive(const TraceAggregateNodeRefPtr & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-763635"></a>

## TraceAggregateNode::_SetAsRecursionMarker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 190 · prototype

```
void TraceAggregateNode::_SetAsRecursionMarker(TraceAggregateNodePtr parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-763636"></a>

## TraceAggregateNode::_CounterValue::_CounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateNode.h, строка 211 · function

```
TraceAggregateNode::_CounterValue::_CounterValue()
```

AST · строки 211–211

```
211 Инициализирует — : inclusive(0.0), exclusive(0.0)
211 Пустое тело функции.
```

<a id="sym-763637"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 20 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceAggregateTree)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763638"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 21 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceEventTree)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763639"></a>

## TraceAggregateTree::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 42 · function

```
ThisRefPtr TraceAggregateTree::New()
```

AST · строки 42–44

```
43 Возвращает TfCreateRefPtr(new This())
```

<a id="sym-763640"></a>

## TraceAggregateTree::GetRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 47 · function

```
TraceAggregateNodePtr TraceAggregateTree::GetRoot()
```

AST · строки 47–47

```
47 Возвращает _root
```

<a id="sym-763641"></a>

## TraceAggregateTree::GetEventTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 50 · function

```
const EventTimes & TraceAggregateTree::GetEventTimes() const
```

Границы Ctags · строки 50–50

```
50 Возвращает _eventTimes
```

<a id="sym-763642"></a>

## TraceAggregateTree::GetCounters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 55 · function

```
const CounterMap & TraceAggregateTree::GetCounters() const
```

Границы Ctags · строки 55–55

```
55 Возвращает _counters
```

<a id="sym-763643"></a>

## TraceAggregateTree::GetCounterIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 59 · prototype

```
TRACE_API int TraceAggregateTree::GetCounterIndex(const TfToken & key) const
```

Комментарий исходника

```
Returns the numeric index associated with a counter key. Counter values
on the event nodes will have to be looked up by the numeric index.
```

<a id="sym-763644"></a>

## TraceAggregateTree::AddCounter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 65 · prototype

```
TRACE_API bool TraceAggregateTree::AddCounter(const TfToken & key,int index,double totalValue)
```

Комментарий исходника

```
Add a counter to the tree. This method can be used to restore a
previous trace state and tree. Note, that the counter being added must
have a unique key and index. The method will return false if a key or
index already exists.
```

<a id="sym-763645"></a>

## TraceAggregateTree::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 68 · prototype

```
TRACE_API void TraceAggregateTree::Clear()
```

Комментарий исходника

```
Removes all data and nodes from the tree.
```

<a id="sym-763646"></a>

## TraceAggregateTree::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 72 · prototype

```
TRACE_API void TraceAggregateTree::Append(const TraceEventTreeRefPtr & eventTree,const TraceCollection & collection)
```

Комментарий исходника

```
Creates new nodes and counter data from data in \p eventTree and \p
collection.
```

<a id="sym-763647"></a>

## TraceAggregateTree::TraceAggregateTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/aggregateTree.h, строка 77 · prototype

```
TRACE_API TraceAggregateTree::TraceAggregateTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-763648"></a>

## TraceCategory::CreateTraceCategoryId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/category.h, строка 41 · function

```
TraceCategoryId TraceCategory::CreateTraceCategoryId(const char (& str)[N])
```

Возвращает результат TraceStringHash::Hash с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TraceStringHash::Hash(str)
```

<a id="sym-763649"></a>

## TraceCategory::RegisterCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/category.h, строка 52 · prototype

```
TRACE_API void TraceCategory::RegisterCategory(TraceCategoryId id,const std::string & name)
```

Комментарий исходника

```
Associates the \p id with \p name. These associates are not necessarily
unique.
```

<a id="sym-763650"></a>

## TraceCategory::GetCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/category.h, строка 55 · prototype

```
TRACE_API std::vector<std::string> TraceCategory::GetCategories(TraceCategoryId id) const
```

Комментарий исходника

```
Returns all names associated with the \p id.
```

<a id="sym-763651"></a>

## TraceCategory::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/category.h, строка 58 · prototype

```
TRACE_API TraceCategory & TraceCategory::GetInstance()
```

Комментарий исходника

```
Singleton accessor.
```

<a id="sym-763652"></a>

## TraceCategory::TraceCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/category.h, строка 63 · prototype

```
TraceCategory::TraceCategory()
```

Реализация для этой записи пока не установлена.

<a id="sym-763653"></a>

## TraceCollection::TraceCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 42 · prototype

```
TraceCollection::TraceCollection()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763654"></a>

## TraceCollection::TraceCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 45 · prototype

```
TraceCollection::TraceCollection(TraceCollection &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763655"></a>

## TraceCollection::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 48 · prototype

```
TraceCollection & TraceCollection::operator =(TraceCollection &&)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-763656"></a>

## TraceCollection::TraceCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 52 · prototype

```
TraceCollection::TraceCollection(const TraceCollection &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763657"></a>

## TraceCollection::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 53 · prototype

```
TraceCollection & TraceCollection::operator =(const TraceCollection &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763658"></a>

## TraceCollection::AddToCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 58 · prototype

```
TRACE_API void TraceCollection::AddToCollection(const TraceThreadId & id,EventListPtr && events)
```

Комментарий исходника

```
Appends \p events to the collection. The collection will
take ownership of the data.
```

<a id="sym-763659"></a>

## TraceCollection::Visitor::~Visitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 69 · prototype

```
TRACE_API TraceCollection::Visitor::~Visitor()
```

Комментарий исходника

```
Destructor
```

<a id="sym-763660"></a>

## TraceCollection::Visitor::OnBeginCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 72 · prototype

```
void TraceCollection::Visitor::OnBeginCollection()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763661"></a>

## TraceCollection::Visitor::OnEndCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 75 · prototype

```
void TraceCollection::Visitor::OnEndCollection()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763662"></a>

## TraceCollection::Visitor::OnBeginThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 79 · prototype

```
void TraceCollection::Visitor::OnBeginThread(const TraceThreadId & threadId)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763663"></a>

## TraceCollection::Visitor::OnEndThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 83 · prototype

```
void TraceCollection::Visitor::OnEndThread(const TraceThreadId & threadId)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763664"></a>

## TraceCollection::Visitor::AcceptsCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 87 · prototype

```
bool TraceCollection::Visitor::AcceptsCategory(TraceCategoryId categoryId)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763665"></a>

## TraceCollection::Visitor::OnEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 91 · prototype

```
void TraceCollection::Visitor::OnEvent(const TraceThreadId & threadId,const TfToken & key,const TraceEvent & event)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763666"></a>

## TraceCollection::Iterate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 99 · prototype

```
TRACE_API void TraceCollection::Iterate(Visitor & visitor) const
```

Комментарий исходника

```
Forward iterates over the events of the collection and calls the
\p visitor callbacks.
```

<a id="sym-763667"></a>

## TraceCollection::ReverseIterate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 103 · prototype

```
TRACE_API void TraceCollection::ReverseIterate(Visitor & visitor) const
```

Комментарий исходника

```
Reverse iterates over the events of the collection and calls the
\p visitor callbacks.
```

<a id="sym-763668"></a>

## TraceCollection::_Iterate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 111 · prototype

```
void TraceCollection::_Iterate(Visitor & visitor,bool doReverse) const
```

Комментарий исходника

```
Iterate through threads, then choose either forward or reverse
iteration for the events in the threads
```

<a id="sym-763669"></a>

## TraceCollection::_IterateEvents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collection.h, строка 116 · prototype

```
void TraceCollection::_IterateEvents(Visitor &,KeyTokenCache &,const TraceThreadId &,I,I) const
```

Комментарий исходника

```
Iterate through events in either forward or reverse order, depending on
the templated arguments
```

<a id="sym-763670"></a>

## TraceCollectionAvailable::TraceCollectionAvailable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collectionNotice.h, строка 29 · function

```
TraceCollectionAvailable::TraceCollectionAvailable(const std::shared_ptr<TraceCollection> & collection)
```

AST · строки 29–31

```
30 Инициализирует — : _collection(collection)
31 Пустое тело функции.
```

<a id="sym-763671"></a>

## TraceCollectionAvailable::~TraceCollectionAvailable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collectionNotice.h, строка 34 · prototype

```
TRACE_API TraceCollectionAvailable::~TraceCollectionAvailable()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-763672"></a>

## TraceCollectionAvailable::GetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collectionNotice.h, строка 37 · function

```
const std::shared_ptr<TraceCollection> & TraceCollectionAvailable::GetCollection() const
```

Границы Ctags · строки 37–39

```
38 Возвращает _collection
```

<a id="sym-763673"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 43 · prototype

```
TF_DECLARE_WEAK_PTRS(TraceCollector)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-763674"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 44 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceScope)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763675"></a>

## TraceCollector::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 67 · function

```
TRACE_API TraceCollector & TraceCollector::GetInstance()
```

Границы Ctags · строки 67–69

```
68 Возвращает TfSingleton<TraceCollector>::GetInstance()
```

<a id="sym-763676"></a>

## TraceCollector::~TraceCollector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 71 · prototype

```
TRACE_API TraceCollector::~TraceCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-763677"></a>

## TraceCollector::SetEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 74 · prototype

```
TRACE_API void TraceCollector::SetEnabled(bool isEnabled)
```

Комментарий исходника

```
Enables or disables collection of events for DefaultCategory.
```

<a id="sym-763678"></a>

## TraceCollector::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 77 · function

```
bool TraceCollector::IsEnabled()
```

AST · строки 77–79

```
78 Возвращает (_isEnabled.load(std::memory_order_acquire) == 1)
```

<a id="sym-763679"></a>

## TraceCollector::DefaultCategory::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 85 · function

```
TraceCategoryId TraceCollector::DefaultCategory::GetId()
```

AST · строки 85–85

```
85 Возвращает TraceCategory::Default
```

<a id="sym-763680"></a>

## TraceCollector::DefaultCategory::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 87 · function

```
bool TraceCollector::DefaultCategory::IsEnabled()
```

Возвращает результат TraceCollector::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TraceCollector::IsEnabled()
```

<a id="sym-763681"></a>

## TraceCollector::IsPythonTracingEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 92 · function

```
bool TraceCollector::IsPythonTracingEnabled() const
```

AST · строки 92–94

```
93 Возвращает _isPythonTracingEnabled.load(std::memory_order_acquire) != 0
```

<a id="sym-763682"></a>

## TraceCollector::SetPythonTracingEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 97 · prototype

```
TRACE_API void TraceCollector::SetPythonTracingEnabled(bool enabled)
```

Комментарий исходника

```
Set whether automatic tracing of all python scopes is enabled.
```

<a id="sym-763683"></a>

## TraceCollector::GetScopeOverhead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 101 · prototype

```
TRACE_API TimeStamp TraceCollector::GetScopeOverhead() const
```

Комментарий исходника

```
Return the overhead cost to measure a scope.
```

<a id="sym-763684"></a>

## TraceCollector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 105 · prototype

```
TRACE_API void TraceCollector::Clear()
```

Комментарий исходника

```
Clear all pending events from the collector. No TraceCollection will be
made for these events.
```

<a id="sym-763685"></a>

## TraceCollector::BeginEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 119 · function

```
TimeStamp TraceCollector::BeginEvent(const Key & key)
```

AST · строки 119–124

```
120 Если (ARCH_LIKELY(!Category::IsEnabled()))
121   Возвращает 0
123 Возвращает _BeginEvent(key, Category::GetId())
```

<a id="sym-763686"></a>

## TraceCollector::BeginEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 132 · function

```
void TraceCollector::BeginEventAtTime(const Key & key,double ms)
```

AST · строки 132–137

```
133 Если (ARCH_LIKELY(!Category::IsEnabled()))
134   Завершает вызов без значения
136 Вызывает _BeginEventAtTime(key, ms, Category::GetId())
```

<a id="sym-763687"></a>

## TraceCollector::EndEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 148 · function

```
TimeStamp TraceCollector::EndEvent(const Key & key)
```

AST · строки 148–153

```
149 Если (ARCH_LIKELY(!Category::IsEnabled()))
150   Возвращает 0
152 Возвращает _EndEvent(key, Category::GetId())
```

<a id="sym-763688"></a>

## TraceCollector::EndEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 161 · function

```
void TraceCollector::EndEventAtTime(const Key & key,double ms)
```

AST · строки 161–166

```
162 Если (ARCH_LIKELY(!Category::IsEnabled()))
163   Завершает вызов без значения
165 Вызывает _EndEventAtTime(key, ms, Category::GetId())
```

<a id="sym-763689"></a>

## TraceCollector::MarkerEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 174 · function

```
TimeStamp TraceCollector::MarkerEvent(const Key & key)
```

AST · строки 174–179

```
175 Если (ARCH_LIKELY(!Category::IsEnabled()))
176   Возвращает 0
178 Возвращает _MarkerEvent(key, Category::GetId())
```

<a id="sym-763690"></a>

## TraceCollector::MarkerEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 187 · function

```
void TraceCollector::MarkerEventAtTime(const Key & key,double ms)
```

AST · строки 187–192

```
188 Если (ARCH_LIKELY(!Category::IsEnabled()))
189   Завершает вызов без значения
191 Вызывает _MarkerEventAtTime(key, ms, Category::GetId())
```

<a id="sym-763691"></a>

## TraceCollector::BeginScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 200 · function

```
void TraceCollector::BeginScope(const TraceKey & _key)
```

AST · строки 200–205

```
201 Если (ARCH_LIKELY(!Category::IsEnabled()))
202   Завершает вызов без значения
204 Вызывает _BeginScope(_key, Category::GetId())
```

<a id="sym-763692"></a>

## TraceCollector::BeginScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 213 · function

```
void TraceCollector::BeginScope(const TraceKey & key,Args &&...args)
```

AST · строки 213–224

```
215 Операция — static_assert( sizeof...(Args) %2 == 0, "Data arguments must come in pairs");
218 Если (ARCH_LIKELY(!Category::IsEnabled()))
219   Завершает вызов без значения
221 Объявляет — _PerThreadData *threadData = _GetThreadData();
222 Вызывает threadData->BeginScope(key, Category::GetId())
223 Вызывает _StoreDataRec(threadData, Category::GetId(), std::forward<Args>(args)...)
```

<a id="sym-763693"></a>

## TraceCollector::BeginScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 231 · function

```
void TraceCollector::BeginScope(const TraceKey & key,Args &&...args)
```

AST · строки 231–239

```
232 Операция — static_assert( sizeof...(Args) %2 == 0, "Data arguments must come in pairs");
237 Вызывает BeginScope<DefaultCategory>(key, std::forward<Args>(args)...)
```

<a id="sym-763694"></a>

## TraceCollector::EndScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 246 · function

```
void TraceCollector::EndScope(const TraceKey & key)
```

AST · строки 246–251

```
247 Если (ARCH_LIKELY(!Category::IsEnabled()))
248   Завершает вызов без значения
250 Вызывает _EndScope(key, Category::GetId())
```

<a id="sym-763695"></a>

## TraceCollector::Scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 261 · prototype

```
TRACE_API void TraceCollector::Scope(const TraceKey & key,TimeStamp start,TimeStamp stop)
```

[Разбор связанной реализации](symbols-0764.md#sym-763696)

<a id="sym-763696"></a>

## TraceCollector::Scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 270 · function

```
void TraceCollector::Scope(const TraceKey & key,TimeStamp start,TimeStamp stop)
```

AST · строки 270–276

```
271 Если (ARCH_LIKELY(!Category::IsEnabled()))
272   Завершает вызов без значения
273 Объявляет — _PerThreadData *threadData = _GetThreadData();
274 Вызывает threadData->EmplaceEvent( TraceEvent::Timespan, key, start, stop, Category::GetId())
```

<a id="sym-763697"></a>

## TraceCollector::ScopeArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 282 · function

```
void TraceCollector::ScopeArgs(Args &&...args)
```

AST · строки 282–291

```
283 Операция — static_assert( sizeof...(Args) %2 == 0, "Data arguments must come in pairs");
286 Если (ARCH_LIKELY(!Category::IsEnabled()))
287   Завершает вызов без значения
289 Объявляет — _PerThreadData *threadData = _GetThreadData();
290 Вызывает _StoreDataRec(threadData, Category::GetId(), std::forward<Args>(args)...)
```

<a id="sym-763698"></a>

## TraceCollector::ScopeArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 300 · function

```
void TraceCollector::ScopeArgs(Args &&...args)
```

AST · строки 300–305

```
301 Операция — static_assert( sizeof...(Args) %2 == 0, "Data arguments must come in pairs");
304 Вызывает ScopeArgs<DefaultCategory>(std::forward<Args>(args)...)
```

<a id="sym-763699"></a>

## TraceCollector::MarkerEventStatic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 315 · function

```
void TraceCollector::MarkerEventStatic(const TraceKey & key)
```

AST · строки 315–322

```
316 Если (ARCH_LIKELY(!Category::IsEnabled()))
317   Завершает вызов без значения
319 Объявляет — _PerThreadData *threadData = _GetThreadData();
320 Вызывает threadData->EmplaceEvent( TraceEvent::Marker, key, Category::GetId())
```

<a id="sym-763700"></a>

## TraceCollector::StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 329 · function

```
void TraceCollector::StoreData(const TraceKey & key,const T & value)
```

AST · строки 329–333

```
330 Если (ARCH_UNLIKELY(Category::IsEnabled()))
331   Вызывает _StoreData(_GetThreadData(), key, Category::GetId(), value)
```

<a id="sym-763701"></a>

## TraceCollector::RecordCounterDelta

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 337 · function

```
void TraceCollector::RecordCounterDelta(const TraceKey & key,double delta)
```

AST · строки 337–345

```
340 Если (ARCH_UNLIKELY(Category::IsEnabled()))
341   Объявляет — _PerThreadData *threadData = _GetThreadData();
342   Вызывает threadData->EmplaceEvent( TraceEvent::CounterDelta, key, delta, Category::GetId())
```

<a id="sym-763702"></a>

## TraceCollector::RecordCounterDelta

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 349 · function

```
void TraceCollector::RecordCounterDelta(const Key & key,double delta)
```

AST · строки 349–354

```
350 Если (ARCH_UNLIKELY(Category::IsEnabled()))
351   Объявляет — _PerThreadData *threadData = _GetThreadData();
352   Вызывает threadData->CounterDelta(key, delta, Category::GetId())
```

<a id="sym-763703"></a>

## TraceCollector::RecordCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 358 · function

```
void TraceCollector::RecordCounterValue(const TraceKey & key,double value)
```

AST · строки 358–365

```
360 Если (ARCH_UNLIKELY(Category::IsEnabled()))
361   Объявляет — _PerThreadData *threadData = _GetThreadData();
362   Вызывает threadData->EmplaceEvent( TraceEvent::CounterValue, key, value, Category::GetId())
```

<a id="sym-763704"></a>

## TraceCollector::RecordCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 370 · function

```
void TraceCollector::RecordCounterValue(const Key & key,double value)
```

AST · строки 370–376

```
372 Если (ARCH_UNLIKELY(Category::IsEnabled()))
373   Объявляет — _PerThreadData *threadData = _GetThreadData();
374   Вызывает threadData->CounterValue(key, value, Category::GetId())
```

<a id="sym-763705"></a>

## TraceCollector::GetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 381 · function

```
const std::string & TraceCollector::GetLabel()
```

Границы Ctags · строки 381–383

```
382 Возвращает _label
```

<a id="sym-763706"></a>

## TraceCollector::CreateCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 389 · prototype

```
TRACE_API void TraceCollector::CreateCollection()
```

Комментарий исходника

```
Produces a TraceCollection from all the events that recorded in the
collector and issues a TraceCollectionAvailable notice. Note that
creating a collection restarts tracing, i.e. events contained in this
collection will not be present in subsequent collections.
```

<a id="sym-763707"></a>

## TraceCollector::TraceCollector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 393 · prototype

```
TraceCollector::TraceCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-763708"></a>

## TraceCollector::_GetThreadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 401 · prototype

```
TRACE_API _PerThreadData * TraceCollector::_GetThreadData()
```

Комментарий исходника

```
Return a pointer to existing per-thread data or create one if none
exists.
```

<a id="sym-763709"></a>

## TraceCollector::_BeginEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 403 · prototype

```
TRACE_API TimeStamp TraceCollector::_BeginEvent(const Key & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763710"></a>

## TraceCollector::_BeginEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 405 · prototype

```
TRACE_API void TraceCollector::_BeginEventAtTime(const Key & key,double ms,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763711"></a>

## TraceCollector::_EndEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 408 · prototype

```
TRACE_API TimeStamp TraceCollector::_EndEvent(const Key & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763712"></a>

## TraceCollector::_EndEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 410 · prototype

```
TRACE_API void TraceCollector::_EndEventAtTime(const Key & key,double ms,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763713"></a>

## TraceCollector::_MarkerEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 413 · prototype

```
TRACE_API TimeStamp TraceCollector::_MarkerEvent(const Key & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763714"></a>

## TraceCollector::_MarkerEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 415 · prototype

```
TRACE_API void TraceCollector::_MarkerEventAtTime(const Key & key,double ms,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763715"></a>

## TraceCollector::_BeginScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 420 · function

```
void TraceCollector::_BeginScope(const TraceKey & key,TraceCategoryId cat)
```

AST · строки 420–425

```
423 Объявляет — _PerThreadData *threadData = _GetThreadData();
424 Вызывает threadData->BeginScope(key, cat)
```

<a id="sym-763716"></a>

## TraceCollector::_EndScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 429 · prototype

```
TRACE_API void TraceCollector::_EndScope(const TraceKey & key,TraceCategoryId cat)
```

Комментарий исходника

```
This is the fast execution path called from the TRACE_FUNCTION
and TRACE_SCOPE macros
```

<a id="sym-763717"></a>

## TraceCollector::_MeasureScopeOverhead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 431 · prototype

```
TRACE_API void TraceCollector::_MeasureScopeOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-763718"></a>

## TraceCollector::_PyTracingCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 435 · prototype

```
void TraceCollector::_PyTracingCallback(const TfPyTraceInfo & info)
```

Комментарий исходника

```
Callback function registered as a python tracing function.
```

<a id="sym-763719"></a>

## TraceCollector::_StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 443 · function

```
void TraceCollector::_StoreData(_PerThreadData * threadData,const TraceKey & key,TraceCategoryId cat,const T & value)
```

Передаёт управление threadData->StoreData с аргументами key, value, cat. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает threadData->StoreData(key, value, cat)
```

<a id="sym-763720"></a>

## TraceCollector::_StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 453 · function

```
void TraceCollector::_StoreData(_PerThreadData * threadData,const TraceKey & key,TraceCategoryId cat,const T & value)
```

Передаёт управление threadData->StoreLargeData с аргументами key, value, cat. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает threadData->StoreLargeData(key, value, cat)
```

<a id="sym-763721"></a>

## TraceCollector::_StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 459 · function

```
void TraceCollector::_StoreData(_PerThreadData * threadData,const TraceKey & key,TraceCategoryId cat,const char * value)
```

Передаёт управление threadData->StoreLargeData с аргументами key, value, cat. Сам вызов записан как отдельная инструкция.

AST · строки 459–465

```
464 Вызывает threadData->StoreLargeData(key, value, cat)
```

<a id="sym-763722"></a>

## TraceCollector::_StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 468 · function

```
void TraceCollector::_StoreData(_PerThreadData * threadData,const TraceKey & key,TraceCategoryId cat,const std::string & value)
```

AST · строки 468–474

```
473 Вызывает threadData->StoreLargeData(key, value.c_str(), cat)
```

<a id="sym-763723"></a>

## TraceCollector::_StoreDataRec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 478 · function

```
void TraceCollector::_StoreDataRec(_PerThreadData * threadData,TraceCategoryId cat,K && key,const T & value,Args &&...args)
```

AST · строки 478–483

```
481 Вызывает _StoreData(threadData, std::forward<K>(key), cat, value)
482 Вызывает _StoreDataRec(threadData, cat, std::forward<Args>(args)...)
```

<a id="sym-763724"></a>

## TraceCollector::_StoreDataRec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 486 · function

```
void TraceCollector::_StoreDataRec(_PerThreadData * threadData,TraceCategoryId cat)
```

AST · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-763725"></a>

## TraceCollector::_PerThreadData::_PerThreadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 495 · prototype

```
TraceCollector::_PerThreadData::_PerThreadData()
```

Реализация для этой записи пока не установлена.

<a id="sym-763726"></a>

## TraceCollector::_PerThreadData::~_PerThreadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 496 · prototype

```
TraceCollector::_PerThreadData::~_PerThreadData()
```

Реализация для этой записи пока не установлена.

<a id="sym-763727"></a>

## TraceCollector::_PerThreadData::GetThreadId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 498 · function

```
const TraceThreadId & TraceCollector::_PerThreadData::GetThreadId() const
```

Границы Ctags · строки 498–500

```
499 Возвращает _threadIndex
```

<a id="sym-763728"></a>

## TraceCollector::_PerThreadData::BeginEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 501 · prototype

```
TimeStamp TraceCollector::_PerThreadData::BeginEvent(const Key & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763729"></a>

## TraceCollector::_PerThreadData::EndEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 502 · prototype

```
TimeStamp TraceCollector::_PerThreadData::EndEvent(const Key & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763730"></a>

## TraceCollector::_PerThreadData::MarkerEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 503 · prototype

```
TimeStamp TraceCollector::_PerThreadData::MarkerEvent(const Key & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763731"></a>

## TraceCollector::_PerThreadData::BeginEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 506 · prototype

```
void TraceCollector::_PerThreadData::BeginEventAtTime(const Key & key,double ms,TraceCategoryId cat)
```

Комментарий исходника

```
Debug Methods
```

<a id="sym-763732"></a>

## TraceCollector::_PerThreadData::EndEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 508 · prototype

```
void TraceCollector::_PerThreadData::EndEventAtTime(const Key & key,double ms,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763733"></a>

## TraceCollector::_PerThreadData::MarkerEventAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 509 · prototype

```
void TraceCollector::_PerThreadData::MarkerEventAtTime(const Key & key,double ms,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763734"></a>

## TraceCollector::_PerThreadData::BeginScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 511 · function

```
void TraceCollector::_PerThreadData::BeginScope(const TraceKey & key,TraceCategoryId cat)
```

AST · строки 511–514

```
512 Объявляет — AtomicRef lock(_writing);
513 Вызывает _BeginScope(key, cat)
```

<a id="sym-763735"></a>

## TraceCollector::_PerThreadData::EndScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 516 · function

```
void TraceCollector::_PerThreadData::EndScope(const TraceKey & key,TraceCategoryId cat)
```

AST · строки 516–519

```
517 Объявляет — AtomicRef lock(_writing);
518 Вызывает _EndScope(key, cat)
```

<a id="sym-763736"></a>

## TraceCollector::_PerThreadData::CounterDelta

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 521 · prototype

```
TRACE_API void TraceCollector::_PerThreadData::CounterDelta(const Key &,double value,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763737"></a>

## TraceCollector::_PerThreadData::CounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 524 · prototype

```
TRACE_API void TraceCollector::_PerThreadData::CounterValue(const Key &,double value,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763738"></a>

## TraceCollector::_PerThreadData::StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 528 · function

```
void TraceCollector::_PerThreadData::StoreData(const TraceKey & key,const T & data,TraceCategoryId cat)
```

AST · строки 528–533

```
530 Объявляет — AtomicRef lock(_writing);
531 Вызывает _events.load(std::memory_order_acquire)->EmplaceBack( TraceEvent::Data, key, data, cat)
```

<a id="sym-763739"></a>

## TraceCollector::_PerThreadData::StoreLargeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 536 · function

```
void TraceCollector::_PerThreadData::StoreLargeData(const TraceKey & key,const T & data,TraceCategoryId cat)
```

AST · строки 536–542

```
538 Объявляет — AtomicRef lock(_writing);
539 Объявляет — EventList* events = _events.load(std::memory_order_acquire);
540 Объявляет — const auto* cached = events->StoreData(data);
541 Вызывает events->EmplaceBack(TraceEvent::Data, key, cached, cat)
```

<a id="sym-763740"></a>

## TraceCollector::_PerThreadData::EmplaceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 545 · function

```
void TraceCollector::_PerThreadData::EmplaceEvent(Args &&...args)
```

AST · строки 545–549

```
546 Объявляет — AtomicRef lock(_writing);
547 Вызывает _events.load(std::memory_order_acquire)->EmplaceBack( std::forward<Args>(args)...)
```

<a id="sym-763741"></a>

## TraceCollector::_PerThreadData::PushPyScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 552 · prototype

```
void TraceCollector::_PerThreadData::PushPyScope(const Key & key,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-763742"></a>

## TraceCollector::_PerThreadData::PopPyScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 553 · prototype

```
void TraceCollector::_PerThreadData::PopPyScope(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-763743"></a>

## TraceCollector::_PerThreadData::GetCollectionData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 558 · prototype

```
std::unique_ptr<EventList> TraceCollector::_PerThreadData::GetCollectionData()
```

Комментарий исходника

```
These methods can be called from threads at the same time as the
other methods.
```

<a id="sym-763744"></a>

## TraceCollector::_PerThreadData::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 559 · prototype

```
void TraceCollector::_PerThreadData::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-763745"></a>

## TraceCollector::_PerThreadData::_BeginScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 562 · function

```
void TraceCollector::_PerThreadData::_BeginScope(const TraceKey & key,TraceCategoryId cat)
```

AST · строки 562–565

```
563 Вызывает _events.load(std::memory_order_acquire)->EmplaceBack( TraceEvent::Begin, key, cat)
```

<a id="sym-763746"></a>

## TraceCollector::_PerThreadData::_EndScope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 567 · prototype

```
void TraceCollector::_PerThreadData::_EndScope(const TraceKey & key,TraceCategoryId cat)
```

Реализация для этой записи пока не установлена.

<a id="sym-763747"></a>

## TraceCollector::_PerThreadData::AtomicRef::AtomicRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 575 · function

```
TraceCollector::_PerThreadData::AtomicRef::AtomicRef(std::atomic<bool> & b)
```

AST · строки 575–577

```
575 Инициализирует — : _bool(b)
576 Вызывает _bool.store(true, std::memory_order_release)
```

<a id="sym-763748"></a>

## TraceCollector::_PerThreadData::AtomicRef::~AtomicRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 578 · function

```
TraceCollector::_PerThreadData::AtomicRef::~AtomicRef()
```

Передаёт управление _bool.store с аргументами false, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 578–580

```
579 Вызывает _bool.store(false, std::memory_order_release)
```

<a id="sym-763749"></a>

## TRACE_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/collector.h, строка 621 · prototype

```
TRACE_API_TEMPLATE_CLASS(TfSingleton<TraceCollector>)
```

[Одноимённые определения макроса](macros.md#macro-1874)

<a id="sym-763750"></a>

## TraceConcurrentList::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 52 · function

```
TraceConcurrentList::iterator::iterator()
```

AST · строки 52–52

```
52 Инициализирует — : _node(nullptr)
52 Пустое тело функции.
```

<a id="sym-763751"></a>

## TraceConcurrentList::iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 54 · function

```
pointer TraceConcurrentList::iterator::operator ->()
```

AST · строки 54–56

```
55 Возвращает _node ? &_node->value : nullptr
```

<a id="sym-763752"></a>

## TraceConcurrentList::iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 58 · function

```
reference TraceConcurrentList::iterator::operator *()
```

AST · строки 58–60

```
59 Возвращает _node->value
```

<a id="sym-763753"></a>

## TraceConcurrentList::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 62 · function

```
iterator & TraceConcurrentList::iterator::operator ++()
```

Границы Ctags · строки 62–65

```
63 Записывает в _node значение _node->next
64 Возвращает *this
```

<a id="sym-763754"></a>

## TraceConcurrentList::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 67 · function

```
iterator TraceConcurrentList::iterator::operator ++(int)
```

AST · строки 67–71

```
68 Объявляет — iterator result(*this);
69 Записывает в _node значение _node->next
70 Возвращает result
```

<a id="sym-763755"></a>

## TraceConcurrentList::iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 73 · function

```
bool TraceConcurrentList::iterator::operator !=(const iterator & other) const
```

Результат определяет оператор != для левого операнда _node и правого операнда other._node.

AST · строки 73–75

```
74 Возвращает _node != other._node
```

<a id="sym-763756"></a>

## TraceConcurrentList::iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 77 · function

```
bool TraceConcurrentList::iterator::operator ==(const iterator & other) const
```

Результат определяет оператор == для левого операнда _node и правого операнда other._node.

AST · строки 77–79

```
78 Возвращает _node == other._node
```

<a id="sym-763757"></a>

## TraceConcurrentList::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 82 · function

```
TraceConcurrentList::iterator::iterator(Node * node)
```

AST · строки 82–82

```
82 Инициализирует — : _node(node)
82 Пустое тело функции.
```

<a id="sym-763758"></a>

## TraceConcurrentList::TraceConcurrentList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 88 · function

```
TraceConcurrentList::TraceConcurrentList()
```

AST · строки 88–88

```
88 Инициализирует — : _head(nullptr)
88 Пустое тело функции.
```

<a id="sym-763759"></a>

## TraceConcurrentList::~TraceConcurrentList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 91 · function

```
TraceConcurrentList::~TraceConcurrentList()
```

AST · строки 91–100

```
93 Объявляет — Node* curNode = _head.load(std::memory_order_acquire);
94 Цикл с условием — while (curNode)
95   Объявляет — Node* nodeToDelete = curNode;
96   Записывает в curNode значение curNode->next
97   Вызывает nodeToDelete->~Node()
98   Вызывает _alloc.deallocate(nodeToDelete, 1)
```

<a id="sym-763760"></a>

## TraceConcurrentList::TraceConcurrentList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 103 · prototype

```
TraceConcurrentList::TraceConcurrentList(const TraceConcurrentList &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763761"></a>

## TraceConcurrentList::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 104 · prototype

```
TraceConcurrentList & TraceConcurrentList::operator =(const TraceConcurrentList &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763762"></a>

## TraceConcurrentList::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 108 · function

```
iterator TraceConcurrentList::begin()
```

AST · строки 108–108

```
108 Возвращает iterator(_head.load(std::memory_order_acquire))
```

<a id="sym-763763"></a>

## TraceConcurrentList::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 109 · function

```
iterator TraceConcurrentList::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает iterator()
```

<a id="sym-763764"></a>

## TraceConcurrentList::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/concurrentList.h, строка 114 · function

```
iterator TraceConcurrentList::Insert()
```

AST · строки 114–123

```
115 Объявляет — Node* newNode = _alloc.allocate(1);
116 Операция — new(newNode) Node()
119 Тело цикла — do
120   Записывает в newNode->next значение _head.load(std::memory_order_relaxed)
119 Условие продолжения — (!_head.compare_exchange_weak(newNode->next, newNode))
122 Возвращает iterator(newNode)
```

<a id="sym-763765"></a>

## TraceCounterAccumulator::TraceCounterAccumulator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 42 · prototype

```
TraceCounterAccumulator::TraceCounterAccumulator()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763766"></a>

## TraceCounterAccumulator::GetCounters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 45 · function

```
const CounterValuesMap & TraceCounterAccumulator::GetCounters() const
```

Границы Ctags · строки 45–47

```
46 Возвращает _counterValuesOverTime
```

<a id="sym-763767"></a>

## TraceCounterAccumulator::SetCurrentValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 50 · prototype

```
TRACE_API void TraceCounterAccumulator::SetCurrentValues(const CounterMap &)
```

Комментарий исходника

```
Sets the current value of the counters.
```

<a id="sym-763768"></a>

## TraceCounterAccumulator::GetCurrentValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 53 · function

```
const CounterMap & TraceCounterAccumulator::GetCurrentValues() const
```

Границы Ctags · строки 53–55

```
54 Возвращает _currentValues
```

<a id="sym-763769"></a>

## TraceCounterAccumulator::Update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 59 · prototype

```
TRACE_API void TraceCounterAccumulator::Update(const TraceCollection & collection)
```

Комментарий исходника

```
Reads events /p collection and updates the current values of the
counters.
```

<a id="sym-763770"></a>

## TraceCounterAccumulator::_AcceptsCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 63 · prototype

```
bool TraceCounterAccumulator::_AcceptsCategory(TraceCategoryId id)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763771"></a>

## TraceCounterAccumulator::OnBeginCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 67 · prototype

```
void TraceCounterAccumulator::OnBeginCollection()
```

Комментарий исходника

```
TraceCollection::Visitor Interface
```

<a id="sym-763772"></a>

## TraceCounterAccumulator::OnEndCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 68 · prototype

```
void TraceCounterAccumulator::OnEndCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-763773"></a>

## TraceCounterAccumulator::OnBeginThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 69 · prototype

```
void TraceCounterAccumulator::OnBeginThread(const TraceThreadId &)
```

Реализация для этой записи пока не установлена.

<a id="sym-763774"></a>

## TraceCounterAccumulator::OnEndThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 70 · prototype

```
void TraceCounterAccumulator::OnEndThread(const TraceThreadId &)
```

Реализация для этой записи пока не установлена.

<a id="sym-763775"></a>

## TraceCounterAccumulator::AcceptsCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 71 · prototype

```
bool TraceCounterAccumulator::AcceptsCategory(TraceCategoryId)
```

Реализация для этой записи пока не установлена.

<a id="sym-763776"></a>

## TraceCounterAccumulator::OnEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/counterAccumulator.h, строка 72 · prototype

```
void TraceCounterAccumulator::OnEvent(const TraceThreadId &,const TfToken &,const TraceEvent &)
```

Реализация для этой записи пока не установлена.

<a id="sym-763777"></a>

## TraceDataBuffer::TraceDataBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 40 · function

```
TraceDataBuffer::TraceDataBuffer(size_t allocSize=DefaultAllocSize)
```

AST · строки 40–40

```
40 Инициализирует — : _alloc(allocSize)
40 Пустое тело функции.
```

<a id="sym-763778"></a>

## TraceDataBuffer::StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 45 · function

```
const T * TraceDataBuffer::StoreData(const T & value)
```

AST · строки 45–52

```
47 Операция — static_assert(std::is_copy_constructible<T>::value, "Must by copy constructible");
49 Операция — static_assert(std::is_trivially_destructible<T>::value, "No destructors will be called");
51 Возвращает new(_alloc.Allocate(alignof(T), sizeof(T))) T(value)
```

<a id="sym-763779"></a>

## TraceDataBuffer::StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 56 · function

```
const char * TraceDataBuffer::StoreData(const char * str)
```

AST · строки 56–62

```
57 Объявляет — const size_t strLen = std::strlen(str) + 1;
58 Объявляет — void* mem = _alloc.Allocate(alignof(char), strLen);
59 Объявляет — char* cstr = reinterpret_cast<char*>(mem);
60 Вызывает std::memcpy(cstr, str, strLen)
61 Возвращает cstr
```

<a id="sym-763780"></a>

## TraceDataBuffer::Allocator::Allocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 69 · function

```
TraceDataBuffer::Allocator::Allocator(size_t blockSize)
```

AST · строки 69–70

```
70 Инициализирует — : _desiredBlockSize(blockSize)
70 Пустое тело функции.
```

<a id="sym-763781"></a>

## TraceDataBuffer::Allocator::Allocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 71 · prototype

```
TraceDataBuffer::Allocator::Allocator(Allocator &&)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763782"></a>

## TraceDataBuffer::Allocator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 72 · prototype

```
Allocator & TraceDataBuffer::Allocator::operator =(Allocator &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-763783"></a>

## TraceDataBuffer::Allocator::Allocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 74 · prototype

```
TraceDataBuffer::Allocator::Allocator(const Allocator &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763784"></a>

## TraceDataBuffer::Allocator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 75 · prototype

```
Allocator & TraceDataBuffer::Allocator::operator =(const Allocator &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763785"></a>

## TraceDataBuffer::Allocator::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 77 · function

```
void * TraceDataBuffer::Allocator::Allocate(const size_t align,const size_t size)
```

AST · строки 77–87

```
78 Объявляет — Byte* alignedNext = AlignPointer(_next, align);
79 Объявляет — Byte* end = alignedNext + size;
80 Если (ARCH_UNLIKELY(end > _blockEnd))
81   Вызывает AllocateBlock(align, size)
82   Записывает в alignedNext значение AlignPointer(_next, align)
83   Записывает в end значение _next + size
85 Записывает в _next значение end
86 Возвращает alignedNext
```

<a id="sym-763786"></a>

## TraceDataBuffer::Allocator::AlignPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 92 · function

```
Byte * TraceDataBuffer::Allocator::AlignPointer(Byte * ptr,const size_t align)
```

AST · строки 92–96

```
93 Объявляет — const size_t alignMask = align - 1;
94 Возвращает reinterpret_cast<Byte*>( reinterpret_cast<uintptr_t>(ptr + alignMask) & ~alignMask)
```

<a id="sym-763787"></a>

## TraceDataBuffer::Allocator::AllocateBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dataBuffer.h, строка 98 · prototype

```
TRACE_API void TraceDataBuffer::Allocator::AllocateBlock(const size_t align,const size_t desiredSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-763788"></a>

## TraceDynamicKey::TraceDynamicKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 28 · function

```
TraceDynamicKey::TraceDynamicKey(TfToken name)
```

AST · строки 28–30

```
28 Инициализирует — : _key(std::move(name))
29 Записывает в _data._name значение _key.GetText()
```

<a id="sym-763789"></a>

## TraceDynamicKey::TraceDynamicKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 33 · function

```
TraceDynamicKey::TraceDynamicKey(const std::string & name)
```

AST · строки 33–35

```
33 Инициализирует — : _key(name)
34 Записывает в _data._name значение _key.GetText()
```

<a id="sym-763790"></a>

## TraceDynamicKey::TraceDynamicKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 38 · function

```
TraceDynamicKey::TraceDynamicKey(const char * name)
```

AST · строки 38–40

```
38 Инициализирует — : _key(name)
39 Записывает в _data._name значение _key.GetText()
```

<a id="sym-763791"></a>

## TraceDynamicKey::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 43 · function

```
bool TraceDynamicKey::operator ==(const TraceDynamicKey & other) const
```

Результат определяет оператор == для левого операнда _key и правого операнда other._key.

AST · строки 43–45

```
44 Возвращает _key == other._key
```

<a id="sym-763792"></a>

## TraceDynamicKey::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 48 · function

```
size_t TraceDynamicKey::Hash() const
```

Возвращает результат _key.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает _key.Hash()
```

<a id="sym-763793"></a>

## TraceDynamicKey::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 55 · function

```
size_t TraceDynamicKey::HashFunctor::operator ()(const TraceDynamicKey & key) const
```

Возвращает результат key.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает key.Hash()
```

<a id="sym-763794"></a>

## TraceDynamicKey::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/dynamicKey.h, строка 61 · function

```
const TraceStaticKeyData & TraceDynamicKey::GetData() const
```

Границы Ctags · строки 61–61

```
61 Возвращает _data
```

<a id="sym-763795"></a>

## TraceEvent::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 71 · function

```
const Key & TraceEvent::GetKey() const
```

Границы Ctags · строки 71–71

```
71 Возвращает _key
```

<a id="sym-763796"></a>

## TraceEvent::GetTimeStamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 74 · prototype

```
TRACE_API TimeStamp TraceEvent::GetTimeStamp() const
```

Комментарий исходника

```
Return the time stamp associated with this event.
```

<a id="sym-763797"></a>

## TraceEvent::GetCounterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 77 · prototype

```
TRACE_API double TraceEvent::GetCounterValue() const
```

Комментарий исходника

```
Return the counter value associated with this event.
```

<a id="sym-763798"></a>

## TraceEvent::GetCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 80 · function

```
TraceCategoryId TraceEvent::GetCategory() const
```

AST · строки 80–80

```
80 Возвращает _category
```

<a id="sym-763799"></a>

## TraceEvent::GetStartTimeStamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 83 · prototype

```
TRACE_API TimeStamp TraceEvent::GetStartTimeStamp() const
```

Комментарий исходника

```
Returns the start time of a timespan event.
```

<a id="sym-763800"></a>

## TraceEvent::GetEndTimeStamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 86 · prototype

```
TRACE_API TimeStamp TraceEvent::GetEndTimeStamp() const
```

Комментарий исходника

```
Returns the end time of a timespan event.
```

<a id="sym-763801"></a>

## TraceEvent::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 89 · prototype

```
TRACE_API TraceEventData TraceEvent::GetData() const
```

Комментарий исходника

```
Returns the data stored in a data event.
```

<a id="sym-763802"></a>

## TraceEvent::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 92 · prototype

```
TRACE_API EventType TraceEvent::GetType() const
```

Комментарий исходника

```
Returns the type of the event.
```

<a id="sym-763803"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 99 · function

```
TraceEvent::TraceEvent(BeginTag,const Key & key,TraceCategoryId cat)
```

AST · строки 99–104

```
99 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::Begin), _time(ArchGetTickTime())
103 Пустое тело функции.
```

<a id="sym-763804"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 107 · function

```
TraceEvent::TraceEvent(BeginTag,const Key & key,TimeStamp ts,TraceCategoryId cat)
```

AST · строки 107–115

```
110 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::Begin), _time(ts)
114 Пустое тело функции.
```

<a id="sym-763805"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 119 · function

```
TraceEvent::TraceEvent(EndTag,const Key & key,TraceCategoryId cat)
```

AST · строки 119–124

```
119 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::End), _time(ArchGetTickTime())
123 Пустое тело функции.
```

<a id="sym-763806"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 127 · function

```
TraceEvent::TraceEvent(EndTag,const Key & key,TimeStamp ts,TraceCategoryId cat)
```

AST · строки 127–135

```
130 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::End), _time(ts)
134 Пустое тело функции.
```

<a id="sym-763807"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 138 · function

```
TraceEvent::TraceEvent(TimespanTag,const Key & key,TimeStamp startTime,TimeStamp endTime,TraceCategoryId cat)
```

AST · строки 138–147

```
141 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::Timespan), _time(endTime)
146 Операция — new (&_payload) TimeStamp(startTime)
```

<a id="sym-763808"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 151 · function

```
TraceEvent::TraceEvent(MarkerTag,const Key & key,TraceCategoryId cat)
```

AST · строки 151–156

```
151 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::Marker), _time(ArchGetTickTime())
155 Пустое тело функции.
```

<a id="sym-763809"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 159 · function

```
TraceEvent::TraceEvent(MarkerTag,const Key & key,TimeStamp ts,TraceCategoryId cat)
```

AST · строки 159–167

```
162 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::Marker), _time(ts)
166 Пустое тело функции.
```

<a id="sym-763810"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 170 · function

```
TraceEvent::TraceEvent(CounterDeltaTag,const Key & key,double value,TraceCategoryId cat)
```

AST · строки 170–179

```
173 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::CounterDelta), _time(ArchGetTickTime())
178 Операция — new (&_payload) double(value)
```

<a id="sym-763811"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 182 · function

```
TraceEvent::TraceEvent(CounterValueTag,const Key & key,double value,TraceCategoryId cat)
```

AST · строки 182–191

```
185 Инициализирует — : _key(key), _category(cat), _type(_InternalEventType::CounterValue), _time(ArchGetTickTime())
190 Операция — new (&_payload) double(value)
```

<a id="sym-763812"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 195 · function

```
TraceEvent::TraceEvent(DataTag,const Key & key,bool data,TraceCategoryId cat)
```

AST · строки 195–202

```
195 Инициализирует — : _key(key), _category(cat), _dataType(DataType::Boolean), _type(_InternalEventType::ScopeData), _time(ArchGetTickTime())
201 Операция — new (&_payload) bool(data)
```

<a id="sym-763813"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 204 · function

```
TraceEvent::TraceEvent(DataTag,const Key & key,int data,TraceCategoryId cat)
```

AST · строки 204–211

```
204 Инициализирует — : _key(key), _category(cat), _dataType(DataType::Int), _type(_InternalEventType::ScopeData), _time(ArchGetTickTime())
210 Операция — new (&_payload) int64_t(data)
```

<a id="sym-763814"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 213 · function

```
TraceEvent::TraceEvent(DataTag,const Key & key,int64_t data,TraceCategoryId cat)
```

AST · строки 213–220

```
213 Инициализирует — : _key(key), _category(cat), _dataType(DataType::Int), _type(_InternalEventType::ScopeData), _time(ArchGetTickTime())
219 Операция — new (&_payload) int64_t(data)
```

<a id="sym-763815"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 222 · function

```
TraceEvent::TraceEvent(DataTag,const Key & key,uint64_t data,TraceCategoryId cat)
```

AST · строки 222–229

```
222 Инициализирует — : _key(key), _category(cat), _dataType(DataType::UInt), _type(_InternalEventType::ScopeData), _time(ArchGetTickTime())
228 Операция — new (&_payload) uint64_t(data)
```

<a id="sym-763816"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 231 · function

```
TraceEvent::TraceEvent(DataTag,const Key & key,double data,TraceCategoryId cat)
```

AST · строки 231–238

```
231 Инициализирует — : _key(key), _category(cat), _dataType(DataType::Float), _type(_InternalEventType::ScopeData), _time(ArchGetTickTime())
237 Операция — new (&_payload) double(data)
```

<a id="sym-763817"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 240 · function

```
TraceEvent::TraceEvent(DataTag,const Key & key,const char * data,TraceCategoryId cat)
```

AST с фрагментами · строки 240–247

```
240 Инициализирует — : _key(key), _category(cat), _dataType(DataType::String), _type(_InternalEventType::ScopeDataLarge), _time(ArchGetTickTime())
246 Операция — new (&_payload) const char*(data)
```

<a id="sym-763818"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 251 · prototype

```
TraceEvent::TraceEvent(const TraceEvent &)
```

Явное объявление · строки 251–251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763819"></a>

## TraceEvent::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 252 · prototype

```
TraceEvent & TraceEvent::operator =(const TraceEvent &)
```

Явное объявление · строки 252–252

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763820"></a>

## TraceEvent::TraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 254 · prototype

```
TraceEvent::TraceEvent(TraceEvent &&)
```

Явное объявление · строки 254–254

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763821"></a>

## TraceEvent::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 255 · prototype

```
TraceEvent & TraceEvent::operator =(TraceEvent &&)
```

Явное объявление · строки 255–255

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-763822"></a>

## TraceEvent::SetTimeStamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/event.h, строка 260 · function

```
void TraceEvent::SetTimeStamp(TimeStamp time)
```

Выполняет присваивание _time из time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–260

```
260 Записывает в _time значение time
```

<a id="sym-763823"></a>

## TraceEventContainer::_Node::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 38 · prototype

```
_Node * TraceEventContainer::_Node::New(size_t capacity)
```

Комментарий исходника

```
Allocate a new node that is able to hold capacity events.
```

<a id="sym-763824"></a>

## TraceEventContainer::_Node::DestroyList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 42 · prototype

```
void TraceEventContainer::_Node::DestroyList(_Node * head)
```

Комментарий исходника

```
Destroys the list starting at head, which must be the first node
in its list.
```

<a id="sym-763825"></a>

## TraceEventContainer::_Node::Join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 45 · prototype

```
void TraceEventContainer::_Node::Join(_Node * lhs,_Node * rhs)
```

Комментарий исходника

```
Join the last and first nodes of two lists to form a new list.
```

<a id="sym-763826"></a>

## TraceEventContainer::_Node::IsFull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 48 · function

```
bool TraceEventContainer::_Node::IsFull() const
```

Результат определяет оператор == для левого операнда _end и правого операнда _sentinel.

AST · строки 48–48

```
48 Возвращает _end == _sentinel
```

<a id="sym-763827"></a>

## TraceEventContainer::_Node::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 50 · function

```
const_iterator TraceEventContainer::_Node::begin() const
```

AST · строки 50–54

```
51 Объявляет — const char *p = reinterpret_cast<const char *>(this);
52 Обновляет p операцией += с sizeof(_Node)
53 Возвращает reinterpret_cast<const TraceEvent *>(p)
```

<a id="sym-763828"></a>

## TraceEventContainer::_Node::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 56 · function

```
const_iterator TraceEventContainer::_Node::end() const
```

AST · строки 56–58

```
57 Возвращает _end
```

<a id="sym-763829"></a>

## TraceEventContainer::_Node::GetPrevNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 60 · function

```
_Node * TraceEventContainer::_Node::GetPrevNode()
```

AST · строки 60–62

```
61 Возвращает _prev
```

<a id="sym-763830"></a>

## TraceEventContainer::_Node::GetPrevNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 64 · function

```
const _Node * TraceEventContainer::_Node::GetPrevNode() const
```

AST · строки 64–66

```
65 Возвращает _prev
```

<a id="sym-763831"></a>

## TraceEventContainer::_Node::GetNextNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 68 · function

```
_Node * TraceEventContainer::_Node::GetNextNode()
```

AST · строки 68–70

```
69 Возвращает _next
```

<a id="sym-763832"></a>

## TraceEventContainer::_Node::GetNextNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 72 · function

```
const _Node * TraceEventContainer::_Node::GetNextNode() const
```

AST · строки 72–74

```
73 Возвращает _next
```

<a id="sym-763833"></a>

## TraceEventContainer::_Node::ClaimEventEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 76 · function

```
void TraceEventContainer::_Node::ClaimEventEntry()
```

AST · строки 76–78

```
77 Операция — ++_end
```

<a id="sym-763834"></a>

## TraceEventContainer::_Node::Unlink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 81 · prototype

```
void TraceEventContainer::_Node::Unlink()
```

Комментарий исходника

```
Remove this node from the linked list to which it belongs.
```

<a id="sym-763835"></a>

## TraceEventContainer::_Node::_Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 84 · prototype

```
TraceEventContainer::_Node::_Node(TraceEvent * end,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-763836"></a>

## TraceEventContainer::_Node::~_Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 85 · prototype

```
TraceEventContainer::_Node::~_Node()
```

Реализация для этой записи пока не установлена.

<a id="sym-763837"></a>

## TraceEventContainer::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 114 · function

```
reference TraceEventContainer::const_iterator::operator *()
```

AST · строки 114–116

```
115 Возвращает *_event
```

<a id="sym-763838"></a>

## TraceEventContainer::const_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 118 · function

```
pointer TraceEventContainer::const_iterator::operator ->()
```

AST · строки 118–120

```
119 Возвращает _event
```

<a id="sym-763839"></a>

## TraceEventContainer::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 122 · function

```
bool TraceEventContainer::const_iterator::operator !=(const const_iterator & other) const
```

AST · строки 122–124

```
123 Возвращает !operator==(other)
```

<a id="sym-763840"></a>

## TraceEventContainer::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 126 · function

```
bool TraceEventContainer::const_iterator::operator ==(const const_iterator & other) const
```

Результат определяет оператор == для левого операнда _event и правого операнда other._event.

AST · строки 126–128

```
127 Возвращает _event == other._event
```

<a id="sym-763841"></a>

## TraceEventContainer::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 130 · function

```
const_iterator & TraceEventContainer::const_iterator::operator ++()
```

Границы Ctags · строки 130–133

```
131 Вызывает Advance()
132 Возвращает *this
```

<a id="sym-763842"></a>

## TraceEventContainer::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 135 · function

```
const_iterator TraceEventContainer::const_iterator::operator ++(int)
```

AST · строки 135–139

```
136 Объявляет — const_iterator result(*this);
137 Вызывает Advance()
138 Возвращает result
```

<a id="sym-763843"></a>

## TraceEventContainer::const_iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 141 · function

```
const_iterator & TraceEventContainer::const_iterator::operator --()
```

Границы Ctags · строки 141–144

```
142 Вызывает Reverse()
143 Возвращает *this
```

<a id="sym-763844"></a>

## TraceEventContainer::const_iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 146 · function

```
const_iterator TraceEventContainer::const_iterator::operator --(int)
```

AST · строки 146–150

```
147 Объявляет — const_iterator result(*this);
148 Вызывает Reverse()
149 Возвращает result
```

<a id="sym-763845"></a>

## TraceEventContainer::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 153 · function

```
TraceEventContainer::const_iterator::const_iterator(const _Node * node,const TraceEvent * event)
```

AST · строки 153–156

```
154 Инициализирует — : _node(node) , _event(event)
156 Пустое тело функции.
```

<a id="sym-763846"></a>

## TraceEventContainer::const_iterator::Advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 158 · function

```
void TraceEventContainer::const_iterator::Advance()
```

AST · строки 158–164

```
159 Операция — ++_event
160 Если (_event == _node->end() && _node->GetNextNode())
161   Записывает в _node значение _node->GetNextNode()
162   Записывает в _event значение _node->begin()
```

<a id="sym-763847"></a>

## TraceEventContainer::const_iterator::Reverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 166 · function

```
void TraceEventContainer::const_iterator::Reverse()
```

AST · строки 166–172

```
167 Если (_event == _node->begin())
168   Записывает в _node значение _node->GetPrevNode()
169   Записывает в _event значение _node->end()
171 Операция — --_event
```

<a id="sym-763848"></a>

## TraceEventContainer::TraceEventContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 183 · prototype

```
TraceEventContainer::TraceEventContainer()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-763849"></a>

## TraceEventContainer::TraceEventContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 186 · prototype

```
TraceEventContainer::TraceEventContainer(TraceEventContainer &&)
```

Комментарий исходника

```
Move Constructor.
```

<a id="sym-763850"></a>

## TraceEventContainer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 189 · prototype

```
TraceEventContainer & TraceEventContainer::operator =(TraceEventContainer &&)
```

Комментарий исходника

```
Move Assignment.
```

<a id="sym-763851"></a>

## TraceEventContainer::TraceEventContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 192 · prototype

```
TraceEventContainer::TraceEventContainer(const TraceEventContainer &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763852"></a>

## TraceEventContainer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 193 · prototype

```
TraceEventContainer & TraceEventContainer::operator =(const TraceEventContainer &)
```

Явное объявление · строки 193–193

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763853"></a>

## TraceEventContainer::~TraceEventContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 196 · prototype

```
TRACE_API TraceEventContainer::~TraceEventContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-763854"></a>

## TraceEventContainer::emplace_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 201 · function

```
TraceEvent & TraceEventContainer::emplace_back(Args &&...args)
```

Границы Ctags · строки 201–209

```
202 Объявляет — TraceEvent *event = new (_nextEvent++) TraceEvent(std::forward<Args>(args)...);
204 Вызывает _back->ClaimEventEntry()
205 Если (_back->IsFull())
206   Вызывает Allocate()
208 Возвращает *event
```

<a id="sym-763855"></a>

## TraceEventContainer::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 211 · function

```
const_iterator TraceEventContainer::begin() const
```

AST · строки 211–213

```
212 Возвращает const_iterator(_front, _front ? _front->begin() : nullptr)
```

<a id="sym-763856"></a>

## TraceEventContainer::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 215 · function

```
const_iterator TraceEventContainer::end() const
```

AST · строки 215–217

```
216 Возвращает const_iterator(_back, _back ? _back->end() : nullptr)
```

<a id="sym-763857"></a>

## TraceEventContainer::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 219 · function

```
const_reverse_iterator TraceEventContainer::rbegin() const
```

AST · строки 219–221

```
220 Возвращает const_reverse_iterator(end())
```

<a id="sym-763858"></a>

## TraceEventContainer::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 223 · function

```
const_reverse_iterator TraceEventContainer::rend() const
```

AST · строки 223–225

```
224 Возвращает const_reverse_iterator(begin())
```

<a id="sym-763859"></a>

## TraceEventContainer::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 227 · function

```
bool TraceEventContainer::empty() const
```

AST · строки 227–227

```
227 Возвращает begin() == end()
```

<a id="sym-763860"></a>

## TraceEventContainer::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 232 · prototype

```
TRACE_API void TraceEventContainer::Append(TraceEventContainer && other)
```

Комментарий исходника

```
Append the events in \p other to the end of this container. This takes
ownership of the events that were in \p other.
```

<a id="sym-763861"></a>

## TraceEventContainer::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventContainer.h, строка 236 · prototype

```
TRACE_API void TraceEventContainer::Allocate()
```

Комментарий исходника

```
Allocates a new block of memory for TraceEvent items.
```

<a id="sym-763862"></a>

## TraceEventData::TraceEventData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 31 · function

```
TraceEventData::TraceEventData()
```

AST · строки 31–31

```
31 Инициализирует — : _data(_NoData())
31 Пустое тело функции.
```

<a id="sym-763863"></a>

## TraceEventData::TraceEventData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 34 · function

```
TraceEventData::TraceEventData(bool b)
```

AST · строки 34–34

```
34 Инициализирует — : _data(b)
34 Пустое тело функции.
```

<a id="sym-763864"></a>

## TraceEventData::TraceEventData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 37 · function

```
TraceEventData::TraceEventData(int64_t i)
```

AST · строки 37–37

```
37 Инициализирует — : _data(i)
37 Пустое тело функции.
```

<a id="sym-763865"></a>

## TraceEventData::TraceEventData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 40 · function

```
TraceEventData::TraceEventData(uint64_t i)
```

AST · строки 40–40

```
40 Инициализирует — : _data(i)
40 Пустое тело функции.
```

<a id="sym-763866"></a>

## TraceEventData::TraceEventData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 43 · function

```
TraceEventData::TraceEventData(double d)
```

AST · строки 43–43

```
43 Инициализирует — : _data(d)
43 Пустое тело функции.
```

<a id="sym-763867"></a>

## TraceEventData::TraceEventData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 46 · function

```
TraceEventData::TraceEventData(const std::string & s)
```

AST · строки 46–46

```
46 Инициализирует — : _data(s)
46 Пустое тело функции.
```

<a id="sym-763868"></a>

## TraceEventData::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 49 · prototype

```
TRACE_API TraceEvent::DataType TraceEventData::GetType() const
```

Комментарий исходника

```
Returns the Type of the data stored.
```

<a id="sym-763869"></a>

## TraceEventData::GetInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 52 · prototype

```
TRACE_API const int64_t * TraceEventData::GetInt() const
```

Комментарий исходника

```
Returns a pointer to the data or nullptr if the type is not Int.
```

<a id="sym-763870"></a>

## TraceEventData::GetUInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 55 · prototype

```
TRACE_API const uint64_t * TraceEventData::GetUInt() const
```

Комментарий исходника

```
Returns a pointer to the data or nullptr if the type is not UInt.
```

<a id="sym-763871"></a>

## TraceEventData::GetFloat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 58 · prototype

```
TRACE_API const double * TraceEventData::GetFloat() const
```

Комментарий исходника

```
Returns a pointer to the data or nullptr if the type is not Float.
```

<a id="sym-763872"></a>

## TraceEventData::GetBool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 61 · prototype

```
TRACE_API const bool * TraceEventData::GetBool() const
```

Комментарий исходника

```
Returns a pointer to the data or nullptr if the type is not Bool.
```

<a id="sym-763873"></a>

## TraceEventData::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 64 · prototype

```
TRACE_API const std::string * TraceEventData::GetString() const
```

Комментарий исходника

```
Returns a pointer to the data or nullptr if the type is not String.
```

<a id="sym-763874"></a>

## TraceEventData::WriteJson

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventData.h, строка 67 · prototype

```
TRACE_API void TraceEventData::WriteJson(JsWriter &) const
```

Комментарий исходника

```
Writes a json representation of the data.
```

<a id="sym-763875"></a>

## TraceEventList::TraceEventList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 32 · prototype

```
TRACE_API TraceEventList::TraceEventList()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-763876"></a>

## TraceEventList::TraceEventList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 35 · prototype

```
TraceEventList::TraceEventList(TraceEventList &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-763877"></a>

## TraceEventList::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 38 · prototype

```
TraceEventList & TraceEventList::operator =(TraceEventList &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-763878"></a>

## TraceEventList::TraceEventList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 41 · prototype

```
TraceEventList::TraceEventList(const TraceEventList &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-763879"></a>

## TraceEventList::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 42 · prototype

```
TraceEventList & TraceEventList::operator =(const TraceEventList &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-763880"></a>

## TraceEventList::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 47 · function

```
const_iterator TraceEventList::begin() const
```

Возвращает результат _events.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает _events.begin()
```

<a id="sym-763881"></a>

## TraceEventList::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 48 · function

```
const_iterator TraceEventList::end() const
```

Возвращает результат _events.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает _events.end()
```

<a id="sym-763882"></a>

## TraceEventList::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 51 · function

```
const_reverse_iterator TraceEventList::rbegin() const
```

Возвращает результат _events.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает _events.rbegin()
```

<a id="sym-763883"></a>

## TraceEventList::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 52 · function

```
const_reverse_iterator TraceEventList::rend() const
```

Возвращает результат _events.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает _events.rend()
```

<a id="sym-763884"></a>

## TraceEventList::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 56 · function

```
bool TraceEventList::IsEmpty() const
```

Возвращает результат _events.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает _events.empty()
```

<a id="sym-763885"></a>

## TraceEventList::EmplaceBack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 61 · function

```
const TraceEvent & TraceEventList::EmplaceBack(Args &&...args)
```

Границы Ctags · строки 61–63

```
62 Возвращает _events.emplace_back(std::forward<Args>(args)...)
```

<a id="sym-763886"></a>

## TraceEventList::CacheKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 69 · function

```
TraceKey TraceEventList::CacheKey(const TraceDynamicKey & key)
```

AST · строки 69–72

```
70 Объявляет — KeyCache::const_iterator it = _caches.front().insert(key).first;
71 Возвращает TraceKey(it->GetData())
```

<a id="sym-763887"></a>

## TraceEventList::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 76 · prototype

```
TRACE_API void TraceEventList::Append(TraceEventList && other)
```

Комментарий исходника

```
Appends the given list to the end of this list. This object will take
ownership of the events and keys in the appended list.
```

<a id="sym-763888"></a>

## TraceEventList::StoreData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventList.h, строка 82 · function

```
decltype(std::declval<TraceDataBuffer> ().StoreData (std::declval<T> ())) TraceEventList::StoreData(const T & value)
```

Возвращает результат _dataCache.StoreData с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает _dataCache.StoreData(value)
```

<a id="sym-763889"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 27 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(TraceEventNode)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-763890"></a>

## TraceEventNode::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 46 · prototype

```
TRACE_API TraceEventNodeRefPtr TraceEventNode::New()
```

Комментарий исходника

```
Creates a new root node.
```

<a id="sym-763891"></a>

## TraceEventNode::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 50 · function

```
TraceEventNodeRefPtr TraceEventNode::New(const TfToken & key,const TraceCategoryId category,const TimeStamp beginTime,const TimeStamp endTime,TraceEventNodeRefPtrVector && children,const bool separateEvents)
```

AST · строки 50–64

```
56 Возвращает TfCreateRefPtr( new TraceEventNode( key, category, beginTime, endTime, std::move(children), separateEvents))
```

<a id="sym-763892"></a>

## TraceEventNode::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 68 · prototype

```
TRACE_API TraceEventNodeRefPtr TraceEventNode::Append(const TfToken & key,TraceCategoryId category,TimeStamp beginTime,TimeStamp endTime,bool separateEvents)
```

Комментарий исходника

```
Appends a new child node with \p key, \p category, \p beginTime and
\p endTime.
```

<a id="sym-763893"></a>

## TraceEventNode::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 75 · prototype

```
TRACE_API void TraceEventNode::Append(TraceEventNodeRefPtr node)
```

Комментарий исходника

```
Appends \p node as a child node.
```

<a id="sym-763894"></a>

## TraceEventNode::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 78 · function

```
const TfToken & TraceEventNode::GetKey() const
```

Границы Ctags · строки 78–78

```
78 Возвращает _key
```

<a id="sym-763895"></a>

## TraceEventNode::GetCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 81 · function

```
TraceCategoryId TraceEventNode::GetCategory() const
```

AST · строки 81–81

```
81 Возвращает _category
```

<a id="sym-763896"></a>

## TraceEventNode::SetBeginAndEndTimesFromChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 85 · prototype

```
TRACE_API void TraceEventNode::SetBeginAndEndTimesFromChildren()
```

Комментарий исходника

```
Sets this node's begin and end time to the time extents of its direct
children.
```

<a id="sym-763897"></a>

## TraceEventNode::GetBeginTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 91 · function

```
TimeStamp TraceEventNode::GetBeginTime() const
```

AST · строки 91–91

```
91 Возвращает _beginTime
```

<a id="sym-763898"></a>

## TraceEventNode::GetEndTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 94 · function

```
TimeStamp TraceEventNode::GetEndTime() const
```

AST · строки 94–94

```
94 Возвращает _endTime
```

<a id="sym-763899"></a>

## TraceEventNode::GetChildrenRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 102 · function

```
TfSpan<const TraceEventNodeRefPtr> TraceEventNode::GetChildrenRef() const
```

AST · строки 102–104

```
103 Возвращает _children
```

<a id="sym-763900"></a>

## TraceEventNode::GetAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 109 · prototype

```
TRACE_API const AttributeMap & TraceEventNode::GetAttributes() const
```

Комментарий исходника

```
Return the data associated with this node.
```

<a id="sym-763901"></a>

## TraceEventNode::AddAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 112 · prototype

```
TRACE_API void TraceEventNode::AddAttribute(const TfToken & key,AttributeData && attr)
```

Комментарий исходника

```
Add data to this node.
```

<a id="sym-763902"></a>

## TraceEventNode::IsFromSeparateEvents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 116 · function

```
bool TraceEventNode::IsFromSeparateEvents() const
```

AST · строки 116–118

```
117 Возвращает _attributesAndSeparateEvents.BitsAs<bool>()
```

<a id="sym-763903"></a>

## TraceEventNode::~TraceEventNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 120 · function

```
TraceEventNode::~TraceEventNode()
```

AST · строки 120–124

```
121 Если (AttributeMap *attrMap = _attributesAndSeparateEvents.Get())
122   Вызывает _DeleteAttrMap(attrMap)
```

<a id="sym-763904"></a>

## TraceEventNode::TraceEventNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 128 · function

```
TraceEventNode::TraceEventNode(const TfToken & key,TraceCategoryId category,TimeStamp beginTime,TimeStamp endTime,TraceEventNodeRefPtrVector && children,bool separateEvents)
```

AST · строки 128–144

```
136 Инициализирует — : _category(category) , _key(key) , _beginTime(beginTime) , _endTime(endTime) , _children(std::make_move_iterator(children.begin()), std::make_move_iterator(children.end())) , _attributesAndSeparateEvents(nullptr, separateEvents)
143 Пустое тело функции.
```

<a id="sym-763905"></a>

## TraceEventNode::_DeleteAttrMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventNode.h, строка 147 · prototype

```
TRACE_API void TraceEventNode::_DeleteAttrMap(AttributeMap * attrMap)
```

Комментарий исходника

```
Out-of-line to avoid inlining the multimap dtor code.
```

<a id="sym-763906"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 32 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceEventTree)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763907"></a>

## TraceEventTree::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 55 · prototype

```
TRACE_API TraceEventTreeRefPtr TraceEventTree::New(const TraceCollection & collection,const CounterMap * initialCounterValues=nullptr)
```

Комментарий исходника

```
Creates a new TraceEventTree instance from the data in \p collection
and \p initialCounterValues.
```

<a id="sym-763908"></a>

## TraceEventTree::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 59 · function

```
TraceEventTreeRefPtr TraceEventTree::New()
```

AST · строки 59–62

```
60 Возвращает TfCreateRefPtr( new TraceEventTree(TraceEventNode::New()))
```

<a id="sym-763909"></a>

## TraceEventTree::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 64 · function

```
TraceEventTreeRefPtr TraceEventTree::New(TraceEventNodeRefPtr root,CounterValuesMap counters,MarkerValuesMap markers)
```

AST · строки 64–70

```
68 Возвращает TfCreateRefPtr( new TraceEventTree(root, std::move(counters), std::move(markers)))
```

<a id="sym-763910"></a>

## TraceEventTree::GetRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 73 · function

```
const TraceEventNodeRefPtr & TraceEventTree::GetRoot() const
```

Границы Ctags · строки 73–73

```
73 Возвращает _root
```

<a id="sym-763911"></a>

## TraceEventTree::GetCounters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 76 · function

```
const CounterValuesMap & TraceEventTree::GetCounters() const
```

Границы Ctags · строки 76–76

```
76 Возвращает _counters
```

<a id="sym-763912"></a>

## TraceEventTree::GetMarkers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 79 · function

```
const MarkerValuesMap & TraceEventTree::GetMarkers() const
```

Границы Ctags · строки 79–79

```
79 Возвращает _markers
```

<a id="sym-763913"></a>

## TraceEventTree::GetFinalCounterValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 82 · prototype

```
CounterMap TraceEventTree::GetFinalCounterValues() const
```

Комментарий исходника

```
Return the final value of the counters in the report.
```

<a id="sym-763914"></a>

## TraceEventTree::WriteChromeTraceObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 87 · prototype

```
TRACE_API void TraceEventTree::WriteChromeTraceObject(JsWriter & writer,ExtraFieldFn extraFields=ExtraFieldFn ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763915"></a>

## TraceEventTree::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 91 · prototype

```
TRACE_API void TraceEventTree::Merge(const TraceEventTreeRefPtr & tree)
```

Комментарий исходника

```
Adds the contexts of \p tree to this tree.
```

<a id="sym-763916"></a>

## TraceEventTree::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 94 · prototype

```
TRACE_API TraceEventTreeRefPtr TraceEventTree::Add(const TraceCollection & collection)
```

Комментарий исходника

```
Adds the data from \p collection to this tree.
```

<a id="sym-763917"></a>

## TraceEventTree::TraceEventTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 97 · function

```
TraceEventTree::TraceEventTree(TraceEventNodeRefPtr root)
```

AST · строки 97–98

```
98 Инициализирует — : _root(root)
98 Пустое тело функции.
```

<a id="sym-763918"></a>

## TraceEventTree::TraceEventTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/eventTree.h, строка 100 · function

```
TraceEventTree::TraceEventTree(TraceEventNodeRefPtr root,CounterValuesMap counters,MarkerValuesMap markers)
```

AST · строки 100–105

```
103 Инициализирует — : _root(root) , _counters(std::move(counters)) , _markers(std::move(markers))
105 Пустое тело функции.
```

<a id="sym-763919"></a>

## TraceKey::TraceKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/key.h, строка 26 · function

```
TraceKey::TraceKey(const TraceStaticKeyData & data)
```

AST · строки 26–26

```
26 Инициализирует — : _ptr(&data)
26 Пустое тело функции.
```

<a id="sym-763920"></a>

## TraceKey::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/key.h, строка 29 · function

```
bool TraceKey::operator ==(const TraceKey & other) const
```

AST · строки 29–35

```
30 Если (_ptr == other._ptr)
31   Возвращает true
32 Иначе
33   Возвращает *_ptr == *other._ptr
```

<a id="sym-763921"></a>

## TraceKey::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/key.h, строка 38 · function

```
size_t TraceKey::Hash() const
```

AST · строки 38–40

```
39 Возвращает reinterpret_cast<size_t>(_ptr)/sizeof(TraceStaticKeyData)
```

<a id="sym-763922"></a>

## TraceKey::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/key.h, строка 44 · function

```
size_t TraceKey::HashFunctor::operator ()(const TraceKey & key) const
```

Возвращает результат key.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает key.Hash()
```

<a id="sym-763923"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(TraceReporterTokens,TRACE_API,TRACE_REPORTER_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-763924"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 33 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceAggregateTree)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763925"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 34 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceEventNode)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763926"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 35 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceEventTree)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763927"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 37 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(TraceReporter)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763928"></a>

## TraceReporter::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 62 · function

```
ThisRefPtr TraceReporter::New(const std::string & label,DataSourcePtr dataSource)
```

AST · строки 62–65

```
64 Возвращает TfCreateRefPtr(new This(label, std::move(dataSource)))
```

<a id="sym-763929"></a>

## TraceReporter::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 68 · function

```
ThisRefPtr TraceReporter::New(const std::string & label)
```

AST · строки 68–70

```
69 Возвращает TfCreateRefPtr(new This(label, nullptr))
```

<a id="sym-763930"></a>

## TraceReporter::GetGlobalReporter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 73 · prototype

```
TRACE_API TraceReporterPtr TraceReporter::GetGlobalReporter()
```

Комментарий исходника

```
Returns the global reporter.
```

<a id="sym-763931"></a>

## TraceReporter::~TraceReporter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 76 · prototype

```
TRACE_API TraceReporter::~TraceReporter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-763932"></a>

## TraceReporter::GetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 79 · function

```
const std::string & TraceReporter::GetLabel()
```

Границы Ctags · строки 79–81

```
80 Возвращает _label
```

<a id="sym-763933"></a>

## TraceReporter::Report

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 88 · prototype

```
TRACE_API void TraceReporter::Report(std::ostream & s,int iterationCount=1)
```

Комментарий исходника

```
Generates a report to the ostream \a s, dividing all times by
\a iterationCount.
```

<a id="sym-763934"></a>

## TraceReporter::ReportTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 93 · prototype

```
TRACE_API void TraceReporter::ReportTimes(std::ostream & s)
```

Комментарий исходника

```
Generates a report of the times to the ostream \a s.
```

<a id="sym-763935"></a>

## TraceReporter::ReportChromeTracing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 97 · prototype

```
TRACE_API void TraceReporter::ReportChromeTracing(std::ostream & s)
```

Комментарий исходника

```
Generates a timeline trace report suitable for viewing in
Chrome's trace viewer.
```

<a id="sym-763936"></a>

## TraceReporter::LoadReport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 118 · prototype

```
TRACE_API std::vector<ParsedTree> TraceReporter::LoadReport(std::istream & stream)
```

Комментарий исходника

```
Load an aggregate tree report from the \p stream, as written by
Report().

Since multiple reports may be appended to a given trace file, this will
return a vector of each tree and their iteration count.

This will multiply the parsed values for each aggregate tree by their
iteration count.
```

<a id="sym-763937"></a>

## TraceReporter::GetAggregateTreeRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 124 · prototype

```
TRACE_API TraceAggregateNodePtr TraceReporter::GetAggregateTreeRoot()
```

Комментарий исходника

```
Returns the root node of the aggregated call tree.
```

<a id="sym-763938"></a>

## TraceReporter::GetEventRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 127 · prototype

```
TRACE_API TraceEventNodeRefPtr TraceReporter::GetEventRoot()
```

Комментарий исходника

```
Returns the root node of the call tree.
```

<a id="sym-763939"></a>

## TraceReporter::GetEventTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 130 · prototype

```
TRACE_API TraceEventTreeRefPtr TraceReporter::GetEventTree()
```

Комментарий исходника

```
Returns the event call tree
```

<a id="sym-763940"></a>

## TraceReporter::GetCounters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 138 · prototype

```
TRACE_API const CounterMap & TraceReporter::GetCounters() const
```

Комментарий исходника

```
Returns a map of counters (counter keys), associated with their total
accumulated value. Each individual event node in the tree may also hold
on to an inclusive and exclusive value for the given counter.
```

<a id="sym-763941"></a>

## TraceReporter::GetCounterIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 142 · prototype

```
TRACE_API int TraceReporter::GetCounterIndex(const TfToken & key) const
```

Комментарий исходника

```
Returns the numeric index associated with a counter key. Counter values
on the event nodes will have to be looked up by the numeric index.
```

<a id="sym-763942"></a>

## TraceReporter::AddCounter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 148 · prototype

```
TRACE_API bool TraceReporter::AddCounter(const TfToken & key,int index,double totalValue)
```

Комментарий исходника

```
Add a counter to the reporter. This method can be used to restore a
previous trace state and tree. Note, that the counter being added must
have a unique key and index. The method will return false if a key or
index already exists.
```

<a id="sym-763943"></a>

## TraceReporter::UpdateTraceTrees

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 159 · prototype

```
TRACE_API void TraceReporter::UpdateTraceTrees()
```

Комментарий исходника

```
This fully re-builds the event and aggregate trees from whatever the
current collection holds.  It is ok to call this multiple times in case
the collection gets appended on inbetween.

If we want to have multiple reporters per collector, this will need to
be changed so that all reporters reporting on a collector update their
respective trees.
```

<a id="sym-763944"></a>

## TraceReporter::ClearTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 162 · prototype

```
TRACE_API void TraceReporter::ClearTree()
```

Комментарий исходника

```
Clears event tree and counters.
```

<a id="sym-763945"></a>

## TraceReporter::SetGroupByFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 170 · prototype

```
TRACE_API void TraceReporter::SetGroupByFunction(bool)
```

Комментарий исходника

```
This affects only stack trace event reporting.  If \c true then all
events in a function are grouped together otherwise events are split
out by address.
```

<a id="sym-763946"></a>

## TraceReporter::GetGroupByFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 173 · prototype

```
TRACE_API bool TraceReporter::GetGroupByFunction() const
```

Комментарий исходника

```
Returns the current group-by-function state.
```

<a id="sym-763947"></a>

## TraceReporter::SetFoldRecursiveCalls

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 178 · prototype

```
TRACE_API void TraceReporter::SetFoldRecursiveCalls(bool)
```

Комментарий исходника

```
When stack trace event reporting, this sets whether or not recursive
calls are folded in the output.  Recursion folding is useful when
the stacks contain deep recursive structures.
```

<a id="sym-763948"></a>

## TraceReporter::GetFoldRecursiveCalls

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 182 · prototype

```
TRACE_API bool TraceReporter::GetFoldRecursiveCalls() const
```

Комментарий исходника

```
Returns the current setting for recursion folding for stack trace
event reporting.
```

<a id="sym-763949"></a>

## TraceReporter::SetShouldAdjustForOverheadAndNoise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 186 · prototype

```
TRACE_API void TraceReporter::SetShouldAdjustForOverheadAndNoise(bool adjust)
```

Комментарий исходника

```
Set whether or not the reporter should adjust scope times for overhead
and noise.
```

<a id="sym-763950"></a>

## TraceReporter::ShouldAdjustForOverheadAndNoise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 190 · prototype

```
TRACE_API bool TraceReporter::ShouldAdjustForOverheadAndNoise() const
```

Комментарий исходника

```
Returns the current setting for addjusting scope times for overhead and
noise.
```

<a id="sym-763951"></a>

## TraceReporter::TraceReporter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 196 · prototype

```
TRACE_API TraceReporter::TraceReporter(const std::string & label,DataSourcePtr dataSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-763952"></a>

## TraceReporter::_ProcessCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 200 · prototype

```
void TraceReporter::_ProcessCollection(const TraceReporterBase::CollectionPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-763953"></a>

## TraceReporter::_RebuildEventAndAggregateTrees

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 201 · prototype

```
void TraceReporter::_RebuildEventAndAggregateTrees()
```

Реализация для этой записи пока не установлена.

<a id="sym-763954"></a>

## TraceReporter::_PrintTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporter.h, строка 202 · prototype

```
void TraceReporter::_PrintTimes(std::ostream & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-763955"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(TraceReporterBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-763956"></a>

## TraceReporterBase::TraceReporterBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 45 · prototype

```
TRACE_API TraceReporterBase::TraceReporterBase(DataSourcePtr dataSource)
```

Комментарий исходника

```
Constructor taking ownership of \p dataSource.
```

<a id="sym-763957"></a>

## TraceReporterBase::~TraceReporterBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 48 · prototype

```
TRACE_API TraceReporterBase::~TraceReporterBase()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-763958"></a>

## TraceReporterBase::SerializeProcessedCollections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 51 · prototype

```
TRACE_API bool TraceReporterBase::SerializeProcessedCollections(std::ostream & ostr) const
```

Комментарий исходника

```
Write all collections that were processed by this reporter to \p ostr.
```

<a id="sym-763959"></a>

## TraceReporterBase::_Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 54 · prototype

```
TRACE_API void TraceReporterBase::_Clear()
```

Комментарий исходника

```
Removes all references to TraceCollections.
```

<a id="sym-763960"></a>

## TraceReporterBase::_Update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 58 · prototype

```
TRACE_API void TraceReporterBase::_Update()
```

Комментарий исходника

```
Gets the latest data from the TraceCollector singleton and processes all
collections that have been received since the last call to _Update().
```

<a id="sym-763961"></a>

## TraceReporterBase::_ProcessCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterBase.h, строка 61 · prototype

```
void TraceReporterBase::_ProcessCollection(const CollectionPtr &)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763962"></a>

## TraceReporterDataSourceBase::~TraceReporterDataSourceBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceBase.h, строка 32 · prototype

```
TRACE_API TraceReporterDataSourceBase::~TraceReporterDataSourceBase()
```

Комментарий исходника

```
Destructor
```

<a id="sym-763963"></a>

## TraceReporterDataSourceBase::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceBase.h, строка 35 · prototype

```
void TraceReporterDataSourceBase::Clear()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763964"></a>

## TraceReporterDataSourceBase::ConsumeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceBase.h, строка 38 · prototype

```
std::vector<CollectionPtr> TraceReporterDataSourceBase::ConsumeData()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-763965"></a>

## TraceReporterDataSourceCollection::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollection.h, строка 33 · function

```
ThisRefPtr TraceReporterDataSourceCollection::New(CollectionPtr collection)
```

AST · строки 33–35

```
34 Возвращает ThisRefPtr(new This(collection))
```

<a id="sym-763966"></a>

## TraceReporterDataSourceCollection::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollection.h, строка 36 · function

```
ThisRefPtr TraceReporterDataSourceCollection::New(std::vector<CollectionPtr> collections)
```

AST · строки 36–38

```
37 Возвращает ThisRefPtr(new This(std::move(collections)))
```

<a id="sym-763967"></a>

## TraceReporterDataSourceCollection::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollection.h, строка 41 · prototype

```
TRACE_API void TraceReporterDataSourceCollection::Clear()
```

Комментарий исходника

```
Removes all references to TraceCollections.
```

<a id="sym-763968"></a>

## TraceReporterDataSourceCollection::ConsumeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollection.h, строка 44 · prototype

```
TRACE_API std::vector<CollectionPtr> TraceReporterDataSourceCollection::ConsumeData()
```

Комментарий исходника

```
Returns the next TraceCollections which need to be processed.
```

<a id="sym-763969"></a>

## TraceReporterDataSourceCollection::TraceReporterDataSourceCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollection.h, строка 47 · prototype

```
TRACE_API TraceReporterDataSourceCollection::TraceReporterDataSourceCollection(CollectionPtr collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-763970"></a>

## TraceReporterDataSourceCollection::TraceReporterDataSourceCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollection.h, строка 48 · prototype

```
TRACE_API TraceReporterDataSourceCollection::TraceReporterDataSourceCollection(std::vector<CollectionPtr> collections)
```

Реализация для этой записи пока не установлена.

<a id="sym-763971"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(TraceReporterDataSourceCollector)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-763972"></a>

## TraceReporterDataSourceCollector::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 42 · function

```
ThisRefPtr TraceReporterDataSourceCollector::New()
```

AST · строки 42–44

```
43 Возвращает ThisRefPtr(new This())
```

<a id="sym-763973"></a>

## TraceReporterDataSourceCollector::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 49 · function

```
ThisRefPtr TraceReporterDataSourceCollector::New(std::function<bool ()> accept)
```

AST · строки 49–51

```
50 Возвращает ThisRefPtr(new This(std::move(accept)))
```

<a id="sym-763974"></a>

## TraceReporterDataSourceCollector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 54 · prototype

```
TRACE_API void TraceReporterDataSourceCollector::Clear()
```

Комментарий исходника

```
Removes all references to TraceCollections.
```

<a id="sym-763975"></a>

## TraceReporterDataSourceCollector::ConsumeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 57 · prototype

```
TRACE_API std::vector<CollectionPtr> TraceReporterDataSourceCollector::ConsumeData()
```

Комментарий исходника

```
Returns the next TraceCollections which need to be processed.
```

<a id="sym-763976"></a>

## TraceReporterDataSourceCollector::TraceReporterDataSourceCollector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 60 · prototype

```
TRACE_API TraceReporterDataSourceCollector::TraceReporterDataSourceCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-763977"></a>

## TraceReporterDataSourceCollector::TraceReporterDataSourceCollector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 61 · prototype

```
TRACE_API TraceReporterDataSourceCollector::TraceReporterDataSourceCollector(std::function<bool ()> accept)
```

Реализация для этой записи пока не установлена.

<a id="sym-763978"></a>

## TraceReporterDataSourceCollector::_OnTraceCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/reporterDataSourceCollector.h, строка 64 · prototype

```
void TraceReporterDataSourceCollector::_OnTraceCollection(const TraceCollectionAvailable &)
```

Комментарий исходника

```
Add the new collection to the pending queue.
```

<a id="sym-763979"></a>

## TraceSerialization::Write

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/serialization.h, строка 30 · prototype

```
TRACE_API bool TraceSerialization::Write(std::ostream & ostr,const std::shared_ptr<TraceCollection> & col)
```

Комментарий исходника

```
Writes \p col to \p ostr.
Returns true if the write was successful, false otherwise.
```

<a id="sym-763980"></a>

## TraceSerialization::Write

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/serialization.h, строка 35 · prototype

```
TRACE_API bool TraceSerialization::Write(std::ostream & ostr,const std::vector<std::shared_ptr<TraceCollection>> & collections)
```

Комментарий исходника

```
Writes \p collections to \p ostr.
Returns true if the write was successful, false otherwise.
```

<a id="sym-763981"></a>

## TraceSerialization::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/serialization.h, строка 43 · prototype

```
TRACE_API std::unique_ptr<TraceCollection> TraceSerialization::Read(std::istream & istr,std::string * error=nullptr)
```

Комментарий исходника

```
Tries to create a TraceCollection from the contexts of \p istr.
Returns a pointer to the created collection if it was successful.
If there is an error reading \p istr, \p error will be populated with a
description.
```

<a id="sym-763982"></a>

## TraceStaticKeyData::StringLiteral::StringLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 36 · function

```
TraceStaticKeyData::StringLiteral::StringLiteral(const char (& s)[N])
```

AST · строки 36–36

```
36 Инициализирует — : str(s)
36 Пустое тело функции.
```

<a id="sym-763983"></a>

## TraceStaticKeyData::StringLiteral::StringLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 39 · function

```
TraceStaticKeyData::StringLiteral::StringLiteral()
```

AST · строки 39–39

```
39 Инициализирует — : str(nullptr)
39 Пустое тело функции.
```

<a id="sym-763984"></a>

## TraceStaticKeyData::TraceStaticKeyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 48 · function

```
TraceStaticKeyData::TraceStaticKeyData(const StringLiteral name)
```

AST · строки 48–49

```
49 Инициализирует — : _name(name.str)
49 Пустое тело функции.
```

<a id="sym-763985"></a>

## TraceStaticKeyData::TraceStaticKeyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 53 · function

```
TraceStaticKeyData::TraceStaticKeyData(const StringLiteral func,const StringLiteral prettyFunc,const StringLiteral name=StringLiteral ())
```

AST · строки 53–59

```
57 Инициализирует — : _funcName(func.str) , _prettyFuncName(prettyFunc.str) , _name(name.str)
59 Пустое тело функции.
```

<a id="sym-763986"></a>

## TraceStaticKeyData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 63 · prototype

```
TRACE_API bool TraceStaticKeyData::operator ==(const TraceStaticKeyData & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-763987"></a>

## TraceStaticKeyData::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 65 · function

```
bool TraceStaticKeyData::operator !=(const TraceStaticKeyData & other) const
```

AST · строки 65–67

```
66 Возвращает !(*this == other)
```

<a id="sym-763988"></a>

## TraceStaticKeyData::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 71 · prototype

```
TRACE_API std::string TraceStaticKeyData::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-763989"></a>

## TraceStaticKeyData::TraceStaticKeyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/staticKeyData.h, строка 74 · function

```
TraceStaticKeyData::TraceStaticKeyData()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-763990"></a>

## TraceStringHash::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/stringHash.h, строка 29 · function

```
std::uint32_t TraceStringHash::Hash(const char (& str)[N])
```

AST · строки 29–31

```
30 Возвращает djb2HashStr<N-1>(str)
```

<a id="sym-763991"></a>

## TraceStringHash::djb2HashStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/stringHash.h, строка 37 · function

```
std::uint32_t TraceStringHash::djb2HashStr(const char * str)
```

AST · строки 37–39

```
38 Возвращает (djb2HashStr<N-1>(str) * 33) ^ str[N-1]
```

<a id="sym-763992"></a>

## TraceStringHash::djb2HashStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/stringHash.h, строка 44 · function

```
std::uint32_t TraceStringHash::djb2HashStr(const char * str)
```

Границы Ctags · строки 44–46

```
45 Возвращает 5381
```

<a id="sym-763993"></a>

## TraceThreadId::TraceThreadId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/threads.h, строка 28 · prototype

```
TRACE_API TraceThreadId::TraceThreadId()
```

Комментарий исходника

```
Constructor which creates an identifier based on std::thread_id. .
It is either"Main Thread" if this id is marked as the main thread or
"Thread XXX" where XXX is the string representation of the thread id.
```

<a id="sym-763994"></a>

## TraceThreadId::TraceThreadId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/threads.h, строка 31 · prototype

```
TRACE_API TraceThreadId::TraceThreadId(const std::string & id)
```

Комментарий исходника

```
Constructor which creates an identifier from \p id.
```

<a id="sym-763995"></a>

## TraceThreadId::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/threads.h, строка 34 · function

```
const std::string & TraceThreadId::ToString() const
```

Границы Ctags · строки 34–34

```
34 Возвращает _id
```

<a id="sym-763996"></a>

## TraceThreadId::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/threads.h, строка 37 · prototype

```
TRACE_API bool TraceThreadId::operator ==(const TraceThreadId &) const
```

Комментарий исходника

```
Equality operator.
```

<a id="sym-763997"></a>

## TraceThreadId::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/threads.h, строка 40 · prototype

```
TRACE_API bool TraceThreadId::operator <(const TraceThreadId &) const
```

Комментарий исходника

```
Less than operator.
```

<a id="sym-763998"></a>

## TraceGetThreadId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/threads.h, строка 45 · function

```
TraceThreadId TraceGetThreadId()
```

Возвращает результат TraceThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает TraceThreadId()
```

<a id="sym-763999"></a>

## TraceScopeAuto::TraceScopeAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 199 · function

```
TraceScopeAuto::TraceScopeAuto(const TraceStaticKeyData & key)
```

AST · строки 199–202

```
200 Инициализирует — : _key(&key) , _intervalTimer(/*start=*/TraceCollector::IsEnabled())
201 Пустое тело функции.
```

<a id="sym-764000"></a>

## TraceScopeAuto::TraceScopeAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 207 · function

```
TraceScopeAuto::TraceScopeAuto(const TraceStaticKeyData & key,Args &&...args)
```

AST · строки 207–215

```
208 Инициализирует — : _key(&key) , _intervalTimer(/*start=*/false)
210 Если (TraceCollector::IsEnabled())
211   Вызывает _intervalTimer.Start()
212   Вызывает TraceCollector ::GetInstance().ScopeArgs(std::forward<Args>(args)...)
```

