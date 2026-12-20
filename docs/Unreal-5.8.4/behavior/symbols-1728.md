# Записи 1727001–1728000

[По модулям](README.md) · [Предыдущий том](symbols-1727.md) · [Следующий том](symbols-1729.md)

<a id="sym-1727001"></a>

## boost::polygon::polygon_90_set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 136 · prototype

```
polygon_90_set_view & boost::polygon::polygon_90_set_view::operator =(const polygon_90_set_view &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727002"></a>

## boost::polygon::polygon_90_set_view::polygon_90_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 138 · function

```
boost::polygon::polygon_90_set_view::polygon_90_set_view(const ltype & lvalue,const rtype & rvalue,orientation_2d orient,op_type op)
```

AST · строки 138–142

```
141 Инициализирует — : lvalue_(lvalue), rvalue_(rvalue), orient_(orient), op_(op), output_(orient), evaluated_(false)
142 Пустое тело функции.
```

<a id="sym-1727003"></a>

## boost::polygon::polygon_90_set_view::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 146 · function

```
const value_type & boost::polygon::polygon_90_set_view::value() const
```

Границы Ctags · строки 146–152

```
147 Если (!evaluated_)
148   Записывает в evaluated_ значение true
149   Вызывает compute_90_set_value<value_type, ltype, rtype, op_type>::value(output_, lvalue_, rvalue_, orient_)
151 Возвращает output_
```

<a id="sym-1727004"></a>

## boost::polygon::polygon_90_set_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 154 · function

```
iterator_type boost::polygon::polygon_90_set_view::begin() const
```

AST · строки 154–154

```
154 Возвращает value().begin()
```

<a id="sym-1727005"></a>

## boost::polygon::polygon_90_set_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 155 · function

```
iterator_type boost::polygon::polygon_90_set_view::end() const
```

AST · строки 155–155

```
155 Возвращает value().end()
```

<a id="sym-1727006"></a>

## boost::polygon::polygon_90_set_view::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 157 · function

```
orientation_2d boost::polygon::polygon_90_set_view::orient() const
```

AST · строки 157–157

```
157 Возвращает orient_
```

<a id="sym-1727007"></a>

## boost::polygon::polygon_90_set_view::dirty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 158 · function

```
bool boost::polygon::polygon_90_set_view::dirty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–158

```
158 Возвращает false
```

<a id="sym-1727008"></a>

## boost::polygon::polygon_90_set_view::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 159 · function

```
bool boost::polygon::polygon_90_set_view::sorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-1727009"></a>

## boost::polygon::polygon_90_set_view::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 169 · function

```
void boost::polygon::polygon_90_set_view::sort() const
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1727010"></a>

## boost::polygon::polygon_90_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 180 · function

```
polygon_90_set_traits<polygon_90_set_view<ltype,rtype,op_type>>::iterator_type boost::polygon::polygon_90_set_traits::begin(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает polygon_set.begin()
```

<a id="sym-1727011"></a>

## boost::polygon::polygon_90_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 186 · function

```
polygon_90_set_traits<polygon_90_set_view<ltype,rtype,op_type>>::iterator_type boost::polygon::polygon_90_set_traits::end(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает polygon_set.end()
```

<a id="sym-1727012"></a>

## boost::polygon::polygon_90_set_traits::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 199 · function

```
orientation_2d boost::polygon::polygon_90_set_traits::orient(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

Возвращает результат polygon_set.orient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–200

```
200 Возвращает polygon_set.orient()
```

<a id="sym-1727013"></a>

## boost::polygon::polygon_90_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 203 · function

```
bool boost::polygon::polygon_90_set_traits::clean(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

AST · строки 203–204

```
204 Возвращает !polygon_set.dirty()
```

<a id="sym-1727014"></a>

## boost::polygon::polygon_90_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 207 · function

```
bool boost::polygon::polygon_90_set_traits::sorted(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

Возвращает результат polygon_set.sorted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–208

```
208 Возвращает polygon_set.sorted()
```

<a id="sym-1727015"></a>

## boost::polygon::insert_into_view_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 211 · function

```
void boost::polygon::insert_into_view_arg(value_type & dest,const arg_type & arg,orientation_2d orient)
```

AST · строки 211–218

```
212 Операция — typedef typename polygon_90_set_traits<arg_type>::iterator_type literator;
213 Объявляет — literator itr1, itr2;
214 Записывает в itr1 значение polygon_90_set_traits<arg_type>::begin(arg)
215 Записывает в itr2 значение polygon_90_set_traits<arg_type>::end(arg)
216 Вызывает dest.insert(itr1, itr2, orient)
217 Вызывает dest.sort()
```

<a id="sym-1727016"></a>

## boost::polygon::polygon_90_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 222 · function

```
polygon_90_set_data<T> & boost::polygon::polygon_90_set_data::operator =(const polygon_90_set_view<ltype,rtype,op_type> & that)
```

Границы Ctags · строки 222–227

```
223 Вызывает set(that.begin(), that.end(), that.orient())
224 Записывает в dirty_ значение false
225 Записывает в unsorted_ значение false
226 Возвращает *this
```

<a id="sym-1727017"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 231 · function

```
boost::polygon::polygon_90_set_data::polygon_90_set_data(const polygon_90_set_view<ltype,rtype,op_type> & that)
```

AST · строки 231–232

```
231 Инициализирует — : orient_(that.orient()), data_(that.begin(), that.end()), dirty_(false), unsorted_(false)
232 Пустое тело функции.
```

<a id="sym-1727018"></a>

## boost::polygon::self_assignment_boolean_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 245 · function

```
geometry_type_1 & boost::polygon::self_assignment_boolean_op(geometry_type_1 & lvalue_,const geometry_type_2 & rvalue_)
```

Границы Ctags · строки 245–271

```
246 Операция — typedef geometry_type_1 ltype;
247 Операция — typedef geometry_type_2 rtype;
248 Операция — typedef typename polygon_90_set_traits<ltype>::coordinate_type coordinate_type;
249 Операция — typedef polygon_90_set_data<coordinate_type> value_type;
250 Объявляет — orientation_2d orient_ = polygon_90_set_traits<ltype>::orient(lvalue_);
252 Объявляет — orientation_2d orient_r = polygon_90_set_traits<rtype>::orient(rvalue_);
255 Объявляет — value_type linput_(orient_);
258 Объявляет — value_type rinput_(orient_);
260 Объявляет — value_type output_(orient_);
261 Вызывает insert_into_view_arg(linput_, lvalue_, orient_)
265 Вызывает insert_into_view_arg(rinput_, rvalue_, orient_r)
267 Вызывает output_.applyBooleanBinaryOp(linput_.begin(), linput_.end(), rinput_.begin(), rinput_.end(), boolean_op::BinaryCount<op_type>())
269 Вызывает polygon_90_set_mutable_traits<geometry_type_1>::set(lvalue_, output_.begin(), output_.end(), orient_)
270 Возвращает lvalue_
```

<a id="sym-1727019"></a>

## boost::polygon::operators::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 281 · function

```
boost::polygon::operators::operator |(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 281–286

```
282 Возвращает polygon_90_set_view<geometry_type_1, geometry_type_2, boolean_op::BinaryOr> (lvalue, rvalue, polygon_90_set_traits<geometry_type_1>::orient(lvalue), boolean_op::BinaryOr())
```

<a id="sym-1727020"></a>

## boost::polygon::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 296 · function

```
boost::polygon::operators::operator +(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 296–301

```
297 Возвращает polygon_90_set_view<geometry_type_1, geometry_type_2, boolean_op::BinaryOr> (lvalue, rvalue, polygon_90_set_traits<geometry_type_1>::orient(lvalue), boolean_op::BinaryOr())
```

<a id="sym-1727021"></a>

## boost::polygon::operators::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 310 · function

```
boost::polygon::operators::operator *(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 310–315

```
311 Возвращает polygon_90_set_view<geometry_type_1, geometry_type_2, boolean_op::BinaryAnd> (lvalue, rvalue, polygon_90_set_traits<geometry_type_1>::orient(lvalue), boolean_op::BinaryAnd())
```

<a id="sym-1727022"></a>

## boost::polygon::operators::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 324 · function

```
boost::polygon::operators::operator &(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 324–329

```
325 Возвращает polygon_90_set_view<geometry_type_1, geometry_type_2, boolean_op::BinaryAnd> (lvalue, rvalue, polygon_90_set_traits<geometry_type_1>::orient(lvalue), boolean_op::BinaryAnd())
```

<a id="sym-1727023"></a>

## boost::polygon::operators::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 338 · function

```
boost::polygon::operators::operator ^(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 338–343

```
339 Возвращает polygon_90_set_view<geometry_type_1, geometry_type_2, boolean_op::BinaryXor> (lvalue, rvalue, polygon_90_set_traits<geometry_type_1>::orient(lvalue), boolean_op::BinaryXor())
```

<a id="sym-1727024"></a>

## boost::polygon::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 352 · function

```
boost::polygon::operators::operator -(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 352–357

```
353 Возвращает polygon_90_set_view<geometry_type_1, geometry_type_2, boolean_op::BinaryNot> (lvalue, rvalue, polygon_90_set_traits<geometry_type_1>::orient(lvalue), boolean_op::BinaryNot())
```

<a id="sym-1727025"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 364 · function

```
enable_if<typename gtl_and<y_ps90_pe,typename is_polygon_90_set_type<geometry_type_2>::type>::type,polygon_90_set_data<coordinate_type_1>>::type & boost::polygon::operators::operator +=(polygon_90_set_data<coordinate_type_1> & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 364–368

```
365 Вызывает lvalue.insert(polygon_90_set_traits<geometry_type_2>::begin(rvalue), polygon_90_set_traits<geometry_type_2>::end(rvalue), polygon_90_set_traits<geometry_type_2>::orient(rvalue))
367 Возвращает lvalue
```

<a id="sym-1727026"></a>

## boost::polygon::operators::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 375 · function

```
enable_if<typename gtl_and<y_ps90_be,typename is_polygon_90_set_type<geometry_type_2>::type>::type,polygon_90_set_data<coordinate_type_1>>::type & boost::polygon::operators::operator |=(polygon_90_set_data<coordinate_type_1> & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 375–377

```
376 Возвращает lvalue += rvalue
```

<a id="sym-1727027"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 386 · function

```
boost::polygon::operators::operator +=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 386–388

```
387 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, boolean_op::BinaryOr>(lvalue, rvalue)
```

<a id="sym-1727028"></a>

## boost::polygon::operators::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 396 · function

```
boost::polygon::operators::operator |=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 396–398

```
397 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, boolean_op::BinaryOr>(lvalue, rvalue)
```

<a id="sym-1727029"></a>

## boost::polygon::operators::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 406 · function

```
boost::polygon::operators::operator *=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 406–408

```
407 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, boolean_op::BinaryAnd>(lvalue, rvalue)
```

<a id="sym-1727030"></a>

## boost::polygon::operators::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 416 · function

```
boost::polygon::operators::operator &=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 416–418

```
417 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, boolean_op::BinaryAnd>(lvalue, rvalue)
```

<a id="sym-1727031"></a>

## boost::polygon::operators::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 426 · function

```
boost::polygon::operators::operator ^=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 426–428

```
427 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, boolean_op::BinaryXor>(lvalue, rvalue)
```

<a id="sym-1727032"></a>

## boost::polygon::operators::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 436 · function

```
boost::polygon::operators::operator -=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 436–438

```
437 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, boolean_op::BinaryNot>(lvalue, rvalue)
```

<a id="sym-1727033"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 447 · function

```
boost::polygon::operators::operator +=(geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

Возвращает результат resize с аргументами lvalue, rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–449

```
448 Возвращает resize(lvalue, rvalue)
```

<a id="sym-1727034"></a>

## boost::polygon::operators::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 458 · function

```
boost::polygon::operators::operator -=(geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

Возвращает результат resize с аргументами lvalue, -rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–460

```
459 Возвращает resize(lvalue, -rvalue)
```

<a id="sym-1727035"></a>

## boost::polygon::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 469 · function

```
boost::polygon::operators::operator +(const geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

AST · строки 469–473

```
470 Объявляет — geometry_type_1 retval(lvalue);
471 Обновляет retval операцией += с rvalue
472 Возвращает retval
```

<a id="sym-1727036"></a>

## boost::polygon::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 482 · function

```
boost::polygon::operators::operator -(const geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

AST · строки 482–486

```
483 Объявляет — geometry_type_1 retval(lvalue);
484 Обновляет retval операцией -= с rvalue
485 Возвращает retval
```

<a id="sym-1727037"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 32 · function

```
boost::polygon::touch_90_operation::TouchScanEvent::iterator::iterator()
```

AST · строки 32–32

```
32 Инициализирует — : itr_(), ivlIds_(), incremented_(false)
32 Пустое тело функции.
```

<a id="sym-1727038"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 33 · function

```
boost::polygon::touch_90_operation::TouchScanEvent::iterator::iterator(typename EventData::const_iterator itr,Unit prevPos,Unit curPos,const std::set<int> & ivlIds)
```

AST · строки 33–37

```
34 Инициализирует — : itr_(itr), ivlIds_(), incremented_(false)
35 Записывает в ivlIds_.second значение ivlIds
36 Записывает в ivlIds_.first значение Interval(prevPos, curPos)
```

<a id="sym-1727039"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 38 · function

```
boost::polygon::touch_90_operation::TouchScanEvent::iterator::iterator(const iterator & that)
```

AST · строки 38–38

```
38 Инициализирует — : itr_(), ivlIds_(), incremented_(false)
38 Записывает в (*this) значение that
```

<a id="sym-1727040"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 39 · function

```
iterator & boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator =(const iterator & that)
```

Границы Ctags · строки 39–45

```
40 Записывает в itr_ значение that.itr_
41 Записывает в ivlIds_.first значение that.ivlIds_.first
42 Записывает в ivlIds_.second значение that.ivlIds_.second
43 Записывает в incremented_ значение that.incremented_
44 Возвращает *this
```

<a id="sym-1727041"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 46 · function

```
bool boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator ==(const iterator & that)
```

Результат определяет оператор == для левого операнда itr_ и правого операнда that.itr_.

AST · строки 46–46

```
46 Возвращает itr_ == that.itr_
```

<a id="sym-1727042"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 47 · function

```
bool boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator !=(const iterator & that)
```

Результат определяет оператор != для левого операнда itr_ и правого операнда that.itr_.

AST · строки 47–47

```
47 Возвращает itr_ != that.itr_
```

<a id="sym-1727043"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 48 · function

```
iterator & boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator ++()
```

Границы Ctags · строки 48–74

```
55 Цикл — for(std::set<int>::const_iterator itr = (*itr_).second.begin(); itr != (*itr_).second.end(); ++itr)
58   Объявляет — std::set<int>::iterator lb = ivlIds_.second.find(*itr);
59   Если (lb != ivlIds_.second.end())
60     Вызывает ivlIds_.second.erase(lb)
61   Иначе
62     Вызывает ivlIds_.second.insert(*itr)
70 Операция — ++itr_
72 Записывает в incremented_ значение true
73 Возвращает *this
```

<a id="sym-1727044"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 75 · function

```
const iterator boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator ++(int)
```

AST · строки 75–79

```
76 Объявляет — iterator tmpItr(*this);
77 Операция — ++(*this)
78 Возвращает tmpItr
```

<a id="sym-1727045"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 80 · function

```
std::pair<Interval,std::set<int>> & boost::polygon::touch_90_operation::TouchScanEvent::iterator::operator *()
```

Границы Ctags · строки 80–86

```
81 Если (incremented_)
81   Записывает в ivlIds_.first значение Interval(ivlIds_.first.get(HIGH), itr_->first)
82 Записывает в incremented_ значение false
83 Если (ivlIds_.second.empty())
83   Операция — (++(*this))
84 Если (incremented_)
84   Записывает в ivlIds_.first значение Interval(ivlIds_.first.get(HIGH), itr_->first)
85 Записывает в incremented_ значение false
86 Возвращает ivlIds_
```

<a id="sym-1727046"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::TouchScanEvent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 89 · function

```
boost::polygon::touch_90_operation::TouchScanEvent::TouchScanEvent()
```

AST · строки 89–89

```
89 Инициализирует — : eventData_()
89 Пустое тело функции.
```

<a id="sym-1727047"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::TouchScanEvent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 91 · function

```
boost::polygon::touch_90_operation::TouchScanEvent::TouchScanEvent(iT begin,iT end)
```

AST · строки 91–95

```
91 Инициализирует — : eventData_()
92 Цикл — for( ; begin != end; ++begin)
93   Вызывает insert(*begin)
```

<a id="sym-1727048"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::TouchScanEvent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 96 · function

```
boost::polygon::touch_90_operation::TouchScanEvent::TouchScanEvent(const TouchScanEvent & that)
```

AST · строки 96–96

```
96 Инициализирует — : eventData_(that.eventData_)
96 Пустое тело функции.
```

<a id="sym-1727049"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 97 · function

```
TouchScanEvent & boost::polygon::touch_90_operation::TouchScanEvent::operator =(const TouchScanEvent & that)
```

Границы Ctags · строки 97–100

```
98 Записывает в eventData_ значение that.eventData_
99 Возвращает *this
```

<a id="sym-1727050"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 103 · function

```
void boost::polygon::touch_90_operation::TouchScanEvent::insert(const std::pair<Interval,int> & intervalId)
```

AST · строки 103–106

```
104 Вызывает insert(intervalId.first.low(), intervalId.second)
105 Вызывает insert(intervalId.first.high(), intervalId.second)
```

<a id="sym-1727051"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 109 · function

```
void boost::polygon::touch_90_operation::TouchScanEvent::insert(Unit pos,int id)
```

AST · строки 109–123

```
110 Объявляет — typename EventData::iterator lb = eventData_.lower_bound(pos);
111 Если (lb != eventData_.end() && lb->first == pos)
112   Операция — std::set<int>& mr (lb->second)
113   Объявляет — std::set<int>::iterator mri = mr.find(id);
114   Если (mri == mr.end())
115     Вызывает mr.insert(id)
116   Иначе
117     Вызывает mr.erase(id)
119 Иначе
120   Записывает в lb значение eventData_.insert(lb, std::pair<Unit, std::set<int> >(pos, std::set<int>()))
121   Вызывает (*lb).second.insert(id)
```

<a id="sym-1727052"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 126 · function

```
void boost::polygon::touch_90_operation::TouchScanEvent::insert(const TouchScanEvent & that)
```

AST · строки 126–131

```
127 Объявляет — typename EventData::const_iterator itr;
128 Цикл — for(itr = that.eventData_.begin(); itr != that.eventData_.end(); ++itr)
129   Вызывает eventData_[(*itr).first].insert(itr->second.begin(), itr->second.end())
```

<a id="sym-1727053"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 134 · function

```
iterator boost::polygon::touch_90_operation::TouchScanEvent::begin() const
```

AST · строки 134–142

```
136 Если (eventData_.empty())
136   Возвращает end()
137 Объявляет — typename EventData::const_iterator itr = eventData_.begin();
138 Объявляет — Unit pos = itr->first;
139 Объявляет — const std::set<int>& idr = itr->second;
140 Операция — ++itr
141 Возвращает iterator(itr, pos, itr->first, idr)
```

<a id="sym-1727054"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 145 · function

```
iterator boost::polygon::touch_90_operation::TouchScanEvent::end() const
```

AST · строки 145–145

```
145 Возвращает iterator(eventData_.end(), 0, 0, std::set<int>())
```

<a id="sym-1727055"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 147 · function

```
void boost::polygon::touch_90_operation::TouchScanEvent::clear()
```

Передаёт управление eventData_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает eventData_.clear()
```

<a id="sym-1727056"></a>

## boost::polygon::touch_90_operation::TouchScanEvent::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 149 · function

```
Interval boost::polygon::touch_90_operation::TouchScanEvent::extents() const
```

AST · строки 149–152

```
150 Если (eventData_.empty())
150   Возвращает Interval()
151 Возвращает Interval((*(eventData_.begin())).first, (*(eventData_.rbegin())).first)
```

<a id="sym-1727057"></a>

## boost::polygon::touch_90_operation::TouchOp::TouchOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 167 · function

```
boost::polygon::touch_90_operation::TouchOp::TouchOp()
```

AST · строки 167–167

```
167 Инициализирует — : scanData_(), nextItr_()
167 Записывает в nextItr_ значение scanData_.end()
```

<a id="sym-1727058"></a>

## boost::polygon::touch_90_operation::TouchOp::TouchOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 168 · function

```
boost::polygon::touch_90_operation::TouchOp::TouchOp(const TouchOp & that)
```

AST · строки 168–168

```
168 Инициализирует — : scanData_(that.scanData_), nextItr_()
168 Записывает в nextItr_ значение scanData_.begin()
```

<a id="sym-1727059"></a>

## boost::polygon::touch_90_operation::TouchOp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 169 · prototype

```
TouchOp & boost::polygon::touch_90_operation::TouchOp::operator =(const TouchOp & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727060"></a>

## boost::polygon::touch_90_operation::TouchOp::advanceScan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 172 · function

```
void boost::polygon::touch_90_operation::TouchOp::advanceScan()
```

AST · строки 172–172

```
172 Записывает в nextItr_ значение scanData_.begin()
```

<a id="sym-1727061"></a>

## boost::polygon::touch_90_operation::TouchOp::processInterval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 178 · function

```
void boost::polygon::touch_90_operation::TouchOp::processInterval(graphT & outputContainer,Interval ivl,const std::set<int> & ids,bool leadingEdge)
```

AST · строки 178–270

```
180 Объявляет — typename ScanData::iterator lowItr = lookup_(ivl.low());
181 Объявляет — typename ScanData::iterator highItr = lookup_(ivl.high());
187 Если (lowItr == scanData_.end())
189   Записывает в lowItr значение insert_(ivl.low(), ids)
190   Вызывает evaluateBorder_(outputContainer, ids, ids)
191   Записывает в highItr значение insert_(ivl.high(), std::set<int>())
192   Завершает вызов без значения
195 Если (highItr == scanData_.end() || (*highItr).first > ivl.high())
198   Объявляет — std::set<int> value = std::set<int>();
199   Если (highItr != scanData_.begin())
200     Операция — --highItr
203     Записывает в value значение highItr->second
205   Записывает в nextItr_ значение highItr
206   Записывает в highItr значение insert_(ivl.high(), value)
207 Иначе
210   Если (leadingEdge)
210     Вызывает evaluateBorder_(outputContainer, highItr->second, ids)
213 Если (lowItr->first > ivl.low())
215   Если (lowItr != scanData_.begin())
217     Операция — --lowItr
218     Записывает в nextItr_ значение lowItr
220     Записывает в lowItr значение insert_(ivl.low(), lowItr->second)
221   Иначе
223     Записывает в nextItr_ значение lowItr
224     Записывает в lowItr значение insert_(ivl.low(), std::set<int>())
226 Иначе
229   Объявляет — typename ScanData::iterator nextLowerItr = lowItr;
230   Если (leadingEdge && nextLowerItr != scanData_.begin())
231     Операция — --nextLowerItr
232     Вызывает evaluateBorder_(outputContainer, nextLowerItr->second, ids)
238 Цикл — for(typename ScanData::iterator itr = lowItr; itr != highItr; )
241   Объявляет — std::set<int>& beforeIds = itr->second;
242   Операция — ++itr
243   Вызывает evaluateInterval_(outputContainer, beforeIds, ids, leadingEdge)
247 Если (lowItr != scanData_.begin())
249   Объявляет — typename ScanData::iterator belowLowItr = lowItr;
250   Операция — --belowLowItr
251   Если (belowLowItr->second == lowItr->second)
253     Вызывает scanData_.erase(lowItr)
257 Если (highItr != scanData_.begin())
259   Объявляет — typename ScanData::iterator beforeHighItr = highItr;
260   Операция — --beforeHighItr
261   Если (beforeHighItr->second == highItr->second)
263     Вызывает scanData_.erase(highItr)
264     Записывает в highItr значение beforeHighItr
265     Операция — ++highItr
269 Записывает в nextItr_ значение highItr
```

<a id="sym-1727062"></a>

## boost::polygon::touch_90_operation::TouchOp::lookup_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 284 · function

```
ScanData::iterator boost::polygon::touch_90_operation::TouchOp::lookup_(Unit pos)
```

AST · строки 284–289

```
285 Если (nextItr_ != scanData_.end() && nextItr_->first >= pos)
286   Возвращает nextItr_
288 Возвращает nextItr_ = scanData_.lower_bound(pos)
```

<a id="sym-1727063"></a>

## boost::polygon::touch_90_operation::TouchOp::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 291 · function

```
ScanData::iterator boost::polygon::touch_90_operation::TouchOp::insert_(Unit pos,const std::set<int> & ids)
```

AST · строки 291–294

```
293 Возвращает nextItr_ = scanData_.insert(nextItr_, std::pair<Unit, std::set<int> >(pos, ids))
```

<a id="sym-1727064"></a>

## boost::polygon::touch_90_operation::TouchOp::evaluateInterval_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 297 · function

```
void boost::polygon::touch_90_operation::TouchOp::evaluateInterval_(graphT & outputContainer,std::set<int> & ids,const std::set<int> & changingIds,bool leadingEdge)
```

AST · строки 297–303

```
299 Цикл — for(std::set<int>::const_iterator ciditr = changingIds.begin(); ciditr != changingIds.end(); ++ciditr)
301   Вызывает evaluateId_(outputContainer, ids, *ciditr, leadingEdge)
```

<a id="sym-1727065"></a>

## boost::polygon::touch_90_operation::TouchOp::evaluateBorder_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 305 · function

```
void boost::polygon::touch_90_operation::TouchOp::evaluateBorder_(graphT & outputContainer,const std::set<int> & ids,const std::set<int> & changingIds)
```

AST · строки 305–310

```
306 Цикл — for(std::set<int>::const_iterator ciditr = changingIds.begin(); ciditr != changingIds.end(); ++ciditr)
308   Вызывает evaluateBorderId_(outputContainer, ids, *ciditr)
```

<a id="sym-1727066"></a>

## boost::polygon::touch_90_operation::TouchOp::evaluateBorderId_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 312 · function

```
void boost::polygon::touch_90_operation::TouchOp::evaluateBorderId_(graphT & outputContainer,const std::set<int> & ids,int changingId)
```

AST · строки 312–320

```
313 Цикл — for(std::set<int>::const_iterator scanItr = ids.begin(); scanItr != ids.end(); ++scanItr)
315   Если (changingId != *scanItr)
316     Вызывает outputContainer[changingId].insert(*scanItr)
317     Вызывает outputContainer[*scanItr].insert(changingId)
```

<a id="sym-1727067"></a>

## boost::polygon::touch_90_operation::TouchOp::evaluateId_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 322 · function

```
void boost::polygon::touch_90_operation::TouchOp::evaluateId_(graphT & outputContainer,std::set<int> & ids,int changingId,bool leadingEdge)
```

AST · строки 322–347

```
327 Объявляет — std::set<int>::iterator lb = ids.lower_bound(changingId);
328 Если (lb == ids.end() || (*lb) != changingId)
329   Если (leadingEdge)
332     Цикл — for(std::set<int>::iterator scanItr = ids.begin(); scanItr != ids.end(); ++scanItr)
334       Если (changingId != *scanItr)
335         Вызывает outputContainer[changingId].insert(*scanItr)
336         Вызывает outputContainer[*scanItr].insert(changingId)
339     Вызывает ids.insert(changingId)
341 Иначе
342   Если (!leadingEdge)
344     Вызывает ids.erase(lb)
```

<a id="sym-1727068"></a>

## boost::polygon::touch_90_operation::processEvent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 351 · function

```
void boost::polygon::touch_90_operation::processEvent(graphT & outputContainer,TouchOp & op,const TouchScanEvent & data,bool leadingEdge)
```

AST · строки 351–356

```
352 Цикл — for(typename TouchScanEvent::iterator itr = data.begin(); itr != data.end(); ++itr)
354   Вызывает op.processInterval(outputContainer, (*itr).first, (*itr).second, leadingEdge)
```

<a id="sym-1727069"></a>

## boost::polygon::touch_90_operation::performTouch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 359 · function

```
void boost::polygon::touch_90_operation::performTouch(graphT & outputContainer,const TouchSetData & data)
```

AST · строки 359–382

```
360 Объявляет — typename std::map<Unit, TouchScanEvent>::const_iterator leftItr = data.first.begin();
361 Объявляет — typename std::map<Unit, TouchScanEvent>::const_iterator rightItr = data.second.begin();
362 Объявляет — typename std::map<Unit, TouchScanEvent>::const_iterator leftEnd = data.first.end();
363 Объявляет — typename std::map<Unit, TouchScanEvent>::const_iterator rightEnd = data.second.end();
364 Объявляет — TouchOp op;
365 Цикл с условием — while(leftItr != leftEnd || rightItr != rightEnd)
367   Вызывает op.advanceScan()
369   Если (leftItr != leftEnd && rightItr != rightEnd && leftItr->first <= rightItr->first)
373     Вызывает processEvent(outputContainer, op, leftItr->second, true)
374     Операция — ++leftItr
375   Иначе
378     Вызывает processEvent(outputContainer, op, rightItr->second, false)
379     Операция — ++rightItr
```

<a id="sym-1727070"></a>

## boost::polygon::touch_90_operation::populateTouchSetData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 385 · function

```
void boost::polygon::touch_90_operation::populateTouchSetData(TouchSetData & data,iT beginData,iT endData,int id)
```

AST · строки 385–409

```
386 Объявляет — Unit prevPos = ((std::numeric_limits<Unit>::max)());
387 Объявляет — Unit prevY = prevPos;
388 Объявляет — int count = 0;
389 Цикл — for(iT itr = beginData; itr != endData; ++itr)
390   Объявляет — Unit pos = (*itr).first;
391   Если (pos != prevPos)
392     Записывает в prevPos значение pos
393     Записывает в prevY значение (*itr).second.first
394     Записывает в count значение (*itr).second.second
395     Переходит к следующей итерации — continue;
397   Объявляет — Unit y = (*itr).second.first;
398   Если (count != 0 && y != prevY)
399     Объявляет — std::pair<Interval, int> element(Interval(prevY, y), id);
400     Если (count > 0)
401       Вызывает data.first[pos].insert(element)
402     Иначе
403       Вызывает data.second[pos].insert(element)
406   Записывает в prevY значение y
407   Обновляет count операцией += с (*itr).second.second
```

<a id="sym-1727071"></a>

## boost::polygon::touch_90_operation::populateTouchSetData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_touch.hpp, строка 411 · function

```
void boost::polygon::touch_90_operation::populateTouchSetData(TouchSetData & data,const std::vector<std::pair<Unit,std::pair<Unit,int>>> & inputData,int id)
```

AST · строки 411–413

```
412 Вызывает populateTouchSetData(data, inputData.begin(), inputData.end(), id)
```

<a id="sym-1727072"></a>

## boost::polygon::scanline_base::less_point::less_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 30 · function

```
boost::polygon::scanline_base::less_point::less_point()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1727073"></a>

## boost::polygon::scanline_base::less_point::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 31 · function

```
bool boost::polygon::scanline_base::less_point::operator () (const Point & pt1,const Point & pt2) const
```

AST · строки 31–37

```
32 Если (pt1.get(HORIZONTAL) < pt2.get(HORIZONTAL))
32   Возвращает true
33 Если (pt1.get(HORIZONTAL) == pt2.get(HORIZONTAL))
34   Если (pt1.get(VERTICAL) < pt2.get(VERTICAL))
34     Возвращает true
36 Возвращает false
```

<a id="sym-1727074"></a>

## boost::polygon::scanline_base::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 40 · function

```
bool boost::polygon::scanline_base::between(Point pt,Point pt1,Point pt2)
```

AST · строки 40–45

```
41 Объявляет — less_point lp;
42 Если (lp(pt1, pt2))
43   Возвращает lp(pt, pt2) && lp(pt1, pt)
44 Возвращает lp(pt, pt1) && lp(pt2, pt)
```

<a id="sym-1727075"></a>

## boost::polygon::scanline_base::compute_intercept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 48 · function

```
Unit boost::polygon::scanline_base::compute_intercept(const area_type & dy2,const area_type & dx1,const area_type & dx2)
```

AST · строки 48–56

```
53 Объявляет — area_type dx1_q = dx1 / dx2;
54 Объявляет — area_type dx1_r = dx1 % dx2;
55 Возвращает dx1_q * dy2 + (dy2 * dx1_r)/dx2
```

<a id="sym-1727076"></a>

## boost::polygon::scanline_base::equal_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 59 · function

```
bool boost::polygon::scanline_base::equal_slope(area_type dx1,area_type dy1,area_type dx2,area_type dy2)
```

AST · строки 59–70

```
60 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type unsigned_product_type;
61 Объявляет — unsigned_product_type cross_1 = (unsigned_product_type)(dx2 < 0 ? -dx2 :dx2) * (unsigned_product_type)(dy1 < 0 ? -dy1 : dy1);
62 Объявляет — unsigned_product_type cross_2 = (unsigned_product_type)(dx1 < 0 ? -dx1 :dx1) * (unsigned_product_type)(dy2 < 0 ? -dy2 : dy2);
63 Объявляет — int dx1_sign = dx1 < 0 ? -1 : 1;
64 Объявляет — int dx2_sign = dx2 < 0 ? -1 : 1;
65 Объявляет — int dy1_sign = dy1 < 0 ? -1 : 1;
66 Объявляет — int dy2_sign = dy2 < 0 ? -1 : 1;
67 Объявляет — int cross_1_sign = dx2_sign * dy1_sign;
68 Объявляет — int cross_2_sign = dx1_sign * dy2_sign;
69 Возвращает cross_1 == cross_2 && (cross_1_sign == cross_2_sign || cross_1 == 0)
```

<a id="sym-1727077"></a>

## boost::polygon::scanline_base::equal_slope_hp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 73 · function

```
bool boost::polygon::scanline_base::equal_slope_hp(const T & dx1,const T & dy1,const T & dx2,const T & dy2)
```

AST · строки 73–75

```
74 Возвращает dx1 * dy2 == dx2 * dy1
```

<a id="sym-1727078"></a>

## boost::polygon::scanline_base::equal_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 77 · function

```
bool boost::polygon::scanline_base::equal_slope(const Unit & x,const Unit & y,const Point & pt1,const Point & pt2)
```

AST · строки 77–86

```
79 Объявляет — const Point* pts[2] = {&pt1, &pt2};
80 Операция — typedef typename coordinate_traits<Unit>::manhattan_area_type at;
81 Объявляет — at dy2 = (at)pts[1]->get(VERTICAL) - (at)y;
82 Объявляет — at dy1 = (at)pts[0]->get(VERTICAL) - (at)y;
83 Объявляет — at dx2 = (at)pts[1]->get(HORIZONTAL) - (at)x;
84 Объявляет — at dx1 = (at)pts[0]->get(HORIZONTAL) - (at)x;
85 Возвращает equal_slope(dx1, dy1, dx2, dy2)
```

<a id="sym-1727079"></a>

## boost::polygon::scanline_base::less_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 89 · function

```
bool boost::polygon::scanline_base::less_slope(area_type dx1,area_type dy1,area_type dx2,area_type dy2)
```

AST · строки 89–118

```
91 Если (dx1 < 0)
92   Обновляет dy1 операцией *= с -1
93   Обновляет dx1 операцией *= с -1
94 Иначе
94   Если (dx1 == 0)
96     Возвращает false
98 Если (dx2 < 0)
99   Обновляет dy2 операцией *= с -1
100   Обновляет dx2 операцией *= с -1
101 Иначе
101   Если (dx2 == 0)
103     Возвращает dx1 != 0
105 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type unsigned_product_type;
106 Объявляет — unsigned_product_type cross_1 = (unsigned_product_type)(dx2 < 0 ? -dx2 :dx2) * (unsigned_product_type)(dy1 < 0 ? -dy1 : dy1);
107 Объявляет — unsigned_product_type cross_2 = (unsigned_product_type)(dx1 < 0 ? -dx1 :dx1) * (unsigned_product_type)(dy2 < 0 ? -dy2 : dy2);
108 Объявляет — int dx1_sign = dx1 < 0 ? -1 : 1;
109 Объявляет — int dx2_sign = dx2 < 0 ? -1 : 1;
110 Объявляет — int dy1_sign = dy1 < 0 ? -1 : 1;
111 Объявляет — int dy2_sign = dy2 < 0 ? -1 : 1;
112 Объявляет — int cross_1_sign = dx2_sign * dy1_sign;
113 Объявляет — int cross_2_sign = dx1_sign * dy2_sign;
114 Если (cross_1_sign < cross_2_sign)
114   Возвращает true
115 Если (cross_2_sign < cross_1_sign)
115   Возвращает false
116 Если (cross_1_sign == -1)
116   Возвращает cross_2 < cross_1
117 Возвращает cross_1 < cross_2
```

<a id="sym-1727080"></a>

## boost::polygon::scanline_base::less_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 120 · function

```
bool boost::polygon::scanline_base::less_slope(const Unit & x,const Unit & y,const Point & pt1,const Point & pt2)
```

AST · строки 120–130

```
122 Объявляет — const Point* pts[2] = {&pt1, &pt2};
124 Операция — typedef typename coordinate_traits<Unit>::manhattan_area_type at;
125 Объявляет — at dy2 = (at)pts[1]->get(VERTICAL) - (at)y;
126 Объявляет — at dy1 = (at)pts[0]->get(VERTICAL) - (at)y;
127 Объявляет — at dx2 = (at)pts[1]->get(HORIZONTAL) - (at)x;
128 Объявляет — at dx1 = (at)pts[0]->get(HORIZONTAL) - (at)x;
129 Возвращает less_slope(dx1, dy1, dx2, dy2)
```

<a id="sym-1727081"></a>

## boost::polygon::scanline_base::on_above_or_below

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 133 · function

```
int boost::polygon::scanline_base::on_above_or_below(Point pt,const half_edge & he)
```

AST · строки 133–142

```
134 Если (pt == he.first || pt == he.second)
134   Возвращает 0
135 Если (equal_slope(pt.get(HORIZONTAL), pt.get(VERTICAL), he.first, he.second))
135   Возвращает 0
136 Объявляет — bool less_result = less_slope(pt.get(HORIZONTAL), pt.get(VERTICAL), he.first, he.second);
137 Объявляет — int retval = less_result ? -1 : 1;
138 Объявляет — less_point lp;
139 Если (lp(he.second, he.first))
139   Обновляет retval операцией *= с -1
140 Если (!between(pt, he.first, he.second))
140   Обновляет retval операцией *= с -1
141 Возвращает retval
```

<a id="sym-1727082"></a>

## boost::polygon::scanline_base::intersects_grid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 146 · function

```
bool boost::polygon::scanline_base::intersects_grid(Point pt,const half_edge & he)
```

AST · строки 146–177

```
147 Если (pt == he.second)
147   Возвращает true
148 Если (pt == he.first)
148   Возвращает true
149 Объявляет — rectangle_data<Unit> rect1;
150 Вызывает set_points(rect1, he.first, he.second)
151 Если (contains(rect1, pt, true))
152   Если (is_vertical(he) || is_horizontal(he))
152     Возвращает true
153 Иначе
154   Возвращает false
156 Объявляет — Unit x = pt.get(HORIZONTAL);
157 Объявляет — Unit y = pt.get(VERTICAL);
158 Если (equal_slope(x, y, he.first, he.second) && between(pt, he.first, he.second))
159   Возвращает true
160 Объявляет — Point pt01(pt.get(HORIZONTAL), pt.get(VERTICAL) + 1);
161 Объявляет — Point pt10(pt.get(HORIZONTAL) + 1, pt.get(VERTICAL));
162 Объявляет — Point pt11(pt.get(HORIZONTAL) + 1, pt.get(VERTICAL) + 1);
170 Объявляет — half_edge widget1(pt, pt11);
172 Если (intersects(widget1, he) && on_above_or_below(pt11, he))
172   Возвращает true
173 Объявляет — half_edge widget2(pt01, pt10);
175 Если (intersects(widget2, he) && on_above_or_below(pt01, he) && on_above_or_below(pt10, he))
175   Возвращает true
176 Возвращает false
```

<a id="sym-1727083"></a>

## boost::polygon::scanline_base::evalAtXforYlazy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 179 · function

```
Unit boost::polygon::scanline_base::evalAtXforYlazy(Unit xIn,Point pt,Point other_pt)
```

AST · строки 179–201

```
180 Объявляет — long double evalAtXforYret, evalAtXforYxIn, evalAtXforYx1, evalAtXforYy1, evalAtXforYdx1, evalAtXforYdx, evalAtXforYdy, evalAtXforYx2, evalAtXforYy2, evalAtXforY0;
186 Если (pt.y() == other_pt.y())
187   Возвращает pt.y()
188 Записывает в evalAtXforYxIn значение xIn
189 Записывает в evalAtXforYx1 значение pt.get(HORIZONTAL)
190 Записывает в evalAtXforYy1 значение pt.get(VERTICAL)
191 Записывает в evalAtXforYdx1 значение evalAtXforYxIn - evalAtXforYx1
192 Записывает в evalAtXforY0 значение 0
193 Если (evalAtXforYdx1 == evalAtXforY0)
193   Возвращает (Unit)evalAtXforYy1
194 Записывает в evalAtXforYx2 значение other_pt.get(HORIZONTAL)
195 Записывает в evalAtXforYy2 значение other_pt.get(VERTICAL)
197 Записывает в evalAtXforYdx значение evalAtXforYx2 - evalAtXforYx1
198 Записывает в evalAtXforYdy значение evalAtXforYy2 - evalAtXforYy1
199 Записывает в evalAtXforYret значение ((evalAtXforYdx1) * evalAtXforYdy / evalAtXforYdx + evalAtXforYy1)
200 Возвращает (Unit)evalAtXforYret
```

<a id="sym-1727084"></a>

## boost::polygon::scanline_base::evalAtXforY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 203 · function

```
high_precision_type<Unit>::type boost::polygon::scanline_base::evalAtXforY(Unit xIn,Point pt,Point other_pt)
```

AST · строки 203–226

```
204 Объявляет — typename high_precision_type<Unit>::type evalAtXforYret, evalAtXforYxIn, evalAtXforYx1, evalAtXforYy1, evalAtXforYdx1, evalAtXforYdx, evalAtXforYdy, evalAtXforYx2, evalAtXforYy2, evalAtXforY0;
210 Операция — typedef typename high_precision_type<Unit>::type high_precision;
211 Если (pt.y() == other_pt.y())
212   Возвращает (high_precision)pt.y()
213 Записывает в evalAtXforYxIn значение (high_precision)xIn
214 Записывает в evalAtXforYx1 значение pt.get(HORIZONTAL)
215 Записывает в evalAtXforYy1 значение pt.get(VERTICAL)
216 Записывает в evalAtXforYdx1 значение evalAtXforYxIn - evalAtXforYx1
217 Записывает в evalAtXforY0 значение high_precision(0)
218 Если (evalAtXforYdx1 == evalAtXforY0)
218   Возвращает evalAtXforYret = evalAtXforYy1
219 Записывает в evalAtXforYx2 значение (high_precision)other_pt.get(HORIZONTAL)
220 Записывает в evalAtXforYy2 значение (high_precision)other_pt.get(VERTICAL)
222 Записывает в evalAtXforYdx значение evalAtXforYx2 - evalAtXforYx1
223 Записывает в evalAtXforYdy значение evalAtXforYy2 - evalAtXforYy1
224 Записывает в evalAtXforYret значение ((evalAtXforYdx1) * evalAtXforYdy / evalAtXforYdx + evalAtXforYy1)
225 Возвращает evalAtXforYret
```

<a id="sym-1727085"></a>

## boost::polygon::scanline_base::evalAtXforYPack::evalAtXforY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 232 · function

```
const typename high_precision_type<Unit>::type & boost::polygon::scanline_base::evalAtXforYPack::evalAtXforY(Unit xIn,Point pt,Point other_pt)
```

Границы Ctags · строки 232–254

```
236 Операция — typedef typename high_precision_type<Unit>::type high_precision;
237 Если (pt.y() == other_pt.y())
238   Записывает в evalAtXforYret значение (high_precision)pt.y()
239   Возвращает evalAtXforYret
241 Записывает в evalAtXforYxIn значение (high_precision)xIn
242 Записывает в evalAtXforYx1 значение pt.get(HORIZONTAL)
243 Записывает в evalAtXforYy1 значение pt.get(VERTICAL)
244 Записывает в evalAtXforYdx1 значение evalAtXforYxIn - evalAtXforYx1
245 Записывает в evalAtXforY0 значение high_precision(0)
246 Если (evalAtXforYdx1 == evalAtXforY0)
246   Возвращает evalAtXforYret = evalAtXforYy1
247 Записывает в evalAtXforYx2 значение (high_precision)other_pt.get(HORIZONTAL)
248 Записывает в evalAtXforYy2 значение (high_precision)other_pt.get(VERTICAL)
250 Записывает в evalAtXforYdx значение evalAtXforYx2 - evalAtXforYx1
251 Записывает в evalAtXforYdy значение evalAtXforYy2 - evalAtXforYy1
252 Записывает в evalAtXforYret значение ((evalAtXforYdx1) * evalAtXforYdy / evalAtXforYdx + evalAtXforYy1)
253 Возвращает evalAtXforYret
```

<a id="sym-1727086"></a>

## boost::polygon::scanline_base::is_vertical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 257 · function

```
bool boost::polygon::scanline_base::is_vertical(const half_edge & he)
```

AST · строки 257–259

```
258 Возвращает he.first.get(HORIZONTAL) == he.second.get(HORIZONTAL)
```

<a id="sym-1727087"></a>

## boost::polygon::scanline_base::is_horizontal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 261 · function

```
bool boost::polygon::scanline_base::is_horizontal(const half_edge & he)
```

AST · строки 261–263

```
262 Возвращает he.first.get(VERTICAL) == he.second.get(VERTICAL)
```

<a id="sym-1727088"></a>

## boost::polygon::scanline_base::is_45_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 265 · function

```
bool boost::polygon::scanline_base::is_45_degree(const half_edge & he)
```

AST · строки 265–267

```
266 Возвращает euclidean_distance(he.first, he.second, HORIZONTAL) == euclidean_distance(he.first, he.second, VERTICAL)
```

<a id="sym-1727089"></a>

## boost::polygon::scanline_base::less_half_edge::less_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 279 · function

```
boost::polygon::scanline_base::less_half_edge::less_half_edge()
```

AST · строки 279–279

```
279 Инициализирует — : x_(0), justBefore_(0), pack_(0)
279 Пустое тело функции.
```

<a id="sym-1727090"></a>

## boost::polygon::scanline_base::less_half_edge::less_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 280 · function

```
boost::polygon::scanline_base::less_half_edge::less_half_edge(Unit * x,int * justBefore,evalAtXforYPack * packIn)
```

AST · строки 280–280

```
280 Инициализирует — : x_(x), justBefore_(justBefore), pack_(packIn)
280 Пустое тело функции.
```

<a id="sym-1727091"></a>

## boost::polygon::scanline_base::less_half_edge::less_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 281 · function

```
boost::polygon::scanline_base::less_half_edge::less_half_edge(const less_half_edge & that)
```

AST · строки 281–282

```
281 Инициализирует — : x_(that.x_), justBefore_(that.justBefore_), pack_(that.pack_)
282 Пустое тело функции.
```

<a id="sym-1727092"></a>

## boost::polygon::scanline_base::less_half_edge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 283 · function

```
less_half_edge & boost::polygon::scanline_base::less_half_edge::operator =(const less_half_edge & that)
```

Границы Ctags · строки 283–287

```
284 Записывает в x_ значение that.x_
285 Записывает в justBefore_ значение that.justBefore_
286 Записывает в pack_ значение that.pack_
287 Возвращает *this
```

<a id="sym-1727093"></a>

## boost::polygon::scanline_base::less_half_edge::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 288 · function

```
bool boost::polygon::scanline_base::less_half_edge::operator () (const half_edge & elm1,const half_edge & elm2) const
```

AST · строки 288–343

```
289 Если ((std::max)(elm1.first.y(), elm1.second.y()) < (std::min)(elm2.first.y(), elm2.second.y()))
290   Возвращает true
291 Если ((std::min)(elm1.first.y(), elm1.second.y()) > (std::max)(elm2.first.y(), elm2.second.y()))
292   Возвращает false
295 Объявляет — Unit localx = *x_;
296 Объявляет — Unit elm1y = 0;
297 Объявляет — bool elm1_at_x = false;
298 Если (localx == elm1.first.get(HORIZONTAL))
299   Записывает в elm1_at_x значение true
300   Записывает в elm1y значение elm1.first.get(VERTICAL)
301 Иначе
301   Если (localx == elm1.second.get(HORIZONTAL))
302     Записывает в elm1_at_x значение true
303     Записывает в elm1y значение elm1.second.get(VERTICAL)
305 Объявляет — Unit elm2y = 0;
306 Объявляет — bool elm2_at_x = false;
307 Если (localx == elm2.first.get(HORIZONTAL))
308   Записывает в elm2_at_x значение true
309   Записывает в elm2y значение elm2.first.get(VERTICAL)
310 Иначе
310   Если (localx == elm2.second.get(HORIZONTAL))
311     Записывает в elm2_at_x значение true
312     Записывает в elm2y значение elm2.second.get(VERTICAL)
314 Объявляет — bool retval = false;
315 Если (!(elm1_at_x && elm2_at_x))
318   Объявляет — int pt1_oab = on_above_or_below(elm1.first, half_edge(elm2.first, elm2.second));
319   Объявляет — int pt2_oab = on_above_or_below(elm1.second, half_edge(elm2.first, elm2.second));
320   Если (pt1_oab == pt2_oab)
321     Если (pt1_oab == -1)
322       Записывает в retval значение true
323   Иначе
325     Объявляет — int pt3_oab = on_above_or_below(elm2.first, half_edge(elm1.first, elm1.second));
326     Если (pt3_oab == 1)
327       Записывает в retval значение true
329 Иначе
330   Если (elm1y < elm2y)
331     Записывает в retval значение true
332   Иначе
332     Если (elm1y == elm2y)
333       Если (elm1 == elm2)
334         Возвращает false
335       Записывает в retval значение less_slope(elm1.second.get(HORIZONTAL) - elm1.first.get(HORIZONTAL), elm1.second.get(VERTICAL) - elm1.first.get(VERTICAL), elm2.second.get(HORIZONTAL) - elm2.first.get(HORIZONTAL), elm2.second.get(VERTICAL) - elm2.first.get(VERTICAL))
339       Записывает в retval значение ((*justBefore_) != 0) ^ retval
342 Возвращает retval
```

<a id="sym-1727094"></a>

## boost::polygon::scanline_base::unsigned_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 347 · function

```
void boost::polygon::scanline_base::unsigned_add(unsigned_product_type & result,int & result_sign,unsigned_product_type a,int a_sign,unsigned_product_type b,int b_sign)
```

AST · строки 347–386

```
348 Объявляет — int switcher = 0;
349 Если (a_sign < 0)
349   Обновляет switcher операцией += с 1
350 Если (b_sign < 0)
350   Обновляет switcher операцией += с 2
351 Если (a < b)
351   Обновляет switcher операцией += с 4
352 Выбор ветви — switch (switcher)
353   Ветка 0
354     Записывает в result значение a + b
355     Записывает в result_sign значение 1
356     Выходит из ближайшего цикла или switch — break;
357   Ветка 1
358     Записывает в result значение a - b
359     Записывает в result_sign значение -1
360     Выходит из ближайшего цикла или switch — break;
361   Ветка 2
362     Записывает в result значение a - b
363     Записывает в result_sign значение 1
364     Выходит из ближайшего цикла или switch — break;
365   Ветка 3
366     Записывает в result значение a + b
367     Записывает в result_sign значение -1
368     Выходит из ближайшего цикла или switch — break;
369   Ветка 4
370     Записывает в result значение a + b
371     Записывает в result_sign значение 1
372     Выходит из ближайшего цикла или switch — break;
373   Ветка 5
374     Записывает в result значение b - a
375     Записывает в result_sign значение 1
376     Выходит из ближайшего цикла или switch — break;
377   Ветка 6
378     Записывает в result значение b - a
379     Записывает в result_sign значение -1
380     Выходит из ближайшего цикла или switch — break;
381   Ветка 7
382     Записывает в result значение b + a
383     Записывает в result_sign значение -1
384     Выходит из ближайшего цикла или switch — break;
385 Операция — ;
```

<a id="sym-1727095"></a>

## boost::polygon::scanline_base::compute_intersection_pack::compute_lazy_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 391 · function

```
bool boost::polygon::scanline_base::compute_intersection_pack::compute_lazy_intersection(Point & intersection,const half_edge & he1,const half_edge & he2,bool projected=false,bool round_closest=false)
```

AST · строки 391–483

```
393 Объявляет — long double y_high, dx1, dy1, dx2, dy2, x11, x21, y11, y21, x_num, y_num, x_den, y_den, x, y;
394 Операция — typedef rectangle_data<Unit> Rectangle;
395 Объявляет — Rectangle rect1, rect2;
396 Вызывает set_points(rect1, he1.first, he1.second)
397 Вызывает set_points(rect2, he2.first, he2.second)
398 Если (!projected && !::boost::polygon::intersects(rect1, rect2, true))
398   Возвращает false
399 Если (is_vertical(he1))
400   Если (is_vertical(he2))
400     Возвращает false
401   Записывает в y_high значение evalAtXforYlazy(he1.first.get(HORIZONTAL), he2.first, he2.second)
402   Объявляет — Unit y_local = (Unit)y_high;
403   Если (y_high < y_local)
403     Операция — --y_local
404   Если (projected || contains(rect1.get(VERTICAL), y_local, true))
405     Записывает в intersection значение Point(he1.first.get(HORIZONTAL), y_local)
406     Возвращает true
407   Иначе
408     Возвращает false
410 Иначе
410   Если (is_vertical(he2))
411     Записывает в y_high значение evalAtXforYlazy(he2.first.get(HORIZONTAL), he1.first, he1.second)
412     Объявляет — Unit y_local = (Unit)y_high;
413     Если (y_high < y_local)
413       Операция — --y_local
414     Если (projected || contains(rect2.get(VERTICAL), y_local, true))
415       Записывает в intersection значение Point(he2.first.get(HORIZONTAL), y_local)
416       Возвращает true
417     Иначе
418       Возвращает false
422 Записывает в dy2 значение (he2.second.get(VERTICAL)) - (he2.first.get(VERTICAL))
424 Записывает в dy1 значение (he1.second.get(VERTICAL)) - (he1.first.get(VERTICAL))
426 Записывает в dx2 значение (he2.second.get(HORIZONTAL)) - (he2.first.get(HORIZONTAL))
428 Записывает в dx1 значение (he1.second.get(HORIZONTAL)) - (he1.first.get(HORIZONTAL))
430 Если (equal_slope_hp(dx1, dy1, dx2, dy2))
430   Возвращает false
433 Записывает в x11 значение (he1.first.get(HORIZONTAL))
434 Записывает в x21 значение (he2.first.get(HORIZONTAL))
435 Записывает в y11 значение (he1.first.get(VERTICAL))
436 Записывает в y21 значение (he2.first.get(VERTICAL))
439 Записывает в x_num значение (x11 * dy1 * dx2 - x21 * dy2 * dx1 + y21 * dx1 * dx2 - y11 * dx1 * dx2)
440 Записывает в x_den значение (dy1 * dx2 - dy2 * dx1)
441 Записывает в y_num значение (y11 * dx1 * dy2 - y21 * dx2 * dy1 + x21 * dy1 * dy2 - x11 * dy1 * dy2)
442 Записывает в y_den значение (dx1 * dy2 - dx2 * dy1)
443 Записывает в x значение x_num / x_den
444 Записывает в y значение y_num / y_den
449 Если (round_closest)
450   Записывает в x значение x + 0.5
451   Записывает в y значение y + 0.5
453 Объявляет — Unit x_unit = (Unit)(x);
454 Объявляет — Unit y_unit = (Unit)(y);
456 Если (x < x_unit)
456   Операция — --x_unit
457 Если (y < y_unit)
457   Операция — --y_unit
458 Если (is_horizontal(he1))
459   Записывает в y_unit значение he1.first.y()
460 Если (is_horizontal(he2))
461   Записывает в y_unit значение he2.first.y()
467 Объявляет — Point result(x_unit, y_unit);
468 Если (!projected && !contains(rect1, result, true))
468   Возвращает false
469 Если (!projected && !contains(rect2, result, true))
469   Возвращает false
470 Если (projected)
471   Объявляет — rectangle_data<long double> inf_rect(-(long double)(std::numeric_limits<Unit>::max)(), -(long double) (std::numeric_limits<Unit>::max)(), (long double)(std::numeric_limits<Unit>::max)(), (long double) (std::numeric_limits<Unit>::max)() );
475   Если (contains(inf_rect, point_data<long double>(x, y), true))
476     Записывает в intersection значение result
477     Возвращает true
478   Иначе
479     Возвращает false
481 Записывает в intersection значение result
482 Возвращает true
```

<a id="sym-1727096"></a>

## boost::polygon::scanline_base::compute_intersection_pack::compute_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 485 · function

```
bool boost::polygon::scanline_base::compute_intersection_pack::compute_intersection(Point & intersection,const half_edge & he1,const half_edge & he2,bool projected=false,bool round_closest=false)
```

AST · строки 485–500

```
487 Если (!projected && !intersects(he1, he2))
488   Возвращает false
489 Объявляет — bool lazy_success = compute_lazy_intersection(intersection, he1, he2, projected);
490 Если (!projected)
491   Если (lazy_success)
492     Если (intersects_grid(intersection, he1) && intersects_grid(intersection, he2))
494       Возвращает true
496 Иначе
497   Возвращает lazy_success
499 Возвращает compute_exact_intersection(intersection, he1, he2, projected, round_closest)
```

<a id="sym-1727097"></a>

## boost::polygon::scanline_base::compute_intersection_pack::compute_exact_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 502 · function

```
bool boost::polygon::scanline_base::compute_intersection_pack::compute_exact_intersection(Point & intersection,const half_edge & he1,const half_edge & he2,bool projected=false,bool round_closest=false)
```

AST · строки 502–591

```
504 Если (!projected && !intersects(he1, he2))
505   Возвращает false
506 Операция — typedef rectangle_data<Unit> Rectangle;
507 Объявляет — Rectangle rect1, rect2;
508 Вызывает set_points(rect1, he1.first, he1.second)
509 Вызывает set_points(rect2, he2.first, he2.second)
510 Если (!::boost::polygon::intersects(rect1, rect2, true))
510   Возвращает false
511 Если (is_vertical(he1))
512   Если (is_vertical(he2))
512     Возвращает false
513   Записывает в y_high значение evalAtXforY(he1.first.get(HORIZONTAL), he2.first, he2.second)
514   Объявляет — Unit y = convert_high_precision_type<Unit>(y_high);
515   Если (y_high < (high_precision)y)
515     Операция — --y
516   Если (contains(rect1.get(VERTICAL), y, true))
517     Записывает в intersection значение Point(he1.first.get(HORIZONTAL), y)
518     Возвращает true
519   Иначе
520     Возвращает false
522 Иначе
522   Если (is_vertical(he2))
523     Записывает в y_high значение evalAtXforY(he2.first.get(HORIZONTAL), he1.first, he1.second)
524     Объявляет — Unit y = convert_high_precision_type<Unit>(y_high);
525     Если (y_high < (high_precision)y)
525       Операция — --y
526     Если (contains(rect2.get(VERTICAL), y, true))
527       Записывает в intersection значение Point(he2.first.get(HORIZONTAL), y)
528       Возвращает true
529     Иначе
530       Возвращает false
534 Записывает в dy2 значение (high_precision)(he2.second.get(VERTICAL)) - (high_precision)(he2.first.get(VERTICAL))
536 Записывает в dy1 значение (high_precision)(he1.second.get(VERTICAL)) - (high_precision)(he1.first.get(VERTICAL))
538 Записывает в dx2 значение (high_precision)(he2.second.get(HORIZONTAL)) - (high_precision)(he2.first.get(HORIZONTAL))
540 Записывает в dx1 значение (high_precision)(he1.second.get(HORIZONTAL)) - (high_precision)(he1.first.get(HORIZONTAL))
542 Если (equal_slope_hp(dx1, dy1, dx2, dy2))
542   Возвращает false
545 Записывает в x11 значение (high_precision)(he1.first.get(HORIZONTAL))
546 Записывает в x21 значение (high_precision)(he2.first.get(HORIZONTAL))
547 Записывает в y11 значение (high_precision)(he1.first.get(VERTICAL))
548 Записывает в y21 значение (high_precision)(he2.first.get(VERTICAL))
551 Записывает в x_num значение (x11 * dy1 * dx2 - x21 * dy2 * dx1 + y21 * dx1 * dx2 - y11 * dx1 * dx2)
552 Записывает в x_den значение (dy1 * dx2 - dy2 * dx1)
553 Записывает в y_num значение (y11 * dx1 * dy2 - y21 * dx2 * dy1 + x21 * dy1 * dy2 - x11 * dy1 * dy2)
554 Записывает в y_den значение (dx1 * dy2 - dx2 * dy1)
555 Записывает в x значение x_num / x_den
556 Записывает в y значение y_num / y_den
562 Если (round_closest)
563   Записывает в x значение x + (high_precision)0.5
564   Записывает в y значение y + (high_precision)0.5
566 Объявляет — Unit x_unit = convert_high_precision_type<Unit>(x);
567 Объявляет — Unit y_unit = convert_high_precision_type<Unit>(y);
569 Если (x < (high_precision)x_unit)
569   Операция — --x_unit
570 Если (y < (high_precision)y_unit)
570   Операция — --y_unit
571 Если (is_horizontal(he1))
572   Записывает в y_unit значение he1.first.y()
573 Если (is_horizontal(he2))
574   Записывает в y_unit значение he2.first.y()
580 Объявляет — Point result(x_unit, y_unit);
581 Если (!contains(rect1, result, true))
581   Возвращает false
582 Если (!contains(rect2, result, true))
582   Возвращает false
583 Если (projected)
584   Объявляет — high_precision b1 = (high_precision) (std::numeric_limits<Unit>::min)();
585   Объявляет — high_precision b2 = (high_precision) (std::numeric_limits<Unit>::max)();
586   Если (x > b2 || y > b2 || x < b1 || y < b1)
587     Возвращает false
589 Записывает в intersection значение result
590 Возвращает true
```

<a id="sym-1727098"></a>

## boost::polygon::scanline_base::compute_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 594 · function

```
bool boost::polygon::scanline_base::compute_intersection(Point & intersection,const half_edge & he1,const half_edge & he2)
```

AST · строки 594–670

```
595 Операция — typedef typename high_precision_type<Unit>::type high_precision;
596 Операция — typedef rectangle_data<Unit> Rectangle;
597 Объявляет — Rectangle rect1, rect2;
598 Вызывает set_points(rect1, he1.first, he1.second)
599 Вызывает set_points(rect2, he2.first, he2.second)
600 Если (!::boost::polygon::intersects(rect1, rect2, true))
600   Возвращает false
601 Если (is_vertical(he1))
602   Если (is_vertical(he2))
602     Возвращает false
603   Объявляет — high_precision y_high = evalAtXforY(he1.first.get(HORIZONTAL), he2.first, he2.second);
604   Объявляет — Unit y = convert_high_precision_type<Unit>(y_high);
605   Если (y_high < (high_precision)y)
605     Операция — --y
606   Если (contains(rect1.get(VERTICAL), y, true))
607     Записывает в intersection значение Point(he1.first.get(HORIZONTAL), y)
608     Возвращает true
609   Иначе
610     Возвращает false
612 Иначе
612   Если (is_vertical(he2))
613     Объявляет — high_precision y_high = evalAtXforY(he2.first.get(HORIZONTAL), he1.first, he1.second);
614     Объявляет — Unit y = convert_high_precision_type<Unit>(y_high);
615     Если (y_high < (high_precision)y)
615       Операция — --y
616     Если (contains(rect2.get(VERTICAL), y, true))
617       Записывает в intersection значение Point(he2.first.get(HORIZONTAL), y)
618       Возвращает true
619     Иначе
620       Возвращает false
624 Объявляет — high_precision dy2 = (high_precision)(he2.second.get(VERTICAL)) - (high_precision)(he2.first.get(VERTICAL));
626 Объявляет — high_precision dy1 = (high_precision)(he1.second.get(VERTICAL)) - (high_precision)(he1.first.get(VERTICAL));
628 Объявляет — high_precision dx2 = (high_precision)(he2.second.get(HORIZONTAL)) - (high_precision)(he2.first.get(HORIZONTAL));
630 Объявляет — high_precision dx1 = (high_precision)(he1.second.get(HORIZONTAL)) - (high_precision)(he1.first.get(HORIZONTAL));
632 Если (equal_slope_hp(dx1, dy1, dx2, dy2))
632   Возвращает false
635 Объявляет — high_precision x11 = (high_precision)(he1.first.get(HORIZONTAL));
636 Объявляет — high_precision x21 = (high_precision)(he2.first.get(HORIZONTAL));
637 Объявляет — high_precision y11 = (high_precision)(he1.first.get(VERTICAL));
638 Объявляет — high_precision y21 = (high_precision)(he2.first.get(VERTICAL));
641 Объявляет — high_precision x_num = (x11 * dy1 * dx2 - x21 * dy2 * dx1 + y21 * dx1 * dx2 - y11 * dx1 * dx2);
642 Объявляет — high_precision x_den = (dy1 * dx2 - dy2 * dx1);
643 Объявляет — high_precision y_num = (y11 * dx1 * dy2 - y21 * dx2 * dy1 + x21 * dy1 * dy2 - x11 * dy1 * dy2);
644 Объявляет — high_precision y_den = (dx1 * dy2 - dx2 * dy1);
645 Объявляет — high_precision x = x_num / x_den;
646 Объявляет — high_precision y = y_num / y_den;
651 Объявляет — Unit x_unit = convert_high_precision_type<Unit>(x);
652 Объявляет — Unit y_unit = convert_high_precision_type<Unit>(y);
654 Если (x < (high_precision)x_unit)
654   Операция — --x_unit
655 Если (y < (high_precision)y_unit)
655   Операция — --y_unit
656 Если (is_horizontal(he1))
657   Записывает в y_unit значение he1.first.y()
658 Если (is_horizontal(he2))
659   Записывает в y_unit значение he2.first.y()
665 Объявляет — Point result(x_unit, y_unit);
666 Если (!contains(rect1, result, true))
666   Возвращает false
667 Если (!contains(rect2, result, true))
667   Возвращает false
668 Записывает в intersection значение result
669 Возвращает true
```

<a id="sym-1727099"></a>

## boost::polygon::scanline_base::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 672 · function

```
bool boost::polygon::scanline_base::intersects(const half_edge & he1,const half_edge & he2)
```

AST · строки 672–729

```
673 Операция — typedef rectangle_data<Unit> Rectangle;
674 Объявляет — Rectangle rect1, rect2;
675 Вызывает set_points(rect1, he1.first, he1.second)
676 Вызывает set_points(rect2, he2.first, he2.second)
677 Если (::boost::polygon::intersects(rect1, rect2, false))
678   Если (he1.first == he2.first)
679     Если (he1.second != he2.second && equal_slope(he1.first.get(HORIZONTAL), he1.first.get(VERTICAL), he1.second, he2.second))
681       Возвращает true
682     Иначе
683       Возвращает false
686   Если (he1.first == he2.second)
687     Если (he1.second != he2.first && equal_slope(he1.first.get(HORIZONTAL), he1.first.get(VERTICAL), he1.second, he2.first))
689       Возвращает true
690     Иначе
691       Возвращает false
694   Если (he1.second == he2.first)
695     Если (he1.first != he2.second && equal_slope(he1.second.get(HORIZONTAL), he1.second.get(VERTICAL), he1.first, he2.second))
697       Возвращает true
698     Иначе
699       Возвращает false
702   Если (he1.second == he2.second)
703     Если (he1.first != he2.first && equal_slope(he1.second.get(HORIZONTAL), he1.second.get(VERTICAL), he1.first, he2.first))
705       Возвращает true
706     Иначе
707       Возвращает false
710   Объявляет — int oab1 = on_above_or_below(he1.first, he2);
711   Если (oab1 == 0 && between(he1.first, he2.first, he2.second))
711     Возвращает true
712   Объявляет — int oab2 = on_above_or_below(he1.second, he2);
713   Если (oab2 == 0 && between(he1.second, he2.first, he2.second))
713     Возвращает true
714   Если (oab1 == oab2 && oab1 != 0)
714     Возвращает false
715   Объявляет — int oab3 = on_above_or_below(he2.first, he1);
716   Если (oab3 == 0 && between(he2.first, he1.first, he1.second))
716     Возвращает true
717   Объявляет — int oab4 = on_above_or_below(he2.second, he1);
718   Если (oab4 == 0 && between(he2.second, he1.first, he1.second))
718     Возвращает true
719   Если (oab3 == oab4)
719     Возвращает false
720   Возвращает true
722 Если (is_vertical(he1) && is_vertical(he2) && he1.first.get(HORIZONTAL) == he2.first.get(HORIZONTAL))
723   Возвращает ::boost::polygon::intersects(rect1.get(VERTICAL), rect2.get(VERTICAL), false) && rect1.get(VERTICAL) != rect2.get(VERTICAL)
725 Если (is_horizontal(he1) && is_horizontal(he2) && he1.first.get(VERTICAL) == he2.first.get(VERTICAL))
726   Возвращает ::boost::polygon::intersects(rect1.get(HORIZONTAL), rect2.get(HORIZONTAL), false) && rect1.get(HORIZONTAL) != rect2.get(HORIZONTAL)
728 Возвращает false
```

<a id="sym-1727100"></a>

## boost::polygon::scanline_base::vertex_half_edge::vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 737 · function

```
boost::polygon::scanline_base::vertex_half_edge::vertex_half_edge()
```

AST · строки 737–737

```
737 Инициализирует — : pt(), other_pt(), count()
737 Пустое тело функции.
```

<a id="sym-1727101"></a>

## boost::polygon::scanline_base::vertex_half_edge::vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 738 · function

```
boost::polygon::scanline_base::vertex_half_edge::vertex_half_edge(const Point & point,const Point & other_point,int countIn)
```

AST · строки 738–738

```
738 Инициализирует — : pt(point), other_pt(other_point), count(countIn)
738 Пустое тело функции.
```

<a id="sym-1727102"></a>

## boost::polygon::scanline_base::vertex_half_edge::vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 739 · function

```
boost::polygon::scanline_base::vertex_half_edge::vertex_half_edge(const vertex_half_edge & vertex)
```

AST · строки 739–739

```
739 Инициализирует — : pt(vertex.pt), other_pt(vertex.other_pt), count(vertex.count)
739 Пустое тело функции.
```

<a id="sym-1727103"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 740 · function

```
vertex_half_edge & boost::polygon::scanline_base::vertex_half_edge::operator =(const vertex_half_edge & vertex)
```

Границы Ctags · строки 740–741

```
741 Записывает в pt значение vertex.pt
741 Записывает в other_pt значение vertex.other_pt
741 Записывает в count значение vertex.count
741 Возвращает *this
```

<a id="sym-1727104"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 742 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::operator ==(const vertex_half_edge & vertex) const
```

AST · строки 742–743

```
743 Возвращает pt == vertex.pt && other_pt == vertex.other_pt && count == vertex.count
```

<a id="sym-1727105"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 744 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::operator !=(const vertex_half_edge & vertex) const
```

AST · строки 744–744

```
744 Возвращает !((*this) == vertex)
```

<a id="sym-1727106"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 745 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::operator <(const vertex_half_edge & vertex) const
```

AST · строки 745–754

```
746 Если (pt.get(HORIZONTAL) < vertex.pt.get(HORIZONTAL))
746   Возвращает true
747 Если (pt.get(HORIZONTAL) == vertex.pt.get(HORIZONTAL))
748   Если (pt.get(VERTICAL) < vertex.pt.get(VERTICAL))
748     Возвращает true
749   Если (pt.get(VERTICAL) == vertex.pt.get(VERTICAL))
749     Возвращает less_slope(pt.get(HORIZONTAL), pt.get(VERTICAL), other_pt, vertex.other_pt)
753 Возвращает false
```

<a id="sym-1727107"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 755 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::operator >(const vertex_half_edge & vertex) const
```

AST · строки 755–755

```
755 Возвращает vertex < (*this)
```

<a id="sym-1727108"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 756 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::operator <=(const vertex_half_edge & vertex) const
```

AST · строки 756–756

```
756 Возвращает !((*this) > vertex)
```

<a id="sym-1727109"></a>

## boost::polygon::scanline_base::vertex_half_edge::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 757 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::operator >=(const vertex_half_edge & vertex) const
```

AST · строки 757–757

```
757 Возвращает !((*this) < vertex)
```

<a id="sym-1727110"></a>

## boost::polygon::scanline_base::vertex_half_edge::evalAtX

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 758 · function

```
high_precision boost::polygon::scanline_base::vertex_half_edge::evalAtX(Unit xIn) const
```

Возвращает результат evalAtXforYlazy с аргументами xIn, pt, other_pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–758

```
758 Возвращает evalAtXforYlazy(xIn, pt, other_pt)
```

<a id="sym-1727111"></a>

## boost::polygon::scanline_base::vertex_half_edge::is_vertical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 759 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::is_vertical() const
```

AST · строки 759–761

```
760 Возвращает pt.get(HORIZONTAL) == other_pt.get(HORIZONTAL)
```

<a id="sym-1727112"></a>

## boost::polygon::scanline_base::vertex_half_edge::is_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 762 · function

```
bool boost::polygon::scanline_base::vertex_half_edge::is_begin() const
```

AST · строки 762–766

```
763 Возвращает pt.get(HORIZONTAL) < other_pt.get(HORIZONTAL) || (pt.get(HORIZONTAL) == other_pt.get(HORIZONTAL) && (pt.get(VERTICAL) < other_pt.get(VERTICAL)))
```

<a id="sym-1727113"></a>

## boost::polygon::scanline_base::less_vertex_half_edge::less_vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 778 · function

```
boost::polygon::scanline_base::less_vertex_half_edge::less_vertex_half_edge()
```

AST · строки 778–778

```
778 Инициализирует — : x_(0), justBefore_(0)
778 Пустое тело функции.
```

<a id="sym-1727114"></a>

## boost::polygon::scanline_base::less_vertex_half_edge::less_vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 779 · function

```
boost::polygon::scanline_base::less_vertex_half_edge::less_vertex_half_edge(Unit * x,int * justBefore)
```

AST · строки 779–779

```
779 Инициализирует — : x_(x), justBefore_(justBefore)
779 Пустое тело функции.
```

<a id="sym-1727115"></a>

## boost::polygon::scanline_base::less_vertex_half_edge::less_vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 780 · function

```
boost::polygon::scanline_base::less_vertex_half_edge::less_vertex_half_edge(const less_vertex_half_edge & that)
```

AST · строки 780–780

```
780 Инициализирует — : x_(that.x_), justBefore_(that.justBefore_)
780 Пустое тело функции.
```

<a id="sym-1727116"></a>

## boost::polygon::scanline_base::less_vertex_half_edge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 781 · function

```
less_vertex_half_edge & boost::polygon::scanline_base::less_vertex_half_edge::operator =(const less_vertex_half_edge & that)
```

Границы Ctags · строки 781–781

```
781 Записывает в x_ значение that.x_
781 Записывает в justBefore_ значение that.justBefore_
781 Возвращает *this
```

<a id="sym-1727117"></a>

## boost::polygon::scanline_base::less_vertex_half_edge::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 782 · function

```
bool boost::polygon::scanline_base::less_vertex_half_edge::operator () (const vertex_half_edge & elm1,const vertex_half_edge & elm2) const
```

AST · строки 782–836

```
783 Если ((std::max)(elm1.pt.y(), elm1.other_pt.y()) < (std::min)(elm2.pt.y(), elm2.other_pt.y()))
784   Возвращает true
785 Если ((std::min)(elm1.pt.y(), elm1.other_pt.y()) > (std::max)(elm2.pt.y(), elm2.other_pt.y()))
786   Возвращает false
788 Объявляет — Unit localx = *x_;
789 Объявляет — Unit elm1y = 0;
790 Объявляет — bool elm1_at_x = false;
791 Если (localx == elm1.pt.get(HORIZONTAL))
792   Записывает в elm1_at_x значение true
793   Записывает в elm1y значение elm1.pt.get(VERTICAL)
794 Иначе
794   Если (localx == elm1.other_pt.get(HORIZONTAL))
795     Записывает в elm1_at_x значение true
796     Записывает в elm1y значение elm1.other_pt.get(VERTICAL)
798 Объявляет — Unit elm2y = 0;
799 Объявляет — bool elm2_at_x = false;
800 Если (localx == elm2.pt.get(HORIZONTAL))
801   Записывает в elm2_at_x значение true
802   Записывает в elm2y значение elm2.pt.get(VERTICAL)
803 Иначе
803   Если (localx == elm2.other_pt.get(HORIZONTAL))
804     Записывает в elm2_at_x значение true
805     Записывает в elm2y значение elm2.other_pt.get(VERTICAL)
807 Объявляет — bool retval = false;
808 Если (!(elm1_at_x && elm2_at_x))
811   Объявляет — int pt1_oab = on_above_or_below(elm1.pt, half_edge(elm2.pt, elm2.other_pt));
812   Объявляет — int pt2_oab = on_above_or_below(elm1.other_pt, half_edge(elm2.pt, elm2.other_pt));
813   Если (pt1_oab == pt2_oab)
814     Если (pt1_oab == -1)
815       Записывает в retval значение true
816   Иначе
818     Объявляет — int pt3_oab = on_above_or_below(elm2.pt, half_edge(elm1.pt, elm1.other_pt));
819     Если (pt3_oab == 1)
820       Записывает в retval значение true
822 Иначе
823   Если (elm1y < elm2y)
824     Записывает в retval значение true
825   Иначе
825     Если (elm1y == elm2y)
826       Если (elm1.pt == elm2.pt && elm1.other_pt == elm2.other_pt)
827         Возвращает false
828       Записывает в retval значение less_slope(elm1.other_pt.get(HORIZONTAL) - elm1.pt.get(HORIZONTAL), elm1.other_pt.get(VERTICAL) - elm1.pt.get(VERTICAL), elm2.other_pt.get(HORIZONTAL) - elm2.pt.get(HORIZONTAL), elm2.other_pt.get(VERTICAL) - elm2.pt.get(VERTICAL))
832       Записывает в retval значение ((*justBefore_) != 0) ^ retval
835 Возвращает retval
```

<a id="sym-1727118"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::poly_line_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 854 · function

```
boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::poly_line_arbitrary()
```

AST · строки 854–854

```
854 Инициализирует — : points()
854 Пустое тело функции.
```

<a id="sym-1727119"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 859 · function

```
poly_line_arbitrary & boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::set(iT inputBegin,iT inputEnd)
```

Границы Ctags · строки 859–866

```
860 Вызывает points.clear()
861 Цикл с условием — while(inputBegin != inputEnd)
862   Вызывает points.insert(points.end(), *inputBegin)
863   Операция — ++inputBegin
865 Возвращает *this
```

<a id="sym-1727120"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::poly_line_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 869 · function

```
boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::poly_line_arbitrary(const poly_line_arbitrary & that)
```

AST · строки 869–869

```
869 Инициализирует — : points(that.points)
869 Пустое тело функции.
```

<a id="sym-1727121"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 872 · function

```
poly_line_arbitrary & boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::operator =(const poly_line_arbitrary & that)
```

Границы Ctags · строки 872–875

```
873 Записывает в points значение that.points
874 Возвращает *this
```

<a id="sym-1727122"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 878 · function

```
iterator boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::begin() const
```

Возвращает результат points.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–878

```
878 Возвращает points.begin()
```

<a id="sym-1727123"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 881 · function

```
iterator boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::end() const
```

Возвращает результат points.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает points.end()
```

<a id="sym-1727124"></a>

## boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 883 · function

```
std::size_t boost::polygon::polygon_arbitrary_formation::poly_line_arbitrary::size() const
```

Возвращает результат points.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает points.size()
```

<a id="sym-1727125"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 909 · function

```
boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary()
```

AST · строки 909–909

```
909 Инициализирует — : tailp_(), otherTailp_(), holesList_(), head_()
909 Пустое тело функции.
```

<a id="sym-1727126"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 912 · function

```
boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary(const vertex_half_edge & vertex,active_tail_arbitrary * otherTailp=0)
```

AST · строки 912–919

```
912 Инициализирует — : tailp_(), otherTailp_(), holesList_(), head_()
913 Записывает в tailp_ значение new poly_line_arbitrary
914 Вызывает tailp_->points.push_back(vertex.pt)
916 Объявляет — bool inverted = vertex.count == -1;
917 Записывает в head_ значение (!vertex.is_vertical) ^ inverted
918 Записывает в otherTailp_ значение otherTailp
```

<a id="sym-1727127"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 921 · function

```
boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary(Point point,active_tail_arbitrary * otherTailp,bool head=true)
```

AST · строки 921–928

```
921 Инициализирует — : tailp_(), otherTailp_(), holesList_(), head_()
923 Записывает в tailp_ значение new poly_line_arbitrary
924 Вызывает tailp_->points.push_back(point)
925 Записывает в head_ значение head
926 Записывает в otherTailp_ значение otherTailp
```

<a id="sym-1727128"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 929 · function

```
boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary(active_tail_arbitrary * otherTailp)
```

AST · строки 929–933

```
929 Инициализирует — : tailp_(), otherTailp_(), holesList_(), head_()
931 Записывает в tailp_ значение otherTailp->tailp_
932 Записывает в otherTailp_ значение otherTailp
```

<a id="sym-1727129"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 936 · function

```
boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::active_tail_arbitrary(const active_tail_arbitrary & that)
```

AST · строки 936–937

```
936 Инициализирует — : tailp_(), otherTailp_(), holesList_(), head_()
937 Записывает в (*this) значение that
```

<a id="sym-1727130"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::~active_tail_arbitrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 940 · function

```
boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::~active_tail_arbitrary()
```

Передаёт управление destroyContents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 940–942

```
941 Вызывает destroyContents()
```

<a id="sym-1727131"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 945 · function

```
active_tail_arbitrary & boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::operator =(const active_tail_arbitrary & that)
```

Границы Ctags · строки 945–951

```
946 Записывает в tailp_ значение new poly_line_arbitrary(*(that.tailp_))
947 Записывает в head_ значение that.head_
948 Записывает в otherTailp_ значение that.otherTailp_
949 Записывает в holesList_ значение that.holesList_
950 Возвращает *this
```

<a id="sym-1727132"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 954 · function

```
bool boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::operator ==(const active_tail_arbitrary & b) const
```

AST · строки 954–956

```
955 Возвращает tailp_ == b.tailp_ && head_ == b.head_
```

<a id="sym-1727133"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 961 · function

```
poly_line_arbitrary * boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getTail() const
```

AST · строки 961–961

```
961 Возвращает tailp_
```

<a id="sym-1727134"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 966 · function

```
poly_line_arbitrary * boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getOtherTail() const
```

AST · строки 966–966

```
966 Возвращает otherTailp_->tailp_
```

<a id="sym-1727135"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getOtherActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 971 · function

```
active_tail_arbitrary * boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getOtherActiveTail() const
```

AST · строки 971–971

```
971 Возвращает otherTailp_
```

<a id="sym-1727136"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::isOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 976 · function

```
bool boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::isOtherTail(const active_tail_arbitrary & b) const
```

AST · строки 976–976

```
976 Возвращает &b == otherTailp_
```

<a id="sym-1727137"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::updateTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 981 · function

```
active_tail_arbitrary & boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::updateTail(poly_line_arbitrary * newTail)
```

Границы Ctags · строки 981–981

```
981 Записывает в tailp_ значение newTail
981 Возвращает *this
```

<a id="sym-1727138"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 983 · function

```
bool boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::join(active_tail_arbitrary * tail)
```

AST · строки 983–1022

```
984 Если (tail == otherTailp_)
986   Возвращает false
988 Если (tail->head_ == head_)
990   Возвращает false
992 Если (!tailp_)
994   Возвращает false
996 Если (!(otherTailp_->head_))
997   Вызывает otherTailp_->copyHoles(*tail)
998   Вызывает otherTailp_->copyHoles(*this)
999 Иначе
1000   Вызывает tail->otherTailp_->copyHoles(*this)
1001   Вызывает tail->otherTailp_->copyHoles(*tail)
1003 Объявляет — poly_line_arbitrary* tail1 = tailp_;
1004 Объявляет — poly_line_arbitrary* tail2 = tail->tailp_;
1005 Если (head_)
1005   Вызывает std::swap(tail1, tail2)
1006 Объявляет — typename std::list<point_data<Unit> >::reverse_iterator riter = tail1->points.rbegin();
1007 Объявляет — typename std::list<point_data<Unit> >::iterator iter = tail2->points.begin();
1008 Если (*riter == *iter)
1009   Вызывает tail1->points.pop_back()
1011 Вызывает tail1->points.splice(tail1->points.end(), tail2->points)
1012 Операция — delete tail2
1013 Записывает в otherTailp_->tailp_ значение tail1
1014 Записывает в tail->otherTailp_->tailp_ значение tail1
1015 Записывает в otherTailp_->otherTailp_ значение tail->otherTailp_
1016 Записывает в tail->otherTailp_->otherTailp_ значение otherTailp_
1017 Записывает в tailp_ значение 0
1018 Записывает в tail->tailp_ значение 0
1019 Записывает в tail->otherTailp_ значение 0
1020 Записывает в otherTailp_ значение 0
1021 Возвращает true
```

<a id="sym-1727139"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::addHole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1027 · function

```
active_tail_arbitrary * boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::addHole(active_tail_arbitrary * hole)
```

AST · строки 1027–1032

```
1028 Вызывает holesList_.push_back(hole)
1029 Вызывает copyHoles(*hole)
1030 Вызывает copyHoles(*(hole->otherTailp_))
1031 Возвращает this
```

<a id="sym-1727140"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1037 · function

```
const std::list<active_tail_arbitrary * > & boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getHoles() const
```

Границы Ctags · строки 1037–1037

```
1037 Возвращает holesList_
```

<a id="sym-1727141"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::copyHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1042 · function

```
void boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::copyHoles(active_tail_arbitrary & that)
```

AST · строки 1042–1042

```
1042 Вызывает holesList_.splice(holesList_.end(), that.holesList_)
```

<a id="sym-1727142"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::solidToRight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1047 · function

```
bool boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::solidToRight() const
```

Возвращает результат применения оператора ! к head_.

AST · строки 1047–1047

```
1047 Возвращает !head_
```

<a id="sym-1727143"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::solidToLeft

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1048 · function

```
bool boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::solidToLeft() const
```

AST · строки 1048–1048

```
1048 Возвращает head_
```

<a id="sym-1727144"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1053 · function

```
Point boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::getPoint() const
```

AST · строки 1053–1056

```
1054 Если (head_)
1054   Возвращает tailp_->points.front()
1055 Возвращает tailp_->points.back()
```

<a id="sym-1727145"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::pushPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1061 · function

```
void boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::pushPoint(Point point)
```

AST · строки 1061–1101

```
1062 Если (head_)
1067   Объявляет — typename std::list<Point>::iterator iter = tailp_->points.begin();
1068   Если (iter == tailp_->points.end())
1069     Вызывает tailp_->points.push_front(point)
1070     Завершает вызов без значения
1072   Операция — ++iter
1073   Если (iter == tailp_->points.end())
1074     Вызывает tailp_->points.push_front(point)
1075     Завершает вызов без значения
1077   Операция — --iter
1078   Если (*iter != point)
1079     Вызывает tailp_->points.push_front(point)
1081   Завершает вызов без значения
1087 Объявляет — typename std::list<Point>::reverse_iterator iter = tailp_->points.rbegin();
1088 Если (iter == tailp_->points.rend())
1089   Вызывает tailp_->points.push_back(point)
1090   Завершает вызов без значения
1092 Операция — ++iter
1093 Если (iter == tailp_->points.rend())
1094   Вызывает tailp_->points.push_back(point)
1095   Завершает вызов без значения
1097 Операция — --iter
1098 Если (*iter != point)
1099   Вызывает tailp_->points.push_back(point)
```

<a id="sym-1727146"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::joinChains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1109 · function

```
active_tail_arbitrary * boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::joinChains(Point point,active_tail_arbitrary * at1,active_tail_arbitrary * at2,bool solid,cT & output)
```

AST · строки 1109–1151

```
1111 Если (at1->otherTailp_ == at2)
1114   Вызывает at1->pushPoint(point)
1115   Вызывает at2->pushPoint(point)
1116   Если (solid)
1119     Вызывает at1->copyHoles(*(at1->otherTailp_))
1120     Объявляет — typename PolyLineArbitraryByConcept<Unit, typename geometry_concept<typename cT::value_type>::type>::type polyData(at1);
1125     Операция — typedef typename cT::value_type result_type;
1126     Вызывает output.push_back(result_type())
1127     Вызывает assign(output.back(), polyData)
1132     Операция — delete at1->otherTailp_
1137     Операция — delete at1
1139     Возвращает 0
1140   Иначе
1142     Возвращает at1
1146 Вызывает at1->pushPoint(point)
1147 Вызывает at1->join(at2)
1148 Операция — delete at1
1149 Операция — delete at2
1150 Возвращает 0
```

<a id="sym-1727147"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::destroyContents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1153 · function

```
void boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::destroyContents()
```

AST · строки 1153–1174

```
1154 Если (otherTailp_)
1156   Если (tailp_)
1156     Операция — delete tailp_
1157   Записывает в tailp_ значение 0
1158   Записывает в otherTailp_->otherTailp_ значение 0
1159   Записывает в otherTailp_->tailp_ значение 0
1160   Записывает в otherTailp_ значение 0
1162 Цикл — for(typename std::list<active_tail_arbitrary*>::iterator itr = holesList_.begin(); itr != holesList_.end(); ++itr)
1164   Если (*itr)
1165     Если ((*itr)->otherTailp_)
1166       Операция — delete (*itr)->otherTailp_
1167       Записывает в (*itr)->otherTailp_ значение 0
1169     Операция — delete (*itr)
1171   Записывает в (*itr) значение 0
1173 Вызывает holesList_.clear()
```

<a id="sym-1727148"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1176 · function

```
void boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::print()
```

AST · строки 1176–1178

```
1176 Пустое тело функции.
```

<a id="sym-1727149"></a>

## boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::createActiveTailsAsPair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1180 · function

```
std::pair<active_tail_arbitrary *,active_tail_arbitrary * > boost::polygon::polygon_arbitrary_formation::active_tail_arbitrary::createActiveTailsAsPair(Point point,bool solid,active_tail_arbitrary * phole,bool fractureHoles)
```

AST · строки 1180–1200

```
1182 Объявляет — active_tail_arbitrary* at1 = 0;
1183 Объявляет — active_tail_arbitrary* at2 = 0;
1184 Если (phole && fractureHoles)
1186   Записывает в at1 значение phole
1188   Записывает в at2 значение at1->getOtherActiveTail()
1189   Вызывает at2->pushPoint(point)
1190   Вызывает at1->pushPoint(point)
1191 Иначе
1192   Записывает в at1 значение new active_tail_arbitrary(point, at2, solid)
1193   Записывает в at2 значение new active_tail_arbitrary(at1)
1194   Записывает в at1->otherTailp_ значение at2
1195   Записывает в at2->head_ значение !solid
1196   Если (phole)
1197     Вызывает at2->addHole(phole)
1199 Возвращает std::pair<active_tail_arbitrary*, active_tail_arbitrary*>(at1, at2)
```

<a id="sym-1727150"></a>

## boost::polygon::polygon_arbitrary_formation::less_half_edge_count::less_half_edge_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1214 · function

```
boost::polygon::polygon_arbitrary_formation::less_half_edge_count::less_half_edge_count()
```

AST · строки 1214–1214

```
1214 Инициализирует — : pt_()
1214 Пустое тело функции.
```

<a id="sym-1727151"></a>

## boost::polygon::polygon_arbitrary_formation::less_half_edge_count::less_half_edge_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1215 · function

```
boost::polygon::polygon_arbitrary_formation::less_half_edge_count::less_half_edge_count(Point point)
```

AST · строки 1215–1215

```
1215 Инициализирует — : pt_(point)
1215 Пустое тело функции.
```

<a id="sym-1727152"></a>

## boost::polygon::polygon_arbitrary_formation::less_half_edge_count::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1216 · function

```
bool boost::polygon::polygon_arbitrary_formation::less_half_edge_count::operator () (const std::pair<Point,int> & elm1,const std::pair<Point,int> & elm2) const
```

AST · строки 1216–1218

```
1217 Возвращает scanline_base<Unit>::less_slope(pt_.get(HORIZONTAL), pt_.get(VERTICAL), elm1.first, elm2.first)
```

<a id="sym-1727153"></a>

## boost::polygon::polygon_arbitrary_formation::sort_vertex_arbitrary_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1221 · function

```
void boost::polygon::polygon_arbitrary_formation::sort_vertex_arbitrary_count(vertex_arbitrary_count & count,const Point & pt)
```

AST · строки 1221–1224

```
1222 Объявляет — less_half_edge_count lfec(pt);
1223 Вызывает polygon_sort(count.begin(), count.end(), lfec)
```

<a id="sym-1727154"></a>

## boost::polygon::polygon_arbitrary_formation::less_incoming_count::less_incoming_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1235 · function

```
boost::polygon::polygon_arbitrary_formation::less_incoming_count::less_incoming_count()
```

AST · строки 1235–1235

```
1235 Инициализирует — : pt_()
1235 Пустое тело функции.
```

<a id="sym-1727155"></a>

## boost::polygon::polygon_arbitrary_formation::less_incoming_count::less_incoming_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1236 · function

```
boost::polygon::polygon_arbitrary_formation::less_incoming_count::less_incoming_count(Point point)
```

AST · строки 1236–1236

```
1236 Инициализирует — : pt_(point)
1236 Пустое тело функции.
```

<a id="sym-1727156"></a>

## boost::polygon::polygon_arbitrary_formation::less_incoming_count::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1237 · function

```
bool boost::polygon::polygon_arbitrary_formation::less_incoming_count::operator () (const std::pair<std::pair<std::pair<Point,Point>,int>,active_tail_arbitrary * > & elm1,const std::pair<std::pair<std::pair<Point,Point>,int>,active_tail_arbitrary * > & elm2) const
```

AST · строки 1237–1244

```
1239 Объявляет — Unit dx1 = elm1.first.first.first.get(HORIZONTAL) - elm1.first.first.second.get(HORIZONTAL);
1240 Объявляет — Unit dx2 = elm2.first.first.first.get(HORIZONTAL) - elm2.first.first.second.get(HORIZONTAL);
1241 Объявляет — Unit dy1 = elm1.first.first.first.get(VERTICAL) - elm1.first.first.second.get(VERTICAL);
1242 Объявляет — Unit dy2 = elm2.first.first.first.get(VERTICAL) - elm2.first.first.second.get(VERTICAL);
1243 Возвращает scanline_base<Unit>::less_slope(dx1, dy1, dx2, dy2)
```

<a id="sym-1727157"></a>

## boost::polygon::polygon_arbitrary_formation::sort_incoming_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1247 · function

```
void boost::polygon::polygon_arbitrary_formation::sort_incoming_count(incoming_count & count,const Point & pt)
```

AST · строки 1247–1250

```
1248 Объявляет — less_incoming_count lfec(pt);
1249 Вызывает polygon_sort(count.begin(), count.end(), lfec)
```

<a id="sym-1727158"></a>

## boost::polygon::polygon_arbitrary_formation::compact_vertex_arbitrary_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1252 · function

```
void boost::polygon::polygon_arbitrary_formation::compact_vertex_arbitrary_count(const Point & pt,vertex_arbitrary_count & count)
```

AST · строки 1252–1267

```
1253 Если (count.empty())
1253   Завершает вызов без значения
1254 Объявляет — vertex_arbitrary_count tmp;
1255 Вызывает tmp.reserve(count.size())
1256 Вызывает tmp.push_back(count[0])
1258 Цикл — for(std::size_t i = 1; i < count.size(); ++i)
1259   Если (!equal_slope(pt.get(HORIZONTAL), pt.get(VERTICAL), tmp[i-1].first, count[i].first))
1260     Вызывает tmp.push_back(count[i])
1261   Иначе
1262     Обновляет tmp.back().second операцией += с count[i].second
1265 Вызывает count.clear()
1266 Вызывает count.swap(tmp)
```

<a id="sym-1727159"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1280 · function

```
boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact()
```

AST · строки 1280–1280

```
1280 Инициализирует — : pt(), count()
1280 Пустое тело функции.
```

<a id="sym-1727160"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1281 · function

```
boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact(const Point & point,const Point & other_point,int countIn)
```

AST · строки 1281–1283

```
1281 Инициализирует — : pt(point), count()
1282 Вызывает count.push_back(std::pair<Point, int>(other_point, countIn))
```

<a id="sym-1727161"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1284 · function

```
boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact(const vertex_half_edge & vertex)
```

AST · строки 1284–1286

```
1284 Инициализирует — : pt(vertex.pt), count()
1285 Вызывает count.push_back(std::pair<Point, int>(vertex.other_pt, vertex.count))
```

<a id="sym-1727162"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1287 · function

```
boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::vertex_arbitrary_compact(const vertex_arbitrary_compact & vertex)
```

AST · строки 1287–1287

```
1287 Инициализирует — : pt(vertex.pt), count(vertex.count)
1287 Пустое тело функции.
```

<a id="sym-1727163"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1288 · function

```
vertex_arbitrary_compact & boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator =(const vertex_arbitrary_compact & vertex)
```

Границы Ctags · строки 1288–1289

```
1289 Записывает в pt значение vertex.pt
1289 Записывает в count значение vertex.count
1289 Возвращает *this
```

<a id="sym-1727164"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1290 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator ==(const vertex_arbitrary_compact & vertex) const
```

AST · строки 1290–1291

```
1291 Возвращает pt == vertex.pt && count == vertex.count
```

<a id="sym-1727165"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1292 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator !=(const vertex_arbitrary_compact & vertex) const
```

AST · строки 1292–1292

```
1292 Возвращает !((*this) == vertex)
```

<a id="sym-1727166"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1293 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator <(const vertex_arbitrary_compact & vertex) const
```

AST · строки 1293–1299

```
1294 Если (pt.get(HORIZONTAL) < vertex.pt.get(HORIZONTAL))
1294   Возвращает true
1295 Если (pt.get(HORIZONTAL) == vertex.pt.get(HORIZONTAL))
1296   Возвращает pt.get(VERTICAL) < vertex.pt.get(VERTICAL)
1298 Возвращает false
```

<a id="sym-1727167"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1300 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator >(const vertex_arbitrary_compact & vertex) const
```

AST · строки 1300–1300

```
1300 Возвращает vertex < (*this)
```

<a id="sym-1727168"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1301 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator <=(const vertex_arbitrary_compact & vertex) const
```

AST · строки 1301–1301

```
1301 Возвращает !((*this) > vertex)
```

<a id="sym-1727169"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1302 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator >=(const vertex_arbitrary_compact & vertex) const
```

AST · строки 1302–1302

```
1302 Возвращает !((*this) < vertex)
```

<a id="sym-1727170"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::have_vertex_half_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1303 · function

```
bool boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::have_vertex_half_edge(int index) const
```

Возвращает результат индексирования count значением index. Проверка допустимости индекса внутри оператора [] зависит от типа count.

AST · строки 1303–1303

```
1303 Возвращает count[index]
```

<a id="sym-1727171"></a>

## boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1304 · function

```
vertex_half_edge boost::polygon::polygon_arbitrary_formation::vertex_arbitrary_compact::operator [](int index) const
```

Возвращает результат vertex_half_edge с аргументами pt, count[index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1304

```
1304 Возвращает vertex_half_edge(pt, count[index])
```

<a id="sym-1727172"></a>

## boost::polygon::polygon_arbitrary_formation::polygon_arbitrary_formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1324 · function

```
boost::polygon::polygon_arbitrary_formation::polygon_arbitrary_formation()
```

AST · строки 1324–1328

```
1324 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false), fractureHoles_(0)
1326 Объявляет — less_vertex_half_edge lessElm(&x_, &justBefore_);
1327 Записывает в scanData_ значение scanline_data(lessElm)
```

<a id="sym-1727173"></a>

## boost::polygon::polygon_arbitrary_formation::polygon_arbitrary_formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1329 · function

```
boost::polygon::polygon_arbitrary_formation::polygon_arbitrary_formation(bool fractureHoles)
```

AST · строки 1329–1333

```
1329 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false), fractureHoles_(fractureHoles)
1331 Объявляет — less_vertex_half_edge lessElm(&x_, &justBefore_);
1332 Записывает в scanData_ значение scanline_data(lessElm)
```

<a id="sym-1727174"></a>

## boost::polygon::polygon_arbitrary_formation::polygon_arbitrary_formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1334 · function

```
boost::polygon::polygon_arbitrary_formation::polygon_arbitrary_formation(const polygon_arbitrary_formation & that)
```

AST · строки 1334–1335

```
1334 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false), fractureHoles_(0)
1335 Записывает в (*this) значение that
```

<a id="sym-1727175"></a>

## boost::polygon::polygon_arbitrary_formation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1336 · function

```
polygon_arbitrary_formation & boost::polygon::polygon_arbitrary_formation::operator =(const polygon_arbitrary_formation & that)
```

Границы Ctags · строки 1336–1346

```
1337 Записывает в x_ значение that.x_
1338 Записывает в justBefore_ значение that.justBefore_
1339 Записывает в fractureHoles_ значение that.fractureHoles_
1340 Объявляет — less_vertex_half_edge lessElm(&x_, &justBefore_);
1341 Записывает в scanData_ значение scanline_data(lessElm)
1342 Цикл — for(const_iterator itr = that.scanData_.begin(); itr != that.scanData_.end(); ++itr)
1343   Вызывает scanData_.insert(scanData_.end(), *itr)
1345 Возвращает *this
```

<a id="sym-1727176"></a>

## boost::polygon::polygon_arbitrary_formation::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1353 · function

```
void boost::polygon::polygon_arbitrary_formation::scan(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 1353–1364

```
1355 Цикл с условием — while(inputBegin != inputEnd)
1357   Записывает в x_ значение (*inputBegin).pt.get(HORIZONTAL)
1361   Записывает в inputBegin значение processEvent_(output, inputBegin, inputEnd)
```

<a id="sym-1727177"></a>

## boost::polygon::polygon_arbitrary_formation::processPoint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1369 · function

```
std::pair<std::pair<Point,int>,active_tail_arbitrary * > boost::polygon::polygon_arbitrary_formation::processPoint_(cT & output,cT2 & elements,Point point,incoming_count & counts_from_scanline,vertex_arbitrary_count & incoming_count)
```

AST · строки 1369–1634

```
1373 Объявляет — std::vector<int> counts;
1374 Объявляет — std::vector<int> incoming;
1375 Объявляет — std::vector<active_tail_arbitrary*> tails;
1376 Вызывает counts.reserve(counts_from_scanline.size())
1377 Вызывает tails.reserve(counts_from_scanline.size())
1378 Вызывает incoming.reserve(incoming_count.size())
1379 Цикл — for(std::size_t i = 0; i < counts_from_scanline.size(); ++i)
1380   Вызывает counts.push_back(counts_from_scanline[i].first.second)
1381   Вызывает tails.push_back(counts_from_scanline[i].second)
1383 Цикл — for(std::size_t i = 0; i < incoming_count.size(); ++i)
1384   Вызывает incoming.push_back(incoming_count[i].second)
1385   Если (incoming_count[i].first < point)
1386     Записывает в incoming.back() значение 0
1390 Объявляет — active_tail_arbitrary* returnValue = 0;
1391 Объявляет — std::pair<Point, int> returnCount(Point(0, 0), 0);
1392 Объявляет — int i_size_less_1 = (int)(incoming.size()) -1;
1393 Объявляет — int c_size_less_1 = (int)(counts.size()) -1;
1394 Объявляет — int i_size = incoming.size();
1395 Объявляет — int c_size = counts.size();
1397 Объявляет — bool have_vertical_tail_from_below = false;
1398 Если (c_size && scanline_base<Unit>::is_vertical(counts_from_scanline.back().first.first))
1400   Записывает в have_vertical_tail_from_below значение true
1413 Цикл — for(int i = 0; i < c_size_less_1; ++i)
1415   Если (counts[i] == -1)
1417     Цикл — for(int j = i + 1; j < c_size; ++j)
1419       Если (counts[j])
1420         Если (counts[j] == 1)
1423           Вызывает active_tail_arbitrary::joinChains(point, tails[i], tails[j], true, output)
1424           Записывает в counts[i] значение 0
1425           Записывает в counts[j] значение 0
1426           Записывает в tails[i] значение 0
1427           Записывает в tails[j] значение 0
1429         Выходит из ближайшего цикла или switch — break;
1438 Цикл — for(int i = 0; i < i_size_less_1; ++i)
1440   Если (incoming[i] == 1)
1442     Цикл — for(int j = i + 1; j < i_size; ++j)
1444       Если (incoming[j])
1446         Если (incoming[j] == -1)
1449           Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> tailPair = active_tail_arbitrary::createActiveTailsAsPair(point, true, 0, fractureHoles_ != 0);
1453           Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
1455             Записывает в returnValue значение tailPair.first
1456             Записывает в returnCount.first значение point
1457             Записывает в returnCount.second значение 1
1458           Иначе
1461             Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, -1), tailPair.first))
1467           Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[i].first, 1), tailPair.second))
1470           Записывает в incoming[i] значение 0
1471           Записывает в incoming[j] значение 0
1473         Выходит из ближайшего цикла или switch — break;
1485 Цикл — for(int i = 0; i < c_size; ++i)
1487   Если (counts[i] != 0)
1488     Если (counts[i] == 1)
1490       Цикл — for(int j = i_size_less_1; j >= 0; --j)
1491         Если (incoming[j] != 0)
1492           Если (incoming[j] == 1)
1496             Вызывает tails[i]->pushPoint(point)
1498             Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
1499               Записывает в returnValue значение tails[i]
1500               Записывает в returnCount.first значение point
1501               Записывает в returnCount.second значение -1
1502             Иначе
1503               Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), tails[i]))
1507             Записывает в tails[i] значение 0
1508             Записывает в counts[i] значение 0
1509             Записывает в incoming[j] значение 0
1511           Выходит из ближайшего цикла или switch — break;
1515     Выходит из ближайшего цикла или switch — break;
1522 Цикл — for(int i = c_size_less_1; i >= 0; --i)
1524   Если (counts[i] != 0)
1525     Если (counts[i] == -1)
1526       Цикл — for(int j = 0; j < i_size; ++j)
1527         Если (incoming[j] != 0)
1528           Если (incoming[j] == -1)
1531             Вызывает tails[i]->pushPoint(point)
1532             Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
1533               Записывает в returnValue значение tails[i]
1534               Записывает в returnCount.first значение point
1535               Записывает в returnCount.second значение 1
1536             Иначе
1539               Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), tails[i]))
1543             Записывает в tails[i] значение 0
1544             Записывает в counts[i] значение 0
1545             Записывает в incoming[j] значение 0
1547           Выходит из ближайшего цикла или switch — break;
1551     Выходит из ближайшего цикла или switch — break;
1559 Цикл — for(int i = 0; i < c_size_less_1; ++i)
1560   Если (counts[i] != 0)
1561     Цикл — for(int j = i+1; j < c_size; ++j)
1562       Если (counts[j] != 0)
1565         Записывает в returnValue значение active_tail_arbitrary::joinChains(point, tails[i], tails[j], false, output)
1566         Если (returnValue)
1566           Записывает в returnCount.first значение point
1568         Записывает в tails[i] значение 0
1569         Записывает в tails[j] значение 0
1570         Записывает в counts[i] значение 0
1571         Записывает в counts[j] значение 0
1572         Выходит из ближайшего цикла или switch — break;
1575     Выходит из ближайшего цикла или switch — break;
1581 Цикл — for(int i = 0; i < i_size_less_1; ++i)
1582   Если (incoming[i] != 0)
1583     Цикл — for(int j = i+1; j < i_size; ++j)
1584       Если (incoming[j] != 0)
1587         Объявляет — active_tail_arbitrary* holep = 0;
1590         Если (have_vertical_tail_from_below)
1591           Записывает в holep значение tails[c_size_less_1]
1592           Записывает в tails[c_size_less_1] значение 0
1593           Записывает в have_vertical_tail_from_below значение false
1595         Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> tailPair = active_tail_arbitrary::createActiveTailsAsPair(point, false, holep, fractureHoles_ != 0);
1597         Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
1599           Записывает в returnValue значение tailPair.first
1600           Записывает в returnCount.first значение point
1602           Записывает в returnCount.second значение -1
1603         Иначе
1606           Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), tailPair.first))
1612         Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[i].first, incoming[i]), tailPair.second))
1615         Записывает в incoming[i] значение 0
1616         Записывает в incoming[j] значение 0
1617         Выходит из ближайшего цикла или switch — break;
1620     Выходит из ближайшего цикла или switch — break;
1624 Если (have_vertical_tail_from_below)
1625   Если (tails.back())
1626     Вызывает tails.back()->pushPoint(point)
1627     Записывает в returnValue значение tails.back()
1628     Записывает в returnCount.first значение point
1629     Записывает в returnCount.second значение counts.back()
1633 Возвращает std::pair<std::pair<Point, int>, active_tail_arbitrary*>(returnCount, returnValue)
```

<a id="sym-1727178"></a>

## boost::polygon::polygon_arbitrary_formation::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1636 · function

```
void boost::polygon::polygon_arbitrary_formation::print(const vertex_arbitrary_count & count)
```

AST · строки 1636–1642

```
1637 Цикл — for(unsigned i = 0; i < count.size(); ++i)
```

<a id="sym-1727179"></a>

## boost::polygon::polygon_arbitrary_formation::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1644 · function

```
void boost::polygon::polygon_arbitrary_formation::print(const scanline_data & data)
```

AST · строки 1644–1648

```
1645 Цикл — for(typename scanline_data::const_iterator itr = data.begin(); itr != data.end(); ++itr)
```

<a id="sym-1727180"></a>

## boost::polygon::polygon_arbitrary_formation::processEvent_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1651 · function

```
iT boost::polygon::polygon_arbitrary_formation::processEvent_(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 1651–1792

```
1652 Операция — typedef typename high_precision_type<Unit>::type high_precision;
1654 Записывает в justBefore_ значение true
1658 Объявляет — active_tail_arbitrary* verticalTail = 0;
1659 Объявляет — std::pair<Point, int> verticalCount(Point(0, 0), 0);
1660 Объявляет — iT currentIter = inputBegin;
1661 Объявляет — std::vector<iterator> elementIters;
1662 Объявляет — std::vector<std::pair<vertex_half_edge, active_tail_arbitrary*> > elements;
1663 Цикл с условием — while(currentIter != inputEnd && currentIter->pt.get(HORIZONTAL) == x_)
1665   Объявляет — Unit currentY = (*currentIter).pt.get(VERTICAL);
1669   Объявляет — iterator iter = lookUp_(currentY);
1672   Объявляет — incoming_count counts_from_scanline;
1676   Цикл с условием — while(iter != scanData_.end() && ((iter->first.pt.x() == x_ && iter->first.pt.y() == currentY) || (iter->first.other_pt.x() == x_ && iter->first.other_pt.y() == currentY)))
1681     Вызывает elementIters.push_back(iter)
1682     Вызывает counts_from_scanline.push_back(std::pair<std::pair<std::pair<Point, Point>, int>, active_tail_arbitrary*> (std::pair<std::pair<Point, Point>, int>(std::pair<Point, Point>(iter->first.pt, iter->first.other_pt), iter->first.count), iter->second))
1687     Операция — ++iter
1689   Объявляет — Point currentPoint(x_, currentY);
1691   Вызывает sort_incoming_count(counts_from_scanline, currentPoint)
1693   Объявляет — vertex_arbitrary_count incoming;
1695   Тело цикла — do
1697     Объявляет — const vertex_half_edge& elem = *currentIter;
1698     Вызывает incoming.push_back(std::pair<Point, int>(elem.other_pt, elem.count))
1699     Операция — ++currentIter
1695   Условие продолжения — (currentIter != inputEnd && currentIter->pt.get(VERTICAL) == currentY && currentIter->pt.get(HORIZONTAL) == x_)
1703   Вызывает sort_vertex_arbitrary_count(incoming, currentPoint)
1708   Объявляет — vertex_arbitrary_count tmp;
1709   Вызывает tmp.reserve(incoming.size())
1710   Цикл — for(std::size_t i = 0; i < incoming.size(); ++i)
1711     Если (currentPoint < incoming[i].first)
1712       Вызывает tmp.push_back(incoming[i])
1715   Вызывает incoming.swap(tmp)
1720   Если (verticalTail)
1723     Вызывает counts_from_scanline.push_back(std::pair<std::pair<std::pair<Point, Point>, int>, active_tail_arbitrary*> (std::pair<std::pair<Point, Point>, int>(std::pair<Point, Point>(verticalCount.first, currentPoint), -verticalCount.second), verticalTail))
1729   Если (!incoming.empty() && incoming.back().first.get(HORIZONTAL) == x_)
1731     Обновляет incoming.back().second операцией *= с -1
1734   Объявляет — std::pair<std::pair<Point, int>, active_tail_arbitrary*> result = processPoint_(output, elements, Point(x_, currentY), counts_from_scanline, incoming);
1735   Записывает в verticalCount значение result.first
1736   Записывает в verticalTail значение result.second
1741   Если (verticalTail && !(verticalCount.second))
1745     Если (currentIter == inputEnd || currentIter->pt.get(HORIZONTAL) != x_ || scanline_base<Unit>::on_above_or_below(currentIter->pt, half_edge(iter->first.pt, iter->first.other_pt)) != -1)
1751       Если (fractureHoles_)
1754         Объявляет — active_tail_arbitrary* at = iter->second;
1755         Объявляет — high_precision precise_y = iter->first.evalAtX(x_);
1756         Объявляет — Unit fracture_y = convert_high_precision_type<Unit>(precise_y);
1757         Если (precise_y < fracture_y)
1757           Операция — --fracture_y
1758         Объявляет — Point point(x_, fracture_y);
1759         Вызывает verticalTail->getOtherActiveTail()->pushPoint(point)
1760         Записывает в iter->second значение verticalTail->getOtherActiveTail()
1761         Вызывает at->pushPoint(point)
1762         Вызывает verticalTail->join(at)
1763         Операция — delete at
1764         Операция — delete verticalTail
1765         Записывает в verticalTail значение 0
1766       Иначе
1768         Вызывает iter->second->addHole(verticalTail)
1769         Записывает в verticalTail значение 0
1776 Цикл — for(typename std::vector<iterator>::iterator iter = elementIters.begin(); iter != elementIters.end(); ++iter)
1779   Вызывает scanData_.erase(*iter)
1782 Записывает в justBefore_ значение false
1785 Цикл — for(typename std::vector<std::pair<vertex_half_edge, active_tail_arbitrary*> >::iterator iter = elements.begin(); iter != elements.end(); ++iter)
1788   Вызывает scanData_.insert(scanData_.end(), *iter)
1791 Возвращает currentIter
```

<a id="sym-1727181"></a>

## boost::polygon::polygon_arbitrary_formation::lookUp_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1794 · function

```
iterator boost::polygon::polygon_arbitrary_formation::lookUp_(Unit y)
```

AST · строки 1794–1798

```
1797 Возвращает scanData_.lower_bound(vertex_half_edge(Point(x_, y), Point(x_, y+1), 0))
```

<a id="sym-1727182"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationRect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1803 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationRect(stream_type & stdcout)
```

AST · строки 1803–1824

```
1804 Операция — stdcout << "testing polygon formation\n"
1805 Объявляет — polygon_arbitrary_formation pf(true);
1806 Объявляет — std::vector<polygon_data<Unit> > polys;
1807 Объявляет — std::vector<vertex_half_edge> data;
1808 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 0), 1))
1809 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
1810 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
1811 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(10, 10), -1))
1812 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(0, 0), -1))
1813 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(10, 10), -1))
1814 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(10, 0), 1))
1815 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(0, 10), 1))
1816 Вызывает polygon_sort(data.begin(), data.end())
1817 Вызывает pf.scan(polys, data.begin(), data.end())
1818 Операция — stdcout << "result size: " << polys.size() << "\n"
1819 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1820   Операция — stdcout << polys[i] << "\n"
1822 Операция — stdcout << "done testing polygon formation\n"
1823 Возвращает true
```

<a id="sym-1727183"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationP1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1827 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationP1(stream_type & stdcout)
```

AST · строки 1827–1848

```
1828 Операция — stdcout << "testing polygon formation P1\n"
1829 Объявляет — polygon_arbitrary_formation pf(true);
1830 Объявляет — std::vector<polygon_data<Unit> > polys;
1831 Объявляет — std::vector<vertex_half_edge> data;
1832 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 10), 1))
1833 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
1834 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
1835 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(10, 20), -1))
1836 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(0, 0), -1))
1837 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(10, 20), -1))
1838 Вызывает data.push_back(vertex_half_edge(Point(10, 20), Point(10, 10), 1))
1839 Вызывает data.push_back(vertex_half_edge(Point(10, 20), Point(0, 10), 1))
1840 Вызывает polygon_sort(data.begin(), data.end())
1841 Вызывает pf.scan(polys, data.begin(), data.end())
1842 Операция — stdcout << "result size: " << polys.size() << "\n"
1843 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1844   Операция — stdcout << polys[i] << "\n"
1846 Операция — stdcout << "done testing polygon formation\n"
1847 Возвращает true
```

<a id="sym-1727184"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationP2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1851 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationP2(stream_type & stdcout)
```

AST · строки 1851–1872

```
1852 Операция — stdcout << "testing polygon formation P2\n"
1853 Объявляет — polygon_arbitrary_formation pf(true);
1854 Объявляет — std::vector<polygon_data<Unit> > polys;
1855 Объявляет — std::vector<vertex_half_edge> data;
1856 Вызывает data.push_back(vertex_half_edge(Point(-3, 1), Point(2, -4), 1))
1857 Вызывает data.push_back(vertex_half_edge(Point(-3, 1), Point(-2, 2), -1))
1858 Вызывает data.push_back(vertex_half_edge(Point(-2, 2), Point(2, 4), -1))
1859 Вызывает data.push_back(vertex_half_edge(Point(-2, 2), Point(-3, 1), 1))
1860 Вызывает data.push_back(vertex_half_edge(Point(2, -4), Point(-3, 1), -1))
1861 Вызывает data.push_back(vertex_half_edge(Point(2, -4), Point(2, 4), -1))
1862 Вызывает data.push_back(vertex_half_edge(Point(2, 4), Point(-2, 2), 1))
1863 Вызывает data.push_back(vertex_half_edge(Point(2, 4), Point(2, -4), 1))
1864 Вызывает polygon_sort(data.begin(), data.end())
1865 Вызывает pf.scan(polys, data.begin(), data.end())
1866 Операция — stdcout << "result size: " << polys.size() << "\n"
1867 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1868   Операция — stdcout << polys[i] << "\n"
1870 Операция — stdcout << "done testing polygon formation\n"
1871 Возвращает true
```

<a id="sym-1727185"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationPolys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1876 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationPolys(stream_type & stdcout)
```

AST · строки 1876–1923

```
1877 Операция — stdcout << "testing polygon formation polys\n"
1878 Объявляет — polygon_arbitrary_formation pf(false);
1879 Объявляет — std::vector<polygon_with_holes_data<Unit> > polys;
1880 Объявляет — polygon_arbitrary_formation pf2(true);
1881 Объявляет — std::vector<polygon_with_holes_data<Unit> > polys2;
1882 Объявляет — std::vector<vertex_half_edge> data;
1883 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(100, 1), 1))
1884 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(1, 100), -1))
1885 Вызывает data.push_back(vertex_half_edge(Point(1, 100), Point(0, 0), 1))
1886 Вызывает data.push_back(vertex_half_edge(Point(1, 100), Point(101, 101), -1))
1887 Вызывает data.push_back(vertex_half_edge(Point(100, 1), Point(0, 0), -1))
1888 Вызывает data.push_back(vertex_half_edge(Point(100, 1), Point(101, 101), 1))
1889 Вызывает data.push_back(vertex_half_edge(Point(101, 101), Point(100, 1), -1))
1890 Вызывает data.push_back(vertex_half_edge(Point(101, 101), Point(1, 100), 1))
1892 Вызывает data.push_back(vertex_half_edge(Point(2, 2), Point(10, 2), -1))
1893 Вызывает data.push_back(vertex_half_edge(Point(2, 2), Point(2, 10), -1))
1894 Вызывает data.push_back(vertex_half_edge(Point(2, 10), Point(2, 2), 1))
1895 Вызывает data.push_back(vertex_half_edge(Point(2, 10), Point(10, 10), 1))
1896 Вызывает data.push_back(vertex_half_edge(Point(10, 2), Point(2, 2), 1))
1897 Вызывает data.push_back(vertex_half_edge(Point(10, 2), Point(10, 10), 1))
1898 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(10, 2), -1))
1899 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(2, 10), -1))
1901 Вызывает data.push_back(vertex_half_edge(Point(2, 12), Point(10, 12), -1))
1902 Вызывает data.push_back(vertex_half_edge(Point(2, 12), Point(2, 22), -1))
1903 Вызывает data.push_back(vertex_half_edge(Point(2, 22), Point(2, 12), 1))
1904 Вызывает data.push_back(vertex_half_edge(Point(2, 22), Point(10, 22), 1))
1905 Вызывает data.push_back(vertex_half_edge(Point(10, 12), Point(2, 12), 1))
1906 Вызывает data.push_back(vertex_half_edge(Point(10, 12), Point(10, 22), 1))
1907 Вызывает data.push_back(vertex_half_edge(Point(10, 22), Point(10, 12), -1))
1908 Вызывает data.push_back(vertex_half_edge(Point(10, 22), Point(2, 22), -1))
1910 Вызывает polygon_sort(data.begin(), data.end())
1911 Вызывает pf.scan(polys, data.begin(), data.end())
1912 Операция — stdcout << "result size: " << polys.size() << "\n"
1913 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1914   Операция — stdcout << polys[i] << "\n"
1916 Вызывает pf2.scan(polys2, data.begin(), data.end())
1917 Операция — stdcout << "result size: " << polys2.size() << "\n"
1918 Цикл — for(std::size_t i = 0; i < polys2.size(); ++i)
1919   Операция — stdcout << polys2[i] << "\n"
1921 Операция — stdcout << "done testing polygon formation\n"
1922 Возвращает true
```

<a id="sym-1727186"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationSelfTouch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1926 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationSelfTouch1(stream_type & stdcout)
```

AST · строки 1926–1965

```
1927 Операция — stdcout << "testing polygon formation self touch 1\n"
1928 Объявляет — polygon_arbitrary_formation pf(true);
1929 Объявляет — std::vector<polygon_data<Unit> > polys;
1930 Объявляет — std::vector<vertex_half_edge> data;
1931 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 0), 1))
1932 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
1934 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
1935 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(5, 10), -1))
1937 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(0, 0), -1))
1938 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(10, 5), -1))
1940 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(10, 0), 1))
1941 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(5, 5), 1))
1943 Вызывает data.push_back(vertex_half_edge(Point(5, 10), Point(5, 5), 1))
1944 Вызывает data.push_back(vertex_half_edge(Point(5, 10), Point(0, 10), 1))
1946 Вызывает data.push_back(vertex_half_edge(Point(5, 2), Point(5, 5), -1))
1947 Вызывает data.push_back(vertex_half_edge(Point(5, 2), Point(7, 2), -1))
1949 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(5, 10), -1))
1950 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(5, 2), 1))
1951 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(10, 5), -1))
1952 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(7, 2), 1))
1954 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(5, 5), -1))
1955 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(5, 2), 1))
1957 Вызывает polygon_sort(data.begin(), data.end())
1958 Вызывает pf.scan(polys, data.begin(), data.end())
1959 Операция — stdcout << "result size: " << polys.size() << "\n"
1960 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1961   Операция — stdcout << polys[i] << "\n"
1963 Операция — stdcout << "done testing polygon formation\n"
1964 Возвращает true
```

<a id="sym-1727187"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationSelfTouch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 1968 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationSelfTouch2(stream_type & stdcout)
```

AST · строки 1968–2005

```
1969 Операция — stdcout << "testing polygon formation self touch 2\n"
1970 Объявляет — polygon_arbitrary_formation pf(true);
1971 Объявляет — std::vector<polygon_data<Unit> > polys;
1972 Объявляет — std::vector<vertex_half_edge> data;
1973 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 0), 1))
1974 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
1976 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
1977 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(5, 10), -1))
1979 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(0, 0), -1))
1980 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(10, 5), -1))
1982 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(10, 0), 1))
1983 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(5, 5), 1))
1985 Вызывает data.push_back(vertex_half_edge(Point(5, 10), Point(4, 1), -1))
1986 Вызывает data.push_back(vertex_half_edge(Point(5, 10), Point(0, 10), 1))
1988 Вызывает data.push_back(vertex_half_edge(Point(4, 1), Point(5, 10), 1))
1989 Вызывает data.push_back(vertex_half_edge(Point(4, 1), Point(7, 2), -1))
1991 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(10, 5), -1))
1992 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(7, 2), 1))
1994 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(5, 5), -1))
1995 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(4, 1), 1))
1997 Вызывает polygon_sort(data.begin(), data.end())
1998 Вызывает pf.scan(polys, data.begin(), data.end())
1999 Операция — stdcout << "result size: " << polys.size() << "\n"
2000 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2001   Операция — stdcout << polys[i] << "\n"
2003 Операция — stdcout << "done testing polygon formation\n"
2004 Возвращает true
```

<a id="sym-1727188"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationSelfTouch3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2008 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationSelfTouch3(stream_type & stdcout)
```

AST · строки 2008–2045

```
2009 Операция — stdcout << "testing polygon formation self touch 3\n"
2010 Объявляет — polygon_arbitrary_formation pf(true);
2011 Объявляет — std::vector<polygon_data<Unit> > polys;
2012 Объявляет — std::vector<vertex_half_edge> data;
2013 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 0), 1))
2014 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
2016 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
2017 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(6, 10), -1))
2019 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(0, 0), -1))
2020 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(10, 5), -1))
2022 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(10, 0), 1))
2023 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(5, 5), 1))
2025 Вызывает data.push_back(vertex_half_edge(Point(6, 10), Point(4, 1), -1))
2026 Вызывает data.push_back(vertex_half_edge(Point(6, 10), Point(0, 10), 1))
2028 Вызывает data.push_back(vertex_half_edge(Point(4, 1), Point(6, 10), 1))
2029 Вызывает data.push_back(vertex_half_edge(Point(4, 1), Point(7, 2), -1))
2031 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(10, 5), -1))
2032 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(7, 2), 1))
2034 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(5, 5), -1))
2035 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(4, 1), 1))
2037 Вызывает polygon_sort(data.begin(), data.end())
2038 Вызывает pf.scan(polys, data.begin(), data.end())
2039 Операция — stdcout << "result size: " << polys.size() << "\n"
2040 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2041   Операция — stdcout << polys[i] << "\n"
2043 Операция — stdcout << "done testing polygon formation\n"
2044 Возвращает true
```

<a id="sym-1727189"></a>

## boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationColinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2048 · function

```
bool boost::polygon::polygon_arbitrary_formation::testPolygonArbitraryFormationColinear(stream_type & stdcout)
```

AST · строки 2048–2073

```
2049 Операция — stdcout << "testing polygon formation colinear 3\n"
2050 Операция — stdcout << "Polygon Set Data { <-3 2, -2 2>:1 <-3 2, -1 4>:-1 <-2 2, 0 2>:1 <-1 4, 0 2>:-1 } \n"
2051 Объявляет — polygon_arbitrary_formation pf(true);
2052 Объявляет — std::vector<polygon_data<Unit> > polys;
2053 Объявляет — std::vector<vertex_half_edge> data;
2054 Вызывает data.push_back(vertex_half_edge(Point(-3, 2), Point(-2, 2), 1))
2055 Вызывает data.push_back(vertex_half_edge(Point(-2, 2), Point(-3, 2), -1))
2057 Вызывает data.push_back(vertex_half_edge(Point(-3, 2), Point(-1, 4), -1))
2058 Вызывает data.push_back(vertex_half_edge(Point(-1, 4), Point(-3, 2), 1))
2060 Вызывает data.push_back(vertex_half_edge(Point(-2, 2), Point(0, 2), 1))
2061 Вызывает data.push_back(vertex_half_edge(Point(0, 2), Point(-2, 2), -1))
2063 Вызывает data.push_back(vertex_half_edge(Point(-1, 4), Point(0, 2), -1))
2064 Вызывает data.push_back(vertex_half_edge(Point(0, 2), Point(-1, 4), 1))
2065 Вызывает polygon_sort(data.begin(), data.end())
2066 Вызывает pf.scan(polys, data.begin(), data.end())
2067 Операция — stdcout << "result size: " << polys.size() << "\n"
2068 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2069   Операция — stdcout << polys[i] << "\n"
2071 Операция — stdcout << "done testing polygon formation\n"
2072 Возвращает true
```

<a id="sym-1727190"></a>

## boost::polygon::polygon_arbitrary_formation::testSegmentIntersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2076 · function

```
bool boost::polygon::polygon_arbitrary_formation::testSegmentIntersection(stream_type & stdcout)
```

AST · строки 2076–2121

```
2077 Операция — stdcout << "testing segment intersection\n"
2078 Объявляет — half_edge he1, he2;
2079 Записывает в he1.first значение Point(0, 0)
2080 Записывает в he1.second значение Point(10, 10)
2081 Записывает в he2.first значение Point(0, 0)
2082 Записывает в he2.second значение Point(10, 20)
2083 Объявляет — Point result;
2084 Объявляет — bool b = scanline_base<Unit>::compute_intersection(result, he1, he2);
2085 Если (!b || result != Point(0, 0))
2085   Возвращает false
2086 Записывает в he1.first значение Point(0, 10)
2087 Записывает в b значение scanline_base<Unit>::compute_intersection(result, he1, he2)
2088 Если (!b || result != Point(5, 10))
2088   Возвращает false
2089 Записывает в he1.first значение Point(0, 11)
2090 Записывает в b значение scanline_base<Unit>::compute_intersection(result, he1, he2)
2091 Если (!b || result != Point(5, 10))
2091   Возвращает false
2092 Записывает в he1.first значение Point(0, 0)
2093 Записывает в he1.second значение Point(1, 9)
2094 Записывает в he2.first значение Point(0, 9)
2095 Записывает в he2.second значение Point(1, 0)
2096 Записывает в b значение scanline_base<Unit>::compute_intersection(result, he1, he2)
2097 Если (!b || result != Point(0, 4))
2097   Возвращает false
2099 Записывает в he1.first значение Point(0, -10)
2100 Записывает в he1.second значение Point(1, -1)
2101 Записывает в he2.first значение Point(0, -1)
2102 Записывает в he2.second значение Point(1, -10)
2103 Записывает в b значение scanline_base<Unit>::compute_intersection(result, he1, he2)
2104 Если (!b || result != Point(0, -5))
2104   Возвращает false
2105 Записывает в he1.first значение Point((std::numeric_limits<int>::max)(), (std::numeric_limits<int>::max)()-1)
2106 Записывает в he1.second значение Point((std::numeric_limits<int>::min)(), (std::numeric_limits<int>::max)())
2108 Записывает в he2.first значение Point((std::numeric_limits<int>::max)()-1, (std::numeric_limits<int>::max)())
2109 Записывает в he2.second значение Point((std::numeric_limits<int>::max)(), (std::numeric_limits<int>::min)())
2111 Записывает в b значение scanline_base<Unit>::compute_intersection(result, he1, he2)
2113 Записывает в he1.first значение Point(1000, 2000)
2114 Записывает в he1.second значение Point(1010, 2010)
2115 Записывает в he2.first значение Point(1000, 2000)
2116 Записывает в he2.second значение Point(1010, 2020)
2117 Записывает в b значение scanline_base<Unit>::compute_intersection(result, he1, he2)
2118 Если (!b || result != Point(1000, 2000))
2118   Возвращает false
2120 Возвращает b
```

<a id="sym-1727191"></a>

## boost::polygon::poly_line_arbitrary_hole_data::poly_line_arbitrary_hole_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2138 · function

```
boost::polygon::poly_line_arbitrary_hole_data::poly_line_arbitrary_hole_data()
```

AST · строки 2138–2138

```
2138 Инициализирует — : p_(0)
2138 Пустое тело функции.
```

<a id="sym-1727192"></a>

## boost::polygon::poly_line_arbitrary_hole_data::poly_line_arbitrary_hole_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2139 · function

```
boost::polygon::poly_line_arbitrary_hole_data::poly_line_arbitrary_hole_data(active_tail_arbitrary * p)
```

AST · строки 2139–2139

```
2139 Инициализирует — : p_(p)
2139 Пустое тело функции.
```

<a id="sym-1727193"></a>

## boost::polygon::poly_line_arbitrary_hole_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2141 · function

```
iterator boost::polygon::poly_line_arbitrary_hole_data::begin() const
```

AST · строки 2141–2141

```
2141 Возвращает p_->getTail()->begin()
```

<a id="sym-1727194"></a>

## boost::polygon::poly_line_arbitrary_hole_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2142 · function

```
iterator boost::polygon::poly_line_arbitrary_hole_data::end() const
```

AST · строки 2142–2142

```
2142 Возвращает p_->getTail()->end()
```

<a id="sym-1727195"></a>

## boost::polygon::poly_line_arbitrary_hole_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2143 · function

```
std::size_t boost::polygon::poly_line_arbitrary_hole_data::size() const
```

AST · строки 2143–2143

```
2143 Возвращает 0
```

<a id="sym-1727196"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2171 · function

```
boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::iterator_holes_type()
```

AST · строки 2171–2171

```
2171 Инициализирует — : hole_(), itr_()
2171 Пустое тело функции.
```

<a id="sym-1727197"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2172 · function

```
boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::iterator_holes_type(typename active_tail_arbitrary::iteratorHoles itr)
```

AST · строки 2172–2172

```
2172 Инициализирует — : hole_(), itr_(itr)
2172 Пустое тело функции.
```

<a id="sym-1727198"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2173 · function

```
boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::iterator_holes_type(const iterator_holes_type & that)
```

AST · строки 2173–2173

```
2173 Инициализирует — : hole_(that.hole_), itr_(that.itr_)
2173 Пустое тело функции.
```

<a id="sym-1727199"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2174 · function

```
iterator_holes_type & boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator =(const iterator_holes_type & that)
```

Границы Ctags · строки 2174–2177

```
2175 Записывает в itr_ значение that.itr_
2176 Возвращает *this
```

<a id="sym-1727200"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2178 · function

```
bool boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator ==(const iterator_holes_type & that)
```

Результат определяет оператор == для левого операнда itr_ и правого операнда that.itr_.

AST · строки 2178–2178

```
2178 Возвращает itr_ == that.itr_
```

<a id="sym-1727201"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2179 · function

```
bool boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator !=(const iterator_holes_type & that)
```

Результат определяет оператор != для левого операнда itr_ и правого операнда that.itr_.

AST · строки 2179–2179

```
2179 Возвращает itr_ != that.itr_
```

<a id="sym-1727202"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2180 · function

```
iterator_holes_type & boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator ++()
```

Границы Ctags · строки 2180–2183

```
2181 Операция — ++itr_
2182 Возвращает *this
```

<a id="sym-1727203"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2184 · function

```
const iterator_holes_type boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator ++(int)
```

AST · строки 2184–2188

```
2185 Объявляет — iterator_holes_type tmp = *this;
2186 Операция — ++(*this)
2187 Возвращает tmp
```

<a id="sym-1727204"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2189 · function

```
reference boost::polygon::poly_line_arbitrary_polygon_data::iterator_holes_type::operator *()
```

AST · строки 2189–2192

```
2190 Записывает в hole_ значение holeType(*itr_)
2191 Возвращает hole_
```

<a id="sym-1727205"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::poly_line_arbitrary_polygon_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2197 · function

```
boost::polygon::poly_line_arbitrary_polygon_data::poly_line_arbitrary_polygon_data()
```

AST · строки 2197–2197

```
2197 Инициализирует — : p_(0)
2197 Пустое тело функции.
```

<a id="sym-1727206"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::poly_line_arbitrary_polygon_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2198 · function

```
boost::polygon::poly_line_arbitrary_polygon_data::poly_line_arbitrary_polygon_data(active_tail_arbitrary * p)
```

AST · строки 2198–2198

```
2198 Инициализирует — : p_(p)
2198 Пустое тело функции.
```

<a id="sym-1727207"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2200 · function

```
iterator_type boost::polygon::poly_line_arbitrary_polygon_data::begin() const
```

AST · строки 2200–2200

```
2200 Возвращает p_->getTail()->begin()
```

<a id="sym-1727208"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2201 · function

```
iterator_type boost::polygon::poly_line_arbitrary_polygon_data::end() const
```

AST · строки 2201–2201

```
2201 Возвращает p_->getTail()->end()
```

<a id="sym-1727209"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2204 · function

```
iterator_holes_type boost::polygon::poly_line_arbitrary_polygon_data::begin_holes() const
```

AST · строки 2204–2204

```
2204 Возвращает iterator_holes_type(p_->getHoles().begin())
```

<a id="sym-1727210"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2205 · function

```
iterator_holes_type boost::polygon::poly_line_arbitrary_polygon_data::end_holes() const
```

AST · строки 2205–2205

```
2205 Возвращает iterator_holes_type(p_->getHoles().end())
```

<a id="sym-1727211"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2206 · function

```
active_tail_arbitrary * boost::polygon::poly_line_arbitrary_polygon_data::yield()
```

AST · строки 2206–2206

```
2206 Возвращает p_
```

<a id="sym-1727212"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2208 · function

```
std::size_t boost::polygon::poly_line_arbitrary_polygon_data::size_holes() const
```

AST · строки 2208–2208

```
2208 Возвращает 0
```

<a id="sym-1727213"></a>

## boost::polygon::poly_line_arbitrary_polygon_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2209 · function

```
std::size_t boost::polygon::poly_line_arbitrary_polygon_data::size() const
```

AST · строки 2209–2209

```
2209 Возвращает 0
```

<a id="sym-1727214"></a>

## boost::polygon::trapezoid_arbitrary_formation::trapezoid_arbitrary_formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2242 · function

```
boost::polygon::trapezoid_arbitrary_formation::trapezoid_arbitrary_formation()
```

AST · строки 2242–2242

```
2242 Инициализирует — : polygon_arbitrary_formation<Unit>()
2242 Пустое тело функции.
```

<a id="sym-1727215"></a>

## boost::polygon::trapezoid_arbitrary_formation::trapezoid_arbitrary_formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2243 · function

```
boost::polygon::trapezoid_arbitrary_formation::trapezoid_arbitrary_formation(const trapezoid_arbitrary_formation & that)
```

AST · строки 2243–2243

```
2243 Инициализирует — : polygon_arbitrary_formation<Unit>(that)
2243 Пустое тело функции.
```

<a id="sym-1727216"></a>

## boost::polygon::trapezoid_arbitrary_formation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2244 · function

```
trapezoid_arbitrary_formation & boost::polygon::trapezoid_arbitrary_formation::operator =(const trapezoid_arbitrary_formation & that)
```

Границы Ctags · строки 2244–2247

```
2245 Записывает в * static_cast<polygon_arbitrary_formation<Unit>*>(this) значение * static_cast<polygon_arbitrary_formation<Unit>*>(&that)
2246 Возвращает *this
```

<a id="sym-1727217"></a>

## boost::polygon::trapezoid_arbitrary_formation::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2254 · function

```
void boost::polygon::trapezoid_arbitrary_formation::scan(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 2254–2265

```
2256 Цикл с условием — while(inputBegin != inputEnd)
2258   Записывает в polygon_arbitrary_formation<Unit>::x_ значение (*inputBegin).pt.get(HORIZONTAL)
2262   Записывает в inputBegin значение processEvent_(output, inputBegin, inputEnd)
```

<a id="sym-1727218"></a>

## boost::polygon::trapezoid_arbitrary_formation::getVerticalPair_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2269 · function

```
void boost::polygon::trapezoid_arbitrary_formation::getVerticalPair_(std::pair<active_tail_arbitrary *,active_tail_arbitrary * > & verticalPair,iterator previter)
```

AST · строки 2269–2281

```
2272 Объявляет — active_tail_arbitrary* iterTail = (*previter).second;
2273 Объявляет — Point prevPoint(polygon_arbitrary_formation<Unit>::x_, convert_high_precision_type<Unit>(previter->first.evalAtX(polygon_arbitrary_formation<Unit>::x_)));
2275 Вызывает iterTail->pushPoint(prevPoint)
2276 Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> tailPair = active_tail_arbitrary::createActiveTailsAsPair(prevPoint, true, 0, false);
2278 Записывает в verticalPair.first значение iterTail
2279 Записывает в verticalPair.second значение tailPair.first
2280 Записывает в (*previter).second значение tailPair.second
```

<a id="sym-1727219"></a>

## boost::polygon::trapezoid_arbitrary_formation::processPoint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2285 · function

```
std::pair<std::pair<Point,int>,active_tail_arbitrary * > boost::polygon::trapezoid_arbitrary_formation::processPoint_(cT & output,cT2 & elements,std::pair<active_tail_arbitrary *,active_tail_arbitrary * > & verticalPair,iterator previter,Point point,incoming_count & counts_from_scanline,vertex_arbitrary_count & incoming_count)
```

AST · строки 2285–2590

```
2291 Объявляет — std::vector<int> counts;
2292 Объявляет — std::vector<int> incoming;
2293 Объявляет — std::vector<active_tail_arbitrary*> tails;
2294 Вызывает counts.reserve(counts_from_scanline.size())
2295 Вызывает tails.reserve(counts_from_scanline.size())
2296 Вызывает incoming.reserve(incoming_count.size())
2297 Цикл — for(std::size_t i = 0; i < counts_from_scanline.size(); ++i)
2298   Вызывает counts.push_back(counts_from_scanline[i].first.second)
2299   Вызывает tails.push_back(counts_from_scanline[i].second)
2301 Цикл — for(std::size_t i = 0; i < incoming_count.size(); ++i)
2302   Вызывает incoming.push_back(incoming_count[i].second)
2303   Если (incoming_count[i].first < point)
2304     Записывает в incoming.back() значение 0
2308 Объявляет — active_tail_arbitrary* returnValue = 0;
2309 Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> verticalPairOut;
2310 Записывает в verticalPairOut.first значение 0
2311 Записывает в verticalPairOut.second значение 0
2312 Объявляет — std::pair<Point, int> returnCount(Point(0, 0), 0);
2313 Объявляет — int i_size_less_1 = (int)(incoming.size()) -1;
2314 Объявляет — int c_size_less_1 = (int)(counts.size()) -1;
2315 Объявляет — int i_size = incoming.size();
2316 Объявляет — int c_size = counts.size();
2318 Объявляет — bool have_vertical_tail_from_below = false;
2319 Если (c_size && scanline_base<Unit>::is_vertical(counts_from_scanline.back().first.first))
2321   Записывает в have_vertical_tail_from_below значение true
2334 Цикл — for(int i = 0; i < c_size_less_1; ++i)
2336   Если (counts[i] == -1)
2338     Цикл — for(int j = i + 1; j < c_size; ++j)
2340       Если (counts[j])
2341         Если (counts[j] == 1)
2344           Вызывает active_tail_arbitrary::joinChains(point, tails[i], tails[j], true, output)
2345           Записывает в counts[i] значение 0
2346           Записывает в counts[j] значение 0
2347           Записывает в tails[i] значение 0
2348           Записывает в tails[j] значение 0
2350         Выходит из ближайшего цикла или switch — break;
2359 Цикл — for(int i = 0; i < i_size_less_1; ++i)
2361   Если (incoming[i] == 1)
2363     Цикл — for(int j = i + 1; j < i_size; ++j)
2365       Если (incoming[j])
2367         Если (incoming[j] == -1)
2370           Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> tailPair = active_tail_arbitrary::createActiveTailsAsPair(point, true, 0, polygon_arbitrary_formation<Unit>::fractureHoles_ != 0);
2374           Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
2376             Записывает в returnValue значение tailPair.first
2377             Записывает в returnCount.first значение point
2378             Записывает в returnCount.second значение 1
2379           Иначе
2382             Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, -1), tailPair.first))
2388           Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[i].first, 1), tailPair.second))
2391           Записывает в incoming[i] значение 0
2392           Записывает в incoming[j] значение 0
2394         Выходит из ближайшего цикла или switch — break;
2406 Цикл — for(int i = 0; i < c_size; ++i)
2408   Если (counts[i] != 0)
2409     Если (counts[i] == 1)
2411       Цикл — for(int j = i_size_less_1; j >= 0; --j)
2412         Если (incoming[j] != 0)
2413           Если (incoming[j] == 1)
2417             Вызывает tails[i]->pushPoint(point)
2419             Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
2420               Записывает в returnValue значение tails[i]
2421               Записывает в returnCount.first значение point
2422               Записывает в returnCount.second значение -1
2423             Иначе
2424               Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> tailPair = active_tail_arbitrary::createActiveTailsAsPair(point, true, 0, false);
2426               Записывает в verticalPairOut.first значение tails[i]
2427               Записывает в verticalPairOut.second значение tailPair.first
2428               Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), tailPair.second))
2432             Записывает в tails[i] значение 0
2433             Записывает в counts[i] значение 0
2434             Записывает в incoming[j] значение 0
2436           Выходит из ближайшего цикла или switch — break;
2440     Выходит из ближайшего цикла или switch — break;
2447 Цикл — for(int i = c_size_less_1; i >= 0; --i)
2449   Если (counts[i] != 0)
2450     Если (counts[i] == -1)
2451       Цикл — for(int j = 0; j < i_size; ++j)
2452         Если (incoming[j] != 0)
2453           Если (incoming[j] == -1)
2458             Если (i == c_size_less_1 && counts_from_scanline[i].first.first.first.get(HORIZONTAL) == point.get(HORIZONTAL))
2462               Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
2464                 Записывает в returnValue значение tails[i]
2465                 Записывает в returnCount.first значение point
2466                 Записывает в returnCount.second значение 1
2467               Иначе
2468                 Вызывает tails[i]->pushPoint(point)
2469                 Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), tails[i]))
2473             Иначе
2473               Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
2476                 Если (verticalPair.first == 0)
2477                   Вызывает getVerticalPair_(verticalPair, previter)
2479                 Вызывает active_tail_arbitrary::joinChains(point, tails[i], verticalPair.first, true, output)
2480                 Записывает в returnValue значение verticalPair.second
2481                 Записывает в returnCount.first значение point
2482                 Записывает в returnCount.second значение 1
2483               Иначе
2485                 Если (verticalPair.first == 0)
2486                   Вызывает getVerticalPair_(verticalPair, previter)
2488                 Вызывает active_tail_arbitrary::joinChains(point, tails[i], verticalPair.first, true, output)
2489                 Вызывает verticalPair.second->pushPoint(point)
2490                 Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), verticalPair.second))
2494             Записывает в tails[i] значение 0
2495             Записывает в counts[i] значение 0
2496             Записывает в incoming[j] значение 0
2498           Выходит из ближайшего цикла или switch — break;
2502     Выходит из ближайшего цикла или switch — break;
2510 Цикл — for(int i = 0; i < c_size_less_1; ++i)
2511   Если (counts[i] != 0)
2512     Цикл — for(int j = i+1; j < c_size; ++j)
2513       Если (counts[j] != 0)
2516         Вызывает tails[i]->pushPoint(point)
2517         Записывает в verticalPairOut.first значение tails[i]
2518         Если (j == c_size_less_1 && counts_from_scanline[j].first.first.first.get(HORIZONTAL) == point.get(HORIZONTAL))
2521           Записывает в verticalPairOut.second значение tails[j]
2522         Иначе
2524           Если (verticalPair.first == 0)
2525             Вызывает getVerticalPair_(verticalPair, previter)
2527           Вызывает active_tail_arbitrary::joinChains(point, tails[j], verticalPair.first, true, output)
2528           Записывает в verticalPairOut.second значение verticalPair.second
2530         Записывает в tails[i] значение 0
2531         Записывает в tails[j] значение 0
2532         Записывает в counts[i] значение 0
2533         Записывает в counts[j] значение 0
2534         Выходит из ближайшего цикла или switch — break;
2537     Выходит из ближайшего цикла или switch — break;
2543 Цикл — for(int i = 0; i < i_size_less_1; ++i)
2544   Если (incoming[i] != 0)
2545     Цикл — for(int j = i+1; j < i_size; ++j)
2546       Если (incoming[j] != 0)
2549         Если (verticalPair.first == 0)
2550           Вызывает getVerticalPair_(verticalPair, previter)
2552         Вызывает verticalPair.second->pushPoint(point)
2553         Если (j == i_size_less_1 && incoming_count[j].first.get(HORIZONTAL) == point.get(HORIZONTAL))
2555           Записывает в returnValue значение verticalPair.first
2556           Записывает в returnCount.first значение point
2557           Записывает в returnCount.second значение -1
2558         Иначе
2559           Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> tailPair = active_tail_arbitrary::createActiveTailsAsPair(point, false, 0, false);
2561           Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[j].first, incoming[j]), tailPair.second))
2564           Записывает в verticalPairOut.second значение tailPair.first
2565           Записывает в verticalPairOut.first значение verticalPair.first
2567         Вызывает elements.push_back(std::pair<vertex_half_edge, active_tail_arbitrary*>(vertex_half_edge(point, incoming_count[i].first, incoming[i]), verticalPair.second))
2570         Записывает в incoming[i] значение 0
2571         Записывает в incoming[j] значение 0
2572         Выходит из ближайшего цикла или switch — break;
2575     Выходит из ближайшего цикла или switch — break;
2579 Если (have_vertical_tail_from_below)
2580   Если (tails.back())
2581     Вызывает tails.back()->pushPoint(point)
2582     Записывает в returnValue значение tails.back()
2583     Записывает в returnCount.first значение point
2584     Записывает в returnCount.second значение counts.back()
2587 Записывает в verticalPair значение verticalPairOut
2589 Возвращает std::pair<std::pair<Point, int>, active_tail_arbitrary*>(returnCount, returnValue)
```

<a id="sym-1727220"></a>

## boost::polygon::trapezoid_arbitrary_formation::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2592 · function

```
void boost::polygon::trapezoid_arbitrary_formation::print(const vertex_arbitrary_count & count)
```

AST · строки 2592–2598

```
2593 Цикл — for(unsigned i = 0; i < count.size(); ++i)
```

<a id="sym-1727221"></a>

## boost::polygon::trapezoid_arbitrary_formation::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2600 · function

```
void boost::polygon::trapezoid_arbitrary_formation::print(const scanline_data & data)
```

AST · строки 2600–2604

```
2601 Цикл — for(typename scanline_data::const_iterator itr = data.begin(); itr != data.end(); ++itr)
```

<a id="sym-1727222"></a>

## boost::polygon::trapezoid_arbitrary_formation::processEvent_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2607 · function

```
iT boost::polygon::trapezoid_arbitrary_formation::processEvent_(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 2607–2731

```
2610 Записывает в polygon_arbitrary_formation<Unit>::justBefore_ значение true
2614 Объявляет — active_tail_arbitrary* verticalTail = 0;
2615 Объявляет — std::pair<active_tail_arbitrary*, active_tail_arbitrary*> verticalPair;
2616 Объявляет — std::pair<Point, int> verticalCount(Point(0, 0), 0);
2617 Объявляет — iT currentIter = inputBegin;
2618 Объявляет — std::vector<iterator> elementIters;
2619 Объявляет — std::vector<std::pair<vertex_half_edge, active_tail_arbitrary*> > elements;
2620 Цикл с условием — while(currentIter != inputEnd && currentIter->pt.get(HORIZONTAL) == polygon_arbitrary_formation<Unit>::x_)
2622   Объявляет — Unit currentY = (*currentIter).pt.get(VERTICAL);
2626   Объявляет — iterator iter = this->lookUp_(currentY);
2629   Объявляет — incoming_count counts_from_scanline;
2633   Объявляет — iterator previter = iter;
2634   Если (previter != polygon_arbitrary_formation<Unit>::scanData_.end() && previter->first.evalAtX(polygon_arbitrary_formation<Unit>::x_) >= currentY && previter != polygon_arbitrary_formation<Unit>::scanData_.begin())
2637     Операция — --previter
2638   Цикл с условием — while(iter != polygon_arbitrary_formation<Unit>::scanData_.end() && ((iter->first.pt.x() == polygon_arbitrary_formation<Unit>::x_ && iter->first.pt.y() == currentY) || (iter->first.other_pt.x() == polygon_arbitrary_formation<Unit>::x_ && iter->first.other_pt.y() == currentY)))
2643     Вызывает elementIters.push_back(iter)
2644     Вызывает counts_from_scanline.push_back(std::pair<std::pair<std::pair<Point, Point>, int>, active_tail_arbitrary*> (std::pair<std::pair<Point, Point>, int>(std::pair<Point, Point>(iter->first.pt, iter->first.other_pt), iter->first.count), iter->second))
2649     Операция — ++iter
2651   Объявляет — Point currentPoint(polygon_arbitrary_formation<Unit>::x_, currentY);
2653   Вызывает this->sort_incoming_count(counts_from_scanline, currentPoint)
2655   Объявляет — vertex_arbitrary_count incoming;
2657   Тело цикла — do
2659     Объявляет — const vertex_half_edge& elem = *currentIter;
2660     Вызывает incoming.push_back(std::pair<Point, int>(elem.other_pt, elem.count))
2661     Операция — ++currentIter
2657   Условие продолжения — (currentIter != inputEnd && currentIter->pt.get(VERTICAL) == currentY && currentIter->pt.get(HORIZONTAL) == polygon_arbitrary_formation<Unit>::x_)
2665   Вызывает this->sort_vertex_arbitrary_count(incoming, currentPoint)
2670   Объявляет — vertex_arbitrary_count tmp;
2671   Вызывает tmp.reserve(incoming.size())
2672   Цикл — for(std::size_t i = 0; i < incoming.size(); ++i)
2673     Если (currentPoint < incoming[i].first)
2674       Вызывает tmp.push_back(incoming[i])
2677   Вызывает incoming.swap(tmp)
2682   Если (verticalTail)
2685     Вызывает counts_from_scanline.push_back(std::pair<std::pair<std::pair<Point, Point>, int>, active_tail_arbitrary*> (std::pair<std::pair<Point, Point>, int>(std::pair<Point, Point>(verticalCount.first, currentPoint), -verticalCount.second), verticalTail))
2691   Если (!incoming.empty() && incoming.back().first.get(HORIZONTAL) == polygon_arbitrary_formation<Unit>::x_)
2693     Обновляет incoming.back().second операцией *= с -1
2696   Объявляет — std::pair<std::pair<Point, int>, active_tail_arbitrary*> result = processPoint_(output, elements, verticalPair, previter, Point(polygon_arbitrary_formation<Unit>::x_, currentY), counts_from_scanline, incoming);
2697   Записывает в verticalCount значение result.first
2698   Записывает в verticalTail значение result.second
2699   Если (verticalPair.first != 0 && iter != polygon_arbitrary_formation<Unit>::scanData_.end() && (currentIter == inputEnd || currentIter->pt.x() != polygon_arbitrary_formation<Unit>::x_ || currentIter->pt.y() > (*iter).first.evalAtX(polygon_arbitrary_formation<Unit>::x_)))
2703     Объявляет — active_tail_arbitrary* tailabove = (*iter).second;
2704     Объявляет — Point point(polygon_arbitrary_formation<Unit>::x_, convert_high_precision_type<Unit>((*iter).first.evalAtX(polygon_arbitrary_formation<Unit>::x_)));
2706     Вызывает verticalPair.second->pushPoint(point)
2707     Вызывает active_tail_arbitrary::joinChains(point, tailabove, verticalPair.first, true, output)
2708     Записывает в (*iter).second значение verticalPair.second
2709     Записывает в verticalPair.first значение 0
2710     Записывает в verticalPair.second значение 0
2715 Цикл — for(typename std::vector<iterator>::iterator iter = elementIters.begin(); iter != elementIters.end(); ++iter)
2718   Вызывает polygon_arbitrary_formation<Unit>::scanData_.erase(*iter)
2721 Записывает в polygon_arbitrary_formation<Unit>::justBefore_ значение false
2724 Цикл — for(typename std::vector<std::pair<vertex_half_edge, active_tail_arbitrary*> >::iterator iter = elements.begin(); iter != elements.end(); ++iter)
2727   Вызывает polygon_arbitrary_formation<Unit>::scanData_.insert(polygon_arbitrary_formation<Unit>::scanData_.end(), *iter)
2730 Возвращает currentIter
```

<a id="sym-1727223"></a>

## boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationRect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2734 · function

```
bool boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationRect(stream_type & stdcout)
```

AST · строки 2734–2755

```
2735 Операция — stdcout << "testing trapezoid formation\n"
2736 Объявляет — trapezoid_arbitrary_formation pf;
2737 Объявляет — std::vector<polygon_data<Unit> > polys;
2738 Объявляет — std::vector<vertex_half_edge> data;
2739 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 0), 1))
2740 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
2741 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
2742 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(10, 10), -1))
2743 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(0, 0), -1))
2744 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(10, 10), -1))
2745 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(10, 0), 1))
2746 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(0, 10), 1))
2747 Вызывает polygon_sort(data.begin(), data.end())
2748 Вызывает pf.scan(polys, data.begin(), data.end())
2749 Операция — stdcout << "result size: " << polys.size() << "\n"
2750 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2751   Операция — stdcout << polys[i] << "\n"
2753 Операция — stdcout << "done testing trapezoid formation\n"
2754 Возвращает true
```

<a id="sym-1727224"></a>

## boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationP1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2757 · function

```
bool boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationP1(stream_type & stdcout)
```

AST · строки 2757–2778

```
2758 Операция — stdcout << "testing trapezoid formation P1\n"
2759 Объявляет — trapezoid_arbitrary_formation pf;
2760 Объявляет — std::vector<polygon_data<Unit> > polys;
2761 Объявляет — std::vector<vertex_half_edge> data;
2762 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 10), 1))
2763 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
2764 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
2765 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(10, 20), -1))
2766 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(0, 0), -1))
2767 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(10, 20), -1))
2768 Вызывает data.push_back(vertex_half_edge(Point(10, 20), Point(10, 10), 1))
2769 Вызывает data.push_back(vertex_half_edge(Point(10, 20), Point(0, 10), 1))
2770 Вызывает polygon_sort(data.begin(), data.end())
2771 Вызывает pf.scan(polys, data.begin(), data.end())
2772 Операция — stdcout << "result size: " << polys.size() << "\n"
2773 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2774   Операция — stdcout << polys[i] << "\n"
2776 Операция — stdcout << "done testing trapezoid formation\n"
2777 Возвращает true
```

<a id="sym-1727225"></a>

## boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationP2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2780 · function

```
bool boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationP2(stream_type & stdcout)
```

AST · строки 2780–2801

```
2781 Операция — stdcout << "testing trapezoid formation P2\n"
2782 Объявляет — trapezoid_arbitrary_formation pf;
2783 Объявляет — std::vector<polygon_data<Unit> > polys;
2784 Объявляет — std::vector<vertex_half_edge> data;
2785 Вызывает data.push_back(vertex_half_edge(Point(-3, 1), Point(2, -4), 1))
2786 Вызывает data.push_back(vertex_half_edge(Point(-3, 1), Point(-2, 2), -1))
2787 Вызывает data.push_back(vertex_half_edge(Point(-2, 2), Point(2, 4), -1))
2788 Вызывает data.push_back(vertex_half_edge(Point(-2, 2), Point(-3, 1), 1))
2789 Вызывает data.push_back(vertex_half_edge(Point(2, -4), Point(-3, 1), -1))
2790 Вызывает data.push_back(vertex_half_edge(Point(2, -4), Point(2, 4), -1))
2791 Вызывает data.push_back(vertex_half_edge(Point(2, 4), Point(-2, 2), 1))
2792 Вызывает data.push_back(vertex_half_edge(Point(2, 4), Point(2, -4), 1))
2793 Вызывает polygon_sort(data.begin(), data.end())
2794 Вызывает pf.scan(polys, data.begin(), data.end())
2795 Операция — stdcout << "result size: " << polys.size() << "\n"
2796 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2797   Операция — stdcout << polys[i] << "\n"
2799 Операция — stdcout << "done testing trapezoid formation\n"
2800 Возвращает true
```

<a id="sym-1727226"></a>

## boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationPolys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2804 · function

```
bool boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationPolys(stream_type & stdcout)
```

AST · строки 2804–2851

```
2805 Операция — stdcout << "testing trapezoid formation polys\n"
2806 Объявляет — trapezoid_arbitrary_formation pf;
2807 Объявляет — std::vector<polygon_with_holes_data<Unit> > polys;
2810 Объявляет — std::vector<vertex_half_edge> data;
2811 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(100, 1), 1))
2812 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(1, 100), -1))
2813 Вызывает data.push_back(vertex_half_edge(Point(1, 100), Point(0, 0), 1))
2814 Вызывает data.push_back(vertex_half_edge(Point(1, 100), Point(101, 101), -1))
2815 Вызывает data.push_back(vertex_half_edge(Point(100, 1), Point(0, 0), -1))
2816 Вызывает data.push_back(vertex_half_edge(Point(100, 1), Point(101, 101), 1))
2817 Вызывает data.push_back(vertex_half_edge(Point(101, 101), Point(100, 1), -1))
2818 Вызывает data.push_back(vertex_half_edge(Point(101, 101), Point(1, 100), 1))
2820 Вызывает data.push_back(vertex_half_edge(Point(2, 2), Point(10, 2), -1))
2821 Вызывает data.push_back(vertex_half_edge(Point(2, 2), Point(2, 10), -1))
2822 Вызывает data.push_back(vertex_half_edge(Point(2, 10), Point(2, 2), 1))
2823 Вызывает data.push_back(vertex_half_edge(Point(2, 10), Point(10, 10), 1))
2824 Вызывает data.push_back(vertex_half_edge(Point(10, 2), Point(2, 2), 1))
2825 Вызывает data.push_back(vertex_half_edge(Point(10, 2), Point(10, 10), 1))
2826 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(10, 2), -1))
2827 Вызывает data.push_back(vertex_half_edge(Point(10, 10), Point(2, 10), -1))
2829 Вызывает data.push_back(vertex_half_edge(Point(2, 12), Point(10, 12), -1))
2830 Вызывает data.push_back(vertex_half_edge(Point(2, 12), Point(2, 22), -1))
2831 Вызывает data.push_back(vertex_half_edge(Point(2, 22), Point(2, 12), 1))
2832 Вызывает data.push_back(vertex_half_edge(Point(2, 22), Point(10, 22), 1))
2833 Вызывает data.push_back(vertex_half_edge(Point(10, 12), Point(2, 12), 1))
2834 Вызывает data.push_back(vertex_half_edge(Point(10, 12), Point(10, 22), 1))
2835 Вызывает data.push_back(vertex_half_edge(Point(10, 22), Point(10, 12), -1))
2836 Вызывает data.push_back(vertex_half_edge(Point(10, 22), Point(2, 22), -1))
2838 Вызывает polygon_sort(data.begin(), data.end())
2839 Вызывает pf.scan(polys, data.begin(), data.end())
2840 Операция — stdcout << "result size: " << polys.size() << "\n"
2841 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2842   Операция — stdcout << polys[i] << "\n"
2849 Операция — stdcout << "done testing trapezoid formation\n"
2850 Возвращает true
```

<a id="sym-1727227"></a>

## boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationSelfTouch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_arbitrary_formation.hpp, строка 2854 · function

```
bool boost::polygon::trapezoid_arbitrary_formation::testTrapezoidArbitraryFormationSelfTouch1(stream_type & stdcout)
```

AST · строки 2854–2893

```
2855 Операция — stdcout << "testing trapezoid formation self touch 1\n"
2856 Объявляет — trapezoid_arbitrary_formation pf;
2857 Объявляет — std::vector<polygon_data<Unit> > polys;
2858 Объявляет — std::vector<vertex_half_edge> data;
2859 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(10, 0), 1))
2860 Вызывает data.push_back(vertex_half_edge(Point(0, 0), Point(0, 10), 1))
2862 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(0, 0), -1))
2863 Вызывает data.push_back(vertex_half_edge(Point(0, 10), Point(5, 10), -1))
2865 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(0, 0), -1))
2866 Вызывает data.push_back(vertex_half_edge(Point(10, 0), Point(10, 5), -1))
2868 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(10, 0), 1))
2869 Вызывает data.push_back(vertex_half_edge(Point(10, 5), Point(5, 5), 1))
2871 Вызывает data.push_back(vertex_half_edge(Point(5, 10), Point(5, 5), 1))
2872 Вызывает data.push_back(vertex_half_edge(Point(5, 10), Point(0, 10), 1))
2874 Вызывает data.push_back(vertex_half_edge(Point(5, 2), Point(5, 5), -1))
2875 Вызывает data.push_back(vertex_half_edge(Point(5, 2), Point(7, 2), -1))
2877 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(5, 10), -1))
2878 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(5, 2), 1))
2879 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(10, 5), -1))
2880 Вызывает data.push_back(vertex_half_edge(Point(5, 5), Point(7, 2), 1))
2882 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(5, 5), -1))
2883 Вызывает data.push_back(vertex_half_edge(Point(7, 2), Point(5, 2), 1))
2885 Вызывает polygon_sort(data.begin(), data.end())
2886 Вызывает pf.scan(polys, data.begin(), data.end())
2887 Операция — stdcout << "result size: " << polys.size() << "\n"
2888 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2889   Операция — stdcout << polys[i] << "\n"
2891 Операция — stdcout << "done testing trapezoid formation\n"
2892 Возвращает true
```

<a id="sym-1727228"></a>

## boost::polygon::polygon_formation::PolyLine::PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 91 · prototype

```
boost::polygon::polygon_formation::PolyLine::PolyLine()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727358)

Комментарий исходника

```
default constructor (for preallocation)
```

<a id="sym-1727229"></a>

## boost::polygon::polygon_formation::PolyLine::PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 96 · prototype

```
boost::polygon::polygon_formation::PolyLine::PolyLine(orientation_2d orient,Unit coord,Side side)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727359)

Комментарий исходника

```
constructor that takes the orientation, coordiante and side to which there is solid
```

<a id="sym-1727230"></a>

## boost::polygon::polygon_formation::PolyLine::PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 99 · prototype

```
boost::polygon::polygon_formation::PolyLine::PolyLine(const PolyLine & pline)
```

Комментарий исходника

```
copy constructor
```

<a id="sym-1727231"></a>

## boost::polygon::polygon_formation::PolyLine::~PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 102 · prototype

```
boost::polygon::polygon_formation::PolyLine::~PolyLine()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727361)

Комментарий исходника

```
destructor
```

<a id="sym-1727232"></a>

## boost::polygon::polygon_formation::PolyLine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 105 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::operator =(const PolyLine & that)
```

Комментарий исходника

```
assignment operator
```

<a id="sym-1727233"></a>

## boost::polygon::polygon_formation::PolyLine::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 108 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::operator ==(const PolyLine & b) const
```

Комментарий исходника

```
equivalence operator
```

<a id="sym-1727234"></a>

## boost::polygon::polygon_formation::PolyLine::isValid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 113 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::isValid() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727364)

Комментарий исходника

```
valid PolyLine (only default constructed polylines are invalid.)
```

<a id="sym-1727235"></a>

## boost::polygon::polygon_formation::PolyLine::headOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 118 · prototype

```
orientation_2d boost::polygon::polygon_formation::PolyLine::headOrient() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727369)

Комментарий исходника

```
Orientation of Head
```

<a id="sym-1727236"></a>

## boost::polygon::polygon_formation::PolyLine::verticalHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 123 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::verticalHead() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727365)

Комментарий исходника

```
returns true if first coordinate is an X value (first segment is vertical)
```

<a id="sym-1727237"></a>

## boost::polygon::polygon_formation::PolyLine::tailOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 128 · prototype

```
orientation_2d boost::polygon::polygon_formation::PolyLine::tailOrient() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727368)

Комментарий исходника

```
returns the orientation_2d fo the tail
```

<a id="sym-1727238"></a>

## boost::polygon::polygon_formation::PolyLine::verticalTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 133 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::verticalTail() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727367)

Комментарий исходника

```
returns true if last coordinate is an X value (last segment is vertical)
```

<a id="sym-1727239"></a>

## boost::polygon::polygon_formation::PolyLine::oddLength

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 138 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::oddLength() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727366)

Комментарий исходника

```
retrun true if PolyLine has odd number of coordiantes
```

<a id="sym-1727240"></a>

## boost::polygon::polygon_formation::PolyLine::endConnectivity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 143 · prototype

```
End boost::polygon::polygon_formation::PolyLine::endConnectivity(End end) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727370)

Комментарий исходника

```
retrun the End of the other polyline that the specified end of this polyline is connected to
```

<a id="sym-1727241"></a>

## boost::polygon::polygon_formation::PolyLine::headToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 148 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::headToTail() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727371)

Комментарий исходника

```
retrun true if the head of this polyline is connect to the tail of a polyline
```

<a id="sym-1727242"></a>

## boost::polygon::polygon_formation::PolyLine::headToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 152 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::headToHead() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727372)

Комментарий исходника

```
retrun true if the head of this polyline is connect to the head of a polyline
```

<a id="sym-1727243"></a>

## boost::polygon::polygon_formation::PolyLine::tailToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 157 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::tailToTail() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727374)

Комментарий исходника

```
retrun true if the tail of this polyline is connect to the tail of a polyline
```

<a id="sym-1727244"></a>

## boost::polygon::polygon_formation::PolyLine::tailToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 161 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::tailToHead() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727373)

Комментарий исходника

```
retrun true if the tail of this polyline is connect to the head of a polyline
```

<a id="sym-1727245"></a>

## boost::polygon::polygon_formation::PolyLine::solidSide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 166 · prototype

```
Side boost::polygon::polygon_formation::PolyLine::solidSide() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727375)

Комментарий исходника

```
retrun the side on which there is solid for this polyline
```

<a id="sym-1727246"></a>

## boost::polygon::polygon_formation::PolyLine::solidToRight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 171 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::solidToRight() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727376)

Комментарий исходника

```
retrun true if there is solid to the right of this polyline
```

<a id="sym-1727247"></a>

## boost::polygon::polygon_formation::PolyLine::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 176 · prototype

```
bool boost::polygon::polygon_formation::PolyLine::active() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727377)

Комментарий исходника

```
returns true if the polyline tail is not connected
```

<a id="sym-1727248"></a>

## boost::polygon::polygon_formation::PolyLine::pushCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 181 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::pushCoordinate(Unit coord)
```

Комментарий исходника

```
adds a coordinate value to the end of the polyline changing the tail orientation
```

<a id="sym-1727249"></a>

## boost::polygon::polygon_formation::PolyLine::popCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 186 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::popCoordinate()
```

Комментарий исходника

```
removes a coordinate value at the end of the polyline changing the tail orientation
```

<a id="sym-1727250"></a>

## boost::polygon::polygon_formation::PolyLine::pushPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 191 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::pushPoint(const point_data<Unit> & point)
```

Комментарий исходника

```
extends the tail of the polyline to include the point, changing orientation if needed
```

<a id="sym-1727251"></a>

## boost::polygon::polygon_formation::PolyLine::extendTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 196 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::extendTail(Unit delta)
```

Комментарий исходника

```
changes the last coordinate of the tail of the polyline by the amount of the delta
```

<a id="sym-1727252"></a>

## boost::polygon::polygon_formation::PolyLine::joinTo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 201 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinTo(End thisEnd,PolyLine & that,End end)
```

Комментарий исходника

```
join thisEnd of this polyline to that polyline's end
```

<a id="sym-1727253"></a>

## boost::polygon::polygon_formation::PolyLine::joinToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 206 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinToTail(PolyLine & that,End end)
```

Комментарий исходника

```
join an end of this polyline to the tail of that polyline
```

<a id="sym-1727254"></a>

## boost::polygon::polygon_formation::PolyLine::joinToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 211 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinToHead(PolyLine & that,End end)
```

Комментарий исходника

```
join an end of this polyline to the head of that polyline
```

<a id="sym-1727255"></a>

## boost::polygon::polygon_formation::PolyLine::joinHeadToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 217 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinHeadToHead(PolyLine & that)
```

Комментарий исходника

```
join this to that in the given way
```

<a id="sym-1727256"></a>

## boost::polygon::polygon_formation::PolyLine::joinHeadToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 222 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinHeadToTail(PolyLine & that)
```

Комментарий исходника

```
join the head of this polyline to the tail of that polyline
```

<a id="sym-1727257"></a>

## boost::polygon::polygon_formation::PolyLine::joinTailToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 227 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinTailToHead(PolyLine & that)
```

Комментарий исходника

```
join the tail of this polyline to the head of that polyline
```

<a id="sym-1727258"></a>

## boost::polygon::polygon_formation::PolyLine::joinTailToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 232 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinTailToTail(PolyLine & that)
```

Комментарий исходника

```
join the tail of this polyline to the tail of that polyline
```

<a id="sym-1727259"></a>

## boost::polygon::polygon_formation::PolyLine::disconnectTails

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 237 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::disconnectTails()
```

Комментарий исходника

```
dissconnect the tail at the end of the polygon
```

<a id="sym-1727260"></a>

## boost::polygon::polygon_formation::PolyLine::getEndCoord

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 242 · prototype

```
Unit boost::polygon::polygon_formation::PolyLine::getEndCoord(End end=TAIL) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727391)

Комментарий исходника

```
get the coordinate at one end of this polyline, by default the tail end
```

<a id="sym-1727261"></a>

## boost::polygon::polygon_formation::PolyLine::getPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 247 · prototype

```
point_data<Unit> boost::polygon::polygon_formation::PolyLine::getPoint(unsigned int index) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727393)

Комментарий исходника

```
get the point on the polyline at the given index (polylines have the same number of coordinates as points
```

<a id="sym-1727262"></a>

## boost::polygon::polygon_formation::PolyLine::getEndPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 252 · prototype

```
point_data<Unit> boost::polygon::polygon_formation::PolyLine::getEndPoint(End end=TAIL) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727394)

Комментарий исходника

```
get the point on one end of the polyline, by default the tail
```

<a id="sym-1727263"></a>

## boost::polygon::polygon_formation::PolyLine::segmentOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 257 · prototype

```
orientation_2d boost::polygon::polygon_formation::PolyLine::segmentOrient(unsigned int index=0) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727392)

Комментарий исходника

```
get the orientation of a segment by index
```

<a id="sym-1727264"></a>

## boost::polygon::polygon_formation::PolyLine::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 262 · prototype

```
Unit boost::polygon::polygon_formation::PolyLine::operator [] (unsigned int index) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727395)

Комментарий исходника

```
get a coordinate by index using the square bracket operator
```

<a id="sym-1727265"></a>

## boost::polygon::polygon_formation::PolyLine::numSegments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 267 · prototype

```
unsigned int boost::polygon::polygon_formation::PolyLine::numSegments() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727396)

Комментарий исходника

```
get the number of segments/points/coordinates in the polyline
```

<a id="sym-1727266"></a>

## boost::polygon::polygon_formation::PolyLine::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 272 · prototype

```
PolyLine * boost::polygon::polygon_formation::PolyLine::next(End end) const
```

Комментарий исходника

```
get the pointer to the next polyline at one end of this
```

<a id="sym-1727267"></a>

## boost::polygon::polygon_formation::PolyLine::writeOut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 277 · prototype

```
PolyLine * boost::polygon::polygon_formation::PolyLine::writeOut(std::vector<Unit> & outVec,End startEnd=TAIL) const
```

Комментарий исходника

```
write out coordinates of this and all attached polylines to a single vector
```

<a id="sym-1727268"></a>

## boost::polygon::polygon_formation::PolyLine::joinTo_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 281 · prototype

```
PolyLine & boost::polygon::polygon_formation::PolyLine::joinTo_(End thisEnd,PolyLine & that,End end)
```

Комментарий исходника

```
methods
```

<a id="sym-1727269"></a>

## boost::polygon::polygon_formation::ActiveTail::getPolyLineSize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 326 · function

```
size_t boost::polygon::polygon_formation::ActiveTail::getPolyLineSize()
```

AST · строки 326–328

```
327 Возвращает polyLineSize_
```

<a id="sym-1727270"></a>

## boost::polygon::polygon_formation::ActiveTail::setPolyLineSize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 330 · function

```
void boost::polygon::polygon_formation::ActiveTail::setPolyLineSize(int delta)
```

Выполняет присваивание polyLineSize_ из delta. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–332

```
331 Записывает в polyLineSize_ значение delta
```

<a id="sym-1727271"></a>

## boost::polygon::polygon_formation::ActiveTail::addPolyLineSize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 334 · function

```
void boost::polygon::polygon_formation::ActiveTail::addPolyLineSize(int delta)
```

AST · строки 334–336

```
335 Обновляет polyLineSize_ операцией += с delta
```

<a id="sym-1727272"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 349 · function

```
boost::polygon::polygon_formation::ActiveTail::iterator::iterator()
```

AST · строки 349–349

```
349 Инициализирует — : pLine_(), pLineEnd_(), index_(), indexEnd_(), startEnd_()
349 Пустое тело функции.
```

<a id="sym-1727273"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 350 · function

```
boost::polygon::polygon_formation::ActiveTail::iterator::iterator(const ActiveTail * at,bool isHole,orientation_2d orient)
```

AST · строки 350–384

```
350 Инициализирует — : pLine_(), pLineEnd_(), index_(), indexEnd_(), startEnd_()
354 Записывает в startEnd_ значение TAIL
355 Если (!isHole ^ (orient == HORIZONTAL))
357   Записывает в at значение at->getOtherActiveTail()
361 Записывает в pLine_ значение at->getTail()
363 Если (at->getTail()->numSegments() > 0)
364   Записывает в index_ значение at->getTail()->numSegments() - 1
366 Если ((at->getOrient() == HORIZONTAL) ^ (orient == HORIZONTAL))
367   Записывает в pLineEnd_ значение at->getTail()
368   Записывает в indexEnd_ значение pLineEnd_->numSegments() - 1
369   Если (index_ == 0)
370     Записывает в pLine_ значение at->getTail()->next(HEAD)
371     Если (at->getTail()->endConnectivity(HEAD) == TAIL)
372       Записывает в index_ значение pLine_->numSegments() -1
373     Иначе
374       Записывает в startEnd_ значение HEAD
375       Записывает в index_ значение 0
377   Иначе
377     Операция — --index_
378 Иначе
379   Записывает в pLineEnd_ значение at->getOtherActiveTail()->getTail()
380   Если (pLineEnd_->numSegments() > 0)
381     Записывает в indexEnd_ значение pLineEnd_->numSegments() - 1
383 Вызывает at->getTail()->joinTailToTail(*(at->getOtherActiveTail()->getTail()))
```

<a id="sym-1727274"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 386 · function

```
size_t boost::polygon::polygon_formation::ActiveTail::iterator::size(void)
```

AST · строки 386–399

```
387 Объявляет — size_t count = 0;
388 Объявляет — End dir = startEnd_;
389 Объявляет — PolyLine<Unit> const * currLine = pLine_;
390 Объявляет — size_t ops = 0;
391 Цикл с условием — while(currLine != pLineEnd_)
392   Операция — ops++
393   Обновляет count операцией += с currLine->numSegments()
394   Записывает в currLine значение currLine->next(dir == HEAD ? TAIL : HEAD)
395   Записывает в dir значение currLine->endConnectivity(dir == HEAD ? TAIL : HEAD)
397 Обновляет count операцией += с pLineEnd_->numSegments()
398 Возвращает count
```

<a id="sym-1727275"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 402 · function

```
iterator & boost::polygon::polygon_formation::ActiveTail::iterator::operator ++()
```

Границы Ctags · строки 402–435

```
403 Если (pLine_ == pLineEnd_ && index_ == indexEnd_)
404   Записывает в pLine_ значение 0
405   Записывает в index_ значение 0
406   Возвращает *this
408 Если (startEnd_ == HEAD)
409   Операция — ++index_
410   Если (index_ == pLine_->numSegments())
411     Объявляет — End end = pLine_->endConnectivity(TAIL);
412     Записывает в pLine_ значение pLine_->next(TAIL)
413     Если (end == TAIL)
414       Записывает в startEnd_ значение TAIL
415       Записывает в index_ значение pLine_->numSegments() -1
416     Иначе
417       Записывает в index_ значение 0
420 Иначе
421   Если (index_ == 0)
422     Объявляет — End end = pLine_->endConnectivity(HEAD);
423     Записывает в pLine_ значение pLine_->next(HEAD)
424     Если (end == TAIL)
425       Записывает в index_ значение pLine_->numSegments() -1
426     Иначе
427       Записывает в startEnd_ значение HEAD
428       Записывает в index_ значение 0
430   Иначе
431     Операция — --index_
434 Возвращает *this
```

<a id="sym-1727276"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 436 · function

```
const iterator boost::polygon::polygon_formation::ActiveTail::iterator::operator ++(int)
```

AST · строки 436–440

```
437 Объявляет — iterator tmp(*this);
438 Операция — ++(*this)
439 Возвращает tmp
```

<a id="sym-1727277"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 441 · function

```
bool boost::polygon::polygon_formation::ActiveTail::iterator::operator ==(const iterator & that) const
```

AST · строки 441–443

```
442 Возвращает pLine_ == that.pLine_ && index_ == that.index_
```

<a id="sym-1727278"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 444 · function

```
bool boost::polygon::polygon_formation::ActiveTail::iterator::operator !=(const iterator & that) const
```

AST · строки 444–446

```
445 Возвращает pLine_ != that.pLine_ || index_ != that.index_
```

<a id="sym-1727279"></a>

## boost::polygon::polygon_formation::ActiveTail::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 447 · function

```
Unit boost::polygon::polygon_formation::ActiveTail::iterator::operator *()
```

AST · строки 447–447

```
447 Возвращает (*pLine_)[index_]
```

<a id="sym-1727280"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 456 · prototype

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727398)

Комментарий исходника

```
default constructor
```

<a id="sym-1727281"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 459 · prototype

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail(orientation_2d orient,Unit coord,Side solidToRight,ActiveTail * otherTailp)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727399)

Комментарий исходника

```
constructor
```

<a id="sym-1727282"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 462 · prototype

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail(PolyLine<Unit> * active,ActiveTail * otherTailp)
```

Комментарий исходника

```
constructor
```

<a id="sym-1727283"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 465 · prototype

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail(const ActiveTail & that)
```

Комментарий исходника

```
copy constructor
```

<a id="sym-1727284"></a>

## boost::polygon::polygon_formation::ActiveTail::~ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 468 · prototype

```
boost::polygon::polygon_formation::ActiveTail::~ActiveTail()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727402)

Комментарий исходника

```
destructor
```

<a id="sym-1727285"></a>

## boost::polygon::polygon_formation::ActiveTail::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 471 · prototype

```
ActiveTail & boost::polygon::polygon_formation::ActiveTail::operator =(const ActiveTail & that)
```

Комментарий исходника

```
assignment operator
```

<a id="sym-1727286"></a>

## boost::polygon::polygon_formation::ActiveTail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 474 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::operator ==(const ActiveTail & b) const
```

Комментарий исходника

```
equivalence operator
```

<a id="sym-1727287"></a>

## boost::polygon::polygon_formation::ActiveTail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 479 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::operator <(const ActiveTail & b) const
```

Комментарий исходника

```
comparison operators, ActiveTail objects are sortable by geometry
```

<a id="sym-1727288"></a>

## boost::polygon::polygon_formation::ActiveTail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 480 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::operator <=(const ActiveTail & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1727289"></a>

## boost::polygon::polygon_formation::ActiveTail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 481 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::operator >(const ActiveTail & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1727290"></a>

## boost::polygon::polygon_formation::ActiveTail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 482 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::operator >=(const ActiveTail & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1727291"></a>

## boost::polygon::polygon_formation::ActiveTail::getTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 487 · prototype

```
PolyLine<Unit> * boost::polygon::polygon_formation::ActiveTail::getTail() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727409)

Комментарий исходника

```
get the pointer to the polyline that this is an active tail of
```

<a id="sym-1727292"></a>

## boost::polygon::polygon_formation::ActiveTail::getOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 492 · prototype

```
PolyLine<Unit> * boost::polygon::polygon_formation::ActiveTail::getOtherTail() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727410)

Комментарий исходника

```
get the pointer to the polyline at the other end of the chain
```

<a id="sym-1727293"></a>

## boost::polygon::polygon_formation::ActiveTail::getOtherActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 497 · prototype

```
ActiveTail * boost::polygon::polygon_formation::ActiveTail::getOtherActiveTail() const
```

Комментарий исходника

```
get the pointer to the activetail at the other end of the chain
```

<a id="sym-1727294"></a>

## boost::polygon::polygon_formation::ActiveTail::isOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 502 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::isOtherTail(const ActiveTail & b)
```

Комментарий исходника

```
test if another active tail is the other end of the chain
```

<a id="sym-1727295"></a>

## boost::polygon::polygon_formation::ActiveTail::updateTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 507 · prototype

```
ActiveTail & boost::polygon::polygon_formation::ActiveTail::updateTail(PolyLine<Unit> * newTail)
```

Комментарий исходника

```
update this end of chain pointer to new polyline
```

<a id="sym-1727296"></a>

## boost::polygon::polygon_formation::ActiveTail::addHole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 512 · prototype

```
ActiveTail * boost::polygon::polygon_formation::ActiveTail::addHole(ActiveTail * hole,bool fractureHoles)
```

Комментарий исходника

```
associate a hole to this active tail by the specified policy
```

<a id="sym-1727297"></a>

## boost::polygon::polygon_formation::ActiveTail::getHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 517 · prototype

```
const std::list<ActiveTail * > & boost::polygon::polygon_formation::ActiveTail::getHoles() const
```

Комментарий исходника

```
get the list of holes
```

<a id="sym-1727298"></a>

## boost::polygon::polygon_formation::ActiveTail::copyHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 522 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::copyHoles(ActiveTail & that)
```

Комментарий исходника

```
copy holes from that to this
```

<a id="sym-1727299"></a>

## boost::polygon::polygon_formation::ActiveTail::solidToRight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 527 · prototype

```
bool boost::polygon::polygon_formation::ActiveTail::solidToRight() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727417)

Комментарий исходника

```
find out if solid to right
```

<a id="sym-1727300"></a>

## boost::polygon::polygon_formation::ActiveTail::getCoord

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 532 · prototype

```
Unit boost::polygon::polygon_formation::ActiveTail::getCoord() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727418)

Комментарий исходника

```
get coordinate (getCoord and getCoordinate are aliases for eachother)
```

<a id="sym-1727301"></a>

## boost::polygon::polygon_formation::ActiveTail::getCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 533 · prototype

```
Unit boost::polygon::polygon_formation::ActiveTail::getCoordinate() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727419)

<a id="sym-1727302"></a>

## boost::polygon::polygon_formation::ActiveTail::getOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 538 · prototype

```
orientation_2d boost::polygon::polygon_formation::ActiveTail::getOrient() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727420)

Комментарий исходника

```
get the tail orientation
```

<a id="sym-1727303"></a>

## boost::polygon::polygon_formation::ActiveTail::pushCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 543 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::pushCoordinate(Unit coord)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727421)

Комментарий исходника

```
add a coordinate to the polygon at this active tail end, properly handle degenerate edges by removing redundant coordinate
```

<a id="sym-1727304"></a>

## boost::polygon::polygon_formation::ActiveTail::writeOutFigure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 548 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::writeOutFigure(std::vector<Unit> & outVec,bool isHole=false) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727433)

Комментарий исходника

```
write the figure that this active tail points to out to the temp buffer
```

<a id="sym-1727305"></a>

## boost::polygon::polygon_formation::ActiveTail::writeOutFigureItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 553 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::writeOutFigureItrs(iterator & beginOut,iterator & endOut,bool isHole=false,orientation_2d orient=VERTICAL) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727431)

Комментарий исходника

```
write the figure that this active tail points to out through iterators
```

<a id="sym-1727306"></a>

## boost::polygon::polygon_formation::ActiveTail::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 554 · prototype

```
iterator boost::polygon::polygon_formation::ActiveTail::begin(bool isHole,orientation_2d orient) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727427)

<a id="sym-1727307"></a>

## boost::polygon::polygon_formation::ActiveTail::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 555 · prototype

```
iterator boost::polygon::polygon_formation::ActiveTail::end() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727428)

<a id="sym-1727308"></a>

## boost::polygon::polygon_formation::ActiveTail::writeOutFigureHoleItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 560 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::writeOutFigureHoleItrs(iteratorHoles & beginOut,iteratorHoles & endOut) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727432)

Комментарий исходника

```
write the holes that this active tail points to out through iterators
```

<a id="sym-1727309"></a>

## boost::polygon::polygon_formation::ActiveTail::beginHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 561 · prototype

```
iteratorHoles boost::polygon::polygon_formation::ActiveTail::beginHoles() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727429)

<a id="sym-1727310"></a>

## boost::polygon::polygon_formation::ActiveTail::endHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 562 · prototype

```
iteratorHoles boost::polygon::polygon_formation::ActiveTail::endHoles() const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727430)

<a id="sym-1727311"></a>

## boost::polygon::polygon_formation::ActiveTail::joinChains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 569 · prototype

```
ActiveTail * boost::polygon::polygon_formation::ActiveTail::joinChains(ActiveTail * at1,ActiveTail * at2,bool solid,std::vector<Unit> & outBufferTmp)
```

Комментарий исходника

```
joins the two chains that the two active tail tails are ends of
checks for closure of figure and writes out polygons appropriately
returns a handle to a hole if one is closed
```

<a id="sym-1727312"></a>

## boost::polygon::polygon_formation::ActiveTail::joinChains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 571 · prototype

```
ActiveTail * boost::polygon::polygon_formation::ActiveTail::joinChains(ActiveTail * at1,ActiveTail * at2,bool solid,typename std::vector<PolygonT> & outBufferTmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727313"></a>

## boost::polygon::polygon_formation::ActiveTail::destroyOutBuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 576 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::destroyOutBuffer()
```

Комментарий исходника

```
deallocate temp buffer
```

<a id="sym-1727314"></a>

## boost::polygon::polygon_formation::ActiveTail::destroyContents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 581 · prototype

```
void boost::polygon::polygon_formation::ActiveTail::destroyContents()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727426)

Комментарий исходника

```
deallocate all polygon data this active tail points to (deep delete, call only from one of a pair of active tails)
```

<a id="sym-1727315"></a>

## boost::polygon::polygon_formation::createPolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 586 · prototype

```
PolyLine<Unit> * boost::polygon::polygon_formation::createPolyLine(orientation_2d orient,Unit coord,Side side)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727422)

Комментарий исходника

```
allocate a polyline object
```

<a id="sym-1727316"></a>

## boost::polygon::polygon_formation::destroyPolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 590 · prototype

```
void boost::polygon::polygon_formation::destroyPolyLine(PolyLine<Unit> * pLine)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727423)

Комментарий исходника

```
deallocate a polyline object
```

<a id="sym-1727317"></a>

## boost::polygon::polygon_formation::createActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 594 · prototype

```
ActiveTail<Unit> * boost::polygon::polygon_formation::createActiveTail()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727424)

Комментарий исходника

```
allocate an activetail object
```

<a id="sym-1727318"></a>

## boost::polygon::polygon_formation::destroyActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 598 · prototype

```
void boost::polygon::polygon_formation::destroyActiveTail(ActiveTail<Unit> * aTail)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727425)

Комментарий исходника

```
deallocate an activetail object
```

<a id="sym-1727319"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::PolyLineHoleData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 608 · function

```
boost::polygon::polygon_formation::PolyLineHoleData::PolyLineHoleData()
```

AST · строки 608–608

```
608 Инициализирует — : p_(0)
608 Пустое тело функции.
```

<a id="sym-1727320"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::PolyLineHoleData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 609 · function

```
boost::polygon::polygon_formation::PolyLineHoleData::PolyLineHoleData(ActiveTail<Unit> * p)
```

AST · строки 609–609

```
609 Инициализирует — : p_(p)
609 Пустое тело функции.
```

<a id="sym-1727321"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 611 · function

```
compact_iterator_type boost::polygon::polygon_formation::PolyLineHoleData::begin_compact() const
```

AST · строки 611–611

```
611 Возвращает p_->begin(true, (orientT ? VERTICAL : HORIZONTAL))
```

<a id="sym-1727322"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 612 · function

```
compact_iterator_type boost::polygon::polygon_formation::PolyLineHoleData::end_compact() const
```

Возвращает результат p_->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–612

```
612 Возвращает p_->end()
```

<a id="sym-1727323"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 613 · function

```
iterator_type boost::polygon::polygon_formation::PolyLineHoleData::begin() const
```

AST · строки 613–613

```
613 Возвращает iterator_type(begin_compact(), end_compact())
```

<a id="sym-1727324"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 614 · function

```
iterator_type boost::polygon::polygon_formation::PolyLineHoleData::end() const
```

AST · строки 614–614

```
614 Возвращает iterator_type(end_compact(), end_compact())
```

<a id="sym-1727325"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 615 · function

```
std::size_t boost::polygon::polygon_formation::PolyLineHoleData::size() const
```

Возвращает результат p_->getPolyLineSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–617

```
616 Возвращает p_->getPolyLineSize()
```

<a id="sym-1727326"></a>

## boost::polygon::polygon_formation::PolyLineHoleData::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 618 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::PolyLineHoleData::yield()
```

AST · строки 618–618

```
618 Возвращает p_
```

<a id="sym-1727327"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::iteratorHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 635 · function

```
boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::iteratorHoles()
```

AST · строки 635–635

```
635 Инициализирует — : itr_()
635 Пустое тело функции.
```

<a id="sym-1727328"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::iteratorHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 636 · function

```
boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::iteratorHoles(typename ActiveTail<Unit>::iteratorHoles itr)
```

AST · строки 636–636

```
636 Инициализирует — : itr_(itr)
636 Пустое тело функции.
```

<a id="sym-1727329"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 638 · function

```
iteratorHoles & boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator ++()
```

Границы Ctags · строки 638–641

```
639 Операция — ++itr_
640 Возвращает *this
```

<a id="sym-1727330"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 642 · function

```
const iteratorHoles boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator ++(int)
```

AST · строки 642–646

```
643 Объявляет — iteratorHoles tmp(*this);
644 Операция — ++(*this)
645 Возвращает tmp
```

<a id="sym-1727331"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 647 · function

```
bool boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator ==(const iteratorHoles & that) const
```

Результат определяет оператор == для левого операнда itr_ и правого операнда that.itr_.

AST · строки 647–649

```
648 Возвращает itr_ == that.itr_
```

<a id="sym-1727332"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 650 · function

```
bool boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator !=(const iteratorHoles & that) const
```

Результат определяет оператор != для левого операнда itr_ и правого операнда that.itr_.

AST · строки 650–652

```
651 Возвращает itr_ != that.itr_
```

<a id="sym-1727333"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 653 · function

```
PolyLineHoleData<orientT,Unit> boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::iteratorHoles::operator *()
```

AST · строки 653–653

```
653 Возвращает PolyLineHoleData<orientT, Unit>(*itr_)
```

<a id="sym-1727334"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::PolyLinePolygonWithHolesData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 657 · function

```
boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::PolyLinePolygonWithHolesData()
```

AST · строки 657–657

```
657 Инициализирует — : p_(0)
657 Пустое тело функции.
```

<a id="sym-1727335"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::PolyLinePolygonWithHolesData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 658 · function

```
boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::PolyLinePolygonWithHolesData(ActiveTail<Unit> * p)
```

AST · строки 658–658

```
658 Инициализирует — : p_(p)
658 Пустое тело функции.
```

<a id="sym-1727336"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 660 · function

```
compact_iterator_type boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::begin_compact() const
```

AST · строки 660–660

```
660 Возвращает p_->begin(false, (orientT ? VERTICAL : HORIZONTAL))
```

<a id="sym-1727337"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 661 · function

```
compact_iterator_type boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::end_compact() const
```

Возвращает результат p_->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–661

```
661 Возвращает p_->end()
```

<a id="sym-1727338"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 662 · function

```
iterator_type boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::begin() const
```

AST · строки 662–662

```
662 Возвращает iterator_type(begin_compact(), end_compact())
```

<a id="sym-1727339"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 663 · function

```
iterator_type boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::end() const
```

AST · строки 663–663

```
663 Возвращает iterator_type(end_compact(), end_compact())
```

<a id="sym-1727340"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 664 · function

```
iteratorHoles boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::begin_holes() const
```

AST · строки 664–664

```
664 Возвращает iteratorHoles(p_->beginHoles())
```

<a id="sym-1727341"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 665 · function

```
iteratorHoles boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::end_holes() const
```

AST · строки 665–665

```
665 Возвращает iteratorHoles(p_->endHoles())
```

<a id="sym-1727342"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 666 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::yield()
```

AST · строки 666–666

```
666 Возвращает p_
```

<a id="sym-1727343"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 668 · function

```
std::size_t boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::size_holes() const
```

AST · строки 668–668

```
668 Возвращает 0
```

<a id="sym-1727344"></a>

## boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 669 · function

```
std::size_t boost::polygon::polygon_formation::PolyLinePolygonWithHolesData::size() const
```

AST · строки 669–669

```
669 Возвращает 0
```

<a id="sym-1727345"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::ScanLineToPolygonItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 697 · function

```
boost::polygon::polygon_formation::ScanLineToPolygonItrs::ScanLineToPolygonItrs()
```

AST · строки 697–697

```
697 Инициализирует — : tailMap_(), outputPolygons_(), fractureHoles_(false)
697 Пустое тело функции.
```

<a id="sym-1727346"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::ScanLineToPolygonItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 699 · function

```
boost::polygon::polygon_formation::ScanLineToPolygonItrs::ScanLineToPolygonItrs(bool fractureHoles)
```

AST · строки 699–699

```
699 Инициализирует — : tailMap_(), outputPolygons_(), fractureHoles_(fractureHoles)
699 Пустое тело функции.
```

<a id="sym-1727347"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::~ScanLineToPolygonItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 701 · function

```
boost::polygon::polygon_formation::ScanLineToPolygonItrs::~ScanLineToPolygonItrs()
```

Передаёт управление clearOutput_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 701–701

```
701 Вызывает clearOutput_()
```

<a id="sym-1727348"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::processEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 704 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::processEdges(iterator & beginOutput,iterator & endOutput,Unit currentX,std::vector<interval_data<Unit>> & leftEdges,std::vector<interval_data<Unit>> & rightEdges,size_t vertexThreshold=(std::numeric_limits<size_t>::max)())
```

[Разбор связанной реализации](symbols-1728.md#sym-1727444)

Комментарий исходника

```
process all vertical edges, left and right, at a unique x coordinate, edges must be sorted low to high
```

<a id="sym-1727349"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithRightEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 713 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithRightEdges(Unit currentX,const std::vector<interval_data<Unit>> & leftEdges,size_t threshold)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727442)

Комментарий исходника

```
********************************************************************
methods implementing new polygon formation code

********************************************************************
```

<a id="sym-1727350"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithLeftEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 716 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithLeftEdges(Unit currentX,const std::vector<interval_data<Unit>> & leftEdges,size_t threshold)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727441)

<a id="sym-1727351"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::closePartialSimplePolygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 719 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::closePartialSimplePolygon(Unit,ActiveTail<Unit> *,ActiveTail<Unit> *)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727440)

<a id="sym-1727352"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::maintainPartialSimplePolygonInvariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 721 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::maintainPartialSimplePolygonInvariant(iterator &,iterator &,Unit,const std::vector<interval_data<Unit>> &,const std::vector<interval_data<Unit>> &,size_t vertexThreshold=(std::numeric_limits<size_t>::max)())
```

[Разбор связанной реализации](symbols-1728.md#sym-1727443)

<a id="sym-1727353"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::insertNewLeftEdgeIntoTailMap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 726 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::insertNewLeftEdgeIntoTailMap(Unit,Unit,Unit,typename std::map<Unit,ActiveTail<Unit> * >::iterator &)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727439)

<a id="sym-1727354"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::getTailMapSize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 730 · function

```
size_t boost::polygon::polygon_formation::ScanLineToPolygonItrs::getTailMapSize()
```

AST · строки 730–737

```
731 Объявляет — typename std::map<Unit, ActiveTail<Unit>* >::const_iterator itr;
732 Объявляет — size_t tsize = 0;
733 Цикл — for(itr=tailMap_.begin(); itr!=tailMap_.end(); ++itr)
734   Обновляет tsize операцией += с (itr->second)->getPolyLineSize()
736 Возвращает tsize
```

<a id="sym-1727355"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 739 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::print()
```

AST · строки 739–771

```
740 Объявляет — typename std::map<Unit, ActiveTail<Unit>* >::const_iterator itr;
741 Вызывает printf("=========TailMap[%lu]=========\n", tailMap_.size())
742 Цикл — for(itr=tailMap_.begin(); itr!=tailMap_.end(); ++itr)
743   Операция — std::cout<< "[" << itr->first << "] : " << std::endl
745   Объявляет — ActiveTail<Unit> const *t = (itr->second);
746   Объявляет — PolyLine<Unit> const *pBegin = t->getTail();
747   Объявляет — PolyLine<Unit> const *pEnd = t->getOtherActiveTail()->getTail();
748   Объявляет — std::string sorient = pBegin->solidToRight() ? "RIGHT" : "LEFT";
749   Операция — std::cout<< " ActiveTail.tailp_ (solid= " << sorient
750   Объявляет — End dir = TAIL;
751   Цикл с условием — while(pBegin!=pEnd)
752     Операция — std::cout << pBegin << "={ "
753     Цикл — for(size_t i=0; i<pBegin->numSegments(); i++)
754       Объявляет — point_data<Unit> u = pBegin->getPoint(i);
755       Операция — std::cout << "(" << u.x() << "," << u.y() << ") "
757     Операция — std::cout << "}  "
758     Записывает в pBegin значение pBegin->next(dir == HEAD ? TAIL : HEAD)
759     Записывает в dir значение pBegin->endConnectivity(dir == HEAD ? TAIL : HEAD)
761   Если (pEnd)
762     Операция — std::cout << pEnd << "={ "
763     Цикл — for(size_t i=0; i<pEnd->numSegments(); i++)
764       Объявляет — point_data<Unit> u = pEnd->getPoint(i);
765       Операция — std::cout << "(" << u.x() << "," << u.y() << ") "
767     Операция — std::cout << "}  "
769   Операция — std::cout << " end= " << pEnd << std::endl
```

<a id="sym-1727356"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::clearOutput_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 774 · prototype

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::clearOutput_()
```

[Разбор связанной реализации](symbols-1728.md#sym-1727445)

<a id="sym-1727357"></a>

## boost::polygon::polygon_formation::to_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 828 · function

```
bool boost::polygon::polygon_formation::to_bool(const T & val)
```

Результат определяет оператор != для левого операнда val и правого операнда 0.

AST · строки 828–828

```
828 Возвращает val != 0
```

<a id="sym-1727358"></a>

## boost::polygon::polygon_formation::PolyLine::PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 832 · function

```
boost::polygon::polygon_formation::PolyLine::PolyLine()
```

AST · строки 832–832

```
832 Инициализирует — : ptdata_() ,headp_(0), tailp_(0), state_(-1)
832 Пустое тело функции.
```

<a id="sym-1727359"></a>

## boost::polygon::polygon_formation::PolyLine::PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 836 · function

```
boost::polygon::polygon_formation::PolyLine::PolyLine(orientation_2d orient,Unit coord,Side side)
```

AST · строки 836–841

```
836 Инициализирует — : ptdata_(1, coord), headp_(0), tailp_(0), state_(orient.to_int() + (side << 3))
841 Пустое тело функции.
```

<a id="sym-1727360"></a>

## boost::polygon::polygon_formation::PolyLine::PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 845 · function

```
boost::polygon::polygon_formation::PolyLine::PolyLine(const PolyLine<Unit> & pline)
```

AST · строки 845–848

```
845 Инициализирует — : ptdata_(pline.ptdata_), headp_(pline.headp_), tailp_(pline.tailp_), state_(pline.state_)
848 Пустое тело функции.
```

<a id="sym-1727361"></a>

## boost::polygon::polygon_formation::PolyLine::~PolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 852 · function

```
boost::polygon::polygon_formation::PolyLine::~PolyLine()
```

AST · строки 852–856

```
854 Записывает в headp_ значение tailp_ = 0
855 Записывает в state_ значение 0
```

<a id="sym-1727362"></a>

## boost::polygon::polygon_formation::PolyLine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 859 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::operator =(const PolyLine<Unit> & that)
```

Границы Ctags · строки 859–867

```
860 Если (!(this == &that))
861   Записывает в headp_ значение that.headp_
862   Записывает в tailp_ значение that.tailp_
863   Записывает в ptdata_ значение that.ptdata_
864   Записывает в state_ значение that.state_
866 Возвращает *this
```

<a id="sym-1727363"></a>

## boost::polygon::polygon_formation::PolyLine::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 870 · function

```
bool boost::polygon::polygon_formation::PolyLine::operator ==(const PolyLine<Unit> & b) const
```

AST · строки 870–874

```
871 Возвращает this == &b || (state_ == b.state_ && headp_ == b.headp_ && tailp_ == b.tailp_)
```

<a id="sym-1727364"></a>

## boost::polygon::polygon_formation::PolyLine::isValid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 878 · function

```
bool boost::polygon::polygon_formation::PolyLine::isValid() const
```

Результат определяет оператор > для левого операнда state_ и правого операнда -1.

AST · строки 878–879

```
879 Возвращает state_ > -1
```

<a id="sym-1727365"></a>

## boost::polygon::polygon_formation::PolyLine::verticalHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 884 · function

```
bool boost::polygon::polygon_formation::PolyLine::verticalHead() const
```

AST · строки 884–886

```
885 Возвращает state_ & VERTICAL_HEAD
```

<a id="sym-1727366"></a>

## boost::polygon::polygon_formation::PolyLine::oddLength

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 890 · function

```
bool boost::polygon::polygon_formation::PolyLine::oddLength() const
```

AST · строки 890–892

```
891 Возвращает to_bool((ptdata_.size()-1) % 2)
```

<a id="sym-1727367"></a>

## boost::polygon::polygon_formation::PolyLine::verticalTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 897 · function

```
bool boost::polygon::polygon_formation::PolyLine::verticalTail() const
```

AST · строки 897–899

```
898 Возвращает to_bool(verticalHead() ^ oddLength())
```

<a id="sym-1727368"></a>

## boost::polygon::polygon_formation::PolyLine::tailOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 902 · function

```
orientation_2d boost::polygon::polygon_formation::PolyLine::tailOrient() const
```

AST · строки 902–904

```
903 Возвращает (verticalTail() ? VERTICAL : HORIZONTAL)
```

<a id="sym-1727369"></a>

## boost::polygon::polygon_formation::PolyLine::headOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 907 · function

```
orientation_2d boost::polygon::polygon_formation::PolyLine::headOrient() const
```

AST · строки 907–909

```
908 Возвращает (verticalHead() ? VERTICAL : HORIZONTAL)
```

<a id="sym-1727370"></a>

## boost::polygon::polygon_formation::PolyLine::endConnectivity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 912 · function

```
End boost::polygon::polygon_formation::PolyLine::endConnectivity(End end) const
```

AST · строки 912–916

```
914 Если (end)
914   Возвращает tailToTail()
915 Возвращает headToTail()
```

<a id="sym-1727371"></a>

## boost::polygon::polygon_formation::PolyLine::headToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 919 · function

```
bool boost::polygon::polygon_formation::PolyLine::headToTail() const
```

Возвращает результат to_bool с аргументами state_ & HEAD_TO_TAIL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–921

```
920 Возвращает to_bool(state_ & HEAD_TO_TAIL)
```

<a id="sym-1727372"></a>

## boost::polygon::polygon_formation::PolyLine::headToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 924 · function

```
bool boost::polygon::polygon_formation::PolyLine::headToHead() const
```

AST · строки 924–926

```
925 Возвращает to_bool(!headToTail())
```

<a id="sym-1727373"></a>

## boost::polygon::polygon_formation::PolyLine::tailToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 929 · function

```
bool boost::polygon::polygon_formation::PolyLine::tailToHead() const
```

AST · строки 929–931

```
930 Возвращает to_bool(!tailToTail())
```

<a id="sym-1727374"></a>

## boost::polygon::polygon_formation::PolyLine::tailToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 934 · function

```
bool boost::polygon::polygon_formation::PolyLine::tailToTail() const
```

Возвращает результат to_bool с аргументами state_ & TAIL_TO_TAIL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–936

```
935 Возвращает to_bool(state_ & TAIL_TO_TAIL)
```

<a id="sym-1727375"></a>

## boost::polygon::polygon_formation::PolyLine::solidSide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 939 · function

```
Side boost::polygon::polygon_formation::PolyLine::solidSide() const
```

Возвращает результат solidToRight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–940

```
940 Возвращает solidToRight()
```

<a id="sym-1727376"></a>

## boost::polygon::polygon_formation::PolyLine::solidToRight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 943 · function

```
bool boost::polygon::polygon_formation::PolyLine::solidToRight() const
```

AST · строки 943–945

```
944 Возвращает to_bool(state_ & SOLID_TO_RIGHT) != 0
```

<a id="sym-1727377"></a>

## boost::polygon::polygon_formation::PolyLine::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 948 · function

```
bool boost::polygon::polygon_formation::PolyLine::active() const
```

AST · строки 948–950

```
949 Возвращает !to_bool(tailp_)
```

<a id="sym-1727378"></a>

## boost::polygon::polygon_formation::PolyLine::pushCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 953 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::pushCoordinate(Unit coord)
```

Границы Ctags · строки 953–956

```
954 Вызывает ptdata_.push_back(coord)
955 Возвращает *this
```

<a id="sym-1727379"></a>

## boost::polygon::polygon_formation::PolyLine::popCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 959 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::popCoordinate()
```

Границы Ctags · строки 959–962

```
960 Вызывает ptdata_.pop_back()
961 Возвращает *this
```

<a id="sym-1727380"></a>

## boost::polygon::polygon_formation::PolyLine::pushPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 965 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::pushPoint(const point_data<Unit> & point)
```

Границы Ctags · строки 965–975

```
966 Если (numSegments())
967   Объявляет — point_data<Unit> endPt = getEndPoint();
969   Если ((tailOrient().to_int() ? point.get(VERTICAL) == endPt.get(VERTICAL) : point.get(HORIZONTAL) == endPt.get(HORIZONTAL)))
971     Возвращает popCoordinate()
974 Возвращает pushCoordinate(tailOrient().to_int() ? point.get(VERTICAL) : point.get(HORIZONTAL))
```

<a id="sym-1727381"></a>

## boost::polygon::polygon_formation::PolyLine::extendTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 978 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::extendTail(Unit delta)
```

Границы Ctags · строки 978–981

```
979 Обновляет ptdata_.back() операцией += с delta
980 Возвращает *this
```

<a id="sym-1727382"></a>

## boost::polygon::polygon_formation::PolyLine::joinTo_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 985 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinTo_(End thisEnd,PolyLine<Unit> & that,End end)
```

Границы Ctags · строки 985–996

```
986 Если (thisEnd)
987   Записывает в tailp_ значение &that
988   Обновляет state_ операцией &= с ~TAIL_TO_TAIL
989   Обновляет state_ операцией |= с (end << 2)
990 Иначе
991   Записывает в headp_ значение &that
992   Обновляет state_ операцией &= с ~HEAD_TO_TAIL
993   Обновляет state_ операцией |= с (end << 1)
995 Возвращает *this
```

<a id="sym-1727383"></a>

## boost::polygon::polygon_formation::PolyLine::joinTo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1000 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinTo(End thisEnd,PolyLine<Unit> & that,End end)
```

Границы Ctags · строки 1000–1004

```
1001 Вызывает joinTo_(thisEnd, that, end)
1002 Вызывает that.joinTo_(end, *this, thisEnd)
1003 Возвращает *this
```

<a id="sym-1727384"></a>

## boost::polygon::polygon_formation::PolyLine::joinToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1008 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinToTail(PolyLine<Unit> & that,End end)
```

Возвращает результат joinTo с аргументами TAIL, that, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1008–1010

```
1009 Возвращает joinTo(TAIL, that, end)
```

<a id="sym-1727385"></a>

## boost::polygon::polygon_formation::PolyLine::joinToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1012 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinToHead(PolyLine<Unit> & that,End end)
```

Возвращает результат joinTo с аргументами HEAD, that, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1012–1014

```
1013 Возвращает joinTo(HEAD, that, end)
```

<a id="sym-1727386"></a>

## boost::polygon::polygon_formation::PolyLine::joinHeadToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1016 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinHeadToHead(PolyLine<Unit> & that)
```

Возвращает результат joinToHead с аргументами that, HEAD. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1016–1018

```
1017 Возвращает joinToHead(that, HEAD)
```

<a id="sym-1727387"></a>

## boost::polygon::polygon_formation::PolyLine::joinHeadToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1020 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinHeadToTail(PolyLine<Unit> & that)
```

Возвращает результат joinToHead с аргументами that, TAIL. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1020–1022

```
1021 Возвращает joinToHead(that, TAIL)
```

<a id="sym-1727388"></a>

## boost::polygon::polygon_formation::PolyLine::joinTailToHead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1024 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinTailToHead(PolyLine<Unit> & that)
```

Возвращает результат joinToTail с аргументами that, HEAD. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1024–1026

```
1025 Возвращает joinToTail(that, HEAD)
```

<a id="sym-1727389"></a>

## boost::polygon::polygon_formation::PolyLine::joinTailToTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1028 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::joinTailToTail(PolyLine<Unit> & that)
```

Возвращает результат joinToTail с аргументами that, TAIL. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1028–1030

```
1029 Возвращает joinToTail(that, TAIL)
```

<a id="sym-1727390"></a>

## boost::polygon::polygon_formation::PolyLine::disconnectTails

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1033 · function

```
PolyLine<Unit> & boost::polygon::polygon_formation::PolyLine::disconnectTails()
```

Границы Ctags · строки 1033–1039

```
1034 Обновляет next(TAIL)->state_ операцией &= с !TAIL_TO_TAIL
1035 Записывает в next(TAIL)->tailp_ значение 0
1036 Обновляет state_ операцией &= с !TAIL_TO_TAIL
1037 Записывает в tailp_ значение 0
1038 Возвращает *this
```

<a id="sym-1727391"></a>

## boost::polygon::polygon_formation::PolyLine::getEndCoord

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1042 · function

```
Unit boost::polygon::polygon_formation::PolyLine::getEndCoord(End end) const
```

AST · строки 1042–1046

```
1043 Если (end)
1044   Возвращает ptdata_.back()
1045 Возвращает ptdata_.front()
```

<a id="sym-1727392"></a>

## boost::polygon::polygon_formation::PolyLine::segmentOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1049 · function

```
orientation_2d boost::polygon::polygon_formation::PolyLine::segmentOrient(unsigned int index) const
```

AST · строки 1049–1051

```
1050 Возвращает (to_bool((unsigned int)verticalHead() ^ (index % 2)) ? VERTICAL : HORIZONTAL)
```

<a id="sym-1727393"></a>

## boost::polygon::polygon_formation::PolyLine::getPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1054 · function

```
point_data<Unit> boost::polygon::polygon_formation::PolyLine::getPoint(unsigned int index) const
```

AST · строки 1054–1067

```
1056 Объявляет — point_data<Unit> pt;
1057 Вызывает pt.set(HORIZONTAL, ptdata_[index])
1058 Вызывает pt.set(VERTICAL, ptdata_[index])
1059 Объявляет — Unit prevCoord;
1060 Если (index == 0)
1061   Записывает в prevCoord значение headp_->getEndCoord(headToTail())
1062 Иначе
1063   Записывает в prevCoord значение ptdata_[index-1]
1065 Вызывает pt.set(segmentOrient(index), prevCoord)
1066 Возвращает pt
```

<a id="sym-1727394"></a>

## boost::polygon::polygon_formation::PolyLine::getEndPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1070 · function

```
point_data<Unit> boost::polygon::polygon_formation::PolyLine::getEndPoint(End end) const
```

AST · строки 1070–1072

```
1071 Возвращает getPoint((end ? numSegments() - 1 : (unsigned int)0))
```

<a id="sym-1727395"></a>

## boost::polygon::polygon_formation::PolyLine::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1075 · function

```
Unit boost::polygon::polygon_formation::PolyLine::operator [] (unsigned int index) const
```

Возвращает результат индексирования ptdata_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа ptdata_.

AST · строки 1075–1078

```
1077 Возвращает ptdata_[index]
```

<a id="sym-1727396"></a>

## boost::polygon::polygon_formation::PolyLine::numSegments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1081 · function

```
unsigned int boost::polygon::polygon_formation::PolyLine::numSegments() const
```

Возвращает результат ptdata_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1083

```
1082 Возвращает ptdata_.size()
```

<a id="sym-1727397"></a>

## boost::polygon::polygon_formation::PolyLine::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1086 · function

```
PolyLine<Unit> * boost::polygon::polygon_formation::PolyLine::next(End end) const
```

AST · строки 1086–1088

```
1087 Возвращает (end ? tailp_ : headp_)
```

<a id="sym-1727398"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1091 · function

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail()
```

AST · строки 1091–1092

```
1091 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), polyLineSize_(0)
1092 Пустое тело функции.
```

<a id="sym-1727399"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1095 · function

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail(orientation_2d orient,Unit coord,Side solidToRight,ActiveTail * otherTailp)
```

AST · строки 1095–1100

```
1095 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), polyLineSize_(0)
1097 Записывает в tailp_ значение createPolyLine(orient, coord, solidToRight)
1098 Записывает в otherTailp_ значение otherTailp
1099 Записывает в polyLineSize_ значение tailp_->numSegments()
```

<a id="sym-1727400"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1103 · function

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail(PolyLine<Unit> * active,ActiveTail<Unit> * otherTailp)
```

AST · строки 1103–1105

```
1103 Инициализирует — : tailp_(active), otherTailp_(otherTailp), holesList_(), polyLineSize_(0)
1105 Пустое тело функции.
```

<a id="sym-1727401"></a>

## boost::polygon::polygon_formation::ActiveTail::ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1109 · function

```
boost::polygon::polygon_formation::ActiveTail::ActiveTail(const ActiveTail<Unit> & that)
```

AST · строки 1109–1109

```
1109 Инициализирует — : tailp_(that.tailp_), otherTailp_(that.otherTailp_), holesList_(), polyLineSize_(that.polyLineSize_)
1109 Пустое тело функции.
```

<a id="sym-1727402"></a>

## boost::polygon::polygon_formation::ActiveTail::~ActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1113 · function

```
boost::polygon::polygon_formation::ActiveTail::~ActiveTail()
```

AST · строки 1113–1116

```
1115 Записывает в tailp_ значение 0
1115 Записывает в otherTailp_ значение 0
```

<a id="sym-1727403"></a>

## boost::polygon::polygon_formation::ActiveTail::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1119 · function

```
ActiveTail<Unit> & boost::polygon::polygon_formation::ActiveTail::operator =(const ActiveTail<Unit> & that)
```

Границы Ctags · строки 1119–1125

```
1121 Записывает в tailp_ значение that.tailp_
1122 Записывает в otherTailp_ значение that.otherTailp_
1123 Записывает в polyLineSize_ значение that.polyLineSize_
1124 Возвращает *this
```

<a id="sym-1727404"></a>

## boost::polygon::polygon_formation::ActiveTail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1128 · function

```
bool boost::polygon::polygon_formation::ActiveTail::operator ==(const ActiveTail<Unit> & b) const
```

AST · строки 1128–1130

```
1129 Возвращает tailp_ == b.tailp_ && otherTailp_ == b.otherTailp_
```

<a id="sym-1727405"></a>

## boost::polygon::polygon_formation::ActiveTail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1133 · function

```
bool boost::polygon::polygon_formation::ActiveTail::operator <(const ActiveTail<Unit> & b) const
```

AST · строки 1133–1135

```
1134 Возвращает tailp_->getEndPoint().get(VERTICAL) < b.tailp_->getEndPoint().get(VERTICAL)
```

<a id="sym-1727406"></a>

## boost::polygon::polygon_formation::ActiveTail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1138 · function

```
bool boost::polygon::polygon_formation::ActiveTail::operator <=(const ActiveTail<Unit> & b) const
```

AST · строки 1138–1139

```
1139 Возвращает !(*this > b)
```

<a id="sym-1727407"></a>

## boost::polygon::polygon_formation::ActiveTail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1142 · function

```
bool boost::polygon::polygon_formation::ActiveTail::operator >(const ActiveTail<Unit> & b) const
```

AST · строки 1142–1143

```
1143 Возвращает b < (*this)
```

<a id="sym-1727408"></a>

## boost::polygon::polygon_formation::ActiveTail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1146 · function

```
bool boost::polygon::polygon_formation::ActiveTail::operator >=(const ActiveTail<Unit> & b) const
```

AST · строки 1146–1147

```
1147 Возвращает !(*this < b)
```

<a id="sym-1727409"></a>

## boost::polygon::polygon_formation::ActiveTail::getTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1150 · function

```
PolyLine<Unit> * boost::polygon::polygon_formation::ActiveTail::getTail() const
```

AST · строки 1150–1151

```
1151 Возвращает tailp_
```

<a id="sym-1727410"></a>

## boost::polygon::polygon_formation::ActiveTail::getOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1154 · function

```
PolyLine<Unit> * boost::polygon::polygon_formation::ActiveTail::getOtherTail() const
```

AST · строки 1154–1155

```
1155 Возвращает otherTailp_->tailp_
```

<a id="sym-1727411"></a>

## boost::polygon::polygon_formation::ActiveTail::getOtherActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1158 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::ActiveTail::getOtherActiveTail() const
```

AST · строки 1158–1159

```
1159 Возвращает otherTailp_
```

<a id="sym-1727412"></a>

## boost::polygon::polygon_formation::ActiveTail::isOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1162 · function

```
bool boost::polygon::polygon_formation::ActiveTail::isOtherTail(const ActiveTail<Unit> & b)
```

AST · строки 1162–1167

```
1166 Возвращает otherTailp_ == &b
```

<a id="sym-1727413"></a>

## boost::polygon::polygon_formation::ActiveTail::updateTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1170 · function

```
ActiveTail<Unit> & boost::polygon::polygon_formation::ActiveTail::updateTail(PolyLine<Unit> * newTail)
```

Границы Ctags · строки 1170–1177

```
1172 Объявляет — int delta = newTail->numSegments() - tailp_->numSegments();
1173 Вызывает addPolyLineSize(delta)
1174 Вызывает otherTailp_->addPolyLineSize(delta)
1175 Записывает в tailp_ значение newTail
1176 Возвращает *this
```

<a id="sym-1727414"></a>

## boost::polygon::polygon_formation::ActiveTail::addHole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1180 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::ActiveTail::addHole(ActiveTail<Unit> * hole,bool fractureHoles)
```

AST · строки 1180–1208

```
1182 Если (!fractureHoles)
1183   Вызывает holesList_.push_back(hole)
1184   Вызывает copyHoles(*hole)
1185   Вызывает copyHoles(*(hole->getOtherActiveTail()))
1186   Возвращает this
1188 Объявляет — ActiveTail<Unit>* h, *v;
1189 Объявляет — ActiveTail<Unit>* other = hole->getOtherActiveTail();
1190 Если (other->getOrient() == VERTICAL)
1193   Записывает в h значение hole
1194   Записывает в v значение other
1195 Иначе
1197   Записывает в h значение other
1198   Записывает в v значение hole
1200 Вызывает h->pushCoordinate(v->getCoordinate())
1205 Объявляет — std::vector<Unit> tmpVec;
1206 Вызывает ActiveTail<Unit>::joinChains(this, h, false, tmpVec)
1207 Возвращает v
```

<a id="sym-1727415"></a>

## boost::polygon::polygon_formation::ActiveTail::getHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1211 · function

```
const std::list<ActiveTail<Unit> * > & boost::polygon::polygon_formation::ActiveTail::getHoles() const
```

Границы Ctags · строки 1211–1213

```
1212 Возвращает holesList_
```

<a id="sym-1727416"></a>

## boost::polygon::polygon_formation::ActiveTail::copyHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1216 · function

```
void boost::polygon::polygon_formation::ActiveTail::copyHoles(ActiveTail<Unit> & that)
```

AST · строки 1216–1218

```
1217 Вызывает holesList_.splice(holesList_.end(), that.holesList_)
```

<a id="sym-1727417"></a>

## boost::polygon::polygon_formation::ActiveTail::solidToRight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1221 · function

```
bool boost::polygon::polygon_formation::ActiveTail::solidToRight() const
```

AST · строки 1221–1222

```
1222 Возвращает getTail()->solidToRight()
```

<a id="sym-1727418"></a>

## boost::polygon::polygon_formation::ActiveTail::getCoord

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1225 · function

```
Unit boost::polygon::polygon_formation::ActiveTail::getCoord() const
```

AST · строки 1225–1226

```
1226 Возвращает getTail()->getEndCoord()
```

<a id="sym-1727419"></a>

## boost::polygon::polygon_formation::ActiveTail::getCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1229 · function

```
Unit boost::polygon::polygon_formation::ActiveTail::getCoordinate() const
```

Возвращает результат getCoord без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1230

```
1230 Возвращает getCoord()
```

<a id="sym-1727420"></a>

## boost::polygon::polygon_formation::ActiveTail::getOrient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1233 · function

```
orientation_2d boost::polygon::polygon_formation::ActiveTail::getOrient() const
```

AST · строки 1233–1234

```
1234 Возвращает getTail()->tailOrient()
```

<a id="sym-1727421"></a>

## boost::polygon::polygon_formation::ActiveTail::pushCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1237 · function

```
void boost::polygon::polygon_formation::ActiveTail::pushCoordinate(Unit coord)
```

AST · строки 1237–1249

```
1239 Объявляет — point_data<Unit> p;
1240 Вызывает p.set(HORIZONTAL, coord)
1241 Вызывает p.set(VERTICAL, coord)
1243 Вызывает p.set(getOrient().get_perpendicular(), getCoordinate())
1244 Объявляет — int oldSegments = tailp_->numSegments();
1245 Вызывает tailp_->pushPoint(p)
1246 Объявляет — int delta = tailp_->numSegments() - oldSegments;
1247 Вызывает addPolyLineSize(delta)
1248 Вызывает otherTailp_->addPolyLineSize(delta)
```

<a id="sym-1727422"></a>

## boost::polygon::polygon_formation::createPolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1254 · function

```
PolyLine<Unit> * boost::polygon::polygon_formation::createPolyLine(orientation_2d orient,Unit coord,Side side)
```

AST · строки 1254–1256

```
1255 Возвращает new PolyLine<Unit>(orient, coord, side)
```

<a id="sym-1727423"></a>

## boost::polygon::polygon_formation::destroyPolyLine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1259 · function

```
void boost::polygon::polygon_formation::destroyPolyLine(PolyLine<Unit> * pLine)
```

AST · строки 1259–1261

```
1260 Операция — delete pLine
```

<a id="sym-1727424"></a>

## boost::polygon::polygon_formation::createActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1264 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::createActiveTail()
```

AST · строки 1264–1267

```
1266 Возвращает new ActiveTail<Unit>()
```

<a id="sym-1727425"></a>

## boost::polygon::polygon_formation::destroyActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1270 · function

```
void boost::polygon::polygon_formation::destroyActiveTail(ActiveTail<Unit> * aTail)
```

AST · строки 1270–1272

```
1271 Операция — delete aTail
```

<a id="sym-1727426"></a>

## boost::polygon::polygon_formation::ActiveTail::destroyContents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1277 · function

```
void boost::polygon::polygon_formation::ActiveTail::destroyContents()
```

AST · строки 1277–1289

```
1278 Вызывает tailp_->disconnectTails()
1279 Объявляет — PolyLine<Unit>* nextPolyLinep = tailp_->next(HEAD);
1280 Объявляет — End end = tailp_->endConnectivity(HEAD);
1281 Вызывает destroyPolyLine(tailp_)
1282 Цикл с условием — while(nextPolyLinep)
1283   Объявляет — End nextEnd = nextPolyLinep->endConnectivity(!end);
1284   Объявляет — PolyLine<Unit>* nextNextPolyLinep = nextPolyLinep->next(!end);
1285   Вызывает destroyPolyLine(nextPolyLinep)
1286   Записывает в end значение nextEnd
1287   Записывает в nextPolyLinep значение nextNextPolyLinep
```

<a id="sym-1727427"></a>

## boost::polygon::polygon_formation::ActiveTail::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1292 · function

```
ActiveTail<Unit>::iterator boost::polygon::polygon_formation::ActiveTail::begin(bool isHole,orientation_2d orient) const
```

Возвращает результат iterator с аргументами this, isHole, orient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1294

```
1293 Возвращает iterator(this, isHole, orient)
```

<a id="sym-1727428"></a>

## boost::polygon::polygon_formation::ActiveTail::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1297 · function

```
ActiveTail<Unit>::iterator boost::polygon::polygon_formation::ActiveTail::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1299

```
1298 Возвращает iterator()
```

<a id="sym-1727429"></a>

## boost::polygon::polygon_formation::ActiveTail::beginHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1302 · function

```
ActiveTail<Unit>::iteratorHoles boost::polygon::polygon_formation::ActiveTail::beginHoles() const
```

Возвращает результат holesList_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1304

```
1303 Возвращает holesList_.begin()
```

<a id="sym-1727430"></a>

## boost::polygon::polygon_formation::ActiveTail::endHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1307 · function

```
ActiveTail<Unit>::iteratorHoles boost::polygon::polygon_formation::ActiveTail::endHoles() const
```

Возвращает результат holesList_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1309

```
1308 Возвращает holesList_.end()
```

<a id="sym-1727431"></a>

## boost::polygon::polygon_formation::ActiveTail::writeOutFigureItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1312 · function

```
void boost::polygon::polygon_formation::ActiveTail::writeOutFigureItrs(iterator & beginOut,iterator & endOut,bool isHole,orientation_2d orient) const
```

AST · строки 1312–1315

```
1313 Записывает в beginOut значение begin(isHole, orient)
1314 Записывает в endOut значение end()
```

<a id="sym-1727432"></a>

## boost::polygon::polygon_formation::ActiveTail::writeOutFigureHoleItrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1318 · function

```
void boost::polygon::polygon_formation::ActiveTail::writeOutFigureHoleItrs(iteratorHoles & beginOut,iteratorHoles & endOut) const
```

AST · строки 1318–1321

```
1319 Записывает в beginOut значение beginHoles()
1320 Записывает в endOut значение endHoles()
```

<a id="sym-1727433"></a>

## boost::polygon::polygon_formation::ActiveTail::writeOutFigure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1324 · function

```
void boost::polygon::polygon_formation::ActiveTail::writeOutFigure(std::vector<Unit> & outVec,bool isHole) const
```

AST · строки 1324–1358

```
1326 Объявляет — std::size_t size = outVec.size();
1327 Вызывает outVec.push_back(0)
1328 Объявляет — PolyLine<Unit>* nextPolyLinep = 0;
1329 Если (!isHole)
1330   Записывает в nextPolyLinep значение otherTailp_->tailp_->writeOut(outVec)
1331 Иначе
1332   Записывает в nextPolyLinep значение tailp_->writeOut(outVec)
1334 Объявляет — Unit firsty = outVec[size + 1];
1335 Если ((getOrient() == HORIZONTAL) ^ !isHole)
1337   Объявляет — typename std::vector<Unit>::iterator tmpItr = outVec.begin();
1338   Обновляет tmpItr операцией += с size
1339   Вызывает outVec.erase(++tmpItr)
1341 Объявляет — End startEnd = tailp_->endConnectivity(HEAD);
1342 Если (isHole)
1342   Записывает в startEnd значение otherTailp_->tailp_->endConnectivity(HEAD)
1343 Цикл с условием — while(nextPolyLinep)
1344   Объявляет — bool nextStartEnd = nextPolyLinep->endConnectivity(!startEnd);
1345   Записывает в nextPolyLinep значение nextPolyLinep->writeOut(outVec, startEnd)
1346   Записывает в startEnd значение nextStartEnd
1348 Если ((getOrient() == HORIZONTAL) ^ !isHole)
1350   Вызывает outVec.push_back(firsty)
1354 Записывает в outVec[size] значение outVec.size() - 1 - size
1357 Обновляет outVec[size] операцией *= с (isHole ? -1 : 1)
```

<a id="sym-1727434"></a>

## boost::polygon::polygon_formation::PolyLine::writeOut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1362 · function

```
PolyLine<Unit> * boost::polygon::polygon_formation::PolyLine::writeOut(std::vector<Unit> & outVec,End startEnd) const
```

AST · строки 1362–1377

```
1363 Если (startEnd == HEAD)
1365   Вызывает outVec.insert(outVec.end(), ptdata_.begin(), ptdata_.end())
1366   Возвращает tailp_
1367 Иначе
1370   Цикл — for(int i = ptdata_.size() - 1; i >= 0; --i)
1371     Вызывает outVec.push_back(ptdata_[i])
1375   Возвращает headp_
```

<a id="sym-1727435"></a>

## boost::polygon::polygon_formation::ActiveTail::joinChains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1381 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::ActiveTail::joinChains(ActiveTail<Unit> * at1,ActiveTail<Unit> * at2,bool solid,std::vector<Unit> & outBufferTmp)
```

AST · строки 1381–1431

```
1384 Если (at1->isOtherTail(*at2))
1389   Если (solid)
1394     Возвращает at1
1395   Иначе
1398     Вызывает at1->writeOutFigure(outBufferTmp)
1400     Вызывает at1->copyHoles(*at2)
1401     Объявляет — const std::list<ActiveTail<Unit>*>& holes = at1->getHoles();
1402     Цикл — for(typename std::list<ActiveTail<Unit>*>::const_iterator litr = holes.begin(); litr != holes.end(); ++litr)
1403       Вызывает (*litr)->writeOutFigure(outBufferTmp, true)
1405       Вызывает (*litr)->destroyContents()
1406       Вызывает destroyActiveTail((*litr)->getOtherActiveTail())
1407       Вызывает destroyActiveTail((*litr))
1410     Вызывает at1->destroyContents()
1412     Вызывает destroyActiveTail(at1)
1413     Вызывает destroyActiveTail(at2)
1415   Возвращает 0
1418 Вызывает at1->getTail()->joinTailToTail(*(at2->getTail()))
1419 Записывает в *(at1->getOtherActiveTail()) значение ActiveTail(at1->getOtherTail(), at2->getOtherActiveTail())
1420 Записывает в *(at2->getOtherActiveTail()) значение ActiveTail(at2->getOtherTail(), at1->getOtherActiveTail())
1422 Объявляет — int accumulate = at2->getPolyLineSize() + at1->getPolyLineSize();
1423 Вызывает (at1->getOtherActiveTail())->setPolyLineSize(accumulate)
1424 Вызывает (at2->getOtherActiveTail())->setPolyLineSize(accumulate)
1426 Вызывает at1->getOtherActiveTail()->copyHoles(*at1)
1427 Вызывает at1->getOtherActiveTail()->copyHoles(*at2)
1428 Вызывает destroyActiveTail(at1)
1429 Вызывает destroyActiveTail(at2)
1430 Возвращает 0
```

<a id="sym-1727436"></a>

## boost::polygon::polygon_formation::ActiveTail::joinChains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1436 · function

```
ActiveTail<Unit> * boost::polygon::polygon_formation::ActiveTail::joinChains(ActiveTail<Unit> * at1,ActiveTail<Unit> * at2,bool solid,std::vector<PolygonT> & outBufferTmp)
```

AST · строки 1436–1472

```
1439 Если (at1->isOtherTail(*at2))
1444   Если (solid)
1449     Возвращает at1
1450   Иначе
1453     Вызывает outBufferTmp.push_back(at1)
1454     Вызывает at1->copyHoles(*at2)
1456   Возвращает 0
1459 Вызывает at1->getTail()->joinTailToTail(*(at2->getTail()))
1460 Записывает в *(at1->getOtherActiveTail()) значение ActiveTail<Unit>(at1->getOtherTail(), at2->getOtherActiveTail())
1461 Записывает в *(at2->getOtherActiveTail()) значение ActiveTail<Unit>(at2->getOtherTail(), at1->getOtherActiveTail())
1463 Объявляет — int accumulate = at2->getPolyLineSize() + at1->getPolyLineSize();
1464 Вызывает (at1->getOtherActiveTail())->setPolyLineSize(accumulate)
1465 Вызывает (at2->getOtherActiveTail())->setPolyLineSize(accumulate)
1467 Вызывает at1->getOtherActiveTail()->copyHoles(*at1)
1468 Вызывает at1->getOtherActiveTail()->copyHoles(*at2)
1469 Вызывает destroyActiveTail(at1)
1470 Вызывает destroyActiveTail(at2)
1471 Возвращает 0
```

<a id="sym-1727437"></a>

## boost::polygon::polygon_formation::findAtNext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1474 · function

```
std::map<TKey,T>::iterator boost::polygon::polygon_formation::findAtNext(std::map<TKey,T> & theMap,typename std::map<TKey,T>::iterator pos,const TKey & key)
```

AST · строки 1474–1487

```
1477 Если (pos == theMap.end())
1477   Возвращает theMap.find(key)
1479 Если (pos->first < key)
1480   Возвращает theMap.find(key)
1482 Если (pos->first > key)
1483   Возвращает theMap.end()
1486 Возвращает pos
```

<a id="sym-1727438"></a>

## boost::polygon::polygon_formation::createActiveTailsAsPair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1505 · function

```
std::pair<ActiveTail<Unit> *,ActiveTail<Unit> * > boost::polygon::polygon_formation::createActiveTailsAsPair(Unit x,Unit y,bool solid,ActiveTail<Unit> * phole,bool fractureHoles)
```

AST · строки 1505–1538

```
1506 Объявляет — ActiveTail<Unit>* at1 = 0;
1507 Объявляет — ActiveTail<Unit>* at2 = 0;
1508 Если (!phole || !fractureHoles)
1509   Записывает в at1 значение createActiveTail<Unit>()
1510   Записывает в at2 значение createActiveTail<Unit>()
1511   Записывает в (*at1) значение ActiveTail<Unit>(VERTICAL, x, solid, at2)
1512   Записывает в (*at2) значение ActiveTail<Unit>(HORIZONTAL, y, !solid, at1)
1514   Вызывает at1->getTail()->joinHeadToHead(*(at2->getTail()))
1516   Вызывает at1->addPolyLineSize(1)
1517   Вызывает at2->addPolyLineSize(1)
1519   Если (phole)
1520     Вызывает at1->addHole(phole, fractureHoles)
1521   Возвращает std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*>(at1, at2)
1525 Если (phole->getOrient() == VERTICAL)
1526   Записывает в at2 значение phole
1527 Иначе
1528   Записывает в at2 значение phole->getOtherActiveTail()
1531 Записывает в at1 значение at2->getOtherActiveTail()
1533 Вызывает at1->pushCoordinate(x)
1535 Вызывает at2->pushCoordinate(y)
1537 Возвращает std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*>(at1, at2)
```

<a id="sym-1727439"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::insertNewLeftEdgeIntoTailMap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1557 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::insertNewLeftEdgeIntoTailMap(Unit currentX,Unit yBegin,Unit yEnd,typename std::map<Unit,ActiveTail<Unit> * >::iterator & hint)
```

AST · строки 1557–1570

```
1559 Объявляет — ActiveTail<Unit> *currentTail = NULL;
1560 Объявляет — std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*> tailPair = createActiveTailsAsPair(currentX, yBegin, true, currentTail, fractureHoles_);
1563 Записывает в currentTail значение tailPair.first
1564 Если (!tailMap_.empty())
1565   Операция — ++hint
1567 Записывает в hint значение tailMap_.insert(hint, std::make_pair(yBegin, tailPair.second))
1568 Вызывает currentTail->pushCoordinate(yEnd)
1568 Операция — ++hint
1569 Записывает в hint значение tailMap_.insert(hint, std::make_pair(yEnd, currentTail))
```

<a id="sym-1727440"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::closePartialSimplePolygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1574 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::closePartialSimplePolygon(Unit currentX,ActiveTail<Unit> * pfig,ActiveTail<Unit> * ppfig)
```

AST · строки 1574–1578

```
1576 Вызывает pfig->pushCoordinate(currentX)
1577 Вызывает ActiveTail<Unit>::joinChains(pfig, ppfig, false, outputPolygons_)
```

<a id="sym-1727441"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithLeftEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1598 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithLeftEdges(Unit currentX,const std::vector<interval_data<Unit>> & leftEdges,size_t vertexThreshold)
```

AST · строки 1598–1727

```
1600 Объявляет — typename std::map<Unit, ActiveTail<Unit>* >::iterator succ, succ1;
1601 Объявляет — typename std::map<Unit, ActiveTail<Unit>* >::iterator pred, pred1, hint;
1602 Объявляет — Unit begin, end;
1603 Объявляет — ActiveTail<Unit> *pfig, *ppfig;
1604 Объявляет — std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*> tailPair;
1605 Объявляет — size_t pfig_size = 0;
1607 Записывает в hint значение tailMap_.begin()
1608 Цикл — for(size_t i=0; i < leftEdges.size(); i++)
1609   Записывает в begin значение leftEdges[i].get(LOW)
1609   Записывает в end значение leftEdges[i].get(HIGH)
1610   Записывает в succ значение findAtNext(tailMap_, hint, begin)
1611   Записывает в pred значение findAtNext(tailMap_, hint, end)
1613   Если (succ != tailMap_.end() && pred != tailMap_.end())
1615     Записывает в pfig значение succ->second
1615     Записывает в ppfig значение pred->second
1616     Записывает в pfig_size значение pfig->getPolyLineSize() + ppfig->getPolyLineSize()
1618     Если (pfig_size >= vertexThreshold)
1619       Объявляет — size_t bsize = pfig->getPolyLineSize();
1620       Объявляет — size_t usize = ppfig->getPolyLineSize();
1622       Если (usize+2 < vertexThreshold)
1624         Записывает в succ1 значение succ
1624         Операция — --succ1
1625         Вызывает assert((succ1 != tailMap_.end()) && ((succ->second)->getOtherActiveTail() == succ1->second))
1627         Вызывает closePartialSimplePolygon(currentX, succ1->second, succ->second)
1628         Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, succ1->first, true, NULL, fractureHoles_)
1632         Записывает в succ1->second значение tailPair.second
1633         Вызывает ActiveTail<Unit>::joinChains(tailPair.first, pred->second, true, outputPolygons_)
1635       Иначе
1635         Если (bsize+2 < vertexThreshold)
1637           Записывает в pred1 значение pred
1637           Операция — ++pred1
1638           Вызывает assert(pred1 != tailMap_.end() && ((pred1->second)->getOtherActiveTail() == pred->second))
1640           Вызывает closePartialSimplePolygon(currentX, pred->second, pred1->second)
1643           Записывает в pred1->second значение pfig
1644           Вызывает pfig->pushCoordinate(currentX)
1645           Вызывает pfig->pushCoordinate(pred1->first)
1646         Иначе
1648           Записывает в succ1 значение succ
1648           Операция — --succ1
1649           Записывает в pred1 значение pred
1649           Операция — ++pred1
1650           Вызывает assert(pred1 != tailMap_.end() && succ1 != tailMap_.end())
1651           Вызывает assert((pred1->second)->getOtherActiveTail() == pred->second)
1652           Вызывает assert((succ1->second)->getOtherActiveTail() == succ->second)
1654           Вызывает closePartialSimplePolygon(currentX, succ1->second, succ->second)
1655           Вызывает closePartialSimplePolygon(currentX, pred->second, pred1->second)
1657           Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, succ1->first, true, NULL, fractureHoles_)
1659           Записывает в succ1->second значение tailPair.second
1660           Записывает в pred1->second значение tailPair.first
1661           Вызывает (tailPair.first)->pushCoordinate(pred1->first)
1663     Иначе
1665       Вызывает pfig->pushCoordinate(currentX)
1666       Вызывает ActiveTail<Unit>::joinChains(pfig, ppfig, true, outputPolygons_)
1668     Записывает в hint значение pred
1668     Операция — ++hint
1669     Вызывает tailMap_.erase(succ)
1669     Вызывает tailMap_.erase(pred)
1670   Иначе
1670     Если (succ == tailMap_.end() && pred != tailMap_.end())
1672       Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, begin, true, NULL, fractureHoles_)
1674       Записывает в hint значение pred
1674       Операция — ++hint
1675       Записывает в hint значение tailMap_.insert(hint, std::make_pair(begin, tailPair.second))
1677       Записывает в pfig значение pred->second
1678       Записывает в pfig_size значение pfig->getPolyLineSize() + 2
1679       Если (pfig_size >= vertexThreshold)
1681         Записывает в pred1 значение pred
1681         Операция — ++pred1
1682         Вызывает assert((pred1 != tailMap_.end()) && ((pred1->second)->getOtherActiveTail() == pred->second))
1684         Вызывает closePartialSimplePolygon(currentX, pred->second, pred1->second)
1687         Записывает в pred1->second значение tailPair.first
1688         Вызывает (tailPair.first)->pushCoordinate(pred1->first)
1689       Иначе
1691         Вызывает ActiveTail<Unit>::joinChains(tailPair.first, pfig, true, outputPolygons_)
1694       Вызывает tailMap_.erase(pred)
1695     Иначе
1695       Если (succ != tailMap_.end() && pred == tailMap_.end())
1697         Записывает в hint значение succ
1697         Операция — ++hint
1698         Записывает в hint значение tailMap_.insert(hint, std::make_pair(end, (ActiveTail<Unit> *) NULL))
1699         Записывает в pfig значение succ->second
1700         Записывает в pfig_size значение pfig->getPolyLineSize() + 2
1701         Если (pfig_size >= vertexThreshold)
1703           Записывает в succ1 значение succ
1703           Операция — --succ1
1704           Вызывает assert((succ1 != tailMap_.end()) && (succ1->second == pfig->getOtherActiveTail()))
1706           Записывает в ppfig значение succ1->second
1707           Вызывает closePartialSimplePolygon(currentX, ppfig, pfig)
1710           Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, succ1->first, true, NULL, fractureHoles_)
1712           Записывает в succ1->second значение tailPair.second
1713           Записывает в hint->second значение tailPair.first
1714           Вызывает (tailPair.first)->pushCoordinate(end)
1715         Иначе
1717           Записывает в hint->second значение pfig
1718           Вызывает pfig->pushCoordinate(currentX)
1719           Вызывает pfig->pushCoordinate(end)
1721         Вызывает tailMap_.erase(succ)
1722       Иначе
1724         Вызывает insertNewLeftEdgeIntoTailMap(currentX, begin, end, hint)
```

<a id="sym-1727442"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithRightEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1731 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::updatePartialSimplePolygonsWithRightEdges(Unit currentX,const std::vector<interval_data<Unit>> & rightEdges,size_t vertexThreshold)
```

AST · строки 1731–1873

```
1735 Объявляет — typename std::map<Unit, ActiveTail<Unit>* >::iterator succ, pred, hint;
1736 Объявляет — std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*> tailPair;
1737 Объявляет — Unit begin, end;
1738 Объявляет — size_t i = 0;
1740 Вызывает assert(rightEdges.empty() || !tailMap_.empty() )
1742 Цикл с условием — while( i < rightEdges.size() )
1744   Записывает в pred значение tailMap_.lower_bound(rightEdges[i].get(HIGH))
1745   Вызывает assert(pred != tailMap_.end())
1746   Записывает в succ значение pred
1746   Операция — --succ
1747   Вызывает assert(pred != succ)
1748   Записывает в end значение pred->first
1748   Записывает в begin значение succ->first
1751   Объявляет — bool found_solid_opening = false;
1752   Объявляет — bool erase_succ = true, erase_pred = true;
1753   Объявляет — Unit solid_opening_begin = 0;
1754   Объявляет — Unit solid_opening_end = 0;
1755   Объявляет — size_t j = i+1;
1756   Объявляет — ActiveTail<Unit> *pfig = succ->second;
1757   Объявляет — ActiveTail<Unit> *ppfig = pred->second;
1758   Объявляет — size_t partial_fig_size = pfig->getPolyLineSize();
1760   Вызывает assert(succ->second && (pfig)->getOtherActiveTail() == ppfig)
1762   Записывает в hint значение succ
1763   Объявляет — Unit key = rightEdges[i].get(LOW);
1764   Если (begin != key)
1765     Записывает в found_solid_opening значение true
1766     Записывает в solid_opening_begin значение begin
1766     Записывает в solid_opening_end значение key
1769   Цикл с условием — while(j < rightEdges.size() && rightEdges[j].get(HIGH) <= end)
1770     Если (rightEdges[j-1].get(HIGH) != rightEdges[j].get(LOW))
1771       Если (!found_solid_opening)
1772         Записывает в found_solid_opening значение true
1773         Записывает в solid_opening_begin значение rightEdges[j-1].get(HIGH)
1774         Записывает в solid_opening_end значение rightEdges[j].get(LOW)
1775       Иначе
1776         Операция — ++hint
1777         Вызывает insertNewLeftEdgeIntoTailMap(currentX, rightEdges[j-1].get(HIGH), rightEdges[j].get(LOW), hint)
1781     Операция — j++
1785   Если (end != rightEdges[j-1].get(HIGH))
1786     Если (!found_solid_opening)
1787       Записывает в found_solid_opening значение true
1788       Записывает в solid_opening_begin значение rightEdges[j-1].get(HIGH)
1788       Записывает в solid_opening_end значение end
1789     Иначе
1792       Объявляет — Unit lbegin = rightEdges[j-1].get(HIGH);
1793       Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, lbegin, true, NULL, fractureHoles_)
1795       Записывает в hint значение tailMap_.insert(pred, std::make_pair(lbegin, tailPair.second))
1796       Записывает в pred->second значение tailPair.first
1797       Вызывает (tailPair.first)->pushCoordinate(end)
1798       Записывает в erase_pred значение false
1802   Объявляет — size_t vertex_delta = ((begin != solid_opening_begin) && (end != solid_opening_end)) ? 4 : 2;
1805   Если (!found_solid_opening)
1807     Вызывает pfig->pushCoordinate(currentX)
1808     Вызывает ActiveTail<Unit>::joinChains(pfig, ppfig, false, outputPolygons_)
1809     Записывает в hint значение pred
1809     Операция — ++hint
1810   Иначе
1810     Если (partial_fig_size+vertex_delta >= vertexThreshold)
1812       Вызывает closePartialSimplePolygon(currentX, pfig, ppfig)
1813       Вызывает assert(begin != solid_opening_begin || end != solid_opening_end)
1815       Если (begin != solid_opening_begin && end != solid_opening_end)
1816         Вызывает insertNewLeftEdgeIntoTailMap(currentX, solid_opening_begin, solid_opening_end, hint)
1818       Иначе
1818         Если (begin == solid_opening_begin)
1820           Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, solid_opening_begin, true, NULL, fractureHoles_)
1822           Записывает в succ->second значение tailPair.second
1823           Записывает в hint значение succ
1823           Операция — ++hint
1824           Записывает в hint значение tailMap_.insert(pred, std::make_pair(solid_opening_end, tailPair.first))
1826           Вызывает (tailPair.first)->pushCoordinate(solid_opening_end)
1827           Записывает в erase_succ значение false
1828         Иначе
1830           Записывает в tailPair значение createActiveTailsAsPair<Unit>(currentX, solid_opening_begin, true, NULL, fractureHoles_)
1832           Записывает в hint значение tailMap_.insert(pred, std::make_pair(solid_opening_begin, tailPair.second))
1834           Записывает в pred->second значение tailPair.first
1835           Вызывает (tailPair.first)->pushCoordinate(solid_opening_end)
1836           Записывает в erase_pred значение false
1838     Иначе
1840       Если (begin != solid_opening_begin)
1841         Вызывает pfig->pushCoordinate(currentX)
1842         Вызывает pfig->pushCoordinate(solid_opening_begin)
1844         Записывает в hint значение succ
1844         Операция — ++hint
1845         Записывает в hint значение tailMap_.insert(hint, std::make_pair(solid_opening_begin, pfig))
1846       Иначе
1847         Записывает в erase_succ значение false
1850       Если (end != solid_opening_end)
1851         Объявляет — std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*> tailPair = createActiveTailsAsPair<Unit>(currentX, solid_opening_end, false, NULL, fractureHoles_);
1854         Записывает в hint значение pred
1854         Операция — ++hint
1855         Записывает в hint значение tailMap_.insert(hint, std::make_pair(solid_opening_end, tailPair.second))
1857         Вызывает ActiveTail<Unit>::joinChains(tailPair.first, ppfig, false, outputPolygons_)
1859       Иначе
1860         Записывает в erase_pred значение false
1865   Если (erase_succ)
1866     Вызывает tailMap_.erase(succ)
1868   Если (erase_pred)
1869     Вызывает tailMap_.erase(pred)
1871   Записывает в i значение j
```

<a id="sym-1727443"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::maintainPartialSimplePolygonInvariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1880 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::maintainPartialSimplePolygonInvariant(iterator & beginOutput,iterator & endOutput,Unit currentX,const std::vector<interval_data<Unit>> & l,const std::vector<interval_data<Unit>> & r,size_t vertexThreshold)
```

AST · строки 1880–1895

```
1884 Вызывает clearOutput_()
1885 Если (!l.empty())
1886   Вызывает updatePartialSimplePolygonsWithLeftEdges(currentX, l, vertexThreshold)
1889 Если (!r.empty())
1890   Вызывает updatePartialSimplePolygonsWithRightEdges(currentX, r, vertexThreshold)
1892 Записывает в beginOutput значение outputPolygons_.begin()
1893 Записывает в endOutput значение outputPolygons_.end()
```

<a id="sym-1727444"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::processEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 1993 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::processEdges(iterator & beginOutput,iterator & endOutput,Unit currentX,std::vector<interval_data<Unit>> & leftEdges,std::vector<interval_data<Unit>> & rightEdges,size_t vertexThreshold)
```

AST · строки 1993–2161

```
1997 Вызывает clearOutput_()
1998 Объявляет — typename std::map<Unit, ActiveTail<Unit>*>::iterator nextMapItr;
2000 Объявляет — unsigned int leftIndex = 0;
2001 Объявляет — unsigned int rightIndex = 0;
2002 Объявляет — bool bottomAlreadyProcessed = false;
2003 Объявляет — ActiveTail<Unit>* currentTail = 0;
2004 Объявляет — const Unit UnitMax = (std::numeric_limits<Unit>::max)();
2006 Если (vertexThreshold < (std::numeric_limits<size_t>::max)())
2007   Вызывает maintainPartialSimplePolygonInvariant(beginOutput, endOutput, currentX, leftEdges, rightEdges, vertexThreshold)
2009   Завершает вызов без значения
2012 Записывает в nextMapItr значение tailMap_.begin()
2013 Цикл с условием — while(leftIndex < leftEdges.size() || rightIndex < rightEdges.size())
2014   Объявляет — interval_data<Unit> edges[2] = {interval_data<Unit> (UnitMax, UnitMax), interval_data<Unit> (UnitMax, UnitMax)};
2016   Объявляет — bool haveNextEdge = true;
2017   Если (leftIndex < leftEdges.size())
2018     Записывает в edges[0] значение leftEdges[leftIndex]
2019   Иначе
2020     Записывает в haveNextEdge значение false
2021   Если (rightIndex < rightEdges.size())
2022     Записывает в edges[1] значение rightEdges[rightIndex]
2023   Иначе
2024     Записывает в haveNextEdge значение false
2025   Объявляет — bool trailingEdge = edges[1].get(LOW) < edges[0].get(LOW);
2026   Объявляет — interval_data<Unit> & edge = edges[trailingEdge];
2027   Объявляет — interval_data<Unit> & nextEdge = edges[!trailingEdge];
2029   Если (!bottomAlreadyProcessed)
2033     Объявляет — typename std::map<Unit, ActiveTail<Unit>*>::iterator thisMapItr = findAtNext(tailMap_, nextMapItr, edge.get(LOW));
2034     Если (thisMapItr != tailMap_.end())
2037       Объявляет — ActiveTail<Unit>* tail = thisMapItr->second;
2038       Если (currentTail)
2040         Записывает в currentTail значение tail->addHole(currentTail, fractureHoles_)
2041         Если (!fractureHoles_)
2042           Вызывает currentTail->pushCoordinate(currentX)
2043       Иначе
2044         Записывает в currentTail значение tail
2045         Вызывает currentTail->pushCoordinate(currentX)
2048       Записывает в nextMapItr значение thisMapItr
2049       Операция — ++nextMapItr
2051       Вызывает tailMap_.erase(thisMapItr)
2052     Иначе
2057       Объявляет — std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*> tailPair = createActiveTailsAsPair(currentX, edge.get(LOW), !trailingEdge, currentTail, fractureHoles_);
2059       Записывает в currentTail значение tailPair.first
2060       Вызывает tailMap_.insert(nextMapItr, std::pair<Unit, ActiveTail<Unit>*>(edge.get(LOW), tailPair.second))
2065   Если (haveNextEdge && edge.get(HIGH) == nextEdge.get(LOW))
2067     Записывает в bottomAlreadyProcessed значение true
2068     Объявляет — typename std::map<Unit, ActiveTail<Unit>*>::iterator thisMapItr = findAtNext(tailMap_, nextMapItr, edge.get(HIGH));
2069     Если (thisMapItr == tailMap_.end())
2070       Завершает вызов без значения
2071     Если (trailingEdge)
2079       Объявляет — ActiveTail<Unit>* tail = thisMapItr->second;
2081       Вызывает ActiveTail<Unit>::joinChains(currentTail, tail, false, outputPolygons_)
2085       Объявляет — std::pair<ActiveTail<Unit>*, ActiveTail<Unit>*> tailPair = createActiveTailsAsPair<Unit>(currentX, edge.get(HIGH), true, 0, fractureHoles_);
2087       Записывает в currentTail значение tailPair.first
2088       Записывает в thisMapItr->second значение tailPair.second
2089     Иначе
2097       Вызывает currentTail->pushCoordinate(edge.get(HIGH))
2099       Вызывает thisMapItr->second->pushCoordinate(currentX)
2101       Вызывает std::swap(currentTail, thisMapItr->second)
2103     Записывает в nextMapItr значение thisMapItr
2104     Операция — ++nextMapItr
2105   Иначе
2107     Записывает в bottomAlreadyProcessed значение false
2109     Объявляет — typename std::map<Unit, ActiveTail<Unit>*>::iterator thisMapItr = findAtNext(tailMap_, nextMapItr, edge.get(HIGH));
2110     Если (thisMapItr != tailMap_.end())
2114       Объявляет — ActiveTail<Unit>* tail = thisMapItr->second;
2116       Записывает в currentTail значение ActiveTail<Unit>::joinChains(currentTail, tail, !trailingEdge, outputPolygons_)
2117       Записывает в nextMapItr значение thisMapItr
2118       Операция — ++nextMapItr
2119       Если (currentTail)
2120         Объявляет — Unit nextItrY = UnitMax;
2121         Если (nextMapItr != tailMap_.end())
2122           Записывает в nextItrY значение nextMapItr->first
2125         Объявляет — Unit leftY = UnitMax;
2126         Если (leftIndex + 1 < leftEdges.size())
2127           Записывает в leftY значение leftEdges[leftIndex+1].get(LOW)
2128         Объявляет — Unit rightY = nextEdge.get(LOW);
2129         Если (!haveNextEdge || (nextItrY < leftY && nextItrY < rightY))
2131           Записывает в tail значение nextMapItr->second
2132           Записывает в tail значение tail->addHole(currentTail, fractureHoles_)
2133           Если (fractureHoles_)
2135             Вызывает tail->pushCoordinate(nextItrY)
2136             Записывает в nextMapItr->second значение tail
2139           Записывает в currentTail значение 0
2143       Вызывает tailMap_.erase(thisMapItr)
2144     Иначе
2146       Вызывает currentTail->pushCoordinate(edge.get(HIGH))
2148       Вызывает tailMap_.insert(nextMapItr, std::pair<Unit, ActiveTail<Unit>*>(edge.get(HIGH), currentTail))
2150       Записывает в currentTail значение 0
2156   Обновляет leftIndex операцией += с !trailingEdge
2157   Обновляет rightIndex операцией += с trailingEdge
2159 Записывает в beginOutput значение outputPolygons_.begin()
2160 Записывает в endOutput значение outputPolygons_.end()
```

<a id="sym-1727445"></a>

## boost::polygon::polygon_formation::ScanLineToPolygonItrs::clearOutput_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 2164 · function

```
void boost::polygon::polygon_formation::ScanLineToPolygonItrs::clearOutput_()
```

AST · строки 2164–2181

```
2165 Цикл — for(std::size_t i = 0; i < outputPolygons_.size(); ++i)
2166   Объявляет — ActiveTail<Unit>* at1 = outputPolygons_[i].yield();
2167   Объявляет — const std::list<ActiveTail<Unit>*>& holes = at1->getHoles();
2168   Цикл — for(typename std::list<ActiveTail<Unit>*>::const_iterator litr = holes.begin(); litr != holes.end(); ++litr)
2170     Вызывает (*litr)->destroyContents()
2171     Вызывает destroyActiveTail((*litr)->getOtherActiveTail())
2172     Вызывает destroyActiveTail((*litr))
2175   Вызывает at1->destroyContents()
2177   Вызывает destroyActiveTail((at1)->getOtherActiveTail())
2178   Вызывает destroyActiveTail(at1)
2180 Вызывает outputPolygons_.clear()
```

<a id="sym-1727446"></a>

## boost::polygon::get_polygons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_formation.hpp, строка 2197 · function

```
unsigned int boost::polygon::get_polygons(output_container & container,iterator_type begin,iterator_type end,orientation_2d orient,bool fracture_holes,concept_type,size_t sliceThreshold=(std::numeric_limits<size_t>::max)())
```

AST · строки 2197–2283

```
2201 Операция — typedef typename output_container::value_type polygon_type;
2202 Операция — typedef typename std::iterator_traits<iterator_type>::value_type::first_type coordinate_type;
2203 Объявляет — polygon_type poly;
2204 Объявляет — unsigned int countPolygons = 0;
2205 Операция — typedef typename geometry_concept<polygon_type>::type polygon_concept_type;
2206 Объявляет — polygon_formation::ScanLineToPolygonItrs<true, coordinate_type, polygon_concept_type> scanlineToPolygonItrsV(fracture_holes);
2207 Объявляет — polygon_formation::ScanLineToPolygonItrs<false, coordinate_type, polygon_concept_type> scanlineToPolygonItrsH(fracture_holes);
2208 Объявляет — std::vector<interval_data<coordinate_type> > leftEdges;
2209 Объявляет — std::vector<interval_data<coordinate_type> > rightEdges;
2210 Объявляет — coordinate_type prevPos = (std::numeric_limits<coordinate_type>::max)();
2211 Объявляет — coordinate_type prevY = (std::numeric_limits<coordinate_type>::max)();
2212 Объявляет — int count = 0;
2213 Цикл — for(iterator_type itr = begin; itr != end; ++ itr)
2215   Объявляет — coordinate_type pos = (*itr).first;
2216   Если (pos != prevPos)
2217     Если (orient == VERTICAL)
2218       Объявляет — typename polygon_formation::ScanLineToPolygonItrs<true, coordinate_type, polygon_concept_type>::iterator itrPoly, itrPolyEnd;
2219       Вызывает scanlineToPolygonItrsV.processEdges(itrPoly, itrPolyEnd, prevPos, leftEdges, rightEdges, sliceThreshold)
2221       Цикл — for( ; itrPoly != itrPolyEnd; ++ itrPoly)
2222         Операция — ++countPolygons
2223         Вызывает assign(poly, *itrPoly)
2224         Вызывает container.insert(container.end(), poly)
2226     Иначе
2227       Объявляет — typename polygon_formation::ScanLineToPolygonItrs<false, coordinate_type, polygon_concept_type>::iterator itrPoly, itrPolyEnd;
2228       Вызывает scanlineToPolygonItrsH.processEdges(itrPoly, itrPolyEnd, prevPos, leftEdges, rightEdges, sliceThreshold)
2230       Цикл — for( ; itrPoly != itrPolyEnd; ++ itrPoly)
2231         Операция — ++countPolygons
2232         Вызывает assign(poly, *itrPoly)
2233         Вызывает container.insert(container.end(), poly)
2236     Вызывает leftEdges.clear()
2237     Вызывает rightEdges.clear()
2238     Записывает в prevPos значение pos
2239     Записывает в prevY значение (*itr).second.first
2240     Записывает в count значение (*itr).second.second
2241     Переходит к следующей итерации — continue;
2243   Объявляет — coordinate_type y = (*itr).second.first;
2244   Если (count != 0 && y != prevY)
2245     Объявляет — std::pair<interval_data<coordinate_type>, int> element(interval_data<coordinate_type>(prevY, y), count);
2246     Если (element.second == 1)
2247       Если (leftEdges.size() && leftEdges.back().high() == element.first.low())
2248         Вызывает encompass(leftEdges.back(), element.first)
2249       Иначе
2250         Вызывает leftEdges.push_back(element.first)
2252     Иначе
2253       Если (rightEdges.size() && rightEdges.back().high() == element.first.low())
2254         Вызывает encompass(rightEdges.back(), element.first)
2255       Иначе
2256         Вызывает rightEdges.push_back(element.first)
2261   Записывает в prevY значение y
2262   Обновляет count операцией += с (*itr).second.second
2264 Если (orient == VERTICAL)
2265   Объявляет — typename polygon_formation::ScanLineToPolygonItrs<true, coordinate_type, polygon_concept_type>::iterator itrPoly, itrPolyEnd;
2266   Вызывает scanlineToPolygonItrsV.processEdges(itrPoly, itrPolyEnd, prevPos, leftEdges, rightEdges, sliceThreshold)
2267   Цикл — for( ; itrPoly != itrPolyEnd; ++ itrPoly)
2268     Операция — ++countPolygons
2269     Вызывает assign(poly, *itrPoly)
2270     Вызывает container.insert(container.end(), poly)
2272 Иначе
2273   Объявляет — typename polygon_formation::ScanLineToPolygonItrs<false, coordinate_type, polygon_concept_type>::iterator itrPoly, itrPolyEnd;
2274   Вызывает scanlineToPolygonItrsH.processEdges(itrPoly, itrPolyEnd, prevPos, leftEdges, rightEdges, sliceThreshold)
2276   Цикл — for( ; itrPoly != itrPolyEnd; ++ itrPoly)
2277     Операция — ++countPolygons
2278     Вызывает assign(poly, *itrPoly)
2279     Вызывает container.insert(container.end(), poly)
2282 Возвращает countPolygons
```

<a id="sym-1727447"></a>

## boost::polygon::polygon_set_data::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 14 · function

```
void boost::polygon::polygon_set_data::clean() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_POLYGON_POLYGON_SET_VIEW_HPP
```

AST · строки 14–42

```
15 Если (dirty_)
33   Вызывает sort()
34   Объявляет — arbitrary_boolean_op<coordinate_type> abo;
35   Объявляет — polygon_set_data<coordinate_type> tmp2;
36   Вызывает abo.execute(tmp2, begin(), end(), end(), end(), 0)
37   Вызывает data_.swap(tmp2.data_)
38   Записывает в is_45_ значение tmp2.is_45_
39   Записывает в dirty_ значение false
```

<a id="sym-1727448"></a>

## boost::polygon::polygon_set_data::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 45 · function

```
void boost::polygon::polygon_set_data::clean() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_POLYGON_POLYGON_SET_VIEW_HPP
```

AST · строки 45–55

```
46 Если (dirty_)
47   Вызывает sort()
48   Объявляет — arbitrary_boolean_op<double> abo;
49   Объявляет — polygon_set_data<double> tmp2;
50   Вызывает abo.execute(tmp2, begin(), end(), end(), end(), 0)
51   Вызывает data_.swap(tmp2.data_)
52   Записывает в is_45_ значение tmp2.is_45_
53   Записывает в dirty_ значение false
```

<a id="sym-1727449"></a>

## boost::polygon::insert_into_view_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 58 · prototype

```
void boost::polygon::insert_into_view_arg(value_type & dest,const arg_type & arg)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727467)

<a id="sym-1727450"></a>

## boost::polygon::polygon_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 69 · prototype

```
iterator_type boost::polygon::polygon_set_traits::begin(const polygon_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727463)

<a id="sym-1727451"></a>

## boost::polygon::polygon_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 70 · prototype

```
iterator_type boost::polygon::polygon_set_traits::end(const polygon_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727464)

<a id="sym-1727452"></a>

## boost::polygon::polygon_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 72 · prototype

```
bool boost::polygon::polygon_set_traits::clean(const polygon_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727465)

<a id="sym-1727453"></a>

## boost::polygon::polygon_set_traits::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 74 · prototype

```
bool boost::polygon::polygon_set_traits::sort(const polygon_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727466)

<a id="sym-1727454"></a>

## boost::polygon::execute_boolean_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 93 · function

```
void boost::polygon::execute_boolean_op(value_type & output_,const geometry_type_1 & lvalue_,const geometry_type_2 & rvalue_)
```

AST · строки 93–123

```
94 Операция — typedef geometry_type_1 ltype;
96 Операция — typedef typename polygon_set_traits<ltype>::coordinate_type coordinate_type;
97 Объявляет — value_type linput_;
98 Объявляет — value_type rinput_;
99 Вызывает insert_into_view_arg(linput_, lvalue_)
100 Вызывает insert_into_view_arg(rinput_, rvalue_)
101 Объявляет — polygon_45_set_data<coordinate_type> l45, r45, o45;
119 Объявляет — arbitrary_boolean_op<coordinate_type> abo;
120 Вызывает abo.execute(output_, linput_.begin(), linput_.end(), rinput_.begin(), rinput_.end(), op_type)
```

<a id="sym-1727455"></a>

## boost::polygon::polygon_set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 137 · prototype

```
polygon_set_view & boost::polygon::polygon_set_view::operator =(const polygon_set_view &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727456"></a>

## boost::polygon::polygon_set_view::polygon_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 139 · function

```
boost::polygon::polygon_set_view::polygon_set_view(const ltype & lvalue,const rtype & rvalue)
```

AST · строки 139–141

```
140 Инициализирует — : lvalue_(lvalue), rvalue_(rvalue), output_(), evaluated_(false)
141 Пустое тело функции.
```

<a id="sym-1727457"></a>

## boost::polygon::polygon_set_view::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 145 · function

```
const value_type & boost::polygon::polygon_set_view::value() const
```

Границы Ctags · строки 145–151

```
146 Если (!evaluated_)
147   Записывает в evaluated_ значение true
148   Вызывает execute_boolean_op<value_type, ltype, rtype, op_type>(output_, lvalue_, rvalue_)
150 Возвращает output_
```

<a id="sym-1727458"></a>

## boost::polygon::polygon_set_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 153 · function

```
iterator_type boost::polygon::polygon_set_view::begin() const
```

AST · строки 153–153

```
153 Возвращает value().begin()
```

<a id="sym-1727459"></a>

## boost::polygon::polygon_set_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 154 · function

```
iterator_type boost::polygon::polygon_set_view::end() const
```

AST · строки 154–154

```
154 Возвращает value().end()
```

<a id="sym-1727460"></a>

## boost::polygon::polygon_set_view::dirty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 156 · function

```
bool boost::polygon::polygon_set_view::dirty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–156

```
156 Возвращает false
```

<a id="sym-1727461"></a>

## boost::polygon::polygon_set_view::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 157 · function

```
bool boost::polygon::polygon_set_view::sorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–157

```
157 Возвращает true
```

<a id="sym-1727462"></a>

## boost::polygon::polygon_set_view::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 159 · function

```
void boost::polygon::polygon_set_view::sort() const
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1727463"></a>

## boost::polygon::polygon_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 165 · function

```
polygon_set_traits<polygon_set_view<ltype,rtype,op_type>>::iterator_type boost::polygon::polygon_set_traits::begin(const polygon_set_view<ltype,rtype,op_type> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–167

```
166 Возвращает polygon_set.begin()
```

<a id="sym-1727464"></a>

## boost::polygon::polygon_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 171 · function

```
polygon_set_traits<polygon_set_view<ltype,rtype,op_type>>::iterator_type boost::polygon::polygon_set_traits::end(const polygon_set_view<ltype,rtype,op_type> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает polygon_set.end()
```

<a id="sym-1727465"></a>

## boost::polygon::polygon_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 176 · function

```
bool boost::polygon::polygon_set_traits::clean(const polygon_set_view<ltype,rtype,op_type> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–177

```
177 Возвращает true
```

<a id="sym-1727466"></a>

## boost::polygon::polygon_set_traits::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 180 · function

```
bool boost::polygon::polygon_set_traits::sort(const polygon_set_view<ltype,rtype,op_type> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–181

```
181 Возвращает true
```

<a id="sym-1727467"></a>

## boost::polygon::insert_into_view_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 184 · function

```
void boost::polygon::insert_into_view_arg(value_type & dest,const arg_type & arg)
```

AST · строки 184–190

```
185 Операция — typedef typename polygon_set_traits<arg_type>::iterator_type literator;
186 Объявляет — literator itr1, itr2;
187 Записывает в itr1 значение polygon_set_traits<arg_type>::begin(arg)
188 Записывает в itr2 значение polygon_set_traits<arg_type>::end(arg)
189 Вызывает dest.insert(itr1, itr2)
```

<a id="sym-1727468"></a>

## boost::polygon::self_assignment_boolean_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 193 · function

```
geometry_type_1 & boost::polygon::self_assignment_boolean_op(geometry_type_1 & lvalue_,const geometry_type_2 & rvalue_)
```

Границы Ctags · строки 193–201

```
194 Операция — typedef geometry_type_1 ltype;
195 Операция — typedef typename polygon_set_traits<ltype>::coordinate_type coordinate_type;
196 Операция — typedef polygon_set_data<coordinate_type> value_type;
197 Объявляет — value_type output_;
198 Вызывает execute_boolean_op<value_type, geometry_type_1, geometry_type_2, op_type>(output_, lvalue_, rvalue_)
199 Вызывает polygon_set_mutable_traits<geometry_type_1>::set(lvalue_, output_.begin(), output_.end())
200 Возвращает lvalue_
```

<a id="sym-1727469"></a>

## boost::polygon::polygon_set_data::polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 206 · function

```
boost::polygon::polygon_set_data::polygon_set_data(const polygon_set_view<ltype,rtype,op_type> & that)
```

AST · строки 206–207

```
206 Инициализирует — : data_(that.value().data_), dirty_(that.value().dirty_), unsorted_(that.value().unsorted_), is_45_(that.value().is_45_)
207 Пустое тело функции.
```

<a id="sym-1727470"></a>

## boost::polygon::polygon_set_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_set_view.hpp, строка 211 · function

```
bool boost::polygon::polygon_set_data::operator ==(const polygon_set_data<coordinate_type> & p) const
```

AST · строки 211–216

```
212 Операция — typedef polygon_set_data<coordinate_type> value_type;
213 Объявляет — value_type output_;
214 Вызывает execute_boolean_op<value_type, value_type, value_type, 2>(output_, (*this), p)
215 Возвращает output_.data_.empty()
```

<a id="sym-1727471"></a>

## boost::polygon::detail::simplify_detail::simplify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_simplify.hpp, строка 16 · function

```
std::size_t boost::polygon::detail::simplify_detail::simplify(std::vector<T> & dst,const std::vector<T> & src,typename coordinate_traits<typename point_traits<T>::coordinate_type>::coordinate_distance len)
```

AST · строки 16–111

```
21 Объявляет — using namespace boost::polygon;
22 Операция — typedef typename point_traits<T>::coordinate_type coordinate_type;
23 Операция — typedef typename coordinate_traits<coordinate_type>::area_type ftype;
24 Операция — typedef typename std::vector<T>::const_iterator iter;
26 Объявляет — std::vector<T> out;
27 Вызывает out.reserve(src.size())
28 Записывает в dst значение src
29 Объявляет — std::size_t final_result = 0;
30 Объявляет — std::size_t orig_size = src.size();
33 Объявляет — bool closed = equivalence(src.front(), src.back());
38 Объявляет — bool not_done = true;
39 Цикл с условием — while(not_done)
40   Если (dst.size() < 3)
41     Вызывает dst.clear()
42     Возвращает orig_size
47   Объявляет — ftype len2 = ftype(len) * ftype(len);
48   Цикл — for(iter prev=dst.begin(), i=prev+1, next; /**/; i = next)
49     Записывает в next значение i+1
50     Если (next == dst.end())
51       Записывает в next значение dst.begin()
54     Объявляет — ftype ax = x(*prev), ay = y(*prev);
55     Объявляет — ftype bx = x(*i), by = y(*i);
56     Объявляет — ftype cx = x(*next), cy = y(*next);
59     Объявляет — ftype abx = bx-ax, aby = by-ay;
60     Объявляет — ftype bcx = cx-bx, bcy = cy-by;
61     Объявляет — ftype acx = cx-ax, acy = cy-ay;
64     Объявляет — ftype ab_ab = abx*abx + aby*aby;
65     Объявляет — ftype bc_bc = bcx*bcx + bcy*bcy;
66     Объявляет — ftype ac_ac = acx*acx + acy*acy;
67     Объявляет — ftype ab_ac = abx*acx + aby*acy;
70     Объявляет — ftype projf = ab_ac / ac_ac;
71     Объявляет — ftype projx = acx * projf, projy = acy * projf;
74     Объявляет — ftype perpx = abx - projx, perpy = aby - projy;
80     Объявляет — ftype f2 = (projx*acx + projy*acx) / ac_ac;
83     Объявляет — ftype dist2;
84     Если (f2 < 0)
84       Записывает в dist2 значение ab_ab
85     Иначе
85       Если (f2 > 1)
85         Записывает в dist2 значение bc_bc
86       Иначе
86         Записывает в dist2 значение perpx*perpx + perpy*perpy
88     Если (dist2 > len2)
89       Записывает в prev значение i
90       Вызывает out.push_back(*i)
93     Если (i == dst.begin())
94       Выходит из ближайшего цикла или switch — break;
96   Объявляет — std::size_t result = dst.size() - out.size();
97   Если (result == 0)
98     Записывает в not_done значение false
99   Иначе
100     Обновляет final_result операцией += с result
101     Записывает в dst значение out
102     Вызывает out.clear()
105 Если (closed)
107   Операция — --final_result
108   Вызывает dst.push_back(dst.front())
110 Возвращает final_result
```

<a id="sym-1727472"></a>

## boost::polygon::polygon_sort_adaptor::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_sort_adaptor.hpp, строка 32 · function

```
void boost::polygon::polygon_sort_adaptor::sort(RandomAccessIterator_Type _First,RandomAccessIterator_Type _Last)
```

Передаёт управление std::sort с аргументами _First, _Last. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
35 Вызывает std::sort(_First, _Last)
```

<a id="sym-1727473"></a>

## boost::polygon::polygon_sort_adaptor::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_sort_adaptor.hpp, строка 40 · function

```
void boost::polygon::polygon_sort_adaptor::sort(RandomAccessIterator_Type _First,RandomAccessIterator_Type _Last,const Pred_Type & _Comp)
```

Передаёт управление std::sort с аргументами _First, _Last, _Comp. Сам вызов записан как отдельная инструкция.

AST · строки 40–45

```
44 Вызывает std::sort(_First, _Last, _Comp)
```

<a id="sym-1727474"></a>

## boost::polygon::polygon_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_sort_adaptor.hpp, строка 50 · function

```
void boost::polygon::polygon_sort(iter_type _b_,iter_type _e_)
```

AST · строки 50–53

```
52 Вызывает polygon_sort_adaptor<typename dummy_to_delay_instantiation<iter_type>::unit_type>::sort(_b_, _e_)
```

<a id="sym-1727475"></a>

## boost::polygon::polygon_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_sort_adaptor.hpp, строка 58 · function

```
void boost::polygon::polygon_sort(iter_type _b_,iter_type _e_,const pred_type & _pred_)
```

AST · строки 58–61

```
60 Вызывает polygon_sort_adaptor<typename dummy_to_delay_instantiation<iter_type>::unit_type>::sort(_b_, _e_, _pred_)
```

<a id="sym-1727476"></a>

## boost::polygon::property_merge_point::property_merge_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 17 · function

```
boost::polygon::property_merge_point::property_merge_point()
```

AST · строки 17–17

```
17 Инициализирует — : x_(), y_()
17 Пустое тело функции.
```

<a id="sym-1727477"></a>

## boost::polygon::property_merge_point::property_merge_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 18 · function

```
boost::polygon::property_merge_point::property_merge_point(coordinate_type x,coordinate_type y)
```

AST · строки 18–18

```
18 Инициализирует — : x_(x), y_(y)
18 Пустое тело функции.
```

<a id="sym-1727478"></a>

## boost::polygon::property_merge_point::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 20 · function

```
bool boost::polygon::property_merge_point::operator ==(const property_merge_point & that) const
```

AST · строки 20–20

```
20 Возвращает x_ == that.x_ && y_ == that.y_
```

<a id="sym-1727479"></a>

## boost::polygon::property_merge_point::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 21 · function

```
bool boost::polygon::property_merge_point::operator !=(const property_merge_point & that) const
```

AST · строки 21–21

```
21 Возвращает !((*this) == that)
```

<a id="sym-1727480"></a>

## boost::polygon::property_merge_point::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 22 · function

```
bool boost::polygon::property_merge_point::operator <(const property_merge_point & that) const
```

AST · строки 22–26

```
23 Если (x_ < that.x_)
23   Возвращает true
24 Если (x_ > that.x_)
24   Возвращает false
25 Возвращает y_ < that.y_
```

<a id="sym-1727481"></a>

## boost::polygon::property_merge_point::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 27 · function

```
coordinate_type boost::polygon::property_merge_point::x() const
```

AST · строки 27–27

```
27 Возвращает x_
```

<a id="sym-1727482"></a>

## boost::polygon::property_merge_point::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 28 · function

```
coordinate_type boost::polygon::property_merge_point::y() const
```

AST · строки 28–28

```
28 Возвращает y_
```

<a id="sym-1727483"></a>

## boost::polygon::property_merge_point::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 29 · function

```
void boost::polygon::property_merge_point::x(coordinate_type value)
```

Выполняет присваивание x_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в x_ значение value
```

<a id="sym-1727484"></a>

## boost::polygon::property_merge_point::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 30 · function

```
void boost::polygon::property_merge_point::y(coordinate_type value)
```

Выполняет присваивание y_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в y_ значение value
```

<a id="sym-1727485"></a>

## boost::polygon::property_merge_interval::property_merge_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 38 · function

```
boost::polygon::property_merge_interval::property_merge_interval()
```

AST · строки 38–38

```
38 Инициализирует — : low_(), high_()
38 Пустое тело функции.
```

<a id="sym-1727486"></a>

## boost::polygon::property_merge_interval::property_merge_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 39 · function

```
boost::polygon::property_merge_interval::property_merge_interval(coordinate_type low,coordinate_type high)
```

AST · строки 39–39

```
39 Инициализирует — : low_(low), high_(high)
39 Пустое тело функции.
```

<a id="sym-1727487"></a>

## boost::polygon::property_merge_interval::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 41 · function

```
bool boost::polygon::property_merge_interval::operator ==(const property_merge_interval & that) const
```

AST · строки 41–41

```
41 Возвращает low_ == that.low_ && high_ == that.high_
```

<a id="sym-1727488"></a>

## boost::polygon::property_merge_interval::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 42 · function

```
bool boost::polygon::property_merge_interval::operator !=(const property_merge_interval & that) const
```

AST · строки 42–42

```
42 Возвращает !((*this) == that)
```

<a id="sym-1727489"></a>

## boost::polygon::property_merge_interval::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 43 · function

```
bool boost::polygon::property_merge_interval::operator <(const property_merge_interval & that) const
```

AST · строки 43–47

```
44 Если (low_ < that.low_)
44   Возвращает true
45 Если (low_ > that.low_)
45   Возвращает false
46 Возвращает high_ < that.high_
```

<a id="sym-1727490"></a>

## boost::polygon::property_merge_interval::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 48 · function

```
coordinate_type boost::polygon::property_merge_interval::low() const
```

AST · строки 48–48

```
48 Возвращает low_
```

<a id="sym-1727491"></a>

## boost::polygon::property_merge_interval::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 49 · function

```
coordinate_type boost::polygon::property_merge_interval::high() const
```

AST · строки 49–49

```
49 Возвращает high_
```

<a id="sym-1727492"></a>

## boost::polygon::property_merge_interval::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 50 · function

```
void boost::polygon::property_merge_interval::low(coordinate_type value)
```

Выполняет присваивание low_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в low_ значение value
```

<a id="sym-1727493"></a>

## boost::polygon::property_merge_interval::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 51 · function

```
void boost::polygon::property_merge_interval::high(coordinate_type value)
```

Выполняет присваивание high_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в high_ значение value
```

<a id="sym-1727494"></a>

## boost::polygon::merge_scanline::populate_property_merge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 74 · function

```
void boost::polygon::merge_scanline::populate_property_merge_data(property_merge_data & pmd,iT input_begin,iT input_end,const property_type & property,orientation_2d_type orient)
```

AST · строки 74–86

```
76 Цикл — for( ; input_begin != input_end; ++input_begin)
77   Объявляет — std::pair<property_merge_point<coordinate_type>, std::pair<property_type, int> > element;
78   Если (orient == HORIZONTAL)
79     Записывает в element.first значение property_merge_point<coordinate_type>((*input_begin).second.first, (*input_begin).first)
80   Иначе
81     Записывает в element.first значение property_merge_point<coordinate_type>((*input_begin).first, (*input_begin).second.first)
82   Записывает в element.second.first значение property
83   Записывает в element.second.second значение (*input_begin).second.second
84   Вызывает pmd.push_back(element)
```

<a id="sym-1727495"></a>

## boost::polygon::merge_scanline::merge_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 90 · function

```
boost::polygon::merge_scanline::merge_scanline()
```

AST · строки 90–90

```
90 Инициализирует — : output(), scanline(), currentVertex(), tmpVector(), previousY(), countFromBelow(), scanlinePosition()
90 Пустое тело функции.
```

<a id="sym-1727496"></a>

## boost::polygon::merge_scanline::merge_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 91 · function

```
boost::polygon::merge_scanline::merge_scanline(const merge_scanline & that)
```

AST · строки 91–99

```
91 Инициализирует — : output(that.output), scanline(that.scanline), currentVertex(that.currentVertex), tmpVector(that.tmpVector), previousY(that.previousY), countFromBelow(that.countFromBelow), scanlinePosition(that.scanlinePosition)
99 Пустое тело функции.
```

<a id="sym-1727497"></a>

## boost::polygon::merge_scanline::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 100 · function

```
merge_scanline & boost::polygon::merge_scanline::operator =(const merge_scanline & that)
```

Границы Ctags · строки 100–109

```
101 Записывает в output значение that.output
102 Записывает в scanline значение that.scanline
103 Записывает в currentVertex значение that.currentVertex
104 Записывает в tmpVector значение that.tmpVector
105 Записывает в previousY значение that.previousY
106 Записывает в countFromBelow значение that.countFromBelow
107 Записывает в scanlinePosition значение that.scanlinePosition
108 Возвращает *this
```

<a id="sym-1727498"></a>

## boost::polygon::merge_scanline::perform_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 112 · function

```
void boost::polygon::merge_scanline::perform_merge(result_type & result,property_merge_data & data)
```

AST · строки 112–150

```
113 Если (data.empty())
113   Завершает вызов без значения
115 Вызывает polygon_sort(data.begin(), data.end(), less_vertex_data<vertex_property>())
117 Объявляет — bool firstIteration = true;
118 Записывает в scanlinePosition значение scanline.end()
119 Цикл — for(std::size_t i = 0; i < data.size(); ++i)
120   Если (firstIteration)
121     Вызывает mergeProperty(currentVertex.second, data[i].second)
122     Записывает в currentVertex.first значение data[i].first
123     Записывает в firstIteration значение false
124   Иначе
125     Если (data[i].first != currentVertex.first)
126       Если (data[i].first.x() != currentVertex.first.x())
127         Вызывает processVertex(output)
129         Вызывает countFromBelow.clear()
130         Вызывает writeOutput(currentVertex.first.x(), result, output)
131         Вызывает currentVertex.second.clear()
132         Вызывает mergeProperty(currentVertex.second, data[i].second)
133         Записывает в currentVertex.first значение data[i].first
135       Иначе
136         Вызывает processVertex(output)
137         Вызывает currentVertex.second.clear()
138         Вызывает mergeProperty(currentVertex.second, data[i].second)
139         Записывает в currentVertex.first значение data[i].first
141     Иначе
142       Вызывает mergeProperty(currentVertex.second, data[i].second)
146 Вызывает processVertex(output)
147 Вызывает writeOutput(currentVertex.first.x(), result, output)
```

<a id="sym-1727499"></a>

## boost::polygon::merge_scanline::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 158 · function

```
boost::polygon::merge_scanline::less_vertex_data::less_vertex_data()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1727500"></a>

## boost::polygon::merge_scanline::less_vertex_data::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 159 · function

```
bool boost::polygon::merge_scanline::less_vertex_data::operator ()(const T & lvalue,const T & rvalue) const
```

AST · строки 159–164

```
160 Если (lvalue.first.x() < rvalue.first.x())
160   Возвращает true
161 Если (lvalue.first.x() > rvalue.first.x())
161   Возвращает false
162 Если (lvalue.first.y() < rvalue.first.y())
162   Возвращает true
163 Возвращает false
```

<a id="sym-1727501"></a>

## boost::polygon::merge_scanline::lessPropertyCount::lessPropertyCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 169 · function

```
boost::polygon::merge_scanline::lessPropertyCount::lessPropertyCount()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1727502"></a>

## boost::polygon::merge_scanline::lessPropertyCount::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 170 · function

```
bool boost::polygon::merge_scanline::lessPropertyCount::operator ()(const T & a,const T & b)
```

Результат определяет оператор < для левого операнда a.first и правого операнда b.first.

AST · строки 170–172

```
171 Возвращает a.first < b.first
```

<a id="sym-1727503"></a>

## boost::polygon::merge_scanline::mergeProperty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 177 · function

```
void boost::polygon::merge_scanline::mergeProperty(property_map & lvalue,std::pair<property_type,int> & rvalue)
```

AST · строки 177–192

```
178 Объявляет — typename property_map::iterator itr = std::lower_bound(lvalue.begin(), lvalue.end(), rvalue, lessPropertyCount<std::pair<property_type, int> >());
180 Если (itr == lvalue.end() || (*itr).first != rvalue.first)
182   Вызывает lvalue.insert(itr, rvalue)
183 Иначе
184   Обновляет (*itr).second операцией += с rvalue.second
185   Если ((*itr).second == 0)
186     Вызывает lvalue.erase(itr)
```

<a id="sym-1727504"></a>

## boost::polygon::merge_scanline::setProperty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 213 · function

```
void boost::polygon::merge_scanline::setProperty(property_set & pset,property_map & pmap)
```

AST · строки 213–219

```
214 Цикл — for(typename property_map::iterator itr = pmap.begin(); itr != pmap.end(); ++itr)
215   Если ((*itr).second > 0)
216     Вызывает pset.insert(pset.end(), (*itr).first)
```

<a id="sym-1727505"></a>

## boost::polygon::merge_scanline::mergeCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 233 · function

```
void boost::polygon::merge_scanline::mergeCount(property_map & lvalue,property_map & rvalue)
```

AST · строки 233–284

```
234 Объявляет — typename property_map::iterator litr = lvalue.begin();
235 Объявляет — typename property_map::iterator ritr = rvalue.begin();
236 Вызывает tmpVector.clear()
237 Цикл с условием — while(litr != lvalue.end() && ritr != rvalue.end())
238   Если ((*litr).first <= (*ritr).first)
239     Если (!tmpVector.empty() && (*litr).first == tmpVector.back().first)
241       Обновляет tmpVector.back().second операцией += с (*litr).second
242     Иначе
243       Вызывает tmpVector.push_back(*litr)
245     Операция — ++litr
246   Иначе
246     Если ((*ritr).first <= (*litr).first)
247       Если (!tmpVector.empty() && (*ritr).first == tmpVector.back().first)
249         Обновляет tmpVector.back().second операцией += с (*ritr).second
250       Иначе
251         Вызывает tmpVector.push_back(*ritr)
253       Операция — ++ritr
256 Цикл с условием — while(litr != lvalue.end())
257   Если (!tmpVector.empty() && (*litr).first == tmpVector.back().first)
259     Обновляет tmpVector.back().second операцией += с (*litr).second
260   Иначе
261     Вызывает tmpVector.push_back(*litr)
263   Операция — ++litr
265 Цикл с условием — while(ritr != rvalue.end())
266   Если (!tmpVector.empty() && (*ritr).first == tmpVector.back().first)
268     Обновляет tmpVector.back().second операцией += с (*ritr).second
269   Иначе
270     Вызывает tmpVector.push_back(*ritr)
272   Операция — ++ritr
274 Вызывает lvalue.clear()
275 Цикл — for(std::size_t i = 0; i < tmpVector.size(); ++i)
276   Если (tmpVector[i].second != 0)
277     Вызывает lvalue.push_back(tmpVector[i])
```

<a id="sym-1727506"></a>

## boost::polygon::merge_scanline::processVertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 286 · function

```
void boost::polygon::merge_scanline::processVertex(edge_property_vector & output)
```

AST · строки 286–421

```
287 Если (!countFromBelow.empty())
294   Объявляет — property_merge_interval<coordinate_type> currentInterval(previousY, currentVertex.first.y());
295   Объявляет — coordinate_type currentY = currentInterval.low();
296   Если (scanlinePosition == scanline.end() || (*scanlinePosition).first != previousY)
298     Записывает в scanlinePosition значение scanline.lower_bound(previousY)
300   Объявляет — scanline_iterator previousScanlinePosition = scanlinePosition;
301   Операция — ++scanlinePosition
302   Цикл с условием — while(scanlinePosition != scanline.end())
303     Объявляет — coordinate_type elementY = (*scanlinePosition).first;
304     Если (elementY <= currentInterval.high())
305       Объявляет — property_map& countOnLeft = (*previousScanlinePosition).second;
306       Объявляет — edge_property element;
307       Вызывает output.push_back(element)
308       Записывает в output.back().first значение property_merge_interval<coordinate_type>((*previousScanlinePosition).first, elementY)
309       Вызывает setProperty(output.back().second.first, countOnLeft)
310       Вызывает mergeCount(countOnLeft, countFromBelow)
311       Вызывает setProperty(output.back().second.second, countOnLeft)
312       Если (output.back().second.first == output.back().second.second)
313         Вызывает output.pop_back()
315       Иначе
315         Если (output.size() > 1)
316           Объявляет — edge_property& secondToLast = output[output.size()-2];
317           Если (secondToLast.first.high() == output.back().first.low() && secondToLast.second.first == output.back().second.first && secondToLast.second.second == output.back().second.second)
322             Вызывает secondToLast.first.high(output.back().first.high())
323             Вызывает output.pop_back()
326       Если (previousScanlinePosition == scanline.begin())
327         Если (countOnLeft.empty())
328           Вызывает scanline.erase(previousScanlinePosition)
330       Иначе
331         Объявляет — scanline_iterator tmpitr = previousScanlinePosition;
332         Операция — --tmpitr
333         Если ((*tmpitr).second == (*previousScanlinePosition).second)
334           Вызывает scanline.erase(previousScanlinePosition)
337     Иначе
337       Если (currentY < currentInterval.high())
340         Объявляет — std::pair<coordinate_type, property_map> elementScan;
341         Записывает в elementScan.first значение currentInterval.high()
342         Записывает в elementScan.second значение (*previousScanlinePosition).second
343         Записывает в scanlinePosition значение scanline.insert(scanlinePosition, elementScan)
344         Переходит к следующей итерации — continue;
345       Иначе
346         Выходит из ближайшего цикла или switch — break;
348     Записывает в previousScanlinePosition значение scanlinePosition
349     Записывает в currentY значение previousY = elementY
350     Операция — ++scanlinePosition
351     Если (scanlinePosition == scanline.end() && currentY < currentInterval.high())
354       Объявляет — std::pair<coordinate_type, property_map> elementScan;
355       Записывает в elementScan.first значение currentInterval.high()
356       Записывает в scanlinePosition значение scanline.insert(scanline.end(), elementScan)
359   Если (scanlinePosition == scanline.end() && currentY < currentInterval.high())
365     Вызывает mergeCount(scanline[currentY], countFromBelow)
366     Объявляет — std::pair<coordinate_type, property_map> elementScan;
367     Записывает в elementScan.first значение currentInterval.high()
368     Вызывает scanline.insert(scanline.end(), elementScan)
370     Объявляет — edge_property element;
371     Вызывает output.push_back(element)
372     Записывает в output.back().first значение property_merge_interval<coordinate_type>(currentY, currentInterval.high())
373     Вызывает setProperty(output.back().second.second, countFromBelow)
374     Вызывает mergeCount(countFromBelow, currentVertex.second)
375   Иначе
376     Вызывает mergeCount(countFromBelow, currentVertex.second)
377     Если (countFromBelow.empty())
378       Если (previousScanlinePosition == scanline.begin())
379         Если ((*previousScanlinePosition).second.empty())
380           Вызывает scanline.erase(previousScanlinePosition)
384       Иначе
385         Объявляет — scanline_iterator tmpitr = previousScanlinePosition;
386         Операция — --tmpitr
387         Если ((*tmpitr).second == (*previousScanlinePosition).second)
388           Вызывает scanline.erase(previousScanlinePosition)
395 Иначе
397   Записывает в countFromBelow значение currentVertex.second
398   Записывает в scanlinePosition значение scanline.lower_bound(currentVertex.first.y())
399   Если (scanlinePosition != scanline.end())
400     Если ((*scanlinePosition).first != currentVertex.first.y())
401       Если (scanlinePosition != scanline.begin())
403         Операция — --scanlinePosition
405         Объявляет — property_map& countOnLeft = (*scanlinePosition).second;
406         Объявляет — std::pair<coordinate_type, property_map> element(currentVertex.first.y(), countOnLeft);
407         Записывает в scanlinePosition значение scanline.insert(scanlinePosition, element)
408       Иначе
409         Объявляет — property_map countOnLeft;
410         Объявляет — std::pair<coordinate_type, property_map> element(currentVertex.first.y(), countOnLeft);
411         Записывает в scanlinePosition значение scanline.insert(scanlinePosition, element)
414   Иначе
415     Объявляет — property_map countOnLeft;
416     Объявляет — std::pair<coordinate_type, property_map> element(currentVertex.first.y(), countOnLeft);
417     Записывает в scanlinePosition значение scanline.insert(scanlinePosition, element)
420 Записывает в previousY значение currentVertex.first.y()
```

<a id="sym-1727507"></a>

## boost::polygon::merge_scanline::assertRedundant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 424 · function

```
int boost::polygon::merge_scanline::assertRedundant(T & t)
```

AST · строки 424–439

```
425 Если (t.empty())
425   Возвращает 0
426 Объявляет — int count = 0;
427 Объявляет — typename T::iterator itr = t.begin();
428 Если ((*itr).second.empty())
429   Операция — ++count
430 Объявляет — typename T::iterator itr2 = itr;
431 Операция — ++itr2
432 Цикл с условием — while(itr2 != t.end())
433   Если ((*itr).second == (*itr2).second)
434     Операция — ++count
435   Записывает в itr значение itr2
436   Операция — ++itr2
438 Возвращает count
```

<a id="sym-1727508"></a>

## boost::polygon::merge_scanline::performExtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 442 · function

```
void boost::polygon::merge_scanline::performExtract(T & result,property_merge_data & data)
```

AST · строки 442–479

```
443 Если (data.empty())
443   Завершает вызов без значения
445 Вызывает polygon_sort(data.begin(), data.end(), less_vertex_data<vertex_property>())
448 Объявляет — bool firstIteration = true;
449 Записывает в scanlinePosition значение scanline.end()
450 Цикл — for(std::size_t i = 0; i < data.size(); ++i)
451   Если (firstIteration)
452     Вызывает mergeProperty(currentVertex.second, data[i].second)
453     Записывает в currentVertex.first значение data[i].first
454     Записывает в firstIteration значение false
455   Иначе
456     Если (data[i].first != currentVertex.first)
457       Если (data[i].first.x() != currentVertex.first.x())
458         Вызывает processVertex(output)
460         Вызывает countFromBelow.clear()
461         Вызывает writeGraph(result, output, scanline)
462         Вызывает currentVertex.second.clear()
463         Вызывает mergeProperty(currentVertex.second, data[i].second)
464         Записывает в currentVertex.first значение data[i].first
465       Иначе
466         Вызывает processVertex(output)
467         Вызывает currentVertex.second.clear()
468         Вызывает mergeProperty(currentVertex.second, data[i].second)
469         Записывает в currentVertex.first значение data[i].first
471     Иначе
472       Вызывает mergeProperty(currentVertex.second, data[i].second)
476 Вызывает processVertex(output)
477 Вызывает writeGraph(result, output, scanline)
```

<a id="sym-1727509"></a>

## boost::polygon::merge_scanline::insertEdges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 482 · function

```
void boost::polygon::merge_scanline::insertEdges(T & graph,property_set & p1,property_set & p2)
```

AST · строки 482–491

```
483 Цикл — for(typename property_set::iterator itr = p1.begin(); itr != p1.end(); ++itr)
484   Цикл — for(typename property_set::iterator itr2 = p2.begin(); itr2 != p2.end(); ++itr2)
485     Если (*itr != *itr2)
486       Вызывает graph[*itr].insert(*itr2)
487       Вызывает graph[*itr2].insert(*itr)
```

<a id="sym-1727510"></a>

## boost::polygon::merge_scanline::propertySetAbove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 494 · function

```
void boost::polygon::merge_scanline::propertySetAbove(coordinate_type y,property_set & ps,T & scanline)
```

AST · строки 494–499

```
495 Вызывает ps.clear()
496 Объявляет — typename T::iterator itr = scanline.find(y);
497 Если (itr != scanline.end())
498   Вызывает setProperty(ps, (*itr).second)
```

<a id="sym-1727511"></a>

## boost::polygon::merge_scanline::propertySetBelow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 502 · function

```
void boost::polygon::merge_scanline::propertySetBelow(coordinate_type y,property_set & ps,T & scanline)
```

AST · строки 502–509

```
503 Вызывает ps.clear()
504 Объявляет — typename T::iterator itr = scanline.find(y);
505 Если (itr != scanline.begin())
506   Операция — --itr
507   Вызывает setProperty(ps, (*itr).second)
```

<a id="sym-1727512"></a>

## boost::polygon::merge_scanline::writeGraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 512 · function

```
void boost::polygon::merge_scanline::writeGraph(T & graph,edge_property_vector & output,T2 & scanline)
```

AST · строки 512–555

```
513 Если (output.empty())
513   Завершает вызов без значения
514 Объявляет — edge_property* previousEdgeP = &(output[0]);
515 Объявляет — bool firstIteration = true;
516 Объявляет — property_set ps;
517 Цикл — for(std::size_t i = 0; i < output.size(); ++i)
518   Объявляет — edge_property& previousEdge = *previousEdgeP;
519   Объявляет — edge_property& edge = output[i];
520   Если (previousEdge.first.high() == edge.first.low())
522     Вызывает insertEdges(graph, edge.second.first, previousEdge.second.first)
524     Вызывает insertEdges(graph, edge.second.first, previousEdge.second.second)
526     Вызывает insertEdges(graph, edge.second.second, previousEdge.second.second)
528     Вызывает insertEdges(graph, edge.second.second, previousEdge.second.first)
529   Иначе
530     Если (!firstIteration)
532       Вызывает propertySetAbove(previousEdge.first.high(), ps, scanline)
533       Вызывает insertEdges(graph, ps, previousEdge.second.first)
534       Вызывает insertEdges(graph, ps, previousEdge.second.second)
537     Вызывает propertySetBelow(edge.first.high(), ps, scanline)
538     Вызывает insertEdges(graph, ps, edge.second.first)
539     Вызывает insertEdges(graph, ps, edge.second.second)
541   Записывает в firstIteration значение false
543   Вызывает insertEdges(graph, edge.second.second, edge.second.first)
545   Вызывает insertEdges(graph, edge.second.second, edge.second.second)
547   Вызывает insertEdges(graph, edge.second.first, edge.second.first)
548   Записывает в previousEdgeP значение &(output[i])
550 Объявляет — edge_property& previousEdge = *previousEdgeP;
551 Вызывает propertySetAbove(previousEdge.first.high(), ps, scanline)
552 Вызывает insertEdges(graph, ps, previousEdge.second.first)
553 Вызывает insertEdges(graph, ps, previousEdge.second.second)
554 Вызывает output.clear()
```

<a id="sym-1727513"></a>

## boost::polygon::merge_scanline::writeOutput

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge.hpp, строка 558 · function

```
void boost::polygon::merge_scanline::writeOutput(coordinate_type x,Result & result,edge_property_vector & output)
```

AST · строки 558–583

```
559 Цикл — for(std::size_t i = 0; i < output.size(); ++i)
560   Объявляет — edge_property& edge = output[i];
562   Если (!edge.second.first.empty())
563     Объявляет — typename Result::iterator itr = result.find(edge.second.first);
564     Если (itr == result.end())
565       Объявляет — std::pair<property_set, polygon_set_type> element(edge.second.first, polygon_set_type(VERTICAL));
566       Записывает в itr значение result.insert(result.end(), element)
568     Объявляет — std::pair<interval_data<coordinate_type>, int> element2(interval_data<coordinate_type>(edge.first.low(), edge.first.high()), -1);
569     Вызывает (*itr).second.insert(x, element2)
571   Если (!edge.second.second.empty())
573     Объявляет — typename Result::iterator itr = result.find(edge.second.second);
574     Если (itr == result.end())
575       Объявляет — std::pair<property_set, polygon_set_type> element(edge.second.second, polygon_set_type(VERTICAL));
576       Записывает в itr значение result.insert(result.end(), element)
578     Объявляет — std::pair<interval_data<coordinate_type>, int> element3(interval_data<coordinate_type>(edge.first.low(), edge.first.high()), 1);
579     Вызывает (*itr).second.insert(x, element3)
582 Вызывает output.clear()
```

<a id="sym-1727514"></a>

## boost::polygon::polygon_45_property_merge::merge_property_maps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 19 · function

```
void boost::polygon::polygon_45_property_merge::merge_property_maps(property_map & mp,const property_map & mp2,bool subtract=false)
```

AST · строки 19–21

```
20 Вызывает polygon_45_touch<Unit>::merge_property_maps(mp, mp2, subtract)
```

<a id="sym-1727515"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::CountMerge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 25 · function

```
boost::polygon::polygon_45_property_merge::CountMerge::CountMerge()
```

AST · строки 25–25

```
25 Инициализирует — : counts()
25 Пустое тело функции.
```

<a id="sym-1727516"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::CountMerge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 28 · function

```
boost::polygon::polygon_45_property_merge::CountMerge::CountMerge(const CountMerge & count)
```

AST · строки 28–28

```
28 Инициализирует — : counts(count.counts)
28 Пустое тело функции.
```

<a id="sym-1727517"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 29 · function

```
bool boost::polygon::polygon_45_property_merge::CountMerge::operator ==(const CountMerge & count) const
```

Результат определяет оператор == для левого операнда counts и правого операнда count.counts.

AST · строки 29–29

```
29 Возвращает counts == count.counts
```

<a id="sym-1727518"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 30 · function

```
bool boost::polygon::polygon_45_property_merge::CountMerge::operator !=(const CountMerge & count) const
```

AST · строки 30–30

```
30 Возвращает !((*this) == count)
```

<a id="sym-1727519"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 32 · function

```
CountMerge & boost::polygon::polygon_45_property_merge::CountMerge::operator =(const CountMerge & count)
```

Границы Ctags · строки 32–32

```
32 Записывает в counts значение count.counts
32 Возвращает *this
```

<a id="sym-1727520"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 33 · function

```
int & boost::polygon::polygon_45_property_merge::CountMerge::operator [](property_type index)
```

Границы Ctags · строки 33–40

```
34 Объявляет — std::vector<std::pair<int, int> >::iterator itr = lower_bound(counts.begin(), counts.end(), std::make_pair(index, int(0)));
35 Если (itr != counts.end() && itr->first == index)
36   Возвращает itr->second
38 Записывает в itr значение counts.insert(itr, std::make_pair(index, int(0)))
39 Возвращает itr->second
```

<a id="sym-1727521"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 50 · function

```
CountMerge & boost::polygon::polygon_45_property_merge::CountMerge::operator +=(const CountMerge & count)
```

Границы Ctags · строки 50–53

```
51 Вызывает merge_property_maps(counts, count.counts, false)
52 Возвращает *this
```

<a id="sym-1727522"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 54 · function

```
CountMerge & boost::polygon::polygon_45_property_merge::CountMerge::operator -=(const CountMerge & count)
```

Границы Ctags · строки 54–57

```
55 Вызывает merge_property_maps(counts, count.counts, true)
56 Возвращает *this
```

<a id="sym-1727523"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 58 · function

```
CountMerge boost::polygon::polygon_45_property_merge::CountMerge::operator +(const CountMerge & count) const
```

AST · строки 58–60

```
59 Возвращает CountMerge(*this)+=count
```

<a id="sym-1727524"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 61 · function

```
CountMerge boost::polygon::polygon_45_property_merge::CountMerge::operator -(const CountMerge & count) const
```

AST · строки 61–63

```
62 Возвращает CountMerge(*this)-=count
```

<a id="sym-1727525"></a>

## boost::polygon::polygon_45_property_merge::CountMerge::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 64 · function

```
CountMerge boost::polygon::polygon_45_property_merge::CountMerge::invert() const
```

AST · строки 64–68

```
65 Объявляет — CountMerge retval;
66 Обновляет retval операцией -= с *this
67 Возвращает retval
```

<a id="sym-1727526"></a>

## boost::polygon::polygon_45_property_merge::merge_45_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 75 · function

```
void boost::polygon::polygon_45_property_merge::merge_45_output_functor::operator ()(cT & output,const CountMerge & count1,const CountMerge & count2,const Point & pt,int rise,direction_1d end)
```

AST с фрагментами · строки 75–98

```
77 Операция — typedef typename cT::key_type keytype;
78 Объявляет — keytype left;
79 Объявляет — keytype right;
80 Объявляет — int edgeType = end == LOW ? -1 : 1;
81 Цикл — for(typename std::vector<std::pair<property_type, int> >::const_iterator itr = count1.counts.begin(); itr != count1.counts.end(); ++itr)
83   Вызывает left.insert(left.end(), (*itr).first)
85 Цикл — for(typename std::vector<std::pair<property_type, int> >::const_iterator itr = count2.counts.begin(); itr != count2.counts.end(); ++itr)
87   Вызывает right.insert(right.end(), (*itr).first)
89 Если (left == right)
89   Завершает вызов без значения
90 Если (!left.empty())
92   Вызывает output[left].insert_clean(typename boolean_op_45<Unit>::Vertex45(pt, rise, -edgeType))
94 Если (!right.empty())
96   Вызывает output[right].insert_clean(typename boolean_op_45<Unit>::Vertex45(pt, rise, edgeType))
```

<a id="sym-1727527"></a>

## boost::polygon::polygon_45_property_merge::lessVertex45Compact::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 106 · function

```
bool boost::polygon::polygon_45_property_merge::lessVertex45Compact::operator ()(const Vertex45Compact & l,const Vertex45Compact & r)
```

Результат определяет оператор < для левого операнда l.first и правого операнда r.first.

AST · строки 106–108

```
107 Возвращает l.first < r.first
```

<a id="sym-1727528"></a>

## boost::polygon::polygon_45_property_merge::performMerge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 112 · function

```
void boost::polygon::polygon_45_property_merge::performMerge(output_type & result,MergeSetData & tsd)
```

AST · строки 112–137

```
114 Вызывает polygon_sort(tsd.begin(), tsd.end(), lessVertex45Compact())
115 Операция — typedef std::vector<std::pair<Point, typename boolean_op_45<Unit>::template Scan45CountT<CountMerge> > > TSD;
116 Объявляет — TSD tsd_;
117 Вызывает tsd_.reserve(tsd.size())
118 Цикл — for(typename MergeSetData::iterator itr = tsd.begin(); itr != tsd.end(); )
119   Объявляет — typename MergeSetData::iterator itr2 = itr;
120   Операция — ++itr2
121   Цикл — for(; itr2 != tsd.end() && itr2->first == itr->first; ++itr2)
122     Обновляет (itr->second) операцией += с (itr2->second)
124   Вызывает tsd_.push_back(std::make_pair(itr->first, itr->second))
125   Записывает в itr значение itr2
127 Объявляет — typename boolean_op_45<Unit>::template Scan45<CountMerge, merge_45_output_functor> scanline;
128 Цикл — for(typename TSD::iterator itr = tsd_.begin(); itr != tsd_.end(); )
129   Объявляет — typename TSD::iterator itr2 = itr;
130   Операция — ++itr2
131   Цикл с условием — while(itr2 != tsd_.end() && itr2->first.x() == itr->first.x())
132     Операция — ++itr2
134   Вызывает scanline.scan(result, itr, itr2)
135   Записывает в itr значение itr2
```

<a id="sym-1727529"></a>

## boost::polygon::polygon_45_property_merge::populateMergeSetData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/property_merge_45.hpp, строка 140 · function

```
void boost::polygon::polygon_45_property_merge::populateMergeSetData(MergeSetData & tsd,iT begin,iT end,property_type property)
```

AST с фрагментами · строки 140–151

```
141 Цикл — for( ; begin != end; ++begin)
142   Объявляет — Vertex45Compact vertex;
143   Обновляет vertex.first операцией = typename с Vertex45Compact::first_type(begin->pt.x() * 2, begin->pt.y() * 2)
144   Вызывает tsd.push_back(vertex)
145   Цикл — for(unsigned int i = 0; i < 4; ++i)
146     Если (begin->count[i])
147       Обновляет tsd.back().second[i][property] операцией += с begin->count[i]
```

<a id="sym-1727530"></a>

## boost::polygon::rectangle_formation::ScanLineToRects::ScanLineToRects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 28 · function

```
boost::polygon::rectangle_formation::ScanLineToRects::ScanLineToRects()
```

AST · строки 28–28

```
28 Инициализирует — : scanData_(), haveCurrentRect_(), currentRect_(), orient_(), currentCoordinate_()
28 Пустое тело функции.
```

<a id="sym-1727531"></a>

## boost::polygon::rectangle_formation::ScanLineToRects::ScanLineToRects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 30 · function

```
boost::polygon::rectangle_formation::ScanLineToRects::ScanLineToRects(orientation_2d orient,rectangle_type model)
```

AST · строки 30–35

```
30 Инициализирует — : scanData_(orientation_2d(orient.to_int() ? VERTICAL : HORIZONTAL)), haveCurrentRect_(false), currentRect_(), orient_(orient), currentCoordinate_()
33 Вызывает assign(currentRect_, model)
34 Записывает в currentCoordinate_ значение (std::numeric_limits<coordinate_type>::max)()
```

<a id="sym-1727532"></a>

## boost::polygon::rectangle_formation::ScanLineToRects::processEdge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 38 · prototype

```
ScanLineToRects & boost::polygon::rectangle_formation::ScanLineToRects::processEdge(CT & rectangles,const interval_data<coordinate_type> & edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727533"></a>

## boost::polygon::rectangle_formation::ScanLineToRects::nextMajorCoordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 40 · function

```
ScanLineToRects & boost::polygon::rectangle_formation::ScanLineToRects::nextMajorCoordinate(coordinate_type currentCoordinate)
```

Границы Ctags · строки 40–47

```
41 Если (haveCurrentRect_)
42   Вызывает scanData_.insert(scanData_.end(), currentRect_)
43   Записывает в haveCurrentRect_ значение false
45 Записывает в currentCoordinate_ значение currentCoordinate
46 Возвращает *this
```

<a id="sym-1727534"></a>

## boost::polygon::rectangle_formation::processEdge_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 52 · function

```
CT & boost::polygon::rectangle_formation::processEdge_(CT & rectangles,ST & scanData,const interval_type & edge,bool & haveCurrentRect,rectangle_type & currentRect,coordinate_type currentCoordinate,orientation_2d orient)
```

AST · строки 52–218

```
55 Операция — typedef typename CT::value_type result_type;
56 Объявляет — bool edgeProcessed = false;
57 Если (!scanData.empty())
60   Объявляет — typename ST::iterator dataIter = scanData.lower_bound(rectangle_type(edge, edge));
62   Цикл с условием — while((dataIter == scanData.end() || (*dataIter).get(orient).get(LOW) > edge.get(LOW)) && dataIter != scanData.begin())
65     Операция — --dataIter
69   Цикл с условием — while(dataIter != scanData.end() && (*dataIter).get(orient).get(LOW) <= edge.get(HIGH))
72     Объявляет — const rectangle_type& rect = *dataIter;
74     Если (rect.get(orient).get(HIGH) >= edge.get(LOW))
75       Если (contains(rect.get(orient), edge, true))
80         Объявляет — rectangle_type tmpRect = rect;
82         Если (rect.get(orient.get_perpendicular()).get(LOW) < currentCoordinate)
85           Вызывает tmpRect.set(orient.get_perpendicular().get_direction(HIGH), currentCoordinate)
87           Объявляет — result_type result;
88           Вызывает assign(result, tmpRect)
89           Вызывает rectangles.insert(rectangles.end(), result)
92         Объявляет — typename ST::iterator nextIter = dataIter;
93         Операция — ++nextIter
94         Вызывает scanData.erase(dataIter)
95         Если (tmpRect.get(orient).get(LOW) < edge.get(LOW))
98           Объявляет — rectangle_type lowRect(tmpRect);
99           Вызывает lowRect.set(orient.get_perpendicular(), interval_data<coordinate_type>(currentCoordinate, currentCoordinate))
101           Вызывает lowRect.set(orient.get_direction(HIGH), edge.get(LOW))
102           Вызывает scanData.insert(nextIter, lowRect)
104         Если (tmpRect.get(orient).get(HIGH) > edge.get(HIGH))
107           Объявляет — rectangle_type highRect(tmpRect);
108           Вызывает highRect.set(orient.get_perpendicular(), interval_data<coordinate_type>(currentCoordinate, currentCoordinate))
110           Вызывает highRect.set(orient.get_direction(LOW), edge.get(HIGH))
111           Вызывает scanData.insert(nextIter, highRect)
114         Записывает в edgeProcessed значение true
115         Выходит из ближайшего цикла или switch — break;
116       Иначе
120         Объявляет — rectangle_type tmpRect = rect;
123         Если (tmpRect.get(orient.get_perpendicular().get_direction(LOW)) < currentCoordinate)
124           Вызывает tmpRect.set(orient.get_perpendicular().get_direction(HIGH), currentCoordinate)
126           Объявляет — result_type result;
127           Вызывает assign(result, tmpRect)
128           Вызывает rectangles.insert(rectangles.end(), result)
131         Объявляет — typename ST::iterator nextIter = dataIter;
132         Операция — ++nextIter
133         Вызывает scanData.erase(dataIter)
134         Записывает в dataIter значение nextIter
135         Если (haveCurrentRect)
136           Если (currentRect.get(orient).get(HIGH) >= edge.get(LOW))
137             Если (!edgeProcessed && currentRect.get(orient.get_direction(HIGH)) > edge.get(LOW))
138               Объявляет — rectangle_type tmpRect2(currentRect);
139               Вызывает tmpRect2.set(orient.get_direction(HIGH), edge.get(LOW))
140               Вызывает scanData.insert(nextIter, tmpRect2)
141               Если (currentRect.get(orient.get_direction(HIGH)) > edge.get(HIGH))
142                 Вызывает currentRect.set(orient, interval_data<coordinate_type>(edge.get(HIGH), currentRect.get(orient.get_direction(HIGH))))
143               Иначе
144                 Записывает в haveCurrentRect значение false
146             Иначе
148               Вызывает currentRect.set(orient.get_direction(HIGH), (std::max)(edge.get(HIGH), tmpRect.get(orient.get_direction(HIGH))))
152           Иначе
154             Вызывает scanData.insert(nextIter, currentRect)
156             Вызывает currentRect.set(orient.get_perpendicular(), interval_data<coordinate_type>(currentCoordinate, currentCoordinate))
158             Вызывает currentRect.set(orient, interval_data<coordinate_type>((std::min)(tmpRect.get(orient).get(LOW), edge.get(LOW)), (std::max)(tmpRect.get(orient).get(HIGH), edge.get(HIGH))))
163         Иначе
164           Записывает в haveCurrentRect значение true
165           Вызывает currentRect.set(orient.get_perpendicular(), interval_data<coordinate_type>(currentCoordinate, currentCoordinate))
167           Вызывает currentRect.set(orient, interval_data<coordinate_type>((std::min)(tmpRect.get(orient).get(LOW), edge.get(LOW)), (std::max)(tmpRect.get(orient).get(HIGH), edge.get(HIGH))))
173         Записывает в edgeProcessed значение true
174         Переходит к следующей итерации — continue;
178     Операция — ++dataIter
182 Если (!edgeProcessed)
183   Если (haveCurrentRect)
184     Если (currentRect.get(orient.get_perpendicular().get_direction(HIGH)) == currentCoordinate && currentRect.get(orient.get_direction(HIGH)) >= edge.get(LOW))
188       Если (currentRect.get(orient.get_direction(HIGH)) > edge.get(LOW))
189         Объявляет — rectangle_type tmpRect(currentRect);
190         Вызывает tmpRect.set(orient.get_direction(HIGH), edge.get(LOW))
191         Вызывает scanData.insert(scanData.end(), tmpRect)
192         Если (currentRect.get(orient.get_direction(HIGH)) > edge.get(HIGH))
193           Вызывает currentRect.set(orient, interval_data<coordinate_type>(edge.get(HIGH), currentRect.get(orient.get_direction(HIGH))))
196           Возвращает rectangles
197         Иначе
198           Записывает в haveCurrentRect значение false
199           Возвращает rectangles
203       Вызывает currentRect.set(orient.get_direction(HIGH), edge.get(HIGH))
204       Возвращает rectangles
206     Вызывает scanData.insert(scanData.end(), currentRect)
207     Записывает в haveCurrentRect значение false
209   Объявляет — rectangle_type tmpRect(currentRect);
210   Вызывает tmpRect.set(orient.get_perpendicular(), interval_data<coordinate_type>(currentCoordinate, currentCoordinate))
212   Вызывает tmpRect.set(orient, edge)
213   Вызывает scanData.insert(tmpRect)
214   Возвращает rectangles
216 Возвращает rectangles
```

<a id="sym-1727535"></a>

## boost::polygon::rectangle_formation::ScanLineToRects::processEdge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 223 · function

```
ScanLineToRects<T> & boost::polygon::rectangle_formation::ScanLineToRects::processEdge(CT & rectangles,const interval_data<coordinate_type> & edge)
```

Границы Ctags · строки 223–227

```
225 Вызывает processEdge_(rectangles, scanData_, edge, haveCurrentRect_, currentRect_, currentCoordinate_, orient_)
226 Возвращает *this
```

<a id="sym-1727536"></a>

## boost::polygon::form_rectangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/rectangle_formation.hpp, строка 242 · function

```
void boost::polygon::form_rectangles(output_container & output,iterator_type begin,iterator_type end,orientation_2d orient,rectangle_concept)
```

AST · строки 242–263

```
244 Операция — typedef typename output_container::value_type rectangle_type;
245 Операция — typedef typename get_coordinate_type_for_rectangles<rectangle_type, typename geometry_concept<rectangle_type>::type>::type Unit;
246 Объявляет — rectangle_data<Unit> model;
247 Объявляет — Unit prevPos = (std::numeric_limits<Unit>::max)();
248 Объявляет — rectangle_formation::ScanLineToRects<rectangle_data<Unit> > scanlineToRects(orient, model);
249 Цикл — for(iterator_type itr = begin; itr != end; ++ itr)
251   Объявляет — Unit pos = (*itr).first;
252   Если (pos != prevPos)
253     Вызывает scanlineToRects.nextMajorCoordinate(pos)
254     Записывает в prevPos значение pos
256   Объявляет — Unit lowy = (*itr).second.first;
257   Объявляет — iterator_type tmp_itr = itr;
258   Операция — ++itr
259   Объявляет — Unit highy = (*itr).second.first;
260   Вызывает scanlineToRects.processEdge(output, interval_data<Unit>(lowy, highy))
261   Если (std::abs((*itr).second.second) > 1)
261     Записывает в itr значение tmp_itr
```

<a id="sym-1727537"></a>

## boost::polygon::line_intersection::compute_histogram_in_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 71 · function

```
void boost::polygon::line_intersection::compute_histogram_in_y(iT begin,iT end,std::size_t size,std::vector<std::pair<Unit,std::pair<std::size_t,std::size_t>>> & histogram)
```

AST · строки 71–90

```
72 Объявляет — std::vector<std::pair<Unit, int> > ends;
73 Вызывает ends.reserve(size * 2)
74 Цикл — for(iT itr = begin ; itr != end; ++itr)
75   Объявляет — int count = (*itr).first.first.y() < (*itr).first.second.y() ? 1 : -1;
76   Вызывает ends.push_back(std::make_pair((*itr).first.first.y(), count))
77   Вызывает ends.push_back(std::make_pair((*itr).first.second.y(), -count))
79 Вызывает polygon_sort(ends.begin(), ends.end())
80 Вызывает histogram.reserve(ends.size())
81 Вызывает histogram.push_back(std::make_pair(ends.front().first, std::make_pair(0, 0)))
82 Цикл — for(typename std::vector<std::pair<Unit, int> >::iterator itr = ends.begin(); itr != ends.end(); ++itr)
83   Если ((*itr).first != histogram.back().first)
84     Вызывает histogram.push_back(std::make_pair((*itr).first, histogram.back().second))
86   Если ((*itr).second < 0)
87     Обновляет histogram.back().second.second операцией -= с (*itr).second
88   Обновляет histogram.back().second.first операцией += с (*itr).second
```

<a id="sym-1727538"></a>

## boost::polygon::line_intersection::compute_y_cuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 93 · function

```
void boost::polygon::line_intersection::compute_y_cuts(std::vector<Unit> & y_cuts,iT begin,iT end,std::size_t size)
```

AST · строки 93–116

```
94 Если (begin == end)
94   Завершает вызов без значения
95 Если (size < 30)
95   Завершает вызов без значения
96 Объявляет — std::size_t min_cut = size;
97 Объявляет — iT cut = begin;
98 Объявляет — std::size_t position = 0;
99 Объявляет — std::size_t cut_size = 0;
100 Объявляет — std::size_t histogram_size = std::distance(begin, end);
101 Цикл — for(iT itr = begin; itr != end; ++itr, ++position)
102   Если (position < histogram_size / 3)
103     Переходит к следующей итерации — continue;
104   Если (histogram_size - position < histogram_size / 3)
104     Выходит из ближайшего цикла или switch — break;
105   Если ((*itr).second.first < min_cut)
106     Записывает в cut значение itr
107     Записывает в min_cut значение (*cut).second.first
108     Записывает в cut_size значение position
111 Если (cut_size == 0 || (*cut).second.first > size / 9)
112   Завершает вызов без значения
113 Вызывает compute_y_cuts(y_cuts, begin, cut, (*cut).second.first + (*cut).second.second)
114 Вызывает y_cuts.push_back((*cut).first)
115 Вызывает compute_y_cuts(y_cuts, cut, end, size - (*cut).second.second)
```

<a id="sym-1727539"></a>

## boost::polygon::line_intersection::validate_scan_divide_and_conquer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 119 · function

```
void boost::polygon::line_intersection::validate_scan_divide_and_conquer(std::vector<std::set<Point>> & intersection_points,iT begin,iT end)
```

AST · строки 119–145

```
121 Объявляет — std::vector<std::pair<Unit, std::pair<std::size_t, std::size_t> > > histogram;
122 Вызывает compute_histogram_in_y(begin, end, std::distance(begin, end), histogram)
123 Объявляет — std::vector<Unit> y_cuts;
124 Вызывает compute_y_cuts(y_cuts, histogram.begin(), histogram.end(), std::distance(begin, end))
125 Объявляет — std::map<Unit, std::vector<std::pair<half_edge, segment_id> > > bins;
126 Записывает в bins[histogram.front().first] значение std::vector<std::pair<half_edge, segment_id> >()
127 Цикл — for(typename std::vector<Unit>::iterator itr = y_cuts.begin(); itr != y_cuts.end(); ++itr)
128   Записывает в bins[*itr] значение std::vector<std::pair<half_edge, segment_id> >()
130 Цикл — for(iT itr = begin; itr != end; ++itr)
131   Объявляет — typename std::map<Unit, std::vector<std::pair<half_edge, segment_id> > >::iterator lb = bins.lower_bound((std::min)((*itr).first.first.y(), (*itr).first.second.y()));
133   Если (lb != bins.begin())
134     Операция — --lb
135   Объявляет — typename std::map<Unit, std::vector<std::pair<half_edge, segment_id> > >::iterator ub = bins.upper_bound((std::max)((*itr).first.first.y(), (*itr).first.second.y()));
137   Цикл — for( ; lb != ub; ++lb)
138     Вызывает (*lb).second.push_back(*itr)
141 Вызывает validate_scan(intersection_points, bins[histogram.front().first].begin(), bins[histogram.front().first].end())
142 Цикл — for(typename std::vector<Unit>::iterator itr = y_cuts.begin(); itr != y_cuts.end(); ++itr)
143   Вызывает validate_scan(intersection_points, bins[*itr].begin(), bins[*itr].end(), *itr)
```

<a id="sym-1727540"></a>

## boost::polygon::line_intersection::validate_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 148 · function

```
void boost::polygon::line_intersection::validate_scan(std::vector<std::set<Point>> & intersection_points,iT begin,iT end)
```

AST · строки 148–151

```
150 Вызывает validate_scan(intersection_points, begin, end, (std::numeric_limits<Unit>::min)())
```

<a id="sym-1727541"></a>

## boost::polygon::line_intersection::validate_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 154 · function

```
void boost::polygon::line_intersection::validate_scan(std::vector<std::set<Point>> & intersection_points,iT begin,iT end,Unit min_y)
```

AST · строки 154–227

```
156 Объявляет — std::vector<Point> pts;
157 Объявляет — std::vector<std::pair<half_edge, segment_id> > data(begin, end);
158 Цикл — for(std::size_t i = 0; i < data.size(); ++i)
159   Если (data[i].first.second < data[i].first.first)
160     Вызывает std::swap(data[i].first.first, data[i].first.second)
163 Объявляет — typename scanline_base<Unit>::compute_intersection_pack pack_;
164 Вызывает polygon_sort(data.begin(), data.end())
166 Цикл — for(typename std::vector<std::pair<half_edge, segment_id> >::iterator outer = data.begin(); outer != data.end(); ++outer)
168   Объявляет — const half_edge& he1 = (*outer).first;
170   Вызывает pts.push_back(he1.first)
171   Вызывает pts.push_back(he1.second)
172   Объявляет — std::set<Point>& segmentpts = intersection_points[(*outer).second];
173   Цикл — for(typename std::set<Point>::iterator itr = segmentpts.begin(); itr != segmentpts.end(); ++itr)
174     Если ((*itr).y() >= min_y)
175       Вызывает pts.push_back(*itr)
178   Объявляет — bool have_first_y = he1.first.y() >= min_y && he1.second.y() >= min_y;
179   Цикл — for(typename std::vector<std::pair<half_edge, segment_id> >::iterator inner = outer; inner != data.end(); ++inner)
181     Объявляет — const half_edge& he2 = (*inner).first;
182     Если (have_first_y || (he2.first.y() >= min_y && he2.second.y() >= min_y))
184       Если (he1 == he2)
184         Переходит к следующей итерации — continue;
185       Если ((std::min)(he2. first.get(HORIZONTAL), he2.second.get(HORIZONTAL)) >= (std::max)(he1.second.get(HORIZONTAL), he1.first.get(HORIZONTAL)))
189         Выходит из ближайшего цикла или switch — break;
190       Если (he1.first == he2.first || he1.second == he2.second)
191         Переходит к следующей итерации — continue;
192       Объявляет — Point intersection;
193       Если (pack_.compute_intersection(intersection, he1, he2))
195         Вызывает pts.push_back(intersection)
196         Вызывает intersection_points[(*inner).second].insert(intersection)
197         Вызывает intersection_points[(*outer).second].insert(intersection)
202 Вызывает polygon_sort(pts.begin(), pts.end())
203 Объявляет — typename std::vector<Point>::iterator newend = std::unique(pts.begin(), pts.end());
204 Объявляет — typename std::vector<Point>::iterator lfinger = pts.begin();
206 Цикл — for(typename std::vector<std::pair<half_edge, segment_id> >::iterator outer = data.begin(); outer != data.end(); ++outer)
208   Объявляет — const half_edge& he1 = (*outer).first;
209   Объявляет — segment_id id1 = (*outer).second;
215   Объявляет — Point startpt = (std::min)(he1.first, he1.second);
216   Объявляет — Point stoppt = (std::max)(he1.first, he1.second);
221   Цикл с условием — while(lfinger != newend && (*lfinger).x() < startpt.x())
221     Операция — ++lfinger
222   Цикл — for(typename std::vector<Point>::iterator itr = lfinger ; itr != newend && (*itr).x() <= stoppt.x(); ++itr)
223     Если (scanline_base<Unit>::intersects_grid(*itr, he1))
224       Вызывает intersection_points[id1].insert(*itr)
```

<a id="sym-1727542"></a>

## boost::polygon::line_intersection::validate_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 230 · function

```
void boost::polygon::line_intersection::validate_scan(std::vector<std::pair<half_edge,std::pair<property_type,int>>> & output_segments,iT begin,iT end)
```

AST · строки 230–258

```
232 Объявляет — std::vector<std::pair<property_type, int> > input_properties;
233 Объявляет — std::vector<std::pair<half_edge, int> > input_segments, intermediate_segments;
234 Объявляет — int index = 0;
235 Цикл — for( ; begin != end; ++begin)
236   Вызывает input_properties.push_back((*begin).second)
237   Вызывает input_segments.push_back(std::make_pair((*begin).first, index++))
239 Вызывает validate_scan(intermediate_segments, input_segments.begin(), input_segments.end())
240 Цикл — for(std::size_t i = 0; i < intermediate_segments.size(); ++i)
241   Вызывает output_segments.push_back(std::make_pair(intermediate_segments[i].first, input_properties[intermediate_segments[i].second]))
243   Объявляет — less_point lp;
244   Если (lp(output_segments.back().first.first, output_segments.back().first.second) != lp(input_segments[intermediate_segments[i].second].first.first, input_segments[intermediate_segments[i].second].first.second))
248     Обновляет output_segments.back().second.second операцией *= с -1
250   Если (!scanline_base<Unit>::is_vertical(input_segments[intermediate_segments[i].second].first) && scanline_base<Unit>::is_vertical(output_segments.back().first))
252     Обновляет output_segments.back().second.second операцией *= с -1
254   Если (lp(output_segments.back().first.second, output_segments.back().first.first))
255     Вызывает std::swap(output_segments.back().first.first, output_segments.back().first.second)
```

<a id="sym-1727543"></a>

## boost::polygon::line_intersection::validate_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 261 · function

```
void boost::polygon::line_intersection::validate_scan(std::vector<std::pair<half_edge,int>> & output_segments,iT begin,iT end)
```

AST · строки 261–280

```
263 Объявляет — std::vector<std::set<Point> > intersection_points(std::distance(begin, end));
264 Вызывает validate_scan_divide_and_conquer(intersection_points, begin, end)
266 Вызывает segment_intersections(output_segments, intersection_points, begin, end)
```

<a id="sym-1727544"></a>

## boost::polygon::line_intersection::verify_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 284 · function

```
bool boost::polygon::line_intersection::verify_scan(std::pair<segment_id,segment_id> & offenders,iT begin,iT end)
```

AST · строки 284–317

```
287 Объявляет — std::vector<std::pair<half_edge, segment_id> > data(begin, end);
288 Цикл — for(std::size_t i = 0; i < data.size(); ++i)
289   Если (data[i].first.second < data[i].first.first)
290     Вызывает std::swap(data[i].first.first, data[i].first.second)
293 Вызывает polygon_sort(data.begin(), data.end())
294 Цикл — for(typename std::vector<std::pair<half_edge, segment_id> >::iterator outer = data.begin(); outer != data.end(); ++outer)
296   Объявляет — const half_edge& he1 = (*outer).first;
297   Объявляет — segment_id id1 = (*outer).second;
298   Цикл — for(typename std::vector<std::pair<half_edge, segment_id> >::iterator inner = outer; inner != data.end(); ++inner)
300     Объявляет — const half_edge& he2 = (*inner).first;
301     Если (he1 == he2)
301       Переходит к следующей итерации — continue;
302     Если ((std::min)(he2. first.get(HORIZONTAL), he2.second.get(HORIZONTAL)) > (std::max)(he1.second.get(HORIZONTAL), he1.first.get(HORIZONTAL)))
306       Выходит из ближайшего цикла или switch — break;
307     Объявляет — segment_id id2 = (*inner).second;
308     Если (scanline_base<Unit>::intersects(he1, he2))
309       Записывает в offenders.first значение id1
310       Записывает в offenders.second значение id2
312       Возвращает false
316 Возвращает true
```

<a id="sym-1727545"></a>

## boost::polygon::line_intersection::less_point_down_slope::less_point_down_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 324 · function

```
boost::polygon::line_intersection::less_point_down_slope::less_point_down_slope()
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-1727546"></a>

## boost::polygon::line_intersection::less_point_down_slope::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 325 · function

```
bool boost::polygon::line_intersection::less_point_down_slope::operator () (const Point & pt1,const Point & pt2) const
```

AST · строки 325–331

```
326 Если (pt1.get(HORIZONTAL) < pt2.get(HORIZONTAL))
326   Возвращает true
327 Если (pt1.get(HORIZONTAL) == pt2.get(HORIZONTAL))
328   Если (pt1.get(VERTICAL) > pt2.get(VERTICAL))
328     Возвращает true
330 Возвращает false
```

<a id="sym-1727547"></a>

## boost::polygon::line_intersection::segment_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 335 · function

```
void boost::polygon::line_intersection::segment_edge(std::vector<std::pair<half_edge,int>> & output_segments,const half_edge &,segment_id id,iT begin,iT end)
```

AST · строки 335–345

```
337 Объявляет — iT current = begin;
338 Объявляет — iT next = begin;
339 Операция — ++next
340 Цикл с условием — while(next != end)
341   Вызывает output_segments.push_back(std::make_pair(half_edge(*current, *next), id))
342   Записывает в current значение next
343   Операция — ++next
```

<a id="sym-1727548"></a>

## boost::polygon::line_intersection::segment_intersections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 348 · function

```
void boost::polygon::line_intersection::segment_intersections(std::vector<std::pair<half_edge,int>> & output_segments,std::vector<std::set<Point>> & intersection_points,iT begin,iT end)
```

AST · строки 348–373

```
351 Цикл — for(iT iter = begin; iter != end; ++iter)
353   Объявляет — const half_edge& he = (*iter).first;
356   Объявляет — segment_id id = (*iter).second;
357   Объявляет — const std::set<Point>& pts = intersection_points[id];
358   Объявляет — Point hpt(he.first.get(HORIZONTAL)+1, he.first.get(VERTICAL));
359   Если (!scanline_base<Unit>::is_vertical(he) && scanline_base<Unit>::less_slope(he.first.get(HORIZONTAL), he.first.get(VERTICAL), he.second, hpt))
362     Объявляет — std::vector<Point> tmpPts;
363     Вызывает tmpPts.reserve(pts.size())
364     Вызывает tmpPts.insert(tmpPts.end(), pts.begin(), pts.end())
365     Объявляет — less_point_down_slope lpds;
366     Вызывает polygon_sort(tmpPts.begin(), tmpPts.end(), lpds)
367     Вызывает segment_edge(output_segments, he, id, tmpPts.begin(), tmpPts.end())
368   Иначе
369     Вызывает segment_edge(output_segments, he, id, pts.begin(), pts.end())
```

<a id="sym-1727549"></a>

## boost::polygon::line_intersection::test_validate_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 635 · function

```
bool boost::polygon::line_intersection::test_validate_scan(stream_type & stdcout)
```

AST · строки 635–874

```
636 Объявляет — std::vector<std::pair<half_edge, segment_id> > input, edges;
637 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), 0))
638 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 10)), 1))
639 Объявляет — std::pair<segment_id, segment_id> result;
640 Вызывает validate_scan(edges, input.begin(), input.end())
641 Если (!verify_scan(result, edges.begin(), edges.end()))
642   Операция — stdcout << "s fail1 " << result.first << " " << result.second << "\n"
643   Возвращает false
645 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 5), Point(5, 5)), 2))
646 Вызывает edges.clear()
647 Вызывает validate_scan(edges, input.begin(), input.end())
648 Если (!verify_scan(result, edges.begin(), edges.end()))
649   Операция — stdcout << "s fail2 " << result.first << " " << result.second << "\n"
650   Возвращает false
652 Вызывает input.pop_back()
653 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 0), Point(11, 11)), input.size()))
654 Вызывает edges.clear()
655 Вызывает validate_scan(edges, input.begin(), input.end())
656 Если (!verify_scan(result, edges.begin(), edges.end()))
657   Операция — stdcout << "s fail3 " << result.first << " " << result.second << "\n"
658   Возвращает false
660 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 0), Point(10, 11)), input.size()))
661 Вызывает edges.clear()
662 Вызывает validate_scan(edges, input.begin(), input.end())
663 Если (!verify_scan(result, edges.begin(), edges.end()))
664   Операция — stdcout << "s fail4 " << result.first << " " << result.second << "\n"
665   Возвращает false
667 Вызывает input.pop_back()
668 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 2), Point(11, 11)), input.size()))
669 Вызывает edges.clear()
670 Вызывает validate_scan(edges, input.begin(), input.end())
671 Если (!verify_scan(result, edges.begin(), edges.end()))
672   Операция — stdcout << "s fail5 " << result.first << " " << result.second << "\n"
673   Возвращает false
675 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 5), Point(0, 11)), input.size()))
676 Вызывает edges.clear()
677 Вызывает validate_scan(edges, input.begin(), input.end())
678 Если (!verify_scan(result, edges.begin(), edges.end()))
679   Операция — stdcout << "s fail6 " << result.first << " " << result.second << "\n"
680   Возвращает false
682 Вызывает input.pop_back()
683 Цикл — for(std::size_t i = 0; i < input.size(); ++i)
684   Вызывает std::swap(input[i].first.first, input[i].first.second)
686 Вызывает edges.clear()
687 Вызывает validate_scan(edges, input.begin(), input.end())
688 Если (!verify_scan(result, edges.begin(), edges.end()))
689   Операция — stdcout << "s fail5 2 " << result.first << " " << result.second << "\n"
690   Возвращает false
692 Цикл — for(std::size_t i = 0; i < input.size(); ++i)
693   Записывает в input[i].first.first значение Point(input[i].first.first.get(HORIZONTAL) * -1, input[i].first.first.get(VERTICAL) * -1)
695   Записывает в input[i].first.second значение Point(input[i].first.second.get(HORIZONTAL) * -1, input[i].first.second.get(VERTICAL) * -1)
698 Вызывает edges.clear()
699 Вызывает validate_scan(edges, input.begin(), input.end())
700 Операция — stdcout << edges.size() << "\n"
701 Если (!verify_scan(result, edges.begin(), edges.end()))
702   Операция — stdcout << "s fail5 3 " << result.first << " " << result.second << "\n"
703   Возвращает false
705 Вызывает input.clear()
706 Вызывает edges.clear()
707 Вызывает input.push_back(std::make_pair(half_edge(Point(5, 7), Point(7, 6)), 0))
708 Вызывает input.push_back(std::make_pair(half_edge(Point(2, 4), Point(6, 7)), 1))
709 Вызывает validate_scan(edges, input.begin(), input.end())
710 Если (!verify_scan(result, edges.begin(), edges.end()))
711   Операция — stdcout << "s fail2 1 " << result.first << " " << result.second << "\n"
712   Вызывает print(input)
713   Вызывает print(edges)
714   Возвращает false
716 Вызывает input.clear()
717 Вызывает edges.clear()
718 Вызывает input.push_back(std::make_pair(half_edge(Point(3, 2), Point(1, 7)), 0))
719 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 6), Point(7, 4)), 1))
720 Вызывает validate_scan(edges, input.begin(), input.end())
721 Если (!verify_scan(result, edges.begin(), edges.end()))
722   Операция — stdcout << "s fail2 2 " << result.first << " " << result.second << "\n"
723   Вызывает print(input)
724   Вызывает print(edges)
725   Возвращает false
727 Вызывает input.clear()
728 Вызывает edges.clear()
729 Вызывает input.push_back(std::make_pair(half_edge(Point(6, 6), Point(1, 0)), 0))
730 Вызывает input.push_back(std::make_pair(half_edge(Point(3, 6), Point(2, 3)), 1))
731 Вызывает validate_scan(edges, input.begin(), input.end())
732 Если (!verify_scan(result, edges.begin(), edges.end()))
733   Операция — stdcout << "s fail2 3 " << result.first << " " << result.second << "\n"
734   Вызывает print(input)
735   Вызывает print(edges)
736   Возвращает false
738 Вызывает input.clear()
739 Вызывает edges.clear()
740 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(7, 0)), 0))
741 Вызывает input.push_back(std::make_pair(half_edge(Point(6, 0), Point(2, 0)), 1))
742 Вызывает validate_scan(edges, input.begin(), input.end())
743 Если (!verify_scan(result, edges.begin(), edges.end()))
744   Операция — stdcout << "s fail2 4 " << result.first << " " << result.second << "\n"
745   Вызывает print(input)
746   Вызывает print(edges)
747   Возвращает false
749 Вызывает input.clear()
750 Вызывает edges.clear()
751 Вызывает input.push_back(std::make_pair(half_edge(Point(-17333131 - -17208131, -10316869 - -10191869), Point(0, 0)), 0))
752 Вызывает input.push_back(std::make_pair(half_edge(Point(-17291260 - -17208131, -10200000 - -10191869), Point(-17075000 - -17208131, -10200000 - -10191869)), 1))
753 Вызывает validate_scan(edges, input.begin(), input.end())
754 Если (!verify_scan(result, edges.begin(), edges.end()))
755   Операция — stdcout << "s fail2 5 " << result.first << " " << result.second << "\n"
756   Вызывает print(input)
757   Вызывает print(edges)
758   Возвращает false
760 Вызывает input.clear()
761 Вызывает edges.clear()
762 Вызывает input.push_back(std::make_pair(half_edge(Point(-17333131, -10316869), Point(-17208131, -10191869)), 0))
763 Вызывает input.push_back(std::make_pair(half_edge(Point(-17291260, -10200000), Point(-17075000, -10200000)), 1))
764 Вызывает validate_scan(edges, input.begin(), input.end())
765 Если (!verify_scan(result, edges.begin(), edges.end()))
766   Операция — stdcout << "s fail2 6 " << result.first << " " << result.second << "\n"
767   Вызывает print(input)
768   Вызывает print(edges)
769   Возвращает false
771 Вызывает input.clear()
772 Вызывает edges.clear()
773 Вызывает input.push_back(std::make_pair(half_edge(Point(-9850009+9853379, -286971+290340), Point(-12777869+9853379, -3214831+290340)), 0))
774 Вызывает input.push_back(std::make_pair(half_edge(Point(-5223510+9853379, -290340+290340), Point(-9858140+9853379, -290340+290340)), 1))
775 Вызывает validate_scan(edges, input.begin(), input.end())
776 Вызывает print(edges)
777 Если (!verify_scan(result, edges.begin(), edges.end()))
778   Операция — stdcout << "s fail2 7 " << result.first << " " << result.second << "\n"
779   Вызывает print(input)
780   Вызывает print(edges)
781   Возвращает false
783 Вызывает input.clear()
784 Вызывает edges.clear()
785 Вызывает input.push_back(std::make_pair(half_edge(Point(-9850009, -286971), Point(-12777869, -3214831)), 0))
786 Вызывает input.push_back(std::make_pair(half_edge(Point(-5223510, -290340), Point(-9858140, -290340)), 1))
787 Вызывает validate_scan(edges, input.begin(), input.end())
788 Если (!verify_scan(result, edges.begin(), edges.end()))
789   Операция — stdcout << "s fail2 8 " << result.first << " " << result.second << "\n"
790   Вызывает print(input)
791   Вызывает print(edges)
792   Возвращает false
795 Вызывает input.clear()
796 Вызывает edges.clear()
797 Вызывает input.push_back(std::make_pair(half_edge(Point(3, 3), Point(2, 2)), 0))
798 Вызывает input.push_back(std::make_pair(half_edge(Point(4, 2), Point(0, 6)), 1))
799 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 3), Point(6, 3)), 2))
800 Вызывает input.push_back(std::make_pair(half_edge(Point(4, 1), Point(5, 5)), 3))
801 Вызывает validate_scan(edges, input.begin(), input.end())
802 Если (!verify_scan(result, edges.begin(), edges.end()))
803   Операция — stdcout << "s fail4 1 " << result.first << " " << result.second << "\n"
804   Вызывает print(input)
805   Вызывает print(edges)
806   Возвращает false
809 Вызывает input.clear()
810 Вызывает edges.clear()
811 Вызывает input.push_back(std::make_pair(half_edge(Point(5, 7), Point(1, 3)), 0))
812 Вызывает input.push_back(std::make_pair(half_edge(Point(4, 5), Point(2, 1)), 1))
813 Вызывает input.push_back(std::make_pair(half_edge(Point(2, 5), Point(2, 1)), 2))
814 Вызывает input.push_back(std::make_pair(half_edge(Point(4, 1), Point(5, 3)), 3))
815 Вызывает validate_scan(edges, input.begin(), input.end())
816 Если (!verify_scan(result, edges.begin(), edges.end()))
817   Операция — stdcout << "s fail4 2 " << result.first << " " << result.second << "\n"
818   Вызывает print(input)
819   Вызывает print(edges)
820   Возвращает false
823 Вызывает input.clear()
824 Вызывает edges.clear()
825 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 0), Point(-4, -1)), 0))
826 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(2, -1)), 1))
827 Вызывает validate_scan(edges, input.begin(), input.end())
828 Если (!verify_scan(result, edges.begin(), edges.end()))
829   Операция — stdcout << "s fail2 5 " << result.first << " " << result.second << "\n"
830   Вызывает print(input)
831   Вызывает print(edges)
832   Возвращает false
834 Объявляет — Unit min_c =0;
835 Объявляет — Unit max_c =0;
836 Цикл — for(unsigned int outer = 0; outer < 1000; ++outer)
837   Вызывает input.clear()
838   Цикл — for(unsigned int i = 0; i < 4; ++i)
839     Объявляет — Unit x1 = rand();
840     Объявляет — Unit x2 = rand();
841     Объявляет — Unit y1 = rand();
842     Объявляет — Unit y2 = rand();
843     Объявляет — int neg1 = rand() % 2;
844     Если (neg1)
844       Обновляет x1 операцией *= с -1
845     Объявляет — int neg2 = rand() % 2;
846     Если (neg2)
846       Обновляет x2 операцией *= с -1
847     Объявляет — int neg3 = rand() % 2;
848     Если (neg3)
848       Обновляет y1 операцией *= с -1
849     Объявляет — int neg4 = rand() % 2;
850     Если (neg4)
850       Обновляет y2 операцией *= с -1
851     Если (x1 < min_c)
851       Записывает в min_c значение x1
852     Если (x2 < min_c)
852       Записывает в min_c значение x2
853     Если (y1 < min_c)
853       Записывает в min_c значение y1
854     Если (y2 < min_c)
854       Записывает в min_c значение y2
855     Если (x1 > max_c)
855       Записывает в max_c значение x1
856     Если (x2 > max_c)
856       Записывает в max_c значение x2
857     Если (y1 > max_c)
857       Записывает в max_c значение y1
858     Если (y2 > max_c)
858       Записывает в max_c значение y2
859     Объявляет — Point pt1(x1, y1);
860     Объявляет — Point pt2(x2, y2);
861     Если (pt1 != pt2)
862       Вызывает input.push_back(std::make_pair(half_edge(pt1, pt2), i))
864   Вызывает edges.clear()
865   Вызывает validate_scan(edges, input.begin(), input.end())
866   Если (!verify_scan(result, edges.begin(), edges.end()))
867     Операция — stdcout << "s fail9 " << outer << ": " << result.first << " " << result.second << "\n"
868     Вызывает print(input)
869     Вызывает print(edges)
870     Возвращает false
873 Возвращает true
```

<a id="sym-1727550"></a>

## boost::polygon::line_intersection::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 879 · function

```
void boost::polygon::line_intersection::print(const std::vector<std::pair<half_edge,segment_id>> & vec)
```

AST · строки 879–884

```
880 Цикл — for(std::size_t i = 0; i < vec.size(); ++ i)
```

<a id="sym-1727551"></a>

## boost::polygon::line_intersection::test_verify_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 887 · function

```
bool boost::polygon::line_intersection::test_verify_scan(stream_type & stdcout)
```

AST · строки 887–942

```
888 Объявляет — std::vector<std::pair<half_edge, segment_id> > edges;
889 Вызывает edges.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), 0))
890 Вызывает edges.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 10)), 1))
891 Объявляет — std::pair<segment_id, segment_id> result;
892 Если (!verify_scan(result, edges.begin(), edges.end()))
893   Операция — stdcout << "fail1\n"
894   Возвращает false
896 Вызывает edges.push_back(std::make_pair(half_edge(Point(0, 5), Point(5, 5)), 2))
897 Если (verify_scan(result, edges.begin(), edges.end()))
898   Операция — stdcout << "fail2\n"
899   Возвращает false
901 Вызывает edges.pop_back()
902 Вызывает edges.push_back(std::make_pair(half_edge(Point(1, 0), Point(11, 11)), (segment_id)edges.size()))
903 Если (!verify_scan(result, edges.begin(), edges.end()))
904   Операция — stdcout << "fail3\n"
905   Возвращает false
907 Вызывает edges.push_back(std::make_pair(half_edge(Point(1, 0), Point(10, 11)), (segment_id)edges.size()))
908 Если (verify_scan(result, edges.begin(), edges.end()))
909   Операция — stdcout << "fail4\n"
910   Возвращает false
912 Вызывает edges.pop_back()
913 Вызывает edges.push_back(std::make_pair(half_edge(Point(1, 2), Point(11, 11)), (segment_id)edges.size()))
914 Если (!verify_scan(result, edges.begin(), edges.end()))
915   Операция — stdcout << "fail5 " << result.first << " " << result.second << "\n"
916   Возвращает false
918 Вызывает edges.push_back(std::make_pair(half_edge(Point(0, 5), Point(0, 11)), (segment_id)edges.size()))
919 Если (verify_scan(result, edges.begin(), edges.end()))
920   Операция — stdcout << "fail6 " << result.first << " " << result.second << "\n"
921   Возвращает false
923 Вызывает edges.pop_back()
924 Цикл — for(std::size_t i = 0; i < edges.size(); ++i)
925   Вызывает std::swap(edges[i].first.first, edges[i].first.second)
927 Если (!verify_scan(result, edges.begin(), edges.end()))
928   Операция — stdcout << "fail5 2 " << result.first << " " << result.second << "\n"
929   Возвращает false
931 Цикл — for(std::size_t i = 0; i < edges.size(); ++i)
932   Записывает в edges[i].first.first значение Point(edges[i].first.first.get(HORIZONTAL) * -1, edges[i].first.first.get(VERTICAL) * -1)
934   Записывает в edges[i].first.second значение Point(edges[i].first.second.get(HORIZONTAL) * -1, edges[i].first.second.get(VERTICAL) * -1)
937 Если (!verify_scan(result, edges.begin(), edges.end()))
938   Операция — stdcout << "fail5 3 " << result.first << " " << result.second << "\n"
939   Возвращает false
941 Возвращает true
```

<a id="sym-1727552"></a>

## boost::polygon::scanline::scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 994 · function

```
boost::polygon::scanline::scanline()
```

AST · строки 994–998

```
994 Инициализирует — : scan_data_(), removal_set_(), insertion_set_(), end_point_queue_(), x_((std::numeric_limits<Unit>::max)()), y_((std::numeric_limits<Unit>::max)()), just_before_(false), evalAtXforYPack_()
996 Объявляет — less_half_edge lessElm(&x_, &just_before_, &evalAtXforYPack_);
997 Записывает в scan_data_ значение scanline_type(lessElm)
```

<a id="sym-1727553"></a>

## boost::polygon::scanline::scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 999 · function

```
boost::polygon::scanline::scanline(const scanline & that)
```

AST · строки 999–1001

```
999 Инициализирует — : scan_data_(), removal_set_(), insertion_set_(), end_point_queue_(), x_((std::numeric_limits<Unit>::max)()), y_((std::numeric_limits<Unit>::max)()), just_before_(false), evalAtXforYPack_()
1001 Записывает в (*this) значение that
```

<a id="sym-1727554"></a>

## boost::polygon::scanline::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1002 · function

```
scanline & boost::polygon::scanline::operator =(const scanline & that)
```

Границы Ctags · строки 1002–1013

```
1003 Записывает в x_ значение that.x_
1004 Записывает в y_ значение that.y_
1005 Записывает в just_before_ значение that.just_before_
1006 Записывает в end_point_queue_ значение that.end_point_queue_
1008 Объявляет — less_half_edge lessElm(&x_, &just_before_);
1009 Записывает в scan_data_ значение scanline_type(lessElm)
1011 Вызывает scan_data_.insert(that.scan_data_.begin(), that.scan_data_.end())
1012 Возвращает *this
```

<a id="sym-1727555"></a>

## boost::polygon::scanline::write_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1016 · function

```
void boost::polygon::scanline::write_out(result_type & result,result_functor rf,const half_edge & he,const property_map & pm_left,const property_map & pm_right)
```

AST · строки 1016–1027

```
1020 Объявляет — property_set ps_left, ps_right;
1021 Вызывает set_unique_property(ps_left, pm_left)
1022 Вызывает set_unique_property(ps_right, pm_right)
1023 Если (ps_left != ps_right)
1025   Вызывает rf(result, he, ps_left, ps_right)
```

<a id="sym-1727556"></a>

## boost::polygon::scanline::handle_input_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1030 · function

```
iT boost::polygon::scanline::handle_input_events(result_type & result,result_functor rf,iT begin,iT end)
```

AST · строки 1030–1157

```
1033 Объявляет — property_map vertical_properties_above;
1034 Объявляет — property_map vertical_properties_below;
1035 Объявляет — half_edge vertical_edge_above;
1036 Объявляет — half_edge vertical_edge_below;
1037 Объявляет — std::vector<scanline_element> insertion_elements;
1039 Объявляет — iterator current_iter = scan_data_.begin();
1040 Записывает в just_before_ значение true
1041 Объявляет — Unit y = (std::numeric_limits<Unit>::min)();
1042 Объявляет — bool first_iteration = true;
1044 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
1045   Операция — #pragma warning (push)
1046   Операция — #pragma warning (disable: 4127)
1048 Цикл с условием — while(true)
1049   Если (begin == end || (!first_iteration && ((*begin).first.first.get(VERTICAL) != y || (*begin).first.first.get(HORIZONTAL) != x_)))
1053     Объявляет — Point pt(x_, y);
1055     Объявляет — property_map properties_below;
1056     Если (current_iter != scan_data_.end())
1059       Если (scanline_base<Unit>::on_above_or_below(Point(x_, y), (*current_iter).first) != 0)
1060         Объявляет — Point e2(pt);
1061         Если (e2.get(VERTICAL) != (std::numeric_limits<Unit>::max)())
1062           Вызывает e2.set(VERTICAL, e2.get(VERTICAL) + 1)
1063         Иначе
1064           Вызывает e2.set(VERTICAL, e2.get(VERTICAL) - 1)
1065         Объявляет — half_edge vhe(pt, e2);
1066         Записывает в current_iter значение scan_data_.lower_bound(vhe)
1068       Если (current_iter != scan_data_.end())
1071         Цикл с условием — while(scanline_base<Unit>::on_above_or_below(Point(x_, y), (*current_iter).first) != 1 && current_iter != scan_data_.begin())
1073           Операция — --current_iter
1076         Если (scanline_base<Unit>::on_above_or_below(Point(x_, y), (*current_iter).first) != 1)
1077           Вызывает properties_below.clear()
1078         Иначе
1079           Записывает в properties_below значение (*current_iter).second
1081           Операция — ++current_iter
1085     Объявляет — std::vector<iterator> edges_from_left;
1086     Цикл с условием — while(current_iter != scan_data_.end() && //can only be true if y is integer //evalAtXforY(x_, (*current_iter).first.first, (*current_iter).first.second) == y) { scanline_base<Unit>::on_above_or_below(Point(x_, y), (*current_iter).first) == 0)
1091       Операция — ++current_iter
1094     Если (!vertical_properties_below.empty())
1095       Вызывает merge_property_maps(vertical_properties_below, properties_below)
1097       Вызывает write_out(result, rf, vertical_edge_below, properties_below, vertical_properties_below)
1098     Иначе
1099       Вызывает merge_property_maps(vertical_properties_below, properties_below)
1103     Цикл — for(std::size_t i = 0; i < insertion_elements.size(); ++i)
1104       Если (i == 0)
1105         Вызывает merge_property_maps(insertion_elements[i].second, vertical_properties_below)
1106         Вызывает write_out(result, rf, insertion_elements[i].first, insertion_elements[i].second, vertical_properties_below)
1107       Иначе
1108         Вызывает merge_property_maps(insertion_elements[i].second, insertion_elements[i-1].second)
1109         Вызывает write_out(result, rf, insertion_elements[i].first, insertion_elements[i].second, insertion_elements[i-1].second)
1111       Вызывает insertion_set_.push_back(insertion_elements[i])
1113     Если ((begin == end || (*begin).first.first.get(HORIZONTAL) != x_))
1114       Если (vertical_properties_above.empty())
1115         Возвращает begin
1116       Иначе
1117         Записывает в y значение vertical_edge_above.second.get(VERTICAL)
1118         Вызывает vertical_properties_below.clear()
1119         Вызывает vertical_properties_above.swap(vertical_properties_below)
1120         Записывает в vertical_edge_below значение vertical_edge_above
1121         Вызывает insertion_elements.clear()
1122         Переходит к следующей итерации — continue;
1125     Вызывает vertical_properties_below.clear()
1126     Вызывает vertical_properties_above.swap(vertical_properties_below)
1127     Записывает в vertical_edge_below значение vertical_edge_above
1128     Вызывает insertion_elements.clear()
1130   Если (begin != end)
1131     Объявляет — const vertex_property& vp = *begin;
1132     Объявляет — const half_edge& he = vp.first;
1133     Записывает в y значение he.first.get(VERTICAL)
1134     Записывает в first_iteration значение false
1135     Если (! vertical_properties_below.empty() && vertical_edge_below.second.get(VERTICAL) < y)
1137       Записывает в y значение vertical_edge_below.second.get(VERTICAL)
1138       Переходит к следующей итерации — continue;
1140     Если (scanline_base<Unit>::is_vertical(he))
1141       Вызывает update_property_map(vertical_properties_above, vp.second)
1142       Записывает в vertical_edge_above значение he
1143     Иначе
1144       Если (insertion_elements.empty() || insertion_elements.back().first != he)
1146         Вызывает insertion_elements.push_back(scanline_element(he, property_map()))
1148       Вызывает update_property_map(insertion_elements.back().second, vp.second)
1150     Операция — ++begin
1153 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
1154   Операция — #pragma warning (pop)
```

<a id="sym-1727557"></a>

## boost::polygon::scanline::erase_end_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1159 · function

```
void boost::polygon::scanline::erase_end_events(typename end_point_queue::iterator epqi)
```

AST · строки 1159–1166

```
1160 Вызывает end_point_queue_.erase(end_point_queue_.begin(), epqi)
1161 Цикл — for(typename std::vector<iterator>::iterator retire_itr = removal_set_.begin(); retire_itr != removal_set_.end(); ++retire_itr)
1163   Вызывает scan_data_.erase(*retire_itr)
1165 Вызывает removal_set_.clear()
```

<a id="sym-1727558"></a>

## boost::polygon::scanline::remove_retired_edges_from_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1169 · function

```
void boost::polygon::scanline::remove_retired_edges_from_scanline()
```

AST · строки 1169–1196

```
1170 Записывает в just_before_ значение true
1171 Объявляет — typename end_point_queue::iterator epqi = end_point_queue_.begin();
1172 Объявляет — Unit current_x = x_;
1173 Объявляет — Unit previous_x = x_;
1174 Цикл с условием — while(epqi != end_point_queue_.end() && (*epqi).get(HORIZONTAL) <= current_x)
1176   Записывает в x_ значение (*epqi).get(HORIZONTAL)
1177   Если (x_ != previous_x)
1177     Вызывает erase_end_events(epqi)
1178   Записывает в previous_x значение x_
1180   Объявляет — Point e2(*epqi);
1181   Если (e2.get(VERTICAL) != (std::numeric_limits<Unit>::max)())
1182     Вызывает e2.set(VERTICAL, e2.get(VERTICAL) + 1)
1183   Иначе
1184     Вызывает e2.set(VERTICAL, e2.get(VERTICAL) - 1)
1185   Объявляет — half_edge vhe_e(*epqi, e2);
1186   Объявляет — iterator current_iter = scan_data_.lower_bound(vhe_e);
1187   Цикл с условием — while(current_iter != scan_data_.end() && (*current_iter).first.second == (*epqi))
1189     Вызывает removal_set_.push_back(current_iter)
1190     Операция — ++current_iter
1192   Операция — ++epqi
1194 Записывает в x_ значение current_x
1195 Вызывает erase_end_events(epqi)
```

<a id="sym-1727559"></a>

## boost::polygon::scanline::insert_new_edges_into_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1198 · function

```
void boost::polygon::scanline::insert_new_edges_into_scanline()
```

AST · строки 1198–1206

```
1199 Записывает в just_before_ значение false
1200 Цикл — for(typename std::vector<scanline_element>::iterator insert_itr = insertion_set_.begin(); insert_itr != insertion_set_.end(); ++insert_itr)
1202   Вызывает scan_data_.insert(*insert_itr)
1203   Вызывает end_point_queue_.insert((*insert_itr).first.second)
1205 Вызывает insertion_set_.clear()
```

<a id="sym-1727560"></a>

## boost::polygon::scanline::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1211 · function

```
void boost::polygon::scanline::scan(result_type & result,result_functor rf,iT begin,iT end)
```

AST · строки 1211–1226

```
1212 Цикл с условием — while(begin != end)
1213   Записывает в x_ значение (*begin).first.first.get(HORIZONTAL)
1215   Операция — --x_
1216   Вызывает remove_retired_edges_from_scanline()
1217   Операция — ++x_
1218   Записывает в begin значение handle_input_events(result, rf, begin, end)
1219   Вызывает remove_retired_edges_from_scanline()
1221   Вызывает insert_new_edges_into_scanline()
1224 Записывает в x_ значение (std::numeric_limits<Unit>::max)()
1225 Вызывает remove_retired_edges_from_scanline()
```

<a id="sym-1727561"></a>

## boost::polygon::scanline::merge_property_maps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1241 · function

```
void boost::polygon::scanline::merge_property_maps(property_map & mp,const property_map & mp2)
```

AST · строки 1241–1273

```
1242 Объявляет — property_map newmp;
1243 Вызывает newmp.reserve(mp.size() + mp2.size())
1244 Объявляет — unsigned int i = 0;
1245 Объявляет — unsigned int j = 0;
1246 Цикл с условием — while(i != mp.size() && j != mp2.size())
1247   Если (mp[i].first < mp2[j].first)
1248     Вызывает newmp.push_back(mp[i])
1249     Операция — ++i
1250   Иначе
1250     Если (mp[i].first > mp2[j].first)
1251       Вызывает newmp.push_back(mp2[j])
1252       Операция — ++j
1253     Иначе
1254       Объявляет — int count = mp[i].second;
1255       Обновляет count операцией += с mp2[j].second
1256       Если (count)
1257         Вызывает newmp.push_back(mp[i])
1258         Записывает в newmp.back().second значение count
1260       Операция — ++i
1261       Операция — ++j
1264 Цикл с условием — while(i != mp.size())
1265   Вызывает newmp.push_back(mp[i])
1266   Операция — ++i
1268 Цикл с условием — while(j != mp2.size())
1269   Вызывает newmp.push_back(mp2[j])
1270   Операция — ++j
1272 Вызывает mp.swap(newmp)
```

<a id="sym-1727562"></a>

## boost::polygon::scanline::update_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1275 · function

```
void boost::polygon::scanline::update_property_map(property_map & mp,const std::pair<property_type,int> & prop_data)
```

AST · строки 1275–1295

```
1276 Объявляет — property_map newmp;
1277 Вызывает newmp.reserve(mp.size() +1)
1278 Объявляет — bool consumed = false;
1279 Цикл — for(std::size_t i = 0; i < mp.size(); ++i)
1280   Если (!consumed && prop_data.first == mp[i].first)
1281     Записывает в consumed значение true
1282     Объявляет — int count = prop_data.second + mp[i].second;
1283     Если (count)
1284       Вызывает newmp.push_back(std::make_pair(prop_data.first, count))
1285   Иначе
1285     Если (!consumed && prop_data.first < mp[i].first)
1286       Записывает в consumed значение true
1287       Вызывает newmp.push_back(prop_data)
1288       Вызывает newmp.push_back(mp[i])
1289     Иначе
1290       Вызывает newmp.push_back(mp[i])
1293 Если (!consumed)
1293   Вызывает newmp.push_back(prop_data)
1294 Вызывает mp.swap(newmp)
```

<a id="sym-1727563"></a>

## boost::polygon::scanline::set_unique_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1297 · function

```
void boost::polygon::scanline::set_unique_property(property_set & unqiue_property,const property_map & property)
```

AST · строки 1297–1303

```
1298 Вызывает unqiue_property.clear()
1299 Цикл — for(typename property_map::const_iterator itr = property.begin(); itr != property.end(); ++itr)
1300   Если ((*itr).second > 0)
1301     Вызывает unqiue_property.insert(unqiue_property.end(), (*itr).first)
```

<a id="sym-1727564"></a>

## boost::polygon::scanline::common_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1305 · function

```
bool boost::polygon::scanline::common_vertex(const half_edge & he1,const half_edge & he2)
```

AST · строки 1305–1310

```
1306 Возвращает he1.first == he2.first || he1.first == he2.second || he1.second == he2.first || he1.second == he2.second
```

<a id="sym-1727565"></a>

## boost::polygon::scanline::convert_segments_to_vertex_half_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1314 · function

```
void boost::polygon::scanline::convert_segments_to_vertex_half_edges(std::vector<vertex_half_edge> & output,iT begin,iT end)
```

AST · строки 1314–1322

```
1315 Цикл — for( ; begin != end; ++begin)
1316   Объявляет — const half_edge& he = (*begin).first;
1317   Объявляет — int count = (*begin).second;
1318   Вызывает output.push_back(vertex_half_edge(he.first, he.second, count))
1319   Вызывает output.push_back(vertex_half_edge(he.second, he.first, -count))
1321 Вызывает polygon_sort(output.begin(), output.end())
```

<a id="sym-1727566"></a>

## boost::polygon::scanline::test_functor::test_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1326 · function

```
boost::polygon::scanline::test_functor::test_functor()
```

AST · строки 1326–1326

```
1326 Пустое тело функции.
```

<a id="sym-1727567"></a>

## boost::polygon::scanline::test_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1327 · function

```
void boost::polygon::scanline::test_functor::operator ()(std::vector<std::pair<half_edge,std::pair<property_set,property_set>>> & result,const half_edge & he,const property_set & ps_left,const property_set & ps_right)
```

AST · строки 1327–1330

```
1329 Вызывает result.push_back(std::make_pair(he, std::make_pair(ps_left, ps_right)))
```

<a id="sym-1727568"></a>

## boost::polygon::scanline::test_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1333 · function

```
bool boost::polygon::scanline::test_scanline(stream_type & stdcout)
```

AST · строки 1333–1468

```
1334 Объявляет — std::vector<std::pair<half_edge, std::pair<property_set, property_set> > > result;
1335 Объявляет — std::vector<std::pair<half_edge, std::pair<property_type, int> > > input;
1336 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), std::make_pair(0, 1)))
1337 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 0)), std::make_pair(0, 1)))
1338 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(10, 10)), std::make_pair(0, -1)))
1339 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(10, 10)), std::make_pair(0, -1)))
1340 Объявляет — scanline sl;
1341 Объявляет — test_functor tf;
1342 Вызывает sl.scan(result, tf, input.begin(), input.end())
1343 Операция — stdcout << "scanned\n"
1344 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1345   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1346 Операция — stdcout << "\n"
1347 Вызывает input.clear()
1348 Вызывает result.clear()
1349 Вызывает input.push_back(std::make_pair(half_edge(Point(-1, -1), Point(10, 0)), std::make_pair(0, 1)))
1350 Вызывает input.push_back(std::make_pair(half_edge(Point(-1, -1), Point(0, 10)), std::make_pair(0, -1)))
1351 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(11, 11)), std::make_pair(0, -1)))
1352 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(11, 11)), std::make_pair(0, 1)))
1353 Объявляет — scanline sl2;
1354 Вызывает sl2.scan(result, tf, input.begin(), input.end())
1355 Операция — stdcout << "scanned\n"
1356 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1357   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1358 Операция — stdcout << "\n"
1359 Вызывает input.clear()
1360 Вызывает result.clear()
1361 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), std::make_pair(0, 1)))
1362 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 0)), std::make_pair(0, 1)))
1363 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(10, 10)), std::make_pair(0, -1)))
1364 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 1), Point(8, 2)), std::make_pair(1, 1)))
1365 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 1), Point(2, 8)), std::make_pair(1, -1)))
1366 Вызывает input.push_back(std::make_pair(half_edge(Point(2, 8), Point(9, 9)), std::make_pair(1, -1)))
1367 Вызывает input.push_back(std::make_pair(half_edge(Point(8, 2), Point(9, 9)), std::make_pair(1, 1)))
1368 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(10, 10)), std::make_pair(0, -1)))
1369 Объявляет — scanline sl3;
1370 Вызывает sl3.scan(result, tf, input.begin(), input.end())
1371 Операция — stdcout << "scanned\n"
1372 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1373   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1374 Операция — stdcout << "\n"
1375 Вызывает input.clear()
1376 Вызывает result.clear()
1377 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), std::make_pair(0, 1)))
1378 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 0)), std::make_pair(0, 1)))
1379 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(10, 10)), std::make_pair(0, -1)))
1380 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 1), Point(8, 2)), std::make_pair(0, 1)))
1381 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 1), Point(2, 8)), std::make_pair(0, -1)))
1382 Вызывает input.push_back(std::make_pair(half_edge(Point(2, 8), Point(9, 9)), std::make_pair(0, -1)))
1383 Вызывает input.push_back(std::make_pair(half_edge(Point(8, 2), Point(9, 9)), std::make_pair(0, 1)))
1384 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(10, 10)), std::make_pair(0, -1)))
1385 Объявляет — scanline sl4;
1386 Вызывает sl4.scan(result, tf, input.begin(), input.end())
1387 Операция — stdcout << "scanned\n"
1388 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1389   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1390 Операция — stdcout << "\n"
1391 Вызывает input.clear()
1392 Вызывает result.clear()
1393 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 0)), std::make_pair(0, 1)))
1394 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(9, 1)), std::make_pair(0, 1)))
1395 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(1, 9)), std::make_pair(0, -1)))
1396 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), std::make_pair(0, 1)))
1397 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(10, 10)), std::make_pair(0, -1)))
1398 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 9), Point(10, 10)), std::make_pair(0, -1)))
1399 Вызывает input.push_back(std::make_pair(half_edge(Point(9, 1), Point(10, 10)), std::make_pair(0, 1)))
1400 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(10, 10)), std::make_pair(0, -1)))
1401 Объявляет — scanline sl5;
1402 Вызывает sl5.scan(result, tf, input.begin(), input.end())
1403 Операция — stdcout << "scanned\n"
1404 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1405   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1406 Операция — stdcout << "\n"
1407 Вызывает input.clear()
1408 Вызывает result.clear()
1409 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 0)), std::make_pair(0, 1)))
1410 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(9, 1)), std::make_pair(1, 1)))
1411 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(1, 9)), std::make_pair(1, -1)))
1412 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), std::make_pair(0, 1)))
1413 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(10, 10)), std::make_pair(0, -1)))
1414 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 9), Point(10, 10)), std::make_pair(1, -1)))
1415 Вызывает input.push_back(std::make_pair(half_edge(Point(9, 1), Point(10, 10)), std::make_pair(1, 1)))
1416 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(10, 10)), std::make_pair(0, -1)))
1417 Объявляет — scanline sl6;
1418 Вызывает sl6.scan(result, tf, input.begin(), input.end())
1419 Операция — stdcout << "scanned\n"
1420 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1421   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1422 Операция — stdcout << "\n"
1423 Вызывает input.clear()
1424 Вызывает result.clear()
1425 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(10, 0)), std::make_pair(0, 1)))
1426 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(9, 1)), std::make_pair(1, 1)))
1427 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(1, 9)), std::make_pair(1, -1)))
1428 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 0), Point(0, 10)), std::make_pair(0, 1)))
1429 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(10, 10)), std::make_pair(0, -1)))
1430 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 20), Point(10, 20)), std::make_pair(0, 1)))
1431 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 20), Point(9, 21)), std::make_pair(1, 1)))
1432 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 20), Point(1, 29)), std::make_pair(1, -1)))
1433 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 20), Point(0, 30)), std::make_pair(0, 1)))
1434 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 30), Point(10, 30)), std::make_pair(0, -1)))
1435 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 9), Point(10, 10)), std::make_pair(1, -1)))
1436 Вызывает input.push_back(std::make_pair(half_edge(Point(1, 29), Point(10, 30)), std::make_pair(1, -1)))
1437 Вызывает input.push_back(std::make_pair(half_edge(Point(9, 1), Point(10, 10)), std::make_pair(1, 1)))
1438 Вызывает input.push_back(std::make_pair(half_edge(Point(9, 21), Point(10, 30)), std::make_pair(1, 1)))
1439 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 20), Point(10, 30)), std::make_pair(0, -1)))
1440 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 20), Point(10, 30)), std::make_pair(0, -1)))
1441 Объявляет — scanline sl7;
1442 Вызывает sl7.scan(result, tf, input.begin(), input.end())
1443 Операция — stdcout << "scanned\n"
1444 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1445   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1446 Операция — stdcout << "\n"
1447 Вызывает input.clear()
1448 Вызывает result.clear()
1449 Вызывает input.push_back(std::make_pair(half_edge(Point(-1, -1), Point(10, 0)), std::make_pair(0, 1)))
1450 Вызывает input.push_back(std::make_pair(half_edge(Point(-1, -1), Point(0, 10)), std::make_pair(0, -1)))
1451 Вызывает input.push_back(std::make_pair(half_edge(Point(0, 10), Point(11, 11)), std::make_pair(0, -1)))
1452 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(20, 0)), std::make_pair(0, 1)))
1453 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(11, 11)), std::make_pair(0, -1)))
1454 Вызывает input.push_back(std::make_pair(half_edge(Point(10, 0), Point(11, 11)), std::make_pair(0, 1)))
1455 Вызывает input.push_back(std::make_pair(half_edge(Point(11, 11), Point(20, 10)), std::make_pair(0, -1)))
1456 Вызывает input.push_back(std::make_pair(half_edge(Point(20, 0), Point(30, 0)), std::make_pair(0, 1)))
1457 Вызывает input.push_back(std::make_pair(half_edge(Point(20, 0), Point(20, 10)), std::make_pair(0, -1)))
1458 Вызывает input.push_back(std::make_pair(half_edge(Point(20, 0), Point(20, 10)), std::make_pair(0, 1)))
1459 Вызывает input.push_back(std::make_pair(half_edge(Point(20, 10), Point(30, 10)), std::make_pair(0, -1)))
1460 Вызывает input.push_back(std::make_pair(half_edge(Point(30, 0), Point(30, 10)), std::make_pair(0, -1)))
1461 Объявляет — scanline sl8;
1462 Вызывает sl8.scan(result, tf, input.begin(), input.end())
1463 Операция — stdcout << "scanned\n"
1464 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1465   Операция — stdcout << result[i].first.first << ", " << result[i].first.second << "; "
1466 Операция — stdcout << "\n"
1467 Возвращает true
```

<a id="sym-1727569"></a>

## boost::polygon::merge_output_functor::merge_output_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1476 · function

```
boost::polygon::merge_output_functor::merge_output_functor()
```

AST · строки 1476–1476

```
1476 Пустое тело функции.
```

<a id="sym-1727570"></a>

## boost::polygon::merge_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1478 · function

```
void boost::polygon::merge_output_functor::operator ()(result_type & result,const half_edge & edge,const key_type & left,const key_type & right)
```

AST · строки 1478–1489

```
1479 Объявляет — typename std::pair<half_edge, int> elem;
1480 Записывает в elem.first значение edge
1481 Записывает в elem.second значение 1
1482 Если (edge.second < edge.first)
1482   Обновляет elem.second операцией *= с -1
1483 Если (scanline_base<Unit>::is_vertical(edge))
1483   Обновляет elem.second операцией *= с -1
1484 Если (!left.empty())
1485   Вызывает result[left].insert_clean(elem)
1486 Обновляет elem.second операцией *= с -1
1487 Если (!right.empty())
1488   Вызывает result[right].insert_clean(elem)
```

<a id="sym-1727571"></a>

## boost::polygon::property_merge::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1523 · function

```
boost::polygon::property_merge::less_vertex_data::less_vertex_data()
```

AST · строки 1523–1523

```
1523 Инициализирует — : pack_()
1523 Пустое тело функции.
```

<a id="sym-1727572"></a>

## boost::polygon::property_merge::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1524 · function

```
boost::polygon::property_merge::less_vertex_data::less_vertex_data(typename scanline_base<Unit>::evalAtXforYPack * pack)
```

AST · строки 1524–1524

```
1524 Инициализирует — : pack_(pack)
1524 Пустое тело функции.
```

<a id="sym-1727573"></a>

## boost::polygon::property_merge::less_vertex_data::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1525 · function

```
bool boost::polygon::property_merge::less_vertex_data::operator () (const vertex_data_type & lvalue,const vertex_data_type & rvalue) const
```

AST · строки 1525–1533

```
1526 Объявляет — less_point lp;
1527 Если (lp(lvalue.first.first, rvalue.first.first))
1527   Возвращает true
1528 Если (lp(rvalue.first.first, lvalue.first.first))
1528   Возвращает false
1529 Объявляет — Unit x = lvalue.first.first.get(HORIZONTAL);
1530 Объявляет — int just_before_ = 0;
1531 Объявляет — less_half_edge lhe(&x, &just_before_, pack_);
1532 Возвращает lhe(lvalue.first, rvalue.first)
```

<a id="sym-1727574"></a>

## boost::polygon::property_merge::sort_property_merge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1537 · function

```
void boost::polygon::property_merge::sort_property_merge_data()
```

AST · строки 1537–1540

```
1538 Объявляет — less_vertex_data<vertex_property> lvd(&evalAtXforYPack_);
1539 Вызывает polygon_sort(pmd.begin(), pmd.end(), lvd)
```

<a id="sym-1727575"></a>

## boost::polygon::property_merge::get_property_merge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1542 · function

```
property_merge_data & boost::polygon::property_merge::get_property_merge_data()
```

Границы Ctags · строки 1542–1542

```
1542 Возвращает pmd
```

<a id="sym-1727576"></a>

## boost::polygon::property_merge::property_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1543 · function

```
boost::polygon::property_merge::property_merge()
```

AST · строки 1543–1543

```
1543 Инициализирует — : pmd(), evalAtXforYPack_()
1543 Пустое тело функции.
```

<a id="sym-1727577"></a>

## boost::polygon::property_merge::property_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1544 · function

```
boost::polygon::property_merge::property_merge(const property_merge & pm)
```

AST · строки 1544–1544

```
1544 Инициализирует — : pmd(pm.pmd), evalAtXforYPack_(pm.evalAtXforYPack_)
1544 Пустое тело функции.
```

<a id="sym-1727578"></a>

## boost::polygon::property_merge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1545 · function

```
property_merge & boost::polygon::property_merge::operator =(const property_merge & pm)
```

Границы Ctags · строки 1545–1545

```
1545 Записывает в pmd значение pm.pmd
1545 Возвращает *this
```

<a id="sym-1727579"></a>

## boost::polygon::property_merge::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1548 · function

```
void boost::polygon::property_merge::insert(const polygon_type & polygon_object,const property_type & property_value,bool is_hole=false)
```

AST с фрагментами · строки 1548–1550

```
1549 Фрагмент с неоднозначным синтаксисом — insert(polygon_object, property_value, is_hole, typename geometry_concept<polygon_type>::type())
1549 Операция — ;
```

<a id="sym-1727580"></a>

## boost::polygon::property_merge::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1555 · function

```
void boost::polygon::property_merge::merge(result_type & result)
```

AST · строки 1555–1565

```
1556 Если (pmd.empty())
1556   Завершает вызов без значения
1558 Объявляет — property_merge_data tmp_pmd;
1559 Вызывает line_intersection<Unit>::validate_scan(tmp_pmd, pmd.begin(), pmd.end())
1560 Вызывает pmd.swap(tmp_pmd)
1561 Вызывает sort_property_merge_data()
1562 Объявляет — scanline<Unit, property_type, key_type> sl;
1563 Объявляет — output_functor_type mof;
1564 Вызывает sl.scan(result, mof, pmd.begin(), pmd.end())
```

<a id="sym-1727581"></a>

## boost::polygon::property_merge::verify1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1567 · function

```
bool boost::polygon::property_merge::verify1()
```

AST · строки 1567–1592

```
1568 Объявляет — std::pair<int, int> offenders;
1569 Объявляет — std::vector<std::pair<half_edge, int> > lines;
1570 Объявляет — int count = 0;
1571 Цикл — for(std::size_t i = 0; i < pmd.size(); ++i)
1572   Вызывает lines.push_back(std::make_pair(pmd[i].first, count++))
1574 Если (!line_intersection<Unit>::verify_scan(offenders, lines.begin(), lines.end()))
1577   Возвращает false
1579 Объявляет — std::vector<Point> pts;
1580 Цикл — for(std::size_t i = 0; i < lines.size(); ++i)
1581   Вызывает pts.push_back(lines[i].first.first)
1582   Вызывает pts.push_back(lines[i].first.second)
1584 Вызывает polygon_sort(pts.begin(), pts.end())
1585 Цикл — for(std::size_t i = 0; i < pts.size(); i+=2)
1586   Если (pts[i] != pts[i+1])
1588     Возвращает false
1591 Возвращает true
```

<a id="sym-1727582"></a>

## boost::polygon::property_merge::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1594 · function

```
void boost::polygon::property_merge::clear()
```

AST · строки 1594–1594

```
1594 Записывает в *this значение property_merge()
```

<a id="sym-1727583"></a>

## boost::polygon::property_merge::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1598 · function

```
void boost::polygon::property_merge::insert(const polygon_type & polygon_object,const property_type & property_value,bool is_hole,polygon_concept)
```

AST · строки 1598–1643

```
1600 Объявляет — bool first_iteration = true;
1601 Объявляет — bool second_iteration = true;
1602 Объявляет — Point first_point;
1603 Объявляет — Point second_point;
1604 Объявляет — Point previous_previous_point;
1605 Объявляет — Point previous_point;
1606 Объявляет — Point current_point;
1607 Объявляет — direction_1d winding_dir = winding(polygon_object);
1608 Цикл — for(typename polygon_traits<polygon_type>::iterator_type itr = begin_points(polygon_object); itr != end_points(polygon_object); ++itr)
1610   Вызывает assign(current_point, *itr)
1611   Если (first_iteration)
1612     Записывает в first_iteration значение false
1613     Записывает в first_point значение previous_point = current_point
1614   Иначе
1614     Если (second_iteration)
1615       Если (previous_point != current_point)
1616         Записывает в second_iteration значение false
1617         Записывает в previous_previous_point значение previous_point
1618         Записывает в second_point значение previous_point = current_point
1620     Иначе
1621       Если (previous_point != current_point)
1622         Вызывает create_vertex(pmd, previous_point, current_point, winding_dir, is_hole, property_value)
1624         Записывает в previous_previous_point значение previous_point
1625         Записывает в previous_point значение current_point
1629 Записывает в current_point значение first_point
1630 Если (!first_iteration && !second_iteration)
1631   Если (previous_point != current_point)
1632     Вызывает create_vertex(pmd, previous_point, current_point, winding_dir, is_hole, property_value)
1634     Записывает в previous_previous_point значение previous_point
1635     Записывает в previous_point значение current_point
1637   Записывает в current_point значение second_point
1638   Вызывает create_vertex(pmd, previous_point, current_point, winding_dir, is_hole, property_value)
1640   Записывает в previous_previous_point значение previous_point
1641   Записывает в previous_point значение current_point
```

<a id="sym-1727584"></a>

## boost::polygon::property_merge::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1646 · function

```
void boost::polygon::property_merge::insert(const polygon_with_holes_type & polygon_with_holes_object,const property_type & property_value,bool is_hole,polygon_with_holes_concept)
```

AST · строки 1646–1654

```
1648 Вызывает insert(polygon_with_holes_object, property_value, is_hole, polygon_concept())
1649 Цикл — for(typename polygon_with_holes_traits<polygon_with_holes_type>::iterator_holes_type itr = begin_holes(polygon_with_holes_object); itr != end_holes(polygon_with_holes_object); ++itr)
1652   Вызывает insert(*itr, property_value, !is_hole, polygon_concept())
```

<a id="sym-1727585"></a>

## boost::polygon::property_merge::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1657 · function

```
void boost::polygon::property_merge::insert(const rectangle_type & rectangle_object,const property_type & property_value,bool is_hole,rectangle_concept)
```

AST · строки 1657–1662

```
1659 Объявляет — polygon_90_data<Unit> poly;
1660 Вызывает assign(poly, rectangle_object)
1661 Вызывает insert(poly, property_value, is_hole, polygon_concept())
```

<a id="sym-1727586"></a>

## boost::polygon::property_merge::create_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1666 · function

```
void boost::polygon::property_merge::create_vertex(property_merge_data & pmd,const Point & current_point,const Point & next_point,direction_1d winding,bool is_hole,const property_type & property)
```

AST · строки 1666–1690

```
1671 Если (current_point == next_point)
1671   Завершает вызов без значения
1672 Объявляет — vertex_property current_vertex;
1673 Записывает в current_vertex.first.first значение current_point
1674 Записывает в current_vertex.first.second значение next_point
1675 Записывает в current_vertex.second.first значение property
1676 Объявляет — int multiplier = 1;
1677 Если (winding == CLOCKWISE)
1678   Записывает в multiplier значение -1
1679 Если (is_hole)
1680   Обновляет multiplier операцией *= с -1
1681 Если (current_point < next_point)
1682   Обновляет multiplier операцией *= с -1
1683   Вызывает std::swap(current_vertex.first.first, current_vertex.first.second)
1685 Записывает в current_vertex.second.second значение multiplier * (euclidean_distance(next_point, current_point, HORIZONTAL) == 0 ? -1: 1)
1686 Вызывает pmd.push_back(current_vertex)
```

<a id="sym-1727587"></a>

## boost::polygon::property_merge::sort_vertex_half_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1692 · function

```
void boost::polygon::property_merge::sort_vertex_half_edges(vertex_data & vertex)
```

AST · строки 1692–1695

```
1693 Объявляет — less_half_edge_pair lessF(vertex.first);
1694 Вызывает polygon_sort(vertex.second.begin(), vertex.second.end(), lessF)
```

<a id="sym-1727588"></a>

## boost::polygon::property_merge::less_half_edge_pair::less_half_edge_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1701 · function

```
boost::polygon::property_merge::less_half_edge_pair::less_half_edge_pair(const Point & pt)
```

AST · строки 1701–1701

```
1701 Инициализирует — : pt_(pt)
1701 Пустое тело функции.
```

<a id="sym-1727589"></a>

## boost::polygon::property_merge::less_half_edge_pair::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1702 · function

```
bool boost::polygon::property_merge::less_half_edge_pair::operator ()(const half_edge & e1,const half_edge & e2)
```

AST · строки 1702–1717

```
1703 Объявляет — const Point& pt1 = e1.first;
1704 Объявляет — const Point& pt2 = e2.first;
1705 Если (get(pt1, HORIZONTAL) == get(pt_, HORIZONTAL))
1708   Возвращает false
1710 Если (get(pt2, HORIZONTAL) == get(pt_, HORIZONTAL))
1713   Возвращает get(pt1, HORIZONTAL) != get(pt2, HORIZONTAL)
1715 Возвращает scanline_base<Unit>::less_slope(get(pt_, HORIZONTAL), get(pt_, VERTICAL), pt1, pt2)
```

<a id="sym-1727590"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1723 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const property_map & c)
```

Границы Ctags · строки 1723–1730

```
1725 Операция — o << "count: {"
1726 Цикл — for(typename property_map::const_iterator itr = c.begin(); itr != c.end(); ++itr)
1727   Операция — o << ((*itr).first) << ":" << ((*itr).second) << " "
1729 Возвращает o << "} "
```

<a id="sym-1727591"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1734 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const half_edge & he)
```

Границы Ctags · строки 1734–1739

```
1736 Операция — o << "half edge: ("
1737 Операция — o << (he.first)
1738 Возвращает o << ", " << (he.second) << ") "
```

<a id="sym-1727592"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1742 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const vertex_property & c)
```

Границы Ctags · строки 1742–1748

```
1744 Операция — o << "vertex property: {"
1745 Вызывает print(o, c.first)
1746 Операция — o << ", " << c.second.first << ":" << c.second.second << " "
1747 Возвращает o
```

<a id="sym-1727593"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1751 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const std::vector<vertex_property> & hev)
```

Границы Ctags · строки 1751–1758

```
1753 Операция — o << "vertex properties: {"
1754 Цикл — for(std::size_t i = 0; i < hev.size(); ++i)
1755   Операция — print(o, (hev[i])) << " "
1757 Возвращает o << "} "
```

<a id="sym-1727594"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1761 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const std::vector<half_edge> & hev)
```

Границы Ctags · строки 1761–1768

```
1763 Операция — o << "half edges: {"
1764 Цикл — for(std::size_t i = 0; i < hev.size(); ++i)
1765   Операция — print(o, (hev[i])) << " "
1767 Возвращает o << "} "
```

<a id="sym-1727595"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1771 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const vertex_data & v)
```

Границы Ctags · строки 1771–1774

```
1773 Возвращает print(o << "vertex: <" << (v.first) << ", ", (v.second)) << "> "
```

<a id="sym-1727596"></a>

## boost::polygon::property_merge::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1777 · function

```
stream_type & boost::polygon::property_merge::print(stream_type & o,const std::vector<vertex_data> & vv)
```

Границы Ctags · строки 1777–1784

```
1779 Операция — o << "vertices: {"
1780 Цикл — for(std::size_t i = 0; i < vv.size(); ++i)
1781   Операция — print(o, (vv[i])) << " "
1783 Возвращает o << "} "
```

<a id="sym-1727597"></a>

## boost::polygon::property_merge::test_insertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1789 · function

```
bool boost::polygon::property_merge::test_insertion(stream_type & stdcout)
```

AST · строки 1789–1827

```
1790 Объявляет — property_merge si;
1791 Объявляет — rectangle_data<Unit> rect;
1792 Вызывает xl(rect, 0)
1793 Вызывает yl(rect, 1)
1794 Вызывает xh(rect, 10)
1795 Вызывает yh(rect, 11)
1797 Вызывает si.insert(rect, 333)
1798 Операция — print(stdcout, si.pmd) << "\n"
1800 Объявляет — Point pts[4] = {Point(0, 0), Point(10,-3), Point(13, 8), Point(0, 0) };
1801 Объявляет — polygon_data<Unit> poly;
1802 Объявляет — property_merge si2;
1803 Вызывает poly.set(pts, pts+3)
1804 Вызывает si2.insert(poly, 444)
1805 Вызывает si2.sort_property_merge_data()
1806 Операция — print(stdcout, si2.pmd) << "\n"
1807 Объявляет — property_merge si3;
1808 Вызывает poly.set(pts, pts+4)
1809 Вызывает si3.insert(poly, 444)
1810 Вызывает si3.sort_property_merge_data()
1811 Операция — stdcout << (si2.pmd == si3.pmd) << "\n"
1812 Вызывает std::reverse(pts, pts+4)
1813 Объявляет — property_merge si4;
1814 Вызывает poly.set(pts, pts+4)
1815 Вызывает si4.insert(poly, 444)
1816 Вызывает si4.sort_property_merge_data()
1817 Операция — print(stdcout, si4.pmd) << "\n"
1818 Операция — stdcout << (si2.pmd == si4.pmd) << "\n"
1819 Вызывает std::reverse(pts, pts+3)
1820 Объявляет — property_merge si5;
1821 Вызывает poly.set(pts, pts+4)
1822 Вызывает si5.insert(poly, 444)
1823 Вызывает si5.sort_property_merge_data()
1824 Операция — stdcout << (si2.pmd == si5.pmd) << "\n"
1826 Возвращает true
```

<a id="sym-1727598"></a>

## boost::polygon::property_merge::test_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 1830 · function

```
bool boost::polygon::property_merge::test_merge(stream_type & stdcout)
```

AST · строки 1830–2245

```
1831 Объявляет — property_merge si;
1832 Объявляет — rectangle_data<Unit> rect;
1833 Вызывает xl(rect, 0)
1834 Вызывает yl(rect, 1)
1835 Вызывает xh(rect, 10)
1836 Вызывает yh(rect, 11)
1838 Вызывает si.insert(rect, 333)
1839 Объявляет — std::map<std::set<property_type>, polygon_set_data<Unit> > result;
1840 Вызывает si.merge(result)
1841 Операция — print(stdcout, si.pmd) << "\n"
1842 Объявляет — polygon_set_data<Unit> psd = (*(result.begin())).second;
1843 Объявляет — std::vector<polygon_data<Unit> > polys;
1844 Вызывает psd.get(polys)
1845 Если (polys.size() != 1)
1846   Операция — stdcout << "fail merge 1\n"
1847   Возвращает false
1849 Операция — stdcout << (polys[0]) << "\n"
1850 Вызывает si.clear()
1851 Объявляет — std::vector<Point> pts;
1852 Вызывает pts.push_back(Point(0, 0))
1853 Вызывает pts.push_back(Point(10, -10))
1854 Вызывает pts.push_back(Point(10, 10))
1855 Объявляет — polygon_data<Unit> poly;
1856 Вызывает poly.set(pts.begin(), pts.end())
1857 Вызывает si.insert(poly, 444)
1858 Вызывает pts.clear()
1859 Вызывает pts.push_back(Point(5, 0))
1860 Вызывает pts.push_back(Point(-5, -10))
1861 Вызывает pts.push_back(Point(-5, 10))
1862 Вызывает poly.set(pts.begin(), pts.end())
1863 Вызывает si.insert(poly, 444)
1864 Вызывает result.clear()
1865 Вызывает si.merge(result)
1866 Операция — print(stdcout, si.pmd) << "\n"
1867 Записывает в psd значение (*(result.begin())).second
1868 Операция — stdcout << psd << "\n"
1869 Вызывает polys.clear()
1870 Вызывает psd.get(polys)
1871 Если (polys.size() != 1)
1872   Операция — stdcout << "fail merge 2\n"
1873   Возвращает false
1877 Вызывает si.clear()
1878 Вызывает pts.clear()
1879 Вызывает pts.push_back(Point(-4, -1))
1880 Вызывает pts.push_back(Point(3, 3))
1881 Вызывает pts.push_back(Point(-2, 3))
1882 Вызывает poly.set(pts.begin(), pts.end())
1883 Вызывает si.insert(poly, 444)
1884 Вызывает pts.clear()
1885 Вызывает pts.push_back(Point(0, -4))
1886 Вызывает pts.push_back(Point(-4, -2))
1887 Вызывает pts.push_back(Point(-2, 1))
1888 Вызывает poly.set(pts.begin(), pts.end())
1889 Вызывает si.insert(poly, 444)
1890 Вызывает result.clear()
1891 Вызывает si.merge(result)
1892 Операция — print(stdcout, si.pmd) << "\n"
1893 Записывает в psd значение (*(result.begin())).second
1894 Операция — stdcout << psd << "\n"
1895 Вызывает polys.clear()
1896 Вызывает psd.get(polys)
1897 Если (polys.size() != 1)
1898   Операция — stdcout << "fail merge 3\n"
1899   Возвращает false
1901 Операция — stdcout << "Polygon { -2 2, -2 2, 1 4 } \n"
1902 Операция — stdcout << "Polygon { 2 4, 2 -4, -3 1 } \n"
1903 Вызывает si.clear()
1904 Вызывает pts.clear()
1905 Вызывает pts.push_back(Point(-2, 2))
1906 Вызывает pts.push_back(Point(-2, 2))
1907 Вызывает pts.push_back(Point(1, 4))
1908 Вызывает poly.set(pts.begin(), pts.end())
1909 Вызывает si.insert(poly, 444)
1910 Вызывает pts.clear()
1911 Вызывает pts.push_back(Point(2, 4))
1912 Вызывает pts.push_back(Point(2, -4))
1913 Вызывает pts.push_back(Point(-3, 1))
1914 Вызывает poly.set(pts.begin(), pts.end())
1915 Вызывает si.insert(poly, 444)
1916 Вызывает result.clear()
1917 Вызывает si.merge(result)
1918 Операция — print(stdcout, si.pmd) << "\n"
1919 Записывает в psd значение (*(result.begin())).second
1920 Операция — stdcout << psd << "\n"
1921 Вызывает polys.clear()
1922 Вызывает psd.get(polys)
1923 Если (polys.size() != 1)
1924   Операция — stdcout << "fail merge 4\n"
1925   Возвращает false
1927 Операция — stdcout << (polys[0]) << "\n"
1928 Операция — stdcout << "Polygon { -4 0, -2 -3, 3 -4 } \n"
1929 Операция — stdcout << "Polygon { -1 1, 1 -2, -4 -3 } \n"
1930 Вызывает si.clear()
1931 Вызывает pts.clear()
1932 Вызывает pts.push_back(Point(-4, 0))
1933 Вызывает pts.push_back(Point(-2, -3))
1934 Вызывает pts.push_back(Point(3, -4))
1935 Вызывает poly.set(pts.begin(), pts.end())
1936 Вызывает si.insert(poly, 444)
1937 Вызывает pts.clear()
1938 Вызывает pts.push_back(Point(-1, 1))
1939 Вызывает pts.push_back(Point(1, -2))
1940 Вызывает pts.push_back(Point(-4, -3))
1941 Вызывает poly.set(pts.begin(), pts.end())
1942 Вызывает si.insert(poly, 444)
1943 Вызывает result.clear()
1944 Вызывает si.merge(result)
1945 Операция — print(stdcout, si.pmd) << "\n"
1946 Записывает в psd значение (*(result.begin())).second
1947 Операция — stdcout << psd << "\n"
1948 Вызывает polys.clear()
1949 Вызывает psd.get(polys)
1950 Если (polys.size() != 1)
1951   Операция — stdcout << "fail merge 5\n"
1952   Возвращает false
1954 Операция — stdcout << "Polygon { 2 2, -2 0, 0 1 }  \n"
1955 Операция — stdcout << "Polygon { 4 -2, 3 -1, 2 3 }  \n"
1956 Вызывает si.clear()
1957 Вызывает pts.clear()
1958 Вызывает pts.push_back(Point(2, 2))
1959 Вызывает pts.push_back(Point(-2, 0))
1960 Вызывает pts.push_back(Point(0, 1))
1961 Вызывает poly.set(pts.begin(), pts.end())
1962 Вызывает si.insert(poly, 444)
1963 Вызывает pts.clear()
1964 Вызывает pts.push_back(Point(4, -2))
1965 Вызывает pts.push_back(Point(3, -1))
1966 Вызывает pts.push_back(Point(2, 3))
1967 Вызывает poly.set(pts.begin(), pts.end())
1968 Вызывает si.insert(poly, 444)
1969 Вызывает result.clear()
1970 Вызывает si.merge(result)
1971 Операция — print(stdcout, si.pmd) << "\n"
1972 Если (!result.empty())
1973   Записывает в psd значение (*(result.begin())).second
1974   Операция — stdcout << psd << "\n"
1975   Вызывает polys.clear()
1976   Вызывает psd.get(polys)
1977   Если (polys.size() != 1)
1978     Операция — stdcout << "fail merge 6\n"
1979     Возвращает false
1981   Операция — stdcout << (polys[0]) << "\n"
1983 Операция — stdcout << "Polygon { 0 2, 3 -1, 4 1 }  \n"
1984 Операция — stdcout << "Polygon { -4 3, 3 3, 4 2 }  \n"
1985 Вызывает si.clear()
1986 Вызывает pts.clear()
1987 Вызывает pts.push_back(Point(0, 2))
1988 Вызывает pts.push_back(Point(3, -1))
1989 Вызывает pts.push_back(Point(4, 1))
1990 Вызывает poly.set(pts.begin(), pts.end())
1991 Вызывает si.insert(poly, 444)
1992 Вызывает pts.clear()
1993 Вызывает pts.push_back(Point(-4, 3))
1994 Вызывает pts.push_back(Point(3, 3))
1995 Вызывает pts.push_back(Point(4, 2))
1996 Вызывает poly.set(pts.begin(), pts.end())
1997 Вызывает si.insert(poly, 444)
1998 Вызывает result.clear()
1999 Вызывает si.merge(result)
2000 Операция — print(stdcout, si.pmd) << "\n"
2001 Если (!result.empty())
2002   Записывает в psd значение (*(result.begin())).second
2003   Операция — stdcout << psd << "\n"
2004   Вызывает polys.clear()
2005   Вызывает psd.get(polys)
2006   Если (polys.size() == 0)
2007     Операция — stdcout << "fail merge 7\n"
2008     Возвращает false
2010   Операция — stdcout << (polys[0]) << "\n"
2012 Операция — stdcout << "Polygon { 1 -2, -1 4, 3 -2 }   \n"
2013 Операция — stdcout << "Polygon { 0 -3, 3 1, -3 -4 }   \n"
2014 Вызывает si.clear()
2015 Вызывает pts.clear()
2016 Вызывает pts.push_back(Point(1, -2))
2017 Вызывает pts.push_back(Point(-1, 4))
2018 Вызывает pts.push_back(Point(3, -2))
2019 Вызывает poly.set(pts.begin(), pts.end())
2020 Вызывает si.insert(poly, 444)
2021 Вызывает pts.clear()
2022 Вызывает pts.push_back(Point(0, -3))
2023 Вызывает pts.push_back(Point(3, 1))
2024 Вызывает pts.push_back(Point(-3, -4))
2025 Вызывает poly.set(pts.begin(), pts.end())
2026 Вызывает si.insert(poly, 444)
2027 Вызывает result.clear()
2028 Вызывает si.merge(result)
2029 Операция — print(stdcout, si.pmd) << "\n"
2030 Если (!result.empty())
2031   Записывает в psd значение (*(result.begin())).second
2032   Операция — stdcout << psd << "\n"
2033   Вызывает polys.clear()
2034   Вызывает psd.get(polys)
2035   Если (polys.size() == 0)
2036     Операция — stdcout << "fail merge 8\n"
2037     Возвращает false
2039   Операция — stdcout << (polys[0]) << "\n"
2041 Операция — stdcout << "Polygon { 2 2, 3 0, -3 4 }  \n"
2042 Операция — stdcout << "Polygon { -2 -2, 0 0, -1 -1 }  \n"
2043 Вызывает si.clear()
2044 Вызывает pts.clear()
2045 Вызывает pts.push_back(Point(2, 2))
2046 Вызывает pts.push_back(Point(3, 0))
2047 Вызывает pts.push_back(Point(-3, 4))
2048 Вызывает poly.set(pts.begin(), pts.end())
2049 Вызывает si.insert(poly, 444)
2050 Вызывает pts.clear()
2051 Вызывает pts.push_back(Point(-2, -2))
2052 Вызывает pts.push_back(Point(0, 0))
2053 Вызывает pts.push_back(Point(-1, -1))
2054 Вызывает poly.set(pts.begin(), pts.end())
2055 Вызывает si.insert(poly, 444)
2056 Вызывает result.clear()
2057 Вызывает si.merge(result)
2058 Операция — print(stdcout, si.pmd) << "\n"
2059 Если (!result.empty())
2060   Записывает в psd значение (*(result.begin())).second
2061   Операция — stdcout << psd << "\n"
2062   Вызывает polys.clear()
2063   Вызывает psd.get(polys)
2064   Если (polys.size() == 0)
2065     Операция — stdcout << "fail merge 9\n"
2066     Возвращает false
2068   Операция — stdcout << (polys[0]) << "\n"
2070 Вызывает si.clear()
2071 Вызывает pts.clear()
2077 Вызывает pts.push_back(Point(12262940, 6652520 ))
2077 Вызывает pts.push_back(Point(12125750, 6652520 ))
2077 Вызывает pts.push_back(Point(12121272, 6652961 ))
2077 Вызывает pts.push_back(Point(12112981, 6656396 ))
2077 Вызывает pts.push_back(Point(12106636, 6662741 ))
2077 Вызывает pts.push_back(Point(12103201, 6671032 ))
2077 Вызывает pts.push_back(Point(12103201, 6680007 ))
2077 Вызывает pts.push_back(Point(12106636, 6688298 ))
2078 Вызывает pts.push_back(Point(12109500, 6691780 ))
2078 Вызывает pts.push_back(Point(12748600, 7330890 ))
2078 Вызывает pts.push_back(Point(15762600, 7330890 ))
2078 Вызывает pts.push_back(Point(15904620, 7472900 ))
2078 Вызывает pts.push_back(Point(15909200, 7473030 ))
2078 Вызывает pts.push_back(Point(15935830, 7476006 ))
2078 Вызывает pts.push_back(Point(15992796, 7499602 ))
2078 Вызывает pts.push_back(Point(16036397, 7543203 ))
2079 Вызывает pts.push_back(Point(16059993, 7600169 ))
2079 Вызывает pts.push_back(Point(16059993, 7661830 ))
2079 Вызывает pts.push_back(Point(16036397, 7718796 ))
2079 Вызывает pts.push_back(Point(15992796, 7762397 ))
2079 Вызывает pts.push_back(Point(15935830, 7785993 ))
2079 Вызывает pts.push_back(Point(15874169, 7785993 ))
2079 Вызывает pts.push_back(Point(15817203, 7762397 ))
2079 Вызывает pts.push_back(Point(15773602, 7718796 ))
2080 Вызывает pts.push_back(Point(15750006, 7661830 ))
2080 Вызывает pts.push_back(Point(15747030, 7635200 ))
2080 Вызывает pts.push_back(Point(15746900, 7630620 ))
2080 Вызывает pts.push_back(Point(15670220, 7553930 ))
2080 Вызывает pts.push_back(Point(14872950, 7553930 ))
2080 Вызывает pts.push_back(Point(14872950, 7626170 ))
2081 Вызывает pts.push_back(Point(14869973, 7661280 ))
2081 Вызывает pts.push_back(Point(14846377, 7718246 ))
2081 Вызывает pts.push_back(Point(14802776, 7761847 ))
2081 Вызывает pts.push_back(Point(14745810, 7785443 ))
2081 Вызывает pts.push_back(Point(14684149, 7785443 ))
2081 Вызывает pts.push_back(Point(14627183, 7761847 ))
2081 Вызывает pts.push_back(Point(14583582, 7718246 ))
2082 Вызывает pts.push_back(Point(14559986, 7661280 ))
2082 Вызывает pts.push_back(Point(14557070, 7636660 ))
2082 Вызывает pts.push_back(Point(14556670, 7625570 ))
2082 Вызывает pts.push_back(Point(13703330, 7625570 ))
2082 Вызывает pts.push_back(Point(13702930, 7636660 ))
2082 Вызывает pts.push_back(Point(13699993, 7661830 ))
2082 Вызывает pts.push_back(Point(13676397, 7718796 ))
2083 Вызывает pts.push_back(Point(13632796, 7762397 ))
2083 Вызывает pts.push_back(Point(13575830, 7785993 ))
2083 Вызывает pts.push_back(Point(13514169, 7785993 ))
2083 Вызывает pts.push_back(Point(13457203, 7762397 ))
2083 Вызывает pts.push_back(Point(13436270, 7745670 ))
2083 Вызывает pts.push_back(Point(13432940, 7742520 ))
2083 Вызывает pts.push_back(Point(12963760, 7742520 ))
2084 Вызывает pts.push_back(Point(12959272, 7742961 ))
2084 Вызывает pts.push_back(Point(12950981, 7746396 ))
2084 Вызывает pts.push_back(Point(12944636, 7752741 ))
2084 Вызывает pts.push_back(Point(12941201, 7761032 ))
2084 Вызывает pts.push_back(Point(12941201, 7770007 ))
2084 Вызывает pts.push_back(Point(12944636, 7778298 ))
2084 Вызывает pts.push_back(Point(12947490, 7781780 ))
2085 Вызывает pts.push_back(Point(13425330, 8259620 ))
2085 Вызывает pts.push_back(Point(15601330, 8259620 ))
2085 Вызывает pts.push_back(Point(15904620, 8562900 ))
2085 Вызывает pts.push_back(Point(15909200, 8563030 ))
2085 Вызывает pts.push_back(Point(15935830, 8566006 ))
2085 Вызывает pts.push_back(Point(15992796, 8589602 ))
2085 Вызывает pts.push_back(Point(16036397, 8633203 ))
2086 Вызывает pts.push_back(Point(16059993, 8690169 ))
2086 Вызывает pts.push_back(Point(16059993, 8751830 ))
2086 Вызывает pts.push_back(Point(16036397, 8808796 ))
2086 Вызывает pts.push_back(Point(15992796, 8852397 ))
2086 Вызывает pts.push_back(Point(15935830, 8875993 ))
2086 Вызывает pts.push_back(Point(15874169, 8875993 ))
2086 Вызывает pts.push_back(Point(15817203, 8852397 ))
2086 Вызывает pts.push_back(Point(15773602, 8808796 ))
2087 Вызывает pts.push_back(Point(15750006, 8751830 ))
2087 Вызывает pts.push_back(Point(15747030, 8725200 ))
2087 Вызывает pts.push_back(Point(15746900, 8720620 ))
2087 Вызывает pts.push_back(Point(15508950, 8482660 ))
2087 Вызывает pts.push_back(Point(14689890, 8482660 ))
2087 Вызывает pts.push_back(Point(14685412, 8483101 ))
2087 Вызывает pts.push_back(Point(14677121, 8486536 ))
2088 Вызывает pts.push_back(Point(14670776, 8492881 ))
2088 Вызывает pts.push_back(Point(14667341, 8501172 ))
2088 Вызывает pts.push_back(Point(14667341, 8510147 ))
2088 Вызывает pts.push_back(Point(14670776, 8518438 ))
2088 Вызывает pts.push_back(Point(14673630, 8521920 ))
2088 Вызывает pts.push_back(Point(14714620, 8562900 ))
2088 Вызывает pts.push_back(Point(14719200, 8563030 ))
2088 Вызывает pts.push_back(Point(14745830, 8566006 ))
2089 Вызывает pts.push_back(Point(14802796, 8589602 ))
2089 Вызывает pts.push_back(Point(14846397, 8633203 ))
2089 Вызывает pts.push_back(Point(14869993, 8690169 ))
2089 Вызывает pts.push_back(Point(14869993, 8751830 ))
2089 Вызывает pts.push_back(Point(14846397, 8808796 ))
2089 Вызывает pts.push_back(Point(14802796, 8852397 ))
2089 Вызывает pts.push_back(Point(14745830, 8875993 ))
2089 Вызывает pts.push_back(Point(14684169, 8875993 ))
2090 Вызывает pts.push_back(Point(14627203, 8852397 ))
2090 Вызывает pts.push_back(Point(14583602, 8808796 ))
2090 Вызывает pts.push_back(Point(14560006, 8751830 ))
2090 Вызывает pts.push_back(Point(14557030, 8725200 ))
2090 Вызывает pts.push_back(Point(14556900, 8720620 ))
2090 Вызывает pts.push_back(Point(14408270, 8571980 ))
2090 Вызывает pts.push_back(Point(13696320, 8571980 ))
2090 Вызывает pts.push_back(Point(13696320, 8675520 ))
2091 Вызывает pts.push_back(Point(13699963, 8690161 ))
2091 Вызывает pts.push_back(Point(13699963, 8751818 ))
2091 Вызывает pts.push_back(Point(13676368, 8808781 ))
2091 Вызывает pts.push_back(Point(13632771, 8852378 ))
2091 Вызывает pts.push_back(Point(13575808, 8875973 ))
2091 Вызывает pts.push_back(Point(13514151, 8875973 ))
2091 Вызывает pts.push_back(Point(13457188, 8852378 ))
2091 Вызывает pts.push_back(Point(13436270, 8835670 ))
2091 Вызывает pts.push_back(Point(13432940, 8832520 ))
2092 Вызывает pts.push_back(Point(13281760, 8832520 ))
2092 Вызывает pts.push_back(Point(13277272, 8832961 ))
2092 Вызывает pts.push_back(Point(13268981, 8836396 ))
2092 Вызывает pts.push_back(Point(13262636, 8842741 ))
2092 Вызывает pts.push_back(Point(13259201, 8851032 ))
2092 Вызывает pts.push_back(Point(13259201, 8860007 ))
2092 Вызывает pts.push_back(Point(13262636, 8868298 ))
2092 Вызывает pts.push_back(Point(13265500, 8871780 ))
2093 Вызывает pts.push_back(Point(13518710, 9125000 ))
2093 Вызывает pts.push_back(Point(16270720, 9125000 ))
2093 Вызывает pts.push_back(Point(16270720, 8939590 ))
2093 Вызывает pts.push_back(Point(17120780, 8939590 ))
2093 Вызывает pts.push_back(Point(17120780, 9125000 ))
2093 Вызывает pts.push_back(Point(17616200, 9125000 ))
2093 Вызывает pts.push_back(Point(17616200, 75000 ))
2093 Вызывает pts.push_back(Point(16024790, 75000 ))
2094 Вызывает pts.push_back(Point(16021460, 80700 ))
2094 Вызывает pts.push_back(Point(16016397, 88796 ))
2094 Вызывает pts.push_back(Point(15972796, 132397 ))
2094 Вызывает pts.push_back(Point(15915830, 155993 ))
2094 Вызывает pts.push_back(Point(15908730, 157240 ))
2094 Вызывает pts.push_back(Point(15905000, 157800 ))
2094 Вызывает pts.push_back(Point(15516800, 546000 ))
2094 Вызывает pts.push_back(Point(15905000, 934200 ))
2095 Вызывает pts.push_back(Point(15908730, 934760 ))
2095 Вызывает pts.push_back(Point(15915830, 936006 ))
2095 Вызывает pts.push_back(Point(15972796, 959602 ))
2095 Вызывает pts.push_back(Point(16016397, 1003203 ))
2095 Вызывает pts.push_back(Point(16039993, 1060169 ))
2095 Вызывает pts.push_back(Point(16039993, 1121830 ))
2095 Вызывает pts.push_back(Point(16016397, 1178796 ))
2095 Вызывает pts.push_back(Point(15972796, 1222397 ))
2096 Вызывает pts.push_back(Point(15915830, 1245993 ))
2096 Вызывает pts.push_back(Point(15854169, 1245993 ))
2096 Вызывает pts.push_back(Point(15797203, 1222397 ))
2096 Вызывает pts.push_back(Point(15753602, 1178796 ))
2096 Вызывает pts.push_back(Point(15730006, 1121830 ))
2096 Вызывает pts.push_back(Point(15728760, 1114730 ))
2096 Вызывает pts.push_back(Point(15728200, 1111000 ))
2096 Вызывает pts.push_back(Point(15363500, 746300 ))
2097 Вызывает pts.push_back(Point(14602620, 746300 ))
2097 Вызывает pts.push_back(Point(14598142, 746741 ))
2097 Вызывает pts.push_back(Point(14589851, 750176 ))
2097 Вызывает pts.push_back(Point(14583506, 756521 ))
2097 Вызывает pts.push_back(Point(14580071, 764812 ))
2097 Вызывает pts.push_back(Point(14580071, 773787 ))
2097 Вызывает pts.push_back(Point(14583506, 782078 ))
2097 Вызывает pts.push_back(Point(14586360, 785560 ))
2098 Вызывает pts.push_back(Point(14586370, 785560 ))
2098 Вызывает pts.push_back(Point(14735000, 934200 ))
2098 Вызывает pts.push_back(Point(14738730, 934760 ))
2098 Вызывает pts.push_back(Point(14745830, 936006 ))
2098 Вызывает pts.push_back(Point(14802796, 959602 ))
2098 Вызывает pts.push_back(Point(14846397, 1003203 ))
2098 Вызывает pts.push_back(Point(14869993, 1060169 ))
2099 Вызывает pts.push_back(Point(14870450, 1062550 ))
2099 Вызывает pts.push_back(Point(14872170, 1071980 ))
2099 Вызывает pts.push_back(Point(14972780, 1071980 ))
2099 Вызывает pts.push_back(Point(15925000, 2024200 ))
2099 Вызывает pts.push_back(Point(15928730, 2024760 ))
2099 Вызывает pts.push_back(Point(15935830, 2026006 ))
2099 Вызывает pts.push_back(Point(15992796, 2049602 ))
2100 Вызывает pts.push_back(Point(16036397, 2093203 ))
2100 Вызывает pts.push_back(Point(16059993, 2150169 ))
2100 Вызывает pts.push_back(Point(16059993, 2211830 ))
2100 Вызывает pts.push_back(Point(16036397, 2268796 ))
2100 Вызывает pts.push_back(Point(15992796, 2312397 ))
2100 Вызывает pts.push_back(Point(15935830, 2335993 ))
2100 Вызывает pts.push_back(Point(15874169, 2335993 ))
2101 Вызывает pts.push_back(Point(15817203, 2312397 ))
2101 Вызывает pts.push_back(Point(15773602, 2268796 ))
2101 Вызывает pts.push_back(Point(15750006, 2211830 ))
2101 Вызывает pts.push_back(Point(15748760, 2204730 ))
2101 Вызывает pts.push_back(Point(15748200, 2201000 ))
2101 Вызывает pts.push_back(Point(14869220, 1322020 ))
2101 Вызывает pts.push_back(Point(14088350, 1322020 ))
2102 Вызывает pts.push_back(Point(14083862, 1322461 ))
2102 Вызывает pts.push_back(Point(14075571, 1325896 ))
2102 Вызывает pts.push_back(Point(14069226, 1332241 ))
2102 Вызывает pts.push_back(Point(14065791, 1340532 ))
2102 Вызывает pts.push_back(Point(14065791, 1349507 ))
2102 Вызывает pts.push_back(Point(14069226, 1357798 ))
2102 Вызывает pts.push_back(Point(14072080, 1361280 ))
2103 Вызывает pts.push_back(Point(14072090, 1361280 ))
2103 Вызывает pts.push_back(Point(14735000, 2024200 ))
2103 Вызывает pts.push_back(Point(14738730, 2024760 ))
2103 Вызывает pts.push_back(Point(14745830, 2026006 ))
2103 Вызывает pts.push_back(Point(14802796, 2049602 ))
2103 Вызывает pts.push_back(Point(14846397, 2093203 ))
2103 Вызывает pts.push_back(Point(14869993, 2150169 ))
2104 Вызывает pts.push_back(Point(14869993, 2211830 ))
2104 Вызывает pts.push_back(Point(14846397, 2268796 ))
2104 Вызывает pts.push_back(Point(14802796, 2312397 ))
2104 Вызывает pts.push_back(Point(14745830, 2335993 ))
2104 Вызывает pts.push_back(Point(14684169, 2335993 ))
2104 Вызывает pts.push_back(Point(14627203, 2312397 ))
2104 Вызывает pts.push_back(Point(14583602, 2268796 ))
2104 Вызывает pts.push_back(Point(14560006, 2211830 ))
2105 Вызывает pts.push_back(Point(14558760, 2204730 ))
2105 Вызывает pts.push_back(Point(14558200, 2201000 ))
2105 Вызывает pts.push_back(Point(13752220, 1395020 ))
2105 Вызывает pts.push_back(Point(12991340, 1395020 ))
2105 Вызывает pts.push_back(Point(12986862, 1395461 ))
2105 Вызывает pts.push_back(Point(12978571, 1398896 ))
2105 Вызывает pts.push_back(Point(12972226, 1405241 ))
2106 Вызывает pts.push_back(Point(12968791, 1413532 ))
2106 Вызывает pts.push_back(Point(12968791, 1422507 ))
2106 Вызывает pts.push_back(Point(12972226, 1430798 ))
2106 Вызывает pts.push_back(Point(12975080, 1434280 ))
2106 Вызывает pts.push_back(Point(12975090, 1434280 ))
2106 Вызывает pts.push_back(Point(13565000, 2024200 ))
2106 Вызывает pts.push_back(Point(13568730, 2024760 ))
2106 Вызывает pts.push_back(Point(13575830, 2026006 ))
2107 Вызывает pts.push_back(Point(13632796, 2049602 ))
2107 Вызывает pts.push_back(Point(13676397, 2093203 ))
2107 Вызывает pts.push_back(Point(13699993, 2150169 ))
2107 Вызывает pts.push_back(Point(13699993, 2211830 ))
2107 Вызывает pts.push_back(Point(13676397, 2268796 ))
2107 Вызывает pts.push_back(Point(13632796, 2312397 ))
2107 Вызывает pts.push_back(Point(13575830, 2335993 ))
2108 Вызывает pts.push_back(Point(13514169, 2335993 ))
2108 Вызывает pts.push_back(Point(13457203, 2312397 ))
2108 Вызывает pts.push_back(Point(13413602, 2268796 ))
2108 Вызывает pts.push_back(Point(13390006, 2211830 ))
2108 Вызывает pts.push_back(Point(13388760, 2204730 ))
2108 Вызывает pts.push_back(Point(13388200, 2201000 ))
2108 Вызывает pts.push_back(Point(12655220, 1468020 ))
2109 Вызывает pts.push_back(Point(11894340, 1468020 ))
2109 Вызывает pts.push_back(Point(11889862, 1468461 ))
2109 Вызывает pts.push_back(Point(11881571, 1471896 ))
2109 Вызывает pts.push_back(Point(11875226, 1478241 ))
2109 Вызывает pts.push_back(Point(11871791, 1486532 ))
2109 Вызывает pts.push_back(Point(11871791, 1495507 ))
2110 Вызывает pts.push_back(Point(11875226, 1503798 ))
2110 Вызывает pts.push_back(Point(11878090, 1507280 ))
2110 Вызывает pts.push_back(Point(12395000, 2024200 ))
2110 Вызывает pts.push_back(Point(12398730, 2024760 ))
2110 Вызывает pts.push_back(Point(12405830, 2026006 ))
2110 Вызывает pts.push_back(Point(12462796, 2049602 ))
2110 Вызывает pts.push_back(Point(12506397, 2093203 ))
2111 Вызывает pts.push_back(Point(12529993, 2150169 ))
2111 Вызывает pts.push_back(Point(12529993, 2211830 ))
2111 Вызывает pts.push_back(Point(12506397, 2268796 ))
2111 Вызывает pts.push_back(Point(12462796, 2312397 ))
2111 Вызывает pts.push_back(Point(12405830, 2335993 ))
2111 Вызывает pts.push_back(Point(12344169, 2335993 ))
2112 Вызывает pts.push_back(Point(12287203, 2312397 ))
2112 Вызывает pts.push_back(Point(12243602, 2268796 ))
2112 Вызывает pts.push_back(Point(12220006, 2211830 ))
2112 Вызывает pts.push_back(Point(12218760, 2204730 ))
2112 Вызывает pts.push_back(Point(12218200, 2201000 ))
2112 Вызывает pts.push_back(Point(11558220, 1541020 ))
2113 Вызывает pts.push_back(Point(10797340, 1541020 ))
2113 Вызывает pts.push_back(Point(10792862, 1541461 ))
2113 Вызывает pts.push_back(Point(10784571, 1544896 ))
2113 Вызывает pts.push_back(Point(10778226, 1551241 ))
2113 Вызывает pts.push_back(Point(10774791, 1559532 ))
2113 Вызывает pts.push_back(Point(10774791, 1568507 ))
2113 Вызывает pts.push_back(Point(10778226, 1576798 ))
2113 Вызывает pts.push_back(Point(10781080, 1580280 ))
2114 Вызывает pts.push_back(Point(10781090, 1580280 ))
2114 Вызывает pts.push_back(Point(11225000, 2024200 ))
2114 Вызывает pts.push_back(Point(11228730, 2024760 ))
2114 Вызывает pts.push_back(Point(11235830, 2026006 ))
2114 Вызывает pts.push_back(Point(11292796, 2049602 ))
2114 Вызывает pts.push_back(Point(11336397, 2093203 ))
2114 Вызывает pts.push_back(Point(11359993, 2150169 ))
2115 Вызывает pts.push_back(Point(11359993, 2211830 ))
2115 Вызывает pts.push_back(Point(11336397, 2268796 ))
2115 Вызывает pts.push_back(Point(11292796, 2312397 ))
2115 Вызывает pts.push_back(Point(11235830, 2335993 ))
2115 Вызывает pts.push_back(Point(11174169, 2335993 ))
2115 Вызывает pts.push_back(Point(11117203, 2312397 ))
2115 Вызывает pts.push_back(Point(11073602, 2268796 ))
2115 Вызывает pts.push_back(Point(11050006, 2211830 ))
2116 Вызывает pts.push_back(Point(11048760, 2204730 ))
2116 Вызывает pts.push_back(Point(11048200, 2201000 ))
2116 Вызывает pts.push_back(Point(10461220, 1614020 ))
2116 Вызывает pts.push_back(Point( 5647400, 1614020 ))
2116 Вызывает pts.push_back(Point( 5642912, 1614461 ))
2117 Вызывает pts.push_back(Point( 5634621, 1617896 ))
2117 Вызывает pts.push_back(Point( 5628276, 1624241 ))
2117 Вызывает pts.push_back(Point( 5624841, 1632532 ))
2117 Вызывает pts.push_back(Point( 5624841, 1641507 ))
2117 Вызывает pts.push_back(Point( 5628276, 1649798 ))
2117 Вызывает pts.push_back(Point( 5631130, 1653280 ))
2118 Вызывает pts.push_back(Point( 5688490, 1710640 ))
2118 Вызывает pts.push_back(Point( 9722350, 1710640 ))
2118 Вызывает pts.push_back(Point(10034620, 2022900 ))
2118 Вызывает pts.push_back(Point(10039200, 2023030 ))
2118 Вызывает pts.push_back(Point(10065830, 2026006 ))
2118 Вызывает pts.push_back(Point(10122796, 2049602 ))
2119 Вызывает pts.push_back(Point(10166397, 2093203 ))
2119 Вызывает pts.push_back(Point(10189993, 2150169 ))
2119 Вызывает pts.push_back(Point(10189993, 2211830 ))
2119 Вызывает pts.push_back(Point(10166397, 2268796 ))
2119 Вызывает pts.push_back(Point(10158620, 2279450 ))
2119 Вызывает pts.push_back(Point(10158620, 2404900 ))
2119 Вызывает pts.push_back(Point(10548950, 2795240 ))
2120 Вызывает pts.push_back(Point(15586950, 2795240 ))
2120 Вызывает pts.push_back(Point(15904620, 3112900 ))
2120 Вызывает pts.push_back(Point(15909200, 3113030 ))
2120 Вызывает pts.push_back(Point(15935830, 3116006 ))
2120 Вызывает pts.push_back(Point(15992796, 3139602 ))
2120 Вызывает pts.push_back(Point(16036397, 3183203 ))
2120 Вызывает pts.push_back(Point(16059993, 3240169 ))
2120 Вызывает pts.push_back(Point(16059993, 3301830 ))
2121 Вызывает pts.push_back(Point(16036397, 3358796 ))
2121 Вызывает pts.push_back(Point(15992796, 3402397 ))
2121 Вызывает pts.push_back(Point(15935830, 3425993 ))
2121 Вызывает pts.push_back(Point(15874169, 3425993 ))
2121 Вызывает pts.push_back(Point(15817203, 3402397 ))
2121 Вызывает pts.push_back(Point(15773602, 3358796 ))
2121 Вызывает pts.push_back(Point(15750006, 3301830 ))
2121 Вызывает pts.push_back(Point(15747030, 3275200 ))
2122 Вызывает pts.push_back(Point(15746900, 3270620 ))
2122 Вызывает pts.push_back(Point(15494570, 3018280 ))
2122 Вызывает pts.push_back(Point(14675510, 3018280 ))
2122 Вызывает pts.push_back(Point(14671032, 3018721 ))
2122 Вызывает pts.push_back(Point(14662741, 3022156 ))
2122 Вызывает pts.push_back(Point(14656396, 3028501 ))
2122 Вызывает pts.push_back(Point(14652961, 3036792 ))
2123 Вызывает pts.push_back(Point(14652961, 3045767 ))
2123 Вызывает pts.push_back(Point(14656396, 3054058 ))
2123 Вызывает pts.push_back(Point(14659260, 3057540 ))
2123 Вызывает pts.push_back(Point(14714620, 3112900 ))
2123 Вызывает pts.push_back(Point(14719200, 3113030 ))
2123 Вызывает pts.push_back(Point(14745830, 3116006 ))
2123 Вызывает pts.push_back(Point(14802796, 3139602 ))
2124 Вызывает pts.push_back(Point(14846397, 3183203 ))
2124 Вызывает pts.push_back(Point(14869993, 3240169 ))
2124 Вызывает pts.push_back(Point(14869993, 3301830 ))
2124 Вызывает pts.push_back(Point(14846397, 3358796 ))
2124 Вызывает pts.push_back(Point(14802796, 3402397 ))
2124 Вызывает pts.push_back(Point(14745830, 3425993 ))
2124 Вызывает pts.push_back(Point(14684169, 3425993 ))
2124 Вызывает pts.push_back(Point(14627203, 3402397 ))
2125 Вызывает pts.push_back(Point(14583602, 3358796 ))
2125 Вызывает pts.push_back(Point(14560006, 3301830 ))
2125 Вызывает pts.push_back(Point(14557030, 3275200 ))
2125 Вызывает pts.push_back(Point(14556900, 3270620 ))
2125 Вызывает pts.push_back(Point(14370700, 3084410 ))
2125 Вызывает pts.push_back(Point(13702830, 3084410 ))
2125 Вызывает pts.push_back(Point(13702830, 3263160 ))
2126 Вызывает pts.push_back(Point(13700003, 3302210 ))
2126 Вызывает pts.push_back(Point(13676407, 3359176 ))
2126 Вызывает pts.push_back(Point(13632806, 3402777 ))
2126 Вызывает pts.push_back(Point(13575840, 3426373 ))
2126 Вызывает pts.push_back(Point(13514179, 3426373 ))
2126 Вызывает pts.push_back(Point(13457213, 3402777 ))
2126 Вызывает pts.push_back(Point(13413612, 3359176 ))
2127 Вызывает pts.push_back(Point(13390016, 3302210 ))
2127 Вызывает pts.push_back(Point(13387030, 3275200 ))
2127 Вызывает pts.push_back(Point(13386900, 3270620 ))
2127 Вызывает pts.push_back(Point(13266840, 3150550 ))
2127 Вызывает pts.push_back(Point(12532920, 3150550 ))
2127 Вызывает pts.push_back(Point(12532920, 3264990 ))
2127 Вызывает pts.push_back(Point(12529993, 3301820 ))
2128 Вызывает pts.push_back(Point(12506397, 3358786 ))
2128 Вызывает pts.push_back(Point(12462796, 3402387 ))
2128 Вызывает pts.push_back(Point(12405830, 3425983 ))
2128 Вызывает pts.push_back(Point(12344169, 3425983 ))
2128 Вызывает pts.push_back(Point(12287203, 3402387 ))
2128 Вызывает pts.push_back(Point(12243602, 3358786 ))
2128 Вызывает pts.push_back(Point(12220006, 3301820 ))
2128 Вызывает pts.push_back(Point(12217030, 3275200 ))
2129 Вызывает pts.push_back(Point(12216900, 3270620 ))
2129 Вызывает pts.push_back(Point(12157460, 3211170 ))
2129 Вызывает pts.push_back(Point(11362030, 3211170 ))
2129 Вызывает pts.push_back(Point(11360250, 3220520 ))
2129 Вызывает pts.push_back(Point(11359993, 3221830 ))
2129 Вызывает pts.push_back(Point(11336397, 3278796 ))
2130 Вызывает pts.push_back(Point(11292796, 3322397 ))
2130 Вызывает pts.push_back(Point(11235830, 3345993 ))
2130 Вызывает pts.push_back(Point(11174169, 3345993 ))
2130 Вызывает pts.push_back(Point(11117203, 3322397 ))
2130 Вызывает pts.push_back(Point(11096270, 3305670 ))
2130 Вызывает pts.push_back(Point(11092940, 3302520 ))
2130 Вызывает pts.push_back(Point(10680760, 3302520 ))
2131 Вызывает pts.push_back(Point(10676272, 3302961 ))
2131 Вызывает pts.push_back(Point(10667981, 3306396 ))
2131 Вызывает pts.push_back(Point(10661636, 3312741 ))
2131 Вызывает pts.push_back(Point(10658201, 3321032 ))
2131 Вызывает pts.push_back(Point(10658201, 3330007 ))
2131 Вызывает pts.push_back(Point(10661636, 3338298 ))
2131 Вызывает pts.push_back(Point(10664500, 3341780 ))
2132 Вызывает pts.push_back(Point(11264260, 3941550 ))
2132 Вызывает pts.push_back(Point(15643260, 3941550 ))
2132 Вызывает pts.push_back(Point(15904620, 4202900 ))
2132 Вызывает pts.push_back(Point(15909200, 4203030 ))
2132 Вызывает pts.push_back(Point(15935830, 4206006 ))
2132 Вызывает pts.push_back(Point(15992796, 4229602 ))
2133 Вызывает pts.push_back(Point(16036397, 4273203 ))
2133 Вызывает pts.push_back(Point(16059993, 4330169 ))
2133 Вызывает pts.push_back(Point(16059993, 4391830 ))
2133 Вызывает pts.push_back(Point(16036397, 4448796 ))
2133 Вызывает pts.push_back(Point(15992796, 4492397 ))
2134 Вызывает pts.push_back(Point(15935830, 4515993 ))
2134 Вызывает pts.push_back(Point(15874169, 4515993 ))
2134 Вызывает pts.push_back(Point(15817203, 4492397 ))
2134 Вызывает pts.push_back(Point(15773602, 4448796 ))
2134 Вызывает pts.push_back(Point(15750006, 4391830 ))
2134 Вызывает pts.push_back(Point(15747030, 4365200 ))
2134 Вызывает pts.push_back(Point(15746900, 4360620 ))
2135 Вызывает pts.push_back(Point(15550880, 4164590 ))
2135 Вызывает pts.push_back(Point(14825070, 4164590 ))
2135 Вызывает pts.push_back(Point(14825070, 4247610 ))
2135 Вызывает pts.push_back(Point(14846397, 4273213 ))
2135 Вызывает pts.push_back(Point(14869993, 4330179 ))
2135 Вызывает pts.push_back(Point(14869993, 4391840 ))
2135 Вызывает pts.push_back(Point(14846397, 4448806 ))
2136 Вызывает pts.push_back(Point(14802796, 4492407 ))
2136 Вызывает pts.push_back(Point(14745830, 4516003 ))
2136 Вызывает pts.push_back(Point(14684169, 4516003 ))
2136 Вызывает pts.push_back(Point(14627203, 4492407 ))
2136 Вызывает pts.push_back(Point(14583602, 4448806 ))
2136 Вызывает pts.push_back(Point(14560006, 4391840 ))
2136 Вызывает pts.push_back(Point(14557030, 4365200 ))
2137 Вызывает pts.push_back(Point(14556900, 4360620 ))
2137 Вызывает pts.push_back(Point(14432520, 4236230 ))
2137 Вызывает pts.push_back(Point(13702830, 4236230 ))
2137 Вызывает pts.push_back(Point(13702830, 4352930 ))
2137 Вызывает pts.push_back(Point(13699993, 4391750 ))
2137 Вызывает pts.push_back(Point(13676397, 4448716 ))
2138 Вызывает pts.push_back(Point(13632796, 4492317 ))
2138 Вызывает pts.push_back(Point(13575830, 4515913 ))
2138 Вызывает pts.push_back(Point(13514169, 4515913 ))
2138 Вызывает pts.push_back(Point(13457203, 4492317 ))
2138 Вызывает pts.push_back(Point(13413602, 4448716 ))
2138 Вызывает pts.push_back(Point(13390006, 4391750 ))
2138 Вызывает pts.push_back(Point(13387030, 4365200 ))
2139 Вызывает pts.push_back(Point(13386900, 4360620 ))
2139 Вызывает pts.push_back(Point(13334170, 4307880 ))
2139 Вызывает pts.push_back(Point(12532990, 4307880 ))
2139 Вызывает pts.push_back(Point(12532990, 4357550 ))
2139 Вызывает pts.push_back(Point(12529993, 4391760 ))
2139 Вызывает pts.push_back(Point(12506397, 4448726 ))
2139 Вызывает pts.push_back(Point(12462796, 4492327 ))
2140 Вызывает pts.push_back(Point(12405830, 4515923 ))
2140 Вызывает pts.push_back(Point(12344169, 4515923 ))
2140 Вызывает pts.push_back(Point(12287203, 4492327 ))
2140 Вызывает pts.push_back(Point(12243602, 4448726 ))
2140 Вызывает pts.push_back(Point(12220006, 4391760 ))
2140 Вызывает pts.push_back(Point(12217970, 4378710 ))
2140 Вызывает pts.push_back(Point(12216810, 4368500 ))
2141 Вызывает pts.push_back(Point(11363190, 4368500 ))
2141 Вызывает pts.push_back(Point(11362030, 4378710 ))
2141 Вызывает pts.push_back(Point(11359983, 4391828 ))
2141 Вызывает pts.push_back(Point(11336388, 4448791 ))
2141 Вызывает pts.push_back(Point(11292791, 4492388 ))
2141 Вызывает pts.push_back(Point(11235828, 4515983 ))
2141 Вызывает pts.push_back(Point(11174171, 4515983 ))
2141 Вызывает pts.push_back(Point(11117208, 4492388 ))
2142 Вызывает pts.push_back(Point(11096270, 4475670 ))
2142 Вызывает pts.push_back(Point(11092940, 4472520 ))
2142 Вызывает pts.push_back(Point(11057750, 4472520 ))
2142 Вызывает pts.push_back(Point(11053272, 4472961 ))
2142 Вызывает pts.push_back(Point(11044981, 4476396 ))
2142 Вызывает pts.push_back(Point(11038636, 4482741 ))
2142 Вызывает pts.push_back(Point(11035201, 4491032 ))
2143 Вызывает pts.push_back(Point(11035201, 4500007 ))
2143 Вызывает pts.push_back(Point(11038636, 4508298 ))
2143 Вызывает pts.push_back(Point(11041490, 4511780 ))
2143 Вызывает pts.push_back(Point(11573490, 5043780 ))
2143 Вызывает pts.push_back(Point(15655490, 5043780 ))
2143 Вызывает pts.push_back(Point(15904620, 5292900 ))
2144 Вызывает pts.push_back(Point(15909200, 5293030 ))
2144 Вызывает pts.push_back(Point(15935830, 5296006 ))
2144 Вызывает pts.push_back(Point(15992796, 5319602 ))
2144 Вызывает pts.push_back(Point(16036397, 5363203 ))
2144 Вызывает pts.push_back(Point(16059993, 5420169 ))
2144 Вызывает pts.push_back(Point(16059993, 5481830 ))
2144 Вызывает pts.push_back(Point(16036397, 5538796 ))
2145 Вызывает pts.push_back(Point(15992796, 5582397 ))
2145 Вызывает pts.push_back(Point(15935830, 5605993 ))
2145 Вызывает pts.push_back(Point(15874169, 5605993 ))
2145 Вызывает pts.push_back(Point(15817203, 5582397 ))
2145 Вызывает pts.push_back(Point(15773602, 5538796 ))
2145 Вызывает pts.push_back(Point(15750006, 5481830 ))
2145 Вызывает pts.push_back(Point(15747030, 5455200 ))
2146 Вызывает pts.push_back(Point(15746900, 5450620 ))
2146 Вызывает pts.push_back(Point(15563110, 5266820 ))
2146 Вызывает pts.push_back(Point(14857380, 5266820 ))
2146 Вызывает pts.push_back(Point(14857380, 5382430 ))
2146 Вызывает pts.push_back(Point(14869993, 5420179 ))
2146 Вызывает pts.push_back(Point(14869993, 5481840 ))
2146 Вызывает pts.push_back(Point(14846397, 5538806 ))
2146 Вызывает pts.push_back(Point(14802796, 5582407 ))
2147 Вызывает pts.push_back(Point(14745830, 5606003 ))
2147 Вызывает pts.push_back(Point(14684169, 5606003 ))
2147 Вызывает pts.push_back(Point(14627203, 5582407 ))
2147 Вызывает pts.push_back(Point(14583602, 5538806 ))
2147 Вызывает pts.push_back(Point(14560006, 5481840 ))
2147 Вызывает pts.push_back(Point(14557030, 5455200 ))
2147 Вызывает pts.push_back(Point(14556900, 5450620 ))
2147 Вызывает pts.push_back(Point(14444750, 5338460 ))
2148 Вызывает pts.push_back(Point(13702890, 5338460 ))
2148 Вызывает pts.push_back(Point(13702890, 5364400 ))
2148 Вызывает pts.push_back(Point(13699993, 5401800 ))
2148 Вызывает pts.push_back(Point(13676397, 5458766 ))
2148 Вызывает pts.push_back(Point(13632796, 5502367 ))
2148 Вызывает pts.push_back(Point(13575830, 5525963 ))
2148 Вызывает pts.push_back(Point(13514169, 5525963 ))
2148 Вызывает pts.push_back(Point(13457203, 5502367 ))
2149 Вызывает pts.push_back(Point(13413602, 5458766 ))
2149 Вызывает pts.push_back(Point(13390006, 5401800 ))
2149 Вызывает pts.push_back(Point(13389230, 5397620 ))
2149 Вызывает pts.push_back(Point(13387590, 5388060 ))
2149 Вызывает pts.push_back(Point(12532960, 5388060 ))
2149 Вызывает pts.push_back(Point(12532960, 5446220 ))
2149 Вызывает pts.push_back(Point(12529993, 5481820 ))
2150 Вызывает pts.push_back(Point(12506397, 5538786 ))
2150 Вызывает pts.push_back(Point(12462796, 5582387 ))
2150 Вызывает pts.push_back(Point(12405830, 5605983 ))
2150 Вызывает pts.push_back(Point(12344169, 5605983 ))
2150 Вызывает pts.push_back(Point(12287203, 5582387 ))
2150 Вызывает pts.push_back(Point(12266270, 5565670 ))
2150 Вызывает pts.push_back(Point(12262940, 5562520 ))
2150 Вызывает pts.push_back(Point(11737750, 5562520 ))
2151 Вызывает pts.push_back(Point(11733272, 5562961 ))
2151 Вызывает pts.push_back(Point(11724981, 5566396 ))
2151 Вызывает pts.push_back(Point(11718636, 5572741 ))
2151 Вызывает pts.push_back(Point(11715201, 5581032 ))
2151 Вызывает pts.push_back(Point(11715201, 5590007 ))
2151 Вызывает pts.push_back(Point(11718636, 5598298 ))
2151 Вызывает pts.push_back(Point(11721500, 5601780 ))
2152 Вызывает pts.push_back(Point(12287760, 6168050 ))
2152 Вызывает pts.push_back(Point(15689760, 6168050 ))
2152 Вызывает pts.push_back(Point(15904620, 6382900 ))
2152 Вызывает pts.push_back(Point(15909200, 6383030 ))
2152 Вызывает pts.push_back(Point(15935830, 6386006 ))
2152 Вызывает pts.push_back(Point(15992796, 6409602 ))
2153 Вызывает pts.push_back(Point(16036397, 6453203 ))
2153 Вызывает pts.push_back(Point(16059993, 6510169 ))
2153 Вызывает pts.push_back(Point(16059993, 6571830 ))
2153 Вызывает pts.push_back(Point(16036397, 6628796 ))
2153 Вызывает pts.push_back(Point(15992796, 6672397 ))
2153 Вызывает pts.push_back(Point(15935830, 6695993 ))
2153 Вызывает pts.push_back(Point(15874169, 6695993 ))
2154 Вызывает pts.push_back(Point(15817203, 6672397 ))
2154 Вызывает pts.push_back(Point(15773602, 6628796 ))
2154 Вызывает pts.push_back(Point(15750006, 6571830 ))
2154 Вызывает pts.push_back(Point(15747030, 6545200 ))
2154 Вызывает pts.push_back(Point(15746900, 6540620 ))
2154 Вызывает pts.push_back(Point(15597380, 6391090 ))
2154 Вызывает pts.push_back(Point(14858060, 6391090 ))
2155 Вызывает pts.push_back(Point(14858060, 6473860 ))
2155 Вызывает pts.push_back(Point(14869993, 6510179 ))
2155 Вызывает pts.push_back(Point(14869993, 6571840 ))
2155 Вызывает pts.push_back(Point(14846397, 6628806 ))
2155 Вызывает pts.push_back(Point(14802796, 6672407 ))
2155 Вызывает pts.push_back(Point(14745830, 6696003 ))
2155 Вызывает pts.push_back(Point(14684169, 6696003 ))
2156 Вызывает pts.push_back(Point(14627203, 6672407 ))
2156 Вызывает pts.push_back(Point(14583602, 6628806 ))
2156 Вызывает pts.push_back(Point(14560006, 6571840 ))
2156 Вызывает pts.push_back(Point(14557030, 6545200 ))
2156 Вызывает pts.push_back(Point(14556900, 6540620 ))
2156 Вызывает pts.push_back(Point(14479020, 6462730 ))
2157 Вызывает pts.push_back(Point(13702990, 6462730 ))
2157 Вызывает pts.push_back(Point(13702990, 6537170 ))
2157 Вызывает pts.push_back(Point(13700003, 6571840 ))
2157 Вызывает pts.push_back(Point(13676407, 6628806 ))
2157 Вызывает pts.push_back(Point(13632806, 6672407 ))
2157 Вызывает pts.push_back(Point(13575840, 6696003 ))
2158 Вызывает pts.push_back(Point(13514179, 6696003 ))
2158 Вызывает pts.push_back(Point(13457213, 6672407 ))
2158 Вызывает pts.push_back(Point(13413612, 6628806 ))
2158 Вызывает pts.push_back(Point(13390016, 6571840 ))
2158 Вызывает pts.push_back(Point(13387040, 6545550 ))
2158 Вызывает pts.push_back(Point(13386710, 6534380 ))
2159 Вызывает pts.push_back(Point(12533290, 6534380 ))
2159 Вызывает pts.push_back(Point(12532960, 6545550 ))
2159 Вызывает pts.push_back(Point(12529983, 6571828 ))
2159 Вызывает pts.push_back(Point(12506388, 6628791 ))
2159 Вызывает pts.push_back(Point(12462791, 6672388 ))
2159 Вызывает pts.push_back(Point(12405828, 6695983 ))
2160 Вызывает pts.push_back(Point(12344171, 6695983 ))
2160 Вызывает pts.push_back(Point(12287208, 6672388 ))
2160 Вызывает pts.push_back(Point(12266270, 6655670 ))
2161 Вызывает poly.set(pts.begin(), pts.end())
2162 Вызывает si.insert(poly, 444)
2163 Вызывает result.clear()
2164 Вызывает si.merge(result)
2165 Вызывает si.verify1()
2166 Операция — print(stdcout, si.pmd) << "\n"
2167 Если (!result.empty())
2168   Записывает в psd значение (*(result.begin())).second
2169   Операция — stdcout << psd << "\n"
2170   Объявляет — std::vector<Point> outpts;
2171   Цикл — for(typename polygon_set_data<Unit>::iterator_type itr = psd.begin(); itr != psd.end(); ++itr)
2173     Вызывает outpts.push_back((*itr).first.first)
2174     Вызывает outpts.push_back((*itr).first.second)
2176   Вызывает polygon_sort(outpts.begin(), outpts.end())
2177   Цикл — for(std::size_t i = 0; i < outpts.size(); i+=2)
2178     Если (outpts[i] != outpts[i+1])
2179       Операция — stdcout << "Polygon set not a closed figure\n"
2180       Операция — stdcout << i << "\n"
2181       Операция — stdcout << outpts[i] << " " << outpts[i+1] << "\n"
2182       Возвращает 0
2185   Вызывает polys.clear()
2186   Вызывает psd.get(polys)
2187   Если (polys.size() == 0)
2188     Операция — stdcout << "fail merge 10\n"
2189     Возвращает false
2191   Операция — stdcout << (polys[0]) << "\n"
2193 Цикл — for(unsigned int i = 0; i < 10; ++i)
2194   Операция — stdcout << "random case # " << i << "\n"
2195   Вызывает si.clear()
2196   Вызывает pts.clear()
2197   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2198   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2199   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2200   Объявляет — polygon_data<Unit> poly1;
2201   Вызывает poly1.set(pts.begin(), pts.end())
2202   Операция — stdcout << poly1 << "\n"
2203   Вызывает si.insert(poly1, 444)
2204   Вызывает pts.clear()
2205   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2206   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2207   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2208   Объявляет — polygon_data<Unit> poly2;
2209   Вызывает poly2.set(pts.begin(), pts.end())
2210   Операция — stdcout << poly2 << "\n"
2211   Вызывает si.insert(poly2, 444)
2212   Вызывает result.clear()
2213   Вызывает si.merge(result)
2214   Операция — print(stdcout, si.pmd) << "\n"
2215   Если (!result.empty())
2216     Записывает в psd значение (*(result.begin())).second
2217     Операция — stdcout << psd << "\n"
2218     Вызывает polys.clear()
2219     Вызывает psd.get(polys)
2220     Если (polys.size() == 0)
2221       Вызывает si.clear()
2222       Вызывает si.insert(poly1, 333)
2223       Вызывает result.clear()
2224       Вызывает si.merge(result)
2225       Записывает в psd значение (*(result.begin())).second
2226       Объявляет — std::vector<polygon_data<Unit> > polys1;
2227       Вызывает psd.get(polys1)
2228       Вызывает si.clear()
2229       Вызывает si.insert(poly2, 333)
2230       Вызывает result.clear()
2231       Вызывает si.merge(result)
2232       Записывает в psd значение (*(result.begin())).second
2233       Объявляет — std::vector<polygon_data<Unit> > polys2;
2234       Вызывает psd.get(polys2)
2235       Если (!polys1.empty() || !polys2.empty())
2236         Операция — stdcout << "fail random merge " << i << "\n"
2237         Возвращает false
2241   Если (!polys.empty())
2242     Операция — stdcout << polys.size() << ": " << (polys[0]) << "\n"
2244 Возвращает true
```

<a id="sym-1727599"></a>

## boost::polygon::property_merge::check_rectangle_trio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2248 · function

```
bool boost::polygon::property_merge::check_rectangle_trio(rectangle_data<Unit> rect1,rectangle_data<Unit> rect2,rectangle_data<Unit> rect3,stream_type & stdcout)
```

AST · строки 2248–2315

```
2249 Объявляет — property_merge si;
2250 Объявляет — std::map<std::set<property_type>, polygon_set_data<Unit> > result;
2251 Объявляет — std::vector<polygon_data<Unit> > polys;
2252 Объявляет — property_merge_90<property_type, Unit> si90;
2253 Объявляет — std::map<std::set<property_type>, polygon_90_set_data<Unit> > result90;
2254 Объявляет — std::vector<polygon_data<Unit> > polys90;
2255 Вызывает si.insert(rect1, 111)
2256 Вызывает si90.insert(rect1, 111)
2257 Операция — stdcout << rect1 << "\n"
2258 Вызывает si.insert(rect2, 222)
2259 Вызывает si90.insert(rect2, 222)
2260 Операция — stdcout << rect2 << "\n"
2261 Вызывает si.insert(rect3, 333)
2262 Вызывает si90.insert(rect3, 333)
2263 Операция — stdcout << rect3 << "\n"
2264 Вызывает si.merge(result)
2265 Вызывает si90.merge(result90)
2266 Если (result.size() != result90.size())
2267   Операция — stdcout << "merge failed with size mismatch\n"
2268   Возвращает 0
2270 Объявляет — typename std::map<std::set<property_type>, polygon_90_set_data<Unit> >::iterator itr90 = result90.begin();
2271 Цикл — for(typename std::map<std::set<property_type>, polygon_set_data<Unit> >::iterator itr = result.begin(); itr != result.end(); ++itr)
2273   Цикл — for(typename std::set<property_type>::const_iterator set_itr = (*itr).first.begin(); set_itr != (*itr).first.end(); ++set_itr)
2275     Операция — stdcout << (*set_itr) << " "
2276   Операция — stdcout << ") \n"
2277   Объявляет — polygon_set_data<Unit> psd = (*itr).second;
2278   Объявляет — polygon_90_set_data<Unit> psd90 = (*itr90).second;
2279   Вызывает polys.clear()
2280   Вызывает polys90.clear()
2281   Вызывает psd.get(polys)
2282   Вызывает psd90.get(polys90)
2283   Если (polys.size() != polys90.size())
2284     Операция — stdcout << "merge failed with polygon count mismatch\n"
2285     Операция — stdcout << psd << "\n"
2286     Цикл — for(std::size_t j = 0; j < polys.size(); ++j)
2287       Операция — stdcout << polys[j] << "\n"
2289     Операция — stdcout << "reference\n"
2290     Цикл — for(std::size_t j = 0; j < polys90.size(); ++j)
2291       Операция — stdcout << polys90[j] << "\n"
2293     Возвращает 0
2295   Объявляет — bool failed = false;
2296   Цикл — for(std::size_t j = 0; j < polys.size(); ++j)
2297     Операция — stdcout << polys[j] << "\n"
2298     Операция — stdcout << polys90[j] << "\n"
2299     Ветка препроцессора — #ifdef BOOST_POLYGON_ICC
2300       Операция — #pragma warning (push)
2301       Операция — #pragma warning (disable:1572)
2303     Если (area(polys[j]) != area(polys90[j]))
2304       Ветка препроцессора — #ifdef BOOST_POLYGON_ICC
2305         Операция — #pragma warning (pop)
2307       Операция — stdcout << "merge failed with area mismatch\n"
2308       Записывает в failed значение true
2311   Если (failed)
2311     Возвращает 0
2312   Операция — ++itr90
2314 Возвращает true
```

<a id="sym-1727600"></a>

## boost::polygon::property_merge::test_manhattan_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2318 · function

```
bool boost::polygon::property_merge::test_manhattan_intersection(stream_type & stdcout)
```

AST · строки 2318–2342

```
2319 Объявляет — rectangle_data<Unit> rect1, rect2, rect3;
2320 Вызывает set_points(rect1, (Point(-1, 2)), (Point(1, 4)))
2321 Вызывает set_points(rect2, (Point(-1, 2)), (Point(2, 3)))
2322 Вызывает set_points(rect3, (Point(-3, 0)), (Point(4, 2)))
2323 Если (!check_rectangle_trio(rect1, rect2, rect3, stdcout))
2324   Возвращает false
2326 Цикл — for(unsigned int i = 0; i < 100; ++i)
2327   Объявляет — property_merge si;
2328   Объявляет — std::map<std::set<property_type>, polygon_set_data<Unit> > result;
2329   Объявляет — std::vector<polygon_data<Unit> > polys;
2330   Объявляет — property_merge_90<property_type, Unit> si90;
2331   Объявляет — std::map<std::set<property_type>, polygon_90_set_data<Unit> > result90;
2332   Объявляет — std::vector<polygon_data<Unit> > polys90;
2333   Операция — stdcout << "random case # " << i << "\n"
2334   Вызывает set_points(rect1, (Point(rand()%9-4, rand()%9-4)), (Point(rand()%9-4, rand()%9-4)))
2335   Вызывает set_points(rect2, (Point(rand()%9-4, rand()%9-4)), (Point(rand()%9-4, rand()%9-4)))
2336   Вызывает set_points(rect3, (Point(rand()%9-4, rand()%9-4)), (Point(rand()%9-4, rand()%9-4)))
2337   Если (!check_rectangle_trio(rect1, rect2, rect3, stdcout))
2338     Возвращает false
2341 Возвращает true
```

<a id="sym-1727601"></a>

## boost::polygon::property_merge::test_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2345 · function

```
bool boost::polygon::property_merge::test_intersection(stream_type & stdcout)
```

AST · строки 2345–2489

```
2346 Объявляет — property_merge si;
2347 Объявляет — rectangle_data<Unit> rect;
2348 Вызывает xl(rect, 0)
2349 Вызывает yl(rect, 10)
2350 Вызывает xh(rect, 30)
2351 Вызывает yh(rect, 20)
2352 Вызывает si.insert(rect, 333)
2353 Вызывает xl(rect, 10)
2354 Вызывает yl(rect, 0)
2355 Вызывает xh(rect, 20)
2356 Вызывает yh(rect, 30)
2357 Вызывает si.insert(rect, 444)
2358 Вызывает xl(rect, 15)
2359 Вызывает yl(rect, 0)
2360 Вызывает xh(rect, 25)
2361 Вызывает yh(rect, 30)
2362 Вызывает si.insert(rect, 555)
2363 Объявляет — std::map<std::set<property_type>, polygon_set_data<Unit> > result;
2364 Вызывает si.merge(result)
2365 Операция — print(stdcout, si.pmd) << "\n"
2366 Цикл — for(typename std::map<std::set<property_type>, polygon_set_data<Unit> >::iterator itr = result.begin(); itr != result.end(); ++itr)
2368   Операция — stdcout << "( "
2369   Цикл — for(typename std::set<property_type>::const_iterator set_itr = (*itr).first.begin(); set_itr != (*itr).first.end(); ++set_itr)
2371     Операция — stdcout << (*set_itr) << " "
2372   Операция — stdcout << ") \n"
2373   Объявляет — polygon_set_data<Unit> psd = (*itr).second;
2374   Операция — stdcout << psd << "\n"
2375   Объявляет — std::vector<polygon_data<Unit> > polys;
2376   Вызывает psd.get(polys)
2377   Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2378     Операция — stdcout << polys[i] << "\n"
2381 Объявляет — std::vector<Point> pts;
2382 Объявляет — std::vector<polygon_data<Unit> > polys;
2383 Цикл — for(unsigned int i = 0; i < 10; ++i)
2384   Объявляет — property_merge si2;
2385   Операция — stdcout << "random case # " << i << "\n"
2386   Вызывает si.clear()
2387   Вызывает pts.clear()
2388   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2389   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2390   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2391   Объявляет — polygon_data<Unit> poly1;
2392   Вызывает poly1.set(pts.begin(), pts.end())
2393   Операция — stdcout << poly1 << "\n"
2394   Вызывает si.insert(poly1, 444)
2395   Вызывает si2.insert(poly1, 333)
2396   Вызывает pts.clear()
2397   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2398   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2399   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2400   Объявляет — polygon_data<Unit> poly2;
2401   Вызывает poly2.set(pts.begin(), pts.end())
2402   Операция — stdcout << poly2 << "\n"
2403   Вызывает si.insert(poly2, 444)
2404   Вызывает si2.insert(poly2, 444)
2405   Вызывает pts.clear()
2406   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2407   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2408   Вызывает pts.push_back(Point(rand()%9-4, rand()%9-4))
2409   Объявляет — polygon_data<Unit> poly3;
2410   Вызывает poly3.set(pts.begin(), pts.end())
2411   Операция — stdcout << poly3 << "\n"
2412   Вызывает si.insert(poly3, 444)
2413   Вызывает si2.insert(poly3, 555)
2414   Вызывает result.clear()
2415   Объявляет — std::map<std::set<property_type>, polygon_set_data<Unit> > result2;
2416   Вызывает si.merge(result)
2417   Вызывает si2.merge(result2)
2418   Операция — stdcout << "merged result\n"
2419   Цикл — for(typename std::map<std::set<property_type>, polygon_set_data<Unit> >::iterator itr = result.begin(); itr != result.end(); ++itr)
2421     Операция — stdcout << "( "
2422     Цикл — for(typename std::set<property_type>::const_iterator set_itr = (*itr).first.begin(); set_itr != (*itr).first.end(); ++set_itr)
2424       Операция — stdcout << (*set_itr) << " "
2425     Операция — stdcout << ") \n"
2426     Объявляет — polygon_set_data<Unit> psd = (*itr).second;
2427     Операция — stdcout << psd << "\n"
2428     Объявляет — std::vector<polygon_data<Unit> > polys2;
2429     Вызывает psd.get(polys2)
2430     Цикл — for(std::size_t ii = 0; ii < polys2.size(); ++ii)
2431       Операция — stdcout << polys2[ii] << "\n"
2434   Операция — stdcout << "intersected pmd\n"
2435   Операция — print(stdcout, si2.pmd) << "\n"
2436   Операция — stdcout << "intersected result\n"
2437   Цикл — for(typename std::map<std::set<property_type>, polygon_set_data<Unit> >::iterator itr = result2.begin(); itr != result2.end(); ++itr)
2439     Операция — stdcout << "( "
2440     Цикл — for(typename std::set<property_type>::const_iterator set_itr = (*itr).first.begin(); set_itr != (*itr).first.end(); ++set_itr)
2442       Операция — stdcout << (*set_itr) << " "
2443     Операция — stdcout << ") \n"
2444     Объявляет — polygon_set_data<Unit> psd = (*itr).second;
2445     Операция — stdcout << psd << "\n"
2446     Объявляет — std::vector<polygon_data<Unit> > polys2;
2447     Вызывает psd.get(polys2)
2448     Цикл — for(std::size_t ii = 0; ii < polys2.size(); ++ii)
2449       Операция — stdcout << polys2[ii] << "\n"
2452   Вызывает si.clear()
2453   Цикл — for(typename std::map<std::set<property_type>, polygon_set_data<Unit> >::iterator itr = result2.begin(); itr != result2.end(); ++itr)
2455     Вызывает polys.clear()
2456     Вызывает (*itr).second.get(polys)
2457     Цикл — for(std::size_t j = 0; j < polys.size(); ++j)
2458       Вызывает si.insert(polys[j], 444)
2461   Вызывает result2.clear()
2462   Вызывает si.merge(result2)
2463   Операция — stdcout << "remerged result\n"
2464   Цикл — for(typename std::map<std::set<property_type>, polygon_set_data<Unit> >::iterator itr = result2.begin(); itr != result2.end(); ++itr)
2466     Операция — stdcout << "( "
2467     Цикл — for(typename std::set<property_type>::const_iterator set_itr = (*itr).first.begin(); set_itr != (*itr).first.end(); ++set_itr)
2469       Операция — stdcout << (*set_itr) << " "
2470     Операция — stdcout << ") \n"
2471     Объявляет — polygon_set_data<Unit> psd = (*itr).second;
2472     Операция — stdcout << psd << "\n"
2473     Объявляет — std::vector<polygon_data<Unit> > polys2;
2474     Вызывает psd.get(polys2)
2475     Цикл — for(std::size_t ii = 0; ii < polys2.size(); ++ii)
2476       Операция — stdcout << polys2[ii] << "\n"
2479   Объявляет — std::vector<polygon_data<Unit> > polys2;
2480   Вызывает polys.clear()
2481   Вызывает (*(result.begin())).second.get(polys)
2482   Вызывает (*(result2.begin())).second.get(polys2)
2483   Если (!(polys == polys2))
2484     Операция — stdcout << "failed intersection check # " << i << "\n"
2485     Возвращает false
2488 Возвращает true
```

<a id="sym-1727602"></a>

## boost::polygon::arbitrary_boolean_op::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2524 · function

```
boost::polygon::arbitrary_boolean_op::less_vertex_data::less_vertex_data()
```

AST · строки 2524–2524

```
2524 Инициализирует — : pack_()
2524 Пустое тело функции.
```

<a id="sym-1727603"></a>

## boost::polygon::arbitrary_boolean_op::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2525 · function

```
boost::polygon::arbitrary_boolean_op::less_vertex_data::less_vertex_data(typename scanline_base<Unit>::evalAtXforYPack * pack)
```

AST · строки 2525–2525

```
2525 Инициализирует — : pack_(pack)
2525 Пустое тело функции.
```

<a id="sym-1727604"></a>

## boost::polygon::arbitrary_boolean_op::less_vertex_data::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2526 · function

```
bool boost::polygon::arbitrary_boolean_op::less_vertex_data::operator ()(const vertex_data_type & lvalue,const vertex_data_type & rvalue) const
```

AST · строки 2526–2534

```
2527 Объявляет — less_point lp;
2528 Если (lp(lvalue.first.first, rvalue.first.first))
2528   Возвращает true
2529 Если (lp(rvalue.first.first, lvalue.first.first))
2529   Возвращает false
2530 Объявляет — Unit x = lvalue.first.first.get(HORIZONTAL);
2531 Объявляет — int just_before_ = 0;
2532 Объявляет — less_half_edge lhe(&x, &just_before_, pack_);
2533 Возвращает lhe(lvalue.first, rvalue.first)
```

<a id="sym-1727605"></a>

## boost::polygon::arbitrary_boolean_op::boolean_output_functor::boolean_output_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2540 · function

```
boost::polygon::arbitrary_boolean_op::boolean_output_functor::boolean_output_functor()
```

AST · строки 2540–2540

```
2540 Пустое тело функции.
```

<a id="sym-1727606"></a>

## boost::polygon::arbitrary_boolean_op::boolean_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2541 · function

```
void boost::polygon::arbitrary_boolean_op::boolean_output_functor::operator ()(result_type & result,const half_edge & edge,const key_type & left,const key_type & right)
```

AST · строки 2541–2588

```
2542 Объявляет — typename std::pair<half_edge, int> elem;
2543 Записывает в elem.first значение edge
2544 Записывает в elem.second значение 1
2545 Если (edge.second < edge.first)
2545   Обновляет elem.second операцией *= с -1
2546 Если (scanline_base<Unit>::is_vertical(edge))
2546   Обновляет elem.second операцией *= с -1
2547 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
2548   Операция — #pragma warning (push)
2549   Операция — #pragma warning (disable: 4127)
2551 Если (op_type == 0)
2552   Если (!left.empty() && right.empty())
2553     Вызывает result.insert_clean(elem)
2554   Иначе
2554     Если (!right.empty() && left.empty())
2555       Обновляет elem.second операцией *= с -1
2556       Вызывает result.insert_clean(elem)
2558 Иначе
2558   Если (op_type == 1)
2559     Если (left.size() == 2 && right.size() != 2)
2560       Вызывает result.insert_clean(elem)
2561     Иначе
2561       Если (right.size() == 2 && left.size() != 2)
2562         Обновляет elem.second операцией *= с -1
2563         Вызывает result.insert_clean(elem)
2565   Иначе
2565     Если (op_type == 2)
2566       Если (left.size() == 1 && right.size() != 1)
2567         Вызывает result.insert_clean(elem)
2568       Иначе
2568         Если (right.size() == 1 && left.size() != 1)
2569           Обновляет elem.second операцией *= с -1
2570           Вызывает result.insert_clean(elem)
2572     Иначе
2573       Если (left.size() == 1)
2574         Если ((*(left.begin())) == 0)
2575           Вызывает result.insert_clean(elem)
2578       Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
2579         Операция — #pragma warning (pop)
2581       Если (right.size() == 1)
2582         Если ((*(right.begin())) == 0)
2583           Обновляет elem.second операцией *= с -1
2584           Вызывает result.insert_clean(elem)
```

<a id="sym-1727607"></a>

## boost::polygon::arbitrary_boolean_op::sort_property_merge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2591 · function

```
void boost::polygon::arbitrary_boolean_op::sort_property_merge_data()
```

AST · строки 2591–2594

```
2592 Объявляет — less_vertex_data<vertex_property> lvd(&evalAtXforYPack_);
2593 Вызывает polygon_sort(pmd.begin(), pmd.end(), lvd)
```

<a id="sym-1727608"></a>

## boost::polygon::arbitrary_boolean_op::arbitrary_boolean_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2596 · function

```
boost::polygon::arbitrary_boolean_op::arbitrary_boolean_op()
```

AST · строки 2596–2596

```
2596 Инициализирует — : pmd(), evalAtXforYPack_()
2596 Пустое тело функции.
```

<a id="sym-1727609"></a>

## boost::polygon::arbitrary_boolean_op::arbitrary_boolean_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2597 · function

```
boost::polygon::arbitrary_boolean_op::arbitrary_boolean_op(const arbitrary_boolean_op & pm)
```

AST · строки 2597–2597

```
2597 Инициализирует — : pmd(pm.pmd), evalAtXforYPack_(pm.evalAtXforYPack_)
2597 Пустое тело функции.
```

<a id="sym-1727610"></a>

## boost::polygon::arbitrary_boolean_op::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2598 · function

```
arbitrary_boolean_op & boost::polygon::arbitrary_boolean_op::operator =(const arbitrary_boolean_op & pm)
```

Границы Ctags · строки 2598–2598

```
2598 Записывает в pmd значение pm.pmd
2598 Возвращает *this
```

<a id="sym-1727611"></a>

## boost::polygon::arbitrary_boolean_op::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2607 · function

```
void boost::polygon::arbitrary_boolean_op::execute(result_type & result,iT1 b1,iT1 e1,iT2 b2,iT2 e2,int op)
```

AST · строки 2607–2638

```
2609 Вызывает insert(b1, e1, 0)
2610 Вызывает insert(b2, e2, 1)
2611 Объявляет — property_merge_data tmp_pmd;
2613 Ветка препроцессора — #ifdef BOOST_POLYGON_DEBUG_FILE
2614   Объявляет — std::fstream debug_file;
2615   Вызывает debug_file.open("gtl_debug.txt", std::ios::out)
2616   Вызывает property_merge<Unit, property_type, std::vector<property_type> >::print(debug_file, pmd)
2617   Вызывает debug_file.close()
2619 Если (pmd.empty())
2620   Завершает вызов без значения
2621 Вызывает line_intersection<Unit>::validate_scan(tmp_pmd, pmd.begin(), pmd.end())
2622 Вызывает pmd.swap(tmp_pmd)
2623 Вызывает sort_property_merge_data()
2624 Объявляет — scanline<Unit, property_type, std::vector<property_type> > sl;
2625 Если (op == BOOLEAN_OR)
2626   Объявляет — boolean_output_functor<result_type, std::vector<property_type>, 0> bof;
2627   Вызывает sl.scan(result, bof, pmd.begin(), pmd.end())
2628 Иначе
2628   Если (op == BOOLEAN_AND)
2629     Объявляет — boolean_output_functor<result_type, std::vector<property_type>, 1> bof;
2630     Вызывает sl.scan(result, bof, pmd.begin(), pmd.end())
2631   Иначе
2631     Если (op == BOOLEAN_XOR)
2632       Объявляет — boolean_output_functor<result_type, std::vector<property_type>, 2> bof;
2633       Вызывает sl.scan(result, bof, pmd.begin(), pmd.end())
2634     Иначе
2634       Если (op == BOOLEAN_NOT)
2635         Объявляет — boolean_output_functor<result_type, std::vector<property_type>, 3> bof;
2636         Вызывает sl.scan(result, bof, pmd.begin(), pmd.end())
```

<a id="sym-1727612"></a>

## boost::polygon::arbitrary_boolean_op::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2640 · function

```
void boost::polygon::arbitrary_boolean_op::clear()
```

AST · строки 2640–2640

```
2640 Записывает в *this значение arbitrary_boolean_op()
```

<a id="sym-1727613"></a>

## boost::polygon::arbitrary_boolean_op::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2644 · function

```
void boost::polygon::arbitrary_boolean_op::insert(iT b,iT e,int id)
```

AST · строки 2644–2650

```
2645 Цикл — for(; b != e; ++b)
2647   Вызывает pmd.push_back(vertex_property(half_edge((*b).first.first, (*b).first.second), std::pair<property_type, int>(id, (*b).second)))
```

<a id="sym-1727614"></a>

## boost::polygon::test_arbitrary_boolean_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2655 · function

```
bool boost::polygon::test_arbitrary_boolean_op(stream_type & stdcout)
```

AST · строки 2655–2697

```
2656 Объявляет — polygon_set_data<Unit> psd;
2657 Объявляет — rectangle_data<Unit> rect;
2658 Вызывает set_points(rect, point_data<Unit>(0, 0), point_data<Unit>(10, 10))
2659 Вызывает psd.insert(rect)
2660 Объявляет — polygon_set_data<Unit> psd2;
2661 Вызывает set_points(rect, point_data<Unit>(5, 5), point_data<Unit>(15, 15))
2662 Вызывает psd2.insert(rect)
2663 Объявляет — std::vector<polygon_data<Unit> > pv;
2664 Вызывает pv.clear()
2665 Объявляет — arbitrary_boolean_op<Unit> abo;
2666 Объявляет — polygon_set_data<Unit> psd3;
2667 Вызывает abo.execute(psd3, psd.begin(), psd.end(), psd2.begin(), psd2.end(), arbitrary_boolean_op<Unit>::BOOLEAN_OR)
2668 Вызывает psd3.get(pv)
2669 Цикл — for(std::size_t i = 0; i < pv.size(); ++i)
2670   Операция — stdcout << pv[i] << "\n"
2672 Вызывает pv.clear()
2673 Вызывает abo.clear()
2674 Вызывает psd3.clear()
2675 Вызывает abo.execute(psd3, psd.begin(), psd.end(), psd2.begin(), psd2.end(), arbitrary_boolean_op<Unit>::BOOLEAN_AND)
2676 Вызывает psd3.get(pv)
2677 Цикл — for(std::size_t i = 0; i < pv.size(); ++i)
2678   Операция — stdcout << pv[i] << "\n"
2680 Вызывает pv.clear()
2681 Вызывает abo.clear()
2682 Вызывает psd3.clear()
2683 Вызывает abo.execute(psd3, psd.begin(), psd.end(), psd2.begin(), psd2.end(), arbitrary_boolean_op<Unit>::BOOLEAN_XOR)
2684 Вызывает psd3.get(pv)
2685 Цикл — for(std::size_t i = 0; i < pv.size(); ++i)
2686   Операция — stdcout << pv[i] << "\n"
2688 Вызывает pv.clear()
2689 Вызывает abo.clear()
2690 Вызывает psd3.clear()
2691 Вызывает abo.execute(psd3, psd.begin(), psd.end(), psd2.begin(), psd2.end(), arbitrary_boolean_op<Unit>::BOOLEAN_NOT)
2692 Вызывает psd3.get(pv)
2693 Цикл — for(std::size_t i = 0; i < pv.size(); ++i)
2694   Операция — stdcout << pv[i] << "\n"
2696 Возвращает true
```

<a id="sym-1727615"></a>

## boost::polygon::arbitrary_connectivity_extraction::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2743 · function

```
boost::polygon::arbitrary_connectivity_extraction::less_vertex_data::less_vertex_data()
```

AST · строки 2743–2743

```
2743 Инициализирует — : pack_()
2743 Пустое тело функции.
```

<a id="sym-1727616"></a>

## boost::polygon::arbitrary_connectivity_extraction::less_vertex_data::less_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2744 · function

```
boost::polygon::arbitrary_connectivity_extraction::less_vertex_data::less_vertex_data(typename scanline_base<Unit>::evalAtXforYPack * pack)
```

AST · строки 2744–2744

```
2744 Инициализирует — : pack_(pack)
2744 Пустое тело функции.
```

<a id="sym-1727617"></a>

## boost::polygon::arbitrary_connectivity_extraction::less_vertex_data::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2745 · function

```
bool boost::polygon::arbitrary_connectivity_extraction::less_vertex_data::operator ()(const vertex_data_type & lvalue,const vertex_data_type & rvalue) const
```

AST · строки 2745–2753

```
2746 Объявляет — less_point lp;
2747 Если (lp(lvalue.first.first, rvalue.first.first))
2747   Возвращает true
2748 Если (lp(rvalue.first.first, lvalue.first.first))
2748   Возвращает false
2749 Объявляет — Unit x = lvalue.first.first.get(HORIZONTAL);
2750 Объявляет — int just_before_ = 0;
2751 Объявляет — less_half_edge lhe(&x, &just_before_, pack_);
2752 Возвращает lhe(lvalue.first, rvalue.first)
```

<a id="sym-1727618"></a>

## boost::polygon::arbitrary_connectivity_extraction::process_previous_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2758 · function

```
void boost::polygon::arbitrary_connectivity_extraction::process_previous_x(cT & output)
```

AST · строки 2758–2780

```
2759 Объявляет — std::map<point_data<Unit>, std::set<property_type> >& y_prop_map = output.first.second;
2760 Если (y_prop_map.empty())
2760   Завершает вызов без значения
2761 Объявляет — Unit x = output.first.first;
2762 Цикл — for(typename std::map<point_data<Unit>, std::set<property_type> >::iterator itr = y_prop_map.begin(); itr != y_prop_map.end(); ++itr)
2764   Если ((*itr).first.x() < x)
2765     Вызывает y_prop_map.erase(y_prop_map.begin(), itr)
2766     Переходит к следующей итерации — continue;
2768   Цикл — for(typename std::set<property_type>::iterator inner_itr = itr->second.begin(); inner_itr != itr->second.end(); ++inner_itr)
2770     Объявляет — std::set<property_type>& output_edges = (*(output.second))[*inner_itr];
2771     Объявляет — typename std::set<property_type>::iterator inner_inner_itr = inner_itr;
2772     Операция — ++inner_inner_itr
2773     Цикл — for( ; inner_inner_itr != itr->second.end(); ++inner_inner_itr)
2774       Вызывает output_edges.insert(output_edges.end(), *inner_inner_itr)
2775       Объявляет — std::set<property_type>& output_edges_2 = (*(output.second))[*inner_inner_itr];
2776       Вызывает output_edges_2.insert(output_edges_2.end(), *inner_itr)
```

<a id="sym-1727619"></a>

## boost::polygon::arbitrary_connectivity_extraction::connectivity_extraction_output_functor::connectivity_extraction_output_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2785 · function

```
boost::polygon::arbitrary_connectivity_extraction::connectivity_extraction_output_functor::connectivity_extraction_output_functor()
```

AST · строки 2785–2785

```
2785 Пустое тело функции.
```

<a id="sym-1727620"></a>

## boost::polygon::arbitrary_connectivity_extraction::connectivity_extraction_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2786 · function

```
void boost::polygon::arbitrary_connectivity_extraction::connectivity_extraction_output_functor::operator ()(result_type & result,const half_edge & edge,const key_type & left,const key_type & right)
```

AST · строки 2786–2812

```
2787 Объявляет — Unit& x = result.first.first;
2788 Объявляет — std::map<point_data<Unit>, std::set<property_type> >& y_prop_map = result.first.second;
2789 Объявляет — point_data<Unit> pt = edge.first;
2790 Если (pt.x() != x)
2790   Вызывает process_previous_x(result)
2791 Записывает в x значение pt.x()
2792 Объявляет — std::set<property_type>& output_set = y_prop_map[pt];
2794 Цикл — for(typename key_type::const_iterator itr1 = left.begin(); itr1 != left.end(); ++itr1)
2796   Вызывает output_set.insert(output_set.end(), *itr1)
2798 Цикл — for(typename key_type::const_iterator itr2 = right.begin(); itr2 != right.end(); ++itr2)
2800   Вызывает output_set.insert(output_set.end(), *itr2)
2803 Объявляет — std::set<property_type>& output_set2 = y_prop_map[edge.second];
2804 Цикл — for(typename key_type::const_iterator itr1 = left.begin(); itr1 != left.end(); ++itr1)
2806   Вызывает output_set2.insert(output_set2.end(), *itr1)
2808 Цикл — for(typename key_type::const_iterator itr2 = right.begin(); itr2 != right.end(); ++itr2)
2810   Вызывает output_set2.insert(output_set2.end(), *itr2)
```

<a id="sym-1727621"></a>

## boost::polygon::arbitrary_connectivity_extraction::sort_property_merge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2815 · function

```
void boost::polygon::arbitrary_connectivity_extraction::sort_property_merge_data()
```

AST · строки 2815–2818

```
2816 Объявляет — less_vertex_data<vertex_property> lvd(&evalAtXforYPack_);
2817 Вызывает polygon_sort(pmd.begin(), pmd.end(), lvd)
```

<a id="sym-1727622"></a>

## boost::polygon::arbitrary_connectivity_extraction::arbitrary_connectivity_extraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2820 · function

```
boost::polygon::arbitrary_connectivity_extraction::arbitrary_connectivity_extraction()
```

AST · строки 2820–2820

```
2820 Инициализирует — : pmd(), evalAtXforYPack_()
2820 Пустое тело функции.
```

<a id="sym-1727623"></a>

## boost::polygon::arbitrary_connectivity_extraction::arbitrary_connectivity_extraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2821 · function

```
boost::polygon::arbitrary_connectivity_extraction::arbitrary_connectivity_extraction(const arbitrary_connectivity_extraction & pm)
```

AST · строки 2821–2822

```
2822 Инициализирует — : pmd(pm.pmd), evalAtXforYPack_(pm.evalAtXforYPack_)
2822 Пустое тело функции.
```

<a id="sym-1727624"></a>

## boost::polygon::arbitrary_connectivity_extraction::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2823 · function

```
arbitrary_connectivity_extraction & boost::polygon::arbitrary_connectivity_extraction::operator =(const arbitrary_connectivity_extraction & pm)
```

Границы Ctags · строки 2823–2824

```
2824 Записывает в pmd значение pm.pmd
2824 Возвращает *this
```

<a id="sym-1727625"></a>

## boost::polygon::arbitrary_connectivity_extraction::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2827 · function

```
void boost::polygon::arbitrary_connectivity_extraction::execute(result_type & result)
```

AST · строки 2827–2844

```
2829 Объявляет — property_merge_data tmp_pmd;
2830 Вызывает line_intersection<Unit>::validate_scan(tmp_pmd, pmd.begin(), pmd.end())
2831 Вызывает pmd.swap(tmp_pmd)
2832 Вызывает sort_property_merge_data()
2833 Объявляет — scanline<Unit, property_type, std::vector<property_type> > sl;
2834 Объявляет — std::pair<std::pair<Unit, std::map<point_data<Unit>, std::set<property_type> > >, result_type*> output (std::make_pair(std::make_pair((std::numeric_limits<Unit>::max)(), std::map<point_data<Unit>, std::set<property_type> >()), &result));
2839 Операция — connectivity_extraction_output_functor<std::pair<std::pair<Unit, std::map<point_data<Unit>, std::set<property_type> > >, result_type*>, std::vector<property_type> > ceof
2842 Вызывает sl.scan(output, ceof, pmd.begin(), pmd.end())
2843 Вызывает process_previous_x(output)
```

<a id="sym-1727626"></a>

## boost::polygon::arbitrary_connectivity_extraction::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2846 · function

```
void boost::polygon::arbitrary_connectivity_extraction::clear()
```

AST · строки 2846–2846

```
2846 Записывает в *this значение arbitrary_connectivity_extraction()
```

<a id="sym-1727627"></a>

## boost::polygon::arbitrary_connectivity_extraction::populateTouchSetData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/scan_arbitrary.hpp, строка 2849 · function

```
void boost::polygon::arbitrary_connectivity_extraction::populateTouchSetData(iT begin,iT end,property_type property)
```

AST · строки 2849–2855

```
2851 Цикл — for( ; begin != end; ++begin)
2852   Вызывает pmd.push_back(vertex_property(half_edge((*begin).first.first, (*begin).first.second), std::pair<property_type, int>(property, (*begin).second)))
```

<a id="sym-1727628"></a>

## boost::polygon::detail::ulp_comparison::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 46 · function

```
Result boost::polygon::detail::ulp_comparison::operator ()(fpt64 a,fpt64 b,unsigned int maxUlps) const
```

AST · строки 46–68

```
47 Объявляет — uint64 ll_a, ll_b;
50 Вызывает std::memcpy(&ll_a, &a, sizeof(fpt64))
51 Вызывает std::memcpy(&ll_b, &b, sizeof(fpt64))
57 Если (ll_a < 0x8000000000000000ULL)
58   Записывает в ll_a значение 0x8000000000000000ULL - ll_a
59 Если (ll_b < 0x8000000000000000ULL)
60   Записывает в ll_b значение 0x8000000000000000ULL - ll_b
65 Если (ll_a > ll_b)
66   Возвращает (ll_a - ll_b <= maxUlps) ? EQUAL : LESS
67 Возвращает (ll_b - ll_a <= maxUlps) ? EQUAL : MORE
```

<a id="sym-1727629"></a>

## boost::polygon::detail::extended_exponent_fpt::extended_exponent_fpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 92 · function

```
boost::polygon::detail::extended_exponent_fpt::extended_exponent_fpt(fpt_type val)
```

AST · строки 92–94

```
93 Записывает в val_ значение std::frexp(val, &exp_)
```

<a id="sym-1727630"></a>

## boost::polygon::detail::extended_exponent_fpt::extended_exponent_fpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 96 · function

```
boost::polygon::detail::extended_exponent_fpt::extended_exponent_fpt(fpt_type val,exp_type exp)
```

AST · строки 96–99

```
97 Записывает в val_ значение std::frexp(val, &exp_)
98 Обновляет exp_ операцией += с exp
```

<a id="sym-1727631"></a>

## boost::polygon::detail::extended_exponent_fpt::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 101 · function

```
bool boost::polygon::detail::extended_exponent_fpt::is_pos() const
```

Результат определяет оператор > для левого операнда val_ и правого операнда 0.

AST · строки 101–103

```
102 Возвращает val_ > 0
```

<a id="sym-1727632"></a>

## boost::polygon::detail::extended_exponent_fpt::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 105 · function

```
bool boost::polygon::detail::extended_exponent_fpt::is_neg() const
```

Результат определяет оператор < для левого операнда val_ и правого операнда 0.

AST · строки 105–107

```
106 Возвращает val_ < 0
```

<a id="sym-1727633"></a>

## boost::polygon::detail::extended_exponent_fpt::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 109 · function

```
bool boost::polygon::detail::extended_exponent_fpt::is_zero() const
```

Результат определяет оператор == для левого операнда val_ и правого операнда 0.

AST · строки 109–111

```
110 Возвращает val_ == 0
```

<a id="sym-1727634"></a>

## boost::polygon::detail::extended_exponent_fpt::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 113 · function

```
extended_exponent_fpt boost::polygon::detail::extended_exponent_fpt::operator -() const
```

Возвращает результат extended_exponent_fpt с аргументами -val_, exp_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает extended_exponent_fpt(-val_, exp_)
```

<a id="sym-1727635"></a>

## boost::polygon::detail::extended_exponent_fpt::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 117 · function

```
extended_exponent_fpt boost::polygon::detail::extended_exponent_fpt::operator +(const extended_exponent_fpt & that) const
```

AST · строки 117–135

```
118 Если (this->val_ == 0.0 || that.exp_ > this->exp_ + _traits::MAX_SIGNIFICANT_EXP_DIF)
120   Возвращает that
122 Если (that.val_ == 0.0 || this->exp_ > that.exp_ + _traits::MAX_SIGNIFICANT_EXP_DIF)
124   Возвращает *this
126 Если (this->exp_ >= that.exp_)
127   Объявляет — exp_type exp_dif = this->exp_ - that.exp_;
128   Объявляет — fpt_type val = std::ldexp(this->val_, exp_dif) + that.val_;
129   Возвращает extended_exponent_fpt(val, that.exp_)
130 Иначе
131   Объявляет — exp_type exp_dif = that.exp_ - this->exp_;
132   Объявляет — fpt_type val = std::ldexp(that.val_, exp_dif) + this->val_;
133   Возвращает extended_exponent_fpt(val, this->exp_)
```

<a id="sym-1727636"></a>

## boost::polygon::detail::extended_exponent_fpt::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 137 · function

```
extended_exponent_fpt boost::polygon::detail::extended_exponent_fpt::operator -(const extended_exponent_fpt & that) const
```

AST · строки 137–155

```
138 Если (this->val_ == 0.0 || that.exp_ > this->exp_ + _traits::MAX_SIGNIFICANT_EXP_DIF)
140   Возвращает extended_exponent_fpt(-that.val_, that.exp_)
142 Если (that.val_ == 0.0 || this->exp_ > that.exp_ + _traits::MAX_SIGNIFICANT_EXP_DIF)
144   Возвращает *this
146 Если (this->exp_ >= that.exp_)
147   Объявляет — exp_type exp_dif = this->exp_ - that.exp_;
148   Объявляет — fpt_type val = std::ldexp(this->val_, exp_dif) - that.val_;
149   Возвращает extended_exponent_fpt(val, that.exp_)
150 Иначе
151   Объявляет — exp_type exp_dif = that.exp_ - this->exp_;
152   Объявляет — fpt_type val = std::ldexp(-that.val_, exp_dif) + this->val_;
153   Возвращает extended_exponent_fpt(val, this->exp_)
```

<a id="sym-1727637"></a>

## boost::polygon::detail::extended_exponent_fpt::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 157 · function

```
extended_exponent_fpt boost::polygon::detail::extended_exponent_fpt::operator *(const extended_exponent_fpt & that) const
```

AST · строки 157–161

```
158 Объявляет — fpt_type val = this->val_ * that.val_;
159 Объявляет — exp_type exp = this->exp_ + that.exp_;
160 Возвращает extended_exponent_fpt(val, exp)
```

<a id="sym-1727638"></a>

## boost::polygon::detail::extended_exponent_fpt::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 163 · function

```
extended_exponent_fpt boost::polygon::detail::extended_exponent_fpt::operator /(const extended_exponent_fpt & that) const
```

AST · строки 163–167

```
164 Объявляет — fpt_type val = this->val_ / that.val_;
165 Объявляет — exp_type exp = this->exp_ - that.exp_;
166 Возвращает extended_exponent_fpt(val, exp)
```

<a id="sym-1727639"></a>

## boost::polygon::detail::extended_exponent_fpt::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 169 · function

```
extended_exponent_fpt & boost::polygon::detail::extended_exponent_fpt::operator +=(const extended_exponent_fpt & that)
```

Границы Ctags · строки 169–171

```
170 Возвращает *this = *this + that
```

<a id="sym-1727640"></a>

## boost::polygon::detail::extended_exponent_fpt::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 173 · function

```
extended_exponent_fpt & boost::polygon::detail::extended_exponent_fpt::operator -=(const extended_exponent_fpt & that)
```

Границы Ctags · строки 173–175

```
174 Возвращает *this = *this - that
```

<a id="sym-1727641"></a>

## boost::polygon::detail::extended_exponent_fpt::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 177 · function

```
extended_exponent_fpt & boost::polygon::detail::extended_exponent_fpt::operator *=(const extended_exponent_fpt & that)
```

Границы Ctags · строки 177–179

```
178 Возвращает *this = *this * that
```

<a id="sym-1727642"></a>

## boost::polygon::detail::extended_exponent_fpt::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 181 · function

```
extended_exponent_fpt & boost::polygon::detail::extended_exponent_fpt::operator /=(const extended_exponent_fpt & that)
```

Границы Ctags · строки 181–183

```
182 Возвращает *this = *this / that
```

<a id="sym-1727643"></a>

## boost::polygon::detail::extended_exponent_fpt::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 185 · function

```
extended_exponent_fpt boost::polygon::detail::extended_exponent_fpt::sqrt() const
```

AST · строки 185–193

```
186 Объявляет — fpt_type val = val_;
187 Объявляет — exp_type exp = exp_;
188 Если (exp & 1)
189   Обновляет val операцией *= с 2.0
190   Операция — --exp
192 Возвращает extended_exponent_fpt(std::sqrt(val), exp >> 1)
```

<a id="sym-1727644"></a>

## boost::polygon::detail::extended_exponent_fpt::d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 195 · function

```
fpt_type boost::polygon::detail::extended_exponent_fpt::d() const
```

Возвращает результат std::ldexp с аргументами val_, exp_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает std::ldexp(val_, exp_)
```

<a id="sym-1727645"></a>

## boost::polygon::detail::get_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 206 · function

```
extended_exponent_fpt<_fpt> boost::polygon::detail::get_sqrt(const extended_exponent_fpt<_fpt> & that)
```

Возвращает результат that.sqrt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает that.sqrt()
```

<a id="sym-1727646"></a>

## boost::polygon::detail::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 211 · function

```
bool boost::polygon::detail::is_pos(const extended_exponent_fpt<_fpt> & that)
```

Возвращает результат that.is_pos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает that.is_pos()
```

<a id="sym-1727647"></a>

## boost::polygon::detail::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 216 · function

```
bool boost::polygon::detail::is_neg(const extended_exponent_fpt<_fpt> & that)
```

Возвращает результат that.is_neg без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает that.is_neg()
```

<a id="sym-1727648"></a>

## boost::polygon::detail::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 221 · function

```
bool boost::polygon::detail::is_zero(const extended_exponent_fpt<_fpt> & that)
```

Возвращает результат that.is_zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает that.is_zero()
```

<a id="sym-1727649"></a>

## boost::polygon::detail::extended_int::extended_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 230 · function

```
boost::polygon::detail::extended_int::extended_int()
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-1727650"></a>

## boost::polygon::detail::extended_int::extended_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 232 · function

```
boost::polygon::detail::extended_int::extended_int(int32 that)
```

AST · строки 232–242

```
233 Если (that > 0)
234   Записывает в this->chunks_[0] значение that
235   Записывает в this->count_ значение 1
236 Иначе
236   Если (that < 0)
237     Записывает в this->chunks_[0] значение -that
238     Записывает в this->count_ значение -1
239   Иначе
240     Записывает в this->count_ значение 0
```

<a id="sym-1727651"></a>

## boost::polygon::detail::extended_int::extended_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 244 · function

```
boost::polygon::detail::extended_int::extended_int(int64 that)
```

AST · строки 244–257

```
245 Если (that > 0)
246   Записывает в this->chunks_[0] значение static_cast<uint32>(that)
247   Записывает в this->chunks_[1] значение that >> 32
248   Записывает в this->count_ значение this->chunks_[1] ? 2 : 1
249 Иначе
249   Если (that < 0)
250     Записывает в that значение -that
251     Записывает в this->chunks_[0] значение static_cast<uint32>(that)
252     Записывает в this->chunks_[1] значение that >> 32
253     Записывает в this->count_ значение this->chunks_[1] ? -2 : -1
254   Иначе
255     Записывает в this->count_ значение 0
```

<a id="sym-1727652"></a>

## boost::polygon::detail::extended_int::extended_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 259 · function

```
boost::polygon::detail::extended_int::extended_int(const std::vector<uint32> & chunks,bool plus=true)
```

AST · строки 259–265

```
260 Записывает в this->count_ значение static_cast<int32>((std::min)(N, chunks.size()))
261 Цикл — for (int i = 0; i < this->count_; ++i)
262   Записывает в this->chunks_[i] значение chunks[chunks.size() - i - 1]
263 Если (!plus)
264   Записывает в this->count_ значение -this->count_
```

<a id="sym-1727653"></a>

## boost::polygon::detail::extended_int::extended_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 268 · function

```
boost::polygon::detail::extended_int::extended_int(const extended_int<M> & that)
```

AST · строки 268–271

```
269 Записывает в this->count_ значение that.count()
270 Вызывает std::memcpy(this->chunks_, that.chunks(), that.size() * sizeof(uint32))
```

<a id="sym-1727654"></a>

## boost::polygon::detail::extended_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 273 · function

```
extended_int & boost::polygon::detail::extended_int::operator =(int32 that)
```

Границы Ctags · строки 273–284

```
274 Если (that > 0)
275   Записывает в this->chunks_[0] значение that
276   Записывает в this->count_ значение 1
277 Иначе
277   Если (that < 0)
278     Записывает в this->chunks_[0] значение -that
279     Записывает в this->count_ значение -1
280   Иначе
281     Записывает в this->count_ значение 0
283 Возвращает *this
```

<a id="sym-1727655"></a>

## boost::polygon::detail::extended_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 286 · function

```
extended_int & boost::polygon::detail::extended_int::operator =(int64 that)
```

Границы Ctags · строки 286–300

```
287 Если (that > 0)
288   Записывает в this->chunks_[0] значение static_cast<uint32>(that)
289   Записывает в this->chunks_[1] значение that >> 32
290   Записывает в this->count_ значение this->chunks_[1] ? 2 : 1
291 Иначе
291   Если (that < 0)
292     Записывает в that значение -that
293     Записывает в this->chunks_[0] значение static_cast<uint32>(that)
294     Записывает в this->chunks_[1] значение that >> 32
295     Записывает в this->count_ значение this->chunks_[1] ? -2 : -1
296   Иначе
297     Записывает в this->count_ значение 0
299 Возвращает *this
```

<a id="sym-1727656"></a>

## boost::polygon::detail::extended_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 303 · function

```
extended_int & boost::polygon::detail::extended_int::operator =(const extended_int<M> & that)
```

Границы Ctags · строки 303–307

```
304 Записывает в this->count_ значение that.count()
305 Вызывает std::memcpy(this->chunks_, that.chunks(), that.size() * sizeof(uint32))
306 Возвращает *this
```

<a id="sym-1727657"></a>

## boost::polygon::detail::extended_int::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 309 · function

```
bool boost::polygon::detail::extended_int::is_pos() const
```

Результат определяет оператор > для левого операнда this->count_ и правого операнда 0.

AST · строки 309–311

```
310 Возвращает this->count_ > 0
```

<a id="sym-1727658"></a>

## boost::polygon::detail::extended_int::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 313 · function

```
bool boost::polygon::detail::extended_int::is_neg() const
```

Результат определяет оператор < для левого операнда this->count_ и правого операнда 0.

AST · строки 313–315

```
314 Возвращает this->count_ < 0
```

<a id="sym-1727659"></a>

## boost::polygon::detail::extended_int::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 317 · function

```
bool boost::polygon::detail::extended_int::is_zero() const
```

Результат определяет оператор == для левого операнда this->count_ и правого операнда 0.

AST · строки 317–319

```
318 Возвращает this->count_ == 0
```

<a id="sym-1727660"></a>

## boost::polygon::detail::extended_int::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 321 · function

```
bool boost::polygon::detail::extended_int::operator ==(const extended_int & that) const
```

AST · строки 321–328

```
322 Если (this->count_ != that.count())
323   Возвращает false
324 Цикл — for (std::size_t i = 0; i < this->size(); ++i)
325   Если (this->chunks_[i] != that.chunks()[i])
326     Возвращает false
327 Возвращает true
```

<a id="sym-1727661"></a>

## boost::polygon::detail::extended_int::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 330 · function

```
bool boost::polygon::detail::extended_int::operator !=(const extended_int & that) const
```

AST · строки 330–332

```
331 Возвращает !(*this == that)
```

<a id="sym-1727662"></a>

## boost::polygon::detail::extended_int::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 334 · function

```
bool boost::polygon::detail::extended_int::operator <(const extended_int & that) const
```

AST · строки 334–346

```
335 Если (this->count_ != that.count())
336   Возвращает this->count_ < that.count()
337 Объявляет — std::size_t i = this->size();
338 Если (!i)
339   Возвращает false
340 Тело цикла — do
341   Операция — --i
342   Если (this->chunks_[i] != that.chunks()[i])
343     Возвращает (this->chunks_[i] < that.chunks()[i]) ^ (this->count_ < 0)
340 Условие продолжения — (i)
345 Возвращает false
```

<a id="sym-1727663"></a>

## boost::polygon::detail::extended_int::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 348 · function

```
bool boost::polygon::detail::extended_int::operator >(const extended_int & that) const
```

AST · строки 348–350

```
349 Возвращает that < *this
```

<a id="sym-1727664"></a>

## boost::polygon::detail::extended_int::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 352 · function

```
bool boost::polygon::detail::extended_int::operator <=(const extended_int & that) const
```

AST · строки 352–354

```
353 Возвращает !(that < *this)
```

<a id="sym-1727665"></a>

## boost::polygon::detail::extended_int::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 356 · function

```
bool boost::polygon::detail::extended_int::operator >=(const extended_int & that) const
```

AST · строки 356–358

```
357 Возвращает !(*this < that)
```

<a id="sym-1727666"></a>

## boost::polygon::detail::extended_int::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 360 · function

```
extended_int boost::polygon::detail::extended_int::operator -() const
```

AST · строки 360–364

```
361 Объявляет — extended_int ret_val = *this;
362 Вызывает ret_val.neg()
363 Возвращает ret_val
```

<a id="sym-1727667"></a>

## boost::polygon::detail::extended_int::neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 366 · function

```
void boost::polygon::detail::extended_int::neg()
```

AST · строки 366–368

```
367 Записывает в this->count_ значение -this->count_
```

<a id="sym-1727668"></a>

## boost::polygon::detail::extended_int::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 370 · function

```
extended_int boost::polygon::detail::extended_int::operator +(const extended_int & that) const
```

AST · строки 370–374

```
371 Объявляет — extended_int ret_val;
372 Вызывает ret_val.add(*this, that)
373 Возвращает ret_val
```

<a id="sym-1727669"></a>

## boost::polygon::detail::extended_int::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 376 · function

```
void boost::polygon::detail::extended_int::add(const extended_int & e1,const extended_int & e2)
```

AST · строки 376–392

```
377 Если (!e1.count())
378   Записывает в *this значение e2
379   Завершает вызов без значения
381 Если (!e2.count())
382   Записывает в *this значение e1
383   Завершает вызов без значения
385 Если ((e1.count() > 0) ^ (e2.count() > 0))
386   Вызывает dif(e1.chunks(), e1.size(), e2.chunks(), e2.size())
387 Иначе
388   Вызывает add(e1.chunks(), e1.size(), e2.chunks(), e2.size())
390 Если (e1.count() < 0)
391   Записывает в this->count_ значение -this->count_
```

<a id="sym-1727670"></a>

## boost::polygon::detail::extended_int::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 394 · function

```
extended_int boost::polygon::detail::extended_int::operator -(const extended_int & that) const
```

AST · строки 394–398

```
395 Объявляет — extended_int ret_val;
396 Вызывает ret_val.dif(*this, that)
397 Возвращает ret_val
```

<a id="sym-1727671"></a>

## boost::polygon::detail::extended_int::dif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 400 · function

```
void boost::polygon::detail::extended_int::dif(const extended_int & e1,const extended_int & e2)
```

AST · строки 400–417

```
401 Если (!e1.count())
402   Записывает в *this значение e2
403   Записывает в this->count_ значение -this->count_
404   Завершает вызов без значения
406 Если (!e2.count())
407   Записывает в *this значение e1
408   Завершает вызов без значения
410 Если ((e1.count() > 0) ^ (e2.count() > 0))
411   Вызывает add(e1.chunks(), e1.size(), e2.chunks(), e2.size())
412 Иначе
413   Вызывает dif(e1.chunks(), e1.size(), e2.chunks(), e2.size())
415 Если (e1.count() < 0)
416   Записывает в this->count_ значение -this->count_
```

<a id="sym-1727672"></a>

## boost::polygon::detail::extended_int::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 419 · function

```
extended_int boost::polygon::detail::extended_int::operator *(int32 that) const
```

AST · строки 419–422

```
420 Объявляет — extended_int temp(that);
421 Возвращает (*this) * temp
```

<a id="sym-1727673"></a>

## boost::polygon::detail::extended_int::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 424 · function

```
extended_int boost::polygon::detail::extended_int::operator *(int64 that) const
```

AST · строки 424–427

```
425 Объявляет — extended_int temp(that);
426 Возвращает (*this) * temp
```

<a id="sym-1727674"></a>

## boost::polygon::detail::extended_int::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 429 · function

```
extended_int boost::polygon::detail::extended_int::operator *(const extended_int & that) const
```

AST · строки 429–433

```
430 Объявляет — extended_int ret_val;
431 Вызывает ret_val.mul(*this, that)
432 Возвращает ret_val
```

<a id="sym-1727675"></a>

## boost::polygon::detail::extended_int::mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 435 · function

```
void boost::polygon::detail::extended_int::mul(const extended_int & e1,const extended_int & e2)
```

AST · строки 435–443

```
436 Если (!e1.count() || !e2.count())
437   Записывает в this->count_ значение 0
438   Завершает вызов без значения
440 Вызывает mul(e1.chunks(), e1.size(), e2.chunks(), e2.size())
441 Если ((e1.count() > 0) ^ (e2.count() > 0))
442   Записывает в this->count_ значение -this->count_
```

<a id="sym-1727676"></a>

## boost::polygon::detail::extended_int::chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 445 · function

```
const uint32 * boost::polygon::detail::extended_int::chunks() const
```

AST · строки 445–447

```
446 Возвращает chunks_
```

<a id="sym-1727677"></a>

## boost::polygon::detail::extended_int::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 449 · function

```
int32 boost::polygon::detail::extended_int::count() const
```

AST · строки 449–451

```
450 Возвращает count_
```

<a id="sym-1727678"></a>

## boost::polygon::detail::extended_int::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 453 · function

```
std::size_t boost::polygon::detail::extended_int::size() const
```

AST · строки 453–455

```
454 Возвращает (std::abs)(count_)
```

<a id="sym-1727679"></a>

## boost::polygon::detail::extended_int::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 457 · function

```
std::pair<fpt64,int> boost::polygon::detail::extended_int::p() const
```

AST · строки 457–480

```
458 Объявляет — std::pair<fpt64, int> ret_val(0, 0);
459 Объявляет — std::size_t sz = this->size();
460 Если (!sz)
461   Возвращает ret_val
462 Иначе
463   Если (sz == 1)
464     Записывает в ret_val.first значение static_cast<fpt64>(this->chunks_[0])
465   Иначе
465     Если (sz == 2)
466       Записывает в ret_val.first значение static_cast<fpt64>(this->chunks_[1]) * static_cast<fpt64>(0x100000000LL) + static_cast<fpt64>(this->chunks_[0])
469     Иначе
470       Цикл — for (std::size_t i = 1; i <= 3; ++i)
471         Обновляет ret_val.first операцией *= с static_cast<fpt64>(0x100000000LL)
472         Обновляет ret_val.first операцией += с static_cast<fpt64>(this->chunks_[sz - i])
474       Записывает в ret_val.second значение static_cast<int>((sz - 3) << 5)
477 Если (this->count_ < 0)
478   Записывает в ret_val.first значение -ret_val.first
479 Возвращает ret_val
```

<a id="sym-1727680"></a>

## boost::polygon::detail::extended_int::d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 482 · function

```
fpt64 boost::polygon::detail::extended_int::d() const
```

AST · строки 482–485

```
483 Объявляет — std::pair<fpt64, int> p = this->p();
484 Возвращает std::ldexp(p.first, p.second)
```

<a id="sym-1727681"></a>

## boost::polygon::detail::extended_int::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 488 · function

```
void boost::polygon::detail::extended_int::add(const uint32 * c1,std::size_t sz1,const uint32 * c2,std::size_t sz2)
```

AST · строки 488–510

```
490 Если (sz1 < sz2)
491   Вызывает add(c2, sz2, c1, sz1)
492   Завершает вызов без значения
494 Записывает в this->count_ значение static_cast<int32>(sz1)
495 Объявляет — uint64 temp = 0;
496 Цикл — for (std::size_t i = 0; i < sz2; ++i)
497   Обновляет temp операцией += с static_cast<uint64>(c1[i]) + static_cast<uint64>(c2[i])
498   Записывает в this->chunks_[i] значение static_cast<uint32>(temp)
499   Обновляет temp операцией >>= с 32
501 Цикл — for (std::size_t i = sz2; i < sz1; ++i)
502   Обновляет temp операцией += с static_cast<uint64>(c1[i])
503   Записывает в this->chunks_[i] значение static_cast<uint32>(temp)
504   Обновляет temp операцией >>= с 32
506 Если (temp && (this->count_ != N))
507   Записывает в this->chunks_[this->count_] значение static_cast<uint32>(temp)
508   Операция — ++this->count_
```

<a id="sym-1727682"></a>

## boost::polygon::detail::extended_int::dif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 512 · function

```
void boost::polygon::detail::extended_int::dif(const uint32 * c1,std::size_t sz1,const uint32 * c2,std::size_t sz2,bool rec=false)
```

AST · строки 512–550

```
515 Если (sz1 < sz2)
516   Вызывает dif(c2, sz2, c1, sz1, true)
517   Записывает в this->count_ значение -this->count_
518   Завершает вызов без значения
519 Иначе
519   Если ((sz1 == sz2) && !rec)
520     Тело цикла — do
521       Операция — --sz1
522       Если (c1[sz1] < c2[sz1])
523         Операция — ++sz1
524         Вызывает dif(c2, sz1, c1, sz1, true)
525         Записывает в this->count_ значение -this->count_
526         Завершает вызов без значения
527       Иначе
527         Если (c1[sz1] > c2[sz1])
528           Операция — ++sz1
529           Выходит из ближайшего цикла или switch — break;
520     Условие продолжения — (sz1)
532     Если (!sz1)
533       Записывает в this->count_ значение 0
534       Завершает вызов без значения
536     Записывает в sz2 значение sz1
538 Записывает в this->count_ значение static_cast<int32>(sz1-1)
539 Объявляет — bool flag = false;
540 Цикл — for (std::size_t i = 0; i < sz2; ++i)
541   Записывает в this->chunks_[i] значение c1[i] - c2[i] - (flag?1:0)
542   Записывает в flag значение (c1[i] < c2[i]) || ((c1[i] == c2[i]) && flag)
544 Цикл — for (std::size_t i = sz2; i < sz1; ++i)
545   Записывает в this->chunks_[i] значение c1[i] - (flag?1:0)
546   Записывает в flag значение !c1[i] && flag
548 Если (this->chunks_[this->count_])
549   Операция — ++this->count_
```

<a id="sym-1727683"></a>

## boost::polygon::detail::extended_int::mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 552 · function

```
void boost::polygon::detail::extended_int::mul(const uint32 * c1,std::size_t sz1,const uint32 * c2,std::size_t sz2)
```

AST · строки 552–576

```
554 Объявляет — uint64 cur = 0, nxt, tmp;
555 Записывает в this->count_ значение static_cast<int32>((std::min)(N, sz1 + sz2 - 1))
556 Цикл — for (std::size_t shift = 0; shift < static_cast<std::size_t>(this->count_); ++shift)
558   Записывает в nxt значение 0
559   Цикл — for (std::size_t first = 0; first <= shift; ++first)
560     Если (first >= sz1)
561       Выходит из ближайшего цикла или switch — break;
562     Объявляет — std::size_t second = shift - first;
563     Если (second >= sz2)
564       Переходит к следующей итерации — continue;
565     Записывает в tmp значение static_cast<uint64>(c1[first]) * static_cast<uint64>(c2[second])
566     Обновляет cur операцией += с static_cast<uint32>(tmp)
567     Обновляет nxt операцией += с tmp >> 32
569   Записывает в this->chunks_[shift] значение static_cast<uint32>(cur)
570   Записывает в cur значение nxt + (cur >> 32)
572 Если (cur && (this->count_ != N))
573   Записывает в this->chunks_[this->count_] значение static_cast<uint32>(cur)
574   Операция — ++this->count_
```

<a id="sym-1727684"></a>

## boost::polygon::detail::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 583 · function

```
bool boost::polygon::detail::is_pos(const extended_int<N> & that)
```

AST · строки 583–585

```
584 Возвращает that.count() > 0
```

<a id="sym-1727685"></a>

## boost::polygon::detail::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 588 · function

```
bool boost::polygon::detail::is_neg(const extended_int<N> & that)
```

AST · строки 588–590

```
589 Возвращает that.count() < 0
```

<a id="sym-1727686"></a>

## boost::polygon::detail::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 593 · function

```
bool boost::polygon::detail::is_zero(const extended_int<N> & that)
```

AST · строки 593–595

```
594 Возвращает !that.count()
```

<a id="sym-1727687"></a>

## boost::polygon::detail::type_converter_fpt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 599 · function

```
fpt64 boost::polygon::detail::type_converter_fpt::operator ()(const T & that) const
```

AST · строки 599–601

```
600 Возвращает static_cast<fpt64>(that)
```

<a id="sym-1727688"></a>

## boost::polygon::detail::type_converter_fpt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 604 · function

```
fpt64 boost::polygon::detail::type_converter_fpt::operator ()(const extended_int<N> & that) const
```

Возвращает результат that.d без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–606

```
605 Возвращает that.d()
```

<a id="sym-1727689"></a>

## boost::polygon::detail::type_converter_fpt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 608 · function

```
fpt64 boost::polygon::detail::type_converter_fpt::operator ()(const extended_exponent_fpt<fpt64> & that) const
```

Возвращает результат that.d без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–610

```
609 Возвращает that.d()
```

<a id="sym-1727690"></a>

## boost::polygon::detail::type_converter_efpt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_ctypes.hpp, строка 615 · function

```
extended_exponent_fpt<fpt64> boost::polygon::detail::type_converter_efpt::operator ()(const extended_int<N> & that) const
```

AST · строки 615–618

```
616 Объявляет — std::pair<fpt64, int> p = that.p();
617 Возвращает extended_exponent_fpt<fpt64>(p.first, p.second)
```

<a id="sym-1727691"></a>

## boost::polygon::detail::voronoi_predicates::is_vertical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 42 · function

```
bool boost::polygon::detail::voronoi_predicates::is_vertical(const Point & point1,const Point & point2)
```

AST · строки 42–44

```
43 Возвращает point1.x() == point2.x()
```

<a id="sym-1727692"></a>

## boost::polygon::detail::voronoi_predicates::is_vertical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 47 · function

```
bool boost::polygon::detail::voronoi_predicates::is_vertical(const Site & site)
```

AST · строки 47–49

```
48 Возвращает is_vertical(site.point0(), site.point1())
```

<a id="sym-1727693"></a>

## boost::polygon::detail::voronoi_predicates::robust_cross_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 54 · function

```
fpt_type boost::polygon::detail::voronoi_predicates::robust_cross_product(int_x2_type a1_,int_x2_type b1_,int_x2_type a2_,int_x2_type b2_)
```

AST · строки 54–78

```
58 Объявляет — static to_fpt_converter to_fpt;
59 Объявляет — uint_x2_type a1 = static_cast<uint_x2_type>(is_neg(a1_) ? -a1_ : a1_);
60 Объявляет — uint_x2_type b1 = static_cast<uint_x2_type>(is_neg(b1_) ? -b1_ : b1_);
61 Объявляет — uint_x2_type a2 = static_cast<uint_x2_type>(is_neg(a2_) ? -a2_ : a2_);
62 Объявляет — uint_x2_type b2 = static_cast<uint_x2_type>(is_neg(b2_) ? -b2_ : b2_);
64 Объявляет — uint_x2_type l = a1 * b2;
65 Объявляет — uint_x2_type r = b1 * a2;
67 Если (is_neg(a1_) ^ is_neg(b2_))
68   Если (is_neg(a2_) ^ is_neg(b1_))
69     Возвращает (l > r) ? -to_fpt(l - r) : to_fpt(r - l)
70   Иначе
71     Возвращает -to_fpt(l + r)
72 Иначе
73   Если (is_neg(a2_) ^ is_neg(b1_))
74     Возвращает to_fpt(l + r)
75   Иначе
76     Возвращает (l < r) ? -to_fpt(r - l) : to_fpt(l - r)
```

<a id="sym-1727694"></a>

## boost::polygon::detail::voronoi_predicates::orientation_test::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 92 · function

```
Orientation boost::polygon::detail::voronoi_predicates::orientation_test::eval(T value)
```

AST · строки 92–95

```
93 Если (is_zero(value))
93   Возвращает COLLINEAR
94 Возвращает (is_neg(value)) ? RIGHT : LEFT
```

<a id="sym-1727695"></a>

## boost::polygon::detail::voronoi_predicates::orientation_test::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 97 · function

```
Orientation boost::polygon::detail::voronoi_predicates::orientation_test::eval(int_x2_type dif_x1_,int_x2_type dif_y1_,int_x2_type dif_x2_,int_x2_type dif_y2_)
```

AST · строки 97–102

```
101 Возвращает eval(robust_cross_product(dif_x1_, dif_y1_, dif_x2_, dif_y2_))
```

<a id="sym-1727696"></a>

## boost::polygon::detail::voronoi_predicates::orientation_test::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 105 · function

```
Orientation boost::polygon::detail::voronoi_predicates::orientation_test::eval(const Point & point1,const Point & point2,const Point & point3)
```

AST · строки 105–117

```
108 Объявляет — int_x2_type dx1 = static_cast<int_x2_type>(point1.x()) - static_cast<int_x2_type>(point2.x());
110 Объявляет — int_x2_type dx2 = static_cast<int_x2_type>(point2.x()) - static_cast<int_x2_type>(point3.x());
112 Объявляет — int_x2_type dy1 = static_cast<int_x2_type>(point1.y()) - static_cast<int_x2_type>(point2.y());
114 Объявляет — int_x2_type dy2 = static_cast<int_x2_type>(point2.y()) - static_cast<int_x2_type>(point3.y());
116 Возвращает eval(robust_cross_product(dx1, dy1, dx2, dy2))
```

<a id="sym-1727697"></a>

## boost::polygon::detail::voronoi_predicates::point_comparison_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 126 · function

```
bool boost::polygon::detail::voronoi_predicates::point_comparison_predicate::operator ()(const point_type & lhs,const point_type & rhs) const
```

AST · строки 126–130

```
127 Если (lhs.x() == rhs.x())
128   Возвращает lhs.y() < rhs.y()
129 Возвращает lhs.x() < rhs.x()
```

<a id="sym-1727698"></a>

## boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 139 · function

```
bool boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()(const site_type & lhs,const site_type & rhs) const
```

AST · строки 139–160

```
140 Если (lhs.x0() != rhs.x0())
141   Возвращает lhs.x0() < rhs.x0()
142 Если (!lhs.is_segment())
143   Если (!rhs.is_segment())
144     Возвращает lhs.y0() < rhs.y0()
145   Если (is_vertical(rhs))
146     Возвращает lhs.y0() <= rhs.y0()
147   Возвращает true
148 Иначе
149   Если (is_vertical(rhs))
150     Если (is_vertical(lhs))
151       Возвращает lhs.y0() < rhs.y0()
152     Возвращает false
154   Если (is_vertical(lhs))
155     Возвращает true
156   Если (lhs.y0() != rhs.y0())
157     Возвращает lhs.y0() < rhs.y0()
158   Возвращает ot::eval(lhs.point1(), lhs.point0(), rhs.point1()) == ot::LEFT
```

<a id="sym-1727699"></a>

## boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 162 · function

```
bool boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()(const site_type & lhs,const circle_type & rhs) const
```

AST · строки 162–166

```
163 Объявляет — typename ulp_cmp_type::Result xCmp = ulp_cmp(to_fpt(lhs.x0()), to_fpt(rhs.lower_x()), ULPS);
165 Возвращает xCmp == ulp_cmp_type::LESS
```

<a id="sym-1727700"></a>

## boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 168 · function

```
bool boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()(const circle_type & lhs,const site_type & rhs) const
```

AST · строки 168–172

```
169 Объявляет — typename ulp_cmp_type::Result xCmp = ulp_cmp(to_fpt(lhs.lower_x()), to_fpt(rhs.x0()), ULPS);
171 Возвращает xCmp == ulp_cmp_type::LESS
```

<a id="sym-1727701"></a>

## boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 174 · function

```
bool boost::polygon::detail::voronoi_predicates::event_comparison_predicate::operator ()(const circle_type & lhs,const circle_type & rhs) const
```

AST · строки 174–179

```
175 Если (lhs.lower_x() != rhs.lower_x())
176   Возвращает lhs.lower_x() < rhs.lower_x()
178 Возвращает lhs.y() < rhs.y()
```

<a id="sym-1727702"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 195 · function

```
bool boost::polygon::detail::voronoi_predicates::distance_predicate::operator ()(const site_type & left_site,const site_type & right_site,const point_type & new_point) const
```

AST · строки 195–211

```
198 Если (!left_site.is_segment())
199   Если (!right_site.is_segment())
200     Возвращает pp(left_site, right_site, new_point)
201   Иначе
202     Возвращает ps(left_site, right_site, new_point, false)
204 Иначе
205   Если (!right_site.is_segment())
206     Возвращает ps(right_site, left_site, new_point, true)
207   Иначе
208     Возвращает ss(left_site, right_site, new_point)
```

<a id="sym-1727703"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::pp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 226 · function

```
bool boost::polygon::detail::voronoi_predicates::distance_predicate::pp(const site_type & left_site,const site_type & right_site,const point_type & new_point) const
```

AST · строки 226–248

```
229 Объявляет — const point_type& left_point = left_site.point0();
230 Объявляет — const point_type& right_point = right_site.point0();
231 Если (left_point.x() > right_point.x())
232   Если (new_point.y() <= left_point.y())
233     Возвращает false
234 Иначе
234   Если (left_point.x() < right_point.x())
235     Если (new_point.y() >= right_point.y())
236       Возвращает true
237   Иначе
238     Возвращает static_cast<int_x2_type>(left_point.y()) + static_cast<int_x2_type>(right_point.y()) < static_cast<int_x2_type>(new_point.y()) * 2
243 Объявляет — fpt_type dist1 = find_distance_to_point_arc(left_site, new_point);
244 Объявляет — fpt_type dist2 = find_distance_to_point_arc(right_site, new_point);
247 Возвращает dist1 < dist2
```

<a id="sym-1727704"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::ps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 250 · function

```
bool boost::polygon::detail::voronoi_predicates::distance_predicate::ps(const site_type & left_site,const site_type & right_site,const point_type & new_point,bool reverse_order) const
```

AST · строки 250–263

```
252 Объявляет — kPredicateResult fast_res = fast_ps( left_site, right_site, new_point, reverse_order);
254 Если (fast_res != UNDEFINED)
255   Возвращает fast_res == LESS
258 Объявляет — fpt_type dist1 = find_distance_to_point_arc(left_site, new_point);
259 Объявляет — fpt_type dist2 = find_distance_to_segment_arc(right_site, new_point);
262 Возвращает reverse_order ^ (dist1 < dist2)
```

<a id="sym-1727705"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::ss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 265 · function

```
bool boost::polygon::detail::voronoi_predicates::distance_predicate::ss(const site_type & left_site,const site_type & right_site,const point_type & new_point) const
```

AST · строки 265–279

```
269 Если (left_site.sorted_index() == right_site.sorted_index())
270   Возвращает ot::eval( left_site.point0(), left_site.point1(), new_point) == ot::LEFT
274 Объявляет — fpt_type dist1 = find_distance_to_segment_arc(left_site, new_point);
275 Объявляет — fpt_type dist2 = find_distance_to_segment_arc(right_site, new_point);
278 Возвращает dist1 < dist2
```

<a id="sym-1727706"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::find_distance_to_point_arc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 281 · function

```
fpt_type boost::polygon::detail::voronoi_predicates::distance_predicate::find_distance_to_point_arc(const site_type & site,const point_type & point) const
```

AST · строки 281–287

```
283 Объявляет — fpt_type dx = to_fpt(site.x()) - to_fpt(point.x());
284 Объявляет — fpt_type dy = to_fpt(site.y()) - to_fpt(point.y());
286 Возвращает (dx * dx + dy * dy) / (to_fpt(2.0) * dx)
```

<a id="sym-1727707"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::find_distance_to_segment_arc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 289 · function

```
fpt_type boost::polygon::detail::voronoi_predicates::distance_predicate::find_distance_to_segment_arc(const site_type & site,const point_type & point) const
```

AST · строки 289–316

```
291 Если (is_vertical(site))
292   Возвращает (to_fpt(site.x()) - to_fpt(point.x())) * to_fpt(0.5)
293 Иначе
294   Объявляет — const point_type& segment0 = site.point0();
295   Объявляет — const point_type& segment1 = site.point1();
296   Объявляет — fpt_type a1 = to_fpt(segment1.x()) - to_fpt(segment0.x());
297   Объявляет — fpt_type b1 = to_fpt(segment1.y()) - to_fpt(segment0.y());
298   Объявляет — fpt_type k = get_sqrt(a1 * a1 + b1 * b1);
300   Если (!is_neg(b1))
301     Записывает в k значение to_fpt(1.0) / (b1 + k)
302   Иначе
303     Записывает в k значение (k - b1) / (a1 * a1)
306   Возвращает k * robust_cross_product( static_cast<int_x2_type>(segment1.x()) - static_cast<int_x2_type>(segment0.x()), static_cast<int_x2_type>(segment1.y()) - static_cast<int_x2_type>(segment0.y()), static_cast<int_x2_type>(point.x()) - static_cast<int_x2_type>(segment0.x()), static_cast<int_x2_type>(point.y()) - static_cast<int_x2_type>(segment0.y()))
```

<a id="sym-1727708"></a>

## boost::polygon::detail::voronoi_predicates::distance_predicate::fast_ps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 318 · function

```
kPredicateResult boost::polygon::detail::voronoi_predicates::distance_predicate::fast_ps(const site_type & left_site,const site_type & right_site,const point_type & new_point,bool reverse_order) const
```

AST · строки 318–366

```
321 Объявляет — const point_type& site_point = left_site.point0();
322 Объявляет — const point_type& segment_start = right_site.point0();
323 Объявляет — const point_type& segment_end = right_site.point1();
325 Если (ot::eval(segment_start, segment_end, new_point) != ot::RIGHT)
326   Возвращает (!right_site.is_inverse()) ? LESS : MORE
328 Объявляет — fpt_type dif_x = to_fpt(new_point.x()) - to_fpt(site_point.x());
329 Объявляет — fpt_type dif_y = to_fpt(new_point.y()) - to_fpt(site_point.y());
330 Объявляет — fpt_type a = to_fpt(segment_end.x()) - to_fpt(segment_start.x());
331 Объявляет — fpt_type b = to_fpt(segment_end.y()) - to_fpt(segment_start.y());
333 Если (is_vertical(right_site))
334   Если (new_point.y() < site_point.y() && !reverse_order)
335     Возвращает MORE
336   Иначе
336     Если (new_point.y() > site_point.y() && reverse_order)
337       Возвращает LESS
338   Возвращает UNDEFINED
339 Иначе
340   Объявляет — typename ot::Orientation orientation = ot::eval( static_cast<int_x2_type>(segment_end.x()) - static_cast<int_x2_type>(segment_start.x()), static_cast<int_x2_type>(segment_end.y()) - static_cast<int_x2_type>(segment_start.y()), static_cast<int_x2_type>(new_point.x()) - static_cast<int_x2_type>(site_point.x()), static_cast<int_x2_type>(new_point.y()) - static_cast<int_x2_type>(site_point.y()));
349   Если (orientation == ot::LEFT)
350     Если (!right_site.is_inverse())
351       Возвращает reverse_order ? LESS : UNDEFINED
352     Возвращает reverse_order ? UNDEFINED : MORE
356 Объявляет — fpt_type fast_left_expr = a * (dif_y + dif_x) * (dif_y - dif_x);
357 Объявляет — fpt_type fast_right_expr = (to_fpt(2.0) * b) * dif_x * dif_y;
358 Объявляет — typename ulp_cmp_type::Result expr_cmp = ulp_cmp(fast_left_expr, fast_right_expr, 4);
360 Если (expr_cmp != ulp_cmp_type::EQUAL)
361   Если ((expr_cmp == ulp_cmp_type::MORE) ^ reverse_order)
362     Возвращает reverse_order ? LESS : MORE
363   Возвращает UNDEFINED
365 Возвращает UNDEFINED
```

<a id="sym-1727709"></a>

## boost::polygon::detail::voronoi_predicates::node_comparison_predicate::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 389 · function

```
bool boost::polygon::detail::voronoi_predicates::node_comparison_predicate::operator () (const node_type & node1,const node_type & node2) const
```

AST · строки 389–422

```
392 Объявляет — const site_type& site1 = get_comparison_site(node1);
393 Объявляет — const site_type& site2 = get_comparison_site(node2);
394 Объявляет — const point_type& point1 = get_comparison_point(site1);
395 Объявляет — const point_type& point2 = get_comparison_point(site2);
397 Если (point1.x() < point2.x())
399   Возвращает distance_predicate_( node1.left_site(), node1.right_site(), point2)
401 Иначе
401   Если (point1.x() > point2.x())
403     Возвращает !distance_predicate_( node2.left_site(), node2.right_site(), point1)
405   Иначе
407     Если (site1.sorted_index() == site2.sorted_index())
409       Возвращает get_comparison_y(node1) < get_comparison_y(node2)
410     Иначе
410       Если (site1.sorted_index() < site2.sorted_index())
411         Объявляет — std::pair<coordinate_type, int> y1 = get_comparison_y(node1, false);
412         Объявляет — std::pair<coordinate_type, int> y2 = get_comparison_y(node2, true);
413         Если (y1.first != y2.first)
413           Возвращает y1.first < y2.first
414         Возвращает (!site1.is_segment()) ? (y1.second < 0) : false
415       Иначе
416         Объявляет — std::pair<coordinate_type, int> y1 = get_comparison_y(node1, true);
417         Объявляет — std::pair<coordinate_type, int> y2 = get_comparison_y(node2, false);
418         Если (y1.first != y2.first)
418           Возвращает y1.first < y2.first
419         Возвращает (!site2.is_segment()) ? (y2.second > 0) : true
```

<a id="sym-1727710"></a>

## boost::polygon::detail::voronoi_predicates::node_comparison_predicate::get_comparison_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 426 · function

```
const site_type & boost::polygon::detail::voronoi_predicates::node_comparison_predicate::get_comparison_site(const node_type & node) const
```

Границы Ctags · строки 426–431

```
427 Если (node.left_site().sorted_index() > node.right_site().sorted_index())
428   Возвращает node.left_site()
430 Возвращает node.right_site()
```

<a id="sym-1727711"></a>

## boost::polygon::detail::voronoi_predicates::node_comparison_predicate::get_comparison_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 433 · function

```
const point_type & boost::polygon::detail::voronoi_predicates::node_comparison_predicate::get_comparison_point(const site_type & site) const
```

Границы Ctags · строки 433–436

```
434 Возвращает point_comparison_(site.point0(), site.point1()) ? site.point0() : site.point1()
```

<a id="sym-1727712"></a>

## boost::polygon::detail::voronoi_predicates::node_comparison_predicate::get_comparison_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 439 · function

```
std::pair<coordinate_type,int> boost::polygon::detail::voronoi_predicates::node_comparison_predicate::get_comparison_y(const node_type & node,bool is_new_node=true) const
```

AST · строки 439–454

```
441 Если (node.left_site().sorted_index() == node.right_site().sorted_index())
443   Возвращает std::make_pair(node.left_site().y0(), 0)
445 Если (node.left_site().sorted_index() > node.right_site().sorted_index())
446   Если (!is_new_node && node.left_site().is_segment() && is_vertical(node.left_site()))
449     Возвращает std::make_pair(node.left_site().y0(), 1)
451   Возвращает std::make_pair(node.left_site().y1(), 1)
453 Возвращает std::make_pair(node.right_site().y0(), -1)
```

<a id="sym-1727713"></a>

## boost::polygon::detail::voronoi_predicates::circle_existence_predicate::ppp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 466 · function

```
bool boost::polygon::detail::voronoi_predicates::circle_existence_predicate::ppp(const site_type & site1,const site_type & site2,const site_type & site3) const
```

AST · строки 466–472

```
469 Возвращает ot::eval(site1.point0(), site2.point0(), site3.point0()) == ot::RIGHT
```

<a id="sym-1727714"></a>

## boost::polygon::detail::voronoi_predicates::circle_existence_predicate::pps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 474 · function

```
bool boost::polygon::detail::voronoi_predicates::circle_existence_predicate::pps(const site_type & site1,const site_type & site2,const site_type & site3,int segment_index) const
```

AST · строки 474–497

```
478 Если (segment_index != 2)
479   Объявляет — typename ot::Orientation orient1 = ot::eval( site1.point0(), site2.point0(), site3.point0());
481   Объявляет — typename ot::Orientation orient2 = ot::eval( site1.point0(), site2.point0(), site3.point1());
483   Если (segment_index == 1 && site1.x0() >= site2.x0())
484     Если (orient1 != ot::RIGHT)
485       Возвращает false
486   Иначе
486     Если (segment_index == 3 && site2.x0() >= site1.x0())
487       Если (orient2 != ot::RIGHT)
488         Возвращает false
489     Иначе
489       Если (orient1 != ot::RIGHT && orient2 != ot::RIGHT)
490         Возвращает false
492 Иначе
493   Возвращает (site3.point0() != site1.point0()) || (site3.point1() != site2.point0())
496 Возвращает true
```

<a id="sym-1727715"></a>

## boost::polygon::detail::voronoi_predicates::circle_existence_predicate::pss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 499 · function

```
bool boost::polygon::detail::voronoi_predicates::circle_existence_predicate::pss(const site_type & site1,const site_type & site2,const site_type & site3,int point_index) const
```

AST · строки 499–516

```
503 Если (site2.sorted_index() == site3.sorted_index())
504   Возвращает false
506 Если (point_index == 2)
507   Если (!site2.is_inverse() && site3.is_inverse())
508     Возвращает false
509   Если (site2.is_inverse() == site3.is_inverse() && ot::eval(site2.point0(), site1.point0(), site3.point1()) != ot::RIGHT)
513     Возвращает false
515 Возвращает true
```

<a id="sym-1727716"></a>

## boost::polygon::detail::voronoi_predicates::circle_existence_predicate::sss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 518 · function

```
bool boost::polygon::detail::voronoi_predicates::circle_existence_predicate::sss(const site_type & site1,const site_type & site2,const site_type & site3) const
```

AST · строки 518–523

```
521 Возвращает (site1.sorted_index() != site2.sorted_index()) && (site2.sorted_index() != site3.sorted_index())
```

<a id="sym-1727717"></a>

## boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::ppp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 535 · function

```
void boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::ppp(const site_type & site1,const site_type & site2,const site_type & site3,circle_type & circle,bool recompute_c_x=true,bool recompute_c_y=true,bool recompute_lower_x=true)
```

AST · строки 535–600

```
542 Объявляет — big_int_type dif_x[3], dif_y[3], sum_x[2], sum_y[2];
543 Записывает в dif_x[0] значение static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(site2.x())
545 Записывает в dif_x[1] значение static_cast<int_x2_type>(site2.x()) - static_cast<int_x2_type>(site3.x())
547 Записывает в dif_x[2] значение static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(site3.x())
549 Записывает в dif_y[0] значение static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(site2.y())
551 Записывает в dif_y[1] значение static_cast<int_x2_type>(site2.y()) - static_cast<int_x2_type>(site3.y())
553 Записывает в dif_y[2] значение static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(site3.y())
555 Записывает в sum_x[0] значение static_cast<int_x2_type>(site1.x()) + static_cast<int_x2_type>(site2.x())
557 Записывает в sum_x[1] значение static_cast<int_x2_type>(site2.x()) + static_cast<int_x2_type>(site3.x())
559 Записывает в sum_y[0] значение static_cast<int_x2_type>(site1.y()) + static_cast<int_x2_type>(site2.y())
561 Записывает в sum_y[1] значение static_cast<int_x2_type>(site2.y()) + static_cast<int_x2_type>(site3.y())
563 Объявляет — fpt_type inv_denom = to_fpt(0.5) / to_fpt(static_cast<big_int_type>( dif_x[0] * dif_y[1] - dif_x[1] * dif_y[0]));
565 Объявляет — big_int_type numer1 = dif_x[0] * sum_x[0] + dif_y[0] * sum_y[0];
566 Объявляет — big_int_type numer2 = dif_x[1] * sum_x[1] + dif_y[1] * sum_y[1];
568 Если (recompute_c_x || recompute_lower_x)
569   Объявляет — big_int_type c_x = numer1 * dif_y[1] - numer2 * dif_y[0];
570   Вызывает circle.x(to_fpt(c_x) * inv_denom)
572   Если (recompute_lower_x)
574     Объявляет — big_int_type sqr_r = (dif_x[0] * dif_x[0] + dif_y[0] * dif_y[0]) * (dif_x[1] * dif_x[1] + dif_y[1] * dif_y[1]) * (dif_x[2] * dif_x[2] + dif_y[2] * dif_y[2]);
577     Объявляет — fpt_type r = get_sqrt(to_fpt(sqr_r));
582     Если (!is_neg(circle.x()))
583       Если (!is_neg(inv_denom))
584         Вызывает circle.lower_x(circle.x() + r * inv_denom)
585       Иначе
586         Вызывает circle.lower_x(circle.x() - r * inv_denom)
588     Иначе
589       Объявляет — big_int_type numer = c_x * c_x - sqr_r;
590       Объявляет — fpt_type lower_x = to_fpt(numer) * inv_denom / (to_fpt(c_x) + r);
591       Вызывает circle.lower_x(lower_x)
596 Если (recompute_c_y)
597   Объявляет — big_int_type c_y = numer2 * dif_x[0] - numer1 * dif_x[1];
598   Вызывает circle.y(to_fpt(c_y) * inv_denom)
```

<a id="sym-1727718"></a>

## boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::pps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 603 · function

```
void boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::pps(const site_type & site1,const site_type & site2,const site_type & site3,int segment_index,circle_type & c_event,bool recompute_c_x=true,bool recompute_c_y=true,bool recompute_lower_x=true)
```

AST · строки 603–696

```
611 Объявляет — big_int_type cA[4], cB[4];
612 Объявляет — big_int_type line_a = static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0());
614 Объявляет — big_int_type line_b = static_cast<int_x2_type>(site3.x0()) - static_cast<int_x2_type>(site3.x1());
616 Объявляет — big_int_type segm_len = line_a * line_a + line_b * line_b;
617 Объявляет — big_int_type vec_x = static_cast<int_x2_type>(site2.y()) - static_cast<int_x2_type>(site1.y());
619 Объявляет — big_int_type vec_y = static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(site2.x());
621 Объявляет — big_int_type sum_x = static_cast<int_x2_type>(site1.x()) + static_cast<int_x2_type>(site2.x());
623 Объявляет — big_int_type sum_y = static_cast<int_x2_type>(site1.y()) + static_cast<int_x2_type>(site2.y());
625 Объявляет — big_int_type teta = line_a * vec_x + line_b * vec_y;
626 Объявляет — big_int_type denom = vec_x * line_b - vec_y * line_a;
628 Объявляет — big_int_type dif0 = static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site1.y());
630 Объявляет — big_int_type dif1 = static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(site3.x1());
632 Объявляет — big_int_type A = line_a * dif1 - line_b * dif0;
633 Записывает в dif0 значение static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site2.y())
635 Записывает в dif1 значение static_cast<int_x2_type>(site2.x()) - static_cast<int_x2_type>(site3.x1())
637 Объявляет — big_int_type B = line_a * dif1 - line_b * dif0;
638 Объявляет — big_int_type sum_AB = A + B;
640 Если (is_zero(denom))
641   Объявляет — big_int_type numer = teta * teta - sum_AB * sum_AB;
642   Записывает в denom значение teta * sum_AB
643   Записывает в cA[0] значение denom * sum_x * 2 + numer * vec_x
644   Записывает в cB[0] значение segm_len
645   Записывает в cA[1] значение denom * sum_AB * 2 + numer * teta
646   Записывает в cB[1] значение 1
647   Записывает в cA[2] значение denom * sum_y * 2 + numer * vec_y
648   Объявляет — fpt_type inv_denom = to_fpt(1.0) / to_fpt(denom);
649   Если (recompute_c_x)
650     Вызывает c_event.x(to_fpt(0.25) * to_fpt(cA[0]) * inv_denom)
651   Если (recompute_c_y)
652     Вызывает c_event.y(to_fpt(0.25) * to_fpt(cA[2]) * inv_denom)
653   Если (recompute_lower_x)
654     Вызывает c_event.lower_x(to_fpt(0.25) * to_fpt(sqrt_expr_.eval2(cA, cB)) * inv_denom / get_sqrt(to_fpt(segm_len)))
657   Завершает вызов без значения
660 Объявляет — big_int_type det = (teta * teta + denom * denom) * A * B * 4;
661 Объявляет — fpt_type inv_denom_sqr = to_fpt(1.0) / to_fpt(denom);
662 Обновляет inv_denom_sqr операцией *= с inv_denom_sqr
664 Если (recompute_c_x || recompute_lower_x)
665   Записывает в cA[0] значение sum_x * denom * denom + teta * sum_AB * vec_x
666   Записывает в cB[0] значение 1
667   Записывает в cA[1] значение (segment_index == 2) ? -vec_x : vec_x
668   Записывает в cB[1] значение det
669   Если (recompute_c_x)
670     Вызывает c_event.x(to_fpt(0.5) * to_fpt(sqrt_expr_.eval2(cA, cB)) * inv_denom_sqr)
675 Если (recompute_c_y || recompute_lower_x)
676   Записывает в cA[2] значение sum_y * denom * denom + teta * sum_AB * vec_y
677   Записывает в cB[2] значение 1
678   Записывает в cA[3] значение (segment_index == 2) ? -vec_y : vec_y
679   Записывает в cB[3] значение det
680   Если (recompute_c_y)
681     Вызывает c_event.y(to_fpt(0.5) * to_fpt(sqrt_expr_.eval2(&cA[2], &cB[2])) * inv_denom_sqr)
686 Если (recompute_lower_x)
687   Записывает в cB[0] значение cB[0] * segm_len
688   Записывает в cB[1] значение cB[1] * segm_len
689   Записывает в cA[2] значение sum_AB * (denom * denom + teta * teta)
690   Записывает в cB[2] значение 1
691   Записывает в cA[3] значение (segment_index == 2) ? -teta : teta
692   Записывает в cB[3] значение det
693   Вызывает c_event.lower_x(to_fpt(0.5) * to_fpt(sqrt_expr_.eval4(cA, cB)) * inv_denom_sqr / get_sqrt(to_fpt(segm_len)))
```

<a id="sym-1727719"></a>

## boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::pss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 699 · function

```
void boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::pss(const site_type & site1,const site_type & site2,const site_type & site3,int point_index,circle_type & c_event,bool recompute_c_x=true,bool recompute_c_y=true,bool recompute_lower_x=true)
```

AST · строки 699–829

```
707 Объявляет — big_int_type a[2], b[2], c[2], cA[4], cB[4];
708 Объявляет — const point_type& segm_start1 = site2.point1();
709 Объявляет — const point_type& segm_end1 = site2.point0();
710 Объявляет — const point_type& segm_start2 = site3.point0();
711 Объявляет — const point_type& segm_end2 = site3.point1();
712 Записывает в a[0] значение static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x())
714 Записывает в b[0] значение static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y())
716 Записывает в a[1] значение static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(segm_start2.x())
718 Записывает в b[1] значение static_cast<int_x2_type>(segm_end2.y()) - static_cast<int_x2_type>(segm_start2.y())
720 Объявляет — big_int_type orientation = a[1] * b[0] - a[0] * b[1];
721 Если (is_zero(orientation))
722   Объявляет — fpt_type denom = to_fpt(2.0) * to_fpt( static_cast<big_int_type>(a[0] * a[0] + b[0] * b[0]));
724   Записывает в c[0] значение b[0] * (static_cast<int_x2_type>(segm_start2.x()) - static_cast<int_x2_type>(segm_start1.x())) - a[0] * (static_cast<int_x2_type>(segm_start2.y()) - static_cast<int_x2_type>(segm_start1.y()))
728   Объявляет — big_int_type dx = a[0] * (static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(segm_start1.y())) - b[0] * (static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(segm_start1.x()));
732   Объявляет — big_int_type dy = b[0] * (static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(segm_start2.x())) - a[0] * (static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(segm_start2.y()));
736   Записывает в cB[0] значение dx * dy
737   Записывает в cB[1] значение 1
739   Если (recompute_c_y)
740     Записывает в cA[0] значение b[0] * ((point_index == 2) ? 2 : -2)
741     Записывает в cA[1] значение a[0] * a[0] * (static_cast<int_x2_type>(segm_start1.y()) + static_cast<int_x2_type>(segm_start2.y())) - a[0] * b[0] * (static_cast<int_x2_type>(segm_start1.x()) + static_cast<int_x2_type>(segm_start2.x()) - static_cast<int_x2_type>(site1.x()) * 2) + b[0] * b[0] * (static_cast<int_x2_type>(site1.y()) * 2)
747     Объявляет — fpt_type c_y = to_fpt(sqrt_expr_.eval2(cA, cB));
748     Вызывает c_event.y(c_y / denom)
751   Если (recompute_c_x || recompute_lower_x)
752     Записывает в cA[0] значение a[0] * ((point_index == 2) ? 2 : -2)
753     Записывает в cA[1] значение b[0] * b[0] * (static_cast<int_x2_type>(segm_start1.x()) + static_cast<int_x2_type>(segm_start2.x())) - a[0] * b[0] * (static_cast<int_x2_type>(segm_start1.y()) + static_cast<int_x2_type>(segm_start2.y()) - static_cast<int_x2_type>(site1.y()) * 2) + a[0] * a[0] * (static_cast<int_x2_type>(site1.x()) * 2)
760     Если (recompute_c_x)
761       Объявляет — fpt_type c_x = to_fpt(sqrt_expr_.eval2(cA, cB));
762       Вызывает c_event.x(c_x / denom)
765     Если (recompute_lower_x)
766       Записывает в cA[2] значение is_neg(c[0]) ? -c[0] : c[0]
767       Записывает в cB[2] значение a[0] * a[0] + b[0] * b[0]
768       Объявляет — fpt_type lower_x = to_fpt(sqrt_expr_.eval3(cA, cB));
769       Вызывает c_event.lower_x(lower_x / denom)
772   Завершает вызов без значения
774 Записывает в c[0] значение b[0] * segm_end1.x() - a[0] * segm_end1.y()
775 Записывает в c[1] значение a[1] * segm_end2.y() - b[1] * segm_end2.x()
776 Объявляет — big_int_type ix = a[0] * c[1] + a[1] * c[0];
777 Объявляет — big_int_type iy = b[0] * c[1] + b[1] * c[0];
778 Объявляет — big_int_type dx = ix - orientation * site1.x();
779 Объявляет — big_int_type dy = iy - orientation * site1.y();
780 Если (is_zero(dx) && is_zero(dy))
781   Объявляет — fpt_type denom = to_fpt(orientation);
782   Объявляет — fpt_type c_x = to_fpt(ix) / denom;
783   Объявляет — fpt_type c_y = to_fpt(iy) / denom;
784   Записывает в c_event значение circle_type(c_x, c_y, c_x)
785   Завершает вызов без значения
788 Объявляет — big_int_type sign = ((point_index == 2) ? 1 : -1) * (is_neg(orientation) ? 1 : -1);
790 Записывает в cA[0] значение a[1] * -dx + b[1] * -dy
791 Записывает в cA[1] значение a[0] * -dx + b[0] * -dy
792 Записывает в cA[2] значение sign
793 Записывает в cA[3] значение 0
794 Записывает в cB[0] значение a[0] * a[0] + b[0] * b[0]
795 Записывает в cB[1] значение a[1] * a[1] + b[1] * b[1]
796 Записывает в cB[2] значение a[0] * a[1] + b[0] * b[1]
797 Записывает в cB[3] значение (a[0] * dy - b[0] * dx) * (a[1] * dy - b[1] * dx) * -2
798 Объявляет — fpt_type temp = to_fpt( sqrt_expr_evaluator_pss4<big_int_type, efpt_type>(cA, cB));
800 Объявляет — fpt_type denom = temp * to_fpt(orientation);
802 Если (recompute_c_y)
803   Записывает в cA[0] значение b[1] * (dx * dx + dy * dy) - iy * (dx * a[1] + dy * b[1])
804   Записывает в cA[1] значение b[0] * (dx * dx + dy * dy) - iy * (dx * a[0] + dy * b[0])
805   Записывает в cA[2] значение iy * sign
806   Объявляет — fpt_type cy = to_fpt( sqrt_expr_evaluator_pss4<big_int_type, efpt_type>(cA, cB));
808   Вызывает c_event.y(cy / denom)
811 Если (recompute_c_x || recompute_lower_x)
812   Записывает в cA[0] значение a[1] * (dx * dx + dy * dy) - ix * (dx * a[1] + dy * b[1])
813   Записывает в cA[1] значение a[0] * (dx * dx + dy * dy) - ix * (dx * a[0] + dy * b[0])
814   Записывает в cA[2] значение ix * sign
816   Если (recompute_c_x)
817     Объявляет — fpt_type cx = to_fpt( sqrt_expr_evaluator_pss4<big_int_type, efpt_type>(cA, cB));
819     Вызывает c_event.x(cx / denom)
822   Если (recompute_lower_x)
823     Записывает в cA[3] значение orientation * (dx * dx + dy * dy) * (is_neg(temp) ? -1 : 1)
824     Объявляет — fpt_type lower_x = to_fpt( sqrt_expr_evaluator_pss4<big_int_type, efpt_type>(cA, cB));
826     Вызывает c_event.lower_x(lower_x / denom)
```

<a id="sym-1727720"></a>

## boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::sss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 832 · function

```
void boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::sss(const site_type & site1,const site_type & site2,const site_type & site3,circle_type & c_event,bool recompute_c_x=true,bool recompute_c_y=true,bool recompute_lower_x=true)
```

AST · строки 832–911

```
839 Объявляет — big_int_type a[3], b[3], c[3], cA[4], cB[4];
842 Записывает в a[0] значение static_cast<int_x2_type>(site1.x1()) - static_cast<int_x2_type>(site1.x0())
844 Записывает в a[1] значение static_cast<int_x2_type>(site2.x1()) - static_cast<int_x2_type>(site2.x0())
846 Записывает в a[2] значение static_cast<int_x2_type>(site3.x1()) - static_cast<int_x2_type>(site3.x0())
849 Записывает в b[0] значение static_cast<int_x2_type>(site1.y1()) - static_cast<int_x2_type>(site1.y0())
851 Записывает в b[1] значение static_cast<int_x2_type>(site2.y1()) - static_cast<int_x2_type>(site2.y0())
853 Записывает в b[2] значение static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0())
856 Записывает в c[0] значение static_cast<int_x2_type>(site1.x0()) * static_cast<int_x2_type>(site1.y1()) - static_cast<int_x2_type>(site1.y0()) * static_cast<int_x2_type>(site1.x1())
860 Записывает в c[1] значение static_cast<int_x2_type>(site2.x0()) * static_cast<int_x2_type>(site2.y1()) - static_cast<int_x2_type>(site2.y0()) * static_cast<int_x2_type>(site2.x1())
864 Записывает в c[2] значение static_cast<int_x2_type>(site3.x0()) * static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0()) * static_cast<int_x2_type>(site3.x1())
869 Цикл — for (int i = 0; i < 3; ++i)
870   Записывает в cB[i] значение a[i] * a[i] + b[i] * b[i]
872 Цикл — for (int i = 0; i < 3; ++i)
873   Объявляет — int j = (i+1) % 3;
874   Объявляет — int k = (i+2) % 3;
875   Записывает в cA[i] значение a[j] * b[k] - a[k] * b[j]
877 Объявляет — fpt_type denom = to_fpt(sqrt_expr_.eval3(cA, cB));
879 Если (recompute_c_y)
880   Цикл — for (int i = 0; i < 3; ++i)
881     Объявляет — int j = (i+1) % 3;
882     Объявляет — int k = (i+2) % 3;
883     Записывает в cA[i] значение b[j] * c[k] - b[k] * c[j]
885   Объявляет — fpt_type c_y = to_fpt(sqrt_expr_.eval3(cA, cB));
886   Вызывает c_event.y(c_y / denom)
889 Если (recompute_c_x || recompute_lower_x)
890   Записывает в cA[3] значение 0
891   Цикл — for (int i = 0; i < 3; ++i)
892     Объявляет — int j = (i+1) % 3;
893     Объявляет — int k = (i+2) % 3;
894     Записывает в cA[i] значение a[j] * c[k] - a[k] * c[j]
895     Если (recompute_lower_x)
896       Записывает в cA[3] значение cA[3] + cA[i] * b[i]
900   Если (recompute_c_x)
901     Объявляет — fpt_type c_x = to_fpt(sqrt_expr_.eval3(cA, cB));
902     Вызывает c_event.x(c_x / denom)
905   Если (recompute_lower_x)
906     Записывает в cB[3] значение 1
907     Объявляет — fpt_type lower_x = to_fpt(sqrt_expr_.eval4(cA, cB));
908     Вызывает c_event.lower_x(lower_x / denom)
```

<a id="sym-1727721"></a>

## boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::sqrt_expr_evaluator_pss4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 917 · function

```
_fpt boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::sqrt_expr_evaluator_pss4(_int * A,_int * B)
```

AST · строки 917–959

```
918 Объявляет — _int cA[4], cB[4];
919 Если (is_zero(A[3]))
920   Объявляет — _fpt lh = sqrt_expr_.eval2(A, B);
921   Записывает в cA[0] значение 1
922   Записывает в cB[0] значение B[0] * B[1]
923   Записывает в cA[1] значение B[2]
924   Записывает в cB[1] значение 1
925   Объявляет — _fpt rh = sqrt_expr_.eval1(A+2, B+3) * get_sqrt(sqrt_expr_.eval2(cA, cB));
927   Если ((!is_neg(lh) && !is_neg(rh)) || (!is_pos(lh) && !is_pos(rh)))
928     Возвращает lh + rh
929   Записывает в cA[0] значение A[0] * A[0] * B[0] + A[1] * A[1] * B[1] - A[2] * A[2] * B[3] * B[2]
931   Записывает в cB[0] значение 1
932   Записывает в cA[1] значение A[0] * A[1] * 2 - A[2] * A[2] * B[3]
933   Записывает в cB[1] значение B[0] * B[1]
934   Объявляет — _fpt numer = sqrt_expr_.eval2(cA, cB);
935   Возвращает numer / (lh - rh)
937 Записывает в cA[0] значение 1
938 Записывает в cB[0] значение B[0] * B[1]
939 Записывает в cA[1] значение B[2]
940 Записывает в cB[1] значение 1
941 Объявляет — _fpt rh = sqrt_expr_.eval1(A+2, B+3) * get_sqrt(sqrt_expr_.eval2(cA, cB));
942 Записывает в cA[0] значение A[0]
943 Записывает в cB[0] значение B[0]
944 Записывает в cA[1] значение A[1]
945 Записывает в cB[1] значение B[1]
946 Записывает в cA[2] значение A[3]
947 Записывает в cB[2] значение 1
948 Объявляет — _fpt lh = sqrt_expr_.eval3(cA, cB);
949 Если ((!is_neg(lh) && !is_neg(rh)) || (!is_pos(lh) && !is_pos(rh)))
950   Возвращает lh + rh
951 Записывает в cA[0] значение A[3] * A[0] * 2
952 Записывает в cA[1] значение A[3] * A[1] * 2
953 Записывает в cA[2] значение A[0] * A[0] * B[0] + A[1] * A[1] * B[1] + A[3] * A[3] - A[2] * A[2] * B[2] * B[3]
955 Записывает в cA[3] значение A[0] * A[1] * 2 - A[2] * A[2] * B[3]
956 Записывает в cB[3] значение B[0] * B[1]
957 Объявляет — _fpt numer = sqrt_expr_evaluator_pss3<_int, _fpt>(cA, cB);
958 Возвращает numer / (lh - rh)
```

<a id="sym-1727722"></a>

## boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::sqrt_expr_evaluator_pss3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 965 · function

```
_fpt boost::polygon::detail::voronoi_predicates::mp_circle_formation_functor::sqrt_expr_evaluator_pss3(_int * A,_int * B)
```

AST · строки 965–978

```
966 Объявляет — _int cA[2], cB[2];
967 Объявляет — _fpt lh = sqrt_expr_.eval2(A, B);
968 Объявляет — _fpt rh = sqrt_expr_.eval2(A+2, B+2);
969 Если ((!is_neg(lh) && !is_neg(rh)) || (!is_pos(lh) && !is_pos(rh)))
970   Возвращает lh + rh
971 Записывает в cA[0] значение A[0] * A[0] * B[0] + A[1] * A[1] * B[1] - A[2] * A[2] - A[3] * A[3] * B[0] * B[1]
973 Записывает в cB[0] значение 1
974 Записывает в cA[1] значение (A[0] * A[1] - A[2] * A[3]) * 2
975 Записывает в cB[1] значение B[3]
976 Объявляет — _fpt numer = sqrt_expr_.eval2(cA, cB);
977 Возвращает numer / (lh - rh)
```

<a id="sym-1727723"></a>

## boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::ppp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 995 · function

```
void boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::ppp(const site_type & site1,const site_type & site2,const site_type & site3,circle_type & c_event)
```

AST · строки 995–1045

```
999 Объявляет — fpt_type dif_x1 = to_fpt(site1.x()) - to_fpt(site2.x());
1000 Объявляет — fpt_type dif_x2 = to_fpt(site2.x()) - to_fpt(site3.x());
1001 Объявляет — fpt_type dif_y1 = to_fpt(site1.y()) - to_fpt(site2.y());
1002 Объявляет — fpt_type dif_y2 = to_fpt(site2.y()) - to_fpt(site3.y());
1003 Объявляет — fpt_type orientation = robust_cross_product( static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(site2.x()), static_cast<int_x2_type>(site2.x()) - static_cast<int_x2_type>(site3.x()), static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(site2.y()), static_cast<int_x2_type>(site2.y()) - static_cast<int_x2_type>(site3.y()));
1012 Объявляет — robust_fpt_type inv_orientation(to_fpt(0.5) / orientation, to_fpt(2.0));
1013 Объявляет — fpt_type sum_x1 = to_fpt(site1.x()) + to_fpt(site2.x());
1014 Объявляет — fpt_type sum_x2 = to_fpt(site2.x()) + to_fpt(site3.x());
1015 Объявляет — fpt_type sum_y1 = to_fpt(site1.y()) + to_fpt(site2.y());
1016 Объявляет — fpt_type sum_y2 = to_fpt(site2.y()) + to_fpt(site3.y());
1017 Объявляет — fpt_type dif_x3 = to_fpt(site1.x()) - to_fpt(site3.x());
1018 Объявляет — fpt_type dif_y3 = to_fpt(site1.y()) - to_fpt(site3.y());
1019 Объявляет — robust_dif_type c_x, c_y;
1020 Обновляет c_x операцией += с robust_fpt_type(dif_x1 * sum_x1 * dif_y2, to_fpt(2.0))
1021 Обновляет c_x операцией += с robust_fpt_type(dif_y1 * sum_y1 * dif_y2, to_fpt(2.0))
1022 Обновляет c_x операцией -= с robust_fpt_type(dif_x2 * sum_x2 * dif_y1, to_fpt(2.0))
1023 Обновляет c_x операцией -= с robust_fpt_type(dif_y2 * sum_y2 * dif_y1, to_fpt(2.0))
1024 Обновляет c_y операцией += с robust_fpt_type(dif_x2 * sum_x2 * dif_x1, to_fpt(2.0))
1025 Обновляет c_y операцией += с robust_fpt_type(dif_y2 * sum_y2 * dif_x1, to_fpt(2.0))
1026 Обновляет c_y операцией -= с robust_fpt_type(dif_x1 * sum_x1 * dif_x2, to_fpt(2.0))
1027 Обновляет c_y операцией -= с robust_fpt_type(dif_y1 * sum_y1 * dif_x2, to_fpt(2.0))
1028 Объявляет — robust_dif_type lower_x(c_x);
1029 Обновляет lower_x операцией -= с robust_fpt_type(get_sqrt( (dif_x1 * dif_x1 + dif_y1 * dif_y1) * (dif_x2 * dif_x2 + dif_y2 * dif_y2) * (dif_x3 * dif_x3 + dif_y3 * dif_y3)), to_fpt(5.0))
1033 Записывает в c_event значение circle_type( c_x.dif().fpv() * inv_orientation.fpv(), c_y.dif().fpv() * inv_orientation.fpv(), lower_x.dif().fpv() * inv_orientation.fpv())
1037 Объявляет — bool recompute_c_x = c_x.dif().ulp() > ULPS;
1038 Объявляет — bool recompute_c_y = c_y.dif().ulp() > ULPS;
1039 Объявляет — bool recompute_lower_x = lower_x.dif().ulp() > ULPS;
1040 Если (recompute_c_x || recompute_c_y || recompute_lower_x)
1041   Вызывает exact_circle_formation_functor_.ppp( site1, site2, site3, c_event, recompute_c_x, recompute_c_y, recompute_lower_x)
```

<a id="sym-1727724"></a>

## boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::pps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 1047 · function

```
void boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::pps(const site_type & site1,const site_type & site2,const site_type & site3,int segment_index,circle_type & c_event)
```

AST · строки 1047–1132

```
1052 Объявляет — fpt_type line_a = to_fpt(site3.y1()) - to_fpt(site3.y0());
1053 Объявляет — fpt_type line_b = to_fpt(site3.x0()) - to_fpt(site3.x1());
1054 Объявляет — fpt_type vec_x = to_fpt(site2.y()) - to_fpt(site1.y());
1055 Объявляет — fpt_type vec_y = to_fpt(site1.x()) - to_fpt(site2.x());
1056 Объявляет — robust_fpt_type teta(robust_cross_product( static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0()), static_cast<int_x2_type>(site3.x0()) - static_cast<int_x2_type>(site3.x1()), static_cast<int_x2_type>(site2.x()) - static_cast<int_x2_type>(site1.x()), static_cast<int_x2_type>(site2.y()) - static_cast<int_x2_type>(site1.y())), to_fpt(1.0));
1065 Объявляет — robust_fpt_type A(robust_cross_product( static_cast<int_x2_type>(site3.y0()) - static_cast<int_x2_type>(site3.y1()), static_cast<int_x2_type>(site3.x0()) - static_cast<int_x2_type>(site3.x1()), static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site1.y()), static_cast<int_x2_type>(site3.x1()) - static_cast<int_x2_type>(site1.x())), to_fpt(1.0));
1074 Объявляет — robust_fpt_type B(robust_cross_product( static_cast<int_x2_type>(site3.y0()) - static_cast<int_x2_type>(site3.y1()), static_cast<int_x2_type>(site3.x0()) - static_cast<int_x2_type>(site3.x1()), static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site2.y()), static_cast<int_x2_type>(site3.x1()) - static_cast<int_x2_type>(site2.x())), to_fpt(1.0));
1083 Объявляет — robust_fpt_type denom(robust_cross_product( static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(site2.y()), static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(site2.x()), static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0()), static_cast<int_x2_type>(site3.x1()) - static_cast<int_x2_type>(site3.x0())), to_fpt(1.0));
1092 Объявляет — robust_fpt_type inv_segm_len(to_fpt(1.0) / get_sqrt(line_a * line_a + line_b * line_b), to_fpt(3.0));
1094 Объявляет — robust_dif_type t;
1095 Если (ot::eval(denom) == ot::COLLINEAR)
1096   Обновляет t операцией += с teta / (robust_fpt_type(to_fpt(8.0)) * A)
1097   Обновляет t операцией -= с A / (robust_fpt_type(to_fpt(2.0)) * teta)
1098 Иначе
1099   Объявляет — robust_fpt_type det = ((teta * teta + denom * denom) * A * B).sqrt();
1100   Если (segment_index == 2)
1101     Обновляет t операцией -= с det / (denom * denom)
1102   Иначе
1103     Обновляет t операцией += с det / (denom * denom)
1105   Обновляет t операцией += с teta * (A + B) / (robust_fpt_type(to_fpt(2.0)) * denom * denom)
1107 Объявляет — robust_dif_type c_x, c_y;
1108 Обновляет c_x операцией += с robust_fpt_type(to_fpt(0.5) * (to_fpt(site1.x()) + to_fpt(site2.x())))
1110 Обновляет c_x операцией += с robust_fpt_type(vec_x) * t
1111 Обновляет c_y операцией += с robust_fpt_type(to_fpt(0.5) * (to_fpt(site1.y()) + to_fpt(site2.y())))
1113 Обновляет c_y операцией += с robust_fpt_type(vec_y) * t
1114 Объявляет — robust_dif_type r, lower_x(c_x);
1115 Обновляет r операцией -= с robust_fpt_type(line_a) * robust_fpt_type(site3.x0())
1116 Обновляет r операцией -= с robust_fpt_type(line_b) * robust_fpt_type(site3.y0())
1117 Обновляет r операцией += с robust_fpt_type(line_a) * c_x
1118 Обновляет r операцией += с robust_fpt_type(line_b) * c_y
1119 Если (r.pos().fpv() < r.neg().fpv())
1120   Записывает в r значение -r
1121 Обновляет lower_x операцией += с r * inv_segm_len
1122 Записывает в c_event значение circle_type( c_x.dif().fpv(), c_y.dif().fpv(), lower_x.dif().fpv())
1124 Объявляет — bool recompute_c_x = c_x.dif().ulp() > ULPS;
1125 Объявляет — bool recompute_c_y = c_y.dif().ulp() > ULPS;
1126 Объявляет — bool recompute_lower_x = lower_x.dif().ulp() > ULPS;
1127 Если (recompute_c_x || recompute_c_y || recompute_lower_x)
1128   Вызывает exact_circle_formation_functor_.pps( site1, site2, site3, segment_index, c_event, recompute_c_x, recompute_c_y, recompute_lower_x)
```

<a id="sym-1727725"></a>

## boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::pss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 1134 · function

```
void boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::pss(const site_type & site1,const site_type & site2,const site_type & site3,int point_index,circle_type & c_event)
```

AST · строки 1134–1327

```
1139 Объявляет — const point_type& segm_start1 = site2.point1();
1140 Объявляет — const point_type& segm_end1 = site2.point0();
1141 Объявляет — const point_type& segm_start2 = site3.point0();
1142 Объявляет — const point_type& segm_end2 = site3.point1();
1143 Объявляет — fpt_type a1 = to_fpt(segm_end1.x()) - to_fpt(segm_start1.x());
1144 Объявляет — fpt_type b1 = to_fpt(segm_end1.y()) - to_fpt(segm_start1.y());
1145 Объявляет — fpt_type a2 = to_fpt(segm_end2.x()) - to_fpt(segm_start2.x());
1146 Объявляет — fpt_type b2 = to_fpt(segm_end2.y()) - to_fpt(segm_start2.y());
1147 Объявляет — bool recompute_c_x, recompute_c_y, recompute_lower_x;
1148 Объявляет — robust_fpt_type orientation(robust_cross_product( static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_end2.y()) - static_cast<int_x2_type>(segm_start2.y()), static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(segm_start2.x())), to_fpt(1.0));
1157 Если (ot::eval(orientation) == ot::COLLINEAR)
1158   Объявляет — robust_fpt_type a(a1 * a1 + b1 * b1, to_fpt(2.0));
1159   Объявляет — robust_fpt_type c(robust_cross_product( static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_start2.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_start2.x()) - static_cast<int_x2_type>(segm_start1.x())), to_fpt(1.0));
1168   Объявляет — robust_fpt_type det( robust_cross_product( static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(segm_start1.y())) * robust_cross_product( static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(site1.y()) - static_cast<int_x2_type>(segm_start2.y()), static_cast<int_x2_type>(site1.x()) - static_cast<int_x2_type>(segm_start2.x())), to_fpt(3.0));
1188   Объявляет — robust_dif_type t;
1189   Обновляет t операцией -= с robust_fpt_type(a1) * robust_fpt_type(( to_fpt(segm_start1.x()) + to_fpt(segm_start2.x())) * to_fpt(0.5) - to_fpt(site1.x()))
1192   Обновляет t операцией -= с robust_fpt_type(b1) * robust_fpt_type(( to_fpt(segm_start1.y()) + to_fpt(segm_start2.y())) * to_fpt(0.5) - to_fpt(site1.y()))
1195   Если (point_index == 2)
1196     Обновляет t операцией += с det.sqrt()
1197   Иначе
1198     Обновляет t операцией -= с det.sqrt()
1200   Обновляет t операцией /= с a
1201   Объявляет — robust_dif_type c_x, c_y;
1202   Обновляет c_x операцией += с robust_fpt_type(to_fpt(0.5) * ( to_fpt(segm_start1.x()) + to_fpt(segm_start2.x())))
1204   Обновляет c_x операцией += с robust_fpt_type(a1) * t
1205   Обновляет c_y операцией += с robust_fpt_type(to_fpt(0.5) * ( to_fpt(segm_start1.y()) + to_fpt(segm_start2.y())))
1207   Обновляет c_y операцией += с robust_fpt_type(b1) * t
1208   Объявляет — robust_dif_type lower_x(c_x);
1209   Если (is_neg(c))
1210     Обновляет lower_x операцией -= с robust_fpt_type(to_fpt(0.5)) * c / a.sqrt()
1211   Иначе
1212     Обновляет lower_x операцией += с robust_fpt_type(to_fpt(0.5)) * c / a.sqrt()
1214   Записывает в recompute_c_x значение c_x.dif().ulp() > ULPS
1215   Записывает в recompute_c_y значение c_y.dif().ulp() > ULPS
1216   Записывает в recompute_lower_x значение lower_x.dif().ulp() > ULPS
1217   Записывает в c_event значение circle_type(c_x.dif().fpv(), c_y.dif().fpv(), lower_x.dif().fpv())
1219 Иначе
1220   Объявляет — robust_fpt_type sqr_sum1(get_sqrt(a1 * a1 + b1 * b1), to_fpt(2.0));
1221   Объявляет — robust_fpt_type sqr_sum2(get_sqrt(a2 * a2 + b2 * b2), to_fpt(2.0));
1222   Объявляет — robust_fpt_type a(robust_cross_product( static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_start2.y()) - static_cast<int_x2_type>(segm_end2.y()), static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(segm_start2.x())), to_fpt(1.0));
1231   Если (!is_neg(a))
1232     Обновляет a операцией += с sqr_sum1 * sqr_sum2
1233   Иначе
1234     Записывает в a значение (orientation * orientation) / (sqr_sum1 * sqr_sum2 - a)
1236   Объявляет — robust_fpt_type or1(robust_cross_product( static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(site1.y()), static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(site1.x())), to_fpt(1.0));
1245   Объявляет — robust_fpt_type or2(robust_cross_product( static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(segm_start2.x()), static_cast<int_x2_type>(segm_end2.y()) - static_cast<int_x2_type>(segm_start2.y()), static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(site1.x()), static_cast<int_x2_type>(segm_end2.y()) - static_cast<int_x2_type>(site1.y())), to_fpt(1.0));
1254   Объявляет — robust_fpt_type det = robust_fpt_type(to_fpt(2.0)) * a * or1 * or2;
1255   Объявляет — robust_fpt_type c1(robust_cross_product( static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_end1.y()), static_cast<int_x2_type>(segm_end1.x())), to_fpt(1.0));
1262   Объявляет — robust_fpt_type c2(robust_cross_product( static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(segm_start2.x()), static_cast<int_x2_type>(segm_end2.y()) - static_cast<int_x2_type>(segm_start2.y()), static_cast<int_x2_type>(segm_end2.x()), static_cast<int_x2_type>(segm_end2.y())), to_fpt(1.0));
1269   Объявляет — robust_fpt_type inv_orientation = robust_fpt_type(to_fpt(1.0)) / orientation;
1271   Объявляет — robust_dif_type t, b, ix, iy;
1272   Обновляет ix операцией += с robust_fpt_type(a2) * c1 * inv_orientation
1273   Обновляет ix операцией += с robust_fpt_type(a1) * c2 * inv_orientation
1274   Обновляет iy операцией += с robust_fpt_type(b1) * c2 * inv_orientation
1275   Обновляет iy операцией += с robust_fpt_type(b2) * c1 * inv_orientation
1277   Обновляет b операцией += с ix * (robust_fpt_type(a1) * sqr_sum2)
1278   Обновляет b операцией += с ix * (robust_fpt_type(a2) * sqr_sum1)
1279   Обновляет b операцией += с iy * (robust_fpt_type(b1) * sqr_sum2)
1280   Обновляет b операцией += с iy * (robust_fpt_type(b2) * sqr_sum1)
1281   Обновляет b операцией -= с sqr_sum1 * robust_fpt_type(robust_cross_product( static_cast<int_x2_type>(segm_end2.x()) - static_cast<int_x2_type>(segm_start2.x()), static_cast<int_x2_type>(segm_end2.y()) - static_cast<int_x2_type>(segm_start2.y()), static_cast<int_x2_type>(-site1.y()), static_cast<int_x2_type>(site1.x())), to_fpt(1.0))
1288   Обновляет b операцией -= с sqr_sum2 * robust_fpt_type(robust_cross_product( static_cast<int_x2_type>(segm_end1.x()) - static_cast<int_x2_type>(segm_start1.x()), static_cast<int_x2_type>(segm_end1.y()) - static_cast<int_x2_type>(segm_start1.y()), static_cast<int_x2_type>(-site1.y()), static_cast<int_x2_type>(site1.x())), to_fpt(1.0))
1295   Обновляет t операцией -= с b
1296   Если (point_index == 2)
1297     Обновляет t операцией += с det.sqrt()
1298   Иначе
1299     Обновляет t операцией -= с det.sqrt()
1301   Обновляет t операцией /= с (a * a)
1302   Объявляет — robust_dif_type c_x(ix), c_y(iy);
1303   Обновляет c_x операцией += с t * (robust_fpt_type(a1) * sqr_sum2)
1304   Обновляет c_x операцией += с t * (robust_fpt_type(a2) * sqr_sum1)
1305   Обновляет c_y операцией += с t * (robust_fpt_type(b1) * sqr_sum2)
1306   Обновляет c_y операцией += с t * (robust_fpt_type(b2) * sqr_sum1)
1307   Если (t.pos().fpv() < t.neg().fpv())
1308     Записывает в t значение -t
1310   Объявляет — robust_dif_type lower_x(c_x);
1311   Если (is_neg(orientation))
1312     Обновляет lower_x операцией -= с t * orientation
1313   Иначе
1314     Обновляет lower_x операцией += с t * orientation
1316   Записывает в recompute_c_x значение c_x.dif().ulp() > ULPS
1317   Записывает в recompute_c_y значение c_y.dif().ulp() > ULPS
1318   Записывает в recompute_lower_x значение lower_x.dif().ulp() > ULPS
1319   Записывает в c_event значение circle_type( c_x.dif().fpv(), c_y.dif().fpv(), lower_x.dif().fpv())
1322 Если (recompute_c_x || recompute_c_y || recompute_lower_x)
1323   Вызывает exact_circle_formation_functor_.pss( site1, site2, site3, point_index, c_event, recompute_c_x, recompute_c_y, recompute_lower_x)
```

<a id="sym-1727726"></a>

## boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::sss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 1329 · function

```
void boost::polygon::detail::voronoi_predicates::lazy_circle_formation_functor::sss(const site_type & site1,const site_type & site2,const site_type & site3,circle_type & c_event)
```

AST · строки 1329–1426

```
1333 Объявляет — robust_fpt_type a1(to_fpt(site1.x1()) - to_fpt(site1.x0()));
1334 Объявляет — robust_fpt_type b1(to_fpt(site1.y1()) - to_fpt(site1.y0()));
1335 Объявляет — robust_fpt_type c1(robust_cross_product( site1.x0(), site1.y0(), site1.x1(), site1.y1()), to_fpt(1.0));
1339 Объявляет — robust_fpt_type a2(to_fpt(site2.x1()) - to_fpt(site2.x0()));
1340 Объявляет — robust_fpt_type b2(to_fpt(site2.y1()) - to_fpt(site2.y0()));
1341 Объявляет — robust_fpt_type c2(robust_cross_product( site2.x0(), site2.y0(), site2.x1(), site2.y1()), to_fpt(1.0));
1345 Объявляет — robust_fpt_type a3(to_fpt(site3.x1()) - to_fpt(site3.x0()));
1346 Объявляет — robust_fpt_type b3(to_fpt(site3.y1()) - to_fpt(site3.y0()));
1347 Объявляет — robust_fpt_type c3(robust_cross_product( site3.x0(), site3.y0(), site3.x1(), site3.y1()), to_fpt(1.0));
1351 Объявляет — robust_fpt_type len1 = (a1 * a1 + b1 * b1).sqrt();
1352 Объявляет — robust_fpt_type len2 = (a2 * a2 + b2 * b2).sqrt();
1353 Объявляет — robust_fpt_type len3 = (a3 * a3 + b3 * b3).sqrt();
1354 Объявляет — robust_fpt_type cross_12(robust_cross_product( static_cast<int_x2_type>(site1.x1()) - static_cast<int_x2_type>(site1.x0()), static_cast<int_x2_type>(site1.y1()) - static_cast<int_x2_type>(site1.y0()), static_cast<int_x2_type>(site2.x1()) - static_cast<int_x2_type>(site2.x0()), static_cast<int_x2_type>(site2.y1()) - static_cast<int_x2_type>(site2.y0())), to_fpt(1.0));
1363 Объявляет — robust_fpt_type cross_23(robust_cross_product( static_cast<int_x2_type>(site2.x1()) - static_cast<int_x2_type>(site2.x0()), static_cast<int_x2_type>(site2.y1()) - static_cast<int_x2_type>(site2.y0()), static_cast<int_x2_type>(site3.x1()) - static_cast<int_x2_type>(site3.x0()), static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0())), to_fpt(1.0));
1372 Объявляет — robust_fpt_type cross_31(robust_cross_product( static_cast<int_x2_type>(site3.x1()) - static_cast<int_x2_type>(site3.x0()), static_cast<int_x2_type>(site3.y1()) - static_cast<int_x2_type>(site3.y0()), static_cast<int_x2_type>(site1.x1()) - static_cast<int_x2_type>(site1.x0()), static_cast<int_x2_type>(site1.y1()) - static_cast<int_x2_type>(site1.y0())), to_fpt(1.0));
1383 Объявляет — robust_dif_type denom;
1384 Обновляет denom операцией += с cross_12 * len3
1385 Обновляет denom операцией += с cross_23 * len1
1386 Обновляет denom операцией += с cross_31 * len2
1389 Объявляет — robust_dif_type r;
1390 Обновляет r операцией -= с cross_12 * c3
1391 Обновляет r операцией -= с cross_23 * c1
1392 Обновляет r операцией -= с cross_31 * c2
1394 Объявляет — robust_dif_type c_x;
1395 Обновляет c_x операцией += с a1 * c2 * len3
1396 Обновляет c_x операцией -= с a2 * c1 * len3
1397 Обновляет c_x операцией += с a2 * c3 * len1
1398 Обновляет c_x операцией -= с a3 * c2 * len1
1399 Обновляет c_x операцией += с a3 * c1 * len2
1400 Обновляет c_x операцией -= с a1 * c3 * len2
1402 Объявляет — robust_dif_type c_y;
1403 Обновляет c_y операцией += с b1 * c2 * len3
1404 Обновляет c_y операцией -= с b2 * c1 * len3
1405 Обновляет c_y операцией += с b2 * c3 * len1
1406 Обновляет c_y операцией -= с b3 * c2 * len1
1407 Обновляет c_y операцией += с b3 * c1 * len2
1408 Обновляет c_y операцией -= с b1 * c3 * len2
1410 Объявляет — robust_dif_type lower_x = c_x + r;
1412 Объявляет — robust_fpt_type denom_dif = denom.dif();
1413 Объявляет — robust_fpt_type c_x_dif = c_x.dif() / denom_dif;
1414 Объявляет — robust_fpt_type c_y_dif = c_y.dif() / denom_dif;
1415 Объявляет — robust_fpt_type lower_x_dif = lower_x.dif() / denom_dif;
1417 Объявляет — bool recompute_c_x = c_x_dif.ulp() > ULPS;
1418 Объявляет — bool recompute_c_y = c_y_dif.ulp() > ULPS;
1419 Объявляет — bool recompute_lower_x = lower_x_dif.ulp() > ULPS;
1420 Записывает в c_event значение circle_type(c_x_dif.fpv(), c_y_dif.fpv(), lower_x_dif.fpv())
1421 Если (recompute_c_x || recompute_c_y || recompute_lower_x)
1422   Вызывает exact_circle_formation_functor_.sss( site1, site2, site3, c_event, recompute_c_x, recompute_c_y, recompute_lower_x)
```

<a id="sym-1727727"></a>

## boost::polygon::detail::voronoi_predicates::circle_formation_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 1447 · function

```
bool boost::polygon::detail::voronoi_predicates::circle_formation_predicate::operator ()(const site_type & site1,const site_type & site2,const site_type & site3,circle_type & circle)
```

AST · строки 1447–1508

```
1449 Если (!site1.is_segment())
1450   Если (!site2.is_segment())
1451     Если (!site3.is_segment())
1453       Если (!circle_existence_predicate_.ppp(site1, site2, site3))
1454         Возвращает false
1455       Вызывает circle_formation_functor_.ppp(site1, site2, site3, circle)
1456     Иначе
1458       Если (!circle_existence_predicate_.pps(site1, site2, site3, 3))
1459         Возвращает false
1460       Вызывает circle_formation_functor_.pps(site1, site2, site3, 3, circle)
1462   Иначе
1463     Если (!site3.is_segment())
1465       Если (!circle_existence_predicate_.pps(site1, site3, site2, 2))
1466         Возвращает false
1467       Вызывает circle_formation_functor_.pps(site1, site3, site2, 2, circle)
1468     Иначе
1470       Если (!circle_existence_predicate_.pss(site1, site2, site3, 1))
1471         Возвращает false
1472       Вызывает circle_formation_functor_.pss(site1, site2, site3, 1, circle)
1475 Иначе
1476   Если (!site2.is_segment())
1477     Если (!site3.is_segment())
1479       Если (!circle_existence_predicate_.pps(site2, site3, site1, 1))
1480         Возвращает false
1481       Вызывает circle_formation_functor_.pps(site2, site3, site1, 1, circle)
1482     Иначе
1484       Если (!circle_existence_predicate_.pss(site2, site1, site3, 2))
1485         Возвращает false
1486       Вызывает circle_formation_functor_.pss(site2, site1, site3, 2, circle)
1488   Иначе
1489     Если (!site3.is_segment())
1491       Если (!circle_existence_predicate_.pss(site3, site1, site2, 3))
1492         Возвращает false
1493       Вызывает circle_formation_functor_.pss(site3, site1, site2, 3, circle)
1494     Иначе
1496       Если (!circle_existence_predicate_.sss(site1, site2, site3))
1497         Возвращает false
1498       Вызывает circle_formation_functor_.sss(site1, site2, site3, circle)
1502 Если (lies_outside_vertical_segment(circle, site1) || lies_outside_vertical_segment(circle, site2) || lies_outside_vertical_segment(circle, site3))
1505   Возвращает false
1507 Возвращает true
```

<a id="sym-1727728"></a>

## boost::polygon::detail::voronoi_predicates::circle_formation_predicate::lies_outside_vertical_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_predicates.hpp, строка 1511 · function

```
bool boost::polygon::detail::voronoi_predicates::circle_formation_predicate::lies_outside_vertical_segment(const circle_type & c,const site_type & s)
```

AST · строки 1511–1520

```
1513 Если (!s.is_segment() || !is_vertical(s))
1514   Возвращает false
1516 Объявляет — fpt_type y0 = to_fpt(s.is_inverse() ? s.y1() : s.y0());
1517 Объявляет — fpt_type y1 = to_fpt(s.is_inverse() ? s.y0() : s.y1());
1518 Возвращает ulp_cmp(c.y(), y0, ULPS) == ulp_cmp_type::LESS || ulp_cmp(c.y(), y1, ULPS) == ulp_cmp_type::MORE
```

<a id="sym-1727729"></a>

## boost::polygon::detail::get_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 60 · function

```
T boost::polygon::detail::get_sqrt(const T & that)
```

AST · строки 60–62

```
61 Возвращает (std::sqrt)(that)
```

<a id="sym-1727730"></a>

## boost::polygon::detail::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 65 · function

```
bool boost::polygon::detail::is_pos(const T & that)
```

Результат определяет оператор > для левого операнда that и правого операнда 0.

AST · строки 65–67

```
66 Возвращает that > 0
```

<a id="sym-1727731"></a>

## boost::polygon::detail::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 70 · function

```
bool boost::polygon::detail::is_neg(const T & that)
```

Результат определяет оператор < для левого операнда that и правого операнда 0.

AST · строки 70–72

```
71 Возвращает that < 0
```

<a id="sym-1727732"></a>

## boost::polygon::detail::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 75 · function

```
bool boost::polygon::detail::is_zero(const T & that)
```

Результат определяет оператор == для левого операнда that и правого операнда 0.

AST · строки 75–77

```
76 Возвращает that == 0
```

<a id="sym-1727733"></a>

## boost::polygon::detail::robust_fpt::robust_fpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 90 · function

```
boost::polygon::detail::robust_fpt::robust_fpt()
```

AST · строки 90–90

```
90 Инициализирует — : fpv_(0.0), re_(0.0)
90 Пустое тело функции.
```

<a id="sym-1727734"></a>

## boost::polygon::detail::robust_fpt::robust_fpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 91 · function

```
boost::polygon::detail::robust_fpt::robust_fpt(floating_point_type fpv)
```

AST · строки 91–92

```
91 Инициализирует — : fpv_(fpv), re_(0.0)
92 Пустое тело функции.
```

<a id="sym-1727735"></a>

## boost::polygon::detail::robust_fpt::robust_fpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 93 · function

```
boost::polygon::detail::robust_fpt::robust_fpt(floating_point_type fpv,relative_error_type error)
```

AST · строки 93–94

```
93 Инициализирует — : fpv_(fpv), re_(error)
94 Пустое тело функции.
```

<a id="sym-1727736"></a>

## boost::polygon::detail::robust_fpt::fpv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 96 · function

```
floating_point_type boost::polygon::detail::robust_fpt::fpv() const
```

AST · строки 96–96

```
96 Возвращает fpv_
```

<a id="sym-1727737"></a>

## boost::polygon::detail::robust_fpt::re

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 97 · function

```
relative_error_type boost::polygon::detail::robust_fpt::re() const
```

AST · строки 97–97

```
97 Возвращает re_
```

<a id="sym-1727738"></a>

## boost::polygon::detail::robust_fpt::ulp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 98 · function

```
relative_error_type boost::polygon::detail::robust_fpt::ulp() const
```

AST · строки 98–98

```
98 Возвращает re_
```

<a id="sym-1727739"></a>

## boost::polygon::detail::robust_fpt::has_pos_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 100 · function

```
bool boost::polygon::detail::robust_fpt::has_pos_value() const
```

Возвращает результат is_pos с аргументами fpv_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает is_pos(fpv_)
```

<a id="sym-1727740"></a>

## boost::polygon::detail::robust_fpt::has_neg_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 104 · function

```
bool boost::polygon::detail::robust_fpt::has_neg_value() const
```

Возвращает результат is_neg с аргументами fpv_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–106

```
105 Возвращает is_neg(fpv_)
```

<a id="sym-1727741"></a>

## boost::polygon::detail::robust_fpt::has_zero_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 108 · function

```
bool boost::polygon::detail::robust_fpt::has_zero_value() const
```

Возвращает результат is_zero с аргументами fpv_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает is_zero(fpv_)
```

<a id="sym-1727742"></a>

## boost::polygon::detail::robust_fpt::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 112 · function

```
robust_fpt boost::polygon::detail::robust_fpt::operator -() const
```

Возвращает результат robust_fpt с аргументами -fpv_, re_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–114

```
113 Возвращает robust_fpt(-fpv_, re_)
```

<a id="sym-1727743"></a>

## boost::polygon::detail::robust_fpt::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 116 · function

```
robust_fpt & boost::polygon::detail::robust_fpt::operator +=(const robust_fpt & that)
```

Границы Ctags · строки 116–130

```
117 Объявляет — floating_point_type fpv = this->fpv_ + that.fpv_;
118 Если ((!is_neg(this->fpv_) && !is_neg(that.fpv_)) || (!is_pos(this->fpv_) && !is_pos(that.fpv_)))
120   Записывает в this->re_ значение (std::max)(this->re_, that.re_) + ROUNDING_ERROR
121 Иначе
122   Объявляет — floating_point_type temp = (this->fpv_ * this->re_ - that.fpv_ * that.re_) / fpv;
124   Если (is_neg(temp))
125     Записывает в temp значение -temp
126   Записывает в this->re_ значение temp + ROUNDING_ERROR
128 Записывает в this->fpv_ значение fpv
129 Возвращает *this
```

<a id="sym-1727744"></a>

## boost::polygon::detail::robust_fpt::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 132 · function

```
robust_fpt & boost::polygon::detail::robust_fpt::operator -=(const robust_fpt & that)
```

Границы Ctags · строки 132–146

```
133 Объявляет — floating_point_type fpv = this->fpv_ - that.fpv_;
134 Если ((!is_neg(this->fpv_) && !is_pos(that.fpv_)) || (!is_pos(this->fpv_) && !is_neg(that.fpv_)))
136   Записывает в this->re_ значение (std::max)(this->re_, that.re_) + ROUNDING_ERROR
137 Иначе
138   Объявляет — floating_point_type temp = (this->fpv_ * this->re_ + that.fpv_ * that.re_) / fpv;
140   Если (is_neg(temp))
141     Записывает в temp значение -temp
142   Записывает в this->re_ значение temp + ROUNDING_ERROR
144 Записывает в this->fpv_ значение fpv
145 Возвращает *this
```

<a id="sym-1727745"></a>

## boost::polygon::detail::robust_fpt::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 148 · function

```
robust_fpt & boost::polygon::detail::robust_fpt::operator *=(const robust_fpt & that)
```

Границы Ctags · строки 148–152

```
149 Обновляет this->re_ операцией += с that.re_ + ROUNDING_ERROR
150 Обновляет this->fpv_ операцией *= с that.fpv_
151 Возвращает *this
```

<a id="sym-1727746"></a>

## boost::polygon::detail::robust_fpt::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 154 · function

```
robust_fpt & boost::polygon::detail::robust_fpt::operator /=(const robust_fpt & that)
```

Границы Ctags · строки 154–158

```
155 Обновляет this->re_ операцией += с that.re_ + ROUNDING_ERROR
156 Обновляет this->fpv_ операцией /= с that.fpv_
157 Возвращает *this
```

<a id="sym-1727747"></a>

## boost::polygon::detail::robust_fpt::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 160 · function

```
robust_fpt boost::polygon::detail::robust_fpt::operator +(const robust_fpt & that) const
```

AST · строки 160–174

```
161 Объявляет — floating_point_type fpv = this->fpv_ + that.fpv_;
162 Объявляет — relative_error_type re;
163 Если ((!is_neg(this->fpv_) && !is_neg(that.fpv_)) || (!is_pos(this->fpv_) && !is_pos(that.fpv_)))
165   Записывает в re значение (std::max)(this->re_, that.re_) + ROUNDING_ERROR
166 Иначе
167   Объявляет — floating_point_type temp = (this->fpv_ * this->re_ - that.fpv_ * that.re_) / fpv;
169   Если (is_neg(temp))
170     Записывает в temp значение -temp
171   Записывает в re значение temp + ROUNDING_ERROR
173 Возвращает robust_fpt(fpv, re)
```

<a id="sym-1727748"></a>

## boost::polygon::detail::robust_fpt::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 176 · function

```
robust_fpt boost::polygon::detail::robust_fpt::operator -(const robust_fpt & that) const
```

AST · строки 176–190

```
177 Объявляет — floating_point_type fpv = this->fpv_ - that.fpv_;
178 Объявляет — relative_error_type re;
179 Если ((!is_neg(this->fpv_) && !is_pos(that.fpv_)) || (!is_pos(this->fpv_) && !is_neg(that.fpv_)))
181   Записывает в re значение (std::max)(this->re_, that.re_) + ROUNDING_ERROR
182 Иначе
183   Объявляет — floating_point_type temp = (this->fpv_ * this->re_ + that.fpv_ * that.re_) / fpv;
185   Если (is_neg(temp))
186     Записывает в temp значение -temp
187   Записывает в re значение temp + ROUNDING_ERROR
189 Возвращает robust_fpt(fpv, re)
```

<a id="sym-1727749"></a>

## boost::polygon::detail::robust_fpt::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 192 · function

```
robust_fpt boost::polygon::detail::robust_fpt::operator *(const robust_fpt & that) const
```

AST · строки 192–196

```
193 Объявляет — floating_point_type fpv = this->fpv_ * that.fpv_;
194 Объявляет — relative_error_type re = this->re_ + that.re_ + ROUNDING_ERROR;
195 Возвращает robust_fpt(fpv, re)
```

<a id="sym-1727750"></a>

## boost::polygon::detail::robust_fpt::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 198 · function

```
robust_fpt boost::polygon::detail::robust_fpt::operator /(const robust_fpt & that) const
```

AST · строки 198–202

```
199 Объявляет — floating_point_type fpv = this->fpv_ / that.fpv_;
200 Объявляет — relative_error_type re = this->re_ + that.re_ + ROUNDING_ERROR;
201 Возвращает robust_fpt(fpv, re)
```

<a id="sym-1727751"></a>

## boost::polygon::detail::robust_fpt::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 204 · function

```
robust_fpt boost::polygon::detail::robust_fpt::sqrt() const
```

AST · строки 204–208

```
205 Возвращает robust_fpt(get_sqrt(fpv_), re_ * static_cast<relative_error_type>(0.5) + ROUNDING_ERROR)
```

<a id="sym-1727752"></a>

## boost::polygon::detail::get_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 216 · function

```
robust_fpt<T> boost::polygon::detail::get_sqrt(const robust_fpt<T> & that)
```

Возвращает результат that.sqrt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает that.sqrt()
```

<a id="sym-1727753"></a>

## boost::polygon::detail::is_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 221 · function

```
bool boost::polygon::detail::is_pos(const robust_fpt<T> & that)
```

Возвращает результат that.has_pos_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает that.has_pos_value()
```

<a id="sym-1727754"></a>

## boost::polygon::detail::is_neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 226 · function

```
bool boost::polygon::detail::is_neg(const robust_fpt<T> & that)
```

Возвращает результат that.has_neg_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
227 Возвращает that.has_neg_value()
```

<a id="sym-1727755"></a>

## boost::polygon::detail::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 231 · function

```
bool boost::polygon::detail::is_zero(const robust_fpt<T> & that)
```

Возвращает результат that.has_zero_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–233

```
232 Возвращает that.has_zero_value()
```

<a id="sym-1727756"></a>

## boost::polygon::detail::robust_dif::robust_dif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 243 · function

```
boost::polygon::detail::robust_dif::robust_dif()
```

AST · строки 243–245

```
243 Инициализирует — : positive_sum_(0), negative_sum_(0)
245 Пустое тело функции.
```

<a id="sym-1727757"></a>

## boost::polygon::detail::robust_dif::robust_dif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 247 · function

```
boost::polygon::detail::robust_dif::robust_dif(const T & value)
```

AST · строки 247–249

```
247 Инициализирует — : positive_sum_((value > 0)?value:0), negative_sum_((value < 0)?-value:0)
249 Пустое тело функции.
```

<a id="sym-1727758"></a>

## boost::polygon::detail::robust_dif::robust_dif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 251 · function

```
boost::polygon::detail::robust_dif::robust_dif(const T & pos,const T & neg)
```

AST · строки 251–253

```
251 Инициализирует — : positive_sum_(pos), negative_sum_(neg)
253 Пустое тело функции.
```

<a id="sym-1727759"></a>

## boost::polygon::detail::robust_dif::dif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 255 · function

```
T boost::polygon::detail::robust_dif::dif() const
```

AST · строки 255–257

```
256 Возвращает positive_sum_ - negative_sum_
```

<a id="sym-1727760"></a>

## boost::polygon::detail::robust_dif::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 259 · function

```
T boost::polygon::detail::robust_dif::pos() const
```

AST · строки 259–261

```
260 Возвращает positive_sum_
```

<a id="sym-1727761"></a>

## boost::polygon::detail::robust_dif::neg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 263 · function

```
T boost::polygon::detail::robust_dif::neg() const
```

AST · строки 263–265

```
264 Возвращает negative_sum_
```

<a id="sym-1727762"></a>

## boost::polygon::detail::robust_dif::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 267 · function

```
robust_dif<T> boost::polygon::detail::robust_dif::operator -() const
```

Возвращает результат robust_dif с аргументами negative_sum_, positive_sum_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–269

```
268 Возвращает robust_dif(negative_sum_, positive_sum_)
```

<a id="sym-1727763"></a>

## boost::polygon::detail::robust_dif::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 271 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator +=(const T & val)
```

Границы Ctags · строки 271–277

```
272 Если (!is_neg(val))
273   Обновляет positive_sum_ операцией += с val
274 Иначе
275   Обновляет negative_sum_ операцией -= с val
276 Возвращает *this
```

<a id="sym-1727764"></a>

## boost::polygon::detail::robust_dif::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 279 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator +=(const robust_dif<T> & that)
```

Границы Ctags · строки 279–283

```
280 Обновляет positive_sum_ операцией += с that.positive_sum_
281 Обновляет negative_sum_ операцией += с that.negative_sum_
282 Возвращает *this
```

<a id="sym-1727765"></a>

## boost::polygon::detail::robust_dif::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 285 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator -=(const T & val)
```

Границы Ctags · строки 285–291

```
286 Если (!is_neg(val))
287   Обновляет negative_sum_ операцией += с val
288 Иначе
289   Обновляет positive_sum_ операцией -= с val
290 Возвращает *this
```

<a id="sym-1727766"></a>

## boost::polygon::detail::robust_dif::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 293 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator -=(const robust_dif<T> & that)
```

Границы Ctags · строки 293–297

```
294 Обновляет positive_sum_ операцией += с that.negative_sum_
295 Обновляет negative_sum_ операцией += с that.positive_sum_
296 Возвращает *this
```

<a id="sym-1727767"></a>

## boost::polygon::detail::robust_dif::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 299 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator *=(const T & val)
```

Границы Ctags · строки 299–309

```
300 Если (!is_neg(val))
301   Обновляет positive_sum_ операцией *= с val
302   Обновляет negative_sum_ операцией *= с val
303 Иначе
304   Обновляет positive_sum_ операцией *= с -val
305   Обновляет negative_sum_ операцией *= с -val
306   Вызывает swap()
308 Возвращает *this
```

<a id="sym-1727768"></a>

## boost::polygon::detail::robust_dif::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 311 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator *=(const robust_dif<T> & that)
```

Границы Ctags · строки 311–319

```
312 Объявляет — T positive_sum = this->positive_sum_ * that.positive_sum_ + this->negative_sum_ * that.negative_sum_;
314 Объявляет — T negative_sum = this->positive_sum_ * that.negative_sum_ + this->negative_sum_ * that.positive_sum_;
316 Записывает в positive_sum_ значение positive_sum
317 Записывает в negative_sum_ значение negative_sum
318 Возвращает *this
```

<a id="sym-1727769"></a>

## boost::polygon::detail::robust_dif::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 321 · function

```
robust_dif<T> & boost::polygon::detail::robust_dif::operator /=(const T & val)
```

Границы Ctags · строки 321–331

```
322 Если (!is_neg(val))
323   Обновляет positive_sum_ операцией /= с val
324   Обновляет negative_sum_ операцией /= с val
325 Иначе
326   Обновляет positive_sum_ операцией /= с -val
327   Обновляет negative_sum_ операцией /= с -val
328   Вызывает swap()
330 Возвращает *this
```

<a id="sym-1727770"></a>

## boost::polygon::detail::robust_dif::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 334 · function

```
void boost::polygon::detail::robust_dif::swap()
```

AST · строки 334–336

```
335 Операция — (std::swap)(positive_sum_, negative_sum_)
```

<a id="sym-1727771"></a>

## boost::polygon::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 343 · function

```
robust_dif<T> boost::polygon::detail::operator +(const robust_dif<T> & lhs,const robust_dif<T> & rhs)
```

AST · строки 343–346

```
345 Возвращает robust_dif<T>(lhs.pos() + rhs.pos(), lhs.neg() + rhs.neg())
```

<a id="sym-1727772"></a>

## boost::polygon::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 349 · function

```
robust_dif<T> boost::polygon::detail::operator +(const robust_dif<T> & lhs,const T & rhs)
```

AST · строки 349–355

```
350 Если (!is_neg(rhs))
351   Возвращает robust_dif<T>(lhs.pos() + rhs, lhs.neg())
352 Иначе
353   Возвращает robust_dif<T>(lhs.pos(), lhs.neg() - rhs)
```

<a id="sym-1727773"></a>

## boost::polygon::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 358 · function

```
robust_dif<T> boost::polygon::detail::operator +(const T & lhs,const robust_dif<T> & rhs)
```

AST · строки 358–364

```
359 Если (!is_neg(lhs))
360   Возвращает robust_dif<T>(lhs + rhs.pos(), rhs.neg())
361 Иначе
362   Возвращает robust_dif<T>(rhs.pos(), rhs.neg() - lhs)
```

<a id="sym-1727774"></a>

## boost::polygon::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 367 · function

```
robust_dif<T> boost::polygon::detail::operator -(const robust_dif<T> & lhs,const robust_dif<T> & rhs)
```

AST · строки 367–370

```
369 Возвращает robust_dif<T>(lhs.pos() + rhs.neg(), lhs.neg() + rhs.pos())
```

<a id="sym-1727775"></a>

## boost::polygon::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 373 · function

```
robust_dif<T> boost::polygon::detail::operator -(const robust_dif<T> & lhs,const T & rhs)
```

AST · строки 373–379

```
374 Если (!is_neg(rhs))
375   Возвращает robust_dif<T>(lhs.pos(), lhs.neg() + rhs)
376 Иначе
377   Возвращает robust_dif<T>(lhs.pos() - rhs, lhs.neg())
```

<a id="sym-1727776"></a>

## boost::polygon::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 382 · function

```
robust_dif<T> boost::polygon::detail::operator -(const T & lhs,const robust_dif<T> & rhs)
```

AST · строки 382–388

```
383 Если (!is_neg(lhs))
384   Возвращает robust_dif<T>(lhs + rhs.neg(), rhs.pos())
385 Иначе
386   Возвращает robust_dif<T>(rhs.neg(), rhs.pos() - lhs)
```

<a id="sym-1727777"></a>

## boost::polygon::detail::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 391 · function

```
robust_dif<T> boost::polygon::detail::operator *(const robust_dif<T> & lhs,const robust_dif<T> & rhs)
```

AST · строки 391–396

```
393 Объявляет — T res_pos = lhs.pos() * rhs.pos() + lhs.neg() * rhs.neg();
394 Объявляет — T res_neg = lhs.pos() * rhs.neg() + lhs.neg() * rhs.pos();
395 Возвращает robust_dif<T>(res_pos, res_neg)
```

<a id="sym-1727778"></a>

## boost::polygon::detail::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 399 · function

```
robust_dif<T> boost::polygon::detail::operator *(const robust_dif<T> & lhs,const T & val)
```

AST · строки 399–405

```
400 Если (!is_neg(val))
401   Возвращает robust_dif<T>(lhs.pos() * val, lhs.neg() * val)
402 Иначе
403   Возвращает robust_dif<T>(-lhs.neg() * val, -lhs.pos() * val)
```

<a id="sym-1727779"></a>

## boost::polygon::detail::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 408 · function

```
robust_dif<T> boost::polygon::detail::operator *(const T & val,const robust_dif<T> & rhs)
```

AST · строки 408–414

```
409 Если (!is_neg(val))
410   Возвращает robust_dif<T>(val * rhs.pos(), val * rhs.neg())
411 Иначе
412   Возвращает robust_dif<T>(-val * rhs.neg(), -val * rhs.pos())
```

<a id="sym-1727780"></a>

## boost::polygon::detail::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 417 · function

```
robust_dif<T> boost::polygon::detail::operator /(const robust_dif<T> & lhs,const T & val)
```

AST · строки 417–423

```
418 Если (!is_neg(val))
419   Возвращает robust_dif<T>(lhs.pos() / val, lhs.neg() / val)
420 Иначе
421   Возвращает robust_dif<T>(-lhs.neg() / val, -lhs.pos() / val)
```

<a id="sym-1727781"></a>

## boost::polygon::detail::robust_sqrt_expr::eval1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 440 · function

```
_fpt boost::polygon::detail::robust_sqrt_expr::eval1(_int * A,_int * B)
```

AST · строки 440–444

```
441 Объявляет — _fpt a = convert(A[0]);
442 Объявляет — _fpt b = convert(B[0]);
443 Возвращает a * get_sqrt(b)
```

<a id="sym-1727782"></a>

## boost::polygon::detail::robust_sqrt_expr::eval2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 448 · function

```
_fpt boost::polygon::detail::robust_sqrt_expr::eval2(_int * A,_int * B)
```

AST · строки 448–455

```
449 Объявляет — _fpt a = eval1(A, B);
450 Объявляет — _fpt b = eval1(A + 1, B + 1);
451 Если ((!is_neg(a) && !is_neg(b)) || (!is_pos(a) && !is_pos(b)))
453   Возвращает a + b
454 Возвращает convert(A[0] * A[0] * B[0] - A[1] * A[1] * B[1]) / (a - b)
```

<a id="sym-1727783"></a>

## boost::polygon::detail::robust_sqrt_expr::eval3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 459 · function

```
_fpt boost::polygon::detail::robust_sqrt_expr::eval3(_int * A,_int * B)
```

AST · строки 459–470

```
460 Объявляет — _fpt a = eval2(A, B);
461 Объявляет — _fpt b = eval1(A + 2, B + 2);
462 Если ((!is_neg(a) && !is_neg(b)) || (!is_pos(a) && !is_pos(b)))
464   Возвращает a + b
465 Записывает в tA[3] значение A[0] * A[0] * B[0] + A[1] * A[1] * B[1] - A[2] * A[2] * B[2]
466 Записывает в tB[3] значение 1
467 Записывает в tA[4] значение A[0] * A[1] * 2
468 Записывает в tB[4] значение B[0] * B[1]
469 Возвращает eval2(tA + 3, tB + 3) / (a - b)
```

<a id="sym-1727784"></a>

## boost::polygon::detail::robust_sqrt_expr::eval4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_robust_fpt.hpp, строка 476 · function

```
_fpt boost::polygon::detail::robust_sqrt_expr::eval4(_int * A,_int * B)
```

AST · строки 476–490

```
477 Объявляет — _fpt a = eval2(A, B);
478 Объявляет — _fpt b = eval2(A + 2, B + 2);
479 Если ((!is_neg(a) && !is_neg(b)) || (!is_pos(a) && !is_pos(b)))
481   Возвращает a + b
482 Записывает в tA[0] значение A[0] * A[0] * B[0] + A[1] * A[1] * B[1] - A[2] * A[2] * B[2] - A[3] * A[3] * B[3]
484 Записывает в tB[0] значение 1
485 Записывает в tA[1] значение A[0] * A[1] * 2
486 Записывает в tB[1] значение B[0] * B[1]
487 Записывает в tA[2] значение A[2] * A[3] * -2
488 Записывает в tB[2] значение B[2] * B[3]
489 Возвращает eval3(tA, tB) / (a - b)
```

<a id="sym-1727785"></a>

## boost::polygon::detail::point_2d::point_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 28 · function

```
boost::polygon::detail::point_2d::point_2d()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1727786"></a>

## boost::polygon::detail::point_2d::point_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 30 · function

```
boost::polygon::detail::point_2d::point_2d(coordinate_type x,coordinate_type y)
```

AST · строки 30–32

```
30 Инициализирует — : x_(x), y_(y)
32 Пустое тело функции.
```

<a id="sym-1727787"></a>

## boost::polygon::detail::point_2d::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 34 · function

```
bool boost::polygon::detail::point_2d::operator ==(const point_2d & that) const
```

AST · строки 34–36

```
35 Возвращает (this->x_ == that.x()) && (this->y_ == that.y())
```

<a id="sym-1727788"></a>

## boost::polygon::detail::point_2d::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 38 · function

```
bool boost::polygon::detail::point_2d::operator !=(const point_2d & that) const
```

AST · строки 38–40

```
39 Возвращает (this->x_ != that.x()) || (this->y_ != that.y())
```

<a id="sym-1727789"></a>

## boost::polygon::detail::point_2d::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 42 · function

```
coordinate_type boost::polygon::detail::point_2d::x() const
```

AST · строки 42–44

```
43 Возвращает x_
```

<a id="sym-1727790"></a>

## boost::polygon::detail::point_2d::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 46 · function

```
coordinate_type boost::polygon::detail::point_2d::y() const
```

AST · строки 46–48

```
47 Возвращает y_
```

<a id="sym-1727791"></a>

## boost::polygon::detail::point_2d::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 50 · function

```
point_2d & boost::polygon::detail::point_2d::x(coordinate_type x)
```

Границы Ctags · строки 50–53

```
51 Записывает в x_ значение x
52 Возвращает *this
```

<a id="sym-1727792"></a>

## boost::polygon::detail::point_2d::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 55 · function

```
point_2d & boost::polygon::detail::point_2d::y(coordinate_type y)
```

Границы Ctags · строки 55–58

```
56 Записывает в y_ значение y
57 Возвращает *this
```

<a id="sym-1727793"></a>

## boost::polygon::detail::site_event::site_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 92 · function

```
boost::polygon::detail::site_event::site_event()
```

AST · строки 92–96

```
92 Инициализирует — : point0_(0, 0), point1_(0, 0), sorted_index_(0), flags_(0)
96 Пустое тело функции.
```

<a id="sym-1727794"></a>

## boost::polygon::detail::site_event::site_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 98 · function

```
boost::polygon::detail::site_event::site_event(coordinate_type x,coordinate_type y)
```

AST · строки 98–102

```
98 Инициализирует — : point0_(x, y), point1_(x, y), sorted_index_(0), flags_(0)
102 Пустое тело функции.
```

<a id="sym-1727795"></a>

## boost::polygon::detail::site_event::site_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 104 · function

```
boost::polygon::detail::site_event::site_event(const point_type & point)
```

AST · строки 104–108

```
104 Инициализирует — : point0_(point), point1_(point), sorted_index_(0), flags_(0)
108 Пустое тело функции.
```

<a id="sym-1727796"></a>

## boost::polygon::detail::site_event::site_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 110 · function

```
boost::polygon::detail::site_event::site_event(coordinate_type x1,coordinate_type y1,coordinate_type x2,coordinate_type y2)
```

AST · строки 110–115

```
111 Инициализирует — : point0_(x1, y1), point1_(x2, y2), sorted_index_(0), flags_(0)
115 Пустое тело функции.
```

<a id="sym-1727797"></a>

## boost::polygon::detail::site_event::site_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 117 · function

```
boost::polygon::detail::site_event::site_event(const point_type & point1,const point_type & point2)
```

AST · строки 117–121

```
117 Инициализирует — : point0_(point1), point1_(point2), sorted_index_(0), flags_(0)
121 Пустое тело функции.
```

<a id="sym-1727798"></a>

## boost::polygon::detail::site_event::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 123 · function

```
bool boost::polygon::detail::site_event::operator ==(const site_event & that) const
```

AST · строки 123–126

```
124 Возвращает (this->point0_ == that.point0_) && (this->point1_ == that.point1_)
```

<a id="sym-1727799"></a>

## boost::polygon::detail::site_event::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 128 · function

```
bool boost::polygon::detail::site_event::operator !=(const site_event & that) const
```

AST · строки 128–131

```
129 Возвращает (this->point0_ != that.point0_) || (this->point1_ != that.point1_)
```

<a id="sym-1727800"></a>

## boost::polygon::detail::site_event::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 133 · function

```
coordinate_type boost::polygon::detail::site_event::x() const
```

Возвращает результат point0_.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает point0_.x()
```

<a id="sym-1727801"></a>

## boost::polygon::detail::site_event::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 137 · function

```
coordinate_type boost::polygon::detail::site_event::y() const
```

Возвращает результат point0_.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает point0_.y()
```

<a id="sym-1727802"></a>

## boost::polygon::detail::site_event::x0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 141 · function

```
coordinate_type boost::polygon::detail::site_event::x0() const
```

Возвращает результат point0_.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает point0_.x()
```

<a id="sym-1727803"></a>

## boost::polygon::detail::site_event::y0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 145 · function

```
coordinate_type boost::polygon::detail::site_event::y0() const
```

Возвращает результат point0_.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает point0_.y()
```

<a id="sym-1727804"></a>

## boost::polygon::detail::site_event::x1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 149 · function

```
coordinate_type boost::polygon::detail::site_event::x1() const
```

Возвращает результат point1_.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает point1_.x()
```

<a id="sym-1727805"></a>

## boost::polygon::detail::site_event::y1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 153 · function

```
coordinate_type boost::polygon::detail::site_event::y1() const
```

Возвращает результат point1_.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает point1_.y()
```

<a id="sym-1727806"></a>

## boost::polygon::detail::site_event::point0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 157 · function

```
const point_type & boost::polygon::detail::site_event::point0() const
```

Границы Ctags · строки 157–159

```
158 Возвращает point0_
```

<a id="sym-1727807"></a>

## boost::polygon::detail::site_event::point1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 161 · function

```
const point_type & boost::polygon::detail::site_event::point1() const
```

Границы Ctags · строки 161–163

```
162 Возвращает point1_
```

<a id="sym-1727808"></a>

## boost::polygon::detail::site_event::sorted_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 165 · function

```
std::size_t boost::polygon::detail::site_event::sorted_index() const
```

AST · строки 165–167

```
166 Возвращает sorted_index_
```

<a id="sym-1727809"></a>

## boost::polygon::detail::site_event::sorted_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 169 · function

```
site_event & boost::polygon::detail::site_event::sorted_index(std::size_t index)
```

Границы Ctags · строки 169–172

```
170 Записывает в sorted_index_ значение index
171 Возвращает *this
```

<a id="sym-1727810"></a>

## boost::polygon::detail::site_event::initial_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 174 · function

```
std::size_t boost::polygon::detail::site_event::initial_index() const
```

AST · строки 174–176

```
175 Возвращает initial_index_
```

<a id="sym-1727811"></a>

## boost::polygon::detail::site_event::initial_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 178 · function

```
site_event & boost::polygon::detail::site_event::initial_index(std::size_t index)
```

Границы Ctags · строки 178–181

```
179 Записывает в initial_index_ значение index
180 Возвращает *this
```

<a id="sym-1727812"></a>

## boost::polygon::detail::site_event::is_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 183 · function

```
bool boost::polygon::detail::site_event::is_inverse() const
```

AST · строки 183–185

```
184 Возвращает (flags_ & IS_INVERSE) ? true : false
```

<a id="sym-1727813"></a>

## boost::polygon::detail::site_event::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 187 · function

```
site_event & boost::polygon::detail::site_event::inverse()
```

Границы Ctags · строки 187–191

```
188 Вызывает std::swap(point0_, point1_)
189 Обновляет flags_ операцией ^= с IS_INVERSE
190 Возвращает *this
```

<a id="sym-1727814"></a>

## boost::polygon::detail::site_event::source_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 193 · function

```
SourceCategory boost::polygon::detail::site_event::source_category() const
```

AST · строки 193–195

```
194 Возвращает static_cast<SourceCategory>(flags_ & SOURCE_CATEGORY_BITMASK)
```

<a id="sym-1727815"></a>

## boost::polygon::detail::site_event::source_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 197 · function

```
site_event & boost::polygon::detail::site_event::source_category(SourceCategory source_category)
```

Границы Ctags · строки 197–200

```
198 Обновляет flags_ операцией |= с source_category
199 Возвращает *this
```

<a id="sym-1727816"></a>

## boost::polygon::detail::site_event::is_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 202 · function

```
bool boost::polygon::detail::site_event::is_point() const
```

AST · строки 202–204

```
203 Возвращает (point0_.x() == point1_.x()) && (point0_.y() == point1_.y())
```

<a id="sym-1727817"></a>

## boost::polygon::detail::site_event::is_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 206 · function

```
bool boost::polygon::detail::site_event::is_segment() const
```

AST · строки 206–208

```
207 Возвращает (point0_.x() != point1_.x()) || (point0_.y() != point1_.y())
```

<a id="sym-1727818"></a>

## boost::polygon::detail::circle_event::circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 239 · function

```
boost::polygon::detail::circle_event::circle_event()
```

AST · строки 239–239

```
239 Инициализирует — : is_active_(true)
239 Пустое тело функции.
```

<a id="sym-1727819"></a>

## boost::polygon::detail::circle_event::circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 241 · function

```
boost::polygon::detail::circle_event::circle_event(coordinate_type c_x,coordinate_type c_y,coordinate_type lower_x)
```

AST · строки 241–247

```
243 Инициализирует — : center_x_(c_x), center_y_(c_y), lower_x_(lower_x), is_active_(true)
247 Пустое тело функции.
```

<a id="sym-1727820"></a>

## boost::polygon::detail::circle_event::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 249 · function

```
coordinate_type boost::polygon::detail::circle_event::x() const
```

AST · строки 249–251

```
250 Возвращает center_x_
```

<a id="sym-1727821"></a>

## boost::polygon::detail::circle_event::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 253 · function

```
circle_event & boost::polygon::detail::circle_event::x(coordinate_type center_x)
```

Границы Ctags · строки 253–256

```
254 Записывает в center_x_ значение center_x
255 Возвращает *this
```

<a id="sym-1727822"></a>

## boost::polygon::detail::circle_event::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 258 · function

```
coordinate_type boost::polygon::detail::circle_event::y() const
```

AST · строки 258–260

```
259 Возвращает center_y_
```

<a id="sym-1727823"></a>

## boost::polygon::detail::circle_event::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 262 · function

```
circle_event & boost::polygon::detail::circle_event::y(coordinate_type center_y)
```

Границы Ctags · строки 262–265

```
263 Записывает в center_y_ значение center_y
264 Возвращает *this
```

<a id="sym-1727824"></a>

## boost::polygon::detail::circle_event::lower_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 267 · function

```
coordinate_type boost::polygon::detail::circle_event::lower_x() const
```

AST · строки 267–269

```
268 Возвращает lower_x_
```

<a id="sym-1727825"></a>

## boost::polygon::detail::circle_event::lower_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 271 · function

```
circle_event & boost::polygon::detail::circle_event::lower_x(coordinate_type lower_x)
```

Границы Ctags · строки 271–274

```
272 Записывает в lower_x_ значение lower_x
273 Возвращает *this
```

<a id="sym-1727826"></a>

## boost::polygon::detail::circle_event::lower_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 276 · function

```
coordinate_type boost::polygon::detail::circle_event::lower_y() const
```

AST · строки 276–278

```
277 Возвращает center_y_
```

<a id="sym-1727827"></a>

## boost::polygon::detail::circle_event::is_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 280 · function

```
bool boost::polygon::detail::circle_event::is_active() const
```

AST · строки 280–282

```
281 Возвращает is_active_
```

<a id="sym-1727828"></a>

## boost::polygon::detail::circle_event::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 284 · function

```
circle_event & boost::polygon::detail::circle_event::deactivate()
```

Границы Ctags · строки 284–287

```
285 Записывает в is_active_ значение false
286 Возвращает *this
```

<a id="sym-1727829"></a>

## boost::polygon::detail::ordered_queue::ordered_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 306 · function

```
boost::polygon::detail::ordered_queue::ordered_queue()
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1727830"></a>

## boost::polygon::detail::ordered_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 308 · function

```
bool boost::polygon::detail::ordered_queue::empty() const
```

Возвращает результат c_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–310

```
309 Возвращает c_.empty()
```

<a id="sym-1727831"></a>

## boost::polygon::detail::ordered_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 312 · function

```
const T & boost::polygon::detail::ordered_queue::top() const
```

Границы Ctags · строки 312–314

```
313 Возвращает *c_.top()
```

<a id="sym-1727832"></a>

## boost::polygon::detail::ordered_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 316 · function

```
void boost::polygon::detail::ordered_queue::pop()
```

AST · строки 316–320

```
317 Объявляет — list_iterator_type it = c_.top();
318 Вызывает c_.pop()
319 Вызывает c_list_.erase(it)
```

<a id="sym-1727833"></a>

## boost::polygon::detail::ordered_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 322 · function

```
T & boost::polygon::detail::ordered_queue::push(const T & e)
```

Границы Ctags · строки 322–326

```
323 Вызывает c_list_.push_front(e)
324 Вызывает c_.push(c_list_.begin())
325 Возвращает c_list_.front()
```

<a id="sym-1727834"></a>

## boost::polygon::detail::ordered_queue::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 328 · function

```
void boost::polygon::detail::ordered_queue::clear()
```

AST · строки 328–332

```
329 Цикл с условием — while (!c_.empty())
330   Вызывает c_.pop()
331 Вызывает c_list_.clear()
```

<a id="sym-1727835"></a>

## boost::polygon::detail::ordered_queue::comparison::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 338 · function

```
bool boost::polygon::detail::ordered_queue::comparison::operator () (const list_iterator_type & it1,const list_iterator_type & it2) const
```

Возвращает результат cmp_ с аргументами *it1, *it2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает cmp_(*it1, *it2)
```

<a id="sym-1727836"></a>

## boost::polygon::detail::ordered_queue::ordered_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 351 · prototype

```
boost::polygon::detail::ordered_queue::ordered_queue(const ordered_queue &)
```

Комментарий исходника

```
Disallow copy constructor and operator=
```

<a id="sym-1727837"></a>

## boost::polygon::detail::ordered_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 352 · prototype

```
void boost::polygon::detail::ordered_queue::operator =(const ordered_queue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727838"></a>

## boost::polygon::detail::beach_line_node_key::beach_line_node_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 371 · function

```
boost::polygon::detail::beach_line_node_key::beach_line_node_key(const site_type & new_site)
```

AST · строки 371–373

```
371 Инициализирует — : left_site_(new_site), right_site_(new_site)
373 Пустое тело функции.
```

<a id="sym-1727839"></a>

## boost::polygon::detail::beach_line_node_key::beach_line_node_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 377 · function

```
boost::polygon::detail::beach_line_node_key::beach_line_node_key(const site_type & left_site,const site_type & right_site)
```

AST · строки 377–380

```
378 Инициализирует — : left_site_(left_site), right_site_(right_site)
380 Пустое тело функции.
```

<a id="sym-1727840"></a>

## boost::polygon::detail::beach_line_node_key::left_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 382 · function

```
const site_type & boost::polygon::detail::beach_line_node_key::left_site() const
```

Границы Ctags · строки 382–384

```
383 Возвращает left_site_
```

<a id="sym-1727841"></a>

## boost::polygon::detail::beach_line_node_key::left_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 386 · function

```
site_type & boost::polygon::detail::beach_line_node_key::left_site()
```

Границы Ctags · строки 386–388

```
387 Возвращает left_site_
```

<a id="sym-1727842"></a>

## boost::polygon::detail::beach_line_node_key::left_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 390 · function

```
beach_line_node_key & boost::polygon::detail::beach_line_node_key::left_site(const site_type & site)
```

Границы Ctags · строки 390–393

```
391 Записывает в left_site_ значение site
392 Возвращает *this
```

<a id="sym-1727843"></a>

## boost::polygon::detail::beach_line_node_key::right_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 395 · function

```
const site_type & boost::polygon::detail::beach_line_node_key::right_site() const
```

Границы Ctags · строки 395–397

```
396 Возвращает right_site_
```

<a id="sym-1727844"></a>

## boost::polygon::detail::beach_line_node_key::right_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 399 · function

```
site_type & boost::polygon::detail::beach_line_node_key::right_site()
```

Границы Ctags · строки 399–401

```
400 Возвращает right_site_
```

<a id="sym-1727845"></a>

## boost::polygon::detail::beach_line_node_key::right_site

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 403 · function

```
beach_line_node_key & boost::polygon::detail::beach_line_node_key::right_site(const site_type & site)
```

Границы Ctags · строки 403–406

```
404 Записывает в right_site_ значение site
405 Возвращает *this
```

<a id="sym-1727846"></a>

## boost::polygon::detail::beach_line_node_data::beach_line_node_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 420 · function

```
boost::polygon::detail::beach_line_node_data::beach_line_node_data(Edge * new_edge)
```

AST · строки 420–422

```
420 Инициализирует — : circle_event_(NULL), edge_(new_edge)
422 Пустое тело функции.
```

<a id="sym-1727847"></a>

## boost::polygon::detail::beach_line_node_data::circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 424 · function

```
Circle * boost::polygon::detail::beach_line_node_data::circle_event() const
```

AST · строки 424–426

```
425 Возвращает circle_event_
```

<a id="sym-1727848"></a>

## boost::polygon::detail::beach_line_node_data::circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 428 · function

```
beach_line_node_data & boost::polygon::detail::beach_line_node_data::circle_event(Circle * circle_event)
```

Границы Ctags · строки 428–431

```
429 Записывает в circle_event_ значение circle_event
430 Возвращает *this
```

<a id="sym-1727849"></a>

## boost::polygon::detail::beach_line_node_data::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 433 · function

```
Edge * boost::polygon::detail::beach_line_node_data::edge() const
```

AST · строки 433–435

```
434 Возвращает edge_
```

<a id="sym-1727850"></a>

## boost::polygon::detail::beach_line_node_data::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/voronoi_structures.hpp, строка 437 · function

```
beach_line_node_data & boost::polygon::detail::beach_line_node_data::edge(Edge * new_edge)
```

Границы Ctags · строки 437–440

```
438 Записывает в edge_ значение new_edge
439 Возвращает *this
```

<a id="sym-1727851"></a>

## boost::polygon::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 15 · function

```
boost::polygon::gmp_int::gmp_int(const mpq_class & input)
```

AST · строки 15–15

```
15 Инициализирует — : v_(input)
15 Пустое тело функции.
```

<a id="sym-1727852"></a>

## boost::polygon::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 17 · function

```
boost::polygon::gmp_int::gmp_int()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1727853"></a>

## boost::polygon::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 18 · function

```
boost::polygon::gmp_int::gmp_int(long input)
```

AST · строки 18–18

```
18 Инициализирует — : v_(input)
18 Пустое тело функции.
```

<a id="sym-1727854"></a>

## boost::polygon::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 19 · function

```
boost::polygon::gmp_int::gmp_int(const gmp_int & input)
```

AST · строки 19–19

```
19 Инициализирует — : v_(input.v_)
19 Пустое тело функции.
```

<a id="sym-1727855"></a>

## boost::polygon::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 20 · function

```
gmp_int & boost::polygon::gmp_int::operator =(const gmp_int & that)
```

Границы Ctags · строки 20–23

```
21 Записывает в v_ значение that.v_
22 Возвращает (*this)
```

<a id="sym-1727856"></a>

## boost::polygon::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 24 · function

```
gmp_int & boost::polygon::gmp_int::operator =(long that)
```

Границы Ctags · строки 24–27

```
25 Записывает в v_ значение that
26 Возвращает (*this)
```

<a id="sym-1727857"></a>

## boost::polygon::gmp_int::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 28 · function

```
boost::polygon::gmp_int::operator int() const
```

Границы Ctags · строки 28–34

```
29 Операция — std::cout << "cast\n"
30 Объявляет — mpz_class num = v_.get_num();
31 Объявляет — mpz_class den = v_.get_den();
32 Обновляет num операцией /= с den
33 Возвращает num.get_si()
```

<a id="sym-1727858"></a>

## boost::polygon::gmp_int::get_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 35 · function

```
double boost::polygon::gmp_int::get_d() const
```

Возвращает результат v_.get_d без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает v_.get_d()
```

<a id="sym-1727859"></a>

## boost::polygon::gmp_int::get_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 38 · function

```
int boost::polygon::gmp_int::get_num() const
```

AST · строки 38–40

```
39 Возвращает v_.get_num().get_si()
```

<a id="sym-1727860"></a>

## boost::polygon::gmp_int::get_den

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 41 · function

```
int boost::polygon::gmp_int::get_den() const
```

AST · строки 41–43

```
42 Возвращает v_.get_den().get_si()
```

<a id="sym-1727861"></a>

## boost::polygon::gmp_int::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 44 · function

```
bool boost::polygon::gmp_int::operator ==(const gmp_int & that) const
```

Результат определяет оператор == для левого операнда v_ и правого операнда that.v_.

AST · строки 44–46

```
45 Возвращает v_ == that.v_
```

<a id="sym-1727862"></a>

## boost::polygon::gmp_int::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 47 · function

```
bool boost::polygon::gmp_int::operator !=(const gmp_int & that) const
```

Результат определяет оператор != для левого операнда v_ и правого операнда that.v_.

AST · строки 47–49

```
48 Возвращает v_ != that.v_
```

<a id="sym-1727863"></a>

## boost::polygon::gmp_int::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 50 · function

```
bool boost::polygon::gmp_int::operator <(const gmp_int & that) const
```

AST · строки 50–53

```
51 Объявляет — bool retval = v_ < that.v_;
52 Возвращает retval
```

<a id="sym-1727864"></a>

## boost::polygon::gmp_int::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 54 · function

```
bool boost::polygon::gmp_int::operator <=(const gmp_int & that) const
```

Результат определяет оператор <= для левого операнда v_ и правого операнда that.v_.

AST · строки 54–56

```
55 Возвращает v_ <= that.v_
```

<a id="sym-1727865"></a>

## boost::polygon::gmp_int::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 57 · function

```
bool boost::polygon::gmp_int::operator >(const gmp_int & that) const
```

Результат определяет оператор > для левого операнда v_ и правого операнда that.v_.

AST · строки 57–59

```
58 Возвращает v_ > that.v_
```

<a id="sym-1727866"></a>

## boost::polygon::gmp_int::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 60 · function

```
bool boost::polygon::gmp_int::operator >=(const gmp_int & that) const
```

Результат определяет оператор >= для левого операнда v_ и правого операнда that.v_.

AST · строки 60–62

```
61 Возвращает v_ >= that.v_
```

<a id="sym-1727867"></a>

## boost::polygon::gmp_int::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 63 · function

```
gmp_int boost::polygon::gmp_int::operator +(const gmp_int & b)
```

AST · строки 63–65

```
64 Возвращает gmp_int((*this).v_ + b.v_)
```

<a id="sym-1727868"></a>

## boost::polygon::gmp_int::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 66 · function

```
gmp_int boost::polygon::gmp_int::operator -(const gmp_int & b)
```

AST · строки 66–68

```
67 Возвращает gmp_int((*this).v_ - b.v_)
```

<a id="sym-1727869"></a>

## boost::polygon::gmp_int::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 69 · function

```
gmp_int boost::polygon::gmp_int::operator *(const gmp_int & b)
```

AST · строки 69–71

```
70 Возвращает gmp_int((*this).v_ * b.v_)
```

<a id="sym-1727870"></a>

## boost::polygon::gmp_int::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 72 · function

```
gmp_int boost::polygon::gmp_int::operator /(const gmp_int & b)
```

AST · строки 72–74

```
73 Возвращает gmp_int((*this).v_ / b.v_)
```

<a id="sym-1727871"></a>

## boost::polygon::gmp_int::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 75 · function

```
gmp_int & boost::polygon::gmp_int::operator +=(const gmp_int & b)
```

Границы Ctags · строки 75–78

```
76 Обновляет (*this).v_ операцией += с b.v_
77 Возвращает (*this)
```

<a id="sym-1727872"></a>

## boost::polygon::gmp_int::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 79 · function

```
gmp_int & boost::polygon::gmp_int::operator -=(const gmp_int & b)
```

Границы Ctags · строки 79–82

```
80 Обновляет (*this).v_ операцией -= с b.v_
81 Возвращает (*this)
```

<a id="sym-1727873"></a>

## boost::polygon::gmp_int::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 83 · function

```
gmp_int & boost::polygon::gmp_int::operator *=(const gmp_int & b)
```

Границы Ctags · строки 83–86

```
84 Обновляет (*this).v_ операцией *= с b.v_
85 Возвращает (*this)
```

<a id="sym-1727874"></a>

## boost::polygon::gmp_int::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 87 · function

```
gmp_int & boost::polygon::gmp_int::operator /=(const gmp_int & b)
```

Границы Ctags · строки 87–90

```
88 Обновляет (*this).v_ операцией /= с b.v_
89 Возвращает (*this)
```

<a id="sym-1727875"></a>

## boost::polygon::gmp_int::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 91 · function

```
gmp_int & boost::polygon::gmp_int::operator ++()
```

Границы Ctags · строки 91–94

```
92 Операция — ++v_
93 Возвращает (*this)
```

<a id="sym-1727876"></a>

## boost::polygon::gmp_int::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 95 · function

```
gmp_int & boost::polygon::gmp_int::operator --()
```

Границы Ctags · строки 95–98

```
96 Операция — --v_
97 Возвращает (*this)
```

<a id="sym-1727877"></a>

## boost::polygon::gmp_int::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 99 · function

```
gmp_int boost::polygon::gmp_int::operator ++(int)
```

AST · строки 99–103

```
100 Объявляет — gmp_int retval(*this);
101 Операция — ++(*this)
102 Возвращает retval
```

<a id="sym-1727878"></a>

## boost::polygon::gmp_int::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 104 · function

```
gmp_int boost::polygon::gmp_int::operator --(int)
```

AST · строки 104–108

```
105 Объявляет — gmp_int retval(*this);
106 Операция — --(*this)
107 Возвращает retval
```

<a id="sym-1727879"></a>

## boost::polygon::convert_high_precision_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/gmp_override.hpp, строка 119 · function

```
int boost::polygon::convert_high_precision_type(const mpq_class & v)
```

AST · строки 119–124

```
120 Объявляет — mpz_class num = v.get_num();
121 Объявляет — mpz_class den = v.get_den();
122 Обновляет num операцией /= с den
123 Возвращает num.get_si()
```

<a id="sym-1727880"></a>

## boost::polygon::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 96 · function

```
boost::polygon::get(const IntervalType & interval,direction_1d dir)
```

AST · строки 96–98

```
97 Возвращает interval_traits<IntervalType>::get(interval, dir)
```

<a id="sym-1727881"></a>

## boost::polygon::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 111 · function

```
enable_if<typename gtl_and<y_i_set,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,void>::type boost::polygon::set(IntervalType & interval,direction_1d dir,typename interval_mutable_traits<IntervalType>::coordinate_type value)
```

AST · строки 111–114

```
113 Вызывает interval_mutable_traits<IntervalType>::set(interval, dir, value)
```

<a id="sym-1727882"></a>

## boost::polygon::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 127 · function

```
enable_if<typename gtl_and<y_i_construct,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type boost::polygon::construct(typename interval_mutable_traits<IntervalType>::coordinate_type low,typename interval_mutable_traits<IntervalType>::coordinate_type high)
```

AST · строки 127–134

```
130 Если (low > high)
131   Операция — (std::swap)(low, high)
133 Возвращает interval_mutable_traits<IntervalType>::construct(low, high)
```

<a id="sym-1727883"></a>

## boost::polygon::copy_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 150 · function

```
boost::polygon::copy_construct(const IntervalType2 & interval)
```

AST · строки 150–152

```
151 Возвращает construct<IntervalType1>(get(interval, LOW), get(interval, HIGH))
```

<a id="sym-1727884"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 168 · function

```
boost::polygon::assign(IntervalType1 & lvalue,const IntervalType2 & rvalue)
```

Границы Ctags · строки 168–172

```
169 Вызывает set(lvalue, LOW, get(rvalue, LOW))
170 Вызывает set(lvalue, HIGH, get(rvalue, HIGH))
171 Возвращает lvalue
```

<a id="sym-1727885"></a>

## boost::polygon::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 185 · function

```
boost::polygon::low(const IntervalType & interval)
```

Возвращает результат get с аргументами interval, LOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает get(interval, LOW)
```

<a id="sym-1727886"></a>

## boost::polygon::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 200 · function

```
boost::polygon::high(const IntervalType & interval)
```

Возвращает результат get с аргументами interval, HIGH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает get(interval, HIGH)
```

<a id="sym-1727887"></a>

## boost::polygon::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 215 · function

```
enable_if<typename gtl_and<y_i_low2,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,void>::type boost::polygon::low(IntervalType & interval,typename interval_mutable_traits<IntervalType>::coordinate_type value)
```

Передаёт управление set с аргументами interval, LOW, value. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает set(interval, LOW, value)
```

<a id="sym-1727888"></a>

## boost::polygon::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 231 · function

```
enable_if<typename gtl_and<y_i_high2,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,void>::type boost::polygon::high(IntervalType & interval,typename interval_mutable_traits<IntervalType>::coordinate_type value)
```

Передаёт управление set с аргументами interval, HIGH, value. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает set(interval, HIGH, value)
```

<a id="sym-1727889"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 250 · function

```
boost::polygon::equivalence(const IntervalType1 & interval1,const IntervalType2 & interval2)
```

AST · строки 250–255

```
253 Возвращает (get(interval1, LOW) == get(interval2, LOW)) && (get(interval1, HIGH) == get(interval2, HIGH))
```

<a id="sym-1727890"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 268 · function

```
enable_if<typename gtl_and<y_i_contains,typename is_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,bool>::type boost::polygon::contains(const IntervalType & interval,typename interval_coordinate_type<IntervalType>::type value,bool consider_touch=true)
```

AST · строки 268–277

```
272 Если (consider_touch)
273   Возвращает value <= high(interval) && value >= low(interval)
274 Иначе
275   Возвращает value < high(interval) && value > low(interval)
```

<a id="sym-1727891"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 293 · function

```
boost::polygon::contains(const IntervalType1 & interval1,const IntervalType2 & interval2,bool consider_touch=true)
```

AST · строки 293–299

```
297 Возвращает contains(interval1, get(interval2, LOW), consider_touch) && contains(interval1, get(interval2, HIGH), consider_touch)
```

<a id="sym-1727892"></a>

## boost::polygon::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 312 · function

```
boost::polygon::center(const IntervalType & interval)
```

AST · строки 312–314

```
313 Возвращает (high(interval) + low(interval)) / 2
```

<a id="sym-1727893"></a>

## boost::polygon::delta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 327 · function

```
boost::polygon::delta(const IntervalType & interval)
```

AST · строки 327–331

```
328 Операция — typedef typename interval_difference_type<IntervalType>::type diff_type;
329 Возвращает static_cast<diff_type>(high(interval)) - static_cast<diff_type>(low(interval))
```

<a id="sym-1727894"></a>

## boost::polygon::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 343 · function

```
enable_if<typename gtl_and<y_i_flip,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::flip(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type axis=0)
```

Границы Ctags · строки 343–352

```
346 Объявляет — typename interval_coordinate_type<IntervalType>::type newLow, newHigh;
347 Записывает в newLow значение 2 * axis - high(interval)
348 Записывает в newHigh значение 2 * axis - low(interval)
349 Вызывает low(interval, newLow)
350 Вызывает high(interval, newHigh)
351 Возвращает interval
```

<a id="sym-1727895"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 365 · function

```
enable_if<typename gtl_and<y_i_scale_up,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::scale_up(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type factor)
```

Границы Ctags · строки 365–373

```
368 Объявляет — typename interval_coordinate_type<IntervalType>::type newHigh = high(interval) * factor;
370 Вызывает low(interval, low(interval) * factor)
371 Вызывает high(interval, (newHigh))
372 Возвращает interval
```

<a id="sym-1727896"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 386 · function

```
enable_if<typename gtl_and<y_i_scale_down,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::scale_down(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type factor)
```

Границы Ctags · строки 386–394

```
389 Объявляет — typename interval_coordinate_type<IntervalType>::type newHigh = high(interval) / factor;
391 Вызывает low(interval, low(interval) / factor)
392 Вызывает high(interval, (newHigh))
393 Возвращает interval
```

<a id="sym-1727897"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 408 · function

```
enable_if<typename gtl_and<y_i_scale,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::scale(IntervalType & interval,double factor)
```

Границы Ctags · строки 408–416

```
409 Операция — typedef typename interval_coordinate_type<IntervalType>::type Unit;
410 Объявляет — Unit newHigh = scaling_policy<Unit>::round( static_cast<double>(high(interval)) * factor);
412 Вызывает low(interval, scaling_policy<Unit>::round( static_cast<double>(low(interval)) * factor))
414 Вызывает high(interval, (newHigh))
415 Возвращает interval
```

<a id="sym-1727898"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 429 · function

```
enable_if<typename gtl_and<y_i_move,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::move(IntervalType & interval,typename interval_difference_type<IntervalType>::type displacement)
```

Границы Ctags · строки 429–439

```
432 Операция — typedef typename interval_coordinate_type<IntervalType>::type ctype;
433 Операция — typedef typename coordinate_traits<ctype>::coordinate_difference Unit;
434 Вызывает low(interval, static_cast<ctype>( static_cast<Unit>(low(interval)) + displacement))
436 Вызывает high(interval, static_cast<ctype>( static_cast<Unit>(high(interval)) + displacement))
438 Возвращает interval
```

<a id="sym-1727899"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 452 · function

```
enable_if<typename gtl_and<y_i_convolve,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::convolve(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type value)
```

Границы Ctags · строки 452–461

```
455 Операция — typedef typename interval_coordinate_type<IntervalType>::type Unit;
456 Объявляет — Unit newLow = low(interval) + value;
457 Объявляет — Unit newHigh = high(interval) + value;
458 Вызывает low(interval, newLow)
459 Вызывает high(interval, newHigh)
460 Возвращает interval
```

<a id="sym-1727900"></a>

## boost::polygon::deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 474 · function

```
enable_if<typename gtl_and<y_i_deconvolve,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::deconvolve(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type value)
```

Границы Ctags · строки 474–483

```
477 Операция — typedef typename interval_coordinate_type<IntervalType>::type Unit;
478 Объявляет — Unit newLow = low(interval) - value;
479 Объявляет — Unit newHigh = high(interval) - value;
480 Вызывает low(interval, newLow)
481 Вызывает high(interval, newHigh)
482 Возвращает interval
```

<a id="sym-1727901"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 499 · function

```
boost::polygon::convolve(IntervalType1 & lvalue,const IntervalType2 & rvalue)
```

Границы Ctags · строки 499–506

```
500 Операция — typedef typename interval_coordinate_type<IntervalType1>::type Unit;
501 Объявляет — Unit newLow = low(lvalue) + low(rvalue);
502 Объявляет — Unit newHigh = high(lvalue) + high(rvalue);
503 Вызывает low(lvalue, newLow)
504 Вызывает high(lvalue, newHigh)
505 Возвращает lvalue
```

<a id="sym-1727902"></a>

## boost::polygon::deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 522 · function

```
boost::polygon::deconvolve(IntervalType1 & lvalue,const IntervalType2 & rvalue)
```

Границы Ctags · строки 522–529

```
523 Операция — typedef typename interval_coordinate_type<IntervalType1>::type Unit;
524 Объявляет — Unit newLow = low(lvalue) - low(rvalue);
525 Объявляет — Unit newHigh = high(lvalue) - high(rvalue);
526 Вызывает low(lvalue, newLow)
527 Вызывает high(lvalue, newHigh)
528 Возвращает lvalue
```

<a id="sym-1727903"></a>

## boost::polygon::reflected_convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 545 · function

```
boost::polygon::reflected_convolve(IntervalType1 & lvalue,const IntervalType2 & rvalue)
```

Границы Ctags · строки 545–554

```
548 Операция — typedef typename interval_coordinate_type<IntervalType1>::type Unit;
549 Объявляет — Unit newLow = low(lvalue) - high(rvalue);
550 Объявляет — Unit newHigh = high(lvalue) - low(rvalue);
551 Вызывает low(lvalue, newLow)
552 Вызывает high(lvalue, newHigh)
553 Возвращает lvalue
```

<a id="sym-1727904"></a>

## boost::polygon::reflected_deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 570 · function

```
boost::polygon::reflected_deconvolve(IntervalType1 & lvalue,const IntervalType2 & rvalue)
```

Границы Ctags · строки 570–579

```
573 Операция — typedef typename interval_coordinate_type<IntervalType1>::type Unit;
574 Объявляет — Unit newLow = low(lvalue) + high(rvalue);
575 Объявляет — Unit newHigh = high(lvalue) + low(rvalue);
576 Вызывает low(lvalue, newLow)
577 Вызывает high(lvalue, newHigh)
578 Возвращает lvalue
```

<a id="sym-1727905"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 591 · function

```
boost::polygon::euclidean_distance(const IntervalType & interval,typename interval_coordinate_type<IntervalType>::type position)
```

AST · строки 591–601

```
594 Операция — typedef typename interval_difference_type<IntervalType>::type Unit;
595 Объявляет — Unit dist[3] = { 0, (Unit)low(interval) - (Unit)position, (Unit)position - (Unit)high(interval) };
600 Возвращает dist[(dist[1] > 0) + ((dist[2] > 0) << 1)]
```

<a id="sym-1727906"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 617 · function

```
boost::polygon::euclidean_distance(const IntervalType1 & interval1,const IntervalType2 & interval2)
```

AST · строки 617–627

```
620 Операция — typedef typename interval_difference_type<IntervalType1>::type Unit;
621 Объявляет — Unit dist[3] = { 0, (Unit)low(interval1) - (Unit)high(interval2), (Unit)low(interval2) - (Unit)high(interval1) };
626 Возвращает dist[(dist[1] > 0) + ((dist[2] > 0) << 1)]
```

<a id="sym-1727907"></a>

## boost::polygon::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 643 · function

```
boost::polygon::intersects(const IntervalType1 & interval1,const IntervalType2 & interval2,bool consider_touch=true)
```

AST · строки 643–652

```
647 Возвращает consider_touch ? (low(interval1) <= high(interval2)) && (high(interval1) >= low(interval2)) : (low(interval1) < high(interval2)) && (high(interval1) > low(interval2))
```

<a id="sym-1727908"></a>

## boost::polygon::boundaries_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 668 · function

```
boost::polygon::boundaries_intersect(const IntervalType1 & interval1,const IntervalType2 & interval2,bool consider_touch=true)
```

AST · строки 668–676

```
672 Возвращает (contains(interval1, low(interval2), consider_touch) || contains(interval1, high(interval2), consider_touch)) && (contains(interval2, low(interval1), consider_touch) || contains(interval2, high(interval1), consider_touch))
```

<a id="sym-1727909"></a>

## boost::polygon::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 692 · function

```
boost::polygon::intersect(IntervalType1 & lvalue,const IntervalType2 & rvalue,bool consider_touch=true)
```

AST · строки 692–705

```
696 Операция — typedef typename interval_coordinate_type<IntervalType1>::type Unit;
697 Объявляет — Unit lowVal = (std::max)(low(lvalue), low(rvalue));
698 Объявляет — Unit highVal = (std::min)(high(lvalue), high(rvalue));
699 Объявляет — bool valid = consider_touch ? lowVal <= highVal : lowVal < highVal;
700 Если (valid)
701   Вызывает low(lvalue, lowVal)
702   Вызывает high(lvalue, highVal)
704 Возвращает valid
```

<a id="sym-1727910"></a>

## boost::polygon::generalized_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 722 · function

```
boost::polygon::generalized_intersect(IntervalType1 & lvalue,const IntervalType2 & rvalue)
```

Границы Ctags · строки 722–733

```
725 Операция — typedef typename interval_coordinate_type<IntervalType1>::type Unit;
726 Объявляет — Unit coords[4] = {low(lvalue), high(lvalue), low(rvalue), high(rvalue)};
729 Вызывает polygon_sort(coords, coords+4)
730 Вызывает low(lvalue, coords[1])
731 Вызывает high(lvalue, coords[2])
732 Возвращает lvalue
```

<a id="sym-1727911"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 749 · function

```
boost::polygon::abuts(const IntervalType1 & interval1,const IntervalType2 & interval2,direction_1d dir)
```

AST · строки 749–755

```
753 Возвращает dir.to_int() ? low(interval2) == high(interval1) : low(interval1) == high(interval2)
```

<a id="sym-1727912"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 771 · function

```
boost::polygon::abuts(const IntervalType1 & interval1,const IntervalType2 & interval2)
```

AST · строки 771–776

```
774 Возвращает abuts(interval1, interval2, HIGH) || abuts(interval1, interval2, LOW)
```

<a id="sym-1727913"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 789 · function

```
enable_if<typename gtl_and<y_i_bloat,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::bloat(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type bloating)
```

Границы Ctags · строки 789–795

```
792 Вызывает low(interval, low(interval) - bloating)
793 Вызывает high(interval, high(interval) + bloating)
794 Возвращает interval
```

<a id="sym-1727914"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 808 · function

```
enable_if<typename gtl_and<y_i_bloat2,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::bloat(IntervalType & interval,direction_1d dir,typename interval_coordinate_type<IntervalType>::type bloating)
```

Границы Ctags · строки 808–814

```
812 Вызывает set(interval, dir, get(interval, dir) + dir.get_sign() * bloating)
813 Возвращает interval
```

<a id="sym-1727915"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 827 · function

```
enable_if<typename gtl_and<y_i_shrink,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::shrink(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type shrinking)
```

Возвращает результат bloat с аргументами interval, -shrinking. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 827–831

```
830 Возвращает bloat(interval, -shrinking)
```

<a id="sym-1727916"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 844 · function

```
enable_if<typename gtl_and<y_i_shrink2,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type & boost::polygon::shrink(IntervalType & interval,direction_1d dir,typename interval_coordinate_type<IntervalType>::type shrinking)
```

Возвращает результат bloat с аргументами interval, dir, -shrinking. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 844–849

```
848 Возвращает bloat(interval, dir, -shrinking)
```

<a id="sym-1727917"></a>

## boost::polygon::encompass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 865 · function

```
boost::polygon::encompass(IntervalType1 & interval1,const IntervalType2 & interval2)
```

AST · строки 865–870

```
866 Объявляет — bool retval = !contains(interval1, interval2, true);
867 Вызывает low(interval1, (std::min)(low(interval1), low(interval2)))
868 Вызывает high(interval1, (std::max)(high(interval1), high(interval2)))
869 Возвращает retval
```

<a id="sym-1727918"></a>

## boost::polygon::encompass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 883 · function

```
enable_if<typename gtl_and<y_i_encompass2,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,bool>::type boost::polygon::encompass(IntervalType & interval,typename interval_coordinate_type<IntervalType>::type value)
```

AST · строки 883–890

```
886 Объявляет — bool retval = !contains(interval, value, true);
887 Вызывает low(interval, (std::min)(low(interval), value))
888 Вызывает high(interval, (std::max)(high(interval), value))
889 Возвращает retval
```

<a id="sym-1727919"></a>

## boost::polygon::get_half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 903 · function

```
enable_if<typename gtl_and<y_i_get_half,typename is_mutable_interval_concept<typename geometry_concept<IntervalType>::type>::type>::type,IntervalType>::type boost::polygon::get_half(const IntervalType & interval,direction_1d dir)
```

AST · строки 903–909

```
904 Операция — typedef typename interval_coordinate_type<IntervalType>::type Unit;
905 Объявляет — Unit c = (get(interval, LOW) + get(interval, HIGH)) / 2;
906 Возвращает construct<IntervalType>( (dir == LOW) ? get(interval, LOW) : c, (dir == LOW) ? c : get(interval, HIGH))
```

<a id="sym-1727920"></a>

## boost::polygon::join_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_concept.hpp, строка 924 · function

```
boost::polygon::join_with(IntervalType1 & interval1,const IntervalType2 & interval2)
```

AST · строки 924–930

```
925 Если (abuts(interval1, interval2))
926   Вызывает encompass(interval1, interval2)
927   Возвращает true
929 Возвращает false
```

<a id="sym-1727921"></a>

## boost::polygon::interval_data::interval_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 26 · function

```
boost::polygon::interval_data::interval_data()
```

Границы Ctags · строки 26–30

```
30 Пустое тело функции.
```

<a id="sym-1727922"></a>

## boost::polygon::interval_data::interval_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 32 · function

```
boost::polygon::interval_data::interval_data(coordinate_type low,coordinate_type high)
```

AST · строки 32–35

```
33 Записывает в coords_[LOW] значение low
34 Записывает в coords_[HIGH] значение high
```

<a id="sym-1727923"></a>

## boost::polygon::interval_data::interval_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 37 · function

```
boost::polygon::interval_data::interval_data(const interval_data & that)
```

AST · строки 37–40

```
38 Записывает в coords_[0] значение that.coords_[0]
39 Записывает в coords_[1] значение that.coords_[1]
```

<a id="sym-1727924"></a>

## boost::polygon::interval_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 42 · function

```
interval_data & boost::polygon::interval_data::operator =(const interval_data & that)
```

Границы Ctags · строки 42–46

```
43 Записывает в coords_[0] значение that.coords_[0]
44 Записывает в coords_[1] значение that.coords_[1]
45 Возвращает *this
```

<a id="sym-1727925"></a>

## boost::polygon::interval_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 49 · function

```
interval_data & boost::polygon::interval_data::operator =(const IntervalType & that)
```

Границы Ctags · строки 49–52

```
50 Вызывает assign(*this, that)
51 Возвращает *this
```

<a id="sym-1727926"></a>

## boost::polygon::interval_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 54 · function

```
coordinate_type boost::polygon::interval_data::get(direction_1d dir) const
```

AST · строки 54–56

```
55 Возвращает coords_[dir.to_int()]
```

<a id="sym-1727927"></a>

## boost::polygon::interval_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 58 · function

```
void boost::polygon::interval_data::set(direction_1d dir,coordinate_type value)
```

AST · строки 58–60

```
59 Записывает в coords_[dir.to_int()] значение value
```

<a id="sym-1727928"></a>

## boost::polygon::interval_data::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 62 · function

```
coordinate_type boost::polygon::interval_data::low() const
```

Возвращает результат индексирования coords_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа coords_.

AST · строки 62–64

```
63 Возвращает coords_[0]
```

<a id="sym-1727929"></a>

## boost::polygon::interval_data::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 66 · function

```
interval_data & boost::polygon::interval_data::low(coordinate_type value)
```

Границы Ctags · строки 66–69

```
67 Записывает в coords_[LOW] значение value
68 Возвращает *this
```

<a id="sym-1727930"></a>

## boost::polygon::interval_data::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 71 · function

```
coordinate_type boost::polygon::interval_data::high() const
```

Возвращает результат индексирования coords_ значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа coords_.

AST · строки 71–73

```
72 Возвращает coords_[1]
```

<a id="sym-1727931"></a>

## boost::polygon::interval_data::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 75 · function

```
interval_data & boost::polygon::interval_data::high(coordinate_type value)
```

Границы Ctags · строки 75–78

```
76 Записывает в coords_[HIGH] значение value
77 Возвращает *this
```

<a id="sym-1727932"></a>

## boost::polygon::interval_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 80 · function

```
bool boost::polygon::interval_data::operator ==(const interval_data & that) const
```

AST · строки 80–82

```
81 Возвращает low() == that.low() && high() == that.high()
```

<a id="sym-1727933"></a>

## boost::polygon::interval_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 84 · function

```
bool boost::polygon::interval_data::operator !=(const interval_data & that) const
```

AST · строки 84–86

```
85 Возвращает low() != that.low() || high() != that.high()
```

<a id="sym-1727934"></a>

## boost::polygon::interval_data::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 88 · function

```
bool boost::polygon::interval_data::operator <(const interval_data & that) const
```

AST · строки 88–93

```
89 Если (coords_[0] != that.coords_[0])
90   Возвращает coords_[0] < that.coords_[0]
92 Возвращает coords_[1] < that.coords_[1]
```

<a id="sym-1727935"></a>

## boost::polygon::interval_data::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 95 · function

```
bool boost::polygon::interval_data::operator <=(const interval_data & that) const
```

AST · строки 95–97

```
96 Возвращает !(that < *this)
```

<a id="sym-1727936"></a>

## boost::polygon::interval_data::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 99 · function

```
bool boost::polygon::interval_data::operator >(const interval_data & that) const
```

AST · строки 99–101

```
100 Возвращает that < *this
```

<a id="sym-1727937"></a>

## boost::polygon::interval_data::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_data.hpp, строка 103 · function

```
bool boost::polygon::interval_data::operator >=(const interval_data & that) const
```

AST · строки 103–105

```
104 Возвращает !((*this) < that)
```

<a id="sym-1727938"></a>

## boost::polygon::interval_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_traits.hpp, строка 25 · function

```
coordinate_type boost::polygon::interval_traits::get(const interval_type & interval,direction_1d dir)
```

Возвращает результат interval.get с аргументами dir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает interval.get(dir)
```

<a id="sym-1727939"></a>

## boost::polygon::interval_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_traits.hpp, строка 35 · function

```
void boost::polygon::interval_mutable_traits::set(interval_type & interval,direction_1d dir,coordinate_type value)
```

Передаёт управление interval.set с аргументами dir, value. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает interval.set(dir, value)
```

<a id="sym-1727940"></a>

## boost::polygon::interval_mutable_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/interval_traits.hpp, строка 40 · function

```
interval_type boost::polygon::interval_mutable_traits::construct(coordinate_type low,coordinate_type high)
```

Возвращает результат interval_type с аргументами low, high. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает interval_type(low, high)
```

<a id="sym-1727941"></a>

## boost::polygon::view_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 84 · function

```
view_of<T1,T2> boost::polygon::view_as(const T2 & obj)
```

AST · строки 84–84

```
84 Возвращает view_of<T1, T2>(obj)
```

<a id="sym-1727942"></a>

## boost::polygon::convert_high_precision_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 96 · function

```
T boost::polygon::convert_high_precision_type(const typename high_precision_type<T>::type & v)
```

Возвращает результат T с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает T(v)
```

<a id="sym-1727943"></a>

## boost::polygon::polygon_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 102 · prototype

```
void boost::polygon::polygon_sort(iter_type _b_,iter_type _e_)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727474)

Комментарий исходника

```
used to override std::sort with an alternative (parallel) algorithm
```

<a id="sym-1727944"></a>

## boost::polygon::polygon_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 105 · prototype

```
void boost::polygon::polygon_sort(iter_type _b_,iter_type _e_,const pred_type & _pred_)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727475)

<a id="sym-1727945"></a>

## boost::polygon::scaling_policy::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 191 · function

```
T boost::polygon::scaling_policy::round(T2 t2)
```

AST · строки 191–193

```
192 Возвращает (T)std::floor(t2+0.5)
```

<a id="sym-1727946"></a>

## boost::polygon::scaling_policy::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 195 · function

```
T boost::polygon::scaling_policy::round(T t2)
```

AST · строки 195–197

```
196 Возвращает t2
```

<a id="sym-1727947"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 299 · function

```
boost::polygon::euclidean_distance(const coordinate_type_1 & lvalue,const coordinate_type_2 & rvalue)
```

AST · строки 299–302

```
300 Операция — typedef typename coordinate_traits<coordinate_type_1>::coordinate_difference Unit;
301 Возвращает (lvalue < rvalue) ? (Unit)rvalue - (Unit)lvalue : (Unit)lvalue - (Unit)rvalue
```

<a id="sym-1727948"></a>

## boost::polygon::predicated_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 319 · function

```
bool boost::polygon::predicated_swap(const bool & pred,T & a,T & b)
```

AST · строки 319–327

```
322 Объявляет — const T tmp = a;
323 Объявляет — const T* input[2] = {&b, &tmp};
324 Записывает в a значение *input[!pred]
325 Записывает в b значение *input[pred]
326 Возвращает pred
```

<a id="sym-1727949"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 351 · prototype

```
boost::polygon::direction_1d::direction_1d(int d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727950"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 353 · function

```
boost::polygon::direction_1d::direction_1d()
```

AST · строки 353–353

```
353 Инициализирует — : val_(LOW)
353 Пустое тело функции.
```

<a id="sym-1727951"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 354 · function

```
boost::polygon::direction_1d::direction_1d(const direction_1d & that)
```

AST · строки 354–354

```
354 Инициализирует — : val_(that.val_)
354 Пустое тело функции.
```

<a id="sym-1727952"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 355 · function

```
boost::polygon::direction_1d::direction_1d(const direction_1d_enum val)
```

AST · строки 355–355

```
355 Инициализирует — : val_(val)
355 Пустое тело функции.
```

<a id="sym-1727953"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 356 · prototype

```
boost::polygon::direction_1d::direction_1d(const direction_2d & that)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727992)

<a id="sym-1727954"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 357 · prototype

```
boost::polygon::direction_1d::direction_1d(const direction_3d & that)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728026)

<a id="sym-1727955"></a>

## boost::polygon::direction_1d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 358 · function

```
direction_1d & boost::polygon::direction_1d::operator =(const direction_1d & d)
```

Границы Ctags · строки 358–359

```
359 Записывает в val_ значение d.val_
359 Возвращает * this
```

<a id="sym-1727956"></a>

## boost::polygon::direction_1d::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 360 · function

```
bool boost::polygon::direction_1d::operator ==(direction_1d d) const
```

AST · строки 360–360

```
360 Возвращает (val_ == d.val_)
```

<a id="sym-1727957"></a>

## boost::polygon::direction_1d::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 361 · function

```
bool boost::polygon::direction_1d::operator !=(direction_1d d) const
```

AST · строки 361–361

```
361 Возвращает !((*this) == d)
```

<a id="sym-1727958"></a>

## boost::polygon::direction_1d::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 362 · function

```
unsigned int boost::polygon::direction_1d::to_int(void) const
```

AST · строки 362–362

```
362 Возвращает val_
```

<a id="sym-1727959"></a>

## boost::polygon::direction_1d::backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 363 · function

```
direction_1d & boost::polygon::direction_1d::backward()
```

Границы Ctags · строки 363–363

```
363 Обновляет val_ операцией ^= с 1
363 Возвращает *this
```

<a id="sym-1727960"></a>

## boost::polygon::direction_1d::get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 364 · function

```
int boost::polygon::direction_1d::get_sign() const
```

AST · строки 364–364

```
364 Возвращает val_ * 2 - 1
```

<a id="sym-1727961"></a>

## boost::polygon::orientation_2d::orientation_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 372 · prototype

```
boost::polygon::orientation_2d::orientation_2d(int o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727962"></a>

## boost::polygon::orientation_2d::orientation_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 374 · function

```
boost::polygon::orientation_2d::orientation_2d()
```

AST · строки 374–374

```
374 Инициализирует — : val_(HORIZONTAL)
374 Пустое тело функции.
```

<a id="sym-1727963"></a>

## boost::polygon::orientation_2d::orientation_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 375 · function

```
boost::polygon::orientation_2d::orientation_2d(const orientation_2d & ori)
```

AST · строки 375–375

```
375 Инициализирует — : val_(ori.val_)
375 Пустое тело функции.
```

<a id="sym-1727964"></a>

## boost::polygon::orientation_2d::orientation_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 376 · function

```
boost::polygon::orientation_2d::orientation_2d(const orientation_2d_enum val)
```

AST · строки 376–376

```
376 Инициализирует — : val_(val)
376 Пустое тело функции.
```

<a id="sym-1727965"></a>

## boost::polygon::orientation_2d::orientation_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 377 · prototype

```
boost::polygon::orientation_2d::orientation_2d(const direction_2d & that)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727993)

<a id="sym-1727966"></a>

## boost::polygon::orientation_2d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 378 · function

```
orientation_2d & boost::polygon::orientation_2d::operator =(const orientation_2d & ori)
```

Границы Ctags · строки 378–379

```
379 Записывает в val_ значение ori.val_
379 Возвращает * this
```

<a id="sym-1727967"></a>

## boost::polygon::orientation_2d::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 380 · function

```
bool boost::polygon::orientation_2d::operator ==(orientation_2d that) const
```

AST · строки 380–380

```
380 Возвращает (val_ == that.val_)
```

<a id="sym-1727968"></a>

## boost::polygon::orientation_2d::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 381 · function

```
bool boost::polygon::orientation_2d::operator !=(orientation_2d that) const
```

AST · строки 381–381

```
381 Возвращает (val_ != that.val_)
```

<a id="sym-1727969"></a>

## boost::polygon::orientation_2d::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 382 · function

```
unsigned int boost::polygon::orientation_2d::to_int() const
```

AST · строки 382–382

```
382 Возвращает (val_)
```

<a id="sym-1727970"></a>

## boost::polygon::orientation_2d::turn_90

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 383 · function

```
void boost::polygon::orientation_2d::turn_90()
```

AST · строки 383–383

```
383 Записывает в val_ значение val_^ 1
```

<a id="sym-1727971"></a>

## boost::polygon::orientation_2d::get_perpendicular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 384 · function

```
orientation_2d boost::polygon::orientation_2d::get_perpendicular() const
```

AST · строки 384–388

```
385 Объявляет — orientation_2d retval = *this;
386 Вызывает retval.turn_90()
387 Возвращает retval
```

<a id="sym-1727972"></a>

## boost::polygon::orientation_2d::get_direction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 389 · prototype

```
direction_2d boost::polygon::orientation_2d::get_direction(direction_1d dir) const
```

[Разбор связанной реализации](symbols-1728.md#sym-1727994)

<a id="sym-1727973"></a>

## boost::polygon::direction_2d::direction_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 398 · function

```
boost::polygon::direction_2d::direction_2d()
```

AST · строки 398–398

```
398 Инициализирует — : val_(WEST)
398 Пустое тело функции.
```

<a id="sym-1727974"></a>

## boost::polygon::direction_2d::direction_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 400 · function

```
boost::polygon::direction_2d::direction_2d(const direction_2d & that)
```

AST · строки 400–400

```
400 Инициализирует — : val_(that.val_)
400 Пустое тело функции.
```

<a id="sym-1727975"></a>

## boost::polygon::direction_2d::direction_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 402 · function

```
boost::polygon::direction_2d::direction_2d(const direction_2d_enum val)
```

AST · строки 402–402

```
402 Инициализирует — : val_(val)
402 Пустое тело функции.
```

<a id="sym-1727976"></a>

## boost::polygon::direction_2d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 404 · function

```
direction_2d & boost::polygon::direction_2d::operator =(const direction_2d & d)
```

Границы Ctags · строки 404–407

```
405 Записывает в val_ значение d.val_
406 Возвращает * this
```

<a id="sym-1727977"></a>

## boost::polygon::direction_2d::~direction_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 409 · function

```
boost::polygon::direction_2d::~direction_2d()
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-1727978"></a>

## boost::polygon::direction_2d::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 411 · function

```
bool boost::polygon::direction_2d::operator ==(direction_2d d) const
```

AST · строки 411–411

```
411 Возвращает (val_ == d.val_)
```

<a id="sym-1727979"></a>

## boost::polygon::direction_2d::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 412 · function

```
bool boost::polygon::direction_2d::operator !=(direction_2d d) const
```

AST · строки 412–412

```
412 Возвращает !((*this) == d)
```

<a id="sym-1727980"></a>

## boost::polygon::direction_2d::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 413 · function

```
bool boost::polygon::direction_2d::operator <(direction_2d d) const
```

AST · строки 413–413

```
413 Возвращает (val_ < d.val_)
```

<a id="sym-1727981"></a>

## boost::polygon::direction_2d::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 414 · function

```
bool boost::polygon::direction_2d::operator <=(direction_2d d) const
```

AST · строки 414–414

```
414 Возвращает (val_ <= d.val_)
```

<a id="sym-1727982"></a>

## boost::polygon::direction_2d::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 415 · function

```
bool boost::polygon::direction_2d::operator >(direction_2d d) const
```

AST · строки 415–415

```
415 Возвращает (val_ > d.val_)
```

<a id="sym-1727983"></a>

## boost::polygon::direction_2d::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 416 · function

```
bool boost::polygon::direction_2d::operator >=(direction_2d d) const
```

AST · строки 416–416

```
416 Возвращает (val_ >= d.val_)
```

<a id="sym-1727984"></a>

## boost::polygon::direction_2d::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 419 · function

```
unsigned int boost::polygon::direction_2d::to_int(void) const
```

AST · строки 419–419

```
419 Возвращает val_
```

<a id="sym-1727985"></a>

## boost::polygon::direction_2d::backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 421 · function

```
direction_2d boost::polygon::direction_2d::backward() const
```

AST · строки 421–424

```
423 Возвращает direction_2d(direction_2d_enum(val_ ^ 1))
```

<a id="sym-1727986"></a>

## boost::polygon::direction_2d::turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 427 · function

```
direction_2d boost::polygon::direction_2d::turn(direction_1d t) const
```

AST · строки 427–429

```
428 Возвращает direction_2d(direction_2d_enum(val_ ^ 3 ^ (val_ >> 1) ^ t.to_int()))
```

<a id="sym-1727987"></a>

## boost::polygon::direction_2d::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 432 · function

```
direction_2d boost::polygon::direction_2d::left() const
```

Возвращает результат turn с аргументами HIGH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает turn(HIGH)
```

<a id="sym-1727988"></a>

## boost::polygon::direction_2d::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 435 · function

```
direction_2d boost::polygon::direction_2d::right() const
```

Возвращает результат turn с аргументами LOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает turn(LOW)
```

<a id="sym-1727989"></a>

## boost::polygon::direction_2d::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 438 · function

```
bool boost::polygon::direction_2d::is_positive() const
```

AST · строки 438–438

```
438 Возвращает (val_ & 1)
```

<a id="sym-1727990"></a>

## boost::polygon::direction_2d::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 439 · function

```
bool boost::polygon::direction_2d::is_negative() const
```

AST · строки 439–439

```
439 Возвращает !is_positive()
```

<a id="sym-1727991"></a>

## boost::polygon::direction_2d::get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 440 · function

```
int boost::polygon::direction_2d::get_sign() const
```

AST · строки 440–440

```
440 Возвращает ((is_positive()) << 1) -1
```

<a id="sym-1727992"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 444 · function

```
boost::polygon::direction_1d::direction_1d(const direction_2d & that)
```

AST · строки 444–444

```
444 Инициализирует — : val_(that.to_int() & 1)
444 Пустое тело функции.
```

<a id="sym-1727993"></a>

## boost::polygon::orientation_2d::orientation_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 446 · function

```
boost::polygon::orientation_2d::orientation_2d(const direction_2d & that)
```

AST · строки 446–446

```
446 Инициализирует — : val_(that.to_int() >> 1)
446 Пустое тело функции.
```

<a id="sym-1727994"></a>

## boost::polygon::orientation_2d::get_direction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 448 · function

```
direction_2d boost::polygon::orientation_2d::get_direction(direction_1d dir) const
```

AST · строки 448–450

```
449 Возвращает direction_2d(direction_2d_enum((val_ << 1) + dir.to_int()))
```

<a id="sym-1727995"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 455 · prototype

```
boost::polygon::orientation_3d::orientation_3d(int o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1727996"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 457 · function

```
boost::polygon::orientation_3d::orientation_3d()
```

AST · строки 457–457

```
457 Инициализирует — : val_((int)HORIZONTAL)
457 Пустое тело функции.
```

<a id="sym-1727997"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 458 · function

```
boost::polygon::orientation_3d::orientation_3d(const orientation_3d & ori)
```

AST · строки 458–458

```
458 Инициализирует — : val_(ori.val_)
458 Пустое тело функции.
```

<a id="sym-1727998"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 459 · function

```
boost::polygon::orientation_3d::orientation_3d(orientation_2d ori)
```

AST · строки 459–459

```
459 Инициализирует — : val_(ori.to_int())
459 Пустое тело функции.
```

<a id="sym-1727999"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 460 · function

```
boost::polygon::orientation_3d::orientation_3d(const orientation_3d_enum val)
```

AST · строки 460–460

```
460 Инициализирует — : val_(val)
460 Пустое тело функции.
```

<a id="sym-1728000"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 461 · prototype

```
boost::polygon::orientation_3d::orientation_3d(const direction_2d & that)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728028)

