# Записи 779001–780000

[По модулям](README.md) · [Предыдущий том](symbols-0779.md) · [Следующий том](symbols-0781.md)

<a id="sym-779001"></a>

## SdfIdentityMapEditProxyValuePolicy::CanonicalizeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 55 · function

```
const Type & SdfIdentityMapEditProxyValuePolicy::CanonicalizeType(const SdfSpecHandle &,const Type & x)
```

Границы Ctags · строки 55–58

```
57 Возвращает x
```

<a id="sym-779002"></a>

## SdfIdentityMapEditProxyValuePolicy::CanonicalizeKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 62 · function

```
const key_type & SdfIdentityMapEditProxyValuePolicy::CanonicalizeKey(const SdfSpecHandle &,const key_type & x)
```

Границы Ctags · строки 62–66

```
65 Возвращает x
```

<a id="sym-779003"></a>

## SdfIdentityMapEditProxyValuePolicy::CanonicalizeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 70 · function

```
const mapped_type & SdfIdentityMapEditProxyValuePolicy::CanonicalizeValue(const SdfSpecHandle &,const mapped_type & x)
```

Границы Ctags · строки 70–74

```
73 Возвращает x
```

<a id="sym-779004"></a>

## SdfIdentityMapEditProxyValuePolicy::CanonicalizePair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 79 · function

```
const value_type & SdfIdentityMapEditProxyValuePolicy::CanonicalizePair(const SdfSpecHandle &,const value_type & x)
```

Границы Ctags · строки 79–83

```
82 Возвращает x
```

<a id="sym-779005"></a>

## SdfMapEditProxy::_ValueProxy::_ValueProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 135 · function

```
SdfMapEditProxy::_ValueProxy::_ValueProxy(This * owner,const Type * data,inner_iterator i)
```

AST · строки 135–139

```
135 Инициализирует — : _owner(owner), _data(data), _pos(i)
137 Пустое тело функции.
```

<a id="sym-779006"></a>

## SdfMapEditProxy::_ValueProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 142 · function

```
_ValueProxy & SdfMapEditProxy::_ValueProxy::operator =(const U & other)
```

Границы Ctags · строки 142–150

```
144 Если (!_owner)
145   Вызывает TF_CODING_ERROR("Assignment to invalid map proxy")
146 Иначе
147   Вызывает _owner->_Set(_data, _pos, other)
149 Возвращает *this
```

<a id="sym-779007"></a>

## SdfMapEditProxy::_ValueProxy::operator mapped_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 152 · function

```
SdfMapEditProxy::_ValueProxy::operator mapped_type() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает Get()
```

<a id="sym-779008"></a>

## SdfMapEditProxy::_ValueProxy::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 158 · function

```
mapped_type SdfMapEditProxy::_ValueProxy::Get() const
```

AST · строки 158–165

```
160 Если (!_owner)
161   Вызывает TF_CODING_ERROR("Read from invalid map proxy")
162   Возвращает mapped_type()
164 Возвращает _owner->_Get(_data, _pos)
```

<a id="sym-779009"></a>

## SdfMapEditProxy::_PairProxy::_PairProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 175 · function

```
SdfMapEditProxy::_PairProxy::_PairProxy(This * owner,const Type * data,inner_iterator i)
```

AST · строки 175–176

```
175 Инициализирует — : first(i->first), second(_ValueProxy(owner, data, i))
176 Пустое тело функции.
```

<a id="sym-779010"></a>

## SdfMapEditProxy::_PairProxy::operator value_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 181 · function

```
SdfMapEditProxy::_PairProxy::operator value_type() const
```

Границы Ctags · строки 181–189

```
188 Возвращает value_type(first, second.Get())
```

<a id="sym-779011"></a>

## SdfMapEditProxy::Traits::Dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 194 · function

```
_PairProxy SdfMapEditProxy::Traits::Dereference(This * owner,const Type * data,inner_iterator i)
```

AST · строки 194–201

```
197 Если (!owner)
198   Вызывает TF_FATAL_ERROR("Dereferenced an invalid map proxy iterator")
200 Возвращает _PairProxy(owner, data, i)
```

<a id="sym-779012"></a>

## SdfMapEditProxy::Traits::Dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 203 · function

```
const value_type & SdfMapEditProxy::Traits::Dereference(const This * owner,const Type * data,const_inner_iterator i)
```

Границы Ctags · строки 203–211

```
207 Если (!owner)
208   Вызывает TF_FATAL_ERROR("Dereferenced an invalid map proxy iterator")
210 Возвращает owner->_Get(data, i)
```

<a id="sym-779013"></a>

## SdfMapEditProxy::_Iterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 218 · function

```
std::add_pointer_t<R> SdfMapEditProxy::_Iterator::_PtrProxy::operator ->()
```

Возвращает результат std::addressof с аргументами _result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–220

```
219 Возвращает std::addressof(_result)
```

<a id="sym-779014"></a>

## SdfMapEditProxy::_Iterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 223 · function

```
SdfMapEditProxy::_Iterator::_PtrProxy::_PtrProxy(const R & result)
```

AST · строки 223–223

```
223 Инициализирует — : _result(result)
223 Пустое тело функции.
```

<a id="sym-779015"></a>

## SdfMapEditProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 234 · prototype

```
SdfMapEditProxy::_Iterator::_Iterator()
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779016"></a>

## SdfMapEditProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 236 · function

```
SdfMapEditProxy::_Iterator::_Iterator(Owner owner,const Type * data,I i)
```

AST · строки 236–240

```
236 Инициализирует — : _owner(owner), _data(data), _pos(i)
238 Пустое тело функции.
```

<a id="sym-779017"></a>

## SdfMapEditProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 243 · function

```
SdfMapEditProxy::_Iterator::_Iterator(const _Iterator<Owner2,I2,R2> & other)
```

AST · строки 243–247

```
243 Инициализирует — : _owner(other._owner), _data(other._data), _pos(other._pos)
245 Пустое тело функции.
```

<a id="sym-779018"></a>

## SdfMapEditProxy::_Iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 249 · function

```
reference SdfMapEditProxy::_Iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает dereference()
```

<a id="sym-779019"></a>

## SdfMapEditProxy::_Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 258 · function

```
pointer SdfMapEditProxy::_Iterator::operator ->() const
```

AST · строки 258–258

```
258 Возвращает std::addressof(dereference())
```

<a id="sym-779020"></a>

## SdfMapEditProxy::_Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 262 · function

```
pointer SdfMapEditProxy::_Iterator::operator ->() const
```

AST · строки 262–262

```
262 Возвращает pointer(dereference())
```

<a id="sym-779021"></a>

## SdfMapEditProxy::_Iterator::base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 265 · function

```
const I & SdfMapEditProxy::_Iterator::base() const
```

Границы Ctags · строки 265–268

```
267 Возвращает _pos
```

<a id="sym-779022"></a>

## SdfMapEditProxy::_Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 270 · function

```
_Iterator & SdfMapEditProxy::_Iterator::operator ++()
```

Границы Ctags · строки 270–273

```
271 Вызывает increment()
272 Возвращает *this
```

<a id="sym-779023"></a>

## SdfMapEditProxy::_Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 275 · function

```
_Iterator & SdfMapEditProxy::_Iterator::operator --()
```

Границы Ctags · строки 275–278

```
276 Вызывает decrement()
277 Возвращает *this
```

<a id="sym-779024"></a>

## SdfMapEditProxy::_Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 280 · function

```
_Iterator SdfMapEditProxy::_Iterator::operator ++(int)
```

AST · строки 280–284

```
281 Объявляет — _Iterator result(*this);
282 Вызывает increment()
283 Возвращает result
```

<a id="sym-779025"></a>

## SdfMapEditProxy::_Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 286 · function

```
_Iterator SdfMapEditProxy::_Iterator::operator --(int)
```

AST · строки 286–290

```
287 Объявляет — _Iterator result(*this);
288 Вызывает decrement()
289 Возвращает result
```

<a id="sym-779026"></a>

## SdfMapEditProxy::_Iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 293 · function

```
bool SdfMapEditProxy::_Iterator::operator ==(const _Iterator<Owner2,I2,R2> & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–295

```
294 Возвращает equal(other)
```

<a id="sym-779027"></a>

## SdfMapEditProxy::_Iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 298 · function

```
bool SdfMapEditProxy::_Iterator::operator !=(const _Iterator<Owner2,I2,R2> & other) const
```

AST · строки 298–300

```
299 Возвращает !equal(other)
```

<a id="sym-779028"></a>

## SdfMapEditProxy::_Iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 303 · function

```
R SdfMapEditProxy::_Iterator::dereference() const
```

Возвращает результат Traits::Dereference с аргументами _owner, _data, _pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Traits::Dereference(_owner, _data, _pos)
```

<a id="sym-779029"></a>

## SdfMapEditProxy::_Iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 309 · function

```
bool SdfMapEditProxy::_Iterator::equal(const _Iterator<Owner2,I2,R2> & other) const
```

AST · строки 309–318

```
311 Если (_owner == other._owner && _pos == other._pos)
312   Возвращает true
314 Иначе
316   Возвращает atEnd() && other.atEnd()
```

<a id="sym-779030"></a>

## SdfMapEditProxy::_Iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 320 · function

```
void SdfMapEditProxy::_Iterator::increment()
```

AST · строки 320–322

```
321 Операция — ++_pos
```

<a id="sym-779031"></a>

## SdfMapEditProxy::_Iterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 324 · function

```
void SdfMapEditProxy::_Iterator::decrement()
```

AST · строки 324–326

```
325 Операция — --_pos
```

<a id="sym-779032"></a>

## SdfMapEditProxy::_Iterator::atEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 328 · function

```
bool SdfMapEditProxy::_Iterator::atEnd() const
```

AST · строки 328–331

```
330 Возвращает !_owner || _pos == _owner->_ConstData()->end()
```

<a id="sym-779033"></a>

## SdfMapEditProxy::SdfMapEditProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 352 · function

```
SdfMapEditProxy::SdfMapEditProxy(const SdfSpecHandle & owner,const TfToken & field)
```

AST · строки 352–356

```
352 Инициализирует — : _editor(Sdf_CreateMapEditor<T>(owner, field))
354 Пустое тело функции.
```

<a id="sym-779034"></a>

## SdfMapEditProxy::SdfMapEditProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 358 · function

```
SdfMapEditProxy::SdfMapEditProxy()
```

AST · строки 358–361

```
359 Пустое тело функции.
```

<a id="sym-779035"></a>

## SdfMapEditProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 363 · function

```
This & SdfMapEditProxy::operator =(const This & other)
```

Границы Ctags · строки 363–369

```
365 Если (other._Validate())
366   Вызывает _Copy(*other._ConstData())
368 Возвращает *this
```

<a id="sym-779036"></a>

## SdfMapEditProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 372 · function

```
This & SdfMapEditProxy::operator =(const SdfMapEditProxy<U,UVP> & other)
```

Границы Ctags · строки 372–378

```
374 Если (other._Validate())
375   Вызывает _Copy(Type(other._ConstData()->begin(), other._ConstData()->end()))
377 Возвращает *this
```

<a id="sym-779037"></a>

## SdfMapEditProxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 380 · function

```
This & SdfMapEditProxy::operator =(const Type & data)
```

Границы Ctags · строки 380–384

```
382 Вызывает _Copy(data)
383 Возвращает *this
```

<a id="sym-779038"></a>

## SdfMapEditProxy::operator Type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 387 · function

```
SdfMapEditProxy::operator Type() const
```

Границы Ctags · строки 387–390

```
389 Возвращает _Validate() ? *_ConstData() : Type()
```

<a id="sym-779039"></a>

## SdfMapEditProxy::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 392 · function

```
iterator SdfMapEditProxy::begin()
```

AST · строки 392–396

```
394 Возвращает _Validate() ? iterator(this, _Data(), _Data()->begin()) : iterator()
```

<a id="sym-779040"></a>

## SdfMapEditProxy::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 397 · function

```
iterator SdfMapEditProxy::end()
```

AST · строки 397–401

```
399 Возвращает _Validate() ? iterator(this, _Data(), _Data()->end()) : iterator()
```

<a id="sym-779041"></a>

## SdfMapEditProxy::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 402 · function

```
const_iterator SdfMapEditProxy::begin() const
```

AST · строки 402–407

```
404 Возвращает _Validate() ? const_iterator(this, _ConstData(), _ConstData()->begin()) : const_iterator()
```

<a id="sym-779042"></a>

## SdfMapEditProxy::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 408 · function

```
const_iterator SdfMapEditProxy::end() const
```

AST · строки 408–413

```
410 Возвращает _Validate() ? const_iterator(this, _ConstData(), _ConstData()->end()) : const_iterator()
```

<a id="sym-779043"></a>

## SdfMapEditProxy::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 415 · function

```
reverse_iterator SdfMapEditProxy::rbegin()
```

AST · строки 415–418

```
417 Возвращает reverse_iterator(end())
```

<a id="sym-779044"></a>

## SdfMapEditProxy::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 419 · function

```
reverse_iterator SdfMapEditProxy::rend()
```

AST · строки 419–422

```
421 Возвращает reverse_iterator(begin())
```

<a id="sym-779045"></a>

## SdfMapEditProxy::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 423 · function

```
const_reverse_iterator SdfMapEditProxy::rbegin() const
```

AST · строки 423–426

```
425 Возвращает const_reverse_iterator(end())
```

<a id="sym-779046"></a>

## SdfMapEditProxy::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 427 · function

```
const_reverse_iterator SdfMapEditProxy::rend() const
```

AST · строки 427–430

```
429 Возвращает const_reverse_iterator(begin())
```

<a id="sym-779047"></a>

## SdfMapEditProxy::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 432 · function

```
size_type SdfMapEditProxy::size() const
```

AST · строки 432–435

```
434 Возвращает _Validate() ? _ConstData()->size() : 0
```

<a id="sym-779048"></a>

## SdfMapEditProxy::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 437 · function

```
size_type SdfMapEditProxy::max_size() const
```

AST · строки 437–440

```
439 Возвращает _Validate() ? _ConstData()->max_size() : 0
```

<a id="sym-779049"></a>

## SdfMapEditProxy::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 442 · function

```
bool SdfMapEditProxy::empty() const
```

AST · строки 442–445

```
444 Возвращает _Validate() ? _ConstData()->empty() : true
```

<a id="sym-779050"></a>

## SdfMapEditProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 447 · function

```
std::pair<iterator,bool> SdfMapEditProxy::insert(const value_type & value)
```

Возвращает результат _Insert с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает _Insert(value)
```

<a id="sym-779051"></a>

## SdfMapEditProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 452 · function

```
iterator SdfMapEditProxy::insert(iterator pos,const value_type & value)
```

AST · строки 452–455

```
454 Возвращает _Insert(value).first
```

<a id="sym-779052"></a>

## SdfMapEditProxy::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 458 · function

```
void SdfMapEditProxy::insert(InputIterator first,InputIterator last)
```

AST · строки 458–471

```
460 Если (_Validate())
461   Объявляет — SdfChangeBlock block;
462   Цикл — for (; first != last; ++first)
463     Объявляет — const value_type& v = ValuePolicy::CanonicalizePair(_Owner(), *first);
466     Если (_ValidateInsert(v))
467       Вызывает _editor->Insert(v)
```

<a id="sym-779053"></a>

## SdfMapEditProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 473 · function

```
void SdfMapEditProxy::erase(iterator pos)
```

AST · строки 473–478

```
475 Если (_Validate() && _ValidateErase(pos->first))
476   Вызывает _Erase(pos->first)
```

<a id="sym-779054"></a>

## SdfMapEditProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 480 · function

```
size_type SdfMapEditProxy::erase(const key_type & key)
```

AST · строки 480–489

```
482 Если (_Validate())
483   Объявляет — const key_type& k = ValuePolicy::CanonicalizeKey(_Owner(), key);
484   Если (_ValidateErase(k))
485     Возвращает _editor->Erase(k) ? 1 : 0
488 Возвращает 0
```

<a id="sym-779055"></a>

## SdfMapEditProxy::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 491 · function

```
void SdfMapEditProxy::erase(iterator first,iterator last)
```

AST · строки 491–503

```
493 Если (_Validate())
494   Объявляет — SdfChangeBlock block;
495   Цикл с условием — while (first != last)
496     Объявляет — const key_type& key = first->first;
497     Операция — ++first
498     Если (_ValidateErase(key))
499       Вызывает _editor->Erase(key)
```

<a id="sym-779056"></a>

## SdfMapEditProxy::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 505 · function

```
void SdfMapEditProxy::clear()
```

AST · строки 505–508

```
507 Вызывает _Copy(Type())
```

<a id="sym-779057"></a>

## SdfMapEditProxy::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 510 · function

```
iterator SdfMapEditProxy::find(const key_type & key)
```

AST · строки 510–517

```
512 Возвращает _Validate() ? iterator(this, _Data(), _Data()->find(ValuePolicy::CanonicalizeKey(_Owner(), key))) : iterator()
```

<a id="sym-779058"></a>

## SdfMapEditProxy::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 519 · function

```
const_iterator SdfMapEditProxy::find(const key_type & key) const
```

AST · строки 519–527

```
521 Возвращает _Validate() ? const_iterator(this, _ConstData(), _ConstData()->find( ValuePolicy::CanonicalizeKey(_Owner(), key))) : const_iterator()
```

<a id="sym-779059"></a>

## SdfMapEditProxy::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 529 · function

```
size_type SdfMapEditProxy::count(const key_type & key) const
```

AST · строки 529–536

```
531 Возвращает _Validate() ? _ConstData()->count( ValuePolicy::CanonicalizeKey(_Owner(), key)) : 0
```

<a id="sym-779060"></a>

## SdfMapEditProxy::lower_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 538 · function

```
iterator SdfMapEditProxy::lower_bound(const key_type & key)
```

AST · строки 538–546

```
540 Возвращает _Validate() ? iterator(this, _Data(), _Data()->lower_bound( ValuePolicy::CanonicalizeKey(_Owner(), key))) : iterator()
```

<a id="sym-779061"></a>

## SdfMapEditProxy::lower_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 548 · function

```
const_iterator SdfMapEditProxy::lower_bound(const key_type & key) const
```

AST · строки 548–556

```
550 Возвращает _Validate() ? const_iterator(this, _ConstData(), _ConstData()->lower_bound( ValuePolicy::CanonicalizeKey(_Owner(), key))) : const_iterator()
```

<a id="sym-779062"></a>

## SdfMapEditProxy::upper_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 558 · function

```
iterator SdfMapEditProxy::upper_bound(const key_type & key)
```

AST · строки 558–566

```
560 Возвращает _Validate() ? iterator(this, _Data(), _Data()->upper_bound( ValuePolicy::CanonicalizeKey(_Owner(), key))) : iterator()
```

<a id="sym-779063"></a>

## SdfMapEditProxy::upper_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 568 · function

```
const_iterator SdfMapEditProxy::upper_bound(const key_type & key) const
```

AST · строки 568–576

```
570 Возвращает _Validate() ? const_iterator(this, _ConstData(), _ConstData()->upper_bound( ValuePolicy::CanonicalizeKey(_Owner(), key))) : const_iterator()
```

<a id="sym-779064"></a>

## SdfMapEditProxy::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 578 · function

```
std::pair<iterator,iterator> SdfMapEditProxy::equal_range(const key_type & key)
```

AST · строки 578–590

```
580 Если (_Validate())
581   Объявляет — std::pair<inner_iterator, inner_iterator> result = _Data()->equal_range( ValuePolicy::CanonicalizeKey(_Owner(), key));
584   Возвращает std::make_pair(iterator(this, _Data(), result.first), iterator(this, _Data(), result.second))
587 Иначе
588   Возвращает std::make_pair(iterator(), iterator())
```

<a id="sym-779065"></a>

## SdfMapEditProxy::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 593 · function

```
std::pair<const_iterator,const_iterator> SdfMapEditProxy::equal_range(const key_type & key) const
```

AST · строки 593–606

```
595 Если (_Validate())
596   Объявляет — std::pair<const_inner_iterator, const_inner_iterator> result = _ConstData()->equal_range( ValuePolicy::CanonicalizeKey(_Owner(), key));
599   Возвращает std::make_pair( const_iterator(this, _ConstData(), result.first), const_iterator(this, _ConstData(), result.second))
603 Иначе
604   Возвращает std::make_pair(const_iterator(), const_iterator())
```

<a id="sym-779066"></a>

## SdfMapEditProxy::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 608 · function

```
reference SdfMapEditProxy::operator [](const key_type & key)
```

AST · строки 608–615

```
610 Объявляет — auto iter = _Insert(value_type(key, mapped_type())).first;
611 Объявляет — bool failed = iter == iterator();
612 Возвращает reference(failed ? nullptr : this, failed ? nullptr : _Data(), iter.base())
```

<a id="sym-779067"></a>

## SdfMapEditProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 617 · function

```
bool SdfMapEditProxy::operator ==(const Type & other) const
```

AST · строки 617–620

```
619 Возвращает _Validate() ? _CompareEqual(other) : false
```

<a id="sym-779068"></a>

## SdfMapEditProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 622 · function

```
bool SdfMapEditProxy::operator !=(const Type & other) const
```

AST · строки 622–625

```
624 Возвращает !(*this == other)
```

<a id="sym-779069"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 627 · function

```
bool operator ==(const Type & lhs,const SdfMapEditProxy & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 627–630

```
629 Возвращает rhs == lhs
```

<a id="sym-779070"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 632 · function

```
bool operator !=(const Type & lhs,const SdfMapEditProxy & rhs)
```

Результат определяет оператор != для левого операнда rhs и правого операнда lhs.

AST · строки 632–635

```
634 Возвращает rhs != lhs
```

<a id="sym-779071"></a>

## SdfMapEditProxy::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 639 · function

```
bool SdfMapEditProxy::operator <(const Type & other) const
```

AST · строки 639–642

```
641 Возвращает !_Validate() || _Compare(other) < 0
```

<a id="sym-779072"></a>

## SdfMapEditProxy::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 644 · function

```
bool SdfMapEditProxy::operator >(const Type & other) const
```

AST · строки 644–647

```
646 Возвращает _Validate() ? _Compare(other) > 0 : false
```

<a id="sym-779073"></a>

## SdfMapEditProxy::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 649 · function

```
bool SdfMapEditProxy::operator >=(const Type & other) const
```

AST · строки 649–652

```
651 Возвращает !(*this < other)
```

<a id="sym-779074"></a>

## SdfMapEditProxy::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 654 · function

```
bool SdfMapEditProxy::operator <=(const Type & other) const
```

AST · строки 654–657

```
656 Возвращает !(*this > other)
```

<a id="sym-779075"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 659 · function

```
bool operator <(const Type & lhs,const SdfMapEditProxy & rhs)
```

Результат определяет оператор > для левого операнда rhs и правого операнда lhs.

AST · строки 659–662

```
661 Возвращает rhs > lhs
```

<a id="sym-779076"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 664 · function

```
bool operator >(const Type & lhs,const SdfMapEditProxy & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 664–667

```
666 Возвращает rhs < lhs
```

<a id="sym-779077"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 669 · function

```
bool operator <=(const Type & lhs,const SdfMapEditProxy & rhs)
```

Результат определяет оператор >= для левого операнда rhs и правого операнда lhs.

AST · строки 669–672

```
671 Возвращает rhs >= lhs
```

<a id="sym-779078"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 674 · function

```
bool operator >=(const Type & lhs,const SdfMapEditProxy & rhs)
```

Результат определяет оператор <= для левого операнда rhs и правого операнда lhs.

AST · строки 674–677

```
676 Возвращает rhs <= lhs
```

<a id="sym-779079"></a>

## SdfMapEditProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 682 · function

```
bool SdfMapEditProxy::operator ==(const SdfMapEditProxy<U,UVP> & other) const
```

AST · строки 682–689

```
684 Объявляет — const bool isValid = _Validate();
685 Объявляет — const bool otherIsValid = other._Validate();
687 Возвращает isValid && otherIsValid ? _CompareEqual(*other._ConstData()) : isValid == otherIsValid
```

<a id="sym-779080"></a>

## SdfMapEditProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 692 · function

```
bool SdfMapEditProxy::operator !=(const SdfMapEditProxy<U,UVP> & other) const
```

AST · строки 692–695

```
694 Возвращает !(*this == other)
```

<a id="sym-779081"></a>

## SdfMapEditProxy::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 698 · function

```
bool SdfMapEditProxy::operator <(const SdfMapEditProxy<U,UVP> & other) const
```

AST · строки 698–702

```
700 Возвращает _Validate() && other._Validate() ? _Compare(*other._ConstData()) < 0 : false
```

<a id="sym-779082"></a>

## SdfMapEditProxy::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 705 · function

```
bool SdfMapEditProxy::operator <=(const SdfMapEditProxy<U,UVP> & other) const
```

AST · строки 705–709

```
707 Возвращает _Validate() && other._Validate() ? _Compare(*other._ConstData()) <= 0 : false
```

<a id="sym-779083"></a>

## SdfMapEditProxy::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 712 · function

```
bool SdfMapEditProxy::operator >(const SdfMapEditProxy<U,UVP> & other) const
```

AST · строки 712–715

```
714 Возвращает !(*this <= other)
```

<a id="sym-779084"></a>

## SdfMapEditProxy::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 718 · function

```
bool SdfMapEditProxy::operator >=(const SdfMapEditProxy<U,UVP> & other) const
```

AST · строки 718–721

```
720 Возвращает !(*this < other)
```

<a id="sym-779085"></a>

## SdfMapEditProxy::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 725 · function

```
bool SdfMapEditProxy::IsExpired() const
```

AST · строки 725–728

```
727 Возвращает _editor && _editor->IsExpired()
```

<a id="sym-779086"></a>

## SdfMapEditProxy::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 732 · function

```
SdfMapEditProxy::operator bool() const
```

Границы Ctags · строки 732–735

```
734 Возвращает _ConstData() && !IsExpired()
```

<a id="sym-779087"></a>

## SdfMapEditProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 738 · function

```
bool SdfMapEditProxy::_Validate()
```

AST · строки 738–747

```
740 Если (_ConstData() && !IsExpired())
741   Возвращает true
743 Иначе
744   Вызывает TF_CODING_ERROR("Editing an invalid map proxy")
745   Возвращает false
```

<a id="sym-779088"></a>

## SdfMapEditProxy::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 749 · function

```
bool SdfMapEditProxy::_Validate() const
```

AST · строки 749–758

```
751 Если (_ConstData() && !IsExpired())
752   Возвращает true
754 Иначе
755   Вызывает TF_CODING_ERROR("Accessing an invalid map proxy")
756   Возвращает false
```

<a id="sym-779089"></a>

## SdfMapEditProxy::_Data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 760 · function

```
Type * SdfMapEditProxy::_Data()
```

AST · строки 760–763

```
762 Возвращает _editor ? _editor->GetData() : NULL
```

<a id="sym-779090"></a>

## SdfMapEditProxy::_ConstData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 765 · function

```
const Type * SdfMapEditProxy::_ConstData() const
```

AST · строки 765–768

```
767 Возвращает _editor ? _editor->GetData() : NULL
```

<a id="sym-779091"></a>

## SdfMapEditProxy::_Owner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 770 · function

```
SdfSpecHandle SdfMapEditProxy::_Owner() const
```

AST · строки 770–773

```
772 Возвращает _editor ? _editor->GetOwner() : SdfSpecHandle()
```

<a id="sym-779092"></a>

## SdfMapEditProxy::_Location

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 775 · function

```
std::string SdfMapEditProxy::_Location() const
```

AST · строки 775–778

```
777 Возвращает _editor ? _editor->GetLocation() : std::string()
```

<a id="sym-779093"></a>

## SdfMapEditProxy::_CompareEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 780 · function

```
bool SdfMapEditProxy::_CompareEqual(const Type & other) const
```

AST · строки 780–795

```
782 Если (_ConstData()->size() < other.size())
783   Возвращает false
785 Если (_ConstData()->size() > other.size())
786   Возвращает false
790 Объявляет — const Type& x = ValuePolicy::CanonicalizeType(_Owner(), other);
791 Объявляет — std::pair<const_inner_iterator, const_inner_iterator> result = std::mismatch(_ConstData()->begin(), _ConstData()->end(), x.begin());
794 Возвращает result.first == _ConstData()->end()
```

<a id="sym-779094"></a>

## SdfMapEditProxy::_Compare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 797 · function

```
int SdfMapEditProxy::_Compare(const Type & other) const
```

AST · строки 797–820

```
799 Если (_ConstData()->size() < other.size())
800   Возвращает -1
802 Если (_ConstData()->size() > other.size())
803   Возвращает 1
807 Объявляет — const Type& x = ValuePolicy::CanonicalizeType(_Owner(), other);
808 Объявляет — std::pair<const_inner_iterator, const_inner_iterator> result = std::mismatch(_ConstData()->begin(), _ConstData()->end(), x.begin());
811 Если (*result.first < *result.second)
812   Возвращает -1
814 Иначе
814   Если (*result.first > *result.second)
815     Возвращает 1
817   Иначе
818     Возвращает 0
```

<a id="sym-779095"></a>

## SdfMapEditProxy::_CompareEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 823 · function

```
bool SdfMapEditProxy::_CompareEqual(const D & other) const
```

AST · строки 823–827

```
826 Возвращает _CompareEqual(Type(other.begin(), other.end()))
```

<a id="sym-779096"></a>

## SdfMapEditProxy::_Compare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 830 · function

```
int SdfMapEditProxy::_Compare(const D & other) const
```

AST · строки 830–834

```
833 Возвращает _Compare(Type(other.begin(), other.end()))
```

<a id="sym-779097"></a>

## SdfMapEditProxy::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 836 · function

```
mapped_type SdfMapEditProxy::_Get(const Type * data,const inner_iterator & i)
```

AST · строки 836–849

```
838 Если (_Validate())
839   Если (data == _ConstData())
840     Возвращает i->second
842   Иначе
845     Возвращает _ConstData()->find(i->first)->second
848 Возвращает mapped_type()
```

<a id="sym-779098"></a>

## SdfMapEditProxy::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 851 · function

```
const value_type & SdfMapEditProxy::_Get(const Type * data,const const_inner_iterator & i) const
```

Границы Ctags · строки 851–857

```
856 Возвращает (data == _ConstData()) ? *i : *_ConstData()->find(i->first)
```

<a id="sym-779099"></a>

## SdfMapEditProxy::_Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 859 · function

```
void SdfMapEditProxy::_Copy(const Type & other)
```

AST · строки 859–884

```
861 Если (_Validate())
867   Объявляет — Type canonicalOther;
868   Вложенное определение — TF_FOR_ALL(it, other) {
880   Если (_ValidateCopy(canonicalOther))
881     Вызывает _editor->Copy(canonicalOther)
```

<a id="sym-779100"></a>

## SdfMapEditProxy::_ValidateCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 886 · function

```
bool SdfMapEditProxy::_ValidateCopy(const Type & other)
```

AST · строки 886–906

```
888 Объявляет — SdfSpecHandle owner = _Owner();
889 Если (owner && !owner->PermissionToEdit())
890   Вызывает TF_CODING_ERROR("Can't copy to %s: Permission denied.", _Location().c_str())
892   Возвращает false
895 Если (other.empty())
896   Возвращает true
899 Вложенное определение — TF_FOR_ALL(it, other) {
905 Возвращает true
```

<a id="sym-779101"></a>

## SdfMapEditProxy::_Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 909 · function

```
void SdfMapEditProxy::_Set(const Type * data,const inner_iterator & i,const U & value)
```

AST · строки 909–918

```
911 Если (_Validate())
912   Объявляет — const mapped_type& x = ValuePolicy::CanonicalizeValue(_Owner(), value);
914   Если (_ValidateSet(i->first, x))
915     Вызывает _editor->Set(i->first, x)
```

<a id="sym-779102"></a>

## SdfMapEditProxy::_ValidateSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 920 · function

```
bool SdfMapEditProxy::_ValidateSet(const key_type & key,const mapped_type & value)
```

AST · строки 920–940

```
922 Объявляет — SdfSpecHandle owner = _Owner();
923 Если (owner && !owner->PermissionToEdit())
924   Вызывает TF_CODING_ERROR("Can't set value in %s: Permission denied.", _Location().c_str())
926   Возвращает false
929 Если (SdfAllowed allowed = _editor->IsValidValue(value))
932 Иначе
933   Вызывает TF_CODING_ERROR("Can't set value in %s: %s", _Location().c_str(), allowed.GetWhyNot().c_str())
936   Возвращает false
939 Возвращает true
```

<a id="sym-779103"></a>

## SdfMapEditProxy::_Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 942 · function

```
std::pair<iterator,bool> SdfMapEditProxy::_Insert(const value_type & value)
```

AST · строки 942–956

```
944 Если (_Validate())
945   Объявляет — const value_type& v = ValuePolicy::CanonicalizePair(_Owner(), value);
946   Если (_ValidateInsert(v))
947     Объявляет — std::pair<inner_iterator, bool> status = _editor->Insert(v);
948     Возвращает std::make_pair(iterator(this, _Data(), status.first), status.second)
951   Иначе
952     Возвращает std::make_pair(iterator(), false)
955 Возвращает std::make_pair(iterator(), false)
```

<a id="sym-779104"></a>

## SdfMapEditProxy::_ValidateInsert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 958 · function

```
bool SdfMapEditProxy::_ValidateInsert(const value_type & value)
```

AST · строки 958–988

```
960 Объявляет — SdfSpecHandle owner = _Owner();
961 Если (owner && !owner->PermissionToEdit())
962   Вызывает TF_CODING_ERROR("Can't insert value in %s: Permission denied.", _Location().c_str())
964   Возвращает false
967 Если (SdfAllowed allowed = _editor->IsValidKey(value.first))
970 Иначе
971   Вызывает TF_CODING_ERROR("Can't insert key in %s: %s", _Location().c_str(), allowed.GetWhyNot().c_str())
974   Возвращает false
977 Если (SdfAllowed allowed = _editor->IsValidValue(value.second))
980 Иначе
981   Вызывает TF_CODING_ERROR("Can't insert value in %s: %s", _Location().c_str(), allowed.GetWhyNot().c_str())
984   Возвращает false
987 Возвращает true
```

<a id="sym-779105"></a>

## SdfMapEditProxy::_Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 990 · function

```
void SdfMapEditProxy::_Erase(const key_type & key)
```

AST · строки 990–995

```
992 Если (_Validate() && _ValidateErase(key))
993   Вызывает _editor->Erase(key)
```

<a id="sym-779106"></a>

## SdfMapEditProxy::_ValidateErase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 997 · function

```
bool SdfMapEditProxy::_ValidateErase(const key_type & key)
```

AST · строки 997–1007

```
999 Объявляет — SdfSpecHandle owner = _Owner();
1000 Если (owner && !owner->PermissionToEdit())
1001   Вызывает TF_CODING_ERROR("Can't erase value from %s: Permission denied.", _Location().c_str())
1003   Возвращает false
1006 Возвращает true
```

<a id="sym-779107"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditProxy.h, строка 1018 · prototype

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

Явное объявление · строки 1018–1018

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-779108"></a>

## Sdf_MapEditor::~Sdf_MapEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 34 · prototype

```
Sdf_MapEditor::~Sdf_MapEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-779109"></a>

## Sdf_MapEditor::GetLocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 38 · prototype

```
std::string Sdf_MapEditor::GetLocation() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779110"></a>

## Sdf_MapEditor::GetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 41 · prototype

```
SdfSpecHandle Sdf_MapEditor::GetOwner() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779111"></a>

## Sdf_MapEditor::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 44 · prototype

```
bool Sdf_MapEditor::IsExpired() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779112"></a>

## Sdf_MapEditor::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 47 · prototype

```
const MapType * Sdf_MapEditor::GetData() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779113"></a>

## Sdf_MapEditor::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 53 · prototype

```
MapType * Sdf_MapEditor::GetData()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779114"></a>

## Sdf_MapEditor::Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 58 · prototype

```
void Sdf_MapEditor::Copy(const MapType & other)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779115"></a>

## Sdf_MapEditor::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 59 · prototype

```
void Sdf_MapEditor::Set(const key_type & key,const mapped_type & other)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779116"></a>

## Sdf_MapEditor::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 60 · prototype

```
std::pair<iterator,bool> Sdf_MapEditor::Insert(const value_type & value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779117"></a>

## Sdf_MapEditor::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 61 · prototype

```
bool Sdf_MapEditor::Erase(const key_type & key)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779118"></a>

## Sdf_MapEditor::IsValidKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 63 · prototype

```
SdfAllowed Sdf_MapEditor::IsValidKey(const key_type & key) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779119"></a>

## Sdf_MapEditor::IsValidValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 64 · prototype

```
SdfAllowed Sdf_MapEditor::IsValidValue(const mapped_type & value) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779120"></a>

## Sdf_MapEditor::Sdf_MapEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 69 · prototype

```
Sdf_MapEditor::Sdf_MapEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-779121"></a>

## Sdf_CreateMapEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/mapEditor.h, строка 75 · prototype

```
std::unique_ptr<Sdf_MapEditor<T>> Sdf_CreateMapEditor(const SdfSpecHandle & owner,const TfToken & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-779122"></a>

## SdfNamespaceEdit::SdfNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 42 · function

```
SdfNamespaceEdit::SdfNamespaceEdit()
```

AST · строки 42–42

```
42 Инициализирует — : index(AtEnd)
42 Пустое тело функции.
```

<a id="sym-779123"></a>

## SdfNamespaceEdit::SdfNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 45 · function

```
SdfNamespaceEdit::SdfNamespaceEdit(const Path & currentPath_,const Path & newPath_,Index index_=AtEnd)
```

AST · строки 45–47

```
46 Инициализирует — : currentPath(currentPath_), newPath(newPath_), index(index_)
47 Пустое тело функции.
```

<a id="sym-779124"></a>

## SdfNamespaceEdit::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 50 · function

```
This SdfNamespaceEdit::Remove(const Path & currentPath)
```

AST · строки 50–53

```
52 Возвращает This(currentPath, Path::EmptyPath())
```

<a id="sym-779125"></a>

## SdfNamespaceEdit::Rename

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 57 · function

```
This SdfNamespaceEdit::Rename(const Path & currentPath,const TfToken & name)
```

AST · строки 57–60

```
59 Возвращает This(currentPath, currentPath.ReplaceName(name), Same)
```

<a id="sym-779126"></a>

## SdfNamespaceEdit::Reorder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 64 · function

```
This SdfNamespaceEdit::Reorder(const Path & currentPath,Index index)
```

Возвращает результат This с аргументами currentPath, currentPath, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает This(currentPath, currentPath, index)
```

<a id="sym-779127"></a>

## SdfNamespaceEdit::Reparent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 71 · function

```
This SdfNamespaceEdit::Reparent(const Path & currentPath,const Path & newParentPath,Index index)
```

AST · строки 71–79

```
75 Возвращает This(currentPath, currentPath.ReplacePrefix(currentPath.GetParentPath(), newParentPath), index)
```

<a id="sym-779128"></a>

## SdfNamespaceEdit::ReparentAndRename

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 84 · function

```
This SdfNamespaceEdit::ReparentAndRename(const Path & currentPath,const Path & newParentPath,const TfToken & name,Index index)
```

AST · строки 84–94

```
89 Возвращает This(currentPath, currentPath.ReplacePrefix(currentPath.GetParentPath(), newParentPath). ReplaceName(name), index)
```

<a id="sym-779129"></a>

## SdfNamespaceEdit::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 96 · prototype

```
SDF_API bool SdfNamespaceEdit::operator ==(const This & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779130"></a>

## SdfNamespaceEdit::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 97 · prototype

```
SDF_API bool SdfNamespaceEdit::operator !=(const This & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779131"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 108 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfNamespaceEdit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779132"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 109 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfNamespaceEditVector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779133"></a>

## SdfNamespaceEditDetail::SdfNamespaceEditDetail

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 124 · prototype

```
SDF_API SdfNamespaceEditDetail::SdfNamespaceEditDetail()
```

Реализация для этой записи пока не установлена.

<a id="sym-779134"></a>

## SdfNamespaceEditDetail::SdfNamespaceEditDetail

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 125 · prototype

```
SDF_API SdfNamespaceEditDetail::SdfNamespaceEditDetail(Result,const SdfNamespaceEdit & edit,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-779135"></a>

## SdfNamespaceEditDetail::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 128 · prototype

```
SDF_API bool SdfNamespaceEditDetail::operator ==(const SdfNamespaceEditDetail & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779136"></a>

## SdfNamespaceEditDetail::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 129 · prototype

```
SDF_API bool SdfNamespaceEditDetail::operator !=(const SdfNamespaceEditDetail & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779137"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 140 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfNamespaceEditDetail &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779138"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 141 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfNamespaceEditDetailVector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779139"></a>

## CombineResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 146 · function

```
SdfNamespaceEditDetail::Result CombineResult(SdfNamespaceEditDetail::Result lhs,SdfNamespaceEditDetail::Result rhs)
```

AST · строки 146–151

```
150 Возвращает lhs < rhs ? lhs : rhs
```

<a id="sym-779140"></a>

## CombineError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 156 · function

```
SdfNamespaceEditDetail::Result CombineError(SdfNamespaceEditDetail::Result)
```

AST · строки 156–159

```
158 Возвращает SdfNamespaceEditDetail::Error
```

<a id="sym-779141"></a>

## CombineUnbatched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 164 · function

```
SdfNamespaceEditDetail::Result CombineUnbatched(SdfNamespaceEditDetail::Result other)
```

Возвращает результат CombineResult с аргументами other, SdfNamespaceEditDetail::Unbatched. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает CombineResult(other, SdfNamespaceEditDetail::Unbatched)
```

<a id="sym-779142"></a>

## SdfBatchNamespaceEdit::SdfBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 197 · prototype

```
SDF_API SdfBatchNamespaceEdit::SdfBatchNamespaceEdit()
```

Комментарий исходника

```
Create an empty sequence of edits.
```

<a id="sym-779143"></a>

## SdfBatchNamespaceEdit::SdfBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 198 · prototype

```
SDF_API SdfBatchNamespaceEdit::SdfBatchNamespaceEdit(const SdfBatchNamespaceEdit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779144"></a>

## SdfBatchNamespaceEdit::SdfBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 199 · prototype

```
SDF_API SdfBatchNamespaceEdit::SdfBatchNamespaceEdit(const SdfNamespaceEditVector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779145"></a>

## SdfBatchNamespaceEdit::~SdfBatchNamespaceEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 200 · prototype

```
SDF_API SdfBatchNamespaceEdit::~SdfBatchNamespaceEdit()
```

Реализация для этой записи пока не установлена.

<a id="sym-779146"></a>

## SdfBatchNamespaceEdit::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 202 · prototype

```
SDF_API SdfBatchNamespaceEdit & SdfBatchNamespaceEdit::operator =(const SdfBatchNamespaceEdit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779147"></a>

## SdfBatchNamespaceEdit::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 205 · function

```
void SdfBatchNamespaceEdit::Add(const SdfNamespaceEdit & edit)
```

Передаёт управление _edits.push_back с аргументами edit. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает _edits.push_back(edit)
```

<a id="sym-779148"></a>

## SdfBatchNamespaceEdit::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 211 · function

```
void SdfBatchNamespaceEdit::Add(const SdfNamespaceEdit::Path & currentPath,const SdfNamespaceEdit::Path & newPath,SdfNamespaceEdit::Index index=SdfNamespaceEdit::AtEnd)
```

AST · строки 211–216

```
215 Вызывает Add(SdfNamespaceEdit(currentPath, newPath, index))
```

<a id="sym-779149"></a>

## SdfBatchNamespaceEdit::GetEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 219 · function

```
const SdfNamespaceEditVector & SdfBatchNamespaceEdit::GetEdits() const
```

Границы Ctags · строки 219–222

```
221 Возвращает _edits
```

<a id="sym-779150"></a>

## SdfBatchNamespaceEdit::Process

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/namespaceEdit.h, строка 270 · prototype

```
SDF_API bool SdfBatchNamespaceEdit::Process(SdfNamespaceEditVector * processedEdits,const HasObjectAtPath & hasObjectAtPath,const CanEdit & canEdit,SdfNamespaceEditDetailVector * details=NULL,bool fixBackpointers=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779151"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 19 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-779152"></a>

## SdfNotice::Base::~Base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 34 · prototype

```
SDF_API SdfNotice::Base::~Base()
```

Реализация для этой записи пока не установлена.

<a id="sym-779153"></a>

## SdfNotice::BaseLayersDidChange::BaseLayersDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 43 · function

```
SdfNotice::BaseLayersDidChange::BaseLayersDidChange(const SdfLayerChangeListVec & changeVec,size_t serialNumber)
```

AST · строки 43–47

```
45 Инициализирует — : _vec(&changeVec) , _serialNumber(serialNumber)
47 Пустое тело функции.
```

<a id="sym-779154"></a>

## SdfNotice::BaseLayersDidChange::GetLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 54 · prototype

```
SDF_API SdfLayerHandleVector SdfNotice::BaseLayersDidChange::GetLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779155"></a>

## SdfNotice::BaseLayersDidChange::GetChangeListVec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 57 · function

```
const SdfLayerChangeListVec & SdfNotice::BaseLayersDidChange::GetChangeListVec() const
```

Границы Ctags · строки 57–57

```
57 Возвращает *_vec
```

<a id="sym-779156"></a>

## SdfNotice::BaseLayersDidChange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 59 · function

```
const_iterator SdfNotice::BaseLayersDidChange::begin() const
```

Возвращает результат _vec->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает _vec->begin()
```

<a id="sym-779157"></a>

## SdfNotice::BaseLayersDidChange::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 60 · function

```
const_iterator SdfNotice::BaseLayersDidChange::cbegin() const
```

Возвращает результат _vec->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает _vec->cbegin()
```

<a id="sym-779158"></a>

## SdfNotice::BaseLayersDidChange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 61 · function

```
const_iterator SdfNotice::BaseLayersDidChange::end() const
```

Возвращает результат _vec->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает _vec->end()
```

<a id="sym-779159"></a>

## SdfNotice::BaseLayersDidChange::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 62 · function

```
const_iterator SdfNotice::BaseLayersDidChange::cend() const
```

Возвращает результат _vec->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает _vec->cend()
```

<a id="sym-779160"></a>

## SdfNotice::BaseLayersDidChange::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 64 · function

```
const_iterator SdfNotice::BaseLayersDidChange::find(SdfLayerHandle const & layer) const
```

AST · строки 64–70

```
65 Возвращает std::find_if( begin(), end(), [&layer](SdfLayerChangeListVec::value_type const &p) { return p.first == layer; })
```

<a id="sym-779161"></a>

## SdfNotice::BaseLayersDidChange::find::__anon4b31defd0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 67 · function

```
SdfNotice::BaseLayersDidChange::find::__anon4b31defd0102(SdfLayerChangeListVec::value_type const &p)
```

Лямбда AST · строки 67–69

```
67 Захват лямбды — [&layer]
68 Возвращает p.first == layer
```

<a id="sym-779162"></a>

## SdfNotice::BaseLayersDidChange::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 72 · function

```
bool SdfNotice::BaseLayersDidChange::count(SdfLayerHandle const & layer) const
```

AST · строки 72–74

```
73 Возвращает find(layer) != end()
```

<a id="sym-779163"></a>

## SdfNotice::BaseLayersDidChange::GetSerialNumber

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 77 · function

```
size_t SdfNotice::BaseLayersDidChange::GetSerialNumber() const
```

AST · строки 77–77

```
77 Возвращает _serialNumber
```

<a id="sym-779164"></a>

## SdfNotice::LayersDidChangeSentPerLayer::LayersDidChangeSentPerLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 96 · function

```
SdfNotice::LayersDidChangeSentPerLayer::LayersDidChangeSentPerLayer(const SdfLayerChangeListVec & changeVec,size_t serialNumber)
```

AST · строки 96–98

```
98 Инициализирует — : BaseLayersDidChange(changeVec, serialNumber)
98 Пустое тело функции.
```

<a id="sym-779165"></a>

## SdfNotice::LayersDidChangeSentPerLayer::~LayersDidChangeSentPerLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 99 · prototype

```
SDF_API SdfNotice::LayersDidChangeSentPerLayer::~LayersDidChangeSentPerLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-779166"></a>

## SdfNotice::LayersDidChange::LayersDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 109 · function

```
SdfNotice::LayersDidChange::LayersDidChange(const SdfLayerChangeListVec & changeVec,size_t serialNumber)
```

AST · строки 109–111

```
111 Инициализирует — : BaseLayersDidChange(changeVec, serialNumber)
111 Пустое тело функции.
```

<a id="sym-779167"></a>

## SdfNotice::LayersDidChange::~LayersDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 112 · prototype

```
SDF_API SdfNotice::LayersDidChange::~LayersDidChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-779168"></a>

## SdfNotice::LayerInfoDidChange::LayerInfoDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 121 · function

```
SdfNotice::LayerInfoDidChange::LayerInfoDidChange(const TfToken & key)
```

AST · строки 121–122

```
121 Инициализирует — : _key(key)
122 Пустое тело функции.
```

<a id="sym-779169"></a>

## SdfNotice::LayerInfoDidChange::~LayerInfoDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 123 · prototype

```
SDF_API SdfNotice::LayerInfoDidChange::~LayerInfoDidChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-779170"></a>

## SdfNotice::LayerInfoDidChange::key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 126 · function

```
const TfToken & SdfNotice::LayerInfoDidChange::key() const
```

Границы Ctags · строки 126–126

```
126 Возвращает _key
```

<a id="sym-779171"></a>

## SdfNotice::LayerIdentifierDidChange::LayerIdentifierDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 138 · prototype

```
SDF_API SdfNotice::LayerIdentifierDidChange::LayerIdentifierDidChange(const std::string & oldIdentifier,const std::string & newIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-779172"></a>

## SdfNotice::LayerIdentifierDidChange::~LayerIdentifierDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 141 · prototype

```
SDF_API SdfNotice::LayerIdentifierDidChange::~LayerIdentifierDidChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-779173"></a>

## SdfNotice::LayerIdentifierDidChange::GetOldIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 144 · function

```
const std::string & SdfNotice::LayerIdentifierDidChange::GetOldIdentifier() const
```

Границы Ctags · строки 144–144

```
144 Возвращает _oldId
```

<a id="sym-779174"></a>

## SdfNotice::LayerIdentifierDidChange::GetNewIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 147 · function

```
const std::string & SdfNotice::LayerIdentifierDidChange::GetNewIdentifier() const
```

Границы Ctags · строки 147–147

```
147 Возвращает _newId
```

<a id="sym-779175"></a>

## SdfNotice::LayerDidReplaceContent::~LayerDidReplaceContent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 160 · prototype

```
SDF_API SdfNotice::LayerDidReplaceContent::~LayerDidReplaceContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-779176"></a>

## SdfNotice::LayerDidReloadContent::~LayerDidReloadContent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 167 · prototype

```
SDF_API SdfNotice::LayerDidReloadContent::~LayerDidReloadContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-779177"></a>

## SdfNotice::LayerDidSaveLayerToFile::~LayerDidSaveLayerToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 176 · prototype

```
SDF_API SdfNotice::LayerDidSaveLayerToFile::~LayerDidSaveLayerToFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-779178"></a>

## SdfNotice::LayerDirtinessChanged::~LayerDirtinessChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 186 · prototype

```
SDF_API SdfNotice::LayerDirtinessChanged::~LayerDirtinessChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-779179"></a>

## SdfNotice::LayerMutenessChanged::LayerMutenessChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 197 · function

```
SdfNotice::LayerMutenessChanged::LayerMutenessChanged(const std::string & layerPath,bool wasMuted)
```

AST · строки 197–200

```
198 Инициализирует — : _layerPath(layerPath) , _wasMuted(wasMuted)
200 Пустое тело функции.
```

<a id="sym-779180"></a>

## SdfNotice::LayerMutenessChanged::~LayerMutenessChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 202 · prototype

```
SDF_API SdfNotice::LayerMutenessChanged::~LayerMutenessChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-779181"></a>

## SdfNotice::LayerMutenessChanged::GetLayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 205 · function

```
const std::string & SdfNotice::LayerMutenessChanged::GetLayerPath() const
```

Границы Ctags · строки 205–205

```
205 Возвращает _layerPath
```

<a id="sym-779182"></a>

## SdfNotice::LayerMutenessChanged::WasMuted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/notice.h, строка 208 · function

```
bool SdfNotice::LayerMutenessChanged::WasMuted() const
```

AST · строки 208–208

```
208 Возвращает _wasMuted
```

<a id="sym-779183"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/opaqueValue.h, строка 34 · function

```
bool operator ==(SdfOpaqueValue const &,SdfOpaqueValue const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-779184"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/opaqueValue.h, строка 40 · function

```
bool operator !=(SdfOpaqueValue const &,SdfOpaqueValue const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-779185"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/opaqueValue.h, строка 45 · function

```
size_t hash_value(SdfOpaqueValue const &)
```

AST · строки 45–50

```
49 Возвращает 9
```

<a id="sym-779186"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/opaqueValue.h, строка 52 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,SdfOpaqueValue const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779187"></a>

## TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 41 · prototype

```
void TfDelegatedCountIncrement(Sdf_PathNode const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-779188"></a>

## TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 42 · prototype

```
void TfDelegatedCountDecrement(Sdf_PathNode const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-779189"></a>

## Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 77 · function

```
Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-779190"></a>

## Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 80 · function

```
Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl(Sdf_PathNode const * p,bool add_ref=true)
```

AST · строки 80–85

```
81 Инициализирует — : _poolHandle(Handle::GetHandle(reinterpret_cast<char const *>(p)))
82 Если (p && add_ref)
83   Вызывает _AddRef(p)
```

<a id="sym-779191"></a>

## Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 88 · function

```
Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl(Handle h,bool add_ref=true)
```

AST · строки 88–93

```
89 Инициализирует — : _poolHandle(h)
90 Если (h && add_ref)
91   Вызывает _AddRef()
```

<a id="sym-779192"></a>

## Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 95 · function

```
Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl(Sdf_PathNodeHandleImpl const & rhs)
```

AST · строки 95–100

```
96 Инициализирует — : _poolHandle(rhs._poolHandle)
97 Если (_poolHandle)
98   Вызывает _AddRef()
```

<a id="sym-779193"></a>

## Sdf_PathNodeHandleImpl::~Sdf_PathNodeHandleImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 102 · function

```
Sdf_PathNodeHandleImpl::~Sdf_PathNodeHandleImpl()
```

AST · строки 102–106

```
103 Если (_poolHandle)
104   Вызывает _DecRef()
```

<a id="sym-779194"></a>

## Sdf_PathNodeHandleImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 109 · function

```
Sdf_PathNodeHandleImpl & Sdf_PathNodeHandleImpl::operator =(Sdf_PathNodeHandleImpl const & rhs)
```

AST · строки 109–115

```
110 Если (Counted && *this == rhs)
111   Возвращает *this
113 Вызывает this_type(rhs).swap(*this)
114 Возвращает *this
```

<a id="sym-779195"></a>

## Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 117 · function

```
Sdf_PathNodeHandleImpl::Sdf_PathNodeHandleImpl(Sdf_PathNodeHandleImpl && rhs)
```

AST · строки 117–120

```
118 Инициализирует — : _poolHandle(rhs._poolHandle)
119 Записывает в rhs._poolHandle значение nullptr
```

<a id="sym-779196"></a>

## Sdf_PathNodeHandleImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 123 · function

```
Sdf_PathNodeHandleImpl & Sdf_PathNodeHandleImpl::operator =(Sdf_PathNodeHandleImpl && rhs)
```

AST · строки 123–126

```
124 Вызывает this_type(std::move(rhs)).swap(*this)
125 Возвращает *this
```

<a id="sym-779197"></a>

## Sdf_PathNodeHandleImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 129 · function

```
Sdf_PathNodeHandleImpl & Sdf_PathNodeHandleImpl::operator =(Sdf_PathNode const * rhs)
```

AST · строки 129–132

```
130 Вызывает this_type(rhs).swap(*this)
131 Возвращает *this
```

<a id="sym-779198"></a>

## Sdf_PathNodeHandleImpl::reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 134 · function

```
void Sdf_PathNodeHandleImpl::reset()
```

AST · строки 134–136

```
135 Записывает в _poolHandle значение Handle { nullptr }
```

<a id="sym-779199"></a>

## Sdf_PathNodeHandleImpl::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 139 · function

```
Sdf_PathNode const * Sdf_PathNodeHandleImpl::get() const
```

AST · строки 139–141

```
140 Возвращает reinterpret_cast<Sdf_PathNode *>(_poolHandle.GetPtr())
```

<a id="sym-779200"></a>

## Sdf_PathNodeHandleImpl::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 144 · function

```
Sdf_PathNode const & Sdf_PathNodeHandleImpl::operator *() const
```

AST · строки 144–146

```
145 Возвращает *get()
```

<a id="sym-779201"></a>

## Sdf_PathNodeHandleImpl::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 149 · function

```
Sdf_PathNode const * Sdf_PathNodeHandleImpl::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает get()
```

<a id="sym-779202"></a>

## Sdf_PathNodeHandleImpl::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 153 · function

```
Sdf_PathNodeHandleImpl::operator bool() const
```

Границы Ctags · строки 153–155

```
154 Возвращает static_cast<bool>(_poolHandle)
```

<a id="sym-779203"></a>

## Sdf_PathNodeHandleImpl::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 157 · function

```
void Sdf_PathNodeHandleImpl::swap(Sdf_PathNodeHandleImpl & rhs)
```

Передаёт управление _poolHandle.swap с аргументами rhs._poolHandle. Сам вызов записан как отдельная инструкция.

AST · строки 157–159

```
158 Вызывает _poolHandle.swap(rhs._poolHandle)
```

<a id="sym-779204"></a>

## Sdf_PathNodeHandleImpl::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 161 · function

```
bool Sdf_PathNodeHandleImpl::operator ==(Sdf_PathNodeHandleImpl const & rhs) const
```

Результат определяет оператор == для левого операнда _poolHandle и правого операнда rhs._poolHandle.

AST · строки 161–163

```
162 Возвращает _poolHandle == rhs._poolHandle
```

<a id="sym-779205"></a>

## Sdf_PathNodeHandleImpl::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 164 · function

```
bool Sdf_PathNodeHandleImpl::operator !=(Sdf_PathNodeHandleImpl const & rhs) const
```

Результат определяет оператор != для левого операнда _poolHandle и правого операнда rhs._poolHandle.

AST · строки 164–166

```
165 Возвращает _poolHandle != rhs._poolHandle
```

<a id="sym-779206"></a>

## Sdf_PathNodeHandleImpl::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 167 · function

```
bool Sdf_PathNodeHandleImpl::operator <(Sdf_PathNodeHandleImpl const & rhs) const
```

Результат определяет оператор < для левого операнда _poolHandle и правого операнда rhs._poolHandle.

AST · строки 167–169

```
168 Возвращает _poolHandle < rhs._poolHandle
```

<a id="sym-779207"></a>

## Sdf_PathNodeHandleImpl::_AddRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 172 · function

```
void Sdf_PathNodeHandleImpl::_AddRef(Sdf_PathNode const * p) const
```

AST · строки 172–176

```
173 Если (Counted)
174   Вызывает TfDelegatedCountIncrement(p)
```

<a id="sym-779208"></a>

## Sdf_PathNodeHandleImpl::_AddRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 178 · function

```
void Sdf_PathNodeHandleImpl::_AddRef() const
```

AST · строки 178–180

```
179 Вызывает _AddRef(get())
```

<a id="sym-779209"></a>

## Sdf_PathNodeHandleImpl::_DecRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 182 · function

```
void Sdf_PathNodeHandleImpl::_DecRef() const
```

AST · строки 182–186

```
183 Если (Counted)
184   Вызывает TfDelegatedCountDecrement(get())
```

<a id="sym-779210"></a>

## VT_TYPE_IS_CHEAP_TO_COPY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 204 · prototype

```
VT_TYPE_IS_CHEAP_TO_COPY(class SdfPath)
```

[Одноимённые определения макроса](macros.md#macro-2026)

Комментарий исходника

```
Tell VtValue that SdfPath is cheap to copy.
```

<a id="sym-779211"></a>

## SdfPath::EmptyPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 284 · prototype

```
SDF_API const SdfPath & SdfPath::EmptyPath()
```

Комментарий исходника

```
The empty path value, equivalent to SdfPath().
```

<a id="sym-779212"></a>

## SdfPath::AbsoluteRootPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 288 · prototype

```
SDF_API const SdfPath & SdfPath::AbsoluteRootPath()
```

Комментарий исходника

```
The absolute path representing the top of the
namespace hierarchy.
```

<a id="sym-779213"></a>

## SdfPath::ReflexiveRelativePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 291 · prototype

```
SDF_API const SdfPath & SdfPath::ReflexiveRelativePath()
```

Комментарий исходника

```
The relative path representing "self".
```

<a id="sym-779214"></a>

## SdfPath::SdfPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 298 · prototype

```
SdfPath::SdfPath()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779215"></a>

## SdfPath::SdfPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 316 · prototype

```
SDF_API SdfPath::SdfPath(const std::string & path)
```

Комментарий исходника

```
Creates a path from the given string.

If the given string is not a well-formed path, this will raise
a Tf error.  Note that passing an empty std::string() will also
raise an error; the correct way to get the empty path is SdfPath().

Internal dot-dots will be resolved by removing the first dot-dot,
the element preceding it, and repeating until no internal dot-dots
remain.

Note that most often new paths are expected to be created by
asking existing paths to return modified versions of themselves.

XXX  We may want to revisit the behavior when constructing
a path with an empty string ("") to accept it without error and
return EmptyPath.
```

<a id="sym-779216"></a>

## SdfPath::GetPathElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 324 · prototype

```
SDF_API size_t SdfPath::GetPathElementCount() const
```

Комментарий исходника

```
Returns the number of path elements in this path.
```

<a id="sym-779217"></a>

## SdfPath::IsAbsolutePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 327 · prototype

```
SDF_API bool SdfPath::IsAbsolutePath() const
```

Комментарий исходника

```
Returns whether the path is absolute.
```

<a id="sym-779218"></a>

## SdfPath::IsAbsoluteRootPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 330 · prototype

```
SDF_API bool SdfPath::IsAbsoluteRootPath() const
```

Комментарий исходника

```
Return true if this path is the AbsoluteRootPath().
```

<a id="sym-779219"></a>

## SdfPath::IsPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 333 · prototype

```
SDF_API bool SdfPath::IsPrimPath() const
```

Комментарий исходника

```
Returns whether the path identifies a prim.
```

<a id="sym-779220"></a>

## SdfPath::IsAbsoluteRootOrPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 336 · prototype

```
SDF_API bool SdfPath::IsAbsoluteRootOrPrimPath() const
```

Комментарий исходника

```
Returns whether the path identifies a prim or the absolute root.
```

<a id="sym-779221"></a>

## SdfPath::IsRootPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 342 · prototype

```
SDF_API bool SdfPath::IsRootPrimPath() const
```

Комментарий исходника

```
Returns whether the path identifies a root prim.

the path must be absolute and have a single element
(for example <c>/foo</c>).
```

<a id="sym-779222"></a>

## SdfPath::IsPropertyPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 349 · prototype

```
SDF_API bool SdfPath::IsPropertyPath() const
```

Комментарий исходника

```
Returns whether the path identifies a property.

A relational attribute is considered to be a property, so this
method will return true for relational attributes as well
as properties of prims.
```

<a id="sym-779223"></a>

## SdfPath::IsPrimPropertyPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 354 · prototype

```
SDF_API bool SdfPath::IsPrimPropertyPath() const
```

Комментарий исходника

```
Returns whether the path identifies a prim's property.

A relational attribute is not a prim property.
```

<a id="sym-779224"></a>

## SdfPath::IsNamespacedPropertyPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 359 · prototype

```
SDF_API bool SdfPath::IsNamespacedPropertyPath() const
```

Комментарий исходника

```
Returns whether the path identifies a namespaced property.

A namespaced property has colon embedded in its name.
```

<a id="sym-779225"></a>

## SdfPath::IsPrimVariantSelectionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 363 · prototype

```
SDF_API bool SdfPath::IsPrimVariantSelectionPath() const
```

Комментарий исходника

```
Returns whether the path identifies a variant selection for a
prim.
```

<a id="sym-779226"></a>

## SdfPath::IsPrimOrPrimVariantSelectionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 367 · prototype

```
SDF_API bool SdfPath::IsPrimOrPrimVariantSelectionPath() const
```

Комментарий исходника

```
Return true if this path is a prim path or is a prim variant
selection path.
```

<a id="sym-779227"></a>

## SdfPath::ContainsPrimVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 371 · prototype

```
SDF_API bool SdfPath::ContainsPrimVariantSelection() const
```

Комментарий исходника

```
Returns whether the path or any of its parent paths identifies
a variant selection for a prim.
```

<a id="sym-779228"></a>

## SdfPath::ContainsPropertyElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 378 · function

```
bool SdfPath::ContainsPropertyElements() const
```

AST · строки 378–380

```
379 Возвращает static_cast<bool>(_propPart)
```

<a id="sym-779229"></a>

## SdfPath::ContainsTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 384 · prototype

```
SDF_API bool SdfPath::ContainsTargetPath() const
```

Комментарий исходника

```
Return true if this path is or has a prefix that's a target path or a
mapper path.
```

<a id="sym-779230"></a>

## SdfPath::IsRelationalAttributePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 389 · prototype

```
SDF_API bool SdfPath::IsRelationalAttributePath() const
```

Комментарий исходника

```
Returns whether the path identifies a relational attribute.

If this is true, IsPropertyPath() will also be true.
```

<a id="sym-779231"></a>

## SdfPath::IsTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 393 · prototype

```
SDF_API bool SdfPath::IsTargetPath() const
```

Комментарий исходника

```
Returns whether the path identifies a relationship or
connection target.
```

<a id="sym-779232"></a>

## SdfPath::IsMapperPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 396 · prototype

```
SDF_API bool SdfPath::IsMapperPath() const
```

Комментарий исходника

```
Returns whether the path identifies a connection mapper.
```

<a id="sym-779233"></a>

## SdfPath::IsMapperArgPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 399 · prototype

```
SDF_API bool SdfPath::IsMapperArgPath() const
```

Комментарий исходника

```
Returns whether the path identifies a connection mapper arg.
```

<a id="sym-779234"></a>

## SdfPath::IsExpressionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 402 · prototype

```
SDF_API bool SdfPath::IsExpressionPath() const
```

Комментарий исходника

```
Returns whether the path identifies a connection expression.
```

<a id="sym-779235"></a>

## SdfPath::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 405 · function

```
bool SdfPath::IsEmpty() const
```

Возвращает результат применения оператора ! к _primPart.

AST · строки 405–409

```
408 Возвращает !_primPart
```

<a id="sym-779236"></a>

## SdfPath::GetAsToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 416 · prototype

```
SDF_API TfToken SdfPath::GetAsToken() const
```

Комментарий исходника

```
Return the string representation of this path as a TfToken.

This function is recommended only for human-readable or diagnostic
output.  Use the SdfPath API to manipulate paths.  It is less
error-prone and has better performance.
```

<a id="sym-779237"></a>

## SdfPath::GetToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 427 · prototype

```
SDF_API TfToken const & SdfPath::GetToken() const
```

Комментарий исходника

```
Return the string representation of this path as a TfToken lvalue.

This function returns a persistent lvalue.  If an rvalue will suffice,
call GetAsToken() instead.  That avoids populating internal data
structures to hold the persistent token.

This function is recommended only for human-readable or diagnostic
output.  Use the SdfPath API to manipulate paths.  It is less
error-prone and has better performance.
```

<a id="sym-779238"></a>

## SdfPath::GetAsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 434 · prototype

```
SDF_API std::string SdfPath::GetAsString() const
```

Комментарий исходника

```
Return the string representation of this path as a std::string.

This function is recommended only for human-readable or diagnostic
output.  Use the SdfPath API to manipulate paths.  It is less
error-prone and has better performance.
```

<a id="sym-779239"></a>

## SdfPath::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 445 · prototype

```
SDF_API const std::string & SdfPath::GetString() const
```

Комментарий исходника

```
Return the string representation of this path as a std::string.

This function returns a persistent lvalue.  If an rvalue will suffice,
call GetAsString() instead.  That avoids populating internal data
structures to hold the persistent string.

This function is recommended only for human-readable or diagnostic
output.  Use the SdfPath API to manipulate paths.  It is less
error-prone and has better performance.
```

<a id="sym-779240"></a>

## SdfPath::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 457 · prototype

```
SDF_API const char * SdfPath::GetText() const
```

Комментарий исходника

```
Returns the string representation of this path as a c string.

This function returns a pointer to a persistent c string.  If a
temporary c string will suffice, call GetAsString().c_str() instead.
That avoids populating internal data structures to hold the persistent
string.

This function is recommended only for human-readable or diagnostic
output.  Use the SdfPath API to manipulate paths.  It is less
error-prone and has better performance.
```

<a id="sym-779241"></a>

## SdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 466 · prototype

```
SDF_API SdfPathVector SdfPath::GetPrefixes() const
```

Комментарий исходника

```
Returns the prefix paths of this path.

Prefixes are returned in order of shortest to longest.  The path
itself is returned as the last prefix.
Note that if the prefix order does not need to be from shortest to
longest, it is more efficient to use GetAncestorsRange, which
produces an equivalent set of paths, ordered from longest to shortest.
```

<a id="sym-779242"></a>

## SdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 476 · prototype

```
SDF_API SdfPathVector SdfPath::GetPrefixes(size_t numPrefixes) const
```

Комментарий исходника

```
Return up to \p numPrefixes prefix paths of this path.

Prefixes are returned in order of shortest to longest.  The path itself
is returned as the last prefix.  Note that if the prefix order does not
need to be from shortest to longest, it is more efficient to use
GetAncestorsRange, which produces an equivalent set of paths, ordered
from longest to shortest.  If \p numPrefixes is 0 or greater than the
number of this path's prefixes, fill all prefixes.
```

<a id="sym-779243"></a>

## SdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 487 · prototype

```
SDF_API void SdfPath::GetPrefixes(SdfPathVector * prefixes) const
```

Комментарий исходника

```
Fills prefixes with prefixes of this path.

This avoids copy constructing the return value.

Prefixes are returned in order of shortest to longest.  The path
itself is returned as the last prefix.
Note that if the prefix order does not need to be from shortest to
longest, it is more efficient to use GetAncestorsRange(), which
produces an equivalent set of paths, ordered from longest to shortest.
```

<a id="sym-779244"></a>

## SdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 497 · prototype

```
SDF_API void SdfPath::GetPrefixes(SdfPathVector * prefixes,size_t numPrefixes) const
```

Комментарий исходника

```
Fill \p prefixes with up to \p numPrefixes prefixes of this path.

Prefixes are filled in order of shortest to longest.  The path itself is
included as the last prefix.  Note that if the prefix order does not
need to be from shortest to longest, it can be more efficient to use
GetAncestorsRange(), which produces an equivalent set of paths, ordered
from longest to shortest.  If \p numPrefixes is 0 or greater than the
number of this path's prefixes, fill all prefixes.
```

<a id="sym-779245"></a>

## SdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 511 · prototype

```
SDF_API TfSpan<SdfPath> SdfPath::GetPrefixes(TfSpan<SdfPath> prefixes) const
```

Комментарий исходника

```
Fill \p prefixes with up to \p prefixes.size() prefixes of this path.
Return the subspan of prefixes filled.

Prefixes are filled in order of shortest to longest.  The path itself is
always included as the last prefix.  If \p prefixes is not large enough
to contain all prefixes, the shortest prefixes are omitted.  If \p
prefixes is larger than the number of prefixes filled, return the
subspan filled by calling TfSpan::first() with the number of filled
prefixes.  Note that if the prefix order does not need to be from
shortest to longest, it can be more efficient to use
GetAncestorsRange(), which produces an equivalent set of paths, ordered
from longest to shortest.
```

<a id="sym-779246"></a>

## SdfPath::GetAncestorsRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 520 · prototype

```
SDF_API SdfPathAncestorsRange SdfPath::GetAncestorsRange() const
```

Комментарий исходника

```
Return a range for iterating over the ancestors of this path.

The range provides iteration over the path and all of its prefixes,
ordered from longest to shortest (the opposite of the order of the
prefixes returned by GetPrefixes(). For example, given a path like
`/a/b.prop`, the range would contain `/a/b.prop`, `/a/b` and `/a`, in
that order.
```

<a id="sym-779247"></a>

## SdfPath::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 532 · prototype

```
SDF_API const std::string & SdfPath::GetName() const
```

Комментарий исходника

```
Returns the name of the prim, property or relational
attribute identified by the path.

Returns EmptyPath if this path is a target or mapper path.

<ul>
<li>Returns "" for EmptyPath.</li>
<li>Returns "." for ReflexiveRelativePath.</li>
<li>Returns ".." for a path ending in ParentPathElement.</li>
</ul>
```

<a id="sym-779248"></a>

## SdfPath::GetNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 536 · prototype

```
SDF_API const TfToken & SdfPath::GetNameToken() const
```

Комментарий исходника

```
Returns the name of the prim, property or relational
attribute identified by the path, as a token.
```

<a id="sym-779249"></a>

## SdfPath::GetElementString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 555 · prototype

```
SDF_API std::string SdfPath::GetElementString() const
```

Комментарий исходника

```
Returns an ascii representation of the "terminal" element
of this path, which can be used to reconstruct the path using
\c AppendElementString() on its parent.

EmptyPath(), AbsoluteRootPath(), and ReflexiveRelativePath() are
\em not considered elements (one of the defining properties of
elements is that they have a parent), so \c GetElementString() will
return the empty string for these paths.

Unlike \c GetName() and \c GetTargetPath(), which provide you "some"
information about the terminal element, this provides a complete
representation of the element, for all element types.

Also note that whereas \c GetName(), \c GetNameToken(), \c GetText(),
\c GetString(), and \c GetTargetPath() return cached results,
\c GetElementString() always performs some amount of string
manipulation, which you should keep in mind if performance is a concern.
```

<a id="sym-779250"></a>

## SdfPath::GetElementToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 558 · prototype

```
SDF_API TfToken SdfPath::GetElementToken() const
```

Комментарий исходника

```
Like GetElementString() but return the value as a TfToken.
```

<a id="sym-779251"></a>

## SdfPath::ReplaceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 579 · prototype

```
SDF_API SdfPath SdfPath::ReplaceName(TfToken const & newName) const
```

Комментарий исходника

```
Return a copy of this path with its final component changed to
\a newName.  This path must be a prim or property path.

This method is shorthand for path.GetParentPath().AppendChild(newName)
for prim paths, path.GetParentPath().AppendProperty(newName) for
prim property paths, and
path.GetParentPath().AppendRelationalAttribute(newName) for relational
attribute paths.

Note that only the final path component is ever changed.  If the name of
the final path component appears elsewhere in the path, it will not be
modified.

Some examples:

ReplaceName('/chars/MeridaGroup', 'AngusGroup') -> '/chars/AngusGroup'
ReplaceName('/Merida.tx', 'ty') -> '/Merida.ty'
ReplaceName('/Merida.tx[targ].tx', 'ty') -> '/Merida.tx[targ].ty'
```

<a id="sym-779252"></a>

## SdfPath::GetTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 593 · prototype

```
SDF_API const SdfPath & SdfPath::GetTargetPath() const
```

Комментарий исходника

```
Returns the relational attribute or mapper target path
for this path.

Returns EmptyPath if this is not a target, relational attribute or
mapper path.

Note that it is possible for a path to have multiple "target" paths.
For example a path that identifies a connection target for a
relational attribute includes the target of the connection as well
as the target of the relational attribute.  In these cases, the
"deepest" or right-most target path will be returned (the connection
target in this example).
```

<a id="sym-779253"></a>

## SdfPath::GetAllTargetPathsRecursively

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 602 · prototype

```
SDF_API void SdfPath::GetAllTargetPathsRecursively(SdfPathVector * result) const
```

Комментарий исходника

```
Returns all the relationship target or connection target
paths contained in this path, and recursively all the target paths
contained in those target paths in reverse depth-first order.

For example, given the path: '/A/B.a[/C/D.a[/E/F.a]].a[/A/B.a[/C/D.a]]'
this method produces: '/A/B.a[/C/D.a]', '/C/D.a', '/C/D.a[/E/F.a]',
'/E/F.a'
```

<a id="sym-779254"></a>

## SdfPath::GetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 609 · prototype

```
SDF_API std::pair<std::string,std::string> SdfPath::GetVariantSelection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779255"></a>

## SdfPath::HasPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 613 · prototype

```
SDF_API bool SdfPath::HasPrefix(const SdfPath & prefix) const
```

Комментарий исходника

```
Return true if both this path and \a prefix are not the empty
path and this path has \a prefix as a prefix.  Return false otherwise.
```

<a id="sym-779256"></a>

## SdfPath::GetParentPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 642 · prototype

```
SDF_API SdfPath SdfPath::GetParentPath() const
```

Комментарий исходника

```
Return the path that identifies this path's namespace parent.

For a prim path (like '/foo/bar'), return the prim's parent's path
('/foo').  For a prim property path (like '/foo/bar.property'), return
the prim's path ('/foo/bar').  For a target path (like
'/foo/bar.property[/target]') return the property path
('/foo/bar.property').  For a mapper path (like
'/foo/bar.property.mapper[/target]') return the property path
('/foo/bar.property).  For a relational attribute path (like
'/foo/bar.property[/target].relAttr') return the relationship target's
path ('/foo/bar.property[/target]').  For a prim variant selection path
(like '/foo/bar{var=sel}') return the prim path ('/foo/bar').  For a
root prim path (like '/rootPrim'), return AbsoluteRootPath() ('/').  For
a single element relative prim path (like 'relativePrim'), return
ReflexiveRelativePath() ('.').  For ReflexiveRelativePath(), return the
relative parent path ('..').

Note that the parent path of a relative parent path ('..') is a relative
grandparent path ('../..').  Use caution writing loops that walk to
parent paths since relative paths have infinitely many ancestors.  To
more safely traverse ancestor paths, consider iterating over an
SdfPathAncestorsRange instead, as returned by GetAncestorsRange().
```

<a id="sym-779257"></a>

## SdfPath::GetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 651 · prototype

```
SDF_API SdfPath SdfPath::GetPrimPath() const
```

Комментарий исходника

```
Creates a path by stripping all relational attributes, targets,
properties, and variant selections from the leafmost prim path, leaving
the nearest path for which \a IsPrimPath() returns true.

See \a GetPrimOrPrimVariantSelectionPath also.

If the path is already a prim path, the same path is returned.
```

<a id="sym-779258"></a>

## SdfPath::GetPrimOrPrimVariantSelectionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 661 · prototype

```
SDF_API SdfPath SdfPath::GetPrimOrPrimVariantSelectionPath() const
```

Комментарий исходника

```
Creates a path by stripping all relational attributes, targets,
and properties, leaving the nearest path for which
\a IsPrimOrPrimVariantSelectionPath() returns true.

See \a GetPrimPath also.

If the path is already a prim or a prim variant selection path, the same
path is returned.
```

<a id="sym-779259"></a>

## SdfPath::GetAbsoluteRootOrPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 668 · prototype

```
SDF_API SdfPath SdfPath::GetAbsoluteRootOrPrimPath() const
```

Комментарий исходника

```
Creates a path by stripping all properties and relational
attributes from this path, leaving the path to the containing prim.

If the path is already a prim or absolute root path, the same
path is returned.
```

<a id="sym-779260"></a>

## SdfPath::StripAllVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 673 · prototype

```
SDF_API SdfPath SdfPath::StripAllVariantSelections() const
```

Комментарий исходника

```
Create a path by stripping all variant selections from all
components of this path, leaving a path with no embedded variant
selections.
```

<a id="sym-779261"></a>

## SdfPath::AppendPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 682 · prototype

```
SDF_API SdfPath SdfPath::AppendPath(const SdfPath & newSuffix) const
```

Комментарий исходника

```
Creates a path by appending a given relative path to this path.

If the newSuffix is a prim path, then this path must be a prim path
or a root path.

If the newSuffix is a prim property path, then this path must be
a prim path or the ReflexiveRelativePath.
```

<a id="sym-779262"></a>

## SdfPath::AppendChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 689 · prototype

```
SDF_API SdfPath SdfPath::AppendChild(TfToken const & childName) const
```

Комментарий исходника

```
Creates a path by appending an element for \p childName
to this path.

This path must be a prim path, the AbsoluteRootPath
or the ReflexiveRelativePath.
```

<a id="sym-779263"></a>

## SdfPath::AppendProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 695 · prototype

```
SDF_API SdfPath SdfPath::AppendProperty(TfToken const & propName) const
```

Комментарий исходника

```
Creates a path by appending an element for \p propName
to this path.

This path must be a prim path or the ReflexiveRelativePath.
```

<a id="sym-779264"></a>

## SdfPath::AppendVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 702 · prototype

```
SDF_API SdfPath SdfPath::AppendVariantSelection(const std::string & variantSet,const std::string & variant) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779265"></a>

## SdfPath::AppendTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 709 · prototype

```
SDF_API SdfPath SdfPath::AppendTarget(const SdfPath & targetPath) const
```

Комментарий исходника

```
Creates a path by appending an element for
\p targetPath.

This path must be a prim property or relational attribute path.
```

<a id="sym-779266"></a>

## SdfPath::AppendRelationalAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 716 · prototype

```
SDF_API SdfPath SdfPath::AppendRelationalAttribute(TfToken const & attrName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779267"></a>

## SdfPath::ReplaceTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 722 · prototype

```
SDF_API SdfPath SdfPath::ReplaceTargetPath(const SdfPath & newTargetPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779268"></a>

## SdfPath::AppendMapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 728 · prototype

```
SDF_API SdfPath SdfPath::AppendMapper(const SdfPath & targetPath) const
```

Комментарий исходника

```
Creates a path by appending a mapper element for
\p targetPath.

This path must be a prim property or relational attribute path.
```

<a id="sym-779269"></a>

## SdfPath::AppendMapperArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 734 · prototype

```
SDF_API SdfPath SdfPath::AppendMapperArg(TfToken const & argName) const
```

Комментарий исходника

```
Creates a path by appending an element for
\p argName.

This path must be a mapper path.
```

<a id="sym-779270"></a>

## SdfPath::AppendExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 739 · prototype

```
SDF_API SdfPath SdfPath::AppendExpression() const
```

Комментарий исходника

```
Creates a path by appending an expression element.

This path must be a prim property or relational attribute path.
```

<a id="sym-779271"></a>

## SdfPath::AppendElementString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 750 · prototype

```
SDF_API SdfPath SdfPath::AppendElementString(const std::string & element) const
```

Комментарий исходника

```
Creates a path by extracting and appending an element
from the given ascii element encoding.

Attempting to append a root or empty path (or malformed path)
or attempting to append \em to the EmptyPath will raise an
error and return the EmptyPath.

May also fail and return EmptyPath if this path's type cannot
possess a child of the type encoded in \p element.
```

<a id="sym-779272"></a>

## SdfPath::AppendElementToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 753 · prototype

```
SDF_API SdfPath SdfPath::AppendElementToken(const TfToken & elementTok) const
```

Комментарий исходника

```
Like AppendElementString() but take the element as a TfToken.
```

<a id="sym-779273"></a>

## SdfPath::ReplacePrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 765 · prototype

```
SDF_API SdfPath SdfPath::ReplacePrefix(const SdfPath & oldPrefix,const SdfPath & newPrefix,bool fixTargetPaths=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779274"></a>

## SdfPath::GetCommonPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 771 · prototype

```
SDF_API SdfPath SdfPath::GetCommonPrefix(const SdfPath & path) const
```

Комментарий исходника

```
Returns a path with maximal length that is a prefix path of
both this path and \p path.
```

<a id="sym-779275"></a>

## SdfPath::RemoveCommonSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 790 · prototype

```
SDF_API std::pair<SdfPath,SdfPath> SdfPath::RemoveCommonSuffix(const SdfPath & otherPath,bool stopAtRootPrim=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779276"></a>

## SdfPath::MakeAbsolutePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 802 · prototype

```
SDF_API SdfPath SdfPath::MakeAbsolutePath(const SdfPath & anchor) const
```

Комментарий исходника

```
Returns the absolute form of this path using \p anchor
as the relative basis.

\p anchor must be an absolute prim path.

If this path is a relative path, resolve it using \p anchor as the
relative basis.

If this path is already an absolute path, just return a copy.
```

<a id="sym-779277"></a>

## SdfPath::MakeRelativePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 816 · prototype

```
SDF_API SdfPath SdfPath::MakeRelativePath(const SdfPath & anchor) const
```

Комментарий исходника

```
Returns the relative form of this path using \p anchor
as the relative basis.

\p anchor must be an absolute prim path.

If this path is an absolute path, return the corresponding relative path
that is relative to the absolute path given by \p anchor.

If this path is a relative path, return the optimal relative
path to the absolute path given by \p anchor.  (The optimal
relative path from a given prim path is the relative path
with the least leading dot-dots.
```

<a id="sym-779278"></a>

## SdfPath::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 825 · prototype

```
SDF_API bool SdfPath::IsValidIdentifier(const std::string & name)
```

Комментарий исходника

```
Returns whether \p name is a legal identifier for any
path component.
```

<a id="sym-779279"></a>

## SdfPath::IsValidNamespacedIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 829 · prototype

```
SDF_API bool SdfPath::IsValidNamespacedIdentifier(const std::string & name)
```

Комментарий исходника

```
Returns whether \p name is a legal namespaced identifier.
This returns \c true if IsValidIdentifier() does.
```

<a id="sym-779280"></a>

## SdfPath::TokenizeIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 834 · prototype

```
SDF_API std::vector<std::string> SdfPath::TokenizeIdentifier(const std::string & name)
```

Комментарий исходника

```
Tokenizes \p name by the namespace delimiter.
Returns the empty vector if \p name is not a valid namespaced
identifier.
```

<a id="sym-779281"></a>

## SdfPath::TokenizeIdentifierAsTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 840 · prototype

```
SDF_API TfTokenVector SdfPath::TokenizeIdentifierAsTokens(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779282"></a>

## SdfPath::JoinIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 845 · prototype

```
SDF_API std::string SdfPath::JoinIdentifier(const std::vector<std::string> & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-779283"></a>

## SdfPath::JoinIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 850 · prototype

```
SDF_API std::string SdfPath::JoinIdentifier(const TfTokenVector & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-779284"></a>

## SdfPath::JoinIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 857 · prototype

```
SDF_API std::string SdfPath::JoinIdentifier(const std::string & lhs,const std::string & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-779285"></a>

## SdfPath::JoinIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 865 · prototype

```
SDF_API std::string SdfPath::JoinIdentifier(const TfToken & lhs,const TfToken & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-779286"></a>

## SdfPath::StripNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 871 · prototype

```
SDF_API std::string SdfPath::StripNamespace(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779287"></a>

## SdfPath::StripNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 877 · prototype

```
SDF_API TfToken SdfPath::StripNamespace(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779288"></a>

## SdfPath::StripPrefixNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 889 · prototype

```
SDF_API std::pair<std::string,bool> SdfPath::StripPrefixNamespace(const std::string & name,const std::string & matchNamespace)
```

Реализация для этой записи пока не установлена.

<a id="sym-779289"></a>

## SdfPath::IsValidPathString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 897 · prototype

```
SDF_API bool SdfPath::IsValidPathString(const std::string & pathString,std::string * errMsg=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-779290"></a>

## SdfPath::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 906 · function

```
bool SdfPath::operator ==(const SdfPath & rhs) const
```

AST · строки 906–908

```
907 Возвращает _AsInt() == rhs._AsInt()
```

<a id="sym-779291"></a>

## SdfPath::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 911 · function

```
bool SdfPath::operator !=(const SdfPath & rhs) const
```

AST · строки 911–913

```
912 Возвращает !(*this == rhs)
```

<a id="sym-779292"></a>

## SdfPath::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 919 · function

```
bool SdfPath::operator <(const SdfPath & rhs) const
```

AST · строки 919–928

```
920 Если (_AsInt() == rhs._AsInt())
921   Возвращает false
923 Если (!_primPart || !rhs._primPart)
924   Возвращает !_primPart && rhs._primPart
927 Возвращает _LessThanInternal(*this, rhs)
```

<a id="sym-779293"></a>

## SdfPath::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 932 · function

```
bool SdfPath::operator >(const SdfPath & rhs) const
```

AST · строки 932–934

```
933 Возвращает rhs < *this
```

<a id="sym-779294"></a>

## SdfPath::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 938 · function

```
bool SdfPath::operator <=(const SdfPath & rhs) const
```

AST · строки 938–940

```
939 Возвращает !(rhs < *this)
```

<a id="sym-779295"></a>

## SdfPath::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 944 · function

```
bool SdfPath::operator >=(const SdfPath & rhs) const
```

AST · строки 944–946

```
945 Возвращает !(*this < rhs)
```

<a id="sym-779296"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 949 · function

```
void TfHashAppend(HashState & h,SdfPath const & path)
```

AST · строки 949–957

```
952 Объявляет — uint32_t primPart, propPart;
953 Вызывает memcpy(&primPart, &path._primPart, sizeof(primPart))
954 Вызывает memcpy(&propPart, &path._propPart, sizeof(propPart))
955 Вызывает h.Append(primPart)
956 Вызывает h.Append(propPart)
```

<a id="sym-779297"></a>

## SdfPath::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 961 · function

```
size_t SdfPath::Hash::operator ()(const SdfPath & path) const
```

AST · строки 961–963

```
962 Возвращает TfHash()(path)
```

<a id="sym-779298"></a>

## SdfPath::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 966 · function

```
size_t SdfPath::GetHash() const
```

AST · строки 966–968

```
967 Возвращает Hash()(*this)
```

<a id="sym-779299"></a>

## SdfPath::FastLessThan::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 973 · function

```
bool SdfPath::FastLessThan::operator ()(const SdfPath & a,const SdfPath & b) const
```

AST · строки 973–975

```
974 Возвращает a._AsInt() < b._AsInt()
```

<a id="sym-779300"></a>

## SdfPath::GetConciseRelativePaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 990 · prototype

```
SDF_API SdfPathVector SdfPath::GetConciseRelativePaths(const SdfPathVector & paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-779301"></a>

## SdfPath::RemoveDescendentPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 995 · prototype

```
SDF_API void SdfPath::RemoveDescendentPaths(SdfPathVector * paths)
```

Комментарий исходника

```
Remove all elements of \a paths that are prefixed by other
elements in \a paths.  As a side-effect, the result is left in sorted
order.
```

<a id="sym-779302"></a>

## SdfPath::RemoveAncestorPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 999 · prototype

```
SDF_API void SdfPath::RemoveAncestorPaths(SdfPathVector * paths)
```

Комментарий исходника

```
Remove all elements of \a paths that prefix other elements in
\a paths.  As a side-effect, the result is left in sorted order.
```

<a id="sym-779303"></a>

## SdfPath::SdfPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1010 · function

```
SdfPath::SdfPath(Sdf_PathPrimNodeHandle && primNode)
```

AST · строки 1010–1011

```
1011 Инициализирует — : _primPart(std::move(primNode))
1011 Пустое тело функции.
```

<a id="sym-779304"></a>

## SdfPath::SdfPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1013 · function

```
SdfPath::SdfPath(Sdf_PathPrimNodeHandle && primPart,Sdf_PathPropNodeHandle && propPart)
```

AST · строки 1013–1016

```
1015 Инициализирует — : _primPart(std::move(primPart)) , _propPart(std::move(propPart))
1016 Пустое тело функции.
```

<a id="sym-779305"></a>

## SdfPath::SdfPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1019 · function

```
SdfPath::SdfPath(Sdf_PathPrimNodeHandle const & primPart,Sdf_PathPropNodeHandle const & propPart)
```

AST · строки 1019–1022

```
1021 Инициализирует — : _primPart(primPart) , _propPart(propPart)
1022 Пустое тело функции.
```

<a id="sym-779306"></a>

## SdfPath::SdfPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1025 · function

```
SdfPath::SdfPath(Sdf_PathNode const * primPart,Sdf_PathNode const * propPart)
```

AST · строки 1025–1028

```
1027 Инициализирует — : _primPart(primPart) , _propPart(propPart)
1028 Пустое тело функции.
```

<a id="sym-779307"></a>

## SdfPath::_ReplacePrimPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1035 · prototype

```
SdfPath SdfPath::_ReplacePrimPrefix(SdfPath const & oldPrefix,SdfPath const & newPrefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779308"></a>

## SdfPath::_ReplaceTargetPathPrefixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1038 · prototype

```
SdfPath SdfPath::_ReplaceTargetPathPrefixes(SdfPath const & oldPrefix,SdfPath const & newPrefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779309"></a>

## SdfPath::_ReplacePropPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1041 · prototype

```
SdfPath SdfPath::_ReplacePropPrefix(SdfPath const & oldPrefix,SdfPath const & newPrefix,bool fixTargetPaths) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779310"></a>

## SdfPath::_LessThanInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1047 · prototype

```
SDF_API bool SdfPath::_LessThanInternal(SdfPath const & lhs,SdfPath const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-779311"></a>

## SdfPath::_AsInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1049 · function

```
uint64_t SdfPath::_AsInt() const
```

AST · строки 1049–1054

```
1050 Операция — static_assert(sizeof(*this) == sizeof(uint64_t), "");
1051 Объявляет — uint64_t ret;
1052 Вызывает std::memcpy(&ret, this, sizeof(*this))
1053 Возвращает ret
```

<a id="sym-779312"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1056 · function

```
void swap(SdfPath & lhs,SdfPath & rhs)
```

AST · строки 1056–1059

```
1057 Вызывает lhs._primPart.swap(rhs._primPart)
1058 Вызывает lhs._propPart.swap(rhs._propPart)
```

<a id="sym-779313"></a>

## SdfPathAncestorsRange::SdfPathAncestorsRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1090 · function

```
SdfPathAncestorsRange::SdfPathAncestorsRange(const SdfPath & path)
```

AST · строки 1090–1091

```
1091 Инициализирует — : _path(path)
1091 Пустое тело функции.
```

<a id="sym-779314"></a>

## SdfPathAncestorsRange::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1093 · function

```
const SdfPath & SdfPathAncestorsRange::GetPath() const
```

Границы Ctags · строки 1093–1093

```
1093 Возвращает _path
```

<a id="sym-779315"></a>

## SdfPathAncestorsRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1102 · function

```
SdfPathAncestorsRange::iterator::iterator(const SdfPath & path)
```

AST · строки 1102–1102

```
1102 Инициализирует — : _path(path)
1102 Пустое тело функции.
```

<a id="sym-779316"></a>

## SdfPathAncestorsRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1104 · prototype

```
SdfPathAncestorsRange::iterator::iterator()
```

Явное объявление · строки 1104–1104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779317"></a>

## SdfPathAncestorsRange::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1107 · prototype

```
SDF_API iterator & SdfPathAncestorsRange::iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-779318"></a>

## SdfPathAncestorsRange::iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1109 · function

```
const SdfPath & SdfPathAncestorsRange::iterator::operator *() const
```

Границы Ctags · строки 1109–1109

```
1109 Возвращает _path
```

<a id="sym-779319"></a>

## SdfPathAncestorsRange::iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1111 · function

```
const SdfPath * SdfPathAncestorsRange::iterator::operator ->() const
```

Применяет унарный оператор & к _path и возвращает результат.

AST · строки 1111–1111

```
1111 Возвращает &_path
```

<a id="sym-779320"></a>

## SdfPathAncestorsRange::iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1113 · function

```
bool SdfPathAncestorsRange::iterator::operator ==(const iterator & o) const
```

Результат определяет оператор == для левого операнда _path и правого операнда o._path.

AST · строки 1113–1113

```
1113 Возвращает _path == o._path
```

<a id="sym-779321"></a>

## SdfPathAncestorsRange::iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1115 · function

```
bool SdfPathAncestorsRange::iterator::operator !=(const iterator & o) const
```

Результат определяет оператор != для левого операнда _path и правого операнда o._path.

AST · строки 1115–1115

```
1115 Возвращает _path != o._path
```

<a id="sym-779322"></a>

## SdfPathAncestorsRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1127 · function

```
iterator SdfPathAncestorsRange::begin() const
```

Возвращает результат iterator с аргументами _path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1127

```
1127 Возвращает iterator(_path)
```

<a id="sym-779323"></a>

## SdfPathAncestorsRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1129 · function

```
iterator SdfPathAncestorsRange::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1129

```
1129 Возвращает iterator()
```

<a id="sym-779324"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1137 · function

```
size_t hash_value(SdfPath const & path)
```

Возвращает результат path.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1140

```
1139 Возвращает path.GetHash()
```

<a id="sym-779325"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1143 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfPath & path)
```

Комментарий исходника

```
Writes the string representation of \p path to \p out.
```

<a id="sym-779326"></a>

## Sdf_PathIdentity::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1148 · function

```
SdfPath const & Sdf_PathIdentity::operator ()(SdfPath const & arg) const
```

Границы Ctags · строки 1148–1150

```
1149 Возвращает arg
```

<a id="sym-779327"></a>

## SdfPathFindPrefixedRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1161 · function

```
std::pair<ForwardIterator,ForwardIterator> SdfPathFindPrefixedRange(ForwardIterator begin,ForwardIterator end,SdfPath const & prefix,GetPathFn const & getPath=GetPathFn ())
```

AST · строки 1161–1188

```
1164 Операция — using IterRef = typename std::iterator_traits<ForwardIterator>::reference;
1167 Операция — struct Compare { Compare(GetPathFn const &getPath) : _getPath(getPath) {} GetPathFn const &_getPath; bool operator()(IterRef a, SdfPath const &b) const { return _getPath(a) < b; } }
1175 Объявляет — std::pair<ForwardIterator, ForwardIterator> result;
1178 Записывает в result.first значение std::lower_bound(begin, end, prefix, Compare(getPath))
1182 Записывает в result.second значение TfFindBoundary(result.first, end, [&prefix, &getPath](IterRef iterRef) { return getPath(iterRef).HasPrefix(prefix); })
1187 Возвращает result
```

<a id="sym-779328"></a>

## SdfPathFindPrefixedRange::Compare::Compare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1168 · function

```
SdfPathFindPrefixedRange::Compare::Compare(GetPathFn const & getPath)
```

AST · строки 1168–1168

```
1168 Инициализирует — : _getPath(getPath)
1168 Пустое тело функции.
```

<a id="sym-779329"></a>

## SdfPathFindPrefixedRange::Compare::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1170 · function

```
bool SdfPathFindPrefixedRange::Compare::operator ()(IterRef a,SdfPath const & b) const
```

AST · строки 1170–1172

```
1171 Возвращает _getPath(a) < b
```

<a id="sym-779330"></a>

## SdfPathFindPrefixedRange::__anon477272080102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1183 · function

```
SdfPathFindPrefixedRange::__anon477272080102(IterRef iterRef)
```

Лямбда AST · строки 1183–1185

```
1183 Захват лямбды — [&prefix, &getPath]
1184 Возвращает getPath(iterRef).HasPrefix(prefix)
```

<a id="sym-779331"></a>

## Sdf_PathFindLongestPrefixImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1192 · function

```
RandomAccessIterator Sdf_PathFindLongestPrefixImpl(RandomAccessIterator begin,RandomAccessIterator end,SdfPath const & path,bool strictPrefix,GetPathFn const & getPath)
```

AST · строки 1192–1259

```
1198 Операция — using IterRef = typename std::iterator_traits<RandomAccessIterator>::reference;
1201 Операция — struct Compare { Compare(GetPathFn const &getPath) : _getPath(getPath) {} GetPathFn const &_getPath; bool operator()(IterRef a, SdfPath const &b) const { return _getPath(a) < b; } }
1215 Если (begin == end)
1216   Возвращает end
1218 Объявляет — Compare comp(getPath);
1221 Объявляет — RandomAccessIterator result = std::lower_bound(begin, end, path, comp);
1225 Если (!strictPrefix && result != end && getPath(*result) == path)
1226   Возвращает result
1231 Если (result == begin)
1232   Возвращает end
1236 Если (path.HasPrefix(getPath(*--result)))
1237   Возвращает result
1242 Объявляет — SdfPath newPath = path.GetCommonPrefix(getPath(*result));
1243 Объявляет — auto origEnd = end;
1244 Тело цикла — do
1245   Записывает в end значение result
1246   Записывает в result значение std::lower_bound(begin, end, newPath, comp)
1248   Если (result != end && getPath(*result) == newPath)
1249     Возвращает result
1251   Если (result == begin)
1252     Возвращает origEnd
1254   Если (newPath.HasPrefix(getPath(*--result)))
1255     Возвращает result
1257   Записывает в newPath значение newPath.GetCommonPrefix(getPath(*result))
1244 Условие продолжения — (true)
```

<a id="sym-779332"></a>

## Sdf_PathFindLongestPrefixImpl::Compare::Compare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1202 · function

```
Sdf_PathFindLongestPrefixImpl::Compare::Compare(GetPathFn const & getPath)
```

AST · строки 1202–1202

```
1202 Инициализирует — : _getPath(getPath)
1202 Пустое тело функции.
```

<a id="sym-779333"></a>

## Sdf_PathFindLongestPrefixImpl::Compare::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1204 · function

```
bool Sdf_PathFindLongestPrefixImpl::Compare::operator ()(IterRef a,SdfPath const & b) const
```

AST · строки 1204–1206

```
1205 Возвращает _getPath(a) < b
```

<a id="sym-779334"></a>

## SdfPathFindLongestPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1278 · function

```
RandomAccessIterator SdfPathFindLongestPrefix(RandomAccessIterator begin,RandomAccessIterator end,SdfPath const & path,GetPathFn const & getPath=GetPathFn ())
```

Возвращает результат Sdf_PathFindLongestPrefixImpl с аргументами  begin, end, path, /*strictPrefix=*/false, getPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1285

```
1283 Возвращает Sdf_PathFindLongestPrefixImpl( begin, end, path, /*strictPrefix=*/false, getPath)
```

<a id="sym-779335"></a>

## SdfPathFindLongestStrictPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1304 · function

```
RandomAccessIterator SdfPathFindLongestStrictPrefix(RandomAccessIterator begin,RandomAccessIterator end,SdfPath const & path,GetPathFn const & getPath=GetPathFn ())
```

Возвращает результат Sdf_PathFindLongestPrefixImpl с аргументами  begin, end, path, /*strictPrefix=*/true, getPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1311

```
1309 Возвращает Sdf_PathFindLongestPrefixImpl( begin, end, path, /*strictPrefix=*/true, getPath)
```

<a id="sym-779336"></a>

## Sdf_PathFindLongestPrefixImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1315 · function

```
Iter Sdf_PathFindLongestPrefixImpl(MapParam map,SdfPath const & path,bool strictPrefix,GetPathFn const & getPath=GetPathFn ())
```

AST · строки 1315–1354

```
1324 Объявляет — const Iter mapEnd = map.end();
1327 Если (map.empty())
1328   Возвращает mapEnd
1331 Объявляет — Iter result = map.lower_bound(path);
1335 Если (!strictPrefix && result != mapEnd && getPath(*result) == path)
1336   Возвращает result
1340 Если (result == map.begin())
1341   Возвращает mapEnd
1344 Если (path.HasPrefix(getPath(*--result)))
1345   Возвращает result
1351 Возвращает Sdf_PathFindLongestPrefixImpl<Iter, MapParam>( map, path.GetCommonPrefix(getPath(*result)), /*strictPrefix=*/false, getPath)
```

<a id="sym-779337"></a>

## SdfPathFindLongestPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1361 · prototype

```
SDF_API typename std::set<SdfPath>::const_iterator SdfPathFindLongestPrefix(std::set<SdfPath> const & set,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-779338"></a>

## SdfPathFindLongestPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1368 · function

```
std::map<SdfPath,T>::const_iterator SdfPathFindLongestPrefix(std::map<SdfPath,T> const & map,SdfPath const & path)
```

AST · строки 1368–1374

```
1370 Возвращает Sdf_PathFindLongestPrefixImpl< typename std::map<SdfPath, T>::const_iterator, std::map<SdfPath, T> const &>(map, path, /*strictPrefix=*/false, TfGet<0>())
```

<a id="sym-779339"></a>

## SdfPathFindLongestPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1377 · function

```
std::map<SdfPath,T>::iterator SdfPathFindLongestPrefix(std::map<SdfPath,T> & map,SdfPath const & path)
```

AST · строки 1377–1383

```
1379 Возвращает Sdf_PathFindLongestPrefixImpl< typename std::map<SdfPath, T>::iterator, std::map<SdfPath, T> &>(map, path, /*strictPrefix=*/false, TfGet<0>())
```

<a id="sym-779340"></a>

## SdfPathFindLongestStrictPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1390 · prototype

```
SDF_API typename std::set<SdfPath>::const_iterator SdfPathFindLongestStrictPrefix(std::set<SdfPath> const & set,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-779341"></a>

## SdfPathFindLongestStrictPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1398 · function

```
std::map<SdfPath,T>::const_iterator SdfPathFindLongestStrictPrefix(std::map<SdfPath,T> const & map,SdfPath const & path)
```

AST · строки 1398–1405

```
1401 Возвращает Sdf_PathFindLongestPrefixImpl< typename std::map<SdfPath, T>::const_iterator, std::map<SdfPath, T> const &>(map, path, /*strictPrefix=*/true, TfGet<0>())
```

<a id="sym-779342"></a>

## SdfPathFindLongestStrictPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1408 · function

```
std::map<SdfPath,T>::iterator SdfPathFindLongestStrictPrefix(std::map<SdfPath,T> & map,SdfPath const & path)
```

AST · строки 1408–1415

```
1411 Возвращает Sdf_PathFindLongestPrefixImpl< typename std::map<SdfPath, T>::iterator, std::map<SdfPath, T> &>(map, path, /*strictPrefix=*/true, TfGet<0>())
```

<a id="sym-779343"></a>

## Sdf_PathGetDebuggerPathText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/path.h, строка 1424 · prototype

```
SDF_API char const * Sdf_PathGetDebuggerPathText(SdfPath const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779344"></a>

## SdfPathExpression::ExpressionReference::Weaker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 72 · prototype

```
SDF_API ExpressionReference const & SdfPathExpression::ExpressionReference::Weaker()
```

Реализация для этой записи пока не установлена.

<a id="sym-779345"></a>

## SdfPathExpression::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 83 · function

```
void SdfPathExpression::TfHashAppend(HashState & h,ExpressionReference const & er)
```

Передаёт управление h.Append с аргументами er.path, er.name. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает h.Append(er.path, er.name)
```

<a id="sym-779346"></a>

## SdfPathExpression::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 88 · function

```
bool SdfPathExpression::operator ==(ExpressionReference const & l,ExpressionReference const & r)
```

AST · строки 88–90

```
89 Возвращает std::tie(l.path, l.name) == std::tie(r.path, r.name)
```

<a id="sym-779347"></a>

## SdfPathExpression::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 93 · function

```
bool SdfPathExpression::operator !=(ExpressionReference const & l,ExpressionReference const & r)
```

AST · строки 93–95

```
94 Возвращает !(l == r)
```

<a id="sym-779348"></a>

## SdfPathExpression::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 97 · function

```
void SdfPathExpression::swap(ExpressionReference & l,ExpressionReference & r)
```

AST · строки 97–101

```
98 Объявляет — auto lt = std::tie(l.path, l.name);
99 Объявляет — auto rt = std::tie(r.path, r.name);
100 Вызывает swap(lt, rt)
```

<a id="sym-779349"></a>

## SdfPathExpression::SdfPathExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 120 · prototype

```
SdfPathExpression::SdfPathExpression()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779350"></a>

## SdfPathExpression::SdfPathExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 127 · prototype

```
SDF_API SdfPathExpression::SdfPathExpression(std::string const & expr,std::string const & parseContext={})
```

Реализация для этой записи пока не установлена.

<a id="sym-779351"></a>

## SdfPathExpression::Everything

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 132 · prototype

```
SDF_API SdfPathExpression const & SdfPathExpression::Everything()
```

Реализация для этой записи пока не установлена.

<a id="sym-779352"></a>

## SdfPathExpression::EveryDescendant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 137 · prototype

```
SDF_API SdfPathExpression const & SdfPathExpression::EveryDescendant()
```

Реализация для этой записи пока не установлена.

<a id="sym-779353"></a>

## SdfPathExpression::Nothing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 142 · prototype

```
SDF_API SdfPathExpression const & SdfPathExpression::Nothing()
```

Реализация для этой записи пока не установлена.

<a id="sym-779354"></a>

## SdfPathExpression::WeakerRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 148 · prototype

```
SDF_API SdfPathExpression const & SdfPathExpression::WeakerRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-779355"></a>

## SdfPathExpression::MakeComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 153 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::MakeComplement(SdfPathExpression && right)
```

Реализация для этой записи пока не установлена.

<a id="sym-779356"></a>

## SdfPathExpression::MakeComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 157 · function

```
SdfPathExpression SdfPathExpression::MakeComplement(SdfPathExpression const & right)
```

AST · строки 157–159

```
158 Возвращает MakeComplement(SdfPathExpression(right))
```

<a id="sym-779357"></a>

## SdfPathExpression::MakeOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 166 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::MakeOp(Op op,SdfPathExpression && left,SdfPathExpression && right)
```

Реализация для этой записи пока не установлена.

<a id="sym-779358"></a>

## SdfPathExpression::MakeOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 170 · function

```
SdfPathExpression SdfPathExpression::MakeOp(Op op,SdfPathExpression const & left,SdfPathExpression const & right)
```

AST · строки 170–174

```
173 Возвращает MakeOp(op, SdfPathExpression(left), SdfPathExpression(right))
```

<a id="sym-779359"></a>

## SdfPathExpression::MakeAtom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 179 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::MakeAtom(ExpressionReference && ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-779360"></a>

## SdfPathExpression::MakeAtom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 183 · function

```
SdfPathExpression SdfPathExpression::MakeAtom(ExpressionReference const & ref)
```

AST · строки 183–185

```
184 Возвращает MakeAtom(ExpressionReference(ref))
```

<a id="sym-779361"></a>

## SdfPathExpression::MakeAtom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 190 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::MakeAtom(PathPattern && pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-779362"></a>

## SdfPathExpression::MakeAtom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 194 · function

```
SdfPathExpression SdfPathExpression::MakeAtom(PathPattern const & pattern)
```

AST · строки 194–196

```
195 Возвращает MakeAtom(PathPattern(pattern))
```

<a id="sym-779363"></a>

## SdfPathExpression::MakeAtom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 200 · function

```
SdfPathExpression SdfPathExpression::MakeAtom(SdfPath const & path)
```

AST · строки 200–202

```
201 Возвращает MakeAtom(PathPattern(path))
```

<a id="sym-779364"></a>

## SdfPathExpression::MakeAtom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 206 · function

```
SdfPathExpression SdfPathExpression::MakeAtom(SdfPath && path)
```

AST · строки 206–208

```
207 Возвращает MakeAtom(PathPattern(path))
```

<a id="sym-779365"></a>

## SdfPathExpression::Walk

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 244 · prototype

```
SDF_API void SdfPathExpression::Walk(TfFunctionRef<void (Op,int)> logic,TfFunctionRef<void (ExpressionReference const &)> ref,TfFunctionRef<void (PathPattern const &)> pattern) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779366"></a>

## SdfPathExpression::WalkWithOpStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 254 · prototype

```
SDF_API void SdfPathExpression::WalkWithOpStack(TfFunctionRef<void (std::vector<std::pair<Op,int>> const &)> logic,TfFunctionRef<void (ExpressionReference const &)> ref,TfFunctionRef<void (PathPattern const &)> pattern) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779367"></a>

## SdfPathExpression::ReplacePrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 262 · function

```
SdfPathExpression SdfPathExpression::ReplacePrefix(SdfPath const & oldPrefix,SdfPath const & newPrefix) const
```

AST · строки 262–265

```
264 Возвращает SdfPathExpression(*this).ReplacePrefix(oldPrefix, newPrefix)
```

<a id="sym-779368"></a>

## SdfPathExpression::ReplacePrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 271 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::ReplacePrefix(SdfPath const & oldPrefix,SdfPath const & newPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-779369"></a>

## SdfPathExpression::IsAbsolute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 278 · prototype

```
SDF_API bool SdfPathExpression::IsAbsolute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779370"></a>

## SdfPathExpression::MakeAbsolute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 283 · function

```
SdfPathExpression SdfPathExpression::MakeAbsolute(SdfPath const & anchor) const
```

AST · строки 283–285

```
284 Возвращает SdfPathExpression(*this).MakeAbsolute(anchor)
```

<a id="sym-779371"></a>

## SdfPathExpression::MakeAbsolute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 291 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::MakeAbsolute(SdfPath const & anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-779372"></a>

## SdfPathExpression::ContainsExpressionReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 295 · function

```
bool SdfPathExpression::ContainsExpressionReferences() const
```

AST · строки 295–297

```
296 Возвращает !_refs.empty()
```

<a id="sym-779373"></a>

## SdfPathExpression::ContainsWeakerExpressionReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 303 · prototype

```
SDF_API bool SdfPathExpression::ContainsWeakerExpressionReference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779374"></a>

## SdfPathExpression::ResolveReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 311 · function

```
SdfPathExpression SdfPathExpression::ResolveReferences(TfFunctionRef<SdfPathExpression (ExpressionReference const &)> resolve) const
```

AST · строки 311–315

```
314 Возвращает SdfPathExpression(*this).ResolveReferences(resolve)
```

<a id="sym-779375"></a>

## SdfPathExpression::ResolveReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 320 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::ResolveReferences(TfFunctionRef<SdfPathExpression (ExpressionReference const &)> resolve)
```

Реализация для этой записи пока не установлена.

<a id="sym-779376"></a>

## SdfPathExpression::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 330 · function

```
SdfPathExpression SdfPathExpression::ComposeOver(SdfPathExpression const & weaker) const
```

AST · строки 330–332

```
331 Возвращает SdfPathExpression(*this).ComposeOver(weaker)
```

<a id="sym-779377"></a>

## SdfPathExpression::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 337 · prototype

```
SDF_API SdfPathExpression SdfPathExpression::ComposeOver(SdfPathExpression const & weaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-779378"></a>

## SdfPathExpression::IsComplete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 349 · function

```
bool SdfPathExpression::IsComplete() const
```

AST · строки 349–351

```
350 Возвращает !ContainsExpressionReferences() && IsAbsolute()
```

<a id="sym-779379"></a>

## SdfPathExpression::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 356 · prototype

```
SDF_API std::string SdfPathExpression::GetText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779380"></a>

## SdfPathExpression::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 360 · function

```
bool SdfPathExpression::IsEmpty() const
```

Возвращает результат _ops.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–362

```
361 Возвращает _ops.empty()
```

<a id="sym-779381"></a>

## SdfPathExpression::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 365 · function

```
SdfPathExpression::operator bool() const
```

Границы Ctags · строки 365–367

```
366 Возвращает !IsEmpty()
```

<a id="sym-779382"></a>

## SdfPathExpression::GetParseError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 371 · function

```
std::string const & SdfPathExpression::GetParseError() const
```

Границы Ctags · строки 371–373

```
372 Возвращает _parseError
```

<a id="sym-779383"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 377 · function

```
void TfHashAppend(HashState & h,SdfPathExpression const & expr)
```

Передаёт управление h.Append с аргументами expr._ops, expr._refs, expr._patterns, expr._parseError. Сам вызов записан как отдельная инструкция.

AST · строки 377–379

```
378 Вызывает h.Append(expr._ops, expr._refs, expr._patterns, expr._parseError)
```

<a id="sym-779384"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 386 · function

```
bool operator ==(SdfPathExpression const & l,SdfPathExpression const & r)
```

AST · строки 386–389

```
387 Возвращает std::tie(l._ops, l._refs, l._patterns, l._parseError) == std::tie(r._ops, r._refs, r._patterns, r._parseError)
```

<a id="sym-779385"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 392 · function

```
bool operator !=(SdfPathExpression const & l,SdfPathExpression const & r)
```

AST · строки 392–394

```
393 Возвращает !(l == r)
```

<a id="sym-779386"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 396 · function

```
void swap(SdfPathExpression & l,SdfPathExpression & r)
```

AST · строки 396–400

```
397 Объявляет — auto lt = std::tie(l._ops, l._refs, l._patterns, l._parseError);
398 Объявляет — auto rt = std::tie(r._ops, r._refs, r._patterns, r._parseError);
399 Вызывает swap(lt, rt)
```

<a id="sym-779387"></a>

## VT_VALUE_TYPE_CAN_COMPOSE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 412 · prototype

```
VT_VALUE_TYPE_CAN_COMPOSE(SdfPathExpression)
```

[Одноимённые определения макроса](macros.md#macro-2028)

Комментарий исходника

```
Path expressions support composing-over and value transforms.
```

<a id="sym-779388"></a>

## VT_VALUE_TYPE_CAN_TRANSFORM

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpression.h, строка 413 · prototype

```
VT_VALUE_TYPE_CAN_TRANSFORM(SdfPathExpression)
```

[Одноимённые определения макроса](macros.md#macro-2029)

<a id="sym-779389"></a>

## SdfMakePathExpressionEval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 34 · prototype

```
SdfPathExpressionEval<DomainType> SdfMakePathExpressionEval(SdfPathExpression const & expr,SdfPredicateLibrary<DomainType> const & lib)
```

[Разбор связанной реализации](symbols-0780.md#sym-779422)

<a id="sym-779390"></a>

## Sdf_PathExpressionEvalBase::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 55 · function

```
bool Sdf_PathExpressionEvalBase::IsEmpty() const
```

Возвращает результат _ops.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает _ops.empty()
```

<a id="sym-779391"></a>

## Sdf_PathExpressionEvalBase::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 60 · function

```
Sdf_PathExpressionEvalBase::operator bool() const
```

Границы Ctags · строки 60–62

```
61 Возвращает !IsEmpty()
```

<a id="sym-779392"></a>

## Sdf_PathExpressionEvalBase::_PatternIncrSearchState::Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 70 · prototype

```
SDF_API void Sdf_PathExpressionEvalBase::_PatternIncrSearchState::Pop(int newDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-779393"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 86 · prototype

```
SDF_API void Sdf_PathExpressionEvalBase::_PatternImplBase::_Init(SdfPathExpression::PathPattern const & pattern,TfFunctionRef<int (SdfPredicateExpression const &)> linkPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-779394"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 92 · prototype

```
SDF_API SdfPredicateFunctionResult Sdf_PathExpressionEvalBase::_PatternImplBase::_Match(SdfPath const & path,_RunNthPredFn runNthPredicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779395"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Next

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 96 · prototype

```
SDF_API SdfPredicateFunctionResult Sdf_PathExpressionEvalBase::_PatternImplBase::_Next(_PatternIncrSearchState & searchState,SdfPath const & path,_RunNthPredFn runNthPredicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779396"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 113 · function

```
bool Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::IsEmpty() const
```

Результат определяет оператор == для левого операнда begin и правого операнда end.

AST · строки 113–113

```
113 Возвращает begin == end
```

<a id="sym-779397"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::StartsAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 114 · function

```
bool Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::StartsAt(size_t idx) const
```

Результат определяет оператор == для левого операнда begin и правого операнда idx.

AST · строки 114–114

```
114 Возвращает begin == idx
```

<a id="sym-779398"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::EndsAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 115 · function

```
bool Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::EndsAt(size_t idx) const
```

Результат определяет оператор == для левого операнда end и правого операнда idx.

AST · строки 115–115

```
115 Возвращает end == idx
```

<a id="sym-779399"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 116 · function

```
size_t Sdf_PathExpressionEvalBase::_PatternImplBase::_Segment::GetSize() const
```

AST · строки 116–116

```
116 Возвращает end - begin
```

<a id="sym-779400"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_IsBarePredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 120 · function

```
bool Sdf_PathExpressionEvalBase::_PatternImplBase::_IsBarePredicate(_Component const & comp) const
```

AST · строки 120–126

```
123 Возвращает comp.type == ExplicitName && _explicitNames[comp.patternIndex].empty() && comp.predicateIndex != -1
```

<a id="sym-779401"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_SegmentMinMatchElts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 128 · function

```
size_t Sdf_PathExpressionEvalBase::_PatternImplBase::_SegmentMinMatchElts(_Segment const & seg) const
```

AST · строки 128–134

```
132 Возвращает seg.GetSize() - (_IsBarePredicate( _components[seg.begin]) ? 1 : 0)
```

<a id="sym-779402"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_CheckExactMatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 142 · prototype

```
SDF_API SdfPredicateFunctionResult Sdf_PathExpressionEvalBase::_PatternImplBase::_CheckExactMatch(_Segment const & seg,_RunNthPredFn runNthPredicate,SdfPathVector::const_iterator pathIterEnd,SdfPathVector::const_iterator & pathIterInOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779403"></a>

## Sdf_PathExpressionEvalBase::_PatternImplBase::_CheckMatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 157 · prototype

```
SDF_API SdfPredicateFunctionResult Sdf_PathExpressionEvalBase::_PatternImplBase::_CheckMatch(_Segment const & seg,_RunNthPredFn runNthPredicate,SdfPathVector::const_iterator pathIterBegin,SdfPathVector::const_iterator pathIterEnd,SdfPathVector::const_iterator & pathIterInOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779404"></a>

## Sdf_PathExpressionEvalBase::_EvalExpr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 185 · prototype

```
SDF_API SdfPredicateFunctionResult Sdf_PathExpressionEvalBase::_EvalExpr(TfFunctionRef<SdfPredicateFunctionResult (bool)> invokePattern) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779405"></a>

## SdfPathExpressionEval::_PatternImpl::_PatternImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 207 · prototype

```
SdfPathExpressionEval::_PatternImpl::_PatternImpl()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779406"></a>

## SdfPathExpressionEval::_PatternImpl::_PatternImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 209 · function

```
SdfPathExpressionEval::_PatternImpl::_PatternImpl(SdfPathExpression::PathPattern const & pattern,SdfPredicateLibrary<DomainType> const & predLib)
```

AST · строки 209–218

```
211 Объявляет — auto linkPredicate = [this, &predLib](SdfPredicateExpression const &predExpr) { _predicates.push_back( SdfLinkPredicateExpression(predExpr, predLib)); return _predicates.size()-1; };
217 Вызывает _Init(pattern, linkPredicate)
```

<a id="sym-779407"></a>

## SdfPathExpressionEval::_PatternImpl::_PatternImpl::__anondfbc8dc00202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 212 · function

```
SdfPathExpressionEval::_PatternImpl::_PatternImpl::__anondfbc8dc00202(SdfPredicateExpression const &predExpr)
```

Лямбда AST · строки 212–216

```
212 Захват лямбды — [this, &predLib]
213 Вызывает _predicates.push_back( SdfLinkPredicateExpression(predExpr, predLib))
215 Возвращает _predicates.size()-1
```

<a id="sym-779408"></a>

## SdfPathExpressionEval::_PatternImpl::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 223 · function

```
SdfPredicateFunctionResult SdfPathExpressionEval::_PatternImpl::Match(SdfPath const & objPath,PathToObject const & pathToObj) const
```

AST · строки 223–230

```
225 Объявляет — auto runNthPredicate = [this, &pathToObj](int i, SdfPath const &path) { return _predicates[i](pathToObj(path)); };
229 Возвращает _Match(objPath, runNthPredicate)
```

<a id="sym-779409"></a>

## SdfPathExpressionEval::_PatternImpl::Match::__anondfbc8dc00302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 226 · function

```
SdfPathExpressionEval::_PatternImpl::Match::__anondfbc8dc00302(int i, SdfPath const &path)
```

Лямбда AST · строки 226–228

```
226 Захват лямбды — [this, &pathToObj]
227 Возвращает _predicates[i](pathToObj(path))
```

<a id="sym-779410"></a>

## SdfPathExpressionEval::_PatternImpl::Next

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 235 · function

```
SdfPredicateFunctionResult SdfPathExpressionEval::_PatternImpl::Next(SdfPath const & objPath,_PatternIncrSearchState & search,PathToObject const & pathToObj) const
```

AST · строки 235–243

```
238 Объявляет — auto runNthPredicate = [this, &pathToObj](int i, SdfPath const &path) { return _predicates[i](pathToObj(path)); };
242 Возвращает _Next(search, objPath, runNthPredicate)
```

<a id="sym-779411"></a>

## SdfPathExpressionEval::_PatternImpl::Next::__anondfbc8dc00402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 239 · function

```
SdfPathExpressionEval::_PatternImpl::Next::__anondfbc8dc00402(int i, SdfPath const &path)
```

Лямбда AST · строки 239–241

```
239 Захват лямбды — [this, &pathToObj]
240 Возвращает _predicates[i](pathToObj(path))
```

<a id="sym-779412"></a>

## SdfPathExpressionEval::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 257 · function

```
bool SdfPathExpressionEval::IsEmpty() const
```

Возвращает результат _patternImpls.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает _patternImpls.empty()
```

<a id="sym-779413"></a>

## SdfPathExpressionEval::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 264 · function

```
SdfPredicateFunctionResult SdfPathExpressionEval::Match(SdfPath const & objPath,PathToObject const & pathToObj) const
```

AST · строки 264–275

```
266 Если (IsEmpty())
267   Возвращает SdfPredicateFunctionResult::MakeConstant(false)
269 Объявляет — auto patternImplIter = _patternImpls.cbegin();
270 Объявляет — auto evalPattern = [&](bool skip) { return skip ? (++patternImplIter, SdfPredicateFunctionResult()) : (*patternImplIter++).Match(objPath, pathToObj); };
274 Возвращает _EvalExpr(evalPattern)
```

<a id="sym-779414"></a>

## SdfPathExpressionEval::Match::__anondfbc8dc00502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 270 · function

```
SdfPathExpressionEval::Match::__anondfbc8dc00502(bool skip)
```

Лямбда AST · строки 270–273

```
270 Захват лямбды — [&]
271 Возвращает skip ? (++patternImplIter, SdfPredicateFunctionResult()) : (*patternImplIter++).Match(objPath, pathToObj)
```

<a id="sym-779415"></a>

## SdfPathExpressionEval::IncrementalSearcher::IncrementalSearcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 287 · function

```
SdfPathExpressionEval::IncrementalSearcher::IncrementalSearcher()
```

AST · строки 287–287

```
287 Инициализирует — : _eval(nullptr), _lastPathDepth(0)
287 Пустое тело функции.
```

<a id="sym-779416"></a>

## SdfPathExpressionEval::IncrementalSearcher::IncrementalSearcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 289 · function

```
SdfPathExpressionEval::IncrementalSearcher::IncrementalSearcher(SdfPathExpressionEval const * eval,PathToObject const & p2o)
```

AST · строки 289–294

```
291 Инициализирует — : _eval(eval) , _incrSearchStates(_eval->_patternImpls.size()) , _pathToObj(p2o) , _lastPathDepth(0)
294 Пустое тело функции.
```

<a id="sym-779417"></a>

## SdfPathExpressionEval::IncrementalSearcher::IncrementalSearcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 296 · function

```
SdfPathExpressionEval::IncrementalSearcher::IncrementalSearcher(SdfPathExpressionEval const * eval,PathToObject && p2o)
```

AST · строки 296–301

```
298 Инициализирует — : _eval(eval) , _incrSearchStates(_eval->_patternImpls.size()) , _pathToObj(std::move(p2o)) , _lastPathDepth(0)
301 Пустое тело функции.
```

<a id="sym-779418"></a>

## SdfPathExpressionEval::IncrementalSearcher::Next

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 314 · function

```
SdfPredicateFunctionResult SdfPathExpressionEval::IncrementalSearcher::Next(SdfPath const & objPath)
```

AST · строки 314–331

```
315 Объявляет — auto patternImplIter = _eval->_patternImpls.begin();
316 Объявляет — auto stateIter = _incrSearchStates.begin();
317 Объявляет — const int newDepth = objPath.GetPathElementCount();
318 Объявляет — const bool pop = newDepth <= _lastPathDepth;
319 Объявляет — auto patternStateNext = [&](bool skip) { if (pop) { stateIter->Pop(newDepth); } auto const &patternImpl = *patternImplIter++; auto &state = *stateIter++; return skip ? SdfPredicateFunctionResult {} : patternImpl.Next(objPath, state, _pathToObj); };
329 Записывает в _lastPathDepth значение newDepth
330 Возвращает _eval->_EvalExpr(patternStateNext)
```

<a id="sym-779419"></a>

## SdfPathExpressionEval::IncrementalSearcher::Next::__anondfbc8dc00602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 319 · function

```
SdfPathExpressionEval::IncrementalSearcher::Next::__anondfbc8dc00602(bool skip)
```

Лямбда AST · строки 319–328

```
319 Захват лямбды — [&]
320 Если (pop)
321   Вызывает stateIter->Pop(newDepth)
323 Объявляет — auto const &patternImpl = *patternImplIter++;
324 Объявляет — auto &state = *stateIter++;
325 Возвращает skip ? SdfPredicateFunctionResult {} : patternImpl.Next(objPath, state, _pathToObj)
```

<a id="sym-779420"></a>

## SdfPathExpressionEval::IncrementalSearcher::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 335 · function

```
void SdfPathExpressionEval::IncrementalSearcher::Reset()
```

AST · строки 335–337

```
336 Записывает в *this значение IncrementalSearcher { _eval, std::move(_pathToObj) }
```

<a id="sym-779421"></a>

## SdfPathExpressionEval::MakeIncrementalSearcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 352 · function

```
IncrementalSearcher<std::decay_t<PathToObject>> SdfPathExpressionEval::MakeIncrementalSearcher(PathToObject && pathToObj) const
```

AST · строки 352–355

```
353 Возвращает IncrementalSearcher<std::decay_t<PathToObject>>( this, std::forward<PathToObject>(pathToObj))
```

<a id="sym-779422"></a>

## SdfMakePathExpressionEval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 374 · function

```
SdfPathExpressionEval<DomainType> SdfMakePathExpressionEval(SdfPathExpression const & expr,SdfPredicateLibrary<DomainType> const & lib)
```

AST · строки 374–394

```
377 Операция — using Expr = SdfPathExpression;
378 Операция — using Eval = SdfPathExpressionEval<DomainType>;
380 Объявляет — Eval eval;
382 Объявляет — auto translatePattern = [&](Expr::PathPattern const &pattern) { // Add a _PatternImpl object that tests a DomainType object against // pattern. eval._patternImpls.emplace_back(pattern, lib); eval._ops.push_back(Eval::EvalPattern); };
389 Если (!Sdf_MakePathExpressionEvalImpl(eval, expr, translatePattern))
390   Записывает в eval значение {}
393 Возвращает eval
```

<a id="sym-779423"></a>

## SdfMakePathExpressionEval::__anondfbc8dc00702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathExpressionEval.h, строка 382 · function

```
SdfMakePathExpressionEval::__anondfbc8dc00702(Expr::PathPattern const &pattern)
```

Лямбда AST · строки 382–387

```
382 Захват лямбды — [&]
385 Вызывает eval._patternImpls.emplace_back(pattern, lib)
386 Вызывает eval._ops.push_back(Eval::EvalPattern)
```

<a id="sym-779424"></a>

## Sdf_PathNode::Sdf_PathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 42 · prototype

```
Sdf_PathNode::Sdf_PathNode(Sdf_PathNode const &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-779425"></a>

## Sdf_PathNode::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 43 · prototype

```
Sdf_PathNode & Sdf_PathNode::operator =(Sdf_PathNode const &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-779426"></a>

## Sdf_PathNode::FindOrCreatePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 115 · prototype

```
Sdf_PathPrimNodeHandle Sdf_PathNode::FindOrCreatePrim(Sdf_PathNode const * parent,const TfToken & name,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779427"></a>

## Sdf_PathNode::FindOrCreatePrimProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 119 · prototype

```
Sdf_PathPropNodeHandle Sdf_PathNode::FindOrCreatePrimProperty(Sdf_PathNode const * parent,const TfToken & name,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779428"></a>

## Sdf_PathNode::FindOrCreatePrimVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 124 · prototype

```
Sdf_PathPrimNodeHandle Sdf_PathNode::FindOrCreatePrimVariantSelection(Sdf_PathNode const * parent,const TfToken & variantSet,const TfToken & variant,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779429"></a>

## Sdf_PathNode::FindOrCreateTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 130 · prototype

```
Sdf_PathPropNodeHandle Sdf_PathNode::FindOrCreateTarget(Sdf_PathNode const * parent,SdfPath const & targetPath,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779430"></a>

## Sdf_PathNode::FindOrCreateRelationalAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 135 · prototype

```
Sdf_PathPropNodeHandle Sdf_PathNode::FindOrCreateRelationalAttribute(Sdf_PathNode const * parent,const TfToken & name,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779431"></a>

## Sdf_PathNode::FindOrCreateMapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 140 · prototype

```
Sdf_PathPropNodeHandle Sdf_PathNode::FindOrCreateMapper(Sdf_PathNode const * parent,SdfPath const & targetPath,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779432"></a>

## Sdf_PathNode::FindOrCreateMapperArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 144 · prototype

```
Sdf_PathPropNodeHandle Sdf_PathNode::FindOrCreateMapperArg(Sdf_PathNode const * parent,const TfToken & name,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779433"></a>

## Sdf_PathNode::FindOrCreateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 148 · prototype

```
Sdf_PathPropNodeHandle Sdf_PathNode::FindOrCreateExpression(Sdf_PathNode const * parent,TfFunctionRef<bool ()> isValid)
```

Реализация для этой записи пока не установлена.

<a id="sym-779434"></a>

## Sdf_PathNode::GetAbsoluteRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 151 · prototype

```
Sdf_PathNode const * Sdf_PathNode::GetAbsoluteRootNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779435"></a>

## Sdf_PathNode::GetRelativeRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 152 · prototype

```
Sdf_PathNode const * Sdf_PathNode::GetRelativeRootNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779436"></a>

## Sdf_PathNode::GetNodeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 154 · function

```
NodeType Sdf_PathNode::GetNodeType() const
```

Возвращает результат NodeType с аргументами _nodeType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает NodeType(_nodeType)
```

<a id="sym-779437"></a>

## Sdf_PathNode::RemoveCommonSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 157 · prototype

```
std::pair<Sdf_PathNode const *,Sdf_PathNode const * > Sdf_PathNode::RemoveCommonSuffix(Sdf_PathNode const * a,Sdf_PathNode const * b,bool stopAtRootPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-779438"></a>

## Sdf_PathNode::GetParentNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 162 · function

```
Sdf_PathNode const * Sdf_PathNode::GetParentNode() const
```

Возвращает результат _parent.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает _parent.get()
```

<a id="sym-779439"></a>

## Sdf_PathNode::GetElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 164 · function

```
size_t Sdf_PathNode::GetElementCount() const
```

AST · строки 164–164

```
164 Возвращает _elementCount
```

<a id="sym-779440"></a>

## Sdf_PathNode::IsAbsolutePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 165 · function

```
bool Sdf_PathNode::IsAbsolutePath() const
```

AST · строки 165–165

```
165 Возвращает _nodeFlags & IsAbsoluteFlag
```

<a id="sym-779441"></a>

## Sdf_PathNode::IsAbsoluteRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 166 · function

```
bool Sdf_PathNode::IsAbsoluteRoot() const
```

AST · строки 166–166

```
166 Возвращает IsAbsolutePath() & (!_elementCount)
```

<a id="sym-779442"></a>

## Sdf_PathNode::ContainsTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 167 · function

```
bool Sdf_PathNode::ContainsTargetPath() const
```

AST · строки 167–169

```
168 Возвращает _nodeFlags & ContainsTargetPathFlag
```

<a id="sym-779443"></a>

## Sdf_PathNode::IsNamespaced

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 170 · function

```
bool Sdf_PathNode::IsNamespaced() const
```

AST · строки 170–175

```
173 Возвращает ((_nodeType == PrimPropertyNode) | (_nodeType == RelationalAttributeNode)) && _IsNamespacedImpl()
```

<a id="sym-779444"></a>

## Sdf_PathNode::ContainsPrimVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 177 · function

```
bool Sdf_PathNode::ContainsPrimVariantSelection() const
```

AST · строки 177–179

```
178 Возвращает _nodeFlags & ContainsPrimVarSelFlag
```

<a id="sym-779445"></a>

## Sdf_PathNode::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 185 · prototype

```
const TfToken & Sdf_PathNode::GetName() const
```

[Разбор связанной реализации](symbols-0780.md#sym-779508)

Комментарий исходника

```
For PrimNode, PrimPropertyNode, RelationalAttributeNode, and
MapperArgNode this is the name (with no "dot" for
properties/relational attributes/mapper args). For others, it
is EmptyToken.
```

<a id="sym-779446"></a>

## Sdf_PathNode::GetTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 189 · prototype

```
const SdfPath & Sdf_PathNode::GetTargetPath() const
```

[Разбор связанной реализации](symbols-0780.md#sym-779509)

Комментарий исходника

```
For TargetNode and MapperNode this is the target path.
For others, it is InvalidPath.
```

<a id="sym-779447"></a>

## Sdf_PathNode::GetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 192 · prototype

```
const VariantSelectionType & Sdf_PathNode::GetVariantSelection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779448"></a>

## Sdf_PathNode::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 196 · prototype

```
TfToken Sdf_PathNode::GetElement() const
```

[Разбор связанной реализации](symbols-0780.md#sym-779511)

Комментарий исходника

```
Returns the path element string (".name" for properties, "[path]" for
targets, etc...)
```

<a id="sym-779449"></a>

## Sdf_PathNode::GetPathToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 200 · prototype

```
SDF_API const TfToken & Sdf_PathNode::GetPathToken(Sdf_PathNode const * primPart,Sdf_PathNode const * propPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-779450"></a>

## Sdf_PathNode::GetPathAsToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 204 · prototype

```
SDF_API TfToken Sdf_PathNode::GetPathAsToken(Sdf_PathNode const * primPart,Sdf_PathNode const * propPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-779451"></a>

## Sdf_PathNode::GetDebugText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 207 · prototype

```
char const * Sdf_PathNode::GetDebugText(Sdf_PathNode const * primPart,Sdf_PathNode const * propPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-779452"></a>

## Sdf_PathNode::LessThan::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 212 · function

```
bool Sdf_PathNode::LessThan::operator ()(T const & a,T const & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 212–214

```
213 Возвращает a < b
```

<a id="sym-779453"></a>

## Sdf_PathNode::Compare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 220 · prototype

```
bool Sdf_PathNode::Compare(const Sdf_PathNode & rhs) const
```

[Разбор связанной реализации](symbols-0780.md#sym-779506)

Комментарий исходника

```
This operator only works properly when the rhs has the same parent
as this node.
```

<a id="sym-779454"></a>

## Sdf_PathNode::GetCurrentRefCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 224 · function

```
uint32_t Sdf_PathNode::GetCurrentRefCount() const
```

AST · строки 224–226

```
225 Возвращает _refCount.load(std::memory_order_relaxed) & RefCountMask
```

<a id="sym-779455"></a>

## Sdf_PathNode::Sdf_PathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 229 · function

```
Sdf_PathNode::Sdf_PathNode(Sdf_PathNode const * parent,NodeType nodeType)
```

AST · строки 229–237

```
230 Инициализирует — : _parent(TfDelegatedCountIncrementTag, parent) , _refCount(1) , _elementCount(parent ? parent->_elementCount + 1 : 1) , _nodeType(nodeType) , _nodeFlags( (parent ? parent->_nodeFlags : 0) | _NodeTypeToFlags(nodeType))
236 Пустое тело функции.
```

<a id="sym-779456"></a>

## Sdf_PathNode::Sdf_PathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 240 · prototype

```
Sdf_PathNode::Sdf_PathNode(bool isAbsolute)
```

Комментарий исходника

```
This constructor is used only to create the two special root nodes.
```

<a id="sym-779457"></a>

## Sdf_PathNode::~Sdf_PathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 242 · function

```
Sdf_PathNode::~Sdf_PathNode()
```

AST · строки 242–246

```
243 Если (_refCount.load(std::memory_order_relaxed) & HasTokenBit)
244   Вызывает _RemovePathTokenFromTable()
```

<a id="sym-779458"></a>

## Sdf_PathNode::_Destroy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 251 · prototype

```
void Sdf_PathNode::_Destroy() const
```

[Разбор связанной реализации](symbols-0780.md#sym-779507)

Комментарий исходника

```
Helper to downcast and destroy the dynamic type of this object -- this is
required since this class hierarchy doesn't use normal C++ polymorphism
for space reasons.
```

<a id="sym-779459"></a>

## Sdf_PathNode::_GetElementImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 253 · prototype

```
TfToken Sdf_PathNode::_GetElementImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779460"></a>

## Sdf_PathNode::_CreatePathToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 256 · prototype

```
TfToken Sdf_PathNode::_CreatePathToken(Sdf_PathNode const * primPart,Sdf_PathNode const * propPart)
```

Комментарий исходника

```
Helper function for GetPathToken, which lazily creates its token
```

<a id="sym-779461"></a>

## Sdf_PathNode::_WriteTextToBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 260 · prototype

```
void Sdf_PathNode::_WriteTextToBuffer(Sdf_PathNode const * primPart,Sdf_PathNode const * propPart,Buffer & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-779462"></a>

## Sdf_PathNode::_WriteTextToBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 265 · prototype

```
void Sdf_PathNode::_WriteTextToBuffer(SdfPath const & path,Buffer & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-779463"></a>

## Sdf_PathNode::_WriteText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 269 · prototype

```
void Sdf_PathNode::_WriteText(Buffer & out) const
```

Комментарий исходника

```
Append this element's text (same as GetElement()) to \p out.
```

<a id="sym-779464"></a>

## Sdf_PathNode::_RemovePathTokenFromTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 272 · prototype

```
SDF_API void Sdf_PathNode::_RemovePathTokenFromTable() const
```

Комментарий исходника

```
Helper for dtor, removes this path node's token from the token table.
```

<a id="sym-779465"></a>

## Sdf_PathNode::_EqualElement::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 276 · function

```
bool Sdf_PathNode::_EqualElement::operator ()(T const & a,T const & b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 276–278

```
277 Возвращает a == b
```

<a id="sym-779466"></a>

## Sdf_PathNode::_NodeTypeToFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 288 · function

```
uint8_t Sdf_PathNode::_NodeTypeToFlags(NodeType nt)
```

AST · строки 288–296

```
289 Если (nt == PrimVariantSelectionNode)
290   Возвращает ContainsPrimVarSelFlag
292 Если (nt == TargetNode || nt == MapperNode)
293   Возвращает ContainsTargetPathFlag
295 Возвращает 0
```

<a id="sym-779467"></a>

## Sdf_PathNode::_Downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 300 · function

```
Derived const * Sdf_PathNode::_Downcast() const
```

AST · строки 300–302

```
301 Возвращает static_cast<Derived const *>(this)
```

<a id="sym-779468"></a>

## Sdf_PathNode::_IsNamespacedImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 305 · prototype

```
bool Sdf_PathNode::_IsNamespacedImpl() const
```

Комментарий исходника

```
Helper to scan this node's name for the property namespace delimiter.
```

<a id="sym-779469"></a>

## Sdf_PathNode::_GetEmptyVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 308 · prototype

```
VariantSelectionType const & Sdf_PathNode::_GetEmptyVariantSelection() const
```

Комментарий исходника

```
Helper to return a const lvalue variant selection.
```

<a id="sym-779470"></a>

## Sdf_PrimPartPathNode::operator delete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 327 · prototype

```
SDF_API void Sdf_PrimPartPathNode::operator delete(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-779471"></a>

## Sdf_PropPartPathNode::operator delete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 333 · prototype

```
SDF_API void Sdf_PropPartPathNode::operator delete(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-779472"></a>

## Sdf_RootPathNode::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 341 · prototype

```
SDF_API Sdf_PathNode const * Sdf_RootPathNode::New(bool isAbsolute)
```

Реализация для этой записи пока не установлена.

<a id="sym-779473"></a>

## Sdf_RootPathNode::Sdf_RootPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 345 · function

```
Sdf_RootPathNode::Sdf_RootPathNode(bool isAbsolute)
```

AST · строки 345–345

```
345 Инициализирует — : Sdf_PrimPartPathNode(isAbsolute)
345 Пустое тело функции.
```

<a id="sym-779474"></a>

## Sdf_RootPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 347 · function

```
ComparisonType Sdf_RootPathNode::_GetComparisonValue() const
```

AST · строки 347–351

```
350 Возвращает !IsAbsolutePath()
```

<a id="sym-779475"></a>

## Sdf_PrimPathNode::Sdf_PrimPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 363 · function

```
Sdf_PrimPathNode::Sdf_PrimPathNode(Sdf_PathNode const * parent,const TfToken & name)
```

AST · строки 363–366

```
365 Инициализирует — : Sdf_PrimPartPathNode(parent, nodeType) , _name(name)
366 Пустое тело функции.
```

<a id="sym-779476"></a>

## Sdf_PrimPathNode::~Sdf_PrimPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 368 · prototype

```
SDF_API Sdf_PrimPathNode::~Sdf_PrimPathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779477"></a>

## Sdf_PrimPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 370 · function

```
const ComparisonType & Sdf_PrimPathNode::_GetComparisonValue() const
```

Границы Ctags · строки 370–370

```
370 Возвращает _name
```

<a id="sym-779478"></a>

## Sdf_PrimPropertyPathNode::Sdf_PrimPropertyPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 386 · function

```
Sdf_PrimPropertyPathNode::Sdf_PrimPropertyPathNode(Sdf_PathNode const * parent,const TfToken & name)
```

AST · строки 386–389

```
388 Инициализирует — : Sdf_PropPartPathNode(parent, nodeType) , _name(name)
389 Пустое тело функции.
```

<a id="sym-779479"></a>

## Sdf_PrimPropertyPathNode::~Sdf_PrimPropertyPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 391 · prototype

```
SDF_API Sdf_PrimPropertyPathNode::~Sdf_PrimPropertyPathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779480"></a>

## Sdf_PrimPropertyPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 397 · function

```
const ComparisonType & Sdf_PrimPropertyPathNode::_GetComparisonValue() const
```

Границы Ctags · строки 397–397

```
397 Возвращает _name
```

<a id="sym-779481"></a>

## Sdf_PrimVariantSelectionNode::_GetNameImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 408 · prototype

```
const TfToken & Sdf_PrimVariantSelectionNode::_GetNameImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779482"></a>

## Sdf_PrimVariantSelectionNode::_WriteTextImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 411 · prototype

```
void Sdf_PrimVariantSelectionNode::_WriteTextImpl(Buffer & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779483"></a>

## Sdf_PrimVariantSelectionNode::Sdf_PrimVariantSelectionNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 414 · function

```
Sdf_PrimVariantSelectionNode::Sdf_PrimVariantSelectionNode(Sdf_PathNode const * parent,const VariantSelectionType & variantSelection)
```

AST · строки 414–417

```
416 Инициализирует — : Sdf_PrimPartPathNode(parent, nodeType) , _variantSelection(new VariantSelectionType(variantSelection))
417 Пустое тело функции.
```

<a id="sym-779484"></a>

## Sdf_PrimVariantSelectionNode::~Sdf_PrimVariantSelectionNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 419 · prototype

```
SDF_API Sdf_PrimVariantSelectionNode::~Sdf_PrimVariantSelectionNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779485"></a>

## Sdf_PrimVariantSelectionNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 421 · function

```
const ComparisonType & Sdf_PrimVariantSelectionNode::_GetComparisonValue() const
```

Границы Ctags · строки 421–423

```
422 Возвращает *_variantSelection
```

<a id="sym-779486"></a>

## Sdf_TargetPathNode::_WriteTextImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 439 · prototype

```
void Sdf_TargetPathNode::_WriteTextImpl(Buffer & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779487"></a>

## Sdf_TargetPathNode::Sdf_TargetPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 442 · function

```
Sdf_TargetPathNode::Sdf_TargetPathNode(Sdf_PathNode const * parent,const SdfPath & targetPath)
```

AST · строки 442–445

```
444 Инициализирует — : Sdf_PropPartPathNode(parent, nodeType) , _targetPath(targetPath)
445 Пустое тело функции.
```

<a id="sym-779488"></a>

## Sdf_TargetPathNode::~Sdf_TargetPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 447 · prototype

```
SDF_API Sdf_TargetPathNode::~Sdf_TargetPathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779489"></a>

## Sdf_TargetPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 449 · function

```
const ComparisonType & Sdf_TargetPathNode::_GetComparisonValue() const
```

Границы Ctags · строки 449–449

```
449 Возвращает _targetPath
```

<a id="sym-779490"></a>

## Sdf_RelationalAttributePathNode::Sdf_RelationalAttributePathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 465 · function

```
Sdf_RelationalAttributePathNode::Sdf_RelationalAttributePathNode(Sdf_PathNode const * parent,const TfToken & name)
```

AST · строки 465–468

```
467 Инициализирует — : Sdf_PropPartPathNode(parent, nodeType) , _name(name)
468 Пустое тело функции.
```

<a id="sym-779491"></a>

## Sdf_RelationalAttributePathNode::~Sdf_RelationalAttributePathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 470 · prototype

```
SDF_API Sdf_RelationalAttributePathNode::~Sdf_RelationalAttributePathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779492"></a>

## Sdf_RelationalAttributePathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 472 · function

```
const ComparisonType & Sdf_RelationalAttributePathNode::_GetComparisonValue() const
```

Границы Ctags · строки 472–472

```
472 Возвращает _name
```

<a id="sym-779493"></a>

## Sdf_MapperPathNode::_WriteTextImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 488 · prototype

```
void Sdf_MapperPathNode::_WriteTextImpl(Buffer & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779494"></a>

## Sdf_MapperPathNode::Sdf_MapperPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 491 · function

```
Sdf_MapperPathNode::Sdf_MapperPathNode(Sdf_PathNode const * parent,const SdfPath & targetPath)
```

AST · строки 491–494

```
493 Инициализирует — : Sdf_PropPartPathNode(parent, nodeType) , _targetPath(targetPath)
494 Пустое тело функции.
```

<a id="sym-779495"></a>

## Sdf_MapperPathNode::~Sdf_MapperPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 496 · prototype

```
SDF_API Sdf_MapperPathNode::~Sdf_MapperPathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779496"></a>

## Sdf_MapperPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 498 · function

```
const ComparisonType & Sdf_MapperPathNode::_GetComparisonValue() const
```

Границы Ctags · строки 498–498

```
498 Возвращает _targetPath
```

<a id="sym-779497"></a>

## Sdf_MapperArgPathNode::_WriteTextImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 514 · prototype

```
void Sdf_MapperArgPathNode::_WriteTextImpl(Buffer & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779498"></a>

## Sdf_MapperArgPathNode::Sdf_MapperArgPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 517 · function

```
Sdf_MapperArgPathNode::Sdf_MapperArgPathNode(Sdf_PathNode const * parent,const TfToken & name)
```

AST · строки 517–520

```
519 Инициализирует — : Sdf_PropPartPathNode(parent, nodeType) , _name(name)
520 Пустое тело функции.
```

<a id="sym-779499"></a>

## Sdf_MapperArgPathNode::~Sdf_MapperArgPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 522 · prototype

```
SDF_API Sdf_MapperArgPathNode::~Sdf_MapperArgPathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779500"></a>

## Sdf_MapperArgPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 524 · function

```
const ComparisonType & Sdf_MapperArgPathNode::_GetComparisonValue() const
```

Границы Ctags · строки 524–524

```
524 Возвращает _name
```

<a id="sym-779501"></a>

## Sdf_ExpressionPathNode::_WriteTextImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 540 · prototype

```
void Sdf_ExpressionPathNode::_WriteTextImpl(Buffer & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779502"></a>

## Sdf_ExpressionPathNode::Sdf_ExpressionPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 543 · function

```
Sdf_ExpressionPathNode::Sdf_ExpressionPathNode(Sdf_PathNode const * parent)
```

AST · строки 543–544

```
544 Инициализирует — : Sdf_PropPartPathNode(parent, nodeType)
544 Пустое тело функции.
```

<a id="sym-779503"></a>

## Sdf_ExpressionPathNode::~Sdf_ExpressionPathNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 546 · prototype

```
SDF_API Sdf_ExpressionPathNode::~Sdf_ExpressionPathNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-779504"></a>

## Sdf_ExpressionPathNode::_GetComparisonValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 548 · function

```
ComparisonType Sdf_ExpressionPathNode::_GetComparisonValue() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 548–548

```
548 Возвращает nullptr
```

<a id="sym-779505"></a>

## Sdf_PathNodeCompare::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 591 · function

```
bool Sdf_PathNodeCompare::operator ()(const Sdf_PathNode & lhs,const Sdf_PathNode & rhs) const
```

AST · строки 591–596

```
593 Операция — typedef typename Sdf_PathNodeTypeToType<nodeType>::Type Type;
594 Возвращает Comp()(static_cast<const Type&>(lhs)._GetComparisonValue(), static_cast<const Type&>(rhs)._GetComparisonValue())
```

<a id="sym-779506"></a>

## Sdf_PathNode::Compare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 601 · function

```
bool Sdf_PathNode::Compare(const Sdf_PathNode & rhs) const
```

AST · строки 601–649

```
611 Объявляет — NodeType nodeType = GetNodeType(), rhsNodeType = rhs.GetNodeType();
612 Если (nodeType != rhsNodeType)
613   Возвращает Comp()(nodeType, rhsNodeType)
617 Выбор ветви — switch (nodeType)
618   Ветка Sdf_PathNode::PrimNode
619     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::PrimNode, Comp>()(*this, rhs)
621   Ветка Sdf_PathNode::PrimPropertyNode
622     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::PrimPropertyNode, Comp>()(*this, rhs)
624   Ветка Sdf_PathNode::RelationalAttributeNode
625     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::RelationalAttributeNode, Comp>()(*this, rhs)
627   Ветка Sdf_PathNode::MapperArgNode
628     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::MapperArgNode, Comp>()(*this, rhs)
630   Ветка Sdf_PathNode::TargetNode
631     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::TargetNode, Comp>()(*this, rhs)
633   Ветка Sdf_PathNode::MapperNode
634     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::MapperNode, Comp>()(*this, rhs)
636   Ветка Sdf_PathNode::PrimVariantSelectionNode
637     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::PrimVariantSelectionNode, Comp>()(*this, rhs)
639   Ветка Sdf_PathNode::ExpressionNode
640     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::ExpressionNode, Comp>()(*this, rhs)
642   Ветка Sdf_PathNode::RootNode
643     Возвращает Sdf_PathNodeCompare<Sdf_PathNode::RootNode, Comp>()(*this, rhs)
645   Ветка default
646     Вызывает TF_CODING_ERROR("Unhandled Sdf_PathNode::NodeType enumerant")
647     Возвращает false
```

<a id="sym-779507"></a>

## Sdf_PathNode::_Destroy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 652 · function

```
void Sdf_PathNode::_Destroy() const
```

AST · строки 652–677

```
655 Выбор ветви — switch (_nodeType)
656   Ветка RootNode
657     Возвращает delete _Downcast<Sdf_RootPathNode>()
658   Ветка PrimNode
659     Возвращает delete _Downcast<Sdf_PrimPathNode>()
660   Ветка PrimPropertyNode
661     Возвращает delete _Downcast<Sdf_PrimPropertyPathNode>()
662   Ветка PrimVariantSelectionNode
663     Возвращает delete _Downcast<Sdf_PrimVariantSelectionNode>()
664   Ветка TargetNode
665     Возвращает delete _Downcast<Sdf_TargetPathNode>()
666   Ветка RelationalAttributeNode
667     Возвращает delete _Downcast<Sdf_RelationalAttributePathNode>()
668   Ветка MapperNode
669     Возвращает delete _Downcast<Sdf_MapperPathNode>()
670   Ветка MapperArgNode
671     Возвращает delete _Downcast<Sdf_MapperArgPathNode>()
672   Ветка ExpressionNode
673     Возвращает delete _Downcast<Sdf_ExpressionPathNode>()
674   Ветка default
675     Завершает вызов без значения
676 Операция — ;
```

<a id="sym-779508"></a>

## Sdf_PathNode::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 680 · function

```
const TfToken & Sdf_PathNode::GetName() const
```

AST · строки 680–701

```
682 Выбор ветви — switch (_nodeType)
683   Ветка default
684     Возвращает SdfPathTokens->empty
685   Ветка RootNode
686     Возвращает IsAbsolutePath() ? SdfPathTokens->absoluteIndicator : SdfPathTokens->relativeRoot
688   Ветка PrimNode
689     Возвращает _Downcast<Sdf_PrimPathNode>()->_name
690   Ветка PrimPropertyNode
691     Возвращает _Downcast<Sdf_PrimPropertyPathNode>()->_name
692   Ветка PrimVariantSelectionNode
693     Возвращает _Downcast<Sdf_PrimVariantSelectionNode>()->_GetNameImpl()
694   Ветка RelationalAttributeNode
695     Возвращает _Downcast<Sdf_RelationalAttributePathNode>()->_name
696   Ветка MapperArgNode
697     Возвращает _Downcast<Sdf_MapperArgPathNode>()->_name
698   Ветка ExpressionNode
699     Возвращает SdfPathTokens->expressionIndicator
```

<a id="sym-779509"></a>

## Sdf_PathNode::GetTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 704 · function

```
const SdfPath & Sdf_PathNode::GetTargetPath() const
```

AST · строки 704–714

```
706 Выбор ветви — switch (_nodeType)
707   Ветка default
708     Возвращает SdfPath::EmptyPath()
709   Ветка TargetNode
710     Возвращает _Downcast<Sdf_TargetPathNode>()->_targetPath
711   Ветка MapperNode
712     Возвращает _Downcast<Sdf_MapperPathNode>()->_targetPath
713 Операция — ;
```

<a id="sym-779510"></a>

## Sdf_PathNode::GetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 717 · function

```
const Sdf_PathNode::VariantSelectionType & Sdf_PathNode::GetVariantSelection() const
```

AST · строки 717–723

```
719 Если (ARCH_LIKELY(_nodeType == PrimVariantSelectionNode))
720   Возвращает *_Downcast<Sdf_PrimVariantSelectionNode>()->_variantSelection
722 Возвращает _GetEmptyVariantSelection()
```

<a id="sym-779511"></a>

## Sdf_PathNode::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 726 · function

```
TfToken Sdf_PathNode::GetElement() const
```

AST · строки 726–736

```
728 Выбор ветви — switch (_nodeType)
729   Ветка RootNode
730     Возвращает TfToken()
731   Ветка PrimNode
732     Возвращает _Downcast<Sdf_PrimPathNode>()->_name
733   Ветка default
734     Возвращает _GetElementImpl()
735 Операция — ;
```

<a id="sym-779512"></a>

## Sdf_DumpPathStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 739 · prototype

```
SDF_API void Sdf_DumpPathStats()
```

Комментарий исходника

```
Diagnostic output.
```

<a id="sym-779513"></a>

## TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 741 · function

```
void TfDelegatedCountIncrement(const PXR_NS::Sdf_PathNode * p)
```

Передаёт управление p->_refCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 741–743

```
742 Вызывает p->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-779514"></a>

## TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathNode.h, строка 744 · function

```
void TfDelegatedCountDecrement(const PXR_NS::Sdf_PathNode * p)
```

AST · строки 744–748

```
745 Если ((p->_refCount.fetch_sub(1) & PXR_NS::Sdf_PathNode::RefCountMask) == 1)
746   Вызывает p->_Destroy()
```

<a id="sym-779515"></a>

## SdfPathPattern::SdfPathPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 36 · prototype

```
SDF_API SdfPathPattern::SdfPathPattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-779516"></a>

## SdfPathPattern::SdfPathPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 40 · prototype

```
SDF_API SdfPathPattern::SdfPathPattern(SdfPath const & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-779517"></a>

## SdfPathPattern::SdfPathPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 44 · prototype

```
SDF_API SdfPathPattern::SdfPathPattern(SdfPath && prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-779518"></a>

## SdfPathPattern::Everything

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 48 · prototype

```
SDF_API SdfPathPattern const & SdfPathPattern::Everything()
```

Реализация для этой записи пока не установлена.

<a id="sym-779519"></a>

## SdfPathPattern::EveryDescendant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 53 · prototype

```
SDF_API SdfPathPattern const & SdfPathPattern::EveryDescendant()
```

Реализация для этой записи пока не установлена.

<a id="sym-779520"></a>

## SdfPathPattern::Nothing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 56 · function

```
SdfPathPattern SdfPathPattern::Nothing()
```

AST · строки 56–58

```
57 Возвращает {}
```

<a id="sym-779521"></a>

## SdfPathPattern::Component::IsStretch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 67 · function

```
bool SdfPathPattern::Component::IsStretch() const
```

AST · строки 67–69

```
68 Возвращает predicateIndex == -1 && text.empty()
```

<a id="sym-779522"></a>

## SdfPathPattern::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 75 · function

```
bool SdfPathPattern::operator ==(Component const & l,Component const & r)
```

AST · строки 75–78

```
76 Возвращает std::tie(l.text, l.predicateIndex, l.isLiteral) == std::tie(r.text, r.predicateIndex, r.isLiteral)
```

<a id="sym-779523"></a>

## SdfPathPattern::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 80 · function

```
bool SdfPathPattern::operator !=(Component const & l,Component const & r)
```

AST · строки 80–82

```
81 Возвращает !(l == r)
```

<a id="sym-779524"></a>

## SdfPathPattern::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 85 · function

```
void SdfPathPattern::TfHashAppend(HashState & h,Component const & c)
```

Передаёт управление h.Append с аргументами c.text, c.predicateIndex, c.isLiteral. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает h.Append(c.text, c.predicateIndex, c.isLiteral)
```

<a id="sym-779525"></a>

## SdfPathPattern::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 89 · function

```
void SdfPathPattern::swap(Component & l,Component & r)
```

AST · строки 89–93

```
90 Объявляет — auto lt = std::tie(l.text, l.predicateIndex, l.isLiteral);
91 Объявляет — auto rt = std::tie(r.text, r.predicateIndex, r.isLiteral);
92 Вызывает swap(lt, rt)
```

<a id="sym-779526"></a>

## SdfPathPattern::CanAppendChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 99 · function

```
bool SdfPathPattern::CanAppendChild(std::string const & text,std::string * reason=nullptr) const
```

Возвращает результат CanAppendChild с аргументами text, {}, reason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает CanAppendChild(text, {}, reason)
```

<a id="sym-779527"></a>

## SdfPathPattern::CanAppendChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 108 · prototype

```
SDF_API bool SdfPathPattern::CanAppendChild(std::string const & text,SdfPredicateExpression const & predExpr,std::string * reason=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779528"></a>

## SdfPathPattern::AppendChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 120 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendChild(std::string const & text,SdfPredicateExpression && predExpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-779529"></a>

## SdfPathPattern::AppendChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 124 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendChild(std::string const & text,SdfPredicateExpression const & predExpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-779530"></a>

## SdfPathPattern::AppendChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 128 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendChild(std::string const & text)
```

Реализация для этой записи пока не установлена.

<a id="sym-779531"></a>

## SdfPathPattern::CanAppendProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 133 · function

```
bool SdfPathPattern::CanAppendProperty(std::string const & text,std::string * reason=nullptr) const
```

Возвращает результат CanAppendProperty с аргументами text, {}, reason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает CanAppendProperty(text, {}, reason)
```

<a id="sym-779532"></a>

## SdfPathPattern::CanAppendProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 142 · prototype

```
SDF_API bool SdfPathPattern::CanAppendProperty(std::string const & text,SdfPredicateExpression const & predExpr,std::string * reason=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779533"></a>

## SdfPathPattern::AppendProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 154 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendProperty(std::string const & text,SdfPredicateExpression && predExpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-779534"></a>

## SdfPathPattern::AppendProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 158 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendProperty(std::string const & text,SdfPredicateExpression const & predExpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-779535"></a>

## SdfPathPattern::AppendProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 162 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendProperty(std::string const & text)
```

Реализация для этой записи пока не установлена.

<a id="sym-779536"></a>

## SdfPathPattern::GetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 166 · function

```
SdfPath const & SdfPathPattern::GetPrefix() const
```

Границы Ctags · строки 166–168

```
167 Возвращает _prefix
```

<a id="sym-779537"></a>

## SdfPathPattern::GetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 171 · function

```
SdfPath SdfPathPattern::GetPrefix()
```

Возвращает результат std::move с аргументами _prefix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает std::move(_prefix)
```

<a id="sym-779538"></a>

## SdfPathPattern::SetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 178 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::SetPrefix(SdfPath && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-779539"></a>

## SdfPathPattern::SetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 181 · function

```
SdfPathPattern & SdfPathPattern::SetPrefix(SdfPath const & p)
```

Границы Ctags · строки 181–183

```
182 Возвращает SetPrefix(SdfPath(p))
```

<a id="sym-779540"></a>

## SdfPathPattern::HasLeadingStretch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 189 · prototype

```
SDF_API bool SdfPathPattern::HasLeadingStretch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779541"></a>

## SdfPathPattern::HasTrailingStretch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 194 · prototype

```
SDF_API bool SdfPathPattern::HasTrailingStretch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779542"></a>

## SdfPathPattern::AppendStretchIfPossible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 201 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::AppendStretchIfPossible()
```

Реализация для этой записи пока не установлена.

<a id="sym-779543"></a>

## SdfPathPattern::RemoveTrailingStretch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 206 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::RemoveTrailingStretch()
```

Реализация для этой записи пока не установлена.

<a id="sym-779544"></a>

## SdfPathPattern::RemoveTrailingComponent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 212 · prototype

```
SDF_API SdfPathPattern & SdfPathPattern::RemoveTrailingComponent()
```

Реализация для этой записи пока не установлена.

<a id="sym-779545"></a>

## SdfPathPattern::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 216 · prototype

```
SDF_API std::string SdfPathPattern::GetText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779546"></a>

## SdfPathPattern::GetComponents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 220 · function

```
std::vector<Component> const & SdfPathPattern::GetComponents() const
```

Границы Ctags · строки 220–222

```
221 Возвращает _components
```

<a id="sym-779547"></a>

## SdfPathPattern::GetComponents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 225 · function

```
std::vector<Component> SdfPathPattern::GetComponents()
```

Возвращает результат std::move с аргументами _components. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает std::move(_components)
```

<a id="sym-779548"></a>

## SdfPathPattern::GetPredicateExprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 232 · function

```
std::vector<SdfPredicateExpression> const & SdfPathPattern::GetPredicateExprs() const
```

AST · строки 232–234

```
233 Возвращает _predExprs
```

<a id="sym-779549"></a>

## SdfPathPattern::GetPredicateExprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 238 · function

```
std::vector<SdfPredicateExpression> SdfPathPattern::GetPredicateExprs()
```

Возвращает результат std::move с аргументами _predExprs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–240

```
239 Возвращает std::move(_predExprs)
```

<a id="sym-779550"></a>

## SdfPathPattern::IsProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 244 · function

```
bool SdfPathPattern::IsProperty() const
```

AST · строки 244–246

```
245 Возвращает _isProperty
```

<a id="sym-779551"></a>

## SdfPathPattern::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 249 · function

```
SdfPathPattern::operator bool() const
```

Границы Ctags · строки 249–251

```
250 Возвращает !_prefix.IsEmpty()
```

<a id="sym-779552"></a>

## SdfPathPattern::SdfPathPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 254 · prototype

```
SdfPathPattern::SdfPathPattern(SdfPath prefix,std::vector<Component> && components,std::vector<SdfPredicateExpression> && predExprs,bool isProperty)
```

Вхождение вызова · строки 254–257

```
254 В теле другой функции вызывается SdfPathPattern(SdfPath prefix, std::vector<Component> &&components, std::vector<SdfPredicateExpression> &&predExprs, bool isProperty). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-779553"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 260 · function

```
void TfHashAppend(HashState & h,SdfPathPattern const & pat)
```

Передаёт управление h.Append с аргументами pat._prefix, pat._components, pat._predExprs, pat._isProperty. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
261 Вызывает h.Append(pat._prefix, pat._components, pat._predExprs, pat._isProperty)
```

<a id="sym-779554"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 266 · function

```
bool operator ==(SdfPathPattern const & l,SdfPathPattern const & r)
```

AST · строки 266–271

```
267 Возвращает std::tie(l._prefix, l._components, l._predExprs, l._isProperty) == std::tie(r._prefix, r._components, r._predExprs, r._isProperty)
```

<a id="sym-779555"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 274 · function

```
bool operator !=(SdfPathPattern const & l,SdfPathPattern const & r)
```

AST · строки 274–276

```
275 Возвращает !(l == r)
```

<a id="sym-779556"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPattern.h, строка 278 · function

```
void swap(SdfPathPattern & l,SdfPathPattern & r)
```

AST · строки 278–284

```
279 Объявляет — auto lt = std::tie( l._prefix, l._components, l._predExprs, l._isProperty);
281 Объявляет — auto rt = std::tie( r._prefix, r._components, r._predExprs, r._isProperty);
283 Вызывает swap(lt, rt)
```

<a id="sym-779557"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 113 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 113–115

```
114 Вызывает builder.pattern.SetPrefix(SdfPath::AbsoluteRootPath())
```

<a id="sym-779558"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 122 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 122–125

```
124 Вызывает TF_VERIFY(builder.pattern.AppendStretchIfPossible())
```

<a id="sym-779559"></a>

## SdfPathPatternActions::PathPatternAction::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 136 · function

```
void SdfPathPatternActions::PathPatternAction::success(Input const & in,SdfPredicateExprBuilder & predExprBuilder,PatternBuilder & builder)
```

AST · строки 136–140

```
139 Записывает в builder.curPredExpr значение predExprBuilder.Finish()
```

<a id="sym-779560"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 147 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 147–149

```
148 Записывает в builder.curElemText значение in.string()
```

<a id="sym-779561"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 156 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 156–158

```
157 Записывает в builder.curElemText значение in.string()
```

<a id="sym-779562"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 165 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 165–169

```
166 Вызывает builder.pattern.AppendChild(builder.curElemText, builder.curPredExpr)
167 Вызывает builder.curElemText.clear()
168 Записывает в builder.curPredExpr значение SdfPredicateExpression()
```

<a id="sym-779563"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 176 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 176–181

```
177 Вызывает builder.pattern.AppendProperty(builder.curElemText, builder.curPredExpr)
179 Вызывает builder.curElemText.clear()
180 Записывает в builder.curPredExpr значение SdfPredicateExpression()
```

<a id="sym-779564"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 188 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

AST · строки 188–190

```
189 Вызывает builder.pattern.SetPrefix(SdfPath::ReflexiveRelativePath())
```

<a id="sym-779565"></a>

## SdfPathPatternActions::PathPatternAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathPatternParser.h, строка 197 · function

```
void SdfPathPatternActions::PathPatternAction::apply(Input const & in,PatternBuilder & builder)
```

Передаёт управление builder.pattern.AppendChild с аргументами "..". Сам вызов записан как отдельная инструкция.

AST · строки 197–199

```
198 Вызывает builder.pattern.AppendChild("..")
```

<a id="sym-779566"></a>

## Sdf_VisitPathTableInParallel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_API void Sdf_VisitPathTableInParallel(void **,size_t,TfFunctionRef<void (void * &)>)
```

Реализация для этой записи пока не установлена.

<a id="sym-779567"></a>

## SdfPathTable::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 80 · prototype

```
SdfPathTable::_Entry::_Entry(const _Entry &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-779568"></a>

## SdfPathTable::_Entry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 81 · prototype

```
_Entry & SdfPathTable::_Entry::operator =(const _Entry &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-779569"></a>

## SdfPathTable::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 82 · function

```
SdfPathTable::_Entry::_Entry(value_type const & value,_Entry * n)
```

AST · строки 82–86

```
83 Инициализирует — : value(value) , next(n) , firstChild(nullptr) , nextSiblingOrParent(nullptr, false)
86 Пустое тело функции.
```

<a id="sym-779570"></a>

## SdfPathTable::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 88 · function

```
SdfPathTable::_Entry::_Entry(value_type && value,_Entry * n)
```

AST · строки 88–92

```
89 Инициализирует — : value(std::move(value)) , next(n) , firstChild(nullptr) , nextSiblingOrParent(nullptr, false)
92 Пустое тело функции.
```

<a id="sym-779571"></a>

## SdfPathTable::_Entry::GetNextSibling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 96 · function

```
_Entry * SdfPathTable::_Entry::GetNextSibling()
```

AST · строки 96–99

```
97 Возвращает nextSiblingOrParent.template BitsAs<bool>() ? nextSiblingOrParent.Get() : 0
```

<a id="sym-779572"></a>

## SdfPathTable::_Entry::GetNextSibling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 102 · function

```
_Entry const * SdfPathTable::_Entry::GetNextSibling() const
```

AST · строки 102–105

```
103 Возвращает nextSiblingOrParent.template BitsAs<bool>() ? nextSiblingOrParent.Get() : 0
```

<a id="sym-779573"></a>

## SdfPathTable::_Entry::GetParentLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 109 · function

```
_Entry * SdfPathTable::_Entry::GetParentLink()
```

AST · строки 109–112

```
110 Возвращает nextSiblingOrParent.template BitsAs<bool>() ? 0 : nextSiblingOrParent.Get()
```

<a id="sym-779574"></a>

## SdfPathTable::_Entry::GetParentLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 115 · function

```
_Entry const * SdfPathTable::_Entry::GetParentLink() const
```

AST · строки 115–118

```
116 Возвращает nextSiblingOrParent.template BitsAs<bool>() ? 0 : nextSiblingOrParent.Get()
```

<a id="sym-779575"></a>

## SdfPathTable::_Entry::SetSibling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 122 · function

```
void SdfPathTable::_Entry::SetSibling(_Entry * sibling)
```

Передаёт управление nextSiblingOrParent.Set с аргументами sibling, /* isSibling */ true. Сам вызов записан как отдельная инструкция.

AST · строки 122–124

```
123 Вызывает nextSiblingOrParent.Set(sibling, /* isSibling */ true)
```

<a id="sym-779576"></a>

## SdfPathTable::_Entry::SetParentLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 128 · function

```
void SdfPathTable::_Entry::SetParentLink(_Entry * parent)
```

Передаёт управление nextSiblingOrParent.Set с аргументами parent, /* isSibling */ false. Сам вызов записан как отдельная инструкция.

AST · строки 128–130

```
129 Вызывает nextSiblingOrParent.Set(parent, /* isSibling */ false)
```

<a id="sym-779577"></a>

## SdfPathTable::_Entry::AddChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 133 · function

```
void SdfPathTable::_Entry::AddChild(_Entry * child)
```

AST · строки 133–141

```
136 Если (firstChild)
137   Вызывает child->SetSibling(firstChild)
138 Иначе
139   Вызывает child->SetParentLink(this)
140 Записывает в firstChild значение child
```

<a id="sym-779578"></a>

## SdfPathTable::_Entry::RemoveChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 143 · function

```
void SdfPathTable::_Entry::RemoveChild(_Entry * child)
```

AST · строки 143–157

```
145 Если (child == firstChild)
146   Записывает в firstChild значение child->GetNextSibling()
147 Иначе
150   Объявляет — _Entry *prev, *cur = firstChild;
151   Тело цикла — do
152     Записывает в prev значение cur
153     Записывает в cur значение prev->GetNextSibling()
151   Условие продолжения — (cur != child)
155   Записывает в prev->nextSiblingOrParent значение cur->nextSiblingOrParent
```

<a id="sym-779579"></a>

## SdfPathTable::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 197 · prototype

```
SdfPathTable::Iterator::Iterator()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779580"></a>

## SdfPathTable::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 201 · function

```
SdfPathTable::Iterator::Iterator(Iterator<OtherVal,OtherEntryPtr> const & other)
```

AST · строки 201–203

```
202 Инициализирует — : _entry(other._entry)
203 Пустое тело функции.
```

<a id="sym-779581"></a>

## SdfPathTable::Iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 205 · function

```
reference SdfPathTable::Iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает dereference()
```

<a id="sym-779582"></a>

## SdfPathTable::Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 206 · function

```
pointer SdfPathTable::Iterator::operator ->() const
```

AST · строки 206–206

```
206 Возвращает &(dereference())
```

<a id="sym-779583"></a>

## SdfPathTable::Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 208 · function

```
Iterator & SdfPathTable::Iterator::operator ++()
```

Границы Ctags · строки 208–211

```
209 Вызывает increment()
210 Возвращает *this
```

<a id="sym-779584"></a>

## SdfPathTable::Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 213 · function

```
Iterator SdfPathTable::Iterator::operator ++(int)
```

AST · строки 213–217

```
214 Объявляет — Iterator result(*this);
215 Вызывает increment()
216 Возвращает result
```

<a id="sym-779585"></a>

## SdfPathTable::Iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 220 · function

```
bool SdfPathTable::Iterator::operator ==(Iterator<OtherVal,OtherEntryPtr> const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает equal(other)
```

<a id="sym-779586"></a>

## SdfPathTable::Iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 225 · function

```
bool SdfPathTable::Iterator::operator !=(Iterator<OtherVal,OtherEntryPtr> const & other) const
```

AST · строки 225–227

```
226 Возвращает !equal(other)
```

<a id="sym-779587"></a>

## SdfPathTable::Iterator::GetNextSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 232 · function

```
Iterator SdfPathTable::Iterator::GetNextSubtree() const
```

AST · строки 232–251

```
233 Объявляет — Iterator result(0);
234 Если (_entry)
235   Если (EntryPtr sibling = _entry->GetNextSibling())
237     Записывает в result._entry значение sibling
238   Иначе
241     Цикл — for (EntryPtr p = _entry->GetParentLink(); p; p = p->GetParentLink())
243       Если (EntryPtr sibling = p->GetNextSibling())
244         Записывает в result._entry значение sibling
245         Выходит из ближайшего цикла или switch — break;
250 Возвращает result
```

<a id="sym-779588"></a>

## SdfPathTable::Iterator::HasChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 255 · function

```
bool SdfPathTable::Iterator::HasChild() const
```

Возвращает результат bool с аргументами _entry->firstChild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает bool(_entry->firstChild)
```

<a id="sym-779589"></a>

## SdfPathTable::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 263 · function

```
SdfPathTable::Iterator::Iterator(EntryPtr entry)
```

AST · строки 263–264

```
264 Инициализирует — : _entry(entry)
264 Пустое тело функции.
```

<a id="sym-779590"></a>

## SdfPathTable::Iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 269 · function

```
void SdfPathTable::Iterator::increment()
```

AST · строки 269–273

```
271 Записывает в _entry значение _entry->firstChild ? _entry->firstChild : GetNextSubtree()._entry
```

<a id="sym-779591"></a>

## SdfPathTable::Iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 278 · function

```
bool SdfPathTable::Iterator::equal(Iterator<OtherVal,OtherEntryPtr> const & other) const
```

Результат определяет оператор == для левого операнда _entry и правого операнда other._entry.

AST · строки 278–280

```
279 Возвращает _entry == other._entry
```

<a id="sym-779592"></a>

## SdfPathTable::Iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 283 · function

```
ValType & SdfPathTable::Iterator::dereference() const
```

Границы Ctags · строки 283–285

```
284 Возвращает _entry->value
```

<a id="sym-779593"></a>

## SdfPathTable::NodeHandle::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 310 · function

```
NodeHandle SdfPathTable::NodeHandle::New(value_type const & value)
```

AST · строки 310–314

```
311 Объявляет — NodeHandle ret;
312 Вызывает ret._unlinkedEntry.reset(new _Entry(value, nullptr))
313 Возвращает ret
```

<a id="sym-779594"></a>

## SdfPathTable::NodeHandle::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 318 · function

```
NodeHandle SdfPathTable::NodeHandle::New(value_type && value)
```

AST · строки 318–322

```
319 Объявляет — NodeHandle ret;
320 Вызывает ret._unlinkedEntry.reset(new _Entry(std::move(value), nullptr))
321 Возвращает ret
```

<a id="sym-779595"></a>

## SdfPathTable::NodeHandle::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 326 · function

```
NodeHandle SdfPathTable::NodeHandle::New(key_type const & key,mapped_type const & mapped)
```

Возвращает результат New с аргументами { key, mapped }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–328

```
327 Возвращает New({ key, mapped })
```

<a id="sym-779596"></a>

## SdfPathTable::NodeHandle::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 333 · function

```
key_type const & SdfPathTable::NodeHandle::GetKey() const
```

Границы Ctags · строки 333–335

```
334 Возвращает _unlinkedEntry->value.first
```

<a id="sym-779597"></a>

## SdfPathTable::NodeHandle::GetMutableKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 340 · function

```
key_type & SdfPathTable::NodeHandle::GetMutableKey()
```

Границы Ctags · строки 340–342

```
341 Возвращает _unlinkedEntry->value.first
```

<a id="sym-779598"></a>

## SdfPathTable::NodeHandle::GetMapped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 347 · function

```
mapped_type const & SdfPathTable::NodeHandle::GetMapped() const
```

Границы Ctags · строки 347–349

```
348 Возвращает _unlinkedEntry->value.second
```

<a id="sym-779599"></a>

## SdfPathTable::NodeHandle::GetMutableMapped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 354 · function

```
mapped_type & SdfPathTable::NodeHandle::GetMutableMapped()
```

Границы Ctags · строки 354–356

```
355 Возвращает _unlinkedEntry->value.second
```

<a id="sym-779600"></a>

## SdfPathTable::NodeHandle::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 360 · function

```
bool SdfPathTable::NodeHandle::IsValid() const
```

AST · строки 360–362

```
361 Возвращает static_cast<bool>(_unlinkedEntry)
```

<a id="sym-779601"></a>

## SdfPathTable::NodeHandle::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 366 · function

```
SdfPathTable::NodeHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–368

```
367 Возвращает IsValid()
```

<a id="sym-779602"></a>

## SdfPathTable::NodeHandle::reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 372 · function

```
void SdfPathTable::NodeHandle::reset()
```

Передаёт управление _unlinkedEntry.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–374

```
373 Вызывает _unlinkedEntry.reset()
```

<a id="sym-779603"></a>

## SdfPathTable::SdfPathTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 381 · function

```
SdfPathTable::SdfPathTable()
```

AST · строки 381–381

```
381 Инициализирует — : _size(0), _mask(0)
381 Пустое тело функции.
```

<a id="sym-779604"></a>

## SdfPathTable::SdfPathTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 384 · function

```
SdfPathTable::SdfPathTable(SdfPathTable const & other)
```

AST · строки 384–408

```
385 Инициализирует — : _buckets(other._buckets.size()) , _size(0) // size starts at 0, since we insert elements. , _mask(other._mask)
391 Цикл — for (const_iterator i = other.begin(), end = other.end(); i != end; ++i)
393   Объявляет — iterator j = _InsertInTable(*i).first;
395   Если (i._entry->firstChild && !j._entry->firstChild)
396     Записывает в j._entry->firstChild значение _InsertInTable(i._entry->firstChild->value).first._entry
400   Если (i._entry->nextSiblingOrParent.Get() && !j._entry->nextSiblingOrParent.Get())
402     Вызывает j._entry->nextSiblingOrParent.Set( _InsertInTable(i._entry->nextSiblingOrParent. Get()->value).first._entry, i._entry->nextSiblingOrParent.template BitsAs<bool>())
```

<a id="sym-779605"></a>

## SdfPathTable::SdfPathTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 411 · function

```
SdfPathTable::SdfPathTable(SdfPathTable && other)
```

AST · строки 411–418

```
412 Инициализирует — : _buckets(std::move(other._buckets)) , _size(other._size) , _mask(other._mask)
416 Записывает в other._size значение 0
417 Записывает в other._mask значение 0
```

<a id="sym-779606"></a>

## SdfPathTable::~SdfPathTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 421 · function

```
SdfPathTable::~SdfPathTable()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает clear()
```

<a id="sym-779607"></a>

## SdfPathTable::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 427 · function

```
SdfPathTable & SdfPathTable::operator =(SdfPathTable const & other)
```

Границы Ctags · строки 427–431

```
428 Если (this != &other)
429   Вызывает SdfPathTable(other).swap(*this)
430 Возвращает *this
```

<a id="sym-779608"></a>

## SdfPathTable::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 434 · function

```
SdfPathTable & SdfPathTable::operator =(SdfPathTable && other)
```

Границы Ctags · строки 434–438

```
435 Если (this != &other)
436   Вызывает SdfPathTable(std::move(other)).swap(*this)
437 Возвращает *this
```

<a id="sym-779609"></a>

## SdfPathTable::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 441 · function

```
iterator SdfPathTable::begin()
```

AST · строки 441–446

```
443 Если (empty())
444   Возвращает end()
445 Возвращает find(SdfPath::AbsoluteRootPath())
```

<a id="sym-779610"></a>

## SdfPathTable::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 449 · function

```
const_iterator SdfPathTable::begin() const
```

AST · строки 449–454

```
451 Если (empty())
452   Возвращает end()
453 Возвращает find(SdfPath::AbsoluteRootPath())
```

<a id="sym-779611"></a>

## SdfPathTable::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 457 · function

```
iterator SdfPathTable::end()
```

Возвращает результат iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–459

```
458 Возвращает iterator(0)
```

<a id="sym-779612"></a>

## SdfPathTable::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 462 · function

```
const_iterator SdfPathTable::end() const
```

Возвращает результат const_iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–464

```
463 Возвращает const_iterator(0)
```

<a id="sym-779613"></a>

## SdfPathTable::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 472 · function

```
bool SdfPathTable::erase(SdfPath const & path)
```

AST · строки 472–478

```
473 Объявляет — iterator i = find(path);
474 Если (i == end())
475   Возвращает false
476 Вызывает erase(i)
477 Возвращает true
```

<a id="sym-779614"></a>

## SdfPathTable::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 486 · function

```
void SdfPathTable::erase(iterator const & i)
```

AST · строки 486–493

```
489 Объявляет — _Entry * const entry = i._entry;
490 Вызывает _EraseSubtree(entry)
491 Вызывает _RemoveFromParent(entry)
492 Вызывает _EraseFromTable(entry)
```

<a id="sym-779615"></a>

## SdfPathTable::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 497 · function

```
iterator SdfPathTable::find(SdfPath const & path)
```

AST · строки 497–506

```
498 Если (!empty())
500   Цикл — for (_Entry *e = _buckets[_Hash(path)]; e; e = e->next)
501     Если (e->value.first == path)
502       Возвращает iterator(e)
505 Возвращает end()
```

<a id="sym-779616"></a>

## SdfPathTable::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 510 · function

```
const_iterator SdfPathTable::find(SdfPath const & path) const
```

AST · строки 510–519

```
511 Если (!empty())
513   Цикл — for (_Entry const *e = _buckets[_Hash(path)]; e; e = e->next)
514     Если (e->value.first == path)
515       Возвращает const_iterator(e)
518 Возвращает end()
```

<a id="sym-779617"></a>

## SdfPathTable::FindSubtreeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 525 · function

```
std::pair<iterator,iterator> SdfPathTable::FindSubtreeRange(SdfPath const & path)
```

AST · строки 525–530

```
526 Объявляет — std::pair<iterator, iterator> result;
527 Записывает в result.first значение find(path)
528 Записывает в result.second значение result.first.GetNextSubtree()
529 Возвращает result
```

<a id="sym-779618"></a>

## SdfPathTable::FindSubtreeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 536 · function

```
std::pair<const_iterator,const_iterator> SdfPathTable::FindSubtreeRange(SdfPath const & path) const
```

AST · строки 536–541

```
537 Объявляет — std::pair<const_iterator, const_iterator> result;
538 Записывает в result.first значение find(path)
539 Записывает в result.second значение result.first.GetNextSubtree()
540 Возвращает result
```

<a id="sym-779619"></a>

## SdfPathTable::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 544 · function

```
size_t SdfPathTable::count(SdfPath const & path) const
```

AST · строки 544–546

```
545 Возвращает find(path) != end()
```

<a id="sym-779620"></a>

## SdfPathTable::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 549 · function

```
size_t SdfPathTable::size() const
```

AST · строки 549–549

```
549 Возвращает _size
```

<a id="sym-779621"></a>

## SdfPathTable::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 552 · function

```
bool SdfPathTable::empty() const
```

AST · строки 552–552

```
552 Возвращает !size()
```

<a id="sym-779622"></a>

## SdfPathTable::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 565 · function

```
_IterBoolPair SdfPathTable::insert(value_type const & value)
```

AST · строки 565–573

```
567 Объявляет — _IterBoolPair result = _InsertInTable(value);
568 Если (result.second)
570   Вызывает _UpdateTreeForNewEntry(result)
572 Возвращает result
```

<a id="sym-779623"></a>

## SdfPathTable::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 581 · function

```
_IterBoolPair SdfPathTable::insert(NodeHandle && node)
```

AST · строки 581–589

```
583 Объявляет — _IterBoolPair result = _InsertInTable(std::move(node));
584 Если (result.second)
586   Вызывает _UpdateTreeForNewEntry(result)
588 Возвращает result
```

<a id="sym-779624"></a>

## SdfPathTable::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 595 · function

```
mapped_type & SdfPathTable::operator [](SdfPath const & path)
```

Границы Ctags · строки 595–597

```
596 Возвращает insert(value_type(path, mapped_type())).first->second
```

<a id="sym-779625"></a>

## SdfPathTable::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 603 · function

```
void SdfPathTable::clear()
```

AST · строки 603–615

```
605 Цикл — for (size_t i = 0, n = _buckets.size(); i != n; ++i)
606   Объявляет — _Entry *entry = _buckets[i];
607   Цикл с условием — while (entry)
608     Объявляет — _Entry *next = entry->next;
609     Операция — delete entry
610     Записывает в entry значение next
612   Записывает в _buckets[i] значение 0
614 Записывает в _size значение 0
```

<a id="sym-779626"></a>

## SdfPathTable::ClearInParallel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 619 · function

```
void SdfPathTable::ClearInParallel()
```

AST · строки 619–633

```
620 Объявляет — auto visitFn = [](void*& voidEntry) { _Entry *entry = static_cast<_Entry *>(voidEntry); while (entry) { _Entry *next = entry->next; delete entry; entry = next; } voidEntry = nullptr; };
630 Вызывает Sdf_VisitPathTableInParallel(reinterpret_cast<void **>(_buckets.data()), _buckets.size(), visitFn)
632 Записывает в _size значение 0
```

<a id="sym-779627"></a>

## SdfPathTable::ClearInParallel::__anon216e2d900102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 621 · function

```
SdfPathTable::ClearInParallel::__anon216e2d900102(void*& voidEntry)
```

Лямбда AST · строки 621–629

```
621 Захват лямбды — []
622 Объявляет — _Entry *entry = static_cast<_Entry *>(voidEntry);
623 Цикл с условием — while (entry)
624   Объявляет — _Entry *next = entry->next;
625   Операция — delete entry
626   Записывает в entry значение next
628 Записывает в voidEntry значение nullptr
```

<a id="sym-779628"></a>

## SdfPathTable::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 636 · function

```
void SdfPathTable::swap(SdfPathTable & other)
```

AST · строки 636–640

```
637 Вызывает _buckets.swap(other._buckets)
638 Вызывает std::swap(_size, other._size)
639 Вызывает std::swap(_mask, other._mask)
```

<a id="sym-779629"></a>

## SdfPathTable::GetBucketSizes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 643 · function

```
std::vector<size_t> SdfPathTable::GetBucketSizes() const
```

AST · строки 643–651

```
644 Объявляет — std::vector<size_t> sizes(_buckets.size(), 0u);
644 Операция — ;
645 Цикл — for (size_t i = 0, n = _buckets.size(); i != n; ++i)
646   Цикл — for (_Entry *entry = _buckets[i]; entry; entry = entry->next)
647     Операция — sizes[i]++
650 Возвращает sizes
```

<a id="sym-779630"></a>

## SdfPathTable::UpdateForRename

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 656 · function

```
void SdfPathTable::UpdateForRename(const SdfPath & oldName,const SdfPath & newName)
```

AST · строки 656–672

```
658 Если (oldName.GetParentPath() != newName.GetParentPath())
659   Вызывает TF_CODING_ERROR("Unexpected arguments.")
660   Завершает вызов без значения
663 Объявляет — std::pair<iterator, iterator> range = FindSubtreeRange(oldName);
664 Цикл — for (iterator i=range.first; i!=range.second; ++i)
665   Вызывает insert(value_type( i->first.ReplacePrefix(oldName, newName), i->second))
670 Если (range.first != range.second)
671   Вызывает erase(oldName)
```

<a id="sym-779631"></a>

## SdfPathTable::ParallelForEach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 680 · function

```
void SdfPathTable::ParallelForEach(Callback const & visitFn)
```

AST · строки 680–692

```
681 Объявляет — auto lambda = [&visitFn](void*& voidEntry) { _Entry *entry = static_cast<_Entry *>(voidEntry); while (entry) { visitFn(std::cref(entry->value.first), std::ref(entry->value.second)); entry = entry->next; } };
690 Вызывает Sdf_VisitPathTableInParallel(reinterpret_cast<void **>(_buckets.data()), _buckets.size(), lambda)
```

<a id="sym-779632"></a>

## SdfPathTable::ParallelForEach::__anon216e2d900202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 682 · function

```
SdfPathTable::ParallelForEach::__anon216e2d900202(void*& voidEntry)
```

Лямбда AST · строки 682–689

```
682 Захват лямбды — [&visitFn]
683 Объявляет — _Entry *entry = static_cast<_Entry *>(voidEntry);
684 Цикл с условием — while (entry)
685   Вызывает visitFn(std::cref(entry->value.first), std::ref(entry->value.second))
687   Записывает в entry значение entry->next
```

<a id="sym-779633"></a>

## SdfPathTable::ParallelForEach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 697 · function

```
void SdfPathTable::ParallelForEach(Callback const & visitFn) const
```

AST · строки 697–711

```
698 Объявляет — auto lambda = [&visitFn](void*& voidEntry) { const _Entry *entry = static_cast<const _Entry *>(voidEntry); while (entry) { visitFn(std::cref(entry->value.first), std::cref(entry->value.second)); entry = entry->next; } };
707 Вызывает Sdf_VisitPathTableInParallel( // Note: the const cast here is undone by the static cast above... reinterpret_cast<void **>(const_cast<_Entry**>(_buckets.data())), _buckets.size(), lambda)
```

<a id="sym-779634"></a>

## SdfPathTable::ParallelForEach::__anon216e2d900302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 699 · function

```
SdfPathTable::ParallelForEach::__anon216e2d900302(void*& voidEntry)
```

Лямбда AST · строки 699–706

```
699 Захват лямбды — [&visitFn]
700 Объявляет — const _Entry *entry = static_cast<const _Entry *>(voidEntry);
701 Цикл с условием — while (entry)
702   Вызывает visitFn(std::cref(entry->value.first), std::cref(entry->value.second))
704   Записывает в entry значение entry->next
```

<a id="sym-779635"></a>

## SdfPathTable::_GetParentPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 716 · function

```
SdfPath SdfPathTable::_GetParentPath(SdfPath const & path)
```

Возвращает результат path.GetParentPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–718

```
717 Возвращает path.GetParentPath()
```

<a id="sym-779636"></a>

## SdfPathTable::_UpdateTreeForNewEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 720 · function

```
void SdfPathTable::_UpdateTreeForNewEntry(_IterBoolPair const & iresult)
```

AST · строки 720–730

```
722 Объявляет — _Entry * const newEntry = iresult.first._entry;
723 Объявляет — SdfPath const &parentPath = _GetParentPath(newEntry->value.first);
724 Если (!parentPath.IsEmpty())
725   Объявляет — iterator parIter = insert(value_type(parentPath, mapped_type())).first;
728   Вызывает parIter._entry->AddChild(newEntry)
```

<a id="sym-779637"></a>

## SdfPathTable::_InsertInTableImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 735 · function

```
_IterBoolPair SdfPathTable::_InsertInTableImpl(key_type const & key,MakeEntryFn && makeEntry)
```

AST · строки 735–764

```
738 Если (_mask == 0)
739   Вызывает _Grow()
742 Объявляет — _Entry **bucketHead = &(_buckets[_Hash(key)]);
743 Цикл — for (_Entry *e = *bucketHead; e; e = e->next)
744   Если (e->value.first == key)
745     Возвращает _IterBoolPair(iterator(e), false)
751 Если (_IsTooFull())
752   Вызывает _Grow()
753   Записывает в bucketHead значение &(_buckets[_Hash(key)])
757 Записывает в *bucketHead значение std::forward<MakeEntryFn>(makeEntry)(*bucketHead)
760 Операция — ++_size
763 Возвращает _IterBoolPair(iterator(*bucketHead), true)
```

<a id="sym-779638"></a>

## SdfPathTable::_InsertInTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 766 · function

```
_IterBoolPair SdfPathTable::_InsertInTable(value_type const & value)
```

AST · строки 766–771

```
767 Возвращает _InsertInTableImpl( value.first, [&value](_Entry *next) { return new _Entry(value, next); })
```

<a id="sym-779639"></a>

## SdfPathTable::_InsertInTable::__anon216e2d900402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 768 · function

```
SdfPathTable::_InsertInTable::__anon216e2d900402(_Entry *next)
```

Лямбда AST · строки 768–770

```
768 Захват лямбды — [&value]
769 Возвращает new _Entry(value, next)
```

<a id="sym-779640"></a>

## SdfPathTable::_InsertInTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 773 · function

```
_IterBoolPair SdfPathTable::_InsertInTable(NodeHandle && node)
```

AST · строки 773–779

```
774 Возвращает _InsertInTableImpl( node.GetKey(), [&node](_Entry *next) mutable { node._unlinkedEntry->next = next; return node._unlinkedEntry.release(); })
```

<a id="sym-779641"></a>

## SdfPathTable::_InsertInTable::__anon216e2d900502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 775 · function

```
SdfPathTable::_InsertInTable::__anon216e2d900502(_Entry *next)
```

Лямбда AST · строки 775–778

```
775 Захват лямбды — [&node]
776 Записывает в node._unlinkedEntry->next значение next
777 Возвращает node._unlinkedEntry.release()
```

<a id="sym-779642"></a>

## SdfPathTable::_EraseFromTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 782 · function

```
void SdfPathTable::_EraseFromTable(_Entry * entry)
```

AST · строки 782–793

```
784 Объявляет — _Entry **cur = &_buckets[_Hash(entry->value.first)];
785 Цикл с условием — while (*cur != entry)
786   Записывает в cur значение &((*cur)->next)
789 Операция — --_size
790 Объявляет — _Entry *tmp = *cur;
791 Записывает в *cur значение tmp->next
792 Операция — delete tmp
```

<a id="sym-779643"></a>

## SdfPathTable::_EraseSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 796 · function

```
void SdfPathTable::_EraseSubtree(_Entry * entry)
```

AST · строки 796–802

```
798 Если (_Entry * const firstChild = entry->firstChild)
799   Вызывает _EraseSubtreeAndSiblings(firstChild)
800   Вызывает _EraseFromTable(firstChild)
```

<a id="sym-779644"></a>

## SdfPathTable::_EraseSubtreeAndSiblings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 806 · function

```
void SdfPathTable::_EraseSubtreeAndSiblings(_Entry * entry)
```

AST · строки 806–819

```
808 Вызывает _EraseSubtree(entry)
811 Объявляет — _Entry *sibling = entry->GetNextSibling();
812 Объявляет — _Entry *nextSibling = sibling ? sibling->GetNextSibling() : nullptr;
813 Цикл с условием — while (sibling)
814   Вызывает _EraseSubtree(sibling)
815   Вызывает _EraseFromTable(sibling)
816   Записывает в sibling значение nextSibling
817   Записывает в nextSibling значение sibling ? sibling->GetNextSibling() : nullptr
```

<a id="sym-779645"></a>

## SdfPathTable::_RemoveFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 823 · function

```
void SdfPathTable::_RemoveFromParent(_Entry * entry)
```

AST · строки 823–832

```
824 Если (entry->value.first == SdfPath::AbsoluteRootPath())
825   Завершает вызов без значения
828 Объявляет — iterator parIter = find(_GetParentPath(entry->value.first));
831 Вызывает parIter._entry->RemoveChild(entry)
```

<a id="sym-779646"></a>

## SdfPathTable::_Grow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 837 · function

```
void SdfPathTable::_Grow()
```

AST · строки 837–867

```
838 Объявляет — TfAutoMallocTag2 tag2("Sdf", "SdfPathTable::_Grow");
839 Объявляет — TfAutoMallocTag tag(__ARCH_PRETTY_FUNCTION__);
843 Записывает в _mask значение std::max(size_t(7), (_mask << 1) + 1)
844 Объявляет — _BucketVec newBuckets(_mask + 1);
847 Цикл — for (size_t i = 0, n = _buckets.size(); i != n; ++i)
848   Объявляет — _Entry *elem = _buckets[i];
849   Цикл с условием — while (elem)
851     Объявляет — _Entry *next = elem->next;
854     Объявляет — _Entry *&m = newBuckets[_Hash(elem->value.first)];
857     Записывает в elem->next значение m
858     Записывает в m значение elem
861     Записывает в elem значение next
866 Вызывает _buckets.swap(newBuckets)
```

<a id="sym-779647"></a>

## SdfPathTable::_IsTooFull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 870 · function

```
bool SdfPathTable::_IsTooFull() const
```

AST · строки 870–872

```
871 Возвращает _size > _buckets.size()
```

<a id="sym-779648"></a>

## SdfPathTable::_Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pathTable.h, строка 875 · function

```
size_t SdfPathTable::_Hash(SdfPath const & path) const
```

AST · строки 875–877

```
876 Возвращает path.GetHash() & _mask
```

<a id="sym-779649"></a>

## SdfPayload::SdfPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 48 · prototype

```
SDF_API SdfPayload::SdfPayload(const std::string & assetPath=std::string (),const SdfPath & primPath=SdfPath (),const SdfLayerOffset & layerOffset=SdfLayerOffset ())
```

Реализация для этой записи пока не установлена.

<a id="sym-779650"></a>

## SdfPayload::GetAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 54 · function

```
const std::string & SdfPayload::GetAssetPath() const
```

Границы Ctags · строки 54–56

```
55 Возвращает _assetPath
```

<a id="sym-779651"></a>

## SdfPayload::SetAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 62 · function

```
void SdfPayload::SetAssetPath(const std::string & assetPath)
```

AST · строки 62–66

```
65 Записывает в _assetPath значение SdfAssetPath(assetPath).GetAssetPath()
```

<a id="sym-779652"></a>

## SdfPayload::GetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 69 · function

```
const SdfPath & SdfPayload::GetPrimPath() const
```

Границы Ctags · строки 69–71

```
70 Возвращает _primPath
```

<a id="sym-779653"></a>

## SdfPayload::SetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 74 · function

```
void SdfPayload::SetPrimPath(const SdfPath & primPath)
```

Выполняет присваивание _primPath из primPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–76

```
75 Записывает в _primPath значение primPath
```

<a id="sym-779654"></a>

## SdfPayload::GetLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 79 · function

```
const SdfLayerOffset & SdfPayload::GetLayerOffset() const
```

Границы Ctags · строки 79–81

```
80 Возвращает _layerOffset
```

<a id="sym-779655"></a>

## SdfPayload::SetLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 84 · function

```
void SdfPayload::SetLayerOffset(const SdfLayerOffset & layerOffset)
```

Выполняет присваивание _layerOffset из layerOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–86

```
85 Записывает в _layerOffset значение layerOffset
```

<a id="sym-779656"></a>

## SdfPayload::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 89 · prototype

```
SDF_API bool SdfPayload::operator ==(const SdfPayload & rhs) const
```

Комментарий исходника

```
Returns whether this payload equals \a rhs.
```

<a id="sym-779657"></a>

## SdfPayload::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 92 · function

```
bool SdfPayload::operator !=(const SdfPayload & rhs) const
```

AST · строки 92–94

```
93 Возвращает !(*this == rhs)
```

<a id="sym-779658"></a>

## SdfPayload::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 98 · prototype

```
SDF_API bool SdfPayload::operator <(const SdfPayload & rhs) const
```

Комментарий исходника

```
Returns whether this payload is less than \a rhs.
The meaning of less than is arbitrary but stable.
```

<a id="sym-779659"></a>

## SdfPayload::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 101 · function

```
bool SdfPayload::operator >(const SdfPayload & rhs) const
```

AST · строки 101–103

```
102 Возвращает rhs < *this
```

<a id="sym-779660"></a>

## SdfPayload::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 106 · function

```
bool SdfPayload::operator <=(const SdfPayload & rhs) const
```

AST · строки 106–108

```
107 Возвращает !(rhs < *this)
```

<a id="sym-779661"></a>

## SdfPayload::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 111 · function

```
bool SdfPayload::operator >=(const SdfPayload & rhs) const
```

AST · строки 111–113

```
112 Возвращает !(*this < rhs)
```

<a id="sym-779662"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 116 · function

```
size_t hash_value(const SdfPayload & p)
```

Возвращает результат TfHash::Combine с аргументами  p._assetPath, p._primPath, p._layerOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–122

```
117 Возвращает TfHash::Combine( p._assetPath, p._primPath, p._layerOffset )
```

<a id="sym-779663"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/payload.h, строка 136 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfPayload & payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-779664"></a>

## Sdf_FastThreadLocalBase::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 32 · function

```
T & Sdf_FastThreadLocalBase::Get()
```

Границы Ctags · строки 32–41

```
33 Объявляет — static thread_local T *theTPtr = nullptr;
34 Если (ARCH_LIKELY(theTPtr))
35   Возвращает *theTPtr
37 Объявляет — static thread_local T theT;
38 Объявляет — T *p = &theT;
39 Записывает в theTPtr значение p
40 Возвращает *p
```

<a id="sym-779665"></a>

## Sdf_Pool::Handle::Handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 81 · prototype

```
Sdf_Pool::Handle::Handle()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779666"></a>

## Sdf_Pool::Handle::Handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 82 · function

```
Sdf_Pool::Handle::Handle(std::nullptr_t)
```

AST · строки 82–82

```
82 Инициализирует — : value(0)
82 Пустое тело функции.
```

<a id="sym-779667"></a>

## Sdf_Pool::Handle::Handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 83 · function

```
Sdf_Pool::Handle::Handle(unsigned region,uint32_t index)
```

AST · строки 83–84

```
84 Инициализирует — : value((index << RegionBits) | region)
84 Пустое тело функции.
```

<a id="sym-779668"></a>

## Sdf_Pool::Handle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 85 · prototype

```
Handle & Sdf_Pool::Handle::operator =(Handle const &)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-779669"></a>

## Sdf_Pool::Handle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 86 · function

```
Handle & Sdf_Pool::Handle::operator =(std::nullptr_t)
```

Границы Ctags · строки 86–86

```
86 Возвращает *this = Handle()
```

<a id="sym-779670"></a>

## Sdf_Pool::Handle::GetPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 87 · function

```
char * Sdf_Pool::Handle::GetPtr() const
```

AST с фрагментами · строки 87–92

```
88 Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_MAYBE_UNINITIALIZED return Sdf_Pool::_GetPtr(value & RegionMask, value >> RegionBits);
91 Операция — ARCH_PRAGMA_POP
```

<a id="sym-779671"></a>

## Sdf_Pool::Handle::GetHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 93 · function

```
Handle Sdf_Pool::Handle::GetHandle(char const * ptr)
```

Возвращает результат Sdf_Pool::_GetHandle с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает Sdf_Pool::_GetHandle(ptr)
```

<a id="sym-779672"></a>

## Sdf_Pool::Handle::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 96 · function

```
Sdf_Pool::Handle::operator bool() const
```

Результат определяет оператор != для левого операнда value и правого операнда 0.

Границы Ctags · строки 96–98

```
97 Возвращает value != 0
```

<a id="sym-779673"></a>

## Sdf_Pool::Handle::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 99 · function

```
bool Sdf_Pool::Handle::operator ==(Handle const & r) const
```

Результат определяет оператор == для левого операнда value и правого операнда r.value.

AST · строки 99–101

```
100 Возвращает value == r.value
```

<a id="sym-779674"></a>

## Sdf_Pool::Handle::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 102 · function

```
bool Sdf_Pool::Handle::operator !=(Handle const & r) const
```

Результат определяет оператор != для левого операнда value и правого операнда r.value.

AST · строки 102–104

```
103 Возвращает value != r.value
```

<a id="sym-779675"></a>

## Sdf_Pool::Handle::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 105 · function

```
bool Sdf_Pool::Handle::operator <(Handle const & r) const
```

Результат определяет оператор < для левого операнда value и правого операнда r.value.

AST · строки 105–107

```
106 Возвращает value < r.value
```

<a id="sym-779676"></a>

## Sdf_Pool::Handle::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 108 · function

```
void Sdf_Pool::Handle::swap(Handle & r)
```

Передаёт управление std::swap с аргументами value, r.value. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает std::swap(value, r.value)
```

<a id="sym-779677"></a>

## Sdf_Pool::_FreeList::Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 117 · function

```
void Sdf_Pool::_FreeList::Pop()
```

AST · строки 117–122

```
118 Объявляет — char *p = head.GetPtr();
119 Объявляет — Handle *hp = reinterpret_cast<Handle *>(p);
120 Записывает в head значение *hp
121 Операция — --size
```

<a id="sym-779678"></a>

## Sdf_Pool::_FreeList::Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 123 · function

```
void Sdf_Pool::_FreeList::Push(Handle h)
```

AST · строки 123–129

```
124 Операция — ++size
125 Объявляет — char *p = h.GetPtr();
126 Объявляет — Handle *hp = reinterpret_cast<Handle *>(p);
127 Записывает в *hp значение head
128 Записывает в head значение h
```

<a id="sym-779679"></a>

## Sdf_Pool::_PoolSpan::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 139 · function

```
size_t Sdf_Pool::_PoolSpan::size() const
```

AST · строки 139–139

```
139 Возвращает endIndex - beginIndex
```

<a id="sym-779680"></a>

## Sdf_Pool::_PoolSpan::Alloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 140 · function

```
Handle Sdf_Pool::_PoolSpan::Alloc()
```

Возвращает результат Handle с аргументами region, beginIndex++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает Handle(region, beginIndex++)
```

<a id="sym-779681"></a>

## Sdf_Pool::_PoolSpan::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 143 · function

```
bool Sdf_Pool::_PoolSpan::empty() const
```

Результат определяет оператор == для левого операнда beginIndex и правого операнда endIndex.

AST · строки 143–145

```
144 Возвращает beginIndex == endIndex
```

<a id="sym-779682"></a>

## Sdf_Pool::_RegionState::_RegionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 165 · prototype

```
Sdf_Pool::_RegionState::_RegionState()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779683"></a>

## Sdf_Pool::_RegionState::_RegionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 166 · function

```
Sdf_Pool::_RegionState::_RegionState(unsigned region,uint32_t index)
```

AST · строки 166–167

```
167 Инициализирует — : _state((index << RegionBits) | region)
167 Пустое тело функции.
```

<a id="sym-779684"></a>

## Sdf_Pool::_RegionState::Reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 171 · prototype

```
_RegionState Sdf_Pool::_RegionState::Reserve(unsigned num) const
```

Комментарий исходника

```
Make a new state that reserves up to \p num elements.  There must be
space left remaining.
```

<a id="sym-779685"></a>

## Sdf_Pool::_RegionState::GetInitState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 173 · function

```
_RegionState Sdf_Pool::_RegionState::GetInitState()
```

Возвращает результат _RegionState с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–175

```
174 Возвращает _RegionState(0, 0)
```

<a id="sym-779686"></a>

## Sdf_Pool::_RegionState::GetLockedState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 177 · function

```
_RegionState Sdf_Pool::_RegionState::GetLockedState()
```

Возвращает результат _RegionState с аргументами LockedState, LockedState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает _RegionState(LockedState, LockedState)
```

<a id="sym-779687"></a>

## Sdf_Pool::_RegionState::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 181 · function

```
bool Sdf_Pool::_RegionState::operator ==(_RegionState other) const
```

Результат определяет оператор == для левого операнда _state и правого операнда other._state.

AST · строки 181–183

```
182 Возвращает _state == other._state
```

<a id="sym-779688"></a>

## Sdf_Pool::_RegionState::GetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 185 · function

```
uint32_t Sdf_Pool::_RegionState::GetIndex() const
```

AST · строки 185–187

```
186 Возвращает _state >> RegionBits
```

<a id="sym-779689"></a>

## Sdf_Pool::_RegionState::GetRegion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 189 · function

```
unsigned Sdf_Pool::_RegionState::GetRegion() const
```

AST · строки 189–191

```
190 Возвращает _state & RegionMask
```

<a id="sym-779690"></a>

## Sdf_Pool::_RegionState::IsLocked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 193 · function

```
bool Sdf_Pool::_RegionState::IsLocked() const
```

Результат определяет оператор == для левого операнда _state и правого операнда LockedState.

AST · строки 193–195

```
194 Возвращает _state == LockedState
```

<a id="sym-779691"></a>

## Sdf_Pool::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 202 · prototype

```
Handle Sdf_Pool::Allocate()
```

Реализация для этой записи пока не установлена.

<a id="sym-779692"></a>

## Sdf_Pool::Free

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 203 · prototype

```
void Sdf_Pool::Free(Handle h)
```

Реализация для этой записи пока не установлена.

<a id="sym-779693"></a>

## Sdf_Pool::_GetPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 208 · function

```
char * Sdf_Pool::_GetPtr(unsigned region,uint32_t index)
```

AST с фрагментами · строки 208–216

```
212 Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_UNDEFINED_VAR_TEMPLATE return _regionStarts[region] + (index * ElemSize);
215 Операция — ARCH_PRAGMA_POP
```

<a id="sym-779694"></a>

## Sdf_Pool::_GetHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 220 · function

```
Handle Sdf_Pool::_GetHandle(char const * ptr)
```

AST с фрагментами · строки 220–241

```
221 Если (ptr)
222   Цикл — for (unsigned region = 1; region != NumRegions+1; ++region)
226     Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_UNDEFINED_VAR_TEMPLATE uintptr_t start = (uintptr_t)_regionStarts[region];
229     Объявляет — ARCH_PRAGMA_POP // We rely on modular arithmetic so that if ptr is less than // start, the diff will be larger than ElemsPerRegion*ElemSize. uintptr_t diff = (uintptr_t)ptr - start;
234     Если (diff < (uintptr_t)(ElemsPerRegion*ElemSize))
235       Возвращает Handle( region, static_cast<uint32_t>(diff / ElemSize))
240 Возвращает nullptr
```

<a id="sym-779695"></a>

## Sdf_Pool::_TakeSharedFreeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 244 · function

```
bool Sdf_Pool::_TakeSharedFreeList(_FreeList & out)
```

Возвращает результат _sharedFreeLists->try_pop с аргументами out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает _sharedFreeLists->try_pop(out)
```

<a id="sym-779696"></a>

## Sdf_Pool::_ShareFreeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 249 · function

```
void Sdf_Pool::_ShareFreeList(_FreeList & in)
```

AST · строки 249–252

```
250 Вызывает _sharedFreeLists->push(in)
251 Записывает в in значение {}
```

<a id="sym-779697"></a>

## Sdf_Pool::_ReserveSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pool.h, строка 255 · prototype

```
void Sdf_Pool::_ReserveSpan(_PoolSpan & out)
```

Комментарий исходника

```
Reserve a new span of pool space.
```

<a id="sym-779698"></a>

## SdfPredicateExpression::FnArg::Positional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 76 · function

```
FnArg SdfPredicateExpression::FnArg::Positional(VtValue const & val)
```

AST · строки 76–78

```
77 Возвращает { std::string(), val }
```

<a id="sym-779699"></a>

## SdfPredicateExpression::FnArg::Keyword

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 79 · function

```
FnArg SdfPredicateExpression::FnArg::Keyword(std::string const & name,VtValue const & val)
```

AST · строки 79–81

```
80 Возвращает { name, val }
```

<a id="sym-779700"></a>

## SdfPredicateExpression::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 86 · function

```
void SdfPredicateExpression::TfHashAppend(HashState & h,FnArg const & arg)
```

Передаёт управление h.Append с аргументами arg.argName, arg.value. Сам вызов записан как отдельная инструкция.

AST · строки 86–88

```
87 Вызывает h.Append(arg.argName, arg.value)
```

<a id="sym-779701"></a>

## SdfPredicateExpression::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 90 · function

```
bool SdfPredicateExpression::operator ==(FnArg const & l,FnArg const & r)
```

AST · строки 90–92

```
91 Возвращает std::tie(l.argName, l.value) == std::tie(r.argName, r.value)
```

<a id="sym-779702"></a>

## SdfPredicateExpression::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 93 · function

```
bool SdfPredicateExpression::operator !=(FnArg const & l,FnArg const & r)
```

AST · строки 93–95

```
94 Возвращает !(l == r)
```

<a id="sym-779703"></a>

## SdfPredicateExpression::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 97 · function

```
void SdfPredicateExpression::swap(FnArg & l,FnArg & r)
```

AST · строки 97–100

```
98 Вызывает swap(l.argName, r.argName)
99 Вызывает swap(l.value, r.value)
```

<a id="sym-779704"></a>

## SdfPredicateExpression::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 119 · function

```
void SdfPredicateExpression::TfHashAppend(HashState & h,FnCall const & c)
```

Передаёт управление h.Append с аргументами c.kind, c.funcName, c.args. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает h.Append(c.kind, c.funcName, c.args)
```

<a id="sym-779705"></a>

## SdfPredicateExpression::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 123 · function

```
bool SdfPredicateExpression::operator ==(FnCall const & l,FnCall const & r)
```

AST · строки 123–126

```
124 Возвращает std::tie(l.kind, l.funcName, l.args) == std::tie(r.kind, r.funcName, r.args)
```

<a id="sym-779706"></a>

## SdfPredicateExpression::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 127 · function

```
bool SdfPredicateExpression::operator !=(FnCall const & l,FnCall const & r)
```

AST · строки 127–129

```
128 Возвращает !(l == r)
```

<a id="sym-779707"></a>

## SdfPredicateExpression::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 130 · function

```
void SdfPredicateExpression::swap(FnCall & l,FnCall & r)
```

AST · строки 130–134

```
131 Объявляет — auto lt = std::tie(l.kind, l.funcName, l.args);
132 Объявляет — auto rt = std::tie(r.kind, r.funcName, r.args);
133 Вызывает swap(lt, rt)
```

<a id="sym-779708"></a>

## SdfPredicateExpression::SdfPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 138 · prototype

```
SdfPredicateExpression::SdfPredicateExpression()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779709"></a>

## SdfPredicateExpression::SdfPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 141 · prototype

```
SdfPredicateExpression::SdfPredicateExpression(SdfPredicateExpression const &)
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779710"></a>

## SdfPredicateExpression::SdfPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 144 · prototype

```
SdfPredicateExpression::SdfPredicateExpression(SdfPredicateExpression &&)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779711"></a>

## SdfPredicateExpression::SdfPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 150 · prototype

```
SDF_API SdfPredicateExpression::SdfPredicateExpression(std::string const & expr,std::string const & context={})
```

Реализация для этой записи пока не установлена.

<a id="sym-779712"></a>

## SdfPredicateExpression::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 155 · prototype

```
SdfPredicateExpression & SdfPredicateExpression::operator =(SdfPredicateExpression const &)
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-779713"></a>

## SdfPredicateExpression::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 159 · prototype

```
SdfPredicateExpression & SdfPredicateExpression::operator =(SdfPredicateExpression &&)
```

Явное объявление · строки 159–159

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-779714"></a>

## SdfPredicateExpression::MakeNot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 167 · prototype

```
SDF_API SdfPredicateExpression SdfPredicateExpression::MakeNot(SdfPredicateExpression && right)
```

Реализация для этой записи пока не установлена.

<a id="sym-779715"></a>

## SdfPredicateExpression::MakeOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 173 · prototype

```
SDF_API SdfPredicateExpression SdfPredicateExpression::MakeOp(Op op,SdfPredicateExpression && left,SdfPredicateExpression && right)
```

Реализация для этой записи пока не установлена.

<a id="sym-779716"></a>

## SdfPredicateExpression::MakeCall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 180 · prototype

```
SDF_API SdfPredicateExpression SdfPredicateExpression::MakeCall(FnCall && call)
```

Реализация для этой записи пока не установлена.

<a id="sym-779717"></a>

## SdfPredicateExpression::Walk

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 212 · prototype

```
SDF_API void SdfPredicateExpression::Walk(TfFunctionRef<void (Op,int)> logic,TfFunctionRef<void (FnCall const &)> call) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779718"></a>

## SdfPredicateExpression::WalkWithOpStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 221 · prototype

```
SDF_API void SdfPredicateExpression::WalkWithOpStack(TfFunctionRef<void (std::vector<std::pair<Op,int>> const &)> logic,TfFunctionRef<void (FnCall const &)> call) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779719"></a>

## SdfPredicateExpression::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 228 · prototype

```
SDF_API std::string SdfPredicateExpression::GetText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779720"></a>

## SdfPredicateExpression::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 232 · function

```
bool SdfPredicateExpression::IsEmpty() const
```

Возвращает результат _ops.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–234

```
233 Возвращает _ops.empty()
```

<a id="sym-779721"></a>

## SdfPredicateExpression::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 237 · function

```
SdfPredicateExpression::operator bool() const
```

Границы Ctags · строки 237–239

```
238 Возвращает !IsEmpty()
```

<a id="sym-779722"></a>

## SdfPredicateExpression::GetParseError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 243 · function

```
std::string const & SdfPredicateExpression::GetParseError() const
```

Границы Ctags · строки 243–245

```
244 Возвращает _parseError
```

<a id="sym-779723"></a>

## SdfPredicateExpression::GetParseError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 249 · function

```
std::string SdfPredicateExpression::GetParseError()
```

Возвращает результат std::move с аргументами _parseError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает std::move(_parseError)
```

<a id="sym-779724"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 255 · function

```
void TfHashAppend(HashState & h,SdfPredicateExpression const & expr)
```

Передаёт управление h.Append с аргументами expr._ops, expr._calls, expr._parseError. Сам вызов записан как отдельная инструкция.

AST · строки 255–257

```
256 Вызывает h.Append(expr._ops, expr._calls, expr._parseError)
```

<a id="sym-779725"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 260 · function

```
bool operator ==(SdfPredicateExpression const & l,SdfPredicateExpression const & r)
```

AST · строки 260–264

```
262 Возвращает std::tie(l._ops, l._calls, l._parseError) == std::tie(r._ops, r._calls, r._parseError)
```

<a id="sym-779726"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpression.h, строка 267 · function

```
bool operator !=(SdfPredicateExpression const & l,SdfPredicateExpression const & r)
```

AST · строки 267–270

```
269 Возвращает !(l == r)
```

<a id="sym-779727"></a>

## Sdf_EvalQuotedString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE std::string Sdf_EvalQuotedString(const char * x,size_t n,size_t trimBothSides,unsigned int * numLines=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-779728"></a>

## SdfPredicateExprBuilder::SdfPredicateExprBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 30 · function

```
SdfPredicateExprBuilder::SdfPredicateExprBuilder()
```

Передаёт управление OpenGroup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает OpenGroup()
```

<a id="sym-779729"></a>

## SdfPredicateExprBuilder::PushOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 32 · function

```
void SdfPredicateExprBuilder::PushOp(SdfPredicateExpression::Op op)
```

AST · строки 32–32

```
32 Вызывает _stacks.back().PushOp(op)
```

<a id="sym-779730"></a>

## SdfPredicateExprBuilder::PushCall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 34 · function

```
void SdfPredicateExprBuilder::PushCall(SdfPredicateExpression::FnCall::Kind kind)
```

AST · строки 34–39

```
35 Вызывает _stacks.back().PushCall( kind, std::move(_funcName), std::move(_funcArgs))
37 Вызывает _funcName.clear()
38 Вызывает _funcArgs.clear()
```

<a id="sym-779731"></a>

## SdfPredicateExprBuilder::SetFuncName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 41 · function

```
void SdfPredicateExprBuilder::SetFuncName(std::string const & name)
```

Выполняет присваивание _funcName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–43

```
42 Записывает в _funcName значение name
```

<a id="sym-779732"></a>

## SdfPredicateExprBuilder::AddFuncArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 45 · function

```
void SdfPredicateExprBuilder::AddFuncArg(VtValue const & val)
```

AST · строки 45–48

```
46 Вызывает _funcArgs.push_back({ std::move(_funcKwArgName), val })
47 Вызывает _funcKwArgName.clear()
```

<a id="sym-779733"></a>

## SdfPredicateExprBuilder::SetFuncArgKWName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 50 · function

```
void SdfPredicateExprBuilder::SetFuncArgKWName(std::string const & kw)
```

Выполняет присваивание _funcKwArgName из kw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–52

```
51 Записывает в _funcKwArgName значение kw
```

<a id="sym-779734"></a>

## SdfPredicateExprBuilder::OpenGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 54 · function

```
void SdfPredicateExprBuilder::OpenGroup()
```

Передаёт управление _stacks.emplace_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает _stacks.emplace_back()
```

<a id="sym-779735"></a>

## SdfPredicateExprBuilder::CloseGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 56 · function

```
void SdfPredicateExprBuilder::CloseGroup()
```

AST · строки 56–60

```
57 Объявляет — SdfPredicateExpression innerExpr = _stacks.back().Finish();
58 Вызывает _stacks.pop_back()
59 Вызывает _stacks.back().PushExpr(std::move(innerExpr))
```

<a id="sym-779736"></a>

## SdfPredicateExprBuilder::Finish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 62 · function

```
SdfPredicateExpression SdfPredicateExprBuilder::Finish()
```

AST · строки 62–68

```
63 Объявляет — SdfPredicateExpression result = _stacks.back().Finish();
64 Вызывает _stacks.clear()
65 Вызывает _funcArgs.clear()
66 Вызывает _funcName.clear()
67 Возвращает result
```

<a id="sym-779737"></a>

## SdfPredicateExprBuilder::_Stack::PushOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 73 · function

```
void SdfPredicateExprBuilder::_Stack::PushOp(SdfPredicateExpression::Op op)
```

AST · строки 73–83

```
74 Операция — using Op = SdfPredicateExpression::Op;
75 Объявляет — auto higherPrec = [](Op left, Op right) { return (left < right) || (left == right && left != Op::Not); };
79 Цикл с условием — while (!opStack.empty() && higherPrec(opStack.back(), op))
80   Вызывает _Reduce()
82 Вызывает opStack.push_back(op)
```

<a id="sym-779738"></a>

## SdfPredicateExprBuilder::_Stack::PushOp::__anon8da0eb490102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 75 · function

```
SdfPredicateExprBuilder::_Stack::PushOp::__anon8da0eb490102(Op left, Op right)
```

Лямбда AST · строки 75–77

```
75 Захват лямбды — []
76 Возвращает (left < right) || (left == right && left != Op::Not)
```

<a id="sym-779739"></a>

## SdfPredicateExprBuilder::_Stack::PushCall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 85 · function

```
void SdfPredicateExprBuilder::_Stack::PushCall(SdfPredicateExpression::FnCall::Kind kind,std::string && name,std::vector<SdfPredicateExpression::FnArg> && args)
```

AST · строки 85–91

```
88 Вызывает exprStack.push_back( SdfPredicateExpression::MakeCall({ kind, std::move(name), std::move(args) }))
```

<a id="sym-779740"></a>

## SdfPredicateExprBuilder::_Stack::PushExpr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 93 · function

```
void SdfPredicateExprBuilder::_Stack::PushExpr(SdfPredicateExpression && expr)
```

AST · строки 93–95

```
94 Вызывает exprStack.push_back(std::move(expr))
```

<a id="sym-779741"></a>

## SdfPredicateExprBuilder::_Stack::Finish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 97 · function

```
SdfPredicateExpression SdfPredicateExprBuilder::_Stack::Finish()
```

AST · строки 97–104

```
98 Цикл с условием — while (!opStack.empty())
99   Вызывает _Reduce()
101 Объявляет — SdfPredicateExpression ret = std::move(exprStack.back());
102 Вызывает exprStack.clear()
103 Возвращает ret
```

<a id="sym-779742"></a>

## SdfPredicateExprBuilder::_Stack::_Reduce

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 107 · function

```
void SdfPredicateExprBuilder::_Stack::_Reduce()
```

AST · строки 107–127

```
108 Объявляет — SdfPredicateExpression::Op op = opStack.back();
109 Вызывает opStack.pop_back()
110 Объявляет — SdfPredicateExpression right = std::move(exprStack.back());
111 Вызывает exprStack.pop_back()
113 Если (op == SdfPredicateExpression::Not)
115   Вызывает exprStack.push_back( SdfPredicateExpression::MakeNot(std::move(right)))
118 Иначе
120   Объявляет — SdfPredicateExpression left = std::move(exprStack.back());
121   Вызывает exprStack.pop_back()
122   Вызывает exprStack.push_back( SdfPredicateExpression::MakeOp( op, std::move(left), std::move(right)) )
```

<a id="sym-779743"></a>

## SdfPredicateExpressionParser::PredOpAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 260 · function

```
void SdfPredicateExpressionParser::PredOpAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

Передаёт управление builder.PushOp с аргументами op. Сам вызов записан как отдельная инструкция.

AST · строки 260–262

```
261 Вызывает builder.PushOp(op)
```

<a id="sym-779744"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 278 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

Передаёт управление builder.OpenGroup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–280

```
279 Вызывает builder.OpenGroup()
```

<a id="sym-779745"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 287 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

Передаёт управление builder.CloseGroup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 287–289

```
288 Вызывает builder.CloseGroup()
```

<a id="sym-779746"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 296 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

AST · строки 296–298

```
297 Вызывает builder.SetFuncName(in.string())
```

<a id="sym-779747"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 305 · function

```
bool SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

AST · строки 305–313

```
306 Объявляет — bool outOfRange = false;
307 Объявляет — int64_t ival = TfStringToInt64(in.string(), &outOfRange);
308 Если (outOfRange)
309   Возвращает false
311 Вызывает builder.AddFuncArg(VtValue(ival))
312 Возвращает true
```

<a id="sym-779748"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 320 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

AST · строки 320–322

```
321 Вызывает builder.AddFuncArg(VtValue(in.string()[0] == 't'))
```

<a id="sym-779749"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 329 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

AST · строки 329–342

```
330 Объявляет — std::string const &instr = in.string();
331 Объявляет — double fval;
332 Если (instr == "inf")
333   Записывает в fval значение std::numeric_limits<double>::infinity()
335 Иначе
335   Если (instr == "-inf")
336     Записывает в fval значение -std::numeric_limits<double>::infinity()
338   Иначе
339     Записывает в fval значение TfStringToDouble(instr)
341 Вызывает builder.AddFuncArg(VtValue(fval))
```

<a id="sym-779750"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 349 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

AST · строки 349–360

```
350 Объявляет — std::string const &instr = in.string();
351 Объявляет — size_t trimAmount = 0;
352 Если (instr.size() >= 2 && ((instr.front() == '"' && instr.back() == '"') || (instr.front() == '\'' && instr.back() == '\'')))
355   Записывает в trimAmount значение 1
357 Вызывает builder.AddFuncArg( VtValue(Sdf_EvalQuotedString( instr.c_str(), instr.size(), trimAmount)))
```

<a id="sym-779751"></a>

## SdfPredicateExpressionParser::PredAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 367 · function

```
void SdfPredicateExpressionParser::PredAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

AST · строки 367–369

```
368 Вызывает builder.SetFuncArgKWName(in.string())
```

<a id="sym-779752"></a>

## SdfPredicateExpressionParser::PredCallAction::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateExpressionParser.h, строка 376 · function

```
void SdfPredicateExpressionParser::PredCallAction::apply(Input const & in,SdfPredicateExprBuilder & builder)
```

Передаёт управление builder.PushCall с аргументами callKind. Сам вызов записан как отдельная инструкция.

AST · строки 376–378

```
377 Вызывает builder.PushCall(callKind)
```

<a id="sym-779753"></a>

## SdfPredicateParamNamesAndDefaults::Param::Param

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 41 · function

```
SdfPredicateParamNamesAndDefaults::Param::Param(char const * name)
```

AST · строки 41–41

```
41 Инициализирует — : name(name)
41 Пустое тело функции.
```

<a id="sym-779754"></a>

## SdfPredicateParamNamesAndDefaults::Param::Param

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 45 · function

```
SdfPredicateParamNamesAndDefaults::Param::Param(char const * name,Val && defVal)
```

AST · строки 45–46

```
46 Инициализирует — : name(name), val(std::forward<Val>(defVal))
46 Пустое тело функции.
```

<a id="sym-779755"></a>

## SdfPredicateParamNamesAndDefaults::SdfPredicateParamNamesAndDefaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 53 · function

```
SdfPredicateParamNamesAndDefaults::SdfPredicateParamNamesAndDefaults()
```

AST · строки 53–53

```
53 Инициализирует — : _numDefaults(0)
53 Пустое тело функции.
```

<a id="sym-779756"></a>

## SdfPredicateParamNamesAndDefaults::SdfPredicateParamNamesAndDefaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 56 · function

```
SdfPredicateParamNamesAndDefaults::SdfPredicateParamNamesAndDefaults(std::initializer_list<Param> const & params)
```

AST · строки 56–59

```
58 Инициализирует — : _params(params.begin(), params.end()) , _numDefaults(_CountDefaults())
59 Пустое тело функции.
```

<a id="sym-779757"></a>

## SdfPredicateParamNamesAndDefaults::CheckValidity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 66 · prototype

```
SDF_API bool SdfPredicateParamNamesAndDefaults::CheckValidity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779758"></a>

## SdfPredicateParamNamesAndDefaults::GetParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 69 · function

```
std::vector<Param> const & SdfPredicateParamNamesAndDefaults::GetParams() const
```

Границы Ctags · строки 69–71

```
70 Возвращает _params
```

<a id="sym-779759"></a>

## SdfPredicateParamNamesAndDefaults::GetParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 74 · function

```
std::vector<Param> SdfPredicateParamNamesAndDefaults::GetParams() const
```

Возвращает результат std::move с аргументами _params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает std::move(_params)
```

<a id="sym-779760"></a>

## SdfPredicateParamNamesAndDefaults::GetNumDefaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 79 · function

```
size_t SdfPredicateParamNamesAndDefaults::GetNumDefaults() const
```

AST · строки 79–81

```
80 Возвращает _numDefaults
```

<a id="sym-779761"></a>

## SdfPredicateParamNamesAndDefaults::_CountDefaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 85 · prototype

```
SDF_API size_t SdfPredicateParamNamesAndDefaults::_CountDefaults() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779762"></a>

## SdfPredicateFunctionResult::SdfPredicateFunctionResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 104 · function

```
SdfPredicateFunctionResult::SdfPredicateFunctionResult()
```

AST · строки 104–105

```
105 Инициализирует — : _value(false), _constancy(MayVaryOverDescendants)
105 Пустое тело функции.
```

<a id="sym-779763"></a>

## SdfPredicateFunctionResult::SdfPredicateFunctionResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 108 · function

```
SdfPredicateFunctionResult::SdfPredicateFunctionResult(bool value)
```

AST · строки 108–109

```
109 Инициализирует — : SdfPredicateFunctionResult(value, MayVaryOverDescendants)
109 Пустое тело функции.
```

<a id="sym-779764"></a>

## SdfPredicateFunctionResult::SdfPredicateFunctionResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 112 · function

```
SdfPredicateFunctionResult::SdfPredicateFunctionResult(bool value,Constancy constancy)
```

AST · строки 112–113

```
113 Инициализирует — : _value(value), _constancy(constancy)
113 Пустое тело функции.
```

<a id="sym-779765"></a>

## SdfPredicateFunctionResult::MakeConstant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 116 · function

```
SdfPredicateFunctionResult SdfPredicateFunctionResult::MakeConstant(bool value)
```

AST · строки 116–118

```
117 Возвращает { value, ConstantOverDescendants }
```

<a id="sym-779766"></a>

## SdfPredicateFunctionResult::MakeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 121 · function

```
SdfPredicateFunctionResult SdfPredicateFunctionResult::MakeVarying(bool value)
```

AST · строки 121–123

```
122 Возвращает { value, MayVaryOverDescendants }
```

<a id="sym-779767"></a>

## SdfPredicateFunctionResult::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 126 · function

```
bool SdfPredicateFunctionResult::GetValue() const
```

AST · строки 126–128

```
127 Возвращает _value
```

<a id="sym-779768"></a>

## SdfPredicateFunctionResult::GetConstancy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 131 · function

```
Constancy SdfPredicateFunctionResult::GetConstancy() const
```

AST · строки 131–133

```
132 Возвращает _constancy
```

<a id="sym-779769"></a>

## SdfPredicateFunctionResult::IsConstant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 136 · function

```
bool SdfPredicateFunctionResult::IsConstant() const
```

AST · строки 136–138

```
137 Возвращает GetConstancy() == ConstantOverDescendants
```

<a id="sym-779770"></a>

## SdfPredicateFunctionResult::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 145 · function

```
SdfPredicateFunctionResult::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 145–147

```
146 Возвращает _value ? &SdfPredicateFunctionResult::_value : nullptr
```

<a id="sym-779771"></a>

## SdfPredicateFunctionResult::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 150 · function

```
SdfPredicateFunctionResult SdfPredicateFunctionResult::operator !() const
```

AST · строки 150–152

```
151 Возвращает { !_value, _constancy }
```

<a id="sym-779772"></a>

## SdfPredicateFunctionResult::SetAndPropagateConstancy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 158 · function

```
void SdfPredicateFunctionResult::SetAndPropagateConstancy(SdfPredicateFunctionResult other)
```

AST · строки 158–164

```
159 Записывает в _value значение other._value
160 Если (_constancy == ConstantOverDescendants && other._constancy == MayVaryOverDescendants)
162   Записывает в _constancy значение MayVaryOverDescendants
```

<a id="sym-779773"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 167 · function

```
bool operator ==(SdfPredicateFunctionResult lhs,SdfPredicateFunctionResult rhs)
```

AST · строки 167–171

```
169 Возвращает lhs._value == rhs._value && lhs._constancy == rhs._constancy
```

<a id="sym-779774"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 172 · function

```
bool operator !=(SdfPredicateFunctionResult lhs,SdfPredicateFunctionResult rhs)
```

AST · строки 172–175

```
174 Возвращает !(lhs == rhs)
```

<a id="sym-779775"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 177 · function

```
bool operator ==(SdfPredicateFunctionResult pfr,bool rhs)
```

Результат определяет оператор == для левого операнда pfr._value и правого операнда rhs.

AST · строки 177–179

```
178 Возвращает pfr._value == rhs
```

<a id="sym-779776"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 180 · function

```
bool operator ==(bool lhs,SdfPredicateFunctionResult pfr)
```

Результат определяет оператор == для левого операнда lhs и правого операнда pfr._value.

AST · строки 180–182

```
181 Возвращает lhs == pfr._value
```

<a id="sym-779777"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 183 · function

```
bool operator !=(SdfPredicateFunctionResult pfr,bool rhs)
```

Результат определяет оператор != для левого операнда pfr._value и правого операнда rhs.

AST · строки 183–185

```
184 Возвращает pfr._value != rhs
```

<a id="sym-779778"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 186 · function

```
bool operator !=(bool lhs,SdfPredicateFunctionResult pfr)
```

Результат определяет оператор != для левого операнда lhs и правого операнда pfr._value.

AST · строки 186–188

```
187 Возвращает lhs != pfr._value
```

<a id="sym-779779"></a>

## SdfLinkPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 205 · prototype

```
SdfPredicateProgram<DomainType> SdfLinkPredicateExpression(SdfPredicateExpression const & expr,SdfPredicateLibrary<DomainType> const & lib)
```

Реализация для этой записи пока не установлена.

<a id="sym-779780"></a>

## SdfPredicateLibrary::SdfPredicateLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 229 · prototype

```
SdfPredicateLibrary::SdfPredicateLibrary()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779781"></a>

## SdfPredicateLibrary::SdfPredicateLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 232 · prototype

```
SdfPredicateLibrary::SdfPredicateLibrary(SdfPredicateLibrary && other)
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779782"></a>

## SdfPredicateLibrary::SdfPredicateLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 235 · function

```
SdfPredicateLibrary::SdfPredicateLibrary(SdfPredicateLibrary const & other)
```

AST · строки 235–243

```
236 Цикл — for (auto iter = other._binders.begin(), end = other._binders.end(); iter != end; ++iter)
238   Объявляет — auto &theseBinders = _binders[iter->first];
239   Перебор — for (auto const &otherBinder: iter->second)
240     Вызывает theseBinders.push_back(otherBinder->Clone())
```

<a id="sym-779783"></a>

## SdfPredicateLibrary::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 246 · prototype

```
SdfPredicateLibrary & SdfPredicateLibrary::operator =(SdfPredicateLibrary && other)
```

Явное объявление · строки 246–246

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-779784"></a>

## SdfPredicateLibrary::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 249 · function

```
SdfPredicateLibrary & SdfPredicateLibrary::operator =(SdfPredicateLibrary const & other)
```

Границы Ctags · строки 249–255

```
250 Если (this != &other)
251   Объявляет — SdfPredicateLibrary copy(other);
252   Записывает в *this значение std::move(copy)
254 Возвращает *this
```

<a id="sym-779785"></a>

## SdfPredicateLibrary::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 261 · function

```
SdfPredicateLibrary & SdfPredicateLibrary::Define(char const * name,Fn && fn)
```

Границы Ctags · строки 261–263

```
262 Возвращает Define(name, std::forward<Fn>(fn), {})
```

<a id="sym-779786"></a>

## SdfPredicateLibrary::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 271 · function

```
SdfPredicateLibrary & SdfPredicateLibrary::Define(std::string const & name,Fn && fn,NamesAndDefaults const & namesAndDefaults)
```

AST · строки 271–283

```
278 Если (auto obinder = _OverloadBinder<std::decay_t<Fn>> ::TryCreate(std::forward<Fn>(fn), namesAndDefaults))
280   Вызывает _binders[name].push_back(std::move(obinder))
282 Возвращает *this
```

<a id="sym-779787"></a>

## SdfPredicateLibrary::DefineBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 293 · function

```
SdfPredicateLibrary & SdfPredicateLibrary::DefineBinder(std::string const & name,Fn && fn)
```

AST · строки 293–298

```
294 Объявляет — auto binder = _CustomBinder< std::decay_t<Fn>>::Create(std::forward<Fn>(fn));
296 Вызывает _binders[name].push_back(std::move(binder))
297 Возвращает *this
```

<a id="sym-779788"></a>

## SdfPredicateLibrary::_BindCall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 303 · function

```
PredicateFunction SdfPredicateLibrary::_BindCall(std::string const & name,std::vector<SdfPredicateExpression::FnArg> const & args) const
```

AST · строки 303–321

```
305 Объявляет — PredicateFunction ret;
306 Объявляет — auto iter = _binders.find(name);
307 Если (iter == _binders.end())
308   Вызывает TF_RUNTIME_ERROR("No registered function '%s'", name.c_str())
309   Возвращает ret
313 Цикл — for (auto i = iter->second.rbegin(), end = iter->second.rend(); i != end; ++i)
315   Записывает в ret значение (*i)->Bind(args)
316   Если (ret)
317     Выходит из ближайшего цикла или switch — break;
320 Возвращает ret
```

<a id="sym-779789"></a>

## SdfPredicateLibrary::_CheckOneNameAndDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 324 · function

```
void SdfPredicateLibrary::_CheckOneNameAndDefault(bool & valid,size_t index,size_t numParams,NamesAndDefaults const & namesAndDefaults)
```

AST · строки 324–352

```
330 Объявляет — std::vector<NamesAndDefaults::Param> const & params = namesAndDefaults.GetParams();
333 Объявляет — size_t nFromEnd = numParams - index - 1;
334 Если (nFromEnd >= params.size())
336   Завершает вызов без значения
339 Объявляет — size_t namesIndex = params.size() - nFromEnd - 1;
341 Объявляет — auto const &param = params[namesIndex];
342 Если (!param.val.IsEmpty() && !param.val.CanCast<ParamType>())
343   Вызывает TF_CODING_ERROR("Predicate default parameter '%s' value of " "type '%s' cannot convert to c++ argument of " "type '%s' at index %zu", param.name.c_str(), param.val.GetTypeName().c_str(), ArchGetDemangled<ParamType>().c_str(), index)
350   Записывает в valid значение false
```

<a id="sym-779790"></a>

## SdfPredicateLibrary::_CheckNamesAndDefaultsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 356 · function

```
bool SdfPredicateLibrary::_CheckNamesAndDefaultsImpl(NamesAndDefaults const & namesAndDefaults,std::index_sequence<I...>)
```

AST · строки 356–372

```
361 Объявляет — bool valid = true;
362 Объявляет — constexpr size_t N = std::tuple_size<ParamsTuple>::value;
365 Объявляет — int unused[] = { 0, (_CheckOneNameAndDefault<std::tuple_element_t<N-I-1, ParamsTuple>>( valid, N-I-1, N, namesAndDefaults), 0)... };
370 Вызывает TF_UNUSED(unused)
371 Возвращает valid
```

<a id="sym-779791"></a>

## SdfPredicateLibrary::_CheckNamesAndDefaultsWithSignature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 376 · function

```
bool SdfPredicateLibrary::_CheckNamesAndDefaultsWithSignature(NamesAndDefaults const & namesAndDefaults)
```

AST · строки 376–424

```
379 Если (!namesAndDefaults.CheckValidity())
380   Возвращает false
383 Операция — using Traits = TfFunctionTraits<Fn>;
386 Операция — static_assert( std::is_same<typename Traits::ReturnType, SdfPredicateFunctionResult>::value || std::is_convertible< typename Traits::ReturnType, bool>::value, "");
394 Операция — using DomainArgType = typename Traits::template NthArg<0>;
395 Операция — static_assert( std::is_convertible<DomainType, DomainArgType>::value, "");
401 Объявляет — std::vector<NamesAndDefaults::Param> const & params = namesAndDefaults.GetParams();
403 Если (params.size() > Traits::Arity-1)
404   Вызывает TF_CODING_ERROR("Predicate named arguments (%zu) exceed number of " "C++ function arguments (%zu)", params.size(), Traits::Arity-1)
407   Возвращает false
413 Если (!params.empty())
415   Операция — using FullParams = typename Traits::ArgTypes;
416   Операция — using Params = TfMetaApply<TfMetaDecay, TfMetaApply<TfMetaTail, FullParams>>;
418   Операция — using ParamsTuple = TfMetaApply<std::tuple, Params>;
420   Возвращает _CheckNamesAndDefaultsImpl<ParamsTuple>( namesAndDefaults, std::make_index_sequence<Traits::Arity-1> {})
423 Возвращает true
```

<a id="sym-779792"></a>

## SdfPredicateLibrary::_TryBindOne

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 427 · function

```
void SdfPredicateLibrary::_TryBindOne(size_t index,size_t numParams,ParamType & param,bool & boundAllParams,std::vector<SdfPredicateExpression::FnArg> const & args,std::vector<bool> & boundArgs,NamesAndDefaults const & namesAndDefaults)
```

AST · строки 427–515

```
444 Если (!boundAllParams)
445   Завершает вызов без значения
450 Объявляет — std::vector<NamesAndDefaults::Param> const & params = namesAndDefaults.GetParams();
452 Объявляет — size_t numUnnamed = params.size() - numParams;
453 Объявляет — NamesAndDefaults::Param const *paramNameAndDefault = nullptr;
454 Если (index >= numUnnamed)
455   Записывает в paramNameAndDefault значение &params[index - numUnnamed]
461 Объявляет — auto const *posArg = (index < args.size() && args[index].argName.empty()) ? &args[index] : nullptr;
465 Объявляет — auto tryBind = [&](VtValue const &val, size_t argIndex) { VtValue cast = VtValue::Cast<ParamType>(val); if (!cast.IsEmpty()) { param = cast.UncheckedRemove<ParamType>(); boundArgs[argIndex] = true; return true; } boundAllParams = false; return false; };
476 Если (!paramNameAndDefault)
478   Если (!posArg || !posArg->argName.empty())
479     Записывает в boundAllParams значение false
480     Завершает вызов без значения
483   Вызывает tryBind(posArg->value, index)
484   Завершает вызов без значения
486 Иначе
486   Если (posArg)
488     Вызывает tryBind(posArg->value, index)
489     Завершает вызов без значения
494 Цикл — for (size_t i = 0, end = args.size(); i != end; ++i)
495   Если (boundArgs[i])
497     Переходит к следующей итерации — continue;
499   Если (args[i].argName == paramNameAndDefault->name)
501     Вызывает tryBind(args[i].value, i)
502     Завершает вызов без значения
507 Объявляет — VtValue cast = VtValue::Cast<ParamType>(paramNameAndDefault->val);
508 Если (!cast.IsEmpty())
509   Записывает в param значение cast.UncheckedRemove<ParamType>()
511 Иначе
513   Записывает в boundAllParams значение false
```

<a id="sym-779793"></a>

## SdfPredicateLibrary::_TryBindOne::__anonfdfdba010102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 465 · function

```
SdfPredicateLibrary::_TryBindOne::__anonfdfdba010102(VtValue const &val, size_t argIndex)
```

Лямбда AST · строки 465–474

```
465 Захват лямбды — [&]
466 Объявляет — VtValue cast = VtValue::Cast<ParamType>(val);
467 Если (!cast.IsEmpty())
468   Записывает в param значение cast.UncheckedRemove<ParamType>()
469   Записывает в boundArgs[argIndex] значение true
470   Возвращает true
472 Записывает в boundAllParams значение false
473 Возвращает false
```

<a id="sym-779794"></a>

## SdfPredicateLibrary::_TryBindArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 519 · function

```
bool SdfPredicateLibrary::_TryBindArgs(ParamsTuple & params,std::vector<SdfPredicateExpression::FnArg> const & args,NamesAndDefaults const & namesAndDefaults,std::index_sequence<I...>,std::vector<bool> & boundArgs)
```

AST · строки 519–539

```
527 Объявляет — bool bound = true;
528 Вызывает boundArgs.assign(args.size(), false)
531 Объявляет — int unused[] = { 0, (_TryBindOne(I, std::tuple_size<ParamsTuple>::value, std::get<I>(params), bound, args, boundArgs, namesAndDefaults), 0)... };
537 Вызывает TF_UNUSED(unused)
538 Возвращает bound
```

<a id="sym-779795"></a>

## SdfPredicateLibrary::_FillArbitraryArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 543 · function

```
void SdfPredicateLibrary::_FillArbitraryArgs(std::true_type,std::vector<SdfPredicateExpression::FnArg> const & args,std::vector<bool> const & boundArgs,Tuple & typedArgs)
```

AST · строки 543–558

```
547 Объявляет — std::vector<SdfPredicateExpression::FnArg> &rest = std::get<std::tuple_size<Tuple>::value-1>(typedArgs);
552 Вызывает rest.clear()
553 Цикл — for (size_t i = 0; i != args.size(); ++i)
554   Если (!boundArgs[i])
555     Вызывает rest.push_back(args[i])
```

<a id="sym-779796"></a>

## SdfPredicateLibrary::_FillArbitraryArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 562 · function

```
void SdfPredicateLibrary::_FillArbitraryArgs(std::false_type,std::vector<SdfPredicateExpression::FnArg> const &,std::vector<bool> const &,T const &)
```

AST · строки 562–567

```
565 Пустое тело функции.
```

<a id="sym-779797"></a>

## SdfPredicateLibrary::_TakesArbitraryArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 571 · function

```
bool SdfPredicateLibrary::_TakesArbitraryArgs(std::true_type)
```

AST · строки 571–577

```
572 Возвращает std::is_same< std::tuple_element_t<std::tuple_size<ParamsTuple>::value-1, ParamsTuple>, std::vector<SdfPredicateExpression::FnArg> >::value
```

<a id="sym-779798"></a>

## SdfPredicateLibrary::_TakesArbitraryArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 581 · function

```
bool SdfPredicateLibrary::_TakesArbitraryArgs(std::false_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 581–583

```
582 Возвращает false
```

<a id="sym-779799"></a>

## SdfPredicateLibrary::_TryToBindCall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 587 · function

```
PredicateFunction SdfPredicateLibrary::_TryToBindCall(Fn const & fn,std::vector<SdfPredicateExpression::FnArg> const & args,NamesAndDefaults const & namesAndDefaults)
```

AST с фрагментами · строки 587–645

```
595 Операция — using Traits = TfFunctionTraits<Fn>;
596 Операция — using FullParams = typename Traits::ArgTypes;
597 Операция — using Params = TfMetaApply<TfMetaDecay, TfMetaApply<TfMetaTail, FullParams>>;
599 Операция — using ParamsTuple = TfMetaApply<std::tuple, Params>;
605 Объявляет — static const bool TakesArbitraryArgs = _TakesArbitraryArgs<ParamsTuple>( std::integral_constant<bool, Traits::Arity >= 2> {});
609 Объявляет — size_t minArgs = Traits::Arity-1 - namesAndDefaults.GetNumDefaults();
610 Объявляет — size_t maxArgs = TakesArbitraryArgs ? size_t(-1) : Traits::Arity-1;
614 Объявляет — static const size_t NumBindableArgs = Traits::Arity - (TakesArbitraryArgs ? 2 : 1);
617 Если (args.size() < minArgs)
618   Вызывает TF_RUNTIME_ERROR("Function requires at least %zu argument%s, " "%zu given", minArgs, minArgs == 1 ? "" : "s", args.size())
621   Возвращает {}
623 Если (args.size() > maxArgs)
624   Вызывает TF_RUNTIME_ERROR("Function takes at most %zu argument%s, %zu given", maxArgs, maxArgs == 1 ? "" : "s", args.size())
626   Возвращает {}
629 Объявляет — ParamsTuple typedArgs;
630 Объявляет — std::vector<bool> boundArgs;
631 Если (_TryBindArgs(typedArgs, args, namesAndDefaults, std::make_index_sequence<NumBindableArgs> {}, boundArgs))
634   Вызывает _FillArbitraryArgs( std::integral_constant<bool, TakesArbitraryArgs> {}, args, boundArgs, typedArgs)
637   Возвращает [typedArgs, fn](DomainType const &obj) { return SdfPredicateFunctionResult { std::apply(fn, std::tuple_cat(std::make_tuple(obj), typedArgs)) }; }
644 Возвращает {}
```

<a id="sym-779800"></a>

## SdfPredicateLibrary::_TryToBindCall::__anonfdfdba010202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 637 · function

```
SdfPredicateLibrary::_TryToBindCall::__anonfdfdba010202(DomainType const &obj)
```

Лямбда AST · строки 637–642

```
637 Захват лямбды — [typedArgs, fn]
638 Возвращает SdfPredicateFunctionResult { std::apply(fn, std::tuple_cat(std::make_tuple(obj), typedArgs)) }
```

<a id="sym-779801"></a>

## SdfPredicateLibrary::_OverloadBinderBase::~_OverloadBinderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 649 · prototype

```
SdfPredicateLibrary::_OverloadBinderBase::~_OverloadBinderBase()
```

Явное объявление · строки 649–649

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779802"></a>

## SdfPredicateLibrary::_OverloadBinderBase::Bind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 651 · function

```
PredicateFunction SdfPredicateLibrary::_OverloadBinderBase::Bind(std::vector<SdfPredicateExpression::FnArg> const & args) const
```

Возвращает результат _Bind с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–653

```
652 Возвращает _Bind(args)
```

<a id="sym-779803"></a>

## SdfPredicateLibrary::_OverloadBinderBase::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 654 · prototype

```
std::unique_ptr<_OverloadBinderBase> SdfPredicateLibrary::_OverloadBinderBase::Clone() const
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779804"></a>

## SdfPredicateLibrary::_OverloadBinderBase::_OverloadBinderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 656 · prototype

```
SdfPredicateLibrary::_OverloadBinderBase::_OverloadBinderBase()
```

Явное объявление · строки 656–656

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779805"></a>

## SdfPredicateLibrary::_OverloadBinderBase::_OverloadBinderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 658 · function

```
SdfPredicateLibrary::_OverloadBinderBase::_OverloadBinderBase(NamesAndDefaults const & namesAndDefaults)
```

AST · строки 658–659

```
659 Инициализирует — : _namesAndDefaults(namesAndDefaults)
659 Пустое тело функции.
```

<a id="sym-779806"></a>

## SdfPredicateLibrary::_OverloadBinderBase::_Bind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 662 · prototype

```
PredicateFunction SdfPredicateLibrary::_OverloadBinderBase::_Bind(std::vector<SdfPredicateExpression::FnArg> const & args) const
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-779807"></a>

## SdfPredicateLibrary::_OverloadBinder::~_OverloadBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 671 · prototype

```
SdfPredicateLibrary::_OverloadBinder::~_OverloadBinder()
```

Явное объявление · строки 671–671

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779808"></a>

## SdfPredicateLibrary::_OverloadBinder::TryCreate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 674 · function

```
std::unique_ptr<_OverloadBinder> SdfPredicateLibrary::_OverloadBinder::TryCreate(Fn && fn,NamesAndDefaults const & nd)
```

AST · строки 674–681

```
675 Объявляет — auto ret = std::unique_ptr<_OverloadBinder>( new _OverloadBinder(std::move(fn), nd));
677 Если (!_CheckNamesAndDefaultsWithSignature<Fn>(nd))
678   Вызывает ret.reset()
680 Возвращает ret
```

<a id="sym-779809"></a>

## SdfPredicateLibrary::_OverloadBinder::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 683 · function

```
std::unique_ptr<_OverloadBinderBase> SdfPredicateLibrary::_OverloadBinder::Clone() const
```

AST · строки 683–686

```
684 Возвращает std::unique_ptr< _OverloadBinder>(new _OverloadBinder(*this))
```

<a id="sym-779810"></a>

## SdfPredicateLibrary::_OverloadBinder::_OverloadBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 689 · prototype

```
SdfPredicateLibrary::_OverloadBinder::_OverloadBinder(_OverloadBinder const &)
```

Явное объявление · строки 689–689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779811"></a>

## SdfPredicateLibrary::_OverloadBinder::_OverloadBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 691 · function

```
SdfPredicateLibrary::_OverloadBinder::_OverloadBinder(Fn && fn,NamesAndDefaults const & namesAndDefaults)
```

AST · строки 691–694

```
693 Инициализирует — : _OverloadBinderBase(namesAndDefaults) , _fn(std::move(fn))
694 Пустое тело функции.
```

<a id="sym-779812"></a>

## SdfPredicateLibrary::_OverloadBinder::_OverloadBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 696 · function

```
SdfPredicateLibrary::_OverloadBinder::_OverloadBinder(Fn const & fn,NamesAndDefaults const & namesAndDefaults)
```

AST · строки 696–698

```
698 Инициализирует — : _OverloadBinder(Fn(fn), namesAndDefaults)
698 Пустое тело функции.
```

<a id="sym-779813"></a>

## SdfPredicateLibrary::_OverloadBinder::_Bind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 701 · function

```
PredicateFunction SdfPredicateLibrary::_OverloadBinder::_Bind(std::vector<SdfPredicateExpression::FnArg> const & args) const
```

Возвращает результат _TryToBindCall с аргументами _fn, args, this->_namesAndDefaults. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–706

```
705 Возвращает _TryToBindCall(_fn, args, this->_namesAndDefaults)
```

<a id="sym-779814"></a>

## SdfPredicateLibrary::_CustomBinder::~_CustomBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 714 · prototype

```
SdfPredicateLibrary::_CustomBinder::~_CustomBinder()
```

Явное объявление · строки 714–714

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779815"></a>

## SdfPredicateLibrary::_CustomBinder::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 717 · function

```
std::unique_ptr<_CustomBinder> SdfPredicateLibrary::_CustomBinder::Create(Fn && fn)
```

AST · строки 717–720

```
718 Возвращает std::unique_ptr<_CustomBinder>( new _CustomBinder(std::move(fn)))
```

<a id="sym-779816"></a>

## SdfPredicateLibrary::_CustomBinder::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 722 · function

```
std::unique_ptr<_OverloadBinderBase> SdfPredicateLibrary::_CustomBinder::Clone() const
```

AST · строки 722–724

```
723 Возвращает std::unique_ptr<_CustomBinder>(new _CustomBinder(*this))
```

<a id="sym-779817"></a>

## SdfPredicateLibrary::_CustomBinder::_CustomBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 727 · prototype

```
SdfPredicateLibrary::_CustomBinder::_CustomBinder(_CustomBinder const &)
```

Явное объявление · строки 727–727

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-779818"></a>

## SdfPredicateLibrary::_CustomBinder::_CustomBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 728 · function

```
SdfPredicateLibrary::_CustomBinder::_CustomBinder(Fn && fn)
```

AST · строки 728–730

```
729 Инициализирует — : _OverloadBinderBase() , _fn(std::move(fn))
730 Пустое тело функции.
```

<a id="sym-779819"></a>

## SdfPredicateLibrary::_CustomBinder::_CustomBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 731 · function

```
SdfPredicateLibrary::_CustomBinder::_CustomBinder(Fn const & fn)
```

AST · строки 731–731

```
731 Инициализирует — : _CustomBinder(Fn(fn))
731 Пустое тело функции.
```

<a id="sym-779820"></a>

## SdfPredicateLibrary::_CustomBinder::_Bind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateLibrary.h, строка 734 · function

```
PredicateFunction SdfPredicateLibrary::_CustomBinder::_Bind(std::vector<SdfPredicateExpression::FnArg> const & args) const
```

Возвращает результат _fn с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–738

```
737 Возвращает _fn(args)
```

<a id="sym-779821"></a>

## SdfLinkPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 34 · prototype

```
SdfPredicateProgram<DomainType> SdfLinkPredicateExpression(SdfPredicateExpression const & expr,SdfPredicateLibrary<DomainType> const & lib)
```

[Разбор связанной реализации](symbols-0780.md#sym-779825)

<a id="sym-779822"></a>

## SdfPredicateProgram::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 62 · function

```
SdfPredicateProgram::operator bool() const
```

Границы Ctags · строки 62–64

```
63 Возвращает !_ops.empty()
```

<a id="sym-779823"></a>

## SdfPredicateProgram::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 68 · function

```
SdfPredicateFunctionResult SdfPredicateProgram::operator ()(DomainType const & obj) const
```

AST · строки 68–133

```
69 Объявляет — SdfPredicateFunctionResult result = SdfPredicateFunctionResult::MakeConstant(false);
71 Объявляет — int nest = 0;
72 Объявляет — auto funcIter = _funcs.cbegin();
73 Объявляет — auto opIter = _ops.cbegin(), opEnd = _ops.cend();
95 Объявляет — auto shortCircuit = [&]() { const int origNest = nest; for (; opIter != opEnd; ++opIter) { switch(*opIter) { case Call: ++funcIter; break; // Skip calls. case Not: case And: case Or: break; // Skip operations. case Open: ++nest; break; case Close: if (--nest == origNest) { return; } break; }; } };
113 Цикл — for (; opIter != opEnd; ++opIter)
114   Выбор ветви — switch (*opIter)
115     Ветка Call
116       Вызывает result.SetAndPropagateConstancy((*funcIter++)(obj))
117       Выходит из ближайшего цикла или switch — break;
118     Ветка Not
118       Записывает в result значение !result
118       Выходит из ближайшего цикла или switch — break;
119     Ветка And
119     Ветка Or
120       Объявляет — const bool decidingValue = *opIter != And;
123       Если (result == decidingValue)
124         Вызывает shortCircuit()
127       Выходит из ближайшего цикла или switch — break;
128     Ветка Open
128       Операция — ++nest
128       Выходит из ближайшего цикла или switch — break;
129     Ветка Close
129       Операция — --nest
129       Выходит из ближайшего цикла или switch — break;
130   Операция — ;
132 Возвращает result
```

<a id="sym-779824"></a>

## SdfPredicateProgram::operator ()::__anonee766be40102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 95 · function

```
SdfPredicateProgram::operator ()::__anonee766be40102()
```

Лямбда AST · строки 95–109

```
95 Захват лямбды — [&]
96 Объявляет — const int origNest = nest;
97 Цикл — for (; opIter != opEnd; ++opIter)
98   Выбор ветви — switch(*opIter)
99     Ветка Call
99       Операция — ++funcIter
99       Выходит из ближайшего цикла или switch — break;
100     Ветка Not
100     Ветка And
100     Ветка Or
100       Выходит из ближайшего цикла или switch — break;
101     Ветка Open
101       Операция — ++nest
101       Выходит из ближайшего цикла или switch — break;
102     Ветка Close
103       Если (--nest == origNest)
104         Завершает вызов без значения
106       Выходит из ближайшего цикла или switch — break;
107   Операция — ;
```

<a id="sym-779825"></a>

## SdfLinkPredicateExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 147 · function

```
SdfPredicateProgram<DomainType> SdfLinkPredicateExpression(SdfPredicateExpression const & expr,SdfPredicateLibrary<DomainType> const & lib)
```

AST · строки 147–214

```
150 Операция — using Expr = SdfPredicateExpression;
151 Операция — using Program = SdfPredicateProgram<DomainType>;
155 Объявляет — Program prog;
156 Объявляет — std::string errs;
158 Объявляет — auto exprToProgramOp = [](Expr::Op op) { switch (op) { case Expr::Call: return Program::Call; case Expr::Not: return Program::Not; case Expr::ImpliedAnd: case Expr::And: return Program::And; case Expr::Or: return Program::Or; }; return static_cast<typename Program::_Op>(-1); };
168 Объявляет — auto translateLogic = [&](Expr::Op op, int argIndex) { switch (op) { case Expr::Not: // Not is postfix, RPN-style. if (argIndex == 1) { prog._ops.push_back(Program::Not); } break; case Expr::ImpliedAnd: // Binary logic ops are infix to facilitate case Expr::And: // short-circuiting. case Expr::Or: if (argIndex == 1) { prog._ops.push_back(exprToProgramOp(op)); prog._ops.push_back(Program::Open); } else if (argIndex == 2) { prog._ops.push_back(Program::Close); } break; case Expr::Call: break; // do nothing, handled in translateCall. }; };
191 Объявляет — auto translateCall = [&](Expr::FnCall const &call) { // Try to bind the call against library overloads. If successful, // insert a call op and the function. if (auto fn = lib._BindCall(call.funcName, call.args)) { prog._funcs.push_back(std::move(fn)); prog._ops.push_back(Program::Call); } else { if (!errs.empty()) { errs += ", "; } errs += "Failed to bind call of " + call.funcName; } };
207 Вызывает expr.Walk(translateLogic, translateCall)
209 Если (!errs.empty())
210   Записывает в prog значение {}
211   Вызывает TF_RUNTIME_ERROR(errs)
213 Возвращает prog
```

<a id="sym-779826"></a>

## SdfLinkPredicateExpression::__anonee766be40202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 158 · function

```
SdfLinkPredicateExpression::__anonee766be40202(Expr::Op op)
```

Лямбда AST · строки 158–166

```
158 Захват лямбды — []
159 Выбор ветви — switch (op)
160   Ветка Expr::Call
160     Возвращает Program::Call
161   Ветка Expr::Not
161     Возвращает Program::Not
162   Ветка Expr::ImpliedAnd
162   Ветка Expr::And
162     Возвращает Program::And
163   Ветка Expr::Or
163     Возвращает Program::Or
164 Операция — ;
165 Возвращает static_cast<typename Program::_Op>(-1)
```

<a id="sym-779827"></a>

## SdfLinkPredicateExpression::__anonee766be40302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 168 · function

```
SdfLinkPredicateExpression::__anonee766be40302(Expr::Op op, int argIndex)
```

Лямбда AST · строки 168–189

```
168 Захват лямбды — [&]
169 Выбор ветви — switch (op)
170   Ветка Expr::Not
171     Если (argIndex == 1)
172       Вызывает prog._ops.push_back(Program::Not)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка Expr::ImpliedAnd
176   Ветка Expr::And
177   Ветка Expr::Or
178     Если (argIndex == 1)
179       Вызывает prog._ops.push_back(exprToProgramOp(op))
180       Вызывает prog._ops.push_back(Program::Open)
182     Иначе
182       Если (argIndex == 2)
183         Вызывает prog._ops.push_back(Program::Close)
185     Выходит из ближайшего цикла или switch — break;
186   Ветка Expr::Call
187     Выходит из ближайшего цикла или switch — break;
188 Операция — ;
```

<a id="sym-779828"></a>

## SdfLinkPredicateExpression::__anonee766be40402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/predicateProgram.h, строка 191 · function

```
SdfLinkPredicateExpression::__anonee766be40402(Expr::FnCall const &call)
```

Лямбда AST · строки 191–204

```
191 Захват лямбды — [&]
194 Если (auto fn = lib._BindCall(call.funcName, call.args))
195   Вызывает prog._funcs.push_back(std::move(fn))
196   Вызывает prog._ops.push_back(Program::Call)
198 Иначе
199   Если (!errs.empty())
200     Обновляет errs операцией += с ", "
202   Обновляет errs операцией += с "Failed to bind call of " + call.funcName
```

<a id="sym-779829"></a>

## SdfPrimSpec::SDF_DECLARE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 59 · prototype

```
SdfPrimSpec::SDF_DECLARE_SPEC(SdfPrimSpec,SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1770)

<a id="sym-779830"></a>

## SdfPrimSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 77 · prototype

```
SDF_API SdfPrimSpecHandle SdfPrimSpec::New(const SdfLayerHandle & parentLayer,const std::string & name,SdfSpecifier spec,const std::string & typeName=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-779831"></a>

## SdfPrimSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 90 · prototype

```
SDF_API SdfPrimSpecHandle SdfPrimSpec::New(const SdfPrimSpecHandle & parentPrim,const std::string & name,SdfSpecifier spec,const std::string & typeName=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-779832"></a>

## SdfPrimSpec::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 99 · prototype

```
SDF_API const std::string & SdfPrimSpec::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779833"></a>

## SdfPrimSpec::GetNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 103 · prototype

```
SDF_API TfToken SdfPrimSpec::GetNameToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779834"></a>

## SdfPrimSpec::CanSetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 111 · prototype

```
SDF_API bool SdfPrimSpec::CanSetName(const std::string & newName,std::string * whyNot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779835"></a>

## SdfPrimSpec::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 124 · prototype

```
SDF_API bool SdfPrimSpec::SetName(const std::string & newName,bool validate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-779836"></a>

## SdfPrimSpec::IsValidName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 128 · prototype

```
SDF_API bool SdfPrimSpec::IsValidName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779837"></a>

## SdfPrimSpec::GetNameRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 136 · prototype

```
SDF_API SdfPrimSpecHandle SdfPrimSpec::GetNameRoot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779838"></a>

## SdfPrimSpec::GetNameParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 145 · prototype

```
SDF_API SdfPrimSpecHandle SdfPrimSpec::GetNameParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779839"></a>

## SdfPrimSpec::GetRealNameParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 149 · prototype

```
SDF_API SdfPrimSpecHandle SdfPrimSpec::GetRealNameParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779840"></a>

## SdfPrimSpec::GetNameChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 153 · prototype

```
SDF_API NameChildrenView SdfPrimSpec::GetNameChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779841"></a>

## SdfPrimSpec::SetNameChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 157 · prototype

```
SDF_API void SdfPrimSpec::SetNameChildren(const SdfPrimSpecHandleVector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779842"></a>

## SdfPrimSpec::InsertNameChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 165 · prototype

```
SDF_API bool SdfPrimSpec::InsertNameChild(const SdfPrimSpecHandle & child,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-779843"></a>

## SdfPrimSpec::RemoveNameChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 169 · prototype

```
SDF_API bool SdfPrimSpec::RemoveNameChild(const SdfPrimSpecHandle & child)
```

Реализация для этой записи пока не установлена.

<a id="sym-779844"></a>

## SdfPrimSpec::GetNameChildrenOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 176 · prototype

```
SDF_API SdfNameChildrenOrderProxy SdfPrimSpec::GetNameChildrenOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779845"></a>

## SdfPrimSpec::HasNameChildrenOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 180 · prototype

```
SDF_API bool SdfPrimSpec::HasNameChildrenOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779846"></a>

## SdfPrimSpec::SetNameChildrenOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 189 · prototype

```
SDF_API void SdfPrimSpec::SetNameChildrenOrder(const std::vector<TfToken> & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-779847"></a>

## SdfPrimSpec::InsertInNameChildrenOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 194 · prototype

```
SDF_API void SdfPrimSpec::InsertInNameChildrenOrder(const TfToken & name,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-779848"></a>

## SdfPrimSpec::RemoveFromNameChildrenOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 198 · prototype

```
SDF_API void SdfPrimSpec::RemoveFromNameChildrenOrder(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779849"></a>

## SdfPrimSpec::RemoveFromNameChildrenOrderByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 202 · prototype

```
SDF_API void SdfPrimSpec::RemoveFromNameChildrenOrderByIndex(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-779850"></a>

## SdfPrimSpec::ApplyNameChildrenOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 210 · prototype

```
SDF_API void SdfPrimSpec::ApplyNameChildrenOrder(std::vector<TfToken> * vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779851"></a>

## SdfPrimSpec::GetProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 218 · prototype

```
SDF_API PropertySpecView SdfPrimSpec::GetProperties() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779852"></a>

## SdfPrimSpec::SetProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 222 · prototype

```
SDF_API void SdfPrimSpec::SetProperties(const SdfPropertySpecHandleVector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-779853"></a>

## SdfPrimSpec::InsertProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 230 · prototype

```
SDF_API bool SdfPrimSpec::InsertProperty(const SdfPropertySpecHandle & property,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-779854"></a>

## SdfPrimSpec::RemoveProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 234 · prototype

```
SDF_API void SdfPrimSpec::RemoveProperty(const SdfPropertySpecHandle & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-779855"></a>

## SdfPrimSpec::GetAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 238 · prototype

```
SDF_API AttributeSpecView SdfPrimSpec::GetAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779856"></a>

## SdfPrimSpec::GetRelationships

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 242 · prototype

```
SDF_API RelationshipSpecView SdfPrimSpec::GetRelationships() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779857"></a>

## SdfPrimSpec::GetPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 249 · prototype

```
SDF_API SdfPropertyOrderProxy SdfPrimSpec::GetPropertyOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779858"></a>

## SdfPrimSpec::HasPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 253 · prototype

```
SDF_API bool SdfPrimSpec::HasPropertyOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779859"></a>

## SdfPrimSpec::SetPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 262 · prototype

```
SDF_API void SdfPrimSpec::SetPropertyOrder(const std::vector<TfToken> & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-779860"></a>

## SdfPrimSpec::InsertInPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 267 · prototype

```
SDF_API void SdfPrimSpec::InsertInPropertyOrder(const TfToken & name,int index=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-779861"></a>

## SdfPrimSpec::RemoveFromPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 271 · prototype

```
SDF_API void SdfPrimSpec::RemoveFromPropertyOrder(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779862"></a>

## SdfPrimSpec::RemoveFromPropertyOrderByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 275 · prototype

```
SDF_API void SdfPrimSpec::RemoveFromPropertyOrderByIndex(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-779863"></a>

## SdfPrimSpec::ApplyPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 283 · prototype

```
SDF_API void SdfPrimSpec::ApplyPropertyOrder(std::vector<TfToken> * vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779864"></a>

## SdfPrimSpec::GetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 297 · prototype

```
SDF_API SdfSpecHandle SdfPrimSpec::GetObjectAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779865"></a>

## SdfPrimSpec::GetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 304 · prototype

```
SDF_API SdfPrimSpecHandle SdfPrimSpec::GetPrimAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779866"></a>

## SdfPrimSpec::GetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 311 · prototype

```
SDF_API SdfPropertySpecHandle SdfPrimSpec::GetPropertyAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779867"></a>

## SdfPrimSpec::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 318 · prototype

```
SDF_API SdfAttributeSpecHandle SdfPrimSpec::GetAttributeAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779868"></a>

## SdfPrimSpec::GetRelationshipAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 325 · prototype

```
SDF_API SdfRelationshipSpecHandle SdfPrimSpec::GetRelationshipAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779869"></a>

## SdfPrimSpec::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 338 · prototype

```
SDF_API TfToken SdfPrimSpec::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779870"></a>

## SdfPrimSpec::SetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 342 · prototype

```
SDF_API void SdfPrimSpec::SetTypeName(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779871"></a>

## SdfPrimSpec::GetComment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 348 · prototype

```
SDF_API std::string SdfPrimSpec::GetComment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779872"></a>

## SdfPrimSpec::SetComment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 352 · prototype

```
SDF_API void SdfPrimSpec::SetComment(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779873"></a>

## SdfPrimSpec::GetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 358 · prototype

```
SDF_API std::string SdfPrimSpec::GetDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779874"></a>

## SdfPrimSpec::SetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 362 · prototype

```
SDF_API void SdfPrimSpec::SetDocumentation(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779875"></a>

## SdfPrimSpec::GetActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 368 · prototype

```
SDF_API bool SdfPrimSpec::GetActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779876"></a>

## SdfPrimSpec::SetActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 372 · prototype

```
SDF_API void SdfPrimSpec::SetActive(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779877"></a>

## SdfPrimSpec::HasActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 376 · prototype

```
SDF_API bool SdfPrimSpec::HasActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779878"></a>

## SdfPrimSpec::ClearActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 380 · prototype

```
SDF_API void SdfPrimSpec::ClearActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-779879"></a>

## SdfPrimSpec::GetHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 389 · prototype

```
SDF_API bool SdfPrimSpec::GetHidden() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779880"></a>

## SdfPrimSpec::SetHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 396 · prototype

```
SDF_API void SdfPrimSpec::SetHidden(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779881"></a>

## SdfPrimSpec::GetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 402 · prototype

```
SDF_API TfToken SdfPrimSpec::GetKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779882"></a>

## SdfPrimSpec::SetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 406 · prototype

```
SDF_API void SdfPrimSpec::SetKind(const TfToken & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779883"></a>

## SdfPrimSpec::HasKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 410 · prototype

```
SDF_API bool SdfPrimSpec::HasKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779884"></a>

## SdfPrimSpec::ClearKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 414 · prototype

```
SDF_API void SdfPrimSpec::ClearKind()
```

Реализация для этой записи пока не установлена.

<a id="sym-779885"></a>

## SdfPrimSpec::GetClipSetsList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 423 · prototype

```
SDF_API SdfNameEditorProxy SdfPrimSpec::GetClipSetsList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779886"></a>

## SdfPrimSpec::HasClipSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 427 · prototype

```
SDF_API bool SdfPrimSpec::HasClipSets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779887"></a>

## SdfPrimSpec::GetClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 433 · prototype

```
SDF_API SdfDictionaryProxy SdfPrimSpec::GetClips() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779888"></a>

## SdfPrimSpec::SetClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 439 · prototype

```
void SdfPrimSpec::SetClips(const std::string & name,const VtValue & value)
```

Комментарий исходника

```
Sets the value clips for this prim spec.

If \p value is empty, then this removes the setting
for the given value clips \p name.
```

<a id="sym-779889"></a>

## SdfPrimSpec::GetSymmetryFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 447 · prototype

```
SDF_API TfToken SdfPrimSpec::GetSymmetryFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779890"></a>

## SdfPrimSpec::SetSymmetryFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 454 · prototype

```
SDF_API void SdfPrimSpec::SetSymmetryFunction(const TfToken & functionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779891"></a>

## SdfPrimSpec::GetSymmetryArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 460 · prototype

```
SDF_API SdfDictionaryProxy SdfPrimSpec::GetSymmetryArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779892"></a>

## SdfPrimSpec::SetSymmetryArgument

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 467 · prototype

```
SDF_API void SdfPrimSpec::SetSymmetryArgument(const std::string & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779893"></a>

## SdfPrimSpec::GetSymmetricPeer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 473 · prototype

```
SDF_API std::string SdfPrimSpec::GetSymmetricPeer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779894"></a>

## SdfPrimSpec::SetSymmetricPeer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 480 · prototype

```
SDF_API void SdfPrimSpec::SetSymmetricPeer(const std::string & peerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779895"></a>

## SdfPrimSpec::GetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 486 · prototype

```
SDF_API std::string SdfPrimSpec::GetPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779896"></a>

## SdfPrimSpec::SetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 490 · prototype

```
SDF_API void SdfPrimSpec::SetPrefix(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779897"></a>

## SdfPrimSpec::GetSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 496 · prototype

```
SDF_API std::string SdfPrimSpec::GetSuffix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779898"></a>

## SdfPrimSpec::SetSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 500 · prototype

```
SDF_API void SdfPrimSpec::SetSuffix(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779899"></a>

## SdfPrimSpec::GetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 514 · prototype

```
SDF_API SdfDictionaryProxy SdfPrimSpec::GetCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779900"></a>

## SdfPrimSpec::GetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 526 · prototype

```
SDF_API SdfDictionaryProxy SdfPrimSpec::GetAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779901"></a>

## SdfPrimSpec::SetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 532 · prototype

```
SDF_API void SdfPrimSpec::SetCustomData(const std::string & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779902"></a>

## SdfPrimSpec::SetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 541 · prototype

```
SDF_API void SdfPrimSpec::SetAssetInfo(const std::string & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779903"></a>

## SdfPrimSpec::GetSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 545 · prototype

```
SDF_API SdfSpecifier SdfPrimSpec::GetSpecifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779904"></a>

## SdfPrimSpec::SetSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 549 · prototype

```
SDF_API void SdfPrimSpec::SetSpecifier(SdfSpecifier value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779905"></a>

## SdfPrimSpec::GetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 555 · prototype

```
SDF_API SdfPermission SdfPrimSpec::GetPermission() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779906"></a>

## SdfPrimSpec::SetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 559 · prototype

```
SDF_API void SdfPrimSpec::SetPermission(SdfPermission value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779907"></a>

## SdfPrimSpec::GetPrefixSubstitutions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 565 · prototype

```
SDF_API VtDictionary SdfPrimSpec::GetPrefixSubstitutions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779908"></a>

## SdfPrimSpec::SetPrefixSubstitutions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 569 · prototype

```
SDF_API void SdfPrimSpec::SetPrefixSubstitutions(const VtDictionary & prefixSubstitutions)
```

Реализация для этой записи пока не установлена.

<a id="sym-779909"></a>

## SdfPrimSpec::GetSuffixSubstitutions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 575 · prototype

```
SDF_API VtDictionary SdfPrimSpec::GetSuffixSubstitutions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779910"></a>

## SdfPrimSpec::SetSuffixSubstitutions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 579 · prototype

```
SDF_API void SdfPrimSpec::SetSuffixSubstitutions(const VtDictionary & suffixSubstitutions)
```

Реализация для этой записи пока не установлена.

<a id="sym-779911"></a>

## SdfPrimSpec::SetInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 583 · prototype

```
SDF_API void SdfPrimSpec::SetInstanceable(bool instanceable)
```

Реализация для этой записи пока не установлена.

<a id="sym-779912"></a>

## SdfPrimSpec::GetInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 587 · prototype

```
SDF_API bool SdfPrimSpec::GetInstanceable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779913"></a>

## SdfPrimSpec::HasInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 592 · prototype

```
SDF_API bool SdfPrimSpec::HasInstanceable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779914"></a>

## SdfPrimSpec::ClearInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 596 · prototype

```
SDF_API void SdfPrimSpec::ClearInstanceable()
```

Реализация для этой записи пока не установлена.

<a id="sym-779915"></a>

## SdfPrimSpec::GetPayloadList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 606 · prototype

```
SDF_API SdfPayloadsProxy SdfPrimSpec::GetPayloadList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779916"></a>

## SdfPrimSpec::HasPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 610 · prototype

```
SDF_API bool SdfPrimSpec::HasPayloads() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779917"></a>

## SdfPrimSpec::ClearPayloadList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 614 · prototype

```
SDF_API void SdfPrimSpec::ClearPayloadList()
```

Реализация для этой записи пока не установлена.

<a id="sym-779918"></a>

## SdfPrimSpec::GetInheritPathList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 624 · prototype

```
SDF_API SdfInheritsProxy SdfPrimSpec::GetInheritPathList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779919"></a>

## SdfPrimSpec::HasInheritPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 628 · prototype

```
SDF_API bool SdfPrimSpec::HasInheritPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779920"></a>

## SdfPrimSpec::ClearInheritPathList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 632 · prototype

```
SDF_API void SdfPrimSpec::ClearInheritPathList()
```

Реализация для этой записи пока не установлена.

<a id="sym-779921"></a>

## SdfPrimSpec::GetSpecializesList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 642 · prototype

```
SDF_API SdfSpecializesProxy SdfPrimSpec::GetSpecializesList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779922"></a>

## SdfPrimSpec::HasSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 646 · prototype

```
SDF_API bool SdfPrimSpec::HasSpecializes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779923"></a>

## SdfPrimSpec::ClearSpecializesList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 650 · prototype

```
SDF_API void SdfPrimSpec::ClearSpecializesList()
```

Реализация для этой записи пока не установлена.

<a id="sym-779924"></a>

## SdfPrimSpec::GetReferenceList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 660 · prototype

```
SDF_API SdfReferencesProxy SdfPrimSpec::GetReferenceList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779925"></a>

## SdfPrimSpec::HasReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 664 · prototype

```
SDF_API bool SdfPrimSpec::HasReferences() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779926"></a>

## SdfPrimSpec::ClearReferenceList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 668 · prototype

```
SDF_API void SdfPrimSpec::ClearReferenceList()
```

Реализация для этой записи пока не установлена.

<a id="sym-779927"></a>

## SdfPrimSpec::GetVariantSetNameList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 678 · prototype

```
SDF_API SdfVariantSetNamesProxy SdfPrimSpec::GetVariantSetNameList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779928"></a>

## SdfPrimSpec::HasVariantSetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 682 · prototype

```
SDF_API bool SdfPrimSpec::HasVariantSetNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779929"></a>

## SdfPrimSpec::GetVariantNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 686 · prototype

```
SDF_API std::vector<std::string> SdfPrimSpec::GetVariantNames(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779930"></a>

## SdfPrimSpec::GetVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 693 · prototype

```
SDF_API SdfVariantSetsProxy SdfPrimSpec::GetVariantSets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779931"></a>

## SdfPrimSpec::RemoveVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 700 · prototype

```
SDF_API void SdfPrimSpec::RemoveVariantSet(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779932"></a>

## SdfPrimSpec::GetVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 705 · prototype

```
SDF_API SdfVariantSelectionProxy SdfPrimSpec::GetVariantSelections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779933"></a>

## SdfPrimSpec::SetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 713 · prototype

```
SDF_API void SdfPrimSpec::SetVariantSelection(const std::string & variantSetName,const std::string & variantName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779934"></a>

## SdfPrimSpec::BlockVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 719 · prototype

```
SDF_API void SdfPrimSpec::BlockVariantSelection(const std::string & variantSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779935"></a>

## SdfPrimSpec::GetRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 736 · prototype

```
SDF_API SdfRelocatesMapProxy SdfPrimSpec::GetRelocates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779936"></a>

## SdfPrimSpec::SetRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 741 · prototype

```
SDF_API void SdfPrimSpec::SetRelocates(const SdfRelocatesMap & newMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-779937"></a>

## SdfPrimSpec::HasRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 748 · prototype

```
SDF_API bool SdfPrimSpec::HasRelocates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779938"></a>

## SdfPrimSpec::ClearRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 752 · prototype

```
SDF_API void SdfPrimSpec::ClearRelocates()
```

Реализация для этой записи пока не установлена.

<a id="sym-779939"></a>

## SdfPrimSpec::_IsPseudoRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 758 · prototype

```
bool SdfPrimSpec::_IsPseudoRoot() const
```

Комментарий исходника

```
Returns true if this object is the pseudo-root.
```

<a id="sym-779940"></a>

## SdfPrimSpec::_ValidateEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 767 · prototype

```
bool SdfPrimSpec::_ValidateEdit(const TfToken & key) const
```

Комментарий исходника

```
Raises an error and returns false if this is the pseudo-root,
otherwise returns true.  We want to allow clients to be able
to use pseudo-roots as any other prim in namespace editing
operations as well as silently permit read accesses on fields
pseudo-roots don't actually have in order to promote generic
algorithm programming.  Mutating methods on SdfPrimSpec use
this function as write access validation.
```

<a id="sym-779941"></a>

## SdfPrimSpec::_New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 771 · prototype

```
SdfPrimSpecHandle SdfPrimSpec::_New(const SdfPrimSpecHandle & parentPrim,const TfToken & name,SdfSpecifier spec,const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779942"></a>

## SdfCreatePrimInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 785 · prototype

```
SDF_API SdfPrimSpecHandle SdfCreatePrimInLayer(const SdfLayerHandle & layer,const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-779943"></a>

## SdfJustCreatePrimInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/primSpec.h, строка 798 · prototype

```
SDF_API bool SdfJustCreatePrimInLayer(const SdfLayerHandle & layer,const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-779944"></a>

## SdfPropertySpec::SDF_DECLARE_ABSTRACT_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 48 · prototype

```
SdfPropertySpec::SDF_DECLARE_ABSTRACT_SPEC(SdfPropertySpec,SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1767)

<a id="sym-779945"></a>

## SdfPropertySpec::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 57 · prototype

```
SDF_API const std::string & SdfPropertySpec::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779946"></a>

## SdfPropertySpec::GetNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 61 · prototype

```
SDF_API TfToken SdfPropertySpec::GetNameToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779947"></a>

## SdfPropertySpec::CanSetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 69 · prototype

```
SDF_API bool SdfPropertySpec::CanSetName(const std::string & newName,std::string * whyNot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-779948"></a>

## SdfPropertySpec::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 79 · prototype

```
SDF_API bool SdfPropertySpec::SetName(const std::string & newName,bool validate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-779949"></a>

## SdfPropertySpec::IsValidName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 85 · prototype

```
SDF_API bool SdfPropertySpec::IsValidName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-779950"></a>

## SdfPropertySpec::GetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 93 · prototype

```
SDF_API SdfSpecHandle SdfPropertySpec::GetOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779951"></a>

## SdfPropertySpec::GetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 111 · prototype

```
SDF_API SdfDictionaryProxy SdfPropertySpec::GetCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779952"></a>

## SdfPropertySpec::GetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 126 · prototype

```
SDF_API SdfDictionaryProxy SdfPropertySpec::GetAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779953"></a>

## SdfPropertySpec::SetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 132 · prototype

```
SDF_API void SdfPropertySpec::SetCustomData(const std::string & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779954"></a>

## SdfPropertySpec::SetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 141 · prototype

```
SDF_API void SdfPropertySpec::SetAssetInfo(const std::string & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779955"></a>

## SdfPropertySpec::GetDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 150 · prototype

```
SDF_API std::string SdfPropertySpec::GetDisplayGroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779956"></a>

## SdfPropertySpec::SetDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 157 · prototype

```
SDF_API void SdfPropertySpec::SetDisplayGroup(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779957"></a>

## SdfPropertySpec::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 166 · prototype

```
SDF_API std::string SdfPropertySpec::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779958"></a>

## SdfPropertySpec::SetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 173 · prototype

```
SDF_API void SdfPropertySpec::SetDisplayName(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779959"></a>

## SdfPropertySpec::GetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 179 · prototype

```
SDF_API std::string SdfPropertySpec::GetDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779960"></a>

## SdfPropertySpec::SetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 183 · prototype

```
SDF_API void SdfPropertySpec::SetDocumentation(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779961"></a>

## SdfPropertySpec::GetHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 192 · prototype

```
SDF_API bool SdfPropertySpec::GetHidden() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779962"></a>

## SdfPropertySpec::SetHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 199 · prototype

```
SDF_API void SdfPropertySpec::SetHidden(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779963"></a>

## SdfPropertySpec::GetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 205 · prototype

```
SDF_API SdfPermission SdfPropertySpec::GetPermission() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779964"></a>

## SdfPropertySpec::SetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 209 · prototype

```
SDF_API void SdfPropertySpec::SetPermission(SdfPermission value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779965"></a>

## SdfPropertySpec::GetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 215 · prototype

```
SDF_API std::string SdfPropertySpec::GetPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779966"></a>

## SdfPropertySpec::SetPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 219 · prototype

```
SDF_API void SdfPropertySpec::SetPrefix(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779967"></a>

## SdfPropertySpec::GetSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 225 · prototype

```
SDF_API std::string SdfPropertySpec::GetSuffix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779968"></a>

## SdfPropertySpec::SetSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 229 · prototype

```
SDF_API void SdfPropertySpec::SetSuffix(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779969"></a>

## SdfPropertySpec::GetSymmetricPeer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 235 · prototype

```
SDF_API std::string SdfPropertySpec::GetSymmetricPeer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779970"></a>

## SdfPropertySpec::SetSymmetricPeer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 242 · prototype

```
SDF_API void SdfPropertySpec::SetSymmetricPeer(const std::string & peerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779971"></a>

## SdfPropertySpec::GetSymmetryArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 248 · prototype

```
SDF_API SdfDictionaryProxy SdfPropertySpec::GetSymmetryArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779972"></a>

## SdfPropertySpec::SetSymmetryArgument

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 255 · prototype

```
SDF_API void SdfPropertySpec::SetSymmetryArgument(const std::string & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779973"></a>

## SdfPropertySpec::GetSymmetryFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 261 · prototype

```
SDF_API TfToken SdfPropertySpec::GetSymmetryFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779974"></a>

## SdfPropertySpec::SetSymmetryFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 268 · prototype

```
SDF_API void SdfPropertySpec::SetSymmetryFunction(const TfToken & functionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-779975"></a>

## SdfPropertySpec::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 276 · prototype

```
SDF_API TfType SdfPropertySpec::GetValueType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779976"></a>

## SdfPropertySpec::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 283 · prototype

```
SDF_API SdfValueTypeName SdfPropertySpec::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779977"></a>

## SdfPropertySpec::GetDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 289 · prototype

```
SDF_API VtValue SdfPropertySpec::GetDefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779978"></a>

## SdfPropertySpec::SetDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 296 · prototype

```
SDF_API bool SdfPropertySpec::SetDefaultValue(const VtValue & defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-779979"></a>

## SdfPropertySpec::HasDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 300 · prototype

```
SDF_API bool SdfPropertySpec::HasDefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779980"></a>

## SdfPropertySpec::ClearDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 304 · prototype

```
SDF_API void SdfPropertySpec::ClearDefaultValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-779981"></a>

## SdfPropertySpec::GetComment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 314 · prototype

```
SDF_API std::string SdfPropertySpec::GetComment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779982"></a>

## SdfPropertySpec::SetComment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 318 · prototype

```
SDF_API void SdfPropertySpec::SetComment(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-779983"></a>

## SdfPropertySpec::IsCustom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 322 · prototype

```
SDF_API bool SdfPropertySpec::IsCustom() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779984"></a>

## SdfPropertySpec::SetCustom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 326 · prototype

```
SDF_API void SdfPropertySpec::SetCustom(bool custom)
```

Реализация для этой записи пока не установлена.

<a id="sym-779985"></a>

## SdfPropertySpec::GetVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 357 · prototype

```
SDF_API SdfVariability SdfPropertySpec::GetVariability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779986"></a>

## SdfPropertySpec::HasOnlyRequiredFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 371 · prototype

```
SDF_API bool SdfPropertySpec::HasOnlyRequiredFields() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779987"></a>

## SdfPropertySpec::_GetAttributeValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/propertySpec.h, строка 374 · prototype

```
TfToken SdfPropertySpec::_GetAttributeValueTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-779988"></a>

## SdfNameKeyPolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 30 · function

```
const value_type & SdfNameKeyPolicy::Canonicalize(const value_type & x)
```

Границы Ctags · строки 30–33

```
32 Возвращает x
```

<a id="sym-779989"></a>

## SdfNameKeyPolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 35 · function

```
const std::vector<value_type> & SdfNameKeyPolicy::Canonicalize(const std::vector<value_type> & x)
```

Границы Ctags · строки 35–39

```
38 Возвращает x
```

<a id="sym-779990"></a>

## SdfNameTokenKeyPolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 50 · function

```
const value_type & SdfNameTokenKeyPolicy::Canonicalize(const value_type & x)
```

Границы Ctags · строки 50–53

```
52 Возвращает x
```

<a id="sym-779991"></a>

## SdfNameTokenKeyPolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 55 · function

```
const std::vector<value_type> & SdfNameTokenKeyPolicy::Canonicalize(const std::vector<value_type> & x)
```

Границы Ctags · строки 55–59

```
58 Возвращает x
```

<a id="sym-779992"></a>

## SdfPathKeyPolicy::SdfPathKeyPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 70 · function

```
SdfPathKeyPolicy::SdfPathKeyPolicy()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-779993"></a>

## SdfPathKeyPolicy::SdfPathKeyPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 71 · function

```
SdfPathKeyPolicy::SdfPathKeyPolicy(const SdfSpecHandle & owner)
```

AST · строки 71–71

```
71 Инициализирует — : _owner(owner)
71 Пустое тело функции.
```

<a id="sym-779994"></a>

## SdfPathKeyPolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 74 · function

```
value_type SdfPathKeyPolicy::Canonicalize(const value_type & x) const
```

AST · строки 74–77

```
76 Возвращает _Canonicalize(x, _GetAnchor())
```

<a id="sym-779995"></a>

## SdfPathKeyPolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 79 · function

```
std::vector<value_type> SdfPathKeyPolicy::Canonicalize(const std::vector<value_type> & x) const
```

AST · строки 79–92

```
81 Если (x.empty())
82   Возвращает x
85 Объявляет — const SdfPath anchor = _GetAnchor();
87 Объявляет — std::vector<value_type> result = x;
88 Вложенное определение — TF_FOR_ALL(it, result) {
91 Возвращает result
```

<a id="sym-779996"></a>

## SdfPathKeyPolicy::_GetAnchor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 97 · function

```
SdfPath SdfPathKeyPolicy::_GetAnchor() const
```

AST · строки 97–101

```
99 Возвращает _owner ? _owner->GetPath().GetPrimPath() : SdfPath::AbsoluteRootPath()
```

<a id="sym-779997"></a>

## SdfPathKeyPolicy::_Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 103 · function

```
value_type SdfPathKeyPolicy::_Canonicalize(const value_type & x,const SdfPath & primPath) const
```

AST · строки 103–106

```
105 Возвращает x.IsEmpty() ? value_type() : x.MakeAbsolutePath(primPath)
```

<a id="sym-779998"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 115 · function

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

AST · строки 115–118

```
116 Вызывает TF_AXIOM(false && "Failed VtValue::Get<SdfPathKeyPolicy> not allowed")
117 Возвращает Vt_DefaultValueHolder::Create((void*)0)
```

<a id="sym-779999"></a>

## SdfPayloadTypePolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 129 · function

```
const value_type & SdfPayloadTypePolicy::Canonicalize(const value_type & x)
```

Границы Ctags · строки 129–132

```
131 Возвращает x
```

<a id="sym-780000"></a>

## SdfPayloadTypePolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 134 · function

```
const std::vector<value_type> & SdfPayloadTypePolicy::Canonicalize(const std::vector<value_type> & x)
```

Границы Ctags · строки 134–138

```
137 Возвращает x
```

