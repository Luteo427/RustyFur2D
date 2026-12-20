# Записи 1728001–1729000

[По модулям](README.md) · [Предыдущий том](symbols-1728.md) · [Следующий том](symbols-1730.md)

<a id="sym-1728001"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 462 · prototype

```
boost::polygon::orientation_3d::orientation_3d(const direction_3d & that)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728027)

<a id="sym-1728002"></a>

## boost::polygon::orientation_3d::~orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 463 · function

```
boost::polygon::orientation_3d::~orientation_3d()
```

AST · строки 463–463

```
463 Пустое тело функции.
```

<a id="sym-1728003"></a>

## boost::polygon::orientation_3d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 464 · function

```
orientation_3d & boost::polygon::orientation_3d::operator =(const orientation_3d & ori)
```

Границы Ctags · строки 464–465

```
465 Записывает в val_ значение ori.val_
465 Возвращает * this
```

<a id="sym-1728004"></a>

## boost::polygon::orientation_3d::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 466 · function

```
bool boost::polygon::orientation_3d::operator ==(orientation_3d that) const
```

AST · строки 466–466

```
466 Возвращает (val_ == that.val_)
```

<a id="sym-1728005"></a>

## boost::polygon::orientation_3d::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 467 · function

```
bool boost::polygon::orientation_3d::operator !=(orientation_3d that) const
```

AST · строки 467–467

```
467 Возвращает (val_ != that.val_)
```

<a id="sym-1728006"></a>

## boost::polygon::orientation_3d::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 468 · function

```
unsigned int boost::polygon::orientation_3d::to_int() const
```

AST · строки 468–468

```
468 Возвращает (val_)
```

<a id="sym-1728007"></a>

## boost::polygon::orientation_3d::get_direction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 469 · prototype

```
direction_3d boost::polygon::orientation_3d::get_direction(direction_1d dir) const
```

[Разбор связанной реализации](symbols-1729.md#sym-1728029)

<a id="sym-1728008"></a>

## boost::polygon::direction_3d::direction_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 478 · function

```
boost::polygon::direction_3d::direction_3d()
```

AST · строки 478–478

```
478 Инициализирует — : val_(WEST)
478 Пустое тело функции.
```

<a id="sym-1728009"></a>

## boost::polygon::direction_3d::direction_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 480 · function

```
boost::polygon::direction_3d::direction_3d(direction_2d that)
```

AST · строки 480–480

```
480 Инициализирует — : val_(that.to_int())
480 Пустое тело функции.
```

<a id="sym-1728010"></a>

## boost::polygon::direction_3d::direction_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 481 · function

```
boost::polygon::direction_3d::direction_3d(const direction_3d & that)
```

AST · строки 481–481

```
481 Инициализирует — : val_(that.val_)
481 Пустое тело функции.
```

<a id="sym-1728011"></a>

## boost::polygon::direction_3d::direction_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 483 · function

```
boost::polygon::direction_3d::direction_3d(const direction_2d_enum val)
```

AST · строки 483–483

```
483 Инициализирует — : val_(val)
483 Пустое тело функции.
```

<a id="sym-1728012"></a>

## boost::polygon::direction_3d::direction_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 484 · function

```
boost::polygon::direction_3d::direction_3d(const direction_3d_enum val)
```

AST · строки 484–484

```
484 Инициализирует — : val_(val)
484 Пустое тело функции.
```

<a id="sym-1728013"></a>

## boost::polygon::direction_3d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 486 · function

```
direction_3d & boost::polygon::direction_3d::operator =(direction_3d d)
```

Границы Ctags · строки 486–489

```
487 Записывает в val_ значение d.val_
488 Возвращает * this
```

<a id="sym-1728014"></a>

## boost::polygon::direction_3d::~direction_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 491 · function

```
boost::polygon::direction_3d::~direction_3d()
```

AST · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-1728015"></a>

## boost::polygon::direction_3d::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 493 · function

```
bool boost::polygon::direction_3d::operator ==(direction_3d d) const
```

AST · строки 493–493

```
493 Возвращает (val_ == d.val_)
```

<a id="sym-1728016"></a>

## boost::polygon::direction_3d::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 494 · function

```
bool boost::polygon::direction_3d::operator !=(direction_3d d) const
```

AST · строки 494–494

```
494 Возвращает !((*this) == d)
```

<a id="sym-1728017"></a>

## boost::polygon::direction_3d::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 495 · function

```
bool boost::polygon::direction_3d::operator <(direction_3d d) const
```

AST · строки 495–495

```
495 Возвращает (val_ < d.val_)
```

<a id="sym-1728018"></a>

## boost::polygon::direction_3d::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 496 · function

```
bool boost::polygon::direction_3d::operator <=(direction_3d d) const
```

AST · строки 496–496

```
496 Возвращает (val_ <= d.val_)
```

<a id="sym-1728019"></a>

## boost::polygon::direction_3d::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 497 · function

```
bool boost::polygon::direction_3d::operator >(direction_3d d) const
```

AST · строки 497–497

```
497 Возвращает (val_ > d.val_)
```

<a id="sym-1728020"></a>

## boost::polygon::direction_3d::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 498 · function

```
bool boost::polygon::direction_3d::operator >=(direction_3d d) const
```

AST · строки 498–498

```
498 Возвращает (val_ >= d.val_)
```

<a id="sym-1728021"></a>

## boost::polygon::direction_3d::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 501 · function

```
unsigned int boost::polygon::direction_3d::to_int(void) const
```

AST · строки 501–501

```
501 Возвращает val_
```

<a id="sym-1728022"></a>

## boost::polygon::direction_3d::backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 503 · function

```
direction_3d boost::polygon::direction_3d::backward() const
```

AST · строки 503–506

```
505 Возвращает direction_2d(direction_2d_enum(val_ ^ 1))
```

<a id="sym-1728023"></a>

## boost::polygon::direction_3d::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 509 · function

```
bool boost::polygon::direction_3d::is_positive() const
```

AST · строки 509–509

```
509 Возвращает (val_ & 1)
```

<a id="sym-1728024"></a>

## boost::polygon::direction_3d::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 510 · function

```
bool boost::polygon::direction_3d::is_negative() const
```

AST · строки 510–510

```
510 Возвращает !is_positive()
```

<a id="sym-1728025"></a>

## boost::polygon::direction_3d::get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 511 · function

```
int boost::polygon::direction_3d::get_sign() const
```

AST · строки 511–511

```
511 Возвращает ((is_positive()) << 1) -1
```

<a id="sym-1728026"></a>

## boost::polygon::direction_1d::direction_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 515 · function

```
boost::polygon::direction_1d::direction_1d(const direction_3d & that)
```

AST · строки 515–515

```
515 Инициализирует — : val_(that.to_int() & 1)
515 Пустое тело функции.
```

<a id="sym-1728027"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 516 · function

```
boost::polygon::orientation_3d::orientation_3d(const direction_3d & that)
```

AST · строки 516–516

```
516 Инициализирует — : val_(that.to_int() >> 1)
516 Пустое тело функции.
```

<a id="sym-1728028"></a>

## boost::polygon::orientation_3d::orientation_3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 517 · function

```
boost::polygon::orientation_3d::orientation_3d(const direction_2d & that)
```

AST · строки 517–517

```
517 Инициализирует — : val_(that.to_int() >> 1)
517 Пустое тело функции.
```

<a id="sym-1728029"></a>

## boost::polygon::orientation_3d::get_direction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/isotropy.hpp, строка 519 · function

```
direction_3d boost::polygon::orientation_3d::get_direction(direction_1d dir) const
```

AST · строки 519–521

```
520 Возвращает direction_3d(direction_3d_enum((val_ << 1) + dir.to_int()))
```

<a id="sym-1728030"></a>

## boost::polygon::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 118 · function

```
boost::polygon::get(const PointType & point,orientation_2d orient)
```

AST · строки 118–120

```
119 Возвращает point_traits<PointType>::get(point, orient)
```

<a id="sym-1728031"></a>

## boost::polygon::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 133 · function

```
enable_if<typename gtl_and<y_pt_set,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,void>::type boost::polygon::set(PointType & point,orientation_2d orient,typename point_mutable_traits<PointType>::coordinate_type value)
```

AST · строки 133–136

```
135 Вызывает point_mutable_traits<PointType>::set(point, orient, value)
```

<a id="sym-1728032"></a>

## boost::polygon::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 148 · function

```
enable_if<typename gtl_and<y_pt_construct,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,PointType>::type boost::polygon::construct(typename point_mutable_traits<PointType>::coordinate_type x,typename point_mutable_traits<PointType>::coordinate_type y)
```

Границы Ctags · строки 148–152

```
151 Возвращает point_mutable_traits<PointType>::construct(x, y)
```

<a id="sym-1728033"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 167 · function

```
boost::polygon::assign(PointType1 & lvalue,const PointType2 & rvalue)
```

Границы Ctags · строки 167–171

```
168 Вызывает set(lvalue, HORIZONTAL, get(rvalue, HORIZONTAL))
169 Вызывает set(lvalue, VERTICAL, get(rvalue, VERTICAL))
170 Возвращает lvalue
```

<a id="sym-1728034"></a>

## boost::polygon::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 184 · function

```
boost::polygon::x(const PointType & point)
```

Возвращает результат get с аргументами point, HORIZONTAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает get(point, HORIZONTAL)
```

<a id="sym-1728035"></a>

## boost::polygon::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 199 · function

```
boost::polygon::y(const PointType & point)
```

Возвращает результат get с аргументами point, VERTICAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–201

```
200 Возвращает get(point, VERTICAL)
```

<a id="sym-1728036"></a>

## boost::polygon::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 213 · function

```
enable_if<typename gtl_and<y_p_sx,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,void>::type boost::polygon::x(PointType & point,typename point_mutable_traits<PointType>::coordinate_type value)
```

Передаёт управление set с аргументами point, HORIZONTAL, value. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает set(point, HORIZONTAL, value)
```

<a id="sym-1728037"></a>

## boost::polygon::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 228 · function

```
enable_if<typename gtl_and<y_p_sy,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,void>::type boost::polygon::y(PointType & point,typename point_mutable_traits<PointType>::coordinate_type value)
```

Передаёт управление set с аргументами point, VERTICAL, value. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает set(point, VERTICAL, value)
```

<a id="sym-1728038"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 246 · function

```
boost::polygon::equivalence(const PointType1 & point1,const PointType2 & point2)
```

AST · строки 246–249

```
248 Возвращает (x(point1) == x(point2)) && (y(point1) == y(point2))
```

<a id="sym-1728039"></a>

## boost::polygon::manhattan_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 265 · function

```
boost::polygon::manhattan_distance(const PointType1 & point1,const PointType2 & point2)
```

AST · строки 265–268

```
266 Возвращает euclidean_distance(point1, point2, HORIZONTAL) + euclidean_distance(point1, point2, VERTICAL)
```

<a id="sym-1728040"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 284 · function

```
boost::polygon::euclidean_distance(const PointType1 & point1,const PointType2 & point2,orientation_2d orient)
```

AST · строки 284–291

```
288 Объявляет — typename point_difference_type<PointType1>::type dif = get(point1, orient) - get(point2, orient);
290 Возвращает (dif < 0) ? -dif : dif
```

<a id="sym-1728041"></a>

## boost::polygon::distance_squared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 307 · function

```
boost::polygon::distance_squared(const PointType1 & point1,const PointType2 & point2)
```

AST · строки 307–315

```
308 Объявляет — typename point_difference_type<PointType1>::type dx = euclidean_distance(point1, point2, HORIZONTAL);
310 Объявляет — typename point_difference_type<PointType1>::type dy = euclidean_distance(point1, point2, VERTICAL);
312 Обновляет dx операцией *= с dx
313 Обновляет dy операцией *= с dy
314 Возвращает dx + dy
```

<a id="sym-1728042"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 331 · function

```
boost::polygon::euclidean_distance(const PointType1 & point1,const PointType2 & point2)
```

AST · строки 331–334

```
332 Возвращает (std::sqrt)( static_cast<double>(distance_squared(point1, point2)))
```

<a id="sym-1728043"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 349 · function

```
boost::polygon::convolve(PointType1 & lvalue,const PointType2 & rvalue)
```

Границы Ctags · строки 349–353

```
350 Вызывает x(lvalue, x(lvalue) + x(rvalue))
351 Вызывает y(lvalue, y(lvalue) + y(rvalue))
352 Возвращает lvalue
```

<a id="sym-1728044"></a>

## boost::polygon::deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 368 · function

```
boost::polygon::deconvolve(PointType1 & lvalue,const PointType2 & rvalue)
```

Границы Ctags · строки 368–372

```
369 Вызывает x(lvalue, x(lvalue) - x(rvalue))
370 Вызывает y(lvalue, y(lvalue) - y(rvalue))
371 Возвращает lvalue
```

<a id="sym-1728045"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 384 · function

```
enable_if<typename gtl_and<y_pt_scale_up,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,PointType>::type & boost::polygon::scale_up(PointType & point,CType factor)
```

Границы Ctags · строки 384–389

```
385 Операция — typedef typename point_coordinate_type<PointType>::type Unit;
386 Вызывает x(point, x(point) * (Unit)factor)
387 Вызывает y(point, y(point) * (Unit)factor)
388 Возвращает point
```

<a id="sym-1728046"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 401 · function

```
enable_if<typename gtl_and<y_pt_scale_down,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,PointType>::type & boost::polygon::scale_down(PointType & point,CType factor)
```

Границы Ctags · строки 401–407

```
402 Операция — typedef typename point_coordinate_type<PointType>::type Unit;
403 Операция — typedef typename coordinate_traits<Unit>::coordinate_distance dt;
404 Вызывает x(point, scaling_policy<Unit>::round((dt)(x(point)) / (dt)factor))
405 Вызывает y(point, scaling_policy<Unit>::round((dt)(y(point)) / (dt)factor))
406 Возвращает point
```

<a id="sym-1728047"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 419 · function

```
enable_if<typename gtl_and<y_pt_scale,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,PointType>::type & boost::polygon::scale(PointType & point,const ScaleType & scaling)
```

Границы Ctags · строки 419–427

```
420 Операция — typedef typename point_coordinate_type<PointType>::type Unit;
421 Объявляет — Unit x_coord(x(point));
422 Объявляет — Unit y_coord(y(point));
423 Вызывает scaling.scale(x_coord, y_coord)
424 Вызывает x(point, x_coord)
425 Вызывает y(point, y_coord)
426 Возвращает point
```

<a id="sym-1728048"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 439 · function

```
enable_if<typename gtl_and<y_pt_transform,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,PointType>::type & boost::polygon::transform(PointType & point,const TransformType & transform)
```

Границы Ctags · строки 439–447

```
440 Операция — typedef typename point_coordinate_type<PointType>::type Unit;
441 Объявляет — Unit x_coord(x(point));
442 Объявляет — Unit y_coord(y(point));
443 Вызывает transform.transform(x_coord, y_coord)
444 Вызывает x(point, x_coord)
445 Вызывает y(point, y_coord)
446 Возвращает point
```

<a id="sym-1728049"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_concept.hpp, строка 459 · function

```
enable_if<typename gtl_and<y_pt_move,typename is_mutable_point_concept<typename geometry_concept<PointType>::type>::type>::type,PointType>::type & boost::polygon::move(PointType & point,orientation_2d orient,typename point_coordinate_type<PointType>::type displacement)
```

Границы Ctags · строки 459–465

```
461 Операция — typedef typename point_coordinate_type<PointType>::type Unit;
462 Объявляет — Unit coord = get(point, orient);
463 Вызывает set(point, orient, coord + displacement)
464 Возвращает point
```

<a id="sym-1728050"></a>

## boost::polygon::point_data::point_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 26 · function

```
boost::polygon::point_data::point_data()
```

Границы Ctags · строки 26–30

```
30 Пустое тело функции.
```

<a id="sym-1728051"></a>

## boost::polygon::point_data::point_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 32 · function

```
boost::polygon::point_data::point_data(coordinate_type x,coordinate_type y)
```

AST · строки 32–35

```
33 Записывает в coords_[HORIZONTAL] значение x
34 Записывает в coords_[VERTICAL] значение y
```

<a id="sym-1728052"></a>

## boost::polygon::point_data::point_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 37 · function

```
boost::polygon::point_data::point_data(const point_data & that)
```

AST · строки 37–40

```
38 Записывает в coords_[0] значение that.coords_[0]
39 Записывает в coords_[1] значение that.coords_[1]
```

<a id="sym-1728053"></a>

## boost::polygon::point_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 42 · function

```
point_data & boost::polygon::point_data::operator =(const point_data & that)
```

Границы Ctags · строки 42–46

```
43 Записывает в coords_[0] значение that.coords_[0]
44 Записывает в coords_[1] значение that.coords_[1]
45 Возвращает *this
```

<a id="sym-1728054"></a>

## boost::polygon::point_data::point_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 51 · function

```
boost::polygon::point_data::point_data(const PointType & that)
```

AST · строки 51–53

```
52 Записывает в *this значение that
```

<a id="sym-1728055"></a>

## boost::polygon::point_data::point_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 56 · function

```
boost::polygon::point_data::point_data(const PointType & that)
```

AST · строки 56–58

```
57 Записывает в *this значение that
```

<a id="sym-1728056"></a>

## boost::polygon::point_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 62 · function

```
point_data & boost::polygon::point_data::operator =(const PointType & that)
```

Границы Ctags · строки 62–65

```
63 Вызывает assign(*this, that)
64 Возвращает *this
```

<a id="sym-1728057"></a>

## boost::polygon::point_data::point_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 69 · function

```
boost::polygon::point_data::point_data(const point_data<CT> & that)
```

AST · строки 69–72

```
70 Записывает в coords_[HORIZONTAL] значение (coordinate_type)that.x()
71 Записывает в coords_[VERTICAL] значение (coordinate_type)that.y()
```

<a id="sym-1728058"></a>

## boost::polygon::point_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 74 · function

```
coordinate_type boost::polygon::point_data::get(orientation_2d orient) const
```

AST · строки 74–76

```
75 Возвращает coords_[orient.to_int()]
```

<a id="sym-1728059"></a>

## boost::polygon::point_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 78 · function

```
void boost::polygon::point_data::set(orientation_2d orient,coordinate_type value)
```

AST · строки 78–80

```
79 Записывает в coords_[orient.to_int()] значение value
```

<a id="sym-1728060"></a>

## boost::polygon::point_data::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 82 · function

```
coordinate_type boost::polygon::point_data::x() const
```

Возвращает результат индексирования coords_ значением HORIZONTAL. Проверка допустимости индекса внутри оператора [] зависит от типа coords_.

AST · строки 82–84

```
83 Возвращает coords_[HORIZONTAL]
```

<a id="sym-1728061"></a>

## boost::polygon::point_data::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 86 · function

```
point_data & boost::polygon::point_data::x(coordinate_type value)
```

Границы Ctags · строки 86–89

```
87 Записывает в coords_[HORIZONTAL] значение value
88 Возвращает *this
```

<a id="sym-1728062"></a>

## boost::polygon::point_data::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 91 · function

```
coordinate_type boost::polygon::point_data::y() const
```

Возвращает результат индексирования coords_ значением VERTICAL. Проверка допустимости индекса внутри оператора [] зависит от типа coords_.

AST · строки 91–93

```
92 Возвращает coords_[VERTICAL]
```

<a id="sym-1728063"></a>

## boost::polygon::point_data::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 95 · function

```
point_data & boost::polygon::point_data::y(coordinate_type value)
```

Границы Ctags · строки 95–98

```
96 Записывает в coords_[VERTICAL] значение value
97 Возвращает *this
```

<a id="sym-1728064"></a>

## boost::polygon::point_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 100 · function

```
bool boost::polygon::point_data::operator ==(const point_data & that) const
```

AST · строки 100–103

```
101 Возвращает (coords_[0] == that.coords_[0]) && (coords_[1] == that.coords_[1])
```

<a id="sym-1728065"></a>

## boost::polygon::point_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 105 · function

```
bool boost::polygon::point_data::operator !=(const point_data & that) const
```

AST · строки 105–107

```
106 Возвращает !(*this == that)
```

<a id="sym-1728066"></a>

## boost::polygon::point_data::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 109 · function

```
bool boost::polygon::point_data::operator <(const point_data & that) const
```

AST · строки 109–113

```
110 Возвращает (coords_[0] < that.coords_[0]) || ((coords_[0] == that.coords_[0]) && (coords_[1] < that.coords_[1]))
```

<a id="sym-1728067"></a>

## boost::polygon::point_data::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 115 · function

```
bool boost::polygon::point_data::operator <=(const point_data & that) const
```

AST · строки 115–117

```
116 Возвращает !(that < *this)
```

<a id="sym-1728068"></a>

## boost::polygon::point_data::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 119 · function

```
bool boost::polygon::point_data::operator >(const point_data & that) const
```

AST · строки 119–121

```
120 Возвращает that < *this
```

<a id="sym-1728069"></a>

## boost::polygon::point_data::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_data.hpp, строка 123 · function

```
bool boost::polygon::point_data::operator >=(const point_data & that) const
```

AST · строки 123–125

```
124 Возвращает !(*this < that)
```

<a id="sym-1728070"></a>

## boost::polygon::point_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_traits.hpp, строка 25 · function

```
coordinate_type boost::polygon::point_traits::get(const point_type & point,orientation_2d orient)
```

Возвращает результат point.get с аргументами orient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает point.get(orient)
```

<a id="sym-1728071"></a>

## boost::polygon::point_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_traits.hpp, строка 36 · function

```
void boost::polygon::point_mutable_traits::set(point_type & point,orientation_2d orient,coordinate_type value)
```

Передаёт управление point.set с аргументами orient, value. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает point.set(orient, value)
```

<a id="sym-1728072"></a>

## boost::polygon::point_mutable_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/point_traits.hpp, строка 41 · function

```
point_type boost::polygon::point_mutable_traits::construct(coordinate_type x,coordinate_type y)
```

Возвращает результат point_type с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает point_type(x, y)
```

<a id="sym-1728073"></a>

## boost::polygon::polygon_45_data::polygon_45_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 23 · function

```
boost::polygon::polygon_45_data::polygon_45_data()
```

AST · строки 23–23

```
23 Инициализирует — : coords_()
23 Пустое тело функции.
```

<a id="sym-1728074"></a>

## boost::polygon::polygon_45_data::polygon_45_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 26 · function

```
boost::polygon::polygon_45_data::polygon_45_data(iT input_begin,iT input_end)
```

AST · строки 26–26

```
26 Инициализирует — : coords_(input_begin, input_end)
26 Пустое тело функции.
```

<a id="sym-1728075"></a>

## boost::polygon::polygon_45_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 29 · function

```
polygon_45_data & boost::polygon::polygon_45_data::set(iT input_begin,iT input_end)
```

Границы Ctags · строки 29–33

```
30 Вызывает coords_.clear()
31 Вызывает coords_.insert(coords_.end(), input_begin, input_end)
32 Возвращает *this
```

<a id="sym-1728076"></a>

## boost::polygon::polygon_45_data::polygon_45_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 36 · function

```
boost::polygon::polygon_45_data::polygon_45_data(const polygon_45_data & that)
```

AST · строки 36–36

```
36 Инициализирует — : coords_(that.coords_)
36 Пустое тело функции.
```

<a id="sym-1728077"></a>

## boost::polygon::polygon_45_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 39 · function

```
polygon_45_data & boost::polygon::polygon_45_data::operator =(const polygon_45_data & that)
```

Границы Ctags · строки 39–42

```
40 Записывает в coords_ значение that.coords_
41 Возвращает *this
```

<a id="sym-1728078"></a>

## boost::polygon::polygon_45_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 45 · prototype

```
polygon_45_data & boost::polygon::polygon_45_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728079"></a>

## boost::polygon::polygon_45_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 47 · function

```
bool boost::polygon::polygon_45_data::operator ==(const polygon_45_data & that) const
```

AST · строки 47–53

```
48 Если (coords_.size() != that.coords_.size())
48   Возвращает false
49 Цикл — for(std::size_t i = 0; i < coords_.size(); ++i)
50   Если (coords_[i] != that.coords_[i])
50     Возвращает false
52 Возвращает true
```

<a id="sym-1728080"></a>

## boost::polygon::polygon_45_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 55 · function

```
bool boost::polygon::polygon_45_data::operator !=(const polygon_45_data & that) const
```

AST · строки 55–55

```
55 Возвращает !((*this) == that)
```

<a id="sym-1728081"></a>

## boost::polygon::polygon_45_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 58 · function

```
iterator_type boost::polygon::polygon_45_data::begin() const
```

Возвращает результат coords_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает coords_.begin()
```

<a id="sym-1728082"></a>

## boost::polygon::polygon_45_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 61 · function

```
iterator_type boost::polygon::polygon_45_data::end() const
```

Возвращает результат coords_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает coords_.end()
```

<a id="sym-1728083"></a>

## boost::polygon::polygon_45_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_data.hpp, строка 63 · function

```
std::size_t boost::polygon::polygon_45_data::size() const
```

Возвращает результат coords_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает coords_.size()
```

<a id="sym-1728084"></a>

## boost::polygon::begin_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 28 · function

```
enable_if<typename gtl_if<typename is_polygon_45_or_90_set_type<polygon_set_type>::type>::type,typename polygon_45_set_traits<polygon_set_type>::iterator_type>::type boost::polygon::begin_45_set_data(const polygon_set_type & polygon_set)
```

AST · строки 28–30

```
29 Возвращает polygon_45_set_traits<polygon_set_type>::begin(polygon_set)
```

<a id="sym-1728085"></a>

## boost::polygon::end_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 35 · function

```
enable_if<typename gtl_if<typename is_polygon_45_or_90_set_type<polygon_set_type>::type>::type,typename polygon_45_set_traits<polygon_set_type>::iterator_type>::type boost::polygon::end_45_set_data(const polygon_set_type & polygon_set)
```

AST · строки 35–37

```
36 Возвращает polygon_45_set_traits<polygon_set_type>::end(polygon_set)
```

<a id="sym-1728086"></a>

## boost::polygon::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 42 · function

```
enable_if<typename gtl_if<typename is_polygon_45_set_type<polygon_set_type>::type>::type,bool>::type boost::polygon::clean(const polygon_set_type & polygon_set)
```

AST · строки 42–44

```
43 Возвращает polygon_45_set_traits<polygon_set_type>::clean(polygon_set)
```

<a id="sym-1728087"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 51 · function

```
boost::polygon::assign(polygon_set_type_1 & lvalue,const polygon_set_type_2 & rvalue)
```

AST · строки 51–54

```
52 Вызывает polygon_45_set_mutable_traits<polygon_set_type_1>::set(lvalue, begin_45_set_data(rvalue), end_45_set_data(rvalue))
53 Возвращает lvalue
```

<a id="sym-1728088"></a>

## boost::polygon::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 60 · function

```
enable_if<typename gtl_if<typename is_polygon_45_set_type<polygon_set_type>::type>::type,void>::type boost::polygon::get_trapezoids(output_container_type & output,const polygon_set_type & polygon_set)
```

AST · строки 60–65

```
61 Вызывает clean(polygon_set)
62 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type>::coordinate_type> ps;
63 Вызывает assign(ps, polygon_set)
64 Вызывает ps.get_trapezoids(output)
```

<a id="sym-1728089"></a>

## boost::polygon::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 71 · function

```
enable_if<typename gtl_if<typename is_polygon_45_set_type<polygon_set_type>::type>::type,void>::type boost::polygon::get_trapezoids(output_container_type & output,const polygon_set_type & polygon_set,orientation_2d slicing_orientation)
```

AST · строки 71–76

```
72 Вызывает clean(polygon_set)
73 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type>::coordinate_type> ps;
74 Вызывает assign(ps, polygon_set)
75 Вызывает ps.get_trapezoids(output, slicing_orientation)
```

<a id="sym-1728090"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 85 · function

```
boost::polygon::equivalence(const polygon_set_type_1 & lvalue,const polygon_set_type_2 & rvalue)
```

AST · строки 85–92

```
87 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type_1>::coordinate_type> ps1;
88 Вызывает assign(ps1, lvalue)
89 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type_2>::coordinate_type> ps2;
90 Вызывает assign(ps2, rvalue)
91 Возвращает ps1 == ps2
```

<a id="sym-1728091"></a>

## boost::polygon::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 98 · function

```
enable_if<typename gtl_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type>::type,void>::type boost::polygon::clear(polygon_set_type & polygon_set)
```

AST · строки 98–101

```
99 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type>::coordinate_type> ps;
100 Вызывает assign(polygon_set, ps)
```

<a id="sym-1728092"></a>

## boost::polygon::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 107 · function

```
enable_if<typename gtl_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type>::type,bool>::type boost::polygon::empty(const polygon_set_type & polygon_set)
```

AST · строки 107–113

```
108 Если (clean(polygon_set))
108   Возвращает begin_45_set_data(polygon_set) == end_45_set_data(polygon_set)
109 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type>::coordinate_type> ps;
110 Вызывает assign(ps, polygon_set)
111 Вызывает ps.clean()
112 Возвращает ps.empty()
```

<a id="sym-1728093"></a>

## boost::polygon::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 121 · function

```
boost::polygon::extents(rectangle_type & extents_rectangle,const polygon_set_type & polygon_set)
```

AST · строки 121–127

```
123 Вызывает clean(polygon_set)
124 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<polygon_set_type>::coordinate_type> ps;
125 Вызывает assign(ps, polygon_set)
126 Возвращает ps.extents(extents_rectangle)
```

<a id="sym-1728094"></a>

## boost::polygon::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 133 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::area_type>::type boost::polygon::area(const polygon_set_type & polygon_set)
```

AST · строки 133–144

```
134 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
135 Операция — typedef polygon_45_with_holes_data<Unit> p_type;
136 Операция — typedef typename coordinate_traits<Unit>::area_type area_type;
137 Объявляет — std::vector<p_type> polys;
138 Вызывает assign(polys, polygon_set)
139 Объявляет — area_type retval = (area_type)0;
140 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
141   Обновляет retval операцией += с area(polys[i])
143 Возвращает retval
```

<a id="sym-1728095"></a>

## boost::polygon::interact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 152 · function

```
boost::polygon::interact(polygon_set_type_1 & polygon_set_1,const polygon_set_type_2 & polygon_set_2)
```

AST · строки 152–170

```
153 Операция — typedef typename polygon_45_set_traits<polygon_set_type_1>::coordinate_type Unit;
154 Объявляет — std::vector<polygon_45_data<Unit> > polys;
155 Вызывает assign(polys, polygon_set_1)
156 Объявляет — std::vector<std::set<int> > graph(polys.size()+1, std::set<int>());
157 Объявляет — connectivity_extraction_45<Unit> ce;
158 Вызывает ce.insert(polygon_set_2)
159 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
160   Вызывает ce.insert(polys[i])
162 Вызывает ce.extract(graph)
163 Вызывает clear(polygon_set_1)
164 Объявляет — polygon_45_set_data<Unit> ps;
165 Цикл — for(std::set<int>::iterator itr = graph[0].begin(); itr != graph[0].end(); ++itr)
166   Вызывает ps.insert(polys[(*itr)-1])
168 Вызывает assign(polygon_set_1, ps)
169 Возвращает polygon_set_1
```

<a id="sym-1728096"></a>

## boost::polygon::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 184 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::resize(polygon_set_type & polygon_set,coord_type resizing,RoundingOption rounding=CLOSEST,CornerOption corner=INTERSECTION)
```

AST · строки 184–193

```
186 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
187 Вызывает clean(polygon_set)
188 Объявляет — polygon_45_set_data<Unit> ps;
189 Вызывает assign(ps, polygon_set)
190 Вызывает ps.resize(resizing, rounding, corner)
191 Вызывает assign(polygon_set, ps)
192 Возвращает polygon_set
```

<a id="sym-1728097"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 198 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

AST · строки 198–201

```
200 Возвращает resize(polygon_set, static_cast<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>(bloating))
```

<a id="sym-1728098"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 206 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type shrinking)
```

AST · строки 206–209

```
208 Возвращает resize(polygon_set, -(typename polygon_45_set_traits<polygon_set_type>::coordinate_type)shrinking)
```

<a id="sym-1728099"></a>

## boost::polygon::grow_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 214 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::grow_and(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

AST · строки 214–231

```
216 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
217 Объявляет — std::vector<polygon_45_data<Unit> > polys;
218 Вызывает assign(polys, polygon_set)
219 Вызывает clear(polygon_set)
220 Объявляет — polygon_45_set_data<Unit> ps;
221 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
222   Объявляет — polygon_45_set_data<Unit> tmpPs;
223   Вызывает tmpPs.insert(polys[i])
224   Вызывает bloat(tmpPs, bloating)
225   Вызывает tmpPs.clean()
226   Вызывает ps.insert(tmpPs)
228 Вызывает ps.self_intersect()
229 Вызывает assign(polygon_set, ps)
230 Возвращает polygon_set
```

<a id="sym-1728100"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 236 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale_up(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 236–245

```
238 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
239 Вызывает clean(polygon_set)
240 Объявляет — polygon_45_set_data<Unit> ps;
241 Вызывает assign(ps, polygon_set)
242 Вызывает ps.scale_up(factor)
243 Вызывает assign(polygon_set, ps)
244 Возвращает polygon_set
```

<a id="sym-1728101"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 250 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale_down(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 250–259

```
252 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
253 Вызывает clean(polygon_set)
254 Объявляет — polygon_45_set_data<Unit> ps;
255 Вызывает assign(ps, polygon_set)
256 Вызывает ps.scale_down(factor)
257 Вызывает assign(polygon_set, ps)
258 Возвращает polygon_set
```

<a id="sym-1728102"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 264 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale(polygon_set_type & polygon_set,double factor)
```

AST · строки 264–272

```
265 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
266 Вызывает clean(polygon_set)
267 Объявляет — polygon_45_set_data<Unit> ps;
268 Вызывает assign(ps, polygon_set)
269 Вызывает ps.scale(factor)
270 Вызывает assign(polygon_set, ps)
271 Возвращает polygon_set
```

<a id="sym-1728103"></a>

## boost::polygon::self_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 278 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::self_intersect(polygon_set_type & polygon_set)
```

AST · строки 278–285

```
279 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
280 Объявляет — polygon_45_set_data<Unit> ps;
281 Вызывает assign(ps, polygon_set)
282 Вызывает ps.self_intersect()
283 Вызывает assign(polygon_set, ps)
284 Возвращает polygon_set
```

<a id="sym-1728104"></a>

## boost::polygon::self_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 291 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::self_xor(polygon_set_type & polygon_set)
```

AST · строки 291–298

```
292 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
293 Объявляет — polygon_45_set_data<Unit> ps;
294 Вызывает assign(ps, polygon_set)
295 Вызывает ps.self_xor()
296 Вызывает assign(polygon_set, ps)
297 Возвращает polygon_set
```

<a id="sym-1728105"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 304 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::transform(polygon_set_type & polygon_set,const transformation_type & transformation)
```

AST · строки 304–313

```
306 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
307 Вызывает clean(polygon_set)
308 Объявляет — polygon_45_set_data<Unit> ps;
309 Вызывает assign(ps, polygon_set)
310 Вызывает ps.transform(transformation)
311 Вызывает assign(polygon_set, ps)
312 Возвращает polygon_set
```

<a id="sym-1728106"></a>

## boost::polygon::keep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 319 · function

```
enable_if<typename is_mutable_polygon_45_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::keep(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::area_type min_area,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::area_type max_area,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_width,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_width,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_height,typename coordinate_traits<typename polygon_45_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_height)
```

AST · строки 319–350

```
326 Операция — typedef typename polygon_45_set_traits<polygon_set_type>::coordinate_type Unit;
327 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type uat;
328 Объявляет — std::list<polygon_45_data<Unit> > polys;
329 Вызывает assign(polys, polygon_set)
330 Объявляет — typename std::list<polygon_45_data<Unit> >::iterator itr_nxt;
331 Цикл — for(typename std::list<polygon_45_data<Unit> >::iterator itr = polys.begin(); itr != polys.end(); itr = itr_nxt)
332   Записывает в itr_nxt значение itr
333   Операция — ++itr_nxt
334   Объявляет — rectangle_data<Unit> bbox;
335   Вызывает extents(bbox, *itr)
336   Объявляет — uat pwidth = delta(bbox, HORIZONTAL);
337   Если (pwidth > min_width && pwidth <= max_width)
338     Объявляет — uat pheight = delta(bbox, VERTICAL);
339     Если (pheight > min_height && pheight <= max_height)
340       Объявляет — typename coordinate_traits<Unit>::area_type parea = area(*itr);
341       Если (parea <= max_area && parea >= min_area)
342         Переходит к следующей итерации — continue;
346   Вызывает polys.erase(itr)
348 Вызывает assign(polygon_set, polys)
349 Возвращает polygon_set
```

<a id="sym-1728107"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 357 · function

```
boost::polygon::view_of::view_of(T & obj)
```

AST · строки 357–365

```
357 Инициализирует — : tp(&obj), polys()
358 Объявляет — std::vector<polygon_with_holes_data<coordinate_type> > gpolys;
359 Вызывает assign(gpolys, obj)
360 Цикл — for(typename std::vector<polygon_with_holes_data<coordinate_type> >::iterator itr = gpolys.begin(); itr != gpolys.end(); ++itr)
362   Вызывает polys.push_back(polygon_90_with_holes_data<coordinate_type>())
363   Вызывает assign(polys.back(), view_as<polygon_90_with_holes_concept>(*itr))
```

<a id="sym-1728108"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 366 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 366–374

```
366 Инициализирует — : tp(), polys()
367 Объявляет — std::vector<polygon_with_holes_data<coordinate_type> > gpolys;
368 Вызывает assign(gpolys, obj)
369 Цикл — for(typename std::vector<polygon_with_holes_data<coordinate_type> >::iterator itr = gpolys.begin(); itr != gpolys.end(); ++itr)
371   Вызывает polys.push_back(polygon_90_with_holes_data<coordinate_type>())
372   Вызывает assign(polys.back(), view_as<polygon_90_with_holes_concept>(*itr))
```

<a id="sym-1728109"></a>

## boost::polygon::view_of::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 379 · function

```
iterator_type boost::polygon::view_of::begin() const
```

Возвращает результат polys.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–381

```
380 Возвращает polys.begin()
```

<a id="sym-1728110"></a>

## boost::polygon::view_of::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 383 · function

```
iterator_type boost::polygon::view_of::end() const
```

Возвращает результат polys.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–385

```
384 Возвращает polys.end()
```

<a id="sym-1728111"></a>

## boost::polygon::view_of::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 387 · function

```
orientation_2d boost::polygon::view_of::orient() const
```

AST · строки 387–387

```
387 Возвращает HORIZONTAL
```

<a id="sym-1728112"></a>

## boost::polygon::view_of::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 389 · function

```
bool boost::polygon::view_of::clean() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 389–389

```
389 Возвращает false
```

<a id="sym-1728113"></a>

## boost::polygon::view_of::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 391 · function

```
bool boost::polygon::view_of::sorted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 391–391

```
391 Возвращает false
```

<a id="sym-1728114"></a>

## boost::polygon::view_of::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 393 · function

```
T & boost::polygon::view_of::get()
```

Границы Ctags · строки 393–393

```
393 Возвращает *tp
```

<a id="sym-1728115"></a>

## boost::polygon::polygon_90_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 403 · function

```
iterator_type boost::polygon::polygon_90_set_traits::begin(const view_of<polygon_90_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–405

```
404 Возвращает polygon_set.begin()
```

<a id="sym-1728116"></a>

## boost::polygon::polygon_90_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 407 · function

```
iterator_type boost::polygon::polygon_90_set_traits::end(const view_of<polygon_90_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–409

```
408 Возвращает polygon_set.end()
```

<a id="sym-1728117"></a>

## boost::polygon::polygon_90_set_traits::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 411 · function

```
orientation_2d boost::polygon::polygon_90_set_traits::orient(const view_of<polygon_90_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.orient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–412

```
412 Возвращает polygon_set.orient()
```

<a id="sym-1728118"></a>

## boost::polygon::polygon_90_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 414 · function

```
bool boost::polygon::polygon_90_set_traits::clean(const view_of<polygon_90_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.clean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–415

```
415 Возвращает polygon_set.clean()
```

<a id="sym-1728119"></a>

## boost::polygon::polygon_90_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 417 · function

```
bool boost::polygon::polygon_90_set_traits::sorted(const view_of<polygon_90_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.sorted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–418

```
418 Возвращает polygon_set.sorted()
```

<a id="sym-1728120"></a>

## boost::polygon::get_iterator_type_2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 434 · function

```
type boost::polygon::get_iterator_type_2::begin(const view_of<polygon_90_set_concept,T> & t)
```

Возвращает результат t.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает t.begin()
```

<a id="sym-1728121"></a>

## boost::polygon::get_iterator_type_2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_concept.hpp, строка 435 · function

```
type boost::polygon::get_iterator_type_2::end(const view_of<polygon_90_set_concept,T> & t)
```

Возвращает результат t.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает t.end()
```

<a id="sym-1728122"></a>

## boost::polygon::polygon_45_set_data::polygon_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 37 · function

```
boost::polygon::polygon_45_set_data::polygon_45_set_data()
```

AST · строки 37–37

```
37 Инициализирует — : error_data_(), data_(), dirty_(false), unsorted_(false), is_manhattan_(true)
37 Пустое тело функции.
```

<a id="sym-1728123"></a>

## boost::polygon::polygon_45_set_data::polygon_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 41 · function

```
boost::polygon::polygon_45_set_data::polygon_45_set_data(const geometry_type & that)
```

AST · строки 41–43

```
41 Инициализирует — : error_data_(), data_(), dirty_(false), unsorted_(false), is_manhattan_(true)
42 Вызывает insert(that)
```

<a id="sym-1728124"></a>

## boost::polygon::polygon_45_set_data::polygon_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 46 · function

```
boost::polygon::polygon_45_set_data::polygon_45_set_data(const polygon_45_set_data & that)
```

AST · строки 46–48

```
46 Инициализирует — : error_data_(that.error_data_), data_(that.data_), dirty_(that.dirty_), unsorted_(that.unsorted_), is_manhattan_(that.is_manhattan_)
48 Пустое тело функции.
```

<a id="sym-1728125"></a>

## boost::polygon::polygon_45_set_data::polygon_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 51 · function

```
boost::polygon::polygon_45_set_data::polygon_45_set_data(const polygon_45_set_view<ltype,rtype,op_type> & that)
```

AST · строки 51–54

```
51 Инициализирует — : error_data_(), data_(), dirty_(false), unsorted_(false), is_manhattan_(true)
53 Записывает в (*this) значение that.value()
```

<a id="sym-1728126"></a>

## boost::polygon::polygon_45_set_data::~polygon_45_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 57 · function

```
boost::polygon::polygon_45_set_data::~polygon_45_set_data()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1728127"></a>

## boost::polygon::polygon_45_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 60 · function

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator =(const polygon_45_set_data & that)
```

Границы Ctags · строки 60–68

```
61 Если (this == &that)
61   Возвращает *this
62 Записывает в error_data_ значение that.error_data_
63 Записывает в data_ значение that.data_
64 Записывает в dirty_ значение that.dirty_
65 Записывает в unsorted_ значение that.unsorted_
66 Записывает в is_manhattan_ значение that.is_manhattan_
67 Возвращает *this
```

<a id="sym-1728128"></a>

## boost::polygon::polygon_45_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 71 · function

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator =(const polygon_45_set_view<ltype,rtype,op_type> & that)
```

Границы Ctags · строки 71–74

```
72 Записывает в (*this) значение that.value()
73 Возвращает *this
```

<a id="sym-1728129"></a>

## boost::polygon::polygon_45_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 77 · function

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator =(const geometry_object & geometry)
```

Границы Ctags · строки 77–81

```
78 Вызывает data_.clear()
79 Вызывает insert(geometry)
80 Возвращает *this
```

<a id="sym-1728130"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 84 · function

```
void boost::polygon::polygon_45_set_data::insert(iterator_type input_begin,iterator_type input_end,bool is_hole=false)
```

AST · строки 84–92

```
85 Если (input_begin == input_end || (!data_.empty() && &(*input_begin) == &(*(data_.begin()))))
85   Завершает вызов без значения
86 Записывает в dirty_ значение true
87 Записывает в unsorted_ значение true
88 Цикл с условием — while(input_begin != input_end)
89   Вызывает insert(*input_begin, is_hole)
90   Операция — ++input_begin
```

<a id="sym-1728131"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 96 · function

```
void boost::polygon::polygon_45_set_data::insert(iT input_begin,iT input_end,bool is_hole=false)
```

AST · строки 96–104

```
97 Если (input_begin == input_end)
97   Завершает вызов без значения
98 Записывает в dirty_ значение true
99 Записывает в unsorted_ значение true
100 Цикл с условием — while(input_begin != input_end)
101   Вызывает insert(*input_begin, is_hole)
102   Операция — ++input_begin
```

<a id="sym-1728132"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 106 · prototype

```
void boost::polygon::polygon_45_set_data::insert(const polygon_45_set_data & polygon_set,bool is_hole=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1729.md#sym-1728123) · [строка 79](symbols-1729.md#sym-1728129) · [строка 224](symbols-1729.md#sym-1728157) · [строка 378](symbols-1729.md#sym-1728188)

<a id="sym-1728133"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 108 · prototype

```
void boost::polygon::polygon_45_set_data::insert(const polygon_45_set_data<coord_type> & polygon_set,bool is_hole=false)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728210)

<a id="sym-1728134"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 111 · function

```
void boost::polygon::polygon_45_set_data::insert(const geometry_type & geometry_object,bool is_hole=false)
```

AST с фрагментами · строки 111–113

```
112 Фрагмент с неоднозначным синтаксисом — insert_dispatch(geometry_object, is_hole, typename geometry_concept<geometry_type>::type())
112 Операция — ;
```

<a id="sym-1728135"></a>

## boost::polygon::polygon_45_set_data::insert_clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 115 · function

```
void boost::polygon::polygon_45_set_data::insert_clean(const Vertex45Compact & vertex_45,bool is_hole=false)
```

AST · строки 115–119

```
116 Если (vertex_45.count.is_45())
116   Записывает в is_manhattan_ значение false
117 Вызывает data_.push_back(vertex_45)
118 Если (is_hole)
118   Вызывает data_.back().count.invert()
```

<a id="sym-1728136"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 121 · function

```
void boost::polygon::polygon_45_set_data::insert(const Vertex45Compact & vertex_45,bool is_hole=false)
```

AST · строки 121–125

```
122 Записывает в dirty_ значение true
123 Записывает в unsorted_ значение true
124 Вызывает insert_clean(vertex_45, is_hole)
```

<a id="sym-1728137"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 128 · function

```
void boost::polygon::polygon_45_set_data::insert(const polygon_90_set_data<coordinate_type_2> & polygon_set,bool is_hole=false)
```

AST · строки 128–148

```
129 Если (polygon_set.orient() == VERTICAL)
130   Цикл — for(typename polygon_90_set_data<coordinate_type_2>::iterator_type itr = polygon_set.begin(); itr != polygon_set.end(); ++itr)
132     Объявляет — Vertex45Compact vertex_45(point_data<Unit>((*itr).first, (*itr).second.first), 2, (*itr).second.second);
133     Записывает в vertex_45.count[1] значение (*itr).second.second
134     Если (is_hole)
134       Обновляет vertex_45.count[1] операцией *= с - 1
135     Вызывает insert_clean(vertex_45, is_hole)
137 Иначе
138   Цикл — for(typename polygon_90_set_data<coordinate_type_2>::iterator_type itr = polygon_set.begin(); itr != polygon_set.end(); ++itr)
140     Объявляет — Vertex45Compact vertex_45(point_data<Unit>((*itr).second.first, (*itr).first), 2, (*itr).second.second);
141     Записывает в vertex_45.count[1] значение (*itr).second.second
142     Если (is_hole)
142       Обновляет vertex_45.count[1] операцией *= с - 1
143     Вызывает insert_clean(vertex_45, is_hole)
146 Записывает в dirty_ значение true
147 Записывает в unsorted_ значение true
```

<a id="sym-1728138"></a>

## boost::polygon::polygon_45_set_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 151 · function

```
void boost::polygon::polygon_45_set_data::get(output_container & output) const
```

AST с фрагментами · строки 151–153

```
152 Фрагмент с неоднозначным синтаксисом — get_dispatch(output, typename geometry_concept<typename output_container::value_type>::type())
152 Операция — ;
```

<a id="sym-1728139"></a>

## boost::polygon::polygon_45_set_data::has_error_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 155 · function

```
bool boost::polygon::polygon_45_set_data::has_error_data() const
```

AST · строки 155–155

```
155 Возвращает !error_data_.empty()
```

<a id="sym-1728140"></a>

## boost::polygon::polygon_45_set_data::error_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 156 · function

```
std::size_t boost::polygon::polygon_45_set_data::error_count() const
```

AST · строки 156–156

```
156 Возвращает error_data_.size() / 4
```

<a id="sym-1728141"></a>

## boost::polygon::polygon_45_set_data::get_error_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 157 · function

```
void boost::polygon::polygon_45_set_data::get_error_data(polygon_45_set_data & p) const
```

AST · строки 157–159

```
158 Вызывает p.data_.insert(p.data_.end(), error_data_.begin(), error_data_.end())
```

<a id="sym-1728142"></a>

## boost::polygon::polygon_45_set_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 162 · function

```
bool boost::polygon::polygon_45_set_data::operator ==(const polygon_45_set_data & p) const
```

AST · строки 162–166

```
163 Вызывает clean()
164 Вызывает p.clean()
165 Возвращает data_ == p.data_
```

<a id="sym-1728143"></a>

## boost::polygon::polygon_45_set_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 169 · function

```
bool boost::polygon::polygon_45_set_data::operator !=(const polygon_45_set_data & p) const
```

AST · строки 169–171

```
170 Возвращает !((*this) == p)
```

<a id="sym-1728144"></a>

## boost::polygon::polygon_45_set_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 174 · function

```
iterator_type boost::polygon::polygon_45_set_data::begin() const
```

Возвращает результат data_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает data_.begin()
```

<a id="sym-1728145"></a>

## boost::polygon::polygon_45_set_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 179 · function

```
iterator_type boost::polygon::polygon_45_set_data::end() const
```

Возвращает результат data_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает data_.end()
```

<a id="sym-1728146"></a>

## boost::polygon::polygon_45_set_data::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 183 · function

```
const value_type & boost::polygon::polygon_45_set_data::value() const
```

Границы Ctags · строки 183–185

```
184 Возвращает data_
```

<a id="sym-1728147"></a>

## boost::polygon::polygon_45_set_data::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 188 · function

```
void boost::polygon::polygon_45_set_data::clear()
```

AST · строки 188–188

```
188 Вызывает data_.clear()
188 Вызывает error_data_.clear()
188 Записывает в dirty_ значение unsorted_ = false
188 Записывает в is_manhattan_ значение true
```

<a id="sym-1728148"></a>

## boost::polygon::polygon_45_set_data::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 191 · function

```
bool boost::polygon::polygon_45_set_data::empty() const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает data_.empty()
```

<a id="sym-1728149"></a>

## boost::polygon::polygon_45_set_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 194 · function

```
std::size_t boost::polygon::polygon_45_set_data::size() const
```

AST · строки 194–194

```
194 Вызывает clean()
194 Возвращает data_.size()
```

<a id="sym-1728150"></a>

## boost::polygon::polygon_45_set_data::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 197 · function

```
std::size_t boost::polygon::polygon_45_set_data::capacity() const
```

Возвращает результат data_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает data_.capacity()
```

<a id="sym-1728151"></a>

## boost::polygon::polygon_45_set_data::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 200 · function

```
void boost::polygon::polygon_45_set_data::reserve(std::size_t size)
```

Возвращает результат data_.reserve с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает data_.reserve(size)
```

<a id="sym-1728152"></a>

## boost::polygon::polygon_45_set_data::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 203 · function

```
bool boost::polygon::polygon_45_set_data::sorted() const
```

Возвращает результат применения оператора ! к unsorted_.

AST · строки 203–203

```
203 Возвращает !unsorted_
```

<a id="sym-1728153"></a>

## boost::polygon::polygon_45_set_data::dirty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 206 · function

```
bool boost::polygon::polygon_45_set_data::dirty() const
```

AST · строки 206–206

```
206 Возвращает dirty_
```

<a id="sym-1728154"></a>

## boost::polygon::polygon_45_set_data::is_manhattan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 209 · function

```
bool boost::polygon::polygon_45_set_data::is_manhattan() const
```

AST · строки 209–209

```
209 Возвращает is_manhattan_
```

<a id="sym-1728155"></a>

## boost::polygon::polygon_45_set_data::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 211 · prototype

```
bool boost::polygon::polygon_45_set_data::clean() const
```

[Разбор связанной реализации](symbols-1729.md#sym-1728241)

<a id="sym-1728156"></a>

## boost::polygon::polygon_45_set_data::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 213 · function

```
void boost::polygon::polygon_45_set_data::sort() const
```

AST · строки 213–218

```
214 Если (unsorted_)
215   Вызывает polygon_sort(data_.begin(), data_.end())
216   Записывает в unsorted_ значение false
```

<a id="sym-1728157"></a>

## boost::polygon::polygon_45_set_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 221 · function

```
void boost::polygon::polygon_45_set_data::set(input_iterator_type input_begin,input_iterator_type input_end)
```

AST · строки 221–227

```
222 Вызывает data_.clear()
223 Вызывает reserve(std::distance(input_begin, input_end))
224 Вызывает insert(input_begin, input_end)
225 Записывает в dirty_ значение true
226 Записывает в unsorted_ значение true
```

<a id="sym-1728158"></a>

## boost::polygon::polygon_45_set_data::set_clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 229 · function

```
void boost::polygon::polygon_45_set_data::set_clean(const value_type & value)
```

AST · строки 229–233

```
230 Записывает в data_ значение value
231 Записывает в dirty_ значение false
232 Записывает в unsorted_ значение false
```

<a id="sym-1728159"></a>

## boost::polygon::polygon_45_set_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 235 · function

```
void boost::polygon::polygon_45_set_data::set(const value_type & value)
```

AST · строки 235–239

```
236 Записывает в data_ значение value
237 Записывает в dirty_ значение true
238 Записывает в unsorted_ значение true
```

<a id="sym-1728160"></a>

## boost::polygon::polygon_45_set_data::get_polygons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 243 · function

```
void boost::polygon::polygon_45_set_data::get_polygons(cT & container) const
```

AST · строки 243–245

```
244 Вызывает get_dispatch(container, polygon_45_concept())
```

<a id="sym-1728161"></a>

## boost::polygon::polygon_45_set_data::get_polygons_with_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 249 · function

```
void boost::polygon::polygon_45_set_data::get_polygons_with_holes(cT & container) const
```

AST · строки 249–251

```
250 Вызывает get_dispatch(container, polygon_45_with_holes_concept())
```

<a id="sym-1728162"></a>

## boost::polygon::polygon_45_set_data::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 256 · function

```
void boost::polygon::polygon_45_set_data::get_trapezoids(cT & container) const
```

AST · строки 256–262

```
257 Вызывает clean()
258 Объявляет — typename polygon_45_formation<Unit>::Polygon45Tiling pf;
260 Вызывает pf.scan(container, data_.begin(), data_.end())
```

<a id="sym-1728163"></a>

## boost::polygon::polygon_45_set_data::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 266 · function

```
void boost::polygon::polygon_45_set_data::get_trapezoids(cT & container,orientation_2d slicing_orientation) const
```

AST · строки 266–279

```
267 Если (slicing_orientation == VERTICAL)
268   Вызывает get_trapezoids(container)
269 Иначе
270   Объявляет — polygon_45_set_data<Unit> ps(*this);
271   Вызывает ps.transform(axis_transformation(axis_transformation::SWAP_XY))
272   Объявляет — cT result;
273   Вызывает ps.get_trapezoids(result)
274   Цикл — for(typename cT::iterator itr = result.begin(); itr != result.end(); ++itr)
275     Вызывает ::boost::polygon::transform(*itr, axis_transformation(axis_transformation::SWAP_XY))
277   Вызывает container.insert(container.end(), result.begin(), result.end())
```

<a id="sym-1728164"></a>

## boost::polygon::polygon_45_set_data::insert_vertex_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 283 · prototype

```
void boost::polygon::polygon_45_set_data::insert_vertex_sequence(iT begin_vertex,iT end_vertex,direction_1d winding,bool is_hole=false)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728208)

Комментарий исходника

```
insert vertex sequence
```

<a id="sym-1728165"></a>

## boost::polygon::polygon_45_set_data::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 288 · prototype

```
bool boost::polygon::polygon_45_set_data::extents(rectangle_type & rect) const
```

[Разбор связанной реализации](symbols-1729.md#sym-1728213)

Комментарий исходника

```
get the external boundary rectangle
```

<a id="sym-1728166"></a>

## boost::polygon::polygon_45_set_data::snap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 291 · prototype

```
void boost::polygon::polygon_45_set_data::snap() const
```

[Разбор связанной реализации](symbols-1729.md#sym-1728215)

Комментарий исходника

```
snap verticies of set to even,even or odd,odd coordinates
```

<a id="sym-1728167"></a>

## boost::polygon::polygon_45_set_data::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 294 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator |=(const polygon_45_set_data & b)
```

Комментарий исходника

```
|= &= += *= -= ^= binary operators
```

<a id="sym-1728168"></a>

## boost::polygon::polygon_45_set_data::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 295 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator &=(const polygon_45_set_data & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728169"></a>

## boost::polygon::polygon_45_set_data::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 296 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator +=(const polygon_45_set_data & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728170"></a>

## boost::polygon::polygon_45_set_data::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 297 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator *=(const polygon_45_set_data & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728171"></a>

## boost::polygon::polygon_45_set_data::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 298 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator -=(const polygon_45_set_data & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728172"></a>

## boost::polygon::polygon_45_set_data::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 299 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator ^=(const polygon_45_set_data & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728173"></a>

## boost::polygon::polygon_45_set_data::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 302 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator +=(Unit delta)
```

Комментарий исходника

```
resizing operations
```

<a id="sym-1728174"></a>

## boost::polygon::polygon_45_set_data::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 303 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::operator -=(Unit delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728175"></a>

## boost::polygon::polygon_45_set_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 306 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::resize(coordinate_type resizing,RoundingOption rounding=CLOSEST,CornerOption corner=INTERSECTION)
```

Комментарий исходника

```
shrink the Polygon45Set by shrinking
```

<a id="sym-1728176"></a>

## boost::polygon::polygon_45_set_data::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 311 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::transform(const transformation_type & tr)
```

Комментарий исходника

```
transform set
```

<a id="sym-1728177"></a>

## boost::polygon::polygon_45_set_data::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 314 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::scale_up(typename coordinate_traits<Unit>::unsigned_area_type factor)
```

Комментарий исходника

```
scale set
```

<a id="sym-1728178"></a>

## boost::polygon::polygon_45_set_data::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 315 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::scale_down(typename coordinate_traits<Unit>::unsigned_area_type factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728179"></a>

## boost::polygon::polygon_45_set_data::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 316 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::scale(double scaling)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728180"></a>

## boost::polygon::polygon_45_set_data::self_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 319 · function

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::self_intersect()
```

Границы Ctags · строки 319–324

```
320 Вызывает sort()
321 Вызывает applyAdaptiveUnary_<1>()
322 Записывает в dirty_ значение false
323 Возвращает *this
```

<a id="sym-1728181"></a>

## boost::polygon::polygon_45_set_data::self_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 327 · function

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::self_xor()
```

Границы Ctags · строки 327–332

```
328 Вызывает sort()
329 Вызывает applyAdaptiveUnary_<3>()
330 Записывает в dirty_ значение false
331 Возвращает *this
```

<a id="sym-1728182"></a>

## boost::polygon::polygon_45_set_data::insert_with_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 336 · function

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::insert_with_resize(const geometry_type & poly,coordinate_type resizing,RoundingOption rounding=CLOSEST,CornerOption corner=INTERSECTION,bool hole=false)
```

Границы Ctags с фрагментами · строки 336–341

```
340 Возвращает insert_with_resize_dispatch(poly, resizing, rounding, corner, hole, typename geometry_concept<geometry_type>::type())
```

<a id="sym-1728183"></a>

## boost::polygon::polygon_45_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 353 · function

```
void boost::polygon::polygon_45_set_data::get_dispatch(output_container & output,polygon_45_concept tag) const
```

Передаёт управление get_fracture с аргументами output, true, tag. Сам вызов записан как отдельная инструкция.

AST · строки 353–355

```
354 Вызывает get_fracture(output, true, tag)
```

<a id="sym-1728184"></a>

## boost::polygon::polygon_45_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 357 · function

```
void boost::polygon::polygon_45_set_data::get_dispatch(output_container & output,polygon_45_with_holes_concept tag) const
```

Передаёт управление get_fracture с аргументами output, false, tag. Сам вызов записан как отдельная инструкция.

AST · строки 357–359

```
358 Вызывает get_fracture(output, false, tag)
```

<a id="sym-1728185"></a>

## boost::polygon::polygon_45_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 361 · function

```
void boost::polygon::polygon_45_set_data::get_dispatch(output_container & output,polygon_concept tag) const
```

Передаёт управление get_fracture с аргументами output, true, tag. Сам вызов записан как отдельная инструкция.

AST · строки 361–363

```
362 Вызывает get_fracture(output, true, tag)
```

<a id="sym-1728186"></a>

## boost::polygon::polygon_45_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 365 · function

```
void boost::polygon::polygon_45_set_data::get_dispatch(output_container & output,polygon_with_holes_concept tag) const
```

Передаёт управление get_fracture с аргументами output, false, tag. Сам вызов записан как отдельная инструкция.

AST · строки 365–367

```
366 Вызывает get_fracture(output, false, tag)
```

<a id="sym-1728187"></a>

## boost::polygon::polygon_45_set_data::get_fracture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 369 · function

```
void boost::polygon::polygon_45_set_data::get_fracture(output_container & container,bool fracture_holes,concept_type) const
```

AST · строки 369–374

```
370 Вызывает clean()
371 Объявляет — typename polygon_45_formation<Unit>::Polygon45Formation pf(fracture_holes);
373 Вызывает pf.scan(container, data_.begin(), data_.end())
```

<a id="sym-1728188"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 377 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,undefined_concept)
```

AST · строки 377–379

```
378 Вызывает insert(geometry_object.begin(), geometry_object.end(), is_hole)
```

<a id="sym-1728189"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 381 · prototype

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,rectangle_concept tag)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728212)

<a id="sym-1728190"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 383 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,polygon_90_concept)
```

AST · строки 383–385

```
384 Вызывает insert_vertex_sequence(begin_points(geometry_object), end_points(geometry_object), winding(geometry_object), is_hole)
```

<a id="sym-1728191"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 387 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,polygon_90_with_holes_concept)
```

AST · строки 387–394

```
388 Вызывает insert_vertex_sequence(begin_points(geometry_object), end_points(geometry_object), winding(geometry_object), is_hole)
389 Цикл — for(typename polygon_with_holes_traits<geometry_type>::iterator_holes_type itr = begin_holes(geometry_object); itr != end_holes(geometry_object); ++itr)
392   Вызывает insert_vertex_sequence(begin_points(*itr), end_points(*itr), winding(*itr), !is_hole)
```

<a id="sym-1728192"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 396 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,polygon_45_concept)
```

AST · строки 396–398

```
397 Вызывает insert_vertex_sequence(begin_points(geometry_object), end_points(geometry_object), winding(geometry_object), is_hole)
```

<a id="sym-1728193"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 400 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,polygon_45_with_holes_concept)
```

AST · строки 400–407

```
401 Вызывает insert_vertex_sequence(begin_points(geometry_object), end_points(geometry_object), winding(geometry_object), is_hole)
402 Цикл — for(typename polygon_with_holes_traits<geometry_type>::iterator_holes_type itr = begin_holes(geometry_object); itr != end_holes(geometry_object); ++itr)
405   Вызывает insert_vertex_sequence(begin_points(*itr), end_points(*itr), winding(*itr), !is_hole)
```

<a id="sym-1728194"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 409 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,polygon_45_set_concept)
```

AST · строки 409–413

```
410 Объявляет — polygon_45_set_data ps;
411 Вызывает assign(ps, geometry_object)
412 Вызывает insert(ps, is_hole)
```

<a id="sym-1728195"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 415 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,polygon_90_set_concept)
```

AST · строки 415–419

```
416 Объявляет — std::list<polygon_90_data<coordinate_type> > pl;
417 Вызывает assign(pl, geometry_object)
418 Вызывает insert(pl.begin(), pl.end(), is_hole)
```

<a id="sym-1728196"></a>

## boost::polygon::polygon_45_set_data::insert_vertex_half_edge_45_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 421 · prototype

```
void boost::polygon::polygon_45_set_data::insert_vertex_half_edge_45_pair(const point_data<Unit> & pt1,point_data<Unit> & pt2,const point_data<Unit> & pt3,direction_1d wdir)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728207)

<a id="sym-1728197"></a>

## boost::polygon::polygon_45_set_data::insert_with_resize_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 425 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::insert_with_resize_dispatch(const geometry_type & poly,coordinate_type resizing,RoundingOption rounding,CornerOption corner,bool hole,polygon_45_concept tag)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 340](symbols-1729.md#sym-1728182)

<a id="sym-1728198"></a>

## boost::polygon::polygon_45_set_data::insert_with_resize_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 431 · prototype

```
polygon_45_set_data & boost::polygon::polygon_45_set_data::insert_with_resize_dispatch(const geometry_type & poly,coordinate_type resizing,RoundingOption rounding,CornerOption corner,bool hole,polygon_45_with_holes_concept tag)
```

Употребления имени в той же области · [строка 340](symbols-1729.md#sym-1728182)

Комментарий исходника

```
accumulate the bloated polygon with holes
```

<a id="sym-1728199"></a>

## boost::polygon::polygon_45_set_data::snap_vertex_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 435 · prototype

```
void boost::polygon::polygon_45_set_data::snap_vertex_45(Vertex45Compact & vertex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 687](symbols-1729.md#sym-1728215)

<a id="sym-1728200"></a>

## boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 439 · prototype

```
void boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_(const polygon_45_set_data & rvalue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1728201"></a>

## boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 441 · prototype

```
void boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_(polygon_45_set_data & result,const polygon_45_set_data & rvalue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1728202"></a>

## boost::polygon::polygon_45_set_data::applyAdaptiveUnary_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 443 · prototype

```
void boost::polygon::polygon_45_set_data::applyAdaptiveUnary_() const
```

[Разбор связанной реализации](symbols-1729.md#sym-1728248)

<a id="sym-1728203"></a>

## boost::polygon::scale_up_vertex_45_compact_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 452 · function

```
void boost::polygon::scale_up_vertex_45_compact_range(iT beginr,iT endr,T factor)
```

AST · строки 452–456

```
453 Цикл — for( ; beginr != endr; ++beginr)
454   Вызывает scale_up((*beginr).pt, factor)
```

<a id="sym-1728204"></a>

## boost::polygon::scale_down_vertex_45_compact_range_blindly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 458 · function

```
void boost::polygon::scale_down_vertex_45_compact_range_blindly(iT beginr,iT endr,T factor)
```

AST · строки 458–462

```
459 Цикл — for( ; beginr != endr; ++beginr)
460   Вызывает scale_down((*beginr).pt, factor)
```

<a id="sym-1728205"></a>

## boost::polygon::characterizeEdge45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 465 · function

```
std::pair<int,int> boost::polygon::characterizeEdge45(const point_data<Unit> & pt1,const point_data<Unit> & pt2)
```

AST · строки 465–490

```
466 Объявляет — std::pair<int, int> retval(0, 1);
467 Если (pt1.x() == pt2.x())
468   Записывает в retval.first значение 3
469   Записывает в retval.second значение -1
470   Возвращает retval
473 Записывает в retval.second значение 1
474 Если (pt1.y() == pt2.y())
475   Записывает в retval.first значение 1
476 Иначе
476   Если (pt1.x() < pt2.x())
477     Если (pt1.y() < pt2.y())
478       Записывает в retval.first значение 2
479     Иначе
480       Записывает в retval.first значение 0
482   Иначе
483     Если (pt1.y() < pt2.y())
484       Записывает в retval.first значение 0
485     Иначе
486       Записывает в retval.first значение 2
489 Возвращает retval
```

<a id="sym-1728206"></a>

## boost::polygon::insert_vertex_half_edge_45_pair_into_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 493 · function

```
bool boost::polygon::insert_vertex_half_edge_45_pair_into_vector(cT & output,const pT & pt1,pT & pt2,const pT & pt3,direction_1d wdir)
```

AST · строки 493–509

```
497 Объявляет — int multiplier = wdir == LOW ? -1 : 1;
498 Объявляет — typename cT::value_type vertex(pt2, 0, 0);
500 Объявляет — std::pair<int, int> check;
501 Записывает в check значение characterizeEdge45(pt1, pt2)
503 Обновляет vertex.count[check.first] операцией += с check.second * -multiplier
504 Записывает в check значение characterizeEdge45(pt2, pt3)
506 Обновляет vertex.count[check.first] операцией += с check.second * multiplier
507 Вызывает output.push_back(vertex)
508 Возвращает vertex.count.is_45()
```

<a id="sym-1728207"></a>

## boost::polygon::polygon_45_set_data::insert_vertex_half_edge_45_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 512 · function

```
void boost::polygon::polygon_45_set_data::insert_vertex_half_edge_45_pair(const point_data<Unit> & pt1,point_data<Unit> & pt2,const point_data<Unit> & pt3,direction_1d wdir)
```

AST · строки 512–516

```
515 Если (insert_vertex_half_edge_45_pair_into_vector(data_, pt1, pt2, pt3, wdir))
515   Записывает в is_manhattan_ значение false
```

<a id="sym-1728208"></a>

## boost::polygon::polygon_45_set_data::insert_vertex_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 520 · function

```
void boost::polygon::polygon_45_set_data::insert_vertex_sequence(iT begin_vertex,iT end_vertex,direction_1d winding,bool is_hole)
```

AST · строки 520–558

```
522 Если (begin_vertex == end_vertex)
522   Завершает вызов без значения
523 Если (is_hole)
523   Записывает в winding значение winding.backward()
524 Объявляет — iT itr = begin_vertex;
525 Если (itr == end_vertex)
525   Завершает вызов без значения
526 Объявляет — point_data<Unit> firstPt = *itr;
527 Операция — ++itr
528 Объявляет — point_data<Unit> secondPt(firstPt);
530 Тело цикла — do
531   Если (itr == end_vertex)
531     Завершает вызов без значения
532   Записывает в secondPt значение *itr
533   Операция — ++itr
530 Условие продолжения — (secondPt == firstPt)
535 Объявляет — point_data<Unit> prevPt = secondPt;
536 Объявляет — point_data<Unit> prevPrevPt = firstPt;
537 Цикл с условием — while(itr != end_vertex)
538   Объявляет — point_data<Unit> pt = *itr;
540   Если (pt == prevPt)
541     Операция — ++itr
542     Переходит к следующей итерации — continue;
545   Вызывает insert_vertex_half_edge_45_pair(prevPrevPt, prevPt, pt, winding)
546   Записывает в prevPrevPt значение prevPt
547   Записывает в prevPt значение pt
548   Операция — ++itr
550 Если (prevPt != firstPt)
551   Вызывает insert_vertex_half_edge_45_pair(prevPrevPt, prevPt, firstPt, winding)
552   Вызывает insert_vertex_half_edge_45_pair(prevPt, firstPt, secondPt, winding)
553 Иначе
554   Вызывает insert_vertex_half_edge_45_pair(prevPrevPt, firstPt, secondPt, winding)
556 Записывает в dirty_ значение true
557 Записывает в unsorted_ значение true
```

<a id="sym-1728209"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 562 · function

```
void boost::polygon::polygon_45_set_data::insert(const polygon_45_set_data<Unit> & polygon_set,bool is_hole)
```

AST · строки 562–576

```
563 Объявляет — std::size_t count = data_.size();
564 Вызывает data_.insert(data_.end(), polygon_set.data_.begin(), polygon_set.data_.end())
565 Вызывает error_data_.insert(error_data_.end(), polygon_set.error_data_.begin(), polygon_set.error_data_.end())
567 Если (is_hole)
568   Цикл — for(std::size_t i = count; i < data_.size(); ++i)
569     Записывает в data_[i].count значение data_[i].count.invert()
572 Записывает в dirty_ значение true
573 Записывает в unsorted_ значение true
574 Если (polygon_set.is_manhattan_ == false)
574   Записывает в is_manhattan_ значение false
575 Завершает вызов без значения
```

<a id="sym-1728210"></a>

## boost::polygon::polygon_45_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 580 · function

```
void boost::polygon::polygon_45_set_data::insert(const polygon_45_set_data<coord_type> & polygon_set,bool is_hole)
```

AST с фрагментами · строки 580–611

```
581 Объявляет — std::size_t count = data_.size();
582 Цикл — for(typename polygon_45_set_data<coord_type>::iterator_type itr = polygon_set.begin(); itr != polygon_set.end(); ++itr)
584   Объявляет — const typename polygon_45_set_data<coord_type>::Vertex45Compact& v = *itr;
585   Объявляет — typename polygon_45_set_data<Unit>::Vertex45Compact v2;
586   Вызывает v2.pt.x(static_cast<Unit>(v.pt.x()))
587   Вызывает v2.pt.y(static_cast<Unit>(v.pt.y()))
588   Обновляет v2.count операцией = typename с polygon_45_formation<Unit>::Vertex45Count(v.count[0], v.count[1], v.count[2], v.count[3])
589   Вызывает data_.push_back(v2)
591 Объявляет — polygon_45_set_data<coord_type> tmp;
592 Вызывает polygon_set.get_error_data(tmp)
593 Цикл — for(typename polygon_45_set_data<coord_type>::iterator_type itr = tmp.begin(); itr != tmp.end(); ++itr)
595   Объявляет — const typename polygon_45_set_data<coord_type>::Vertex45Compact& v = *itr;
596   Объявляет — typename polygon_45_set_data<Unit>::Vertex45Compact v2;
597   Вызывает v2.pt.x(static_cast<Unit>(v.pt.x()))
598   Вызывает v2.pt.y(static_cast<Unit>(v.pt.y()))
599   Обновляет v2.count операцией = typename с polygon_45_formation<Unit>::Vertex45Count(v.count[0], v.count[1], v.count[2], v.count[3])
600   Вызывает error_data_.push_back(v2)
602 Если (is_hole)
603   Цикл — for(std::size_t i = count; i < data_.size(); ++i)
604     Записывает в data_[i].count значение data_[i].count.invert()
607 Записывает в dirty_ значение true
608 Записывает в unsorted_ значение true
609 Если (polygon_set.is_manhattan() == false)
609   Записывает в is_manhattan_ значение false
610 Завершает вызов без значения
```

<a id="sym-1728211"></a>

## boost::polygon::insert_rectangle_into_vector_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 614 · function

```
void boost::polygon::insert_rectangle_into_vector_45(cT & output,const rT & rect,bool is_hole)
```

AST · строки 614–623

```
615 Объявляет — point_data<typename rectangle_traits<rT>::coordinate_type> llpt = ll(rect), lrpt = lr(rect), ulpt = ul(rect), urpt = ur(rect);
617 Объявляет — direction_1d dir = COUNTERCLOCKWISE;
618 Если (is_hole)
618   Записывает в dir значение CLOCKWISE
619 Вызывает insert_vertex_half_edge_45_pair_into_vector(output, llpt, lrpt, urpt, dir)
620 Вызывает insert_vertex_half_edge_45_pair_into_vector(output, lrpt, urpt, ulpt, dir)
621 Вызывает insert_vertex_half_edge_45_pair_into_vector(output, urpt, ulpt, llpt, dir)
622 Вызывает insert_vertex_half_edge_45_pair_into_vector(output, ulpt, llpt, lrpt, dir)
```

<a id="sym-1728212"></a>

## boost::polygon::polygon_45_set_data::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 627 · function

```
void boost::polygon::polygon_45_set_data::insert_dispatch(const geometry_type & geometry_object,bool is_hole,rectangle_concept)
```

AST · строки 627–632

```
629 Записывает в dirty_ значение true
630 Записывает в unsorted_ значение true
631 Вызывает insert_rectangle_into_vector_45(data_, geometry_object, is_hole)
```

<a id="sym-1728213"></a>

## boost::polygon::polygon_45_set_data::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 637 · function

```
bool boost::polygon::polygon_45_set_data::extents(rectangle_type & rect) const
```

AST · строки 637–659

```
638 Вызывает clean()
639 Если (empty())
640   Возвращает false
642 Объявляет — Unit low = (std::numeric_limits<Unit>::max)();
643 Объявляет — Unit high = (std::numeric_limits<Unit>::min)();
644 Объявляет — interval_data<Unit> xivl(low, high);
645 Объявляет — interval_data<Unit> yivl(low, high);
646 Цикл — for(typename value_type::const_iterator itr = data_.begin(); itr != data_.end(); ++ itr)
648   Если ((*itr).pt.x() > xivl.get(HIGH))
649     Вызывает xivl.set(HIGH, (*itr).pt.x())
650   Если ((*itr).pt.x() < xivl.get(LOW))
651     Вызывает xivl.set(LOW, (*itr).pt.x())
652   Если ((*itr).pt.y() > yivl.get(HIGH))
653     Вызывает yivl.set(HIGH, (*itr).pt.y())
654   Если ((*itr).pt.y() < yivl.get(LOW))
655     Вызывает yivl.set(LOW, (*itr).pt.y())
657 Записывает в rect значение construct<rectangle_type>(xivl, yivl)
658 Возвращает true
```

<a id="sym-1728214"></a>

## boost::polygon::polygon_45_set_data::snap_vertex_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 665 · function

```
void boost::polygon::polygon_45_set_data::snap_vertex_45(typename polygon_45_set_data<Unit>::Vertex45Compact & vertex)
```

AST · строки 665–681

```
666 Объявляет — bool plus45 = vertex.count[2] != 0;
667 Объявляет — bool minus45 = vertex.count[0] != 0;
668 Если (plus45 || minus45)
669   Если (local_abs(vertex.pt.x()) % 2 != local_abs(vertex.pt.y()) % 2)
670     Если (vertex.count[1] != 0 || (plus45 && minus45))
673       Вызывает vertex.pt.x(vertex.pt.x() + 1)
674     Иначе
676       Объявляет — Unit modifier = plus45 ? -1 : 1;
677       Вызывает vertex.pt.y(vertex.pt.y() + modifier)
```

<a id="sym-1728215"></a>

## boost::polygon::polygon_45_set_data::snap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 684 · function

```
void boost::polygon::polygon_45_set_data::snap() const
```

AST · строки 684–689

```
685 Цикл — for(typename value_type::iterator itr = data_.begin(); itr != data_.end(); ++itr)
687   Вызывает snap_vertex_45(*itr)
```

<a id="sym-1728216"></a>

## boost::polygon::polygon_45_set_data::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 693 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator |=(const polygon_45_set_data<Unit> & b)
```

Границы Ctags · строки 693–696

```
694 Вызывает insert(b)
695 Возвращает *this
```

<a id="sym-1728217"></a>

## boost::polygon::polygon_45_set_data::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 698 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator &=(const polygon_45_set_data<Unit> & b)
```

Границы Ctags · строки 698–705

```
701 Вызывает applyAdaptiveBoolean_<1>(b)
702 Записывает в dirty_ значение false
703 Записывает в unsorted_ значение false
704 Возвращает *this
```

<a id="sym-1728218"></a>

## boost::polygon::polygon_45_set_data::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 707 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator +=(const polygon_45_set_data<Unit> & b)
```

Границы Ctags · строки 707–709

```
708 Возвращает (*this) |= b
```

<a id="sym-1728219"></a>

## boost::polygon::polygon_45_set_data::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 711 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator *=(const polygon_45_set_data<Unit> & b)
```

Границы Ctags · строки 711–713

```
712 Возвращает (*this) &= b
```

<a id="sym-1728220"></a>

## boost::polygon::polygon_45_set_data::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 715 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator -=(const polygon_45_set_data<Unit> & b)
```

Границы Ctags · строки 715–722

```
718 Вызывает applyAdaptiveBoolean_<2>(b)
719 Записывает в dirty_ значение false
720 Записывает в unsorted_ значение false
721 Возвращает *this
```

<a id="sym-1728221"></a>

## boost::polygon::polygon_45_set_data::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 724 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator ^=(const polygon_45_set_data<Unit> & b)
```

Границы Ctags · строки 724–731

```
727 Вызывает applyAdaptiveBoolean_<3>(b)
728 Записывает в dirty_ значение false
729 Записывает в unsorted_ значение false
730 Возвращает *this
```

<a id="sym-1728222"></a>

## boost::polygon::polygon_45_set_data::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 734 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator +=(Unit delta)
```

Возвращает результат resize с аргументами delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 734–736

```
735 Возвращает resize(delta)
```

<a id="sym-1728223"></a>

## boost::polygon::polygon_45_set_data::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 738 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::operator -=(Unit delta)
```

Границы Ctags · строки 738–740

```
739 Возвращает (*this) += -delta
```

<a id="sym-1728224"></a>

## boost::polygon::polygon_45_set_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 744 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::resize(Unit resizing,RoundingOption rounding,CornerOption corner)
```

AST · строки 744–756

```
745 Если (resizing == 0)
745   Возвращает *this
746 Объявляет — std::list<polygon_45_with_holes_data<Unit> > pl;
747 Вызывает get_polygons_with_holes(pl)
748 Вызывает clear()
749 Цикл — for(typename std::list<polygon_45_with_holes_data<Unit> >::iterator itr = pl.begin(); itr != pl.end(); ++itr)
750   Вызывает insert_with_resize(*itr, resizing, rounding, corner)
752 Вызывает clean()
755 Возвращает *this
```

<a id="sym-1728225"></a>

## boost::polygon::roundClosest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 759 · function

```
int boost::polygon::roundClosest(double distance)
```

AST · строки 759–763

```
760 Объявляет — int f = (int)distance;
761 Если (distance - (double)f < 0.5)
761   Возвращает f
762 Возвращает f+1
```

<a id="sym-1728226"></a>

## boost::polygon::roundWithOptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 767 · function

```
Unit boost::polygon::roundWithOptions(double distance,RoundingOption rounding)
```

AST · строки 767–775

```
768 Если (rounding == CLOSEST)
769   Возвращает roundClosest(distance)
770 Иначе
770   Если (rounding == OVERSIZE)
771     Возвращает (Unit)distance + 1
772   Иначе
773     Возвращает (Unit)distance
```

<a id="sym-1728227"></a>

## boost::polygon::bloatVertexInDirWithOptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 780 · function

```
point_data<Unit> boost::polygon::bloatVertexInDirWithOptions(const point_data<Unit> & point,unsigned int dir,Unit bloating,RoundingOption rounding)
```

AST · строки 780–808

```
782 Объявляет — const double sqrt2 = 1.4142135623730950488016887242097;
783 Если (dir & 1)
784   Объявляет — Unit unitDistance = (Unit)bloating;
785   Если (rounding != SQRT2)
787     Объявляет — double distance = (double)bloating;
788     Обновляет distance операцией /= с sqrt2
789     Записывает в unitDistance значение roundWithOptions<Unit>(distance, rounding)
791   Объявляет — int xMultiplier = 1;
792   Объявляет — int yMultiplier = 1;
793   Если (dir == 3 || dir == 5)
793     Записывает в xMultiplier значение -1
794   Если (dir == 5 || dir == 7)
794     Записывает в yMultiplier значение -1
795   Возвращает point_data<Unit>(point.x()+xMultiplier*unitDistance, point.y()+yMultiplier*unitDistance)
797 Иначе
798   Если (dir == 0)
799     Возвращает point_data<Unit>(point.x()+bloating, point.y())
800   Если (dir == 2)
801     Возвращает point_data<Unit>(point.x(), point.y()+bloating)
802   Если (dir == 4)
803     Возвращает point_data<Unit>(point.x()-bloating, point.y())
804   Если (dir == 6)
805     Возвращает point_data<Unit>(point.x(), point.y()-bloating)
806   Возвращает point_data<Unit>()
```

<a id="sym-1728228"></a>

## boost::polygon::getEdge45Direction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 811 · function

```
unsigned int boost::polygon::getEdge45Direction(const point_data<Unit> & pt1,const point_data<Unit> & pt2)
```

AST · строки 811–826

```
812 Если (pt1.x() == pt2.x())
813   Если (pt1.y() < pt2.y())
813     Возвращает 2
814   Возвращает 6
816 Если (pt1.y() == pt2.y())
817   Если (pt1.x() < pt2.x())
817     Возвращает 0
818   Возвращает 4
820 Если (pt2.y() > pt1.y())
821   Если (pt2.x() > pt1.x())
821     Возвращает 1
822   Возвращает 3
824 Если (pt2.x() > pt1.x())
824   Возвращает 7
825 Возвращает 5
```

<a id="sym-1728229"></a>

## boost::polygon::getEdge45NormalDirection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 828 · function

```
unsigned int boost::polygon::getEdge45NormalDirection(unsigned int dir,int multiplier)
```

AST · строки 828–832

```
829 Если (multiplier < 0)
830   Возвращает (dir + 2) % 8
831 Возвращает (dir + 4 + 2) % 8
```

<a id="sym-1728230"></a>

## boost::polygon::getIntersectionPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 835 · function

```
point_data<Unit> boost::polygon::getIntersectionPoint(const point_data<Unit> & pt1,unsigned int slope1,const point_data<Unit> & pt2,unsigned int slope2)
```

AST · строки 835–882

```
841 Операция — typedef typename coordinate_traits<Unit>::area_type LongUnit;
842 Объявляет — const Unit rises[8] = {0, 1, 1, 1, 0, -1, -1, -1};
843 Объявляет — const Unit runs[8] = {1, 1, 0, -1, -1, -1, 0, 1};
844 Объявляет — LongUnit rise1 = rises[slope1];
845 Объявляет — LongUnit rise2 = rises[slope2];
846 Объявляет — LongUnit run1 = runs[slope1];
847 Объявляет — LongUnit run2 = runs[slope2];
848 Объявляет — LongUnit x1 = (LongUnit)pt1.x();
849 Объявляет — LongUnit x2 = (LongUnit)pt2.x();
850 Объявляет — LongUnit y1 = (LongUnit)pt1.y();
851 Объявляет — LongUnit y2 = (LongUnit)pt2.y();
852 Объявляет — Unit x = 0;
853 Объявляет — Unit y = 0;
854 Если (run1 == 0)
855   Записывает в x значение pt1.x()
856   Записывает в y значение (Unit)(((x1 - x2) * rise2) / run2) + pt2.y()
857 Иначе
857   Если (run2 == 0)
858     Записывает в x значение pt2.x()
859     Записывает в y значение (Unit)(((x2 - x1) * rise1) / run1) + pt1.y()
860   Иначе
867     Записывает в x значение (Unit)((y2 - y1 + ((rise1 * x1) / run1) - ((rise2 * x2) / run2)) * (run1 * run2) / (rise1 * run2 - rise2 * run1))
869     Если (rise1 == 0)
870       Записывает в y значение pt1.y()
871     Иначе
871       Если (rise2 == 0)
872         Записывает в y значение pt2.y()
873       Иначе
877         Записывает в y значение (Unit)((x2 - x1 + ((run1 * y1) / rise1) - ((run2 * y2) / rise2)) * (rise1 * rise2) / (run1 * rise2 - run2 * rise1))
881 Возвращает point_data<Unit>(x, y)
```

<a id="sym-1728231"></a>

## boost::polygon::handleResizingEdge45_SQRT1OVER2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 886 · function

```
void boost::polygon::handleResizingEdge45_SQRT1OVER2(polygon_45_set_data<Unit> & sizingSet,point_data<Unit> first,point_data<Unit> second,Unit resizing,CornerOption corner)
```

AST · строки 886–931

```
888 Если (first.x() == second.x())
889   Вызывает sizingSet.insert(rectangle_data<Unit>(first.x() - resizing, first.y(), first.x() + resizing, second.y()))
890   Завершает вызов без значения
892 Если (first.y() == second.y())
893   Вызывает sizingSet.insert(rectangle_data<Unit>(first.x(), first.y() - resizing, second.x(), first.y() + resizing))
894   Завершает вызов без значения
896 Объявляет — std::vector<point_data<Unit> > pts;
897 Объявляет — Unit bloating = resizing < 0 ? -resizing : resizing;
898 Если (corner == UNFILLED)
900   Записывает в bloating значение bloating / 2 + bloating % 2
901   Если (second.x() < first.x())
901     Вызывает std::swap(first, second)
902   Если (first.y() < second.y())
903     Вызывает pts.push_back(point_data<Unit>(first.x() + bloating, first.y() - bloating))
904     Вызывает pts.push_back(point_data<Unit>(first.x() - bloating, first.y() + bloating))
905     Вызывает pts.push_back(point_data<Unit>(second.x() - bloating, second.y() + bloating))
906     Вызывает pts.push_back(point_data<Unit>(second.x() + bloating, second.y() - bloating))
907     Вызывает sizingSet.insert_vertex_sequence(pts.begin(), pts.end(), CLOCKWISE, false)
908   Иначе
909     Вызывает pts.push_back(point_data<Unit>(first.x() + bloating, first.y() + bloating))
910     Вызывает pts.push_back(point_data<Unit>(first.x() - bloating, first.y() - bloating))
911     Вызывает pts.push_back(point_data<Unit>(second.x() - bloating, second.y() - bloating))
912     Вызывает pts.push_back(point_data<Unit>(second.x() + bloating, second.y() + bloating))
913     Вызывает sizingSet.insert_vertex_sequence(pts.begin(), pts.end(), COUNTERCLOCKWISE, false)
915   Завершает вызов без значения
917 Если (second.x() < first.x())
917   Вызывает std::swap(first, second)
918 Если (first.y() < second.y())
919   Вызывает pts.push_back(point_data<Unit>(first.x(), first.y() - bloating))
920   Вызывает pts.push_back(point_data<Unit>(first.x() - bloating, first.y()))
921   Вызывает pts.push_back(point_data<Unit>(second.x(), second.y() + bloating))
922   Вызывает pts.push_back(point_data<Unit>(second.x() + bloating, second.y()))
923   Вызывает sizingSet.insert_vertex_sequence(pts.begin(), pts.end(), CLOCKWISE, false)
924 Иначе
925   Вызывает pts.push_back(point_data<Unit>(first.x() - bloating, first.y()))
926   Вызывает pts.push_back(point_data<Unit>(first.x(), first.y() + bloating))
927   Вызывает pts.push_back(point_data<Unit>(second.x() + bloating, second.y()))
928   Вызывает pts.push_back(point_data<Unit>(second.x(), second.y() - bloating))
929   Вызывает sizingSet.insert_vertex_sequence(pts.begin(), pts.end(), CLOCKWISE, false)
```

<a id="sym-1728232"></a>

## boost::polygon::handleResizingEdge45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 936 · function

```
void boost::polygon::handleResizingEdge45(polygon_45_set_data<Unit> & sizingSet,point_data<Unit> first,point_data<Unit> second,Unit resizing,RoundingOption rounding)
```

AST · строки 936–963

```
938 Если (first.x() == second.x())
939   Вызывает sizingSet.insert(rectangle_data<int>(first.x() - resizing, first.y(), first.x() + resizing, second.y()))
940   Завершает вызов без значения
942 Если (first.y() == second.y())
943   Вызывает sizingSet.insert(rectangle_data<int>(first.x(), first.y() - resizing, second.x(), first.y() + resizing))
944   Завершает вызов без значения
947 Объявляет — std::vector<point_data<Unit> > pts;
948 Объявляет — Unit bloating = resizing < 0 ? -resizing : resizing;
949 Если (second.x() < first.x())
949   Вызывает std::swap(first, second)
950 Если (first.y() < second.y())
951   Вызывает pts.push_back(bloatVertexInDirWithOptions(first, 3, bloating, rounding))
952   Вызывает pts.push_back(bloatVertexInDirWithOptions(first, 7, bloating, rounding))
953   Вызывает pts.push_back(bloatVertexInDirWithOptions(second, 7, bloating, rounding))
954   Вызывает pts.push_back(bloatVertexInDirWithOptions(second, 3, bloating, rounding))
955   Вызывает sizingSet.insert_vertex_sequence(pts.begin(), pts.end(), HIGH, false)
956 Иначе
957   Вызывает pts.push_back(bloatVertexInDirWithOptions(first, 1, bloating, rounding))
958   Вызывает pts.push_back(bloatVertexInDirWithOptions(first, 5, bloating, rounding))
959   Вызывает pts.push_back(bloatVertexInDirWithOptions(second, 5, bloating, rounding))
960   Вызывает pts.push_back(bloatVertexInDirWithOptions(second, 1, bloating, rounding))
961   Вызывает sizingSet.insert_vertex_sequence(pts.begin(), pts.end(), HIGH, false)
```

<a id="sym-1728233"></a>

## boost::polygon::bloatVertexInDirWithSQRT1OVER2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 966 · function

```
point_data<Unit> boost::polygon::bloatVertexInDirWithSQRT1OVER2(int edge1,int normal1,const point_data<Unit> & second,Unit bloating,bool first)
```

AST · строки 966–998

```
968 Объявляет — orientation_2d orient = first ? HORIZONTAL : VERTICAL;
969 Объявляет — orientation_2d orientp = orient.get_perpendicular();
970 Объявляет — int multiplier = first ? 1 : -1;
971 Объявляет — point_data<Unit> pt1(second);
972 Если (edge1 == 1)
973   Если (normal1 == 3)
974     Вызывает move(pt1, orient, -multiplier * bloating)
975   Иначе
976     Вызывает move(pt1, orientp, -multiplier * bloating)
978 Иначе
978   Если (edge1 == 3)
979     Если (normal1 == 1)
980       Вызывает move(pt1, orient, multiplier * bloating)
981     Иначе
982       Вызывает move(pt1, orientp, -multiplier * bloating)
984   Иначе
984     Если (edge1 == 5)
985       Если (normal1 == 3)
986         Вызывает move(pt1, orientp, multiplier * bloating)
987       Иначе
988         Вызывает move(pt1, orient, multiplier * bloating)
990     Иначе
991       Если (normal1 == 5)
992         Вызывает move(pt1, orient, -multiplier * bloating)
993       Иначе
994         Вызывает move(pt1, orientp, multiplier * bloating)
997 Возвращает pt1
```

<a id="sym-1728234"></a>

## boost::polygon::handleResizingVertex45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1002 · function

```
void boost::polygon::handleResizingVertex45(polygon_45_set_data<Unit> & sizingSet,const point_data<Unit> & first,const point_data<Unit> & second,const point_data<Unit> & third,Unit resizing,RoundingOption rounding,CornerOption corner,int multiplier)
```

AST · строки 1002–1086

```
1006 Объявляет — unsigned int edge1 = getEdge45Direction(first, second);
1007 Объявляет — unsigned int edge2 = getEdge45Direction(second, third);
1008 Объявляет — unsigned int diffAngle;
1009 Если (multiplier < 0)
1010   Записывает в diffAngle значение (edge2 + 8 - edge1) % 8
1011 Иначе
1012   Записывает в diffAngle значение (edge1 + 8 - edge2) % 8
1013 Если (diffAngle < 4)
1014   Если (resizing > 0)
1014     Завершает вызов без значения
1015   Иначе
1015     Обновляет multiplier операцией *= с -1
1017 Объявляет — Unit bloating = local_abs(resizing);
1018 Если (rounding == SQRT1OVER2)
1019   Если (edge1 % 2 && edge2 % 2)
1019     Завершает вызов без значения
1020   Если (corner == ORTHOGONAL && edge1 % 2 == 0 && edge2 % 2 == 0)
1021     Объявляет — rectangle_data<Unit> insertion_rect;
1022     Вызывает set_points(insertion_rect, second, second)
1023     Вызывает bloat(insertion_rect, bloating)
1024     Вызывает sizingSet.insert(insertion_rect)
1025   Иначе
1025     Если (corner != ORTHOGONAL)
1026       Объявляет — point_data<Unit> pt1(0, 0);
1027       Объявляет — point_data<Unit> pt2(0, 0);
1028       Объявляет — unsigned int normal1 = getEdge45NormalDirection(edge1, multiplier);
1029       Объявляет — unsigned int normal2 = getEdge45NormalDirection(edge2, multiplier);
1030       Если (edge1 % 2)
1031         Записывает в pt1 значение bloatVertexInDirWithSQRT1OVER2(edge1, normal1, second, bloating, true)
1032       Иначе
1033         Записывает в pt1 значение bloatVertexInDirWithOptions(second, normal1, bloating, UNDERSIZE)
1035       Если (edge2 % 2)
1036         Записывает в pt2 значение bloatVertexInDirWithSQRT1OVER2(edge2, normal2, second, bloating, false)
1037       Иначе
1038         Записывает в pt2 значение bloatVertexInDirWithOptions(second, normal2, bloating, UNDERSIZE)
1040       Объявляет — std::vector<point_data<Unit> > pts;
1041       Вызывает pts.push_back(pt1)
1042       Вызывает pts.push_back(second)
1043       Вызывает pts.push_back(pt2)
1044       Вызывает pts.push_back(getIntersectionPoint(pt1, edge1, pt2, edge2))
1045       Объявляет — polygon_45_data<Unit> poly(pts.begin(), pts.end());
1046       Вызывает sizingSet.insert(poly)
1047     Иначе
1049       Объявляет — int normal = 0;
1050       Если (edge1 % 2)
1051         Записывает в normal значение getEdge45NormalDirection(edge2, multiplier)
1052       Иначе
1053         Записывает в normal значение getEdge45NormalDirection(edge1, multiplier)
1055       Объявляет — rectangle_data<Unit> insertion_rect;
1056       Объявляет — point_data<Unit> edgePoint = bloatVertexInDirWithOptions(second, normal, bloating, UNDERSIZE);
1057       Вызывает set_points(insertion_rect, second, edgePoint)
1058       Если (normal == 0 || normal == 4)
1059         Вызывает bloat(insertion_rect, VERTICAL, bloating)
1060       Иначе
1061         Вызывает bloat(insertion_rect, HORIZONTAL, bloating)
1062       Вызывает sizingSet.insert(insertion_rect)
1064   Завершает вызов без значения
1066 Объявляет — unsigned int normal1 = getEdge45NormalDirection(edge1, multiplier);
1067 Объявляет — unsigned int normal2 = getEdge45NormalDirection(edge2, multiplier);
1068 Объявляет — point_data<Unit> edgePoint1 = bloatVertexInDirWithOptions(second, normal1, bloating, rounding);
1069 Объявляет — point_data<Unit> edgePoint2 = bloatVertexInDirWithOptions(second, normal2, bloating, rounding);
1071 Если ((edge1+ multiplier * 3) % 8 == edge2)
1072   Если (corner == ORTHOGONAL)
1073     Объявляет — rectangle_data<Unit> insertion_rect;
1074     Вызывает set_points(insertion_rect, edgePoint1, edgePoint2)
1075     Вызывает sizingSet.insert(insertion_rect)
1076     Завершает вызов без значения
1079 Объявляет — std::vector<point_data<Unit> > pts;
1080 Вызывает pts.push_back(edgePoint1)
1081 Вызывает pts.push_back(second)
1082 Вызывает pts.push_back(edgePoint2)
1083 Вызывает pts.push_back(getIntersectionPoint(edgePoint1, edge1, edgePoint2, edge2))
1084 Объявляет — polygon_45_data<Unit> poly(pts.begin(), pts.end());
1085 Вызывает sizingSet.insert(poly)
```

<a id="sym-1728235"></a>

## boost::polygon::polygon_45_set_data::insert_with_resize_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1091 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::insert_with_resize_dispatch(const geometry_type & poly,coordinate_type resizing,RoundingOption rounding,CornerOption corner,bool hole,polygon_45_concept)
```

AST · строки 1091–1141

```
1096 Объявляет — direction_1d wdir = winding(poly);
1097 Объявляет — int multiplier = wdir == LOW ? -1 : 1;
1098 Если (hole)
1098   Обновляет resizing операцией *= с -1
1099 Операция — typedef typename polygon_45_data<Unit>::iterator_type piterator;
1100 Объявляет — piterator first, second, third, end, real_end;
1101 Записывает в real_end значение end_points(poly)
1102 Записывает в third значение begin_points(poly)
1103 Записывает в first значение third
1104 Если (first == real_end)
1104   Возвращает *this
1105 Операция — ++third
1106 Если (third == real_end)
1106   Возвращает *this
1107 Записывает в second значение end = third
1108 Операция — ++third
1109 Если (third == real_end)
1109   Возвращает *this
1110 Объявляет — polygon_45_set_data<Unit> sizingSet;
1112 Тело цикла — do
1113   Если (rounding != SQRT1OVER2)
1114     Вызывает handleResizingEdge45(sizingSet, *first, *second, resizing, rounding)
1115   Иначе
1116     Вызывает handleResizingEdge45_SQRT1OVER2(sizingSet, *first, *second, resizing, corner)
1118   Если (corner != UNFILLED)
1119     Вызывает handleResizingVertex45(sizingSet, *first, *second, *third, resizing, rounding, corner, multiplier)
1120   Записывает в first значение second
1121   Записывает в second значение third
1122   Операция — ++third
1123   Если (third == real_end)
1124     Записывает в third значение begin_points(poly)
1125     Если (*second == *third)
1126       Операция — ++third
1112 Условие продолжения — (second != end)
1131 Объявляет — polygon_45_set_data<Unit> tmp;
1133 Вызывает tmp.insert_dispatch(poly, false, polygon_45_concept())
1134 Если (resizing < 0)
1134   Обновляет tmp операцией -= с sizingSet
1135 Иначе
1135   Обновляет tmp операцией += с sizingSet
1136 Вызывает tmp.clean()
1137 Вызывает insert(tmp, hole)
1138 Записывает в dirty_ значение true
1139 Записывает в unsorted_ значение true
1140 Возвращает (*this)
```

<a id="sym-1728236"></a>

## boost::polygon::polygon_45_set_data::insert_with_resize_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1147 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::insert_with_resize_dispatch(const geometry_type & poly,coordinate_type resizing,RoundingOption rounding,CornerOption corner,bool hole,polygon_45_with_holes_concept)
```

AST · строки 1147–1159

```
1152 Вызывает insert_with_resize_dispatch(poly, resizing, rounding, corner, hole, polygon_45_concept())
1153 Цикл — for(typename polygon_with_holes_traits<geometry_type>::iterator_holes_type itr = begin_holes(poly); itr != end_holes(poly); ++itr)
1156   Вызывает insert_with_resize_dispatch(*itr, resizing, rounding, corner, !hole, polygon_45_concept())
1158 Возвращает *this
```

<a id="sym-1728237"></a>

## boost::polygon::polygon_45_set_data::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1164 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::transform(const transformation_type & tr)
```

Границы Ctags · строки 1164–1177

```
1165 Вызывает clean()
1166 Объявляет — std::vector<polygon_45_with_holes_data<Unit> > polys;
1167 Вызывает get(polys)
1168 Цикл — for(typename std::vector<polygon_45_with_holes_data<Unit> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
1170   Вызывает ::boost::polygon::transform(*itr, tr)
1172 Вызывает clear()
1173 Вызывает insert(polys.begin(), polys.end())
1174 Записывает в dirty_ значение true
1175 Записывает в unsorted_ значение true
1176 Возвращает *this
```

<a id="sym-1728238"></a>

## boost::polygon::polygon_45_set_data::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1180 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::scale_up(typename coordinate_traits<Unit>::unsigned_area_type factor)
```

Границы Ctags · строки 1180–1183

```
1181 Вызывает scale_up_vertex_45_compact_range(data_.begin(), data_.end(), factor)
1182 Возвращает *this
```

<a id="sym-1728239"></a>

## boost::polygon::polygon_45_set_data::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1186 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::scale_down(typename coordinate_traits<Unit>::unsigned_area_type factor)
```

Границы Ctags · строки 1186–1199

```
1187 Вызывает clean()
1188 Объявляет — std::vector<polygon_45_with_holes_data<Unit> > polys;
1189 Вызывает get_polygons_with_holes(polys)
1190 Цикл — for(typename std::vector<polygon_45_with_holes_data<Unit> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
1192   Вызывает ::boost::polygon::scale_down(*itr, factor)
1194 Вызывает clear()
1195 Вызывает insert(polys.begin(), polys.end())
1196 Записывает в dirty_ значение true
1197 Записывает в unsorted_ значение true
1198 Возвращает *this
```

<a id="sym-1728240"></a>

## boost::polygon::polygon_45_set_data::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1202 · function

```
polygon_45_set_data<Unit> & boost::polygon::polygon_45_set_data::scale(double factor)
```

Границы Ctags · строки 1202–1215

```
1203 Вызывает clean()
1204 Объявляет — std::vector<polygon_45_with_holes_data<Unit> > polys;
1205 Вызывает get_polygons_with_holes(polys)
1206 Цикл — for(typename std::vector<polygon_45_with_holes_data<Unit> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
1208   Вызывает ::boost::polygon::scale(*itr, factor)
1210 Вызывает clear()
1211 Вызывает insert(polys.begin(), polys.end())
1212 Записывает в dirty_ значение true
1213 Записывает в unsorted_ значение true
1214 Возвращает *this
```

<a id="sym-1728241"></a>

## boost::polygon::polygon_45_set_data::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1218 · function

```
bool boost::polygon::polygon_45_set_data::clean() const
```

AST · строки 1218–1225

```
1219 Если (unsorted_)
1219   Вызывает sort()
1220 Если (dirty_)
1221   Вызывает applyAdaptiveUnary_<0>()
1222   Записывает в dirty_ значение false
1224 Возвращает true
```

<a id="sym-1728242"></a>

## boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1229 · function

```
void boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_(const polygon_45_set_data<Unit> & rvalue) const
```

AST · строки 1229–1237

```
1230 Объявляет — polygon_45_set_data<Unit> tmp;
1231 Вызывает applyAdaptiveBoolean_<op>(tmp, rvalue)
1232 Вызывает data_.swap(tmp.data_)
1233 Вызывает error_data_.swap(tmp.error_data_)
1234 Записывает в is_manhattan_ значение tmp.is_manhattan_
1235 Записывает в unsorted_ значение false
1236 Записывает в dirty_ значение false
```

<a id="sym-1728243"></a>

## boost::polygon::applyBoolean45OpOnVectors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1240 · function

```
bool boost::polygon::applyBoolean45OpOnVectors(std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> & result_data,std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> & lvalue_data,std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> & rvalue_data)
```

AST с фрагментами · строки 1240–1366

```
1244 Объявляет — bool result_is_manhattan_ = true;
1245 Объявляет — typename boolean_op_45<Unit2>::template Scan45<typename boolean_op_45<Unit2>::Count2, typename boolean_op_45<Unit2>::template boolean_op_45_output_functor<op> > scan45;
1247 Объявляет — std::vector<typename boolean_op_45<Unit2>::Vertex45> eventOut;
1248 Операция — typedef std::pair<typename boolean_op_45<Unit2>::Point, typename boolean_op_45<Unit2>::template Scan45CountT<typename boolean_op_45<Unit2>::Count2> > Scan45Vertex;
1250 Объявляет — std::vector<Scan45Vertex> eventIn;
1251 Операция — typedef std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> value_type;
1252 Объявляет — typename value_type::const_iterator iter1 = lvalue_data.begin();
1253 Объявляет — typename value_type::const_iterator iter2 = rvalue_data.begin();
1254 Объявляет — typename value_type::const_iterator end1 = lvalue_data.end();
1255 Объявляет — typename value_type::const_iterator end2 = rvalue_data.end();
1256 Объявляет — const Unit2 UnitMax = (std::numeric_limits<Unit2>::max)();
1257 Объявляет — Unit2 x = UnitMax;
1258 Цикл с условием — while(iter1 != end1 || iter2 != end2)
1259   Объявляет — Unit2 currentX = UnitMax;
1260   Если (iter1 != end1)
1260     Записывает в currentX значение iter1->pt.x()
1261   Если (iter2 != end2)
1261     Записывает в currentX значение (std::min)(currentX, iter2->pt.x())
1262   Если (currentX != x)
1265     Вызывает scan45.scan(eventOut, eventIn.begin(), eventIn.end())
1266     Вызывает polygon_sort(eventOut.begin(), eventOut.end())
1267     Объявляет — std::size_t ptCount = 0;
1268     Цикл — for(std::size_t i = 0; i < eventOut.size(); ++i)
1269       Если (!result_data.empty() && result_data.back().pt == eventOut[i].pt)
1271         Обновляет result_data.back().count операцией += с eventOut[i]
1272         Операция — ++ptCount
1273       Иначе
1274         Если (!result_data.empty())
1275           Если (result_data.back().count.is_45())
1276             Записывает в result_is_manhattan_ значение false
1278           Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1279             Вызывает result_data.pop_back()
1282         Вызывает result_data.push_back(eventOut[i])
1283         Записывает в ptCount значение 1
1286     Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1287       Вызывает result_data.pop_back()
1289     Вызывает eventOut.clear()
1290     Вызывает eventIn.clear()
1291     Записывает в x значение currentX
1294   Если (iter2 != end2 && (iter1 == end1 || iter2->pt.x() < iter1->pt.x() || (iter2->pt.x() == iter1->pt.x() && iter2->pt.y() < iter1->pt.y()) ))
1298     Вызывает eventIn.push_back(Scan45Vertex (iter2->pt, typename polygon_45_formation<Unit2>:: Scan45Count(typename polygon_45_formation<Unit2>::Count2(0, iter2->count[0]), typename polygon_45_formation<Unit2>::Count2(0, iter2->count[1]), typename polygon_45_formation<Unit2>::Count2(0, iter2->count[2]), typename polygon_45_formation<Unit2>::Count2(0, iter2->count[3]))))
1305     Операция — ++iter2
1306   Иначе
1306     Если (iter1 != end1 && (iter2 == end2 || iter1->pt.x() < iter2->pt.x() || (iter1->pt.x() == iter2->pt.x() && iter1->pt.y() < iter2->pt.y()) ))
1310       Вызывает eventIn.push_back(Scan45Vertex (iter1->pt, typename polygon_45_formation<Unit2>:: Scan45Count( typename polygon_45_formation<Unit2>::Count2(iter1->count[0], 0), typename polygon_45_formation<Unit2>::Count2(iter1->count[1], 0), typename polygon_45_formation<Unit2>::Count2(iter1->count[2], 0), typename polygon_45_formation<Unit2>::Count2(iter1->count[3], 0))))
1318       Операция — ++iter1
1319     Иначе
1321       Вызывает eventIn.push_back(Scan45Vertex (iter2->pt, typename polygon_45_formation<Unit2>:: Scan45Count(typename polygon_45_formation<Unit2>::Count2(iter1->count[0], iter2->count[0]), typename polygon_45_formation<Unit2>::Count2(iter1->count[1], iter2->count[1]), typename polygon_45_formation<Unit2>::Count2(iter1->count[2], iter2->count[2]), typename polygon_45_formation<Unit2>::Count2(iter1->count[3], iter2->count[3]))))
1332       Операция — ++iter1
1333       Операция — ++iter2
1336 Вызывает scan45.scan(eventOut, eventIn.begin(), eventIn.end())
1337 Вызывает polygon_sort(eventOut.begin(), eventOut.end())
1339 Объявляет — std::size_t ptCount = 0;
1340 Цикл — for(std::size_t i = 0; i < eventOut.size(); ++i)
1341   Если (!result_data.empty() && result_data.back().pt == eventOut[i].pt)
1343     Обновляет result_data.back().count операцией += с eventOut[i]
1344     Операция — ++ptCount
1345   Иначе
1346     Если (!result_data.empty())
1347       Если (result_data.back().count.is_45())
1348         Записывает в result_is_manhattan_ значение false
1350       Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1351         Вызывает result_data.pop_back()
1354     Вызывает result_data.push_back(eventOut[i])
1355     Записывает в ptCount значение 1
1358 Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1359   Вызывает result_data.pop_back()
1361 Если (!result_data.empty() && result_data.back().count.is_45())
1363   Записывает в result_is_manhattan_ значение false
1365 Возвращает result_is_manhattan_
```

<a id="sym-1728244"></a>

## boost::polygon::applyUnary45OpOnVectors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1369 · function

```
bool boost::polygon::applyUnary45OpOnVectors(std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> & result_data,std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> & lvalue_data)
```

AST с фрагментами · строки 1369–1455

```
1371 Объявляет — bool result_is_manhattan_ = true;
1372 Объявляет — typename boolean_op_45<Unit2>::template Scan45<typename boolean_op_45<Unit2>::Count1, typename boolean_op_45<Unit2>::template unary_op_45_output_functor<op> > scan45;
1374 Объявляет — std::vector<typename boolean_op_45<Unit2>::Vertex45> eventOut;
1375 Операция — typedef typename boolean_op_45<Unit2>::template Scan45CountT<typename boolean_op_45<Unit2>::Count1> Scan45Count;
1376 Операция — typedef std::pair<typename boolean_op_45<Unit2>::Point, Scan45Count> Scan45Vertex;
1377 Объявляет — std::vector<Scan45Vertex> eventIn;
1378 Операция — typedef std::vector<typename polygon_45_formation<Unit2>::Vertex45Compact> value_type;
1379 Объявляет — typename value_type::const_iterator iter1 = lvalue_data.begin();
1380 Объявляет — typename value_type::const_iterator end1 = lvalue_data.end();
1381 Объявляет — const Unit2 UnitMax = (std::numeric_limits<Unit2>::max)();
1382 Объявляет — Unit2 x = UnitMax;
1383 Цикл с условием — while(iter1 != end1)
1384   Объявляет — Unit2 currentX = iter1->pt.x();
1385   Если (currentX != x)
1388     Вызывает scan45.scan(eventOut, eventIn.begin(), eventIn.end())
1389     Вызывает polygon_sort(eventOut.begin(), eventOut.end())
1390     Объявляет — std::size_t ptCount = 0;
1391     Цикл — for(std::size_t i = 0; i < eventOut.size(); ++i)
1392       Если (!result_data.empty() && result_data.back().pt == eventOut[i].pt)
1394         Обновляет result_data.back().count операцией += с eventOut[i]
1395         Операция — ++ptCount
1396       Иначе
1397         Если (!result_data.empty())
1398           Если (result_data.back().count.is_45())
1399             Записывает в result_is_manhattan_ значение false
1401           Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1402             Вызывает result_data.pop_back()
1405         Вызывает result_data.push_back(eventOut[i])
1406         Записывает в ptCount значение 1
1409     Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1410       Вызывает result_data.pop_back()
1412     Вызывает eventOut.clear()
1413     Вызывает eventIn.clear()
1414     Записывает в x значение currentX
1417   Вызывает eventIn.push_back(Scan45Vertex (iter1->pt, Scan45Count( typename boolean_op_45<Unit2>::Count1(iter1->count[0]), typename boolean_op_45<Unit2>::Count1(iter1->count[1]), typename boolean_op_45<Unit2>::Count1(iter1->count[2]), typename boolean_op_45<Unit2>::Count1(iter1->count[3]))))
1423   Операция — ++iter1
1425 Вызывает scan45.scan(eventOut, eventIn.begin(), eventIn.end())
1426 Вызывает polygon_sort(eventOut.begin(), eventOut.end())
1428 Объявляет — std::size_t ptCount = 0;
1429 Цикл — for(std::size_t i = 0; i < eventOut.size(); ++i)
1430   Если (!result_data.empty() && result_data.back().pt == eventOut[i].pt)
1432     Обновляет result_data.back().count операцией += с eventOut[i]
1433     Операция — ++ptCount
1434   Иначе
1435     Если (!result_data.empty())
1436       Если (result_data.back().count.is_45())
1437         Записывает в result_is_manhattan_ значение false
1439       Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1440         Вызывает result_data.pop_back()
1443     Вызывает result_data.push_back(eventOut[i])
1444     Записывает в ptCount значение 1
1447 Если (ptCount == 2 && result_data.back().count == (typename polygon_45_formation<Unit2>::Vertex45Count(0, 0, 0, 0))
1448   Вызывает result_data.pop_back()
1450 Если (!result_data.empty() && result_data.back().count.is_45())
1452   Записывает в result_is_manhattan_ значение false
1454 Возвращает result_is_manhattan_
```

<a id="sym-1728245"></a>

## boost::polygon::get_error_rects_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1458 · function

```
void boost::polygon::get_error_rects_shell(cT & posE,cT & negE,iT beginr,iT endr)
```

AST · строки 1458–1521

```
1459 Операция — typedef typename std::iterator_traits<iT>::value_type Point;
1460 Операция — typedef typename point_traits<Point>::coordinate_type Unit;
1461 Операция — typedef typename coordinate_traits<Unit>::area_type area_type;
1462 Объявляет — Point pt1, pt2, pt3;
1463 Объявляет — bool i1 = true;
1464 Объявляет — bool i2 = true;
1465 Объявляет — bool not_done = beginr != endr;
1466 Объявляет — bool next_to_last = false;
1467 Объявляет — bool last = false;
1468 Объявляет — Point first, second;
1469 Цикл с условием — while(not_done)
1470   Если (last)
1471     Записывает в last значение false
1472     Записывает в not_done значение false
1473     Записывает в pt3 значение second
1474   Иначе
1474     Если (next_to_last)
1475       Записывает в next_to_last значение false
1476       Записывает в last значение true
1477       Записывает в pt3 значение first
1478     Иначе
1478       Если (i1)
1479         Объявляет — const Point& pt = *beginr;
1480         Записывает в first значение pt1 = pt
1481         Записывает в i1 значение false
1482         Записывает в i2 значение true
1483         Операция — ++beginr
1484         Если (beginr == endr)
1484           Завершает вызов без значения
1485         Переходит к следующей итерации — continue;
1486       Иначе
1486         Если (i2)
1487           Объявляет — const Point& pt = *beginr;
1488           Записывает в second значение pt2 = pt
1489           Записывает в i2 значение false
1490           Операция — ++beginr
1491           Если (beginr == endr)
1491             Завершает вызов без значения
1492           Переходит к следующей итерации — continue;
1493         Иначе
1494           Объявляет — const Point& pt = *beginr;
1495           Записывает в pt3 значение pt
1496           Операция — ++beginr
1497           Если (beginr == endr)
1498             Записывает в next_to_last значение true
1500             Переходит к следующей итерации — continue;
1503   Если (local_abs(x(pt2)) % 2)
1505     Объявляет — Point pts[] = {pt1, pt2, pt3};
1506     Объявляет — area_type ar = point_sequence_area<Point*, area_type>(pts, pts+3);
1507     Объявляет — direction_1d dir = ar < 0 ? COUNTERCLOCKWISE : CLOCKWISE;
1509     Если (dir == CLOCKWISE)
1510       Вызывает posE.push_back(rectangle_data<typename Point::coordinate_type> (x(pt2) - 1, y(pt2) - 1, x(pt2) + 1, y(pt2) + 1))
1513     Иначе
1514       Вызывает negE.push_back(rectangle_data<typename Point::coordinate_type> (x(pt2) - 1, y(pt2) - 1, x(pt2) + 1, y(pt2) + 1))
1518   Записывает в pt1 значение pt2
1519   Записывает в pt2 значение pt3
```

<a id="sym-1728246"></a>

## boost::polygon::get_error_rects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1524 · function

```
void boost::polygon::get_error_rects(cT & posE,cT & negE,const pT & p)
```

AST · строки 1524–1530

```
1525 Вызывает get_error_rects_shell(posE, negE, p.begin(), p.end())
1526 Цикл — for(typename pT::iterator_holes_type iHb = p.begin_holes(); iHb != p.end_holes(); ++iHb)
1528   Вызывает get_error_rects_shell(posE, negE, iHb->begin(), iHb->end())
```

<a id="sym-1728247"></a>

## boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1534 · function

```
void boost::polygon::polygon_45_set_data::applyAdaptiveBoolean_(polygon_45_set_data<Unit> & result,const polygon_45_set_data<Unit> & rvalue) const
```

AST с фрагментами · строки 1534–1666

```
1536 Вызывает result.clear()
1537 Записывает в result.error_data_ значение error_data_
1538 Вызывает result.error_data_.insert(result.error_data_.end(), rvalue.error_data_.begin(), rvalue.error_data_.end())
1540 Если (is_manhattan() && rvalue.is_manhattan())
1542   Объявляет — polygon_90_set_data<Unit> l90sd(VERTICAL), r90sd(VERTICAL), output(VERTICAL);
1543   Цикл — for(typename value_type::const_iterator itr = data_.begin(); itr != data_.end(); ++itr)
1544     Если ((*itr).count[3] == 0)
1544       Переходит к следующей итерации — continue;
1545     Вызывает l90sd.insert(std::make_pair((*itr).pt.x(), std::make_pair<Unit, int>((*itr).pt.y(), (*itr).count[3])), false, VERTICAL)
1547   Цикл — for(typename value_type::const_iterator itr = rvalue.data_.begin(); itr != rvalue.data_.end(); ++itr)
1548     Если ((*itr).count[3] == 0)
1548       Переходит к следующей итерации — continue;
1549     Вызывает r90sd.insert(std::make_pair((*itr).pt.x(), std::make_pair<Unit, int>((*itr).pt.y(), (*itr).count[3])), false, VERTICAL)
1551   Вызывает l90sd.sort()
1552   Вызывает r90sd.sort()
1553   Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
1554     Операция — #pragma warning (push)
1555     Операция — #pragma warning (disable: 4127)
1557   Если (op == 0)
1558     Вызывает output.applyBooleanBinaryOp(l90sd.begin(), l90sd.end(), r90sd.begin(), r90sd.end(), boolean_op::BinaryCount<boolean_op::BinaryOr>())
1560   Иначе
1560     Если (op == 1)
1561       Вызывает output.applyBooleanBinaryOp(l90sd.begin(), l90sd.end(), r90sd.begin(), r90sd.end(), boolean_op::BinaryCount<boolean_op::BinaryAnd>())
1563     Иначе
1563       Если (op == 2)
1564         Вызывает output.applyBooleanBinaryOp(l90sd.begin(), l90sd.end(), r90sd.begin(), r90sd.end(), boolean_op::BinaryCount<boolean_op::BinaryNot>())
1566       Иначе
1566         Если (op == 3)
1567           Вызывает output.applyBooleanBinaryOp(l90sd.begin(), l90sd.end(), r90sd.begin(), r90sd.end(), boolean_op::BinaryCount<boolean_op::BinaryXor>())
1570   Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
1571     Операция — #pragma warning (pop)
1573   Вызывает result.data_.clear()
1574   Вызывает result.insert(output)
1575   Записывает в result.is_manhattan_ значение true
1576   Записывает в result.dirty_ значение false
1577   Записывает в result.unsorted_ значение false
1578 Иначе
1579   Вызывает sort()
1580   Вызывает rvalue.sort()
1581   Защищённый блок — try
1582     Записывает в result.is_manhattan_ значение applyBoolean45OpOnVectors<Unit, op>(result.data_, data_, rvalue.data_)
1583     Обработчик исключения — catch (std::string str)
1584       Объявляет — std::string msg = "GTL 45 Boolean error, precision insufficient to represent edge intersection coordinate value.";
1585       Если (str == msg)
1586         Вызывает result.clear()
1587         Операция — typedef typename coordinate_traits<Unit>::manhattan_area_type Unit2;
1588         Операция — typedef typename polygon_45_formation<Unit2>::Vertex45Compact Vertex45Compact2;
1589         Операция — typedef std::vector<Vertex45Compact2> Data2;
1590         Объявляет — Data2 rvalue_data, lvalue_data, result_data;
1591         Вызывает rvalue_data.reserve(rvalue.data_.size())
1592         Вызывает lvalue_data.reserve(data_.size())
1593         Цикл — for(std::size_t i = 0 ; i < data_.size(); ++i)
1594           Объявляет — const Vertex45Compact& vi = data_[i];
1595           Объявляет — Vertex45Compact2 ci;
1596           Записывает в ci.pt значение point_data<Unit2>(x(vi.pt), y(vi.pt))
1597           Обновляет ci.count операцией = typename с polygon_45_formation<Unit2>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1599           Вызывает lvalue_data.push_back(ci)
1601         Цикл — for(std::size_t i = 0 ; i < rvalue.data_.size(); ++i)
1602           Объявляет — const Vertex45Compact& vi = rvalue.data_[i];
1603           Объявляет — Vertex45Compact2 ci;
1604           Записывает в ci.pt значение (point_data<Unit2>(x(vi.pt), y(vi.pt)))
1605           Обновляет ci.count операцией = typename с polygon_45_formation<Unit2>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1607           Вызывает rvalue_data.push_back(ci)
1609         Вызывает scale_up_vertex_45_compact_range(lvalue_data.begin(), lvalue_data.end(), 2)
1610         Вызывает scale_up_vertex_45_compact_range(rvalue_data.begin(), rvalue_data.end(), 2)
1611         Объявляет — bool result_is_manhattan = applyBoolean45OpOnVectors<Unit2, op>(result_data, lvalue_data, rvalue_data );
1614         Если (!result_is_manhattan)
1615           Объявляет — typename polygon_45_formation<Unit2>::Polygon45Formation pf(false);
1617           Объявляет — std::vector<polygon_45_with_holes_data<Unit2> > container;
1618           Вызывает pf.scan(container, result_data.begin(), result_data.end())
1619           Объявляет — Data2 error_data_out;
1620           Объявляет — std::vector<rectangle_data<Unit2> > pos_error_rects;
1621           Объявляет — std::vector<rectangle_data<Unit2> > neg_error_rects;
1622           Цикл — for(std::size_t i = 0; i < container.size(); ++i)
1623             Вызывает get_error_rects(pos_error_rects, neg_error_rects, container[i])
1625           Цикл — for(std::size_t i = 0; i < pos_error_rects.size(); ++i)
1626             Вызывает insert_rectangle_into_vector_45(result_data, pos_error_rects[i], false)
1627             Вызывает insert_rectangle_into_vector_45(error_data_out, pos_error_rects[i], false)
1629           Цикл — for(std::size_t i = 0; i < neg_error_rects.size(); ++i)
1630             Вызывает insert_rectangle_into_vector_45(result_data, neg_error_rects[i], true)
1631             Вызывает insert_rectangle_into_vector_45(error_data_out, neg_error_rects[i], false)
1633           Вызывает scale_down_vertex_45_compact_range_blindly(error_data_out.begin(), error_data_out.end(), 2)
1634           Цикл — for(std::size_t i = 0 ; i < error_data_out.size(); ++i)
1635             Объявляет — const Vertex45Compact2& vi = error_data_out[i];
1636             Объявляет — Vertex45Compact ci;
1637             Вызывает ci.pt.x(static_cast<Unit>(x(vi.pt)))
1638             Вызывает ci.pt.y(static_cast<Unit>(y(vi.pt)))
1639             Обновляет ci.count операцией = typename с polygon_45_formation<Unit>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1641             Вызывает result.error_data_.push_back(ci)
1643           Объявляет — Data2 new_result_data;
1644           Вызывает polygon_sort(result_data.begin(), result_data.end())
1645           Вызывает applyUnary45OpOnVectors<Unit2, 0>(new_result_data, result_data)
1646           Вызывает result_data.swap(new_result_data)
1648         Вызывает scale_down_vertex_45_compact_range_blindly(result_data.begin(), result_data.end(), 2)
1650         Цикл — for(std::size_t i = 0 ; i < result_data.size(); ++i)
1651           Объявляет — const Vertex45Compact2& vi = result_data[i];
1652           Объявляет — Vertex45Compact ci;
1653           Вызывает ci.pt.x(static_cast<Unit>(x(vi.pt)))
1654           Вызывает ci.pt.y(static_cast<Unit>(y(vi.pt)))
1655           Обновляет ci.count операцией = typename с polygon_45_formation<Unit>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1657           Вызывает result.data_.push_back(ci)
1659         Записывает в result.is_manhattan_ значение result_is_manhattan
1660         Записывает в result.dirty_ значение false
1661         Записывает в result.unsorted_ значение false
1662       Иначе
1662         Выбрасывает исключение — throw str;
```

<a id="sym-1728248"></a>

## boost::polygon::polygon_45_set_data::applyAdaptiveUnary_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1670 · function

```
void boost::polygon::polygon_45_set_data::applyAdaptiveUnary_() const
```

AST с фрагментами · строки 1670–1782

```
1671 Объявляет — polygon_45_set_data<Unit> result;
1672 Записывает в result.error_data_ значение error_data_
1673 Если (is_manhattan())
1675   Объявляет — polygon_90_set_data<Unit> l90sd(VERTICAL);
1676   Цикл — for(typename value_type::const_iterator itr = data_.begin(); itr != data_.end(); ++itr)
1677     Если ((*itr).count[3] == 0)
1677       Переходит к следующей итерации — continue;
1678     Вызывает l90sd.insert(std::make_pair((*itr).pt.x(), std::make_pair<Unit, int>((*itr).pt.y(), (*itr).count[3])), false, VERTICAL)
1680   Вызывает l90sd.sort()
1681   Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
1682     Операция — #pragma warning (push)
1683     Операция — #pragma warning (disable: 4127)
1685   Если (op == 0)
1686     Вызывает l90sd.clean()
1687   Иначе
1687     Если (op == 1)
1688       Вызывает l90sd.self_intersect()
1689     Иначе
1689       Если (op == 3)
1690         Вызывает l90sd.self_xor()
1692   Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
1693     Операция — #pragma warning (pop)
1695   Вызывает result.data_.clear()
1696   Вызывает result.insert(l90sd)
1697   Записывает в result.is_manhattan_ значение true
1698   Записывает в result.dirty_ значение false
1699   Записывает в result.unsorted_ значение false
1700 Иначе
1701   Вызывает sort()
1702   Защищённый блок — try
1703     Записывает в result.is_manhattan_ значение applyUnary45OpOnVectors<Unit, op>(result.data_, data_)
1704     Обработчик исключения — catch (std::string str)
1705       Объявляет — std::string msg = "GTL 45 Boolean error, precision insufficient to represent edge intersection coordinate value.";
1706       Если (str == msg)
1707         Вызывает result.clear()
1708         Операция — typedef typename coordinate_traits<Unit>::manhattan_area_type Unit2;
1709         Операция — typedef typename polygon_45_formation<Unit2>::Vertex45Compact Vertex45Compact2;
1710         Операция — typedef std::vector<Vertex45Compact2> Data2;
1711         Объявляет — Data2 lvalue_data, result_data;
1712         Вызывает lvalue_data.reserve(data_.size())
1713         Цикл — for(std::size_t i = 0 ; i < data_.size(); ++i)
1714           Объявляет — const Vertex45Compact& vi = data_[i];
1715           Объявляет — Vertex45Compact2 ci;
1716           Вызывает ci.pt.x(static_cast<Unit>(x(vi.pt)))
1717           Вызывает ci.pt.y(static_cast<Unit>(y(vi.pt)))
1718           Обновляет ci.count операцией = typename с polygon_45_formation<Unit2>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1720           Вызывает lvalue_data.push_back(ci)
1722         Вызывает scale_up_vertex_45_compact_range(lvalue_data.begin(), lvalue_data.end(), 2)
1723         Объявляет — bool result_is_manhattan = applyUnary45OpOnVectors<Unit2, op>(result_data, lvalue_data );
1725         Если (!result_is_manhattan)
1726           Объявляет — typename polygon_45_formation<Unit2>::Polygon45Formation pf(false);
1728           Объявляет — std::vector<polygon_45_with_holes_data<Unit2> > container;
1729           Вызывает pf.scan(container, result_data.begin(), result_data.end())
1730           Объявляет — Data2 error_data_out;
1731           Объявляет — std::vector<rectangle_data<Unit2> > pos_error_rects;
1732           Объявляет — std::vector<rectangle_data<Unit2> > neg_error_rects;
1733           Цикл — for(std::size_t i = 0; i < container.size(); ++i)
1734             Вызывает get_error_rects(pos_error_rects, neg_error_rects, container[i])
1736           Цикл — for(std::size_t i = 0; i < pos_error_rects.size(); ++i)
1737             Вызывает insert_rectangle_into_vector_45(result_data, pos_error_rects[i], false)
1738             Вызывает insert_rectangle_into_vector_45(error_data_out, pos_error_rects[i], false)
1740           Цикл — for(std::size_t i = 0; i < neg_error_rects.size(); ++i)
1741             Вызывает insert_rectangle_into_vector_45(result_data, neg_error_rects[i], true)
1742             Вызывает insert_rectangle_into_vector_45(error_data_out, neg_error_rects[i], false)
1744           Вызывает scale_down_vertex_45_compact_range_blindly(error_data_out.begin(), error_data_out.end(), 2)
1745           Цикл — for(std::size_t i = 0 ; i < error_data_out.size(); ++i)
1746             Объявляет — const Vertex45Compact2& vi = error_data_out[i];
1747             Объявляет — Vertex45Compact ci;
1748             Вызывает ci.pt.x(static_cast<Unit>(x(vi.pt)))
1749             Вызывает ci.pt.y(static_cast<Unit>(y(vi.pt)))
1750             Обновляет ci.count операцией = typename с polygon_45_formation<Unit>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1752             Вызывает result.error_data_.push_back(ci)
1754           Объявляет — Data2 new_result_data;
1755           Вызывает polygon_sort(result_data.begin(), result_data.end())
1756           Вызывает applyUnary45OpOnVectors<Unit2, 0>(new_result_data, result_data)
1757           Вызывает result_data.swap(new_result_data)
1759         Вызывает scale_down_vertex_45_compact_range_blindly(result_data.begin(), result_data.end(), 2)
1761         Цикл — for(std::size_t i = 0 ; i < result_data.size(); ++i)
1762           Объявляет — const Vertex45Compact2& vi = result_data[i];
1763           Объявляет — Vertex45Compact ci;
1764           Вызывает ci.pt.x(static_cast<Unit>(x(vi.pt)))
1765           Вызывает ci.pt.y(static_cast<Unit>(y(vi.pt)))
1766           Обновляет ci.count операцией = typename с polygon_45_formation<Unit>::Vertex45Count ( vi.count[0], vi.count[1], vi.count[2], vi.count[3])
1768           Вызывает result.data_.push_back(ci)
1770         Записывает в result.is_manhattan_ значение result_is_manhattan
1771         Записывает в result.dirty_ значение false
1772         Записывает в result.unsorted_ значение false
1773       Иначе
1773         Выбрасывает исключение — throw str;
1777 Вызывает data_.swap(result.data_)
1778 Вызывает error_data_.swap(result.error_data_)
1779 Записывает в dirty_ значение result.dirty_
1780 Записывает в unsorted_ значение result.unsorted_
1781 Записывает в is_manhattan_ значение result.is_manhattan_
```

<a id="sym-1728249"></a>

## boost::polygon::property_merge_45::property_merge_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1791 · function

```
boost::polygon::property_merge_45::property_merge_45()
```

AST · строки 1791–1791

```
1791 Инициализирует — : tsd_()
1791 Пустое тело функции.
```

<a id="sym-1728250"></a>

## boost::polygon::property_merge_45::property_merge_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1792 · function

```
boost::polygon::property_merge_45::property_merge_45(const property_merge_45 & that)
```

AST · строки 1792–1792

```
1792 Инициализирует — : tsd_(that.tsd_)
1792 Пустое тело функции.
```

<a id="sym-1728251"></a>

## boost::polygon::property_merge_45::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1793 · function

```
property_merge_45 & boost::polygon::property_merge_45::operator =(const property_merge_45 & that)
```

Границы Ctags · строки 1793–1796

```
1794 Записывает в tsd_ значение that.tsd_
1795 Возвращает *this
```

<a id="sym-1728252"></a>

## boost::polygon::property_merge_45::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1798 · function

```
void boost::polygon::property_merge_45::insert(const polygon_45_set_data<coordinate_type> & ps,property_type property)
```

AST · строки 1798–1801

```
1799 Вызывает ps.clean()
1800 Вызывает polygon_45_property_merge<big_coord, property_type>::populateMergeSetData(tsd_, ps.begin(), ps.end(), property)
```

<a id="sym-1728253"></a>

## boost::polygon::property_merge_45::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1803 · function

```
void boost::polygon::property_merge_45::insert(const GeoObjT & geoObj,property_type property)
```

AST · строки 1803–1807

```
1804 Объявляет — polygon_45_set_data<coordinate_type> ps;
1805 Вызывает ps.insert(geoObj)
1806 Вызывает insert(ps, property)
```

<a id="sym-1728254"></a>

## boost::polygon::property_merge_45::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1814 · function

```
void boost::polygon::property_merge_45::merge(result_type & result)
```

AST · строки 1814–1834

```
1815 Операция — typedef typename result_type::key_type keytype;
1816 Операция — typedef std::map<keytype, polygon_45_set_data<big_coord> > bigtype;
1817 Объявляет — bigtype result_big;
1818 Вызывает polygon_45_property_merge<big_coord, property_type>::performMerge(result_big, tsd_)
1819 Объявляет — std::vector<polygon_45_with_holes_data<big_coord> > polys;
1820 Объявляет — std::vector<rectangle_data<big_coord> > pos_error_rects;
1821 Объявляет — std::vector<rectangle_data<big_coord> > neg_error_rects;
1822 Цикл — for(typename std::map<keytype, polygon_45_set_data<big_coord> >::iterator itr = result_big.begin(); itr != result_big.end(); ++itr)
1824   Вызывает polys.clear()
1825   Вызывает (*itr).second.get(polys)
1826   Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1827     Вызывает get_error_rects(pos_error_rects, neg_error_rects, polys[i])
1829   Обновляет (*itr).second операцией += с pos_error_rects
1830   Обновляет (*itr).second операцией -= с neg_error_rects
1831   Вызывает (*itr).second.scale_down(2)
1832   Вызывает result[(*itr).first].insert((*itr).second)
```

<a id="sym-1728255"></a>

## boost::polygon::connectivity_extraction_45::connectivity_extraction_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1847 · function

```
boost::polygon::connectivity_extraction_45::connectivity_extraction_45()
```

AST · строки 1847–1847

```
1847 Инициализирует — : tsd_(), nodeCount_(0)
1847 Пустое тело функции.
```

<a id="sym-1728256"></a>

## boost::polygon::connectivity_extraction_45::connectivity_extraction_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1848 · function

```
boost::polygon::connectivity_extraction_45::connectivity_extraction_45(const connectivity_extraction_45 & that)
```

AST · строки 1848–1849

```
1848 Инициализирует — : tsd_(that.tsd_), nodeCount_(that.nodeCount_)
1849 Пустое тело функции.
```

<a id="sym-1728257"></a>

## boost::polygon::connectivity_extraction_45::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1850 · function

```
connectivity_extraction_45 & boost::polygon::connectivity_extraction_45::operator =(const connectivity_extraction_45 & that)
```

Границы Ctags · строки 1850–1854

```
1851 Записывает в tsd_ значение that.tsd_
1852 Записывает в nodeCount_ значение that.nodeCount_
1853 Возвращает *this
```

<a id="sym-1728258"></a>

## boost::polygon::connectivity_extraction_45::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1857 · function

```
unsigned int boost::polygon::connectivity_extraction_45::insert(const polygon_45_set_data<coordinate_type> & ps)
```

AST · строки 1857–1861

```
1858 Вызывает ps.clean()
1859 Вызывает polygon_45_touch<big_coord>::populateTouchSetData(tsd_, ps.begin(), ps.end(), nodeCount_)
1860 Возвращает nodeCount_++
```

<a id="sym-1728259"></a>

## boost::polygon::connectivity_extraction_45::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1863 · function

```
unsigned int boost::polygon::connectivity_extraction_45::insert(const GeoObjT & geoObj)
```

AST · строки 1863–1867

```
1864 Объявляет — polygon_45_set_data<coordinate_type> ps;
1865 Вызывает ps.insert(geoObj)
1866 Возвращает insert(ps)
```

<a id="sym-1728260"></a>

## boost::polygon::connectivity_extraction_45::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_data.hpp, строка 1873 · function

```
void boost::polygon::connectivity_extraction_45::extract(GraphT & graph)
```

AST · строки 1873–1875

```
1874 Вызывает polygon_45_touch<big_coord>::performTouch(graph, tsd_)
```

<a id="sym-1728261"></a>

## boost::polygon::polygon_45_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 19 · function

```
iterator_type boost::polygon::polygon_45_set_traits::begin(const T & polygon_set)
```

AST · строки 19–21

```
20 Возвращает get_iterator_type<T>::begin(polygon_set)
```

<a id="sym-1728262"></a>

## boost::polygon::polygon_45_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 23 · function

```
iterator_type boost::polygon::polygon_45_set_traits::end(const T & polygon_set)
```

AST · строки 23–25

```
24 Возвращает get_iterator_type<T>::end(polygon_set)
```

<a id="sym-1728263"></a>

## boost::polygon::polygon_45_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 27 · function

```
bool boost::polygon::polygon_45_set_traits::clean(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1728264"></a>

## boost::polygon::polygon_45_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 29 · function

```
bool boost::polygon::polygon_45_set_traits::sorted(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1728265"></a>

## boost::polygon::fracture_holes_45_by_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 76 · function

```
bool boost::polygon::fracture_holes_45_by_concept()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1728266"></a>

## boost::polygon::fracture_holes_45_by_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 78 · function

```
bool boost::polygon::fracture_holes_45_by_concept()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1728267"></a>

## boost::polygon::get_45_polygons_T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 81 · function

```
void boost::polygon::get_45_polygons_T(T & t,iT begin,iT end)
```

AST · строки 81–87

```
82 Операция — typedef typename polygon_45_set_traits<T>::coordinate_type Unit;
83 Операция — typedef typename geometry_concept<typename T::value_type>::type CType;
84 Объявляет — typename polygon_45_formation<Unit>::Polygon45Formation pf(fracture_holes_45_by_concept<CType>());
86 Вызывает pf.scan(t, begin, end)
```

<a id="sym-1728268"></a>

## boost::polygon::polygon_45_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 94 · function

```
void boost::polygon::polygon_45_set_mutable_traits::set(std::list<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end)
```

AST · строки 94–102

```
95 Вызывает polygon_set.clear()
96 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<std::list<T> >::coordinate_type> ps;
97 Вызывает ps.reserve(std::distance(input_begin, input_end))
98 Вызывает ps.insert(input_begin, input_end)
99 Вызывает ps.sort()
100 Вызывает ps.clean()
101 Вызывает get_45_polygons_T(polygon_set, ps.begin(), ps.end())
```

<a id="sym-1728269"></a>

## boost::polygon::polygon_45_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 107 · function

```
void boost::polygon::polygon_45_set_mutable_traits::set(std::vector<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end)
```

AST · строки 107–117

```
108 Вызывает polygon_set.clear()
109 Объявляет — size_t num_ele = std::distance(input_begin, input_end);
110 Вызывает polygon_set.reserve(num_ele)
111 Объявляет — polygon_45_set_data<typename polygon_45_set_traits<std::list<T> >::coordinate_type> ps;
112 Вызывает ps.reserve(num_ele)
113 Вызывает ps.insert(input_begin, input_end)
114 Вызывает ps.sort()
115 Вызывает ps.clean()
116 Вызывает get_45_polygons_T(polygon_set, ps.begin(), ps.end())
```

<a id="sym-1728270"></a>

## boost::polygon::polygon_45_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 123 · function

```
void boost::polygon::polygon_45_set_mutable_traits::set(polygon_45_set_data<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end)
```

Передаёт управление polygon_set.set с аргументами input_begin, input_end. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает polygon_set.set(input_begin, input_end)
```

<a id="sym-1728271"></a>

## boost::polygon::polygon_45_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 134 · function

```
iterator_type boost::polygon::polygon_45_set_traits::begin(const polygon_45_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает polygon_set.begin()
```

<a id="sym-1728272"></a>

## boost::polygon::polygon_45_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 138 · function

```
iterator_type boost::polygon::polygon_45_set_traits::end(const polygon_45_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает polygon_set.end()
```

<a id="sym-1728273"></a>

## boost::polygon::polygon_45_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 142 · function

```
bool boost::polygon::polygon_45_set_traits::clean(const polygon_45_set_data<T> & polygon_set)
```

AST · строки 142–142

```
142 Вызывает polygon_set.clean()
142 Возвращает true
```

<a id="sym-1728274"></a>

## boost::polygon::polygon_45_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_set_traits.hpp, строка 144 · function

```
bool boost::polygon::polygon_45_set_traits::sorted(const polygon_45_set_data<T> & polygon_set)
```

AST · строки 144–144

```
144 Вызывает polygon_set.sort()
144 Возвращает true
```

<a id="sym-1728275"></a>

## boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 26 · function

```
boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data()
```

AST · строки 26–26

```
26 Инициализирует — : self_(), holes_()
26 Пустое тело функции.
```

<a id="sym-1728276"></a>

## boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 29 · function

```
boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data(iT input_begin,iT input_end)
```

AST · строки 29–31

```
29 Инициализирует — : self_(), holes_()
30 Вызывает set(input_begin, input_end)
```

<a id="sym-1728277"></a>

## boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 34 · function

```
boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data(iT input_begin,iT input_end,hiT holes_begin,hiT holes_end)
```

AST · строки 34–37

```
34 Инициализирует — : self_(), holes_()
35 Вызывает set(input_begin, input_end)
36 Вызывает set_holes(holes_begin, holes_end)
```

<a id="sym-1728278"></a>

## boost::polygon::polygon_45_with_holes_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 40 · function

```
polygon_45_with_holes_data & boost::polygon::polygon_45_with_holes_data::set(iT input_begin,iT input_end)
```

Границы Ctags · строки 40–43

```
41 Вызывает self_.set(input_begin, input_end)
42 Возвращает *this
```

<a id="sym-1728279"></a>

## boost::polygon::polygon_45_with_holes_data::set_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 48 · function

```
polygon_45_with_holes_data & boost::polygon::polygon_45_with_holes_data::set_holes(iT input_begin,iT input_end)
```

Границы Ctags · строки 48–55

```
49 Вызывает holes_.clear()
50 Цикл — for( ; input_begin != input_end; ++ input_begin)
51   Вызывает holes_.push_back(hole_type())
52   Вызывает holes_.back().set((*input_begin).begin(), (*input_begin).end())
54 Возвращает *this
```

<a id="sym-1728280"></a>

## boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 58 · function

```
boost::polygon::polygon_45_with_holes_data::polygon_45_with_holes_data(const polygon_45_with_holes_data & that)
```

AST · строки 58–59

```
58 Инициализирует — : self_(that.self_), holes_(that.holes_)
59 Пустое тело функции.
```

<a id="sym-1728281"></a>

## boost::polygon::polygon_45_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 62 · function

```
polygon_45_with_holes_data & boost::polygon::polygon_45_with_holes_data::operator =(const polygon_45_with_holes_data & that)
```

Границы Ctags · строки 62–66

```
63 Записывает в self_ значение that.self_
64 Записывает в holes_ значение that.holes_
65 Возвращает *this
```

<a id="sym-1728282"></a>

## boost::polygon::polygon_45_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 69 · prototype

```
polygon_45_with_holes_data & boost::polygon::polygon_45_with_holes_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728283"></a>

## boost::polygon::polygon_45_with_holes_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 72 · function

```
const iterator_type boost::polygon::polygon_45_with_holes_data::begin() const
```

Возвращает результат self_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает self_.begin()
```

<a id="sym-1728284"></a>

## boost::polygon::polygon_45_with_holes_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 77 · function

```
const iterator_type boost::polygon::polygon_45_with_holes_data::end() const
```

Возвращает результат self_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает self_.end()
```

<a id="sym-1728285"></a>

## boost::polygon::polygon_45_with_holes_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 81 · function

```
std::size_t boost::polygon::polygon_45_with_holes_data::size() const
```

Возвращает результат self_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает self_.size()
```

<a id="sym-1728286"></a>

## boost::polygon::polygon_45_with_holes_data::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 86 · function

```
const iterator_holes_type boost::polygon::polygon_45_with_holes_data::begin_holes() const
```

Возвращает результат holes_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает holes_.begin()
```

<a id="sym-1728287"></a>

## boost::polygon::polygon_45_with_holes_data::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 91 · function

```
const iterator_holes_type boost::polygon::polygon_45_with_holes_data::end_holes() const
```

Возвращает результат holes_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает holes_.end()
```

<a id="sym-1728288"></a>

## boost::polygon::polygon_45_with_holes_data::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_45_with_holes_data.hpp, строка 95 · function

```
std::size_t boost::polygon::polygon_45_with_holes_data::size_holes() const
```

Возвращает результат holes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает holes_.size()
```

<a id="sym-1728289"></a>

## boost::polygon::polygon_90_data::polygon_90_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 21 · function

```
boost::polygon::polygon_90_data::polygon_90_data()
```

AST · строки 21–21

```
21 Инициализирует — : coords_()
21 Пустое тело функции.
```

<a id="sym-1728290"></a>

## boost::polygon::polygon_90_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 26 · function

```
polygon_90_data & boost::polygon::polygon_90_data::set(iT begin_point,iT end_point)
```

Границы Ctags · строки 26–29

```
27 Возвращает set_compact(iterator_points_to_compact<iT, typename std::iterator_traits<iT>::value_type>(begin_point, end_point), iterator_points_to_compact<iT, typename std::iterator_traits<iT>::value_type>(end_point, end_point))
```

<a id="sym-1728291"></a>

## boost::polygon::polygon_90_data::set_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 32 · function

```
polygon_90_data & boost::polygon::polygon_90_data::set_compact(iT input_begin,iT input_end)
```

Границы Ctags · строки 32–39

```
33 Вызывает coords_.clear()
34 Цикл с условием — while(input_begin != input_end)
35   Вызывает coords_.insert(coords_.end(), *input_begin)
36   Операция — ++input_begin
38 Возвращает *this
```

<a id="sym-1728292"></a>

## boost::polygon::polygon_90_data::polygon_90_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 42 · function

```
boost::polygon::polygon_90_data::polygon_90_data(const polygon_90_data & that)
```

AST · строки 42–42

```
42 Инициализирует — : coords_(that.coords_)
42 Пустое тело функции.
```

<a id="sym-1728293"></a>

## boost::polygon::polygon_90_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 45 · function

```
polygon_90_data & boost::polygon::polygon_90_data::operator =(const polygon_90_data & that)
```

Границы Ctags · строки 45–48

```
46 Записывает в coords_ значение that.coords_
47 Возвращает *this
```

<a id="sym-1728294"></a>

## boost::polygon::polygon_90_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 51 · prototype

```
polygon_90_data & boost::polygon::polygon_90_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728295"></a>

## boost::polygon::polygon_90_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 54 · function

```
bool boost::polygon::polygon_90_data::operator ==(const polygon_90_data & that) const
```

Результат определяет оператор == для левого операнда coords_ и правого операнда that.coords_.

AST · строки 54–56

```
55 Возвращает coords_ == that.coords_
```

<a id="sym-1728296"></a>

## boost::polygon::polygon_90_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 59 · function

```
iterator_type boost::polygon::polygon_90_data::begin() const
```

AST · строки 59–59

```
59 Возвращает iterator_type(coords_.begin(), coords_.end())
```

<a id="sym-1728297"></a>

## boost::polygon::polygon_90_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 62 · function

```
iterator_type boost::polygon::polygon_90_data::end() const
```

AST · строки 62–62

```
62 Возвращает iterator_type(coords_.end(), coords_.end())
```

<a id="sym-1728298"></a>

## boost::polygon::polygon_90_data::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 65 · function

```
compact_iterator_type boost::polygon::polygon_90_data::begin_compact() const
```

Возвращает результат coords_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает coords_.begin()
```

<a id="sym-1728299"></a>

## boost::polygon::polygon_90_data::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 68 · function

```
compact_iterator_type boost::polygon::polygon_90_data::end_compact() const
```

Возвращает результат coords_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает coords_.end()
```

<a id="sym-1728300"></a>

## boost::polygon::polygon_90_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_data.hpp, строка 70 · function

```
std::size_t boost::polygon::polygon_90_data::size() const
```

Возвращает результат coords_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает coords_.size()
```

<a id="sym-1728301"></a>

## boost::polygon::begin_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 17 · function

```
enable_if<typename is_polygon_90_set_type<polygon_set_type>::type,typename polygon_90_set_traits<polygon_set_type>::iterator_type>::type boost::polygon::begin_90_set_data(const polygon_set_type & polygon_set)
```

AST · строки 17–19

```
18 Возвращает polygon_90_set_traits<polygon_set_type>::begin(polygon_set)
```

<a id="sym-1728302"></a>

## boost::polygon::end_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 24 · function

```
enable_if<typename is_polygon_90_set_type<polygon_set_type>::type,typename polygon_90_set_traits<polygon_set_type>::iterator_type>::type boost::polygon::end_90_set_data(const polygon_set_type & polygon_set)
```

AST · строки 24–26

```
25 Возвращает polygon_90_set_traits<polygon_set_type>::end(polygon_set)
```

<a id="sym-1728303"></a>

## boost::polygon::scanline_orientation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 31 · function

```
enable_if<typename is_polygon_90_set_type<polygon_set_type>::type,orientation_2d>::type boost::polygon::scanline_orientation(const polygon_set_type & polygon_set)
```

AST · строки 31–33

```
32 Возвращает polygon_90_set_traits<polygon_set_type>::orient(polygon_set)
```

<a id="sym-1728304"></a>

## boost::polygon::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 38 · function

```
enable_if<typename is_polygon_90_set_type<polygon_set_type>::type,bool>::type boost::polygon::clean(const polygon_set_type & polygon_set)
```

AST · строки 38–40

```
39 Возвращает polygon_90_set_traits<polygon_set_type>::clean(polygon_set)
```

<a id="sym-1728305"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 49 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_90_set_type<polygon_set_type_1>::type,typename is_polygon_90_set_type<polygon_set_type_2>::type>::type,polygon_set_type_1>::type & boost::polygon::assign(polygon_set_type_1 & lvalue,const polygon_set_type_2 & rvalue)
```

AST · строки 49–53

```
50 Вызывает polygon_90_set_mutable_traits<polygon_set_type_1>::set(lvalue, begin_90_set_data(rvalue), end_90_set_data(rvalue), scanline_orientation(rvalue))
52 Возвращает lvalue
```

<a id="sym-1728306"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 68 · function

```
boost::polygon::equivalence(const polygon_set_type_1 & lvalue,const polygon_set_type_2 & rvalue)
```

AST · строки 68–75

```
70 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<polygon_set_type_1>::coordinate_type> ps1;
71 Вызывает assign(ps1, lvalue)
72 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<polygon_set_type_2>::coordinate_type> ps2;
73 Вызывает assign(ps2, rvalue)
74 Возвращает ps1 == ps2
```

<a id="sym-1728307"></a>

## boost::polygon::get_rectangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 82 · function

```
enable_if<typename gtl_if<typename is_polygon_90_set_type<polygon_set_type>::type>::type,void>::type boost::polygon::get_rectangles(output_container_type & output,const polygon_set_type & polygon_set)
```

AST · строки 82–87

```
83 Вызывает clean(polygon_set)
84 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<polygon_set_type>::coordinate_type> ps(VERTICAL);
85 Вызывает assign(ps, polygon_set)
86 Вызывает ps.get_rectangles(output)
```

<a id="sym-1728308"></a>

## boost::polygon::get_rectangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 93 · function

```
enable_if<typename gtl_if<typename is_polygon_90_set_type<polygon_set_type>::type>::type,void>::type boost::polygon::get_rectangles(output_container_type & output,const polygon_set_type & polygon_set,orientation_2d slicing_orientation)
```

AST · строки 93–98

```
94 Вызывает clean(polygon_set)
95 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<polygon_set_type>::coordinate_type> ps;
96 Вызывает assign(ps, polygon_set)
97 Вызывает ps.get_rectangles(output, slicing_orientation)
```

<a id="sym-1728309"></a>

## boost::polygon::get_max_rectangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 109 · function

```
boost::polygon::get_max_rectangles(output_container_type & output,const polygon_set_type & polygon_set)
```

AST · строки 109–113

```
110 Объявляет — std::vector<rectangle_data<typename polygon_90_set_traits<polygon_set_type>::coordinate_type> > rects;
111 Вызывает assign(rects, polygon_set)
112 Вызывает MaxCover<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::getMaxCover(output, rects, scanline_orientation(polygon_set))
```

<a id="sym-1728310"></a>

## boost::polygon::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 119 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,void>::type boost::polygon::clear(polygon_set_type & polygon_set)
```

AST · строки 119–122

```
120 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<polygon_set_type>::coordinate_type> ps(scanline_orientation(polygon_set));
121 Вызывает assign(polygon_set, ps)
```

<a id="sym-1728311"></a>

## boost::polygon::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 128 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,bool>::type boost::polygon::empty(const polygon_set_type & polygon_set)
```

AST · строки 128–134

```
129 Если (clean(polygon_set))
129   Возвращает begin_90_set_data(polygon_set) == end_90_set_data(polygon_set)
130 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<polygon_set_type>::coordinate_type> ps;
131 Вызывает assign(ps, polygon_set)
132 Вызывает ps.clean()
133 Возвращает ps.empty()
```

<a id="sym-1728312"></a>

## boost::polygon::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 141 · function

```
boost::polygon::extents(rectangle_type & extents_rectangle,const polygon_set_type & polygon_set)
```

AST · строки 141–147

```
143 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
144 Объявляет — polygon_90_set_data<Unit> ps;
145 Вызывает assign(ps, polygon_set)
146 Возвращает ps.extents(extents_rectangle)
```

<a id="sym-1728313"></a>

## boost::polygon::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 153 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::manhattan_area_type>::type boost::polygon::area(const polygon_set_type & polygon_set)
```

AST · строки 153–163

```
154 Операция — typedef rectangle_data<typename polygon_90_set_traits<polygon_set_type>::coordinate_type> rectangle_type;
155 Операция — typedef typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::manhattan_area_type area_type;
156 Объявляет — std::vector<rectangle_type> rects;
157 Вызывает assign(rects, polygon_set)
158 Объявляет — area_type retval = (area_type)0;
159 Цикл — for(std::size_t i = 0; i < rects.size(); ++i)
160   Обновляет retval операцией += с (area_type)area(rects[i])
162 Возвращает retval
```

<a id="sym-1728314"></a>

## boost::polygon::interact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 170 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_90_set_type<polygon_set_type_1>::type,typename is_mutable_polygon_90_set_type<polygon_set_type_2>::type>::type,polygon_set_type_1>::type & boost::polygon::interact(polygon_set_type_1 & polygon_set_1,const polygon_set_type_2 & polygon_set_2)
```

AST · строки 170–179

```
171 Операция — typedef typename polygon_90_set_traits<polygon_set_type_1>::coordinate_type Unit;
172 Объявляет — polygon_90_set_data<Unit> ps(scanline_orientation(polygon_set_2));
173 Объявляет — polygon_90_set_data<Unit> ps2(ps);
174 Вызывает ps.insert(polygon_set_1)
175 Вызывает ps2.insert(polygon_set_2)
176 Вызывает ps.interact(ps2)
177 Вызывает assign(polygon_set_1, ps)
178 Возвращает polygon_set_1
```

<a id="sym-1728315"></a>

## boost::polygon::self_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 185 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::self_intersect(polygon_set_type & polygon_set)
```

AST · строки 185–192

```
186 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
187 Объявляет — polygon_90_set_data<Unit> ps;
188 Вызывает assign(ps, polygon_set)
189 Вызывает ps.self_intersect()
190 Вызывает assign(polygon_set, ps)
191 Возвращает polygon_set
```

<a id="sym-1728316"></a>

## boost::polygon::self_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 198 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::self_xor(polygon_set_type & polygon_set)
```

AST · строки 198–205

```
199 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
200 Объявляет — polygon_90_set_data<Unit> ps;
201 Вызывает assign(ps, polygon_set)
202 Вызывает ps.self_xor()
203 Вызывает assign(polygon_set, ps)
204 Возвращает polygon_set
```

<a id="sym-1728317"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 210 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

Возвращает результат bloat с аргументами polygon_set, bloating, bloating, bloating, bloating. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает bloat(polygon_set, bloating, bloating, bloating, bloating)
```

<a id="sym-1728318"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 218 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,orientation_2d orient,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

AST · строки 218–223

```
220 Если (orient == orientation_2d(HORIZONTAL))
221   Возвращает bloat(polygon_set, bloating, bloating, 0, 0)
222 Возвращает bloat(polygon_set, 0, 0, bloating, bloating)
```

<a id="sym-1728319"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 228 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,orientation_2d orient,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type low_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type high_bloating)
```

AST · строки 228–234

```
231 Если (orient == orientation_2d(HORIZONTAL))
232   Возвращает bloat(polygon_set, low_bloating, high_bloating, 0, 0)
233 Возвращает bloat(polygon_set, 0, 0, low_bloating, high_bloating)
```

<a id="sym-1728320"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 239 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,direction_2d dir,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

AST · строки 239–248

```
241 Если (dir == direction_2d(EAST))
242   Возвращает bloat(polygon_set, 0, bloating, 0, 0)
243 Если (dir == direction_2d(WEST))
244   Возвращает bloat(polygon_set, bloating, 0, 0, 0)
245 Если (dir == direction_2d(SOUTH))
246   Возвращает bloat(polygon_set, 0, 0, bloating, 0)
247 Возвращает bloat(polygon_set, 0, 0, 0, bloating)
```

<a id="sym-1728321"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 253 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type west_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type east_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type south_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type north_bloating)
```

AST · строки 253–265

```
258 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
259 Объявляет — polygon_90_set_data<Unit> ps;
260 Вызывает assign(ps, polygon_set)
261 Вызывает ps.bloat(west_bloating, east_bloating, south_bloating, north_bloating)
262 Вызывает ps.clean()
263 Вызывает assign(polygon_set, ps)
264 Возвращает polygon_set
```

<a id="sym-1728322"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 270 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type shrinking)
```

Возвращает результат shrink с аргументами polygon_set, shrinking, shrinking, shrinking, shrinking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает shrink(polygon_set, shrinking, shrinking, shrinking, shrinking)
```

<a id="sym-1728323"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 278 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,orientation_2d orient,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type shrinking)
```

AST · строки 278–283

```
280 Если (orient == orientation_2d(HORIZONTAL))
281   Возвращает shrink(polygon_set, shrinking, shrinking, 0, 0)
282 Возвращает shrink(polygon_set, 0, 0, shrinking, shrinking)
```

<a id="sym-1728324"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 288 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,orientation_2d orient,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type low_shrinking,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type high_shrinking)
```

AST · строки 288–294

```
291 Если (orient == orientation_2d(HORIZONTAL))
292   Возвращает shrink(polygon_set, low_shrinking, high_shrinking, 0, 0)
293 Возвращает shrink(polygon_set, 0, 0, low_shrinking, high_shrinking)
```

<a id="sym-1728325"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 299 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,direction_2d dir,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type shrinking)
```

AST · строки 299–308

```
301 Если (dir == direction_2d(EAST))
302   Возвращает shrink(polygon_set, 0, shrinking, 0, 0)
303 Если (dir == direction_2d(WEST))
304   Возвращает shrink(polygon_set, shrinking, 0, 0, 0)
305 Если (dir == direction_2d(SOUTH))
306   Возвращает shrink(polygon_set, 0, 0, shrinking, 0)
307 Возвращает shrink(polygon_set, 0, 0, 0, shrinking)
```

<a id="sym-1728326"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 313 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type west_shrinking,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type east_shrinking,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type south_shrinking,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type north_shrinking)
```

AST · строки 313–325

```
318 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
319 Объявляет — polygon_90_set_data<Unit> ps;
320 Вызывает assign(ps, polygon_set)
321 Вызывает ps.shrink(west_shrinking, east_shrinking, south_shrinking, north_shrinking)
322 Вызывает ps.clean()
323 Вызывает assign(polygon_set, ps)
324 Возвращает polygon_set
```

<a id="sym-1728327"></a>

## boost::polygon::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 330 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::resize(polygon_set_type & polygon_set,coord_type resizing)
```

AST · строки 330–338

```
331 Если (resizing > 0)
332   Возвращает bloat(polygon_set, resizing)
334 Если (resizing < 0)
335   Возвращает shrink(polygon_set, -resizing)
337 Возвращает polygon_set
```

<a id="sym-1728328"></a>

## boost::polygon::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 344 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::resize(polygon_set_type & polygon_set,coord_type west,coord_type east,coord_type south,coord_type north)
```

AST · строки 344–351

```
345 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
346 Объявляет — polygon_90_set_data<Unit> ps;
347 Вызывает assign(ps, polygon_set)
348 Вызывает ps.resize(west, east, south, north)
349 Вызывает assign(polygon_set, ps)
350 Возвращает polygon_set
```

<a id="sym-1728329"></a>

## boost::polygon::grow_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 356 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::grow_and(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

Возвращает результат grow_and с аргументами polygon_set, bloating, bloating, bloating, bloating. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает grow_and(polygon_set, bloating, bloating, bloating, bloating)
```

<a id="sym-1728330"></a>

## boost::polygon::grow_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 364 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::grow_and(polygon_set_type & polygon_set,orientation_2d orient,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

AST · строки 364–369

```
366 Если (orient == orientation_2d(HORIZONTAL))
367   Возвращает grow_and(polygon_set, bloating, bloating, 0, 0)
368 Возвращает grow_and(polygon_set, 0, 0, bloating, bloating)
```

<a id="sym-1728331"></a>

## boost::polygon::grow_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 374 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::grow_and(polygon_set_type & polygon_set,orientation_2d orient,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type low_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type high_bloating)
```

AST · строки 374–380

```
377 Если (orient == orientation_2d(HORIZONTAL))
378   Возвращает grow_and(polygon_set, low_bloating, high_bloating, 0, 0)
379 Возвращает grow_and(polygon_set, 0, 0, low_bloating, high_bloating)
```

<a id="sym-1728332"></a>

## boost::polygon::grow_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 385 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::grow_and(polygon_set_type & polygon_set,direction_2d dir,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

AST · строки 385–394

```
387 Если (dir == direction_2d(EAST))
388   Возвращает grow_and(polygon_set, 0, bloating, 0, 0)
389 Если (dir == direction_2d(WEST))
390   Возвращает grow_and(polygon_set, bloating, 0, 0, 0)
391 Если (dir == direction_2d(SOUTH))
392   Возвращает grow_and(polygon_set, 0, 0, bloating, 0)
393 Возвращает grow_and(polygon_set, 0, 0, 0, bloating)
```

<a id="sym-1728333"></a>

## boost::polygon::grow_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 399 · function

```
enable_if<typename gtl_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type>::type,polygon_set_type>::type & boost::polygon::grow_and(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type west_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type east_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type south_bloating,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type north_bloating)
```

AST · строки 399–419

```
404 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
405 Объявляет — std::vector<polygon_90_data<Unit> > polys;
406 Вызывает assign(polys, polygon_set)
407 Вызывает clear(polygon_set)
408 Объявляет — polygon_90_set_data<Unit> ps(scanline_orientation(polygon_set));
409 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
410   Объявляет — polygon_90_set_data<Unit> tmpPs(scanline_orientation(polygon_set));
411   Вызывает tmpPs.insert(polys[i])
412   Вызывает bloat(tmpPs, west_bloating, east_bloating, south_bloating, north_bloating)
413   Вызывает tmpPs.clean()
414   Вызывает ps.insert(tmpPs)
416 Вызывает self_intersect(ps)
417 Вызывает assign(polygon_set, ps)
418 Возвращает polygon_set
```

<a id="sym-1728334"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 424 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale_up(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 424–433

```
427 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
428 Объявляет — polygon_90_set_data<Unit> ps;
429 Вызывает assign(ps, polygon_set)
430 Вызывает ps.scale_up(factor)
431 Вызывает assign(polygon_set, ps)
432 Возвращает polygon_set
```

<a id="sym-1728335"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 438 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale_down(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 438–447

```
441 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
442 Объявляет — polygon_90_set_data<Unit> ps;
443 Вызывает assign(ps, polygon_set)
444 Вызывает ps.scale_down(factor)
445 Вызывает assign(polygon_set, ps)
446 Возвращает polygon_set
```

<a id="sym-1728336"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 452 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale(polygon_set_type & polygon_set,const scaling_type & scaling)
```

AST · строки 452–460

```
454 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
455 Объявляет — polygon_90_set_data<Unit> ps;
456 Вызывает assign(ps, polygon_set)
457 Вызывает ps.scale(scaling)
458 Вызывает assign(polygon_set, ps)
459 Возвращает polygon_set
```

<a id="sym-1728337"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 468 · function

```
enable_if<typename gtl_and<y_p_s_move,typename gtl_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type>::type>::type,polygon_set_type>::type & boost::polygon::move(polygon_set_type & polygon_set,orientation_2d orient,typename polygon_90_set_traits<polygon_set_type>::coordinate_type displacement)
```

AST · строки 468–474

```
470 Если (orient == HORIZONTAL)
471   Возвращает move(polygon_set, displacement, 0)
472 Иначе
473   Возвращает move(polygon_set, 0, displacement)
```

<a id="sym-1728338"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 481 · function

```
enable_if<typename gtl_and<y_p_s_move2,typename gtl_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type>::type>::type,polygon_set_type>::type & boost::polygon::move(polygon_set_type & polygon_set,typename polygon_90_set_traits<polygon_set_type>::coordinate_type x_displacement,typename polygon_90_set_traits<polygon_set_type>::coordinate_type y_displacement)
```

AST · строки 481–490

```
483 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
484 Объявляет — polygon_90_set_data<Unit> ps;
485 Вызывает assign(ps, polygon_set)
486 Вызывает ps.move(x_displacement, y_displacement)
487 Вызывает ps.clean()
488 Вызывает assign(polygon_set, ps)
489 Возвращает polygon_set
```

<a id="sym-1728339"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 496 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::transform(polygon_set_type & polygon_set,const transformation_type & transformation)
```

AST · строки 496–506

```
498 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
499 Объявляет — polygon_90_set_data<Unit> ps;
500 Вызывает assign(ps, polygon_set)
501 Вызывает ps.transform(transformation)
502 Вызывает ps.clean()
503 Вызывает assign(polygon_set, ps)
504 Возвращает polygon_set
505 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
```

<a id="sym-1728340"></a>

## boost::polygon::keep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_concept.hpp, строка 512 · function

```
enable_if<typename is_mutable_polygon_90_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::keep(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_area,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_area,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_width,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_width,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_height,typename coordinate_traits<typename polygon_90_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_height)
```

AST · строки 512–544

```
519 Операция — typedef typename polygon_90_set_traits<polygon_set_type>::coordinate_type Unit;
520 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type uat;
521 Объявляет — std::list<polygon_90_data<Unit> > polys;
522 Вызывает assign(polys, polygon_set)
523 Вызывает clear(polygon_set)
524 Объявляет — typename std::list<polygon_90_data<Unit> >::iterator itr_nxt;
525 Цикл — for(typename std::list<polygon_90_data<Unit> >::iterator itr = polys.begin(); itr != polys.end(); itr = itr_nxt)
526   Записывает в itr_nxt значение itr
527   Операция — ++itr_nxt
528   Объявляет — rectangle_data<Unit> bbox;
529   Вызывает extents(bbox, *itr)
530   Объявляет — uat pwidth = delta(bbox, HORIZONTAL);
531   Если (pwidth > min_width && pwidth <= max_width)
532     Объявляет — uat pheight = delta(bbox, VERTICAL);
533     Если (pheight > min_height && pheight <= max_height)
534       Объявляет — uat parea = area(*itr);
535       Если (parea <= max_area && parea >= min_area)
536         Переходит к следующей итерации — continue;
540   Вызывает polys.erase(itr)
542 Вызывает assign(polygon_set, polys)
543 Возвращает polygon_set
```

<a id="sym-1728341"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 42 · function

```
boost::polygon::polygon_90_set_data::polygon_90_set_data()
```

AST · строки 42–42

```
42 Инициализирует — : orient_(HORIZONTAL), data_(), dirty_(false), unsorted_(false)
42 Пустое тело функции.
```

<a id="sym-1728342"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 45 · function

```
boost::polygon::polygon_90_set_data::polygon_90_set_data(orientation_2d orient)
```

AST · строки 45–45

```
45 Инициализирует — : orient_(orient), data_(), dirty_(false), unsorted_(false)
45 Пустое тело функции.
```

<a id="sym-1728343"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 49 · function

```
boost::polygon::polygon_90_set_data::polygon_90_set_data(orientation_2d,iT input_begin,iT input_end)
```

AST · строки 49–54

```
49 Инициализирует — : orient_(HORIZONTAL), data_(), dirty_(false), unsorted_(false)
51 Записывает в dirty_ значение true
52 Записывает в unsorted_ значение true
53 Цикл — for( ; input_begin != input_end; ++input_begin)
53   Вызывает insert(*input_begin)
```

<a id="sym-1728344"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 57 · function

```
boost::polygon::polygon_90_set_data::polygon_90_set_data(const polygon_90_set_data & that)
```

AST · строки 57–58

```
57 Инициализирует — : orient_(that.orient_), data_(that.data_), dirty_(that.dirty_), unsorted_(that.unsorted_)
58 Пустое тело функции.
```

<a id="sym-1728345"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 61 · prototype

```
boost::polygon::polygon_90_set_data::polygon_90_set_data(const polygon_90_set_view<ltype,rtype,op_type> & that)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727017)

<a id="sym-1728346"></a>

## boost::polygon::polygon_90_set_data::polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 64 · function

```
boost::polygon::polygon_90_set_data::polygon_90_set_data(orientation_2d orient,const polygon_90_set_data & that)
```

AST · строки 64–67

```
64 Инициализирует — : orient_(orient), data_(), dirty_(false), unsorted_(false)
66 Вызывает insert(that, false, that.orient_)
```

<a id="sym-1728347"></a>

## boost::polygon::polygon_90_set_data::~polygon_90_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 70 · function

```
boost::polygon::polygon_90_set_data::~polygon_90_set_data()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1728348"></a>

## boost::polygon::polygon_90_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 73 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::operator =(const polygon_90_set_data & that)
```

Границы Ctags · строки 73–80

```
74 Если (this == &that)
74   Возвращает *this
75 Записывает в orient_ значение that.orient_
76 Записывает в data_ значение that.data_
77 Записывает в dirty_ значение that.dirty_
78 Записывает в unsorted_ значение that.unsorted_
79 Возвращает *this
```

<a id="sym-1728349"></a>

## boost::polygon::polygon_90_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 83 · prototype

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::operator =(const polygon_90_set_view<ltype,rtype,op_type> & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728350"></a>

## boost::polygon::polygon_90_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 86 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::operator =(const geometry_object & geometry)
```

Границы Ctags · строки 86–90

```
87 Вызывает data_.clear()
88 Вызывает insert(geometry)
89 Возвращает *this
```

<a id="sym-1728351"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 93 · function

```
void boost::polygon::polygon_90_set_data::insert(iterator_type input_begin,iterator_type input_end,orientation_2d orient=HORIZONTAL)
```

AST · строки 93–104

```
94 Если (input_begin == input_end || (!data_.empty() && &(*input_begin) == &(*(data_.begin()))))
94   Завершает вызов без значения
95 Записывает в dirty_ значение true
96 Записывает в unsorted_ значение true
97 Если (orient == orient_)
98   Вызывает data_.insert(data_.end(), input_begin, input_end)
99 Иначе
100   Цикл — for( ; input_begin != input_end; ++input_begin)
101     Вызывает insert(*input_begin, false, orient)
```

<a id="sym-1728352"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 108 · function

```
void boost::polygon::polygon_90_set_data::insert(iT input_begin,iT input_end,orientation_2d orient=HORIZONTAL)
```

AST · строки 108–115

```
109 Если (input_begin == input_end)
109   Завершает вызов без значения
110 Записывает в dirty_ значение true
111 Записывает в unsorted_ значение true
112 Цикл — for( ; input_begin != input_end; ++input_begin)
113   Вызывает insert(*input_begin, false, orient)
```

<a id="sym-1728353"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 117 · function

```
void boost::polygon::polygon_90_set_data::insert(const polygon_90_set_data & polygon_set)
```

AST · строки 117–119

```
118 Вызывает insert(polygon_set.begin(), polygon_set.end(), polygon_set.orient())
```

<a id="sym-1728354"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 121 · function

```
void boost::polygon::polygon_90_set_data::insert(const std::pair<std::pair<point_data<coordinate_type>,point_data<coordinate_type>>,int> & edge,bool is_hole=false,orientation_2d=HORIZONTAL)
```

AST · строки 121–132

```
123 Объявляет — std::pair<coordinate_type, std::pair<coordinate_type, int> > vertex;
124 Записывает в vertex.first значение edge.first.first.x()
125 Записывает в vertex.second.first значение edge.first.first.y()
126 Записывает в vertex.second.second значение edge.second * (is_hole ? -1 : 1)
127 Вызывает insert(vertex, false, VERTICAL)
128 Записывает в vertex.first значение edge.first.second.x()
129 Записывает в vertex.second.first значение edge.first.second.y()
130 Обновляет vertex.second.second операцией *= с -1
131 Вызывает insert(vertex, false, VERTICAL)
```

<a id="sym-1728355"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 135 · function

```
void boost::polygon::polygon_90_set_data::insert(const geometry_type & geometry_object,bool is_hole=false,orientation_2d=HORIZONTAL)
```

AST · строки 135–139

```
136 Объявляет — iterator_geometry_to_set<typename geometry_concept<geometry_type>::type, geometry_type> begin_input(geometry_object, LOW, orient_, is_hole), end_input(geometry_object, HIGH, orient_, is_hole);
138 Вызывает insert(begin_input, end_input, orient_)
```

<a id="sym-1728356"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 141 · function

```
void boost::polygon::polygon_90_set_data::insert(const std::pair<coordinate_type,std::pair<coordinate_type,int>> & vertex,bool is_hole=false,orientation_2d orient=HORIZONTAL)
```

AST · строки 141–148

```
143 Вызывает data_.push_back(vertex)
144 Если (orient != orient_)
144   Вызывает std::swap(data_.back().first, data_.back().second.first)
145 Если (is_hole)
145   Обновляет data_.back().second.second операцией *= с -1
146 Записывает в dirty_ значение true
147 Записывает в unsorted_ значение true
```

<a id="sym-1728357"></a>

## boost::polygon::polygon_90_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 150 · function

```
void boost::polygon::polygon_90_set_data::insert(coordinate_type major_coordinate,const std::pair<interval_data<coordinate_type>,int> & edge)
```

AST · строки 150–159

```
151 Объявляет — std::pair<coordinate_type, std::pair<coordinate_type, int> > vertex;
152 Записывает в vertex.first значение major_coordinate
153 Записывает в vertex.second.first значение edge.first.get(LOW)
154 Записывает в vertex.second.second значение edge.second
155 Вызывает insert(vertex, false, orient_)
156 Записывает в vertex.second.first значение edge.first.get(HIGH)
157 Обновляет vertex.second.second операцией *= с -1
158 Вызывает insert(vertex, false, orient_)
```

<a id="sym-1728358"></a>

## boost::polygon::polygon_90_set_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 162 · function

```
void boost::polygon::polygon_90_set_data::get(output_container & output) const
```

AST с фрагментами · строки 162–164

```
163 Фрагмент с неоднозначным синтаксисом — get_dispatch(output, typename geometry_concept<typename output_container::value_type>::type())
163 Операция — ;
```

<a id="sym-1728359"></a>

## boost::polygon::polygon_90_set_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 167 · function

```
void boost::polygon::polygon_90_set_data::get(output_container & output,size_t vthreshold) const
```

AST с фрагментами · строки 167–169

```
168 Фрагмент с неоднозначным синтаксисом — get_dispatch(output, typename geometry_concept<typename output_container::value_type>::type(), vthreshold)
168 Операция — ;
```

<a id="sym-1728360"></a>

## boost::polygon::polygon_90_set_data::get_polygons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 173 · function

```
void boost::polygon::polygon_90_set_data::get_polygons(output_container & output) const
```

AST · строки 173–175

```
174 Вызывает get_dispatch(output, polygon_90_concept())
```

<a id="sym-1728361"></a>

## boost::polygon::polygon_90_set_data::get_rectangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 178 · function

```
void boost::polygon::polygon_90_set_data::get_rectangles(output_container & output) const
```

AST · строки 178–181

```
179 Вызывает clean()
180 Вызывает form_rectangles(output, data_.begin(), data_.end(), orient_, rectangle_concept())
```

<a id="sym-1728362"></a>

## boost::polygon::polygon_90_set_data::get_rectangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 184 · function

```
void boost::polygon::polygon_90_set_data::get_rectangles(output_container & output,orientation_2d slicing_orientation) const
```

AST · строки 184–197

```
185 Если (slicing_orientation == orient_)
186   Вызывает get_rectangles(output)
187 Иначе
188   Объявляет — polygon_90_set_data<coordinate_type> ps(*this);
189   Вызывает ps.transform(axis_transformation(axis_transformation::SWAP_XY))
190   Объявляет — output_container result;
191   Вызывает ps.get_rectangles(result)
192   Цикл — for(typename output_container::iterator itr = result.begin(); itr != result.end(); ++itr)
193     Вызывает ::boost::polygon::transform(*itr, axis_transformation(axis_transformation::SWAP_XY))
195   Вызывает output.insert(output.end(), result.begin(), result.end())
```

<a id="sym-1728363"></a>

## boost::polygon::polygon_90_set_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 200 · function

```
bool boost::polygon::polygon_90_set_data::operator ==(const polygon_90_set_data & p) const
```

AST · строки 200–208

```
201 Если (orient_ == p.orient())
202   Вызывает clean()
203   Вызывает p.clean()
204   Возвращает data_ == p.data_
205 Иначе
206   Возвращает false
```

<a id="sym-1728364"></a>

## boost::polygon::polygon_90_set_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 211 · function

```
bool boost::polygon::polygon_90_set_data::operator !=(const polygon_90_set_data & p) const
```

AST · строки 211–213

```
212 Возвращает !((*this) == p)
```

<a id="sym-1728365"></a>

## boost::polygon::polygon_90_set_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 216 · function

```
iterator_type boost::polygon::polygon_90_set_data::begin() const
```

Возвращает результат data_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает data_.begin()
```

<a id="sym-1728366"></a>

## boost::polygon::polygon_90_set_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 221 · function

```
iterator_type boost::polygon::polygon_90_set_data::end() const
```

Возвращает результат data_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает data_.end()
```

<a id="sym-1728367"></a>

## boost::polygon::polygon_90_set_data::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 225 · function

```
const value_type & boost::polygon::polygon_90_set_data::value() const
```

Границы Ctags · строки 225–227

```
226 Возвращает data_
```

<a id="sym-1728368"></a>

## boost::polygon::polygon_90_set_data::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 230 · function

```
void boost::polygon::polygon_90_set_data::clear()
```

AST · строки 230–230

```
230 Вызывает data_.clear()
230 Записывает в dirty_ значение unsorted_ = false
```

<a id="sym-1728369"></a>

## boost::polygon::polygon_90_set_data::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 233 · function

```
bool boost::polygon::polygon_90_set_data::empty() const
```

AST · строки 233–233

```
233 Вызывает clean()
233 Возвращает data_.empty()
```

<a id="sym-1728370"></a>

## boost::polygon::polygon_90_set_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 236 · function

```
std::size_t boost::polygon::polygon_90_set_data::size() const
```

AST · строки 236–236

```
236 Вызывает clean()
236 Возвращает data_.size()
```

<a id="sym-1728371"></a>

## boost::polygon::polygon_90_set_data::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 239 · function

```
std::size_t boost::polygon::polygon_90_set_data::capacity() const
```

Возвращает результат data_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает data_.capacity()
```

<a id="sym-1728372"></a>

## boost::polygon::polygon_90_set_data::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 242 · function

```
void boost::polygon::polygon_90_set_data::reserve(std::size_t size)
```

Возвращает результат data_.reserve с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает data_.reserve(size)
```

<a id="sym-1728373"></a>

## boost::polygon::polygon_90_set_data::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 245 · function

```
bool boost::polygon::polygon_90_set_data::sorted() const
```

Возвращает результат применения оператора ! к unsorted_.

AST · строки 245–245

```
245 Возвращает !unsorted_
```

<a id="sym-1728374"></a>

## boost::polygon::polygon_90_set_data::dirty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 248 · function

```
bool boost::polygon::polygon_90_set_data::dirty() const
```

AST · строки 248–248

```
248 Возвращает dirty_
```

<a id="sym-1728375"></a>

## boost::polygon::polygon_90_set_data::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 251 · function

```
orientation_2d boost::polygon::polygon_90_set_data::orient() const
```

AST · строки 251–251

```
251 Возвращает orient_
```

<a id="sym-1728376"></a>

## boost::polygon::polygon_90_set_data::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 295 · function

```
void boost::polygon::polygon_90_set_data::clean() const
```

AST · строки 295–301

```
296 Вызывает sort()
297 Если (dirty_)
298   Вызывает boolean_op::default_arg_workaround<int>::applyBooleanOr(data_)
299   Записывает в dirty_ значение false
```

<a id="sym-1728377"></a>

## boost::polygon::polygon_90_set_data::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 303 · function

```
void boost::polygon::polygon_90_set_data::sort() const
```

AST · строки 303–308

```
304 Если (unsorted_)
305   Вызывает polygon_sort(data_.begin(), data_.end())
306   Записывает в unsorted_ значение false
```

<a id="sym-1728378"></a>

## boost::polygon::polygon_90_set_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 311 · function

```
void boost::polygon::polygon_90_set_data::set(input_iterator_type input_begin,input_iterator_type input_end,orientation_2d orient)
```

AST · строки 311–318

```
312 Вызывает data_.clear()
313 Вызывает reserve(std::distance(input_begin, input_end))
314 Вызывает data_.insert(data_.end(), input_begin, input_end)
315 Записывает в orient_ значение orient
316 Записывает в dirty_ значение true
317 Записывает в unsorted_ значение true
```

<a id="sym-1728379"></a>

## boost::polygon::polygon_90_set_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 320 · function

```
void boost::polygon::polygon_90_set_data::set(const value_type & value,orientation_2d orient)
```

AST · строки 320–325

```
321 Записывает в data_ значение value
322 Записывает в orient_ значение orient
323 Записывает в dirty_ значение true
324 Записывает в unsorted_ значение true
```

<a id="sym-1728380"></a>

## boost::polygon::polygon_90_set_data::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 330 · function

```
bool boost::polygon::polygon_90_set_data::extents(rectangle_type & extents_rectangle) const
```

AST · строки 330–346

```
331 Вызывает clean()
332 Если (data_.empty())
332   Возвращает false
333 Если (orient_ == HORIZONTAL)
334   Вызывает set_points(extents_rectangle, point_data<coordinate_type>(data_[0].second.first, data_[0].first), point_data<coordinate_type>(data_[data_.size() - 1].second.first, data_[data_.size() - 1].first))
336 Иначе
337   Вызывает set_points(extents_rectangle, point_data<coordinate_type>(data_[0].first, data_[0].second.first), point_data<coordinate_type>(data_[data_.size() - 1].first, data_[data_.size() - 1].second.first))
339 Цикл — for(std::size_t i = 1; i < data_.size() - 1; ++i)
340   Если (orient_ == HORIZONTAL)
341     Вызывает encompass(extents_rectangle, point_data<coordinate_type>(data_[i].second.first, data_[i].first))
342   Иначе
343     Вызывает encompass(extents_rectangle, point_data<coordinate_type>(data_[i].first, data_[i].second.first))
345 Возвращает true
```

<a id="sym-1728381"></a>

## boost::polygon::polygon_90_set_data::bloat2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 349 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::bloat2(typename coordinate_traits<coordinate_type>::unsigned_area_type west_bloating,typename coordinate_traits<coordinate_type>::unsigned_area_type east_bloating,typename coordinate_traits<coordinate_type>::unsigned_area_type south_bloating,typename coordinate_traits<coordinate_type>::unsigned_area_type north_bloating)
```

AST · строки 349–368

```
353 Объявляет — std::vector<rectangle_data<coordinate_type> > rects;
354 Вызывает clean()
355 Вызывает rects.reserve(data_.size() / 2)
356 Вызывает get(rects)
357 Объявляет — rectangle_data<coordinate_type> convolutionRectangle(interval_data<coordinate_type>(-((coordinate_type)west_bloating), (coordinate_type)east_bloating), interval_data<coordinate_type>(-((coordinate_type)south_bloating), (coordinate_type)north_bloating));
361 Цикл — for(typename std::vector<rectangle_data<coordinate_type> >::iterator itr = rects.begin(); itr != rects.end(); ++itr)
363   Вызывает convolve(*itr, convolutionRectangle)
365 Вызывает clear()
366 Вызывает insert(rects.begin(), rects.end())
367 Возвращает *this
```

<a id="sym-1728382"></a>

## boost::polygon::polygon_90_set_data::modify_pt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 370 · function

```
void boost::polygon::polygon_90_set_data::modify_pt(point_data<coordinate_type> & pt,const point_data<coordinate_type> & prev_pt,const point_data<coordinate_type> & current_pt,const point_data<coordinate_type> & next_pt,coordinate_type west_bloating,coordinate_type east_bloating,coordinate_type south_bloating,coordinate_type north_bloating)
```

AST · строки 370–401

```
376 Объявляет — bool pxl = prev_pt.x() < current_pt.x();
377 Объявляет — bool pyl = prev_pt.y() < current_pt.y();
378 Объявляет — bool nxl = next_pt.x() < current_pt.x();
379 Объявляет — bool nyl = next_pt.y() < current_pt.y();
380 Объявляет — bool pxg = prev_pt.x() > current_pt.x();
381 Объявляет — bool pyg = prev_pt.y() > current_pt.y();
382 Объявляет — bool nxg = next_pt.x() > current_pt.x();
383 Объявляет — bool nyg = next_pt.y() > current_pt.y();
385 Если (pxl)
386   Вызывает pt.y(current_pt.y() - south_bloating)
387 Если (pxg)
388   Вызывает pt.y(current_pt.y() + north_bloating)
389 Если (nxl)
390   Вызывает pt.y(current_pt.y() + north_bloating)
391 Если (nxg)
392   Вызывает pt.y(current_pt.y() - south_bloating)
393 Если (pyl)
394   Вызывает pt.x(current_pt.x() + east_bloating)
395 Если (pyg)
396   Вызывает pt.x(current_pt.x() - west_bloating)
397 Если (nyl)
398   Вызывает pt.x(current_pt.x() - west_bloating)
399 Если (nyg)
400   Вызывает pt.x(current_pt.x() + east_bloating)
```

<a id="sym-1728383"></a>

## boost::polygon::polygon_90_set_data::resize_poly_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 402 · function

```
void boost::polygon::polygon_90_set_data::resize_poly_up(std::vector<point_data<coordinate_type>> & poly,coordinate_type west_bloating,coordinate_type east_bloating,coordinate_type south_bloating,coordinate_type north_bloating)
```

AST · строки 402–424

```
407 Объявляет — point_data<coordinate_type> first_pt = poly[0];
408 Объявляет — point_data<coordinate_type> second_pt = poly[1];
409 Объявляет — point_data<coordinate_type> prev_pt = poly[0];
410 Объявляет — point_data<coordinate_type> current_pt = poly[1];
411 Цикл — for(std::size_t i = 2; i < poly.size(); ++i)
412   Объявляет — point_data<coordinate_type> next_pt = poly[i];
413   Вызывает modify_pt(poly[i-1], prev_pt, current_pt, next_pt, west_bloating, east_bloating, south_bloating, north_bloating)
414   Записывает в prev_pt значение current_pt
415   Записывает в current_pt значение next_pt
417 Объявляет — point_data<coordinate_type> next_pt = first_pt;
418 Вызывает modify_pt(poly.back(), prev_pt, current_pt, next_pt, west_bloating, east_bloating, south_bloating, north_bloating)
419 Записывает в prev_pt значение current_pt
420 Записывает в current_pt значение next_pt
421 Записывает в next_pt значение second_pt
422 Вызывает modify_pt(poly[0], prev_pt, current_pt, next_pt, west_bloating, east_bloating, south_bloating, north_bloating)
423 Вызывает remove_colinear_pts(poly)
```

<a id="sym-1728384"></a>

## boost::polygon::polygon_90_set_data::resize_poly_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 425 · function

```
bool boost::polygon::polygon_90_set_data::resize_poly_down(std::vector<point_data<coordinate_type>> & poly,coordinate_type west_shrinking,coordinate_type east_shrinking,coordinate_type south_shrinking,coordinate_type north_shrinking)
```

AST · строки 425–455

```
430 Объявляет — rectangle_data<coordinate_type> extents_rectangle;
431 Вызывает set_points(extents_rectangle, poly[0], poly[0])
432 Объявляет — point_data<coordinate_type> first_pt = poly[0];
433 Объявляет — point_data<coordinate_type> second_pt = poly[1];
434 Объявляет — point_data<coordinate_type> prev_pt = poly[0];
435 Объявляет — point_data<coordinate_type> current_pt = poly[1];
436 Вызывает encompass(extents_rectangle, current_pt)
437 Цикл — for(std::size_t i = 2; i < poly.size(); ++i)
438   Объявляет — point_data<coordinate_type> next_pt = poly[i];
439   Вызывает encompass(extents_rectangle, next_pt)
440   Вызывает modify_pt(poly[i-1], prev_pt, current_pt, next_pt, west_shrinking, east_shrinking, south_shrinking, north_shrinking)
441   Записывает в prev_pt значение current_pt
442   Записывает в current_pt значение next_pt
444 Если (delta(extents_rectangle, HORIZONTAL) < std::abs(west_shrinking + east_shrinking))
445   Возвращает false
446 Если (delta(extents_rectangle, VERTICAL) < std::abs(north_shrinking + south_shrinking))
447   Возвращает false
448 Объявляет — point_data<coordinate_type> next_pt = first_pt;
449 Вызывает modify_pt(poly.back(), prev_pt, current_pt, next_pt, west_shrinking, east_shrinking, south_shrinking, north_shrinking)
450 Записывает в prev_pt значение current_pt
451 Записывает в current_pt значение next_pt
452 Записывает в next_pt значение second_pt
453 Вызывает modify_pt(poly[0], prev_pt, current_pt, next_pt, west_shrinking, east_shrinking, south_shrinking, north_shrinking)
454 Возвращает remove_colinear_pts(poly)
```

<a id="sym-1728385"></a>

## boost::polygon::polygon_90_set_data::remove_colinear_pts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 457 · function

```
bool boost::polygon::polygon_90_set_data::remove_colinear_pts(std::vector<point_data<coordinate_type>> & poly)
```

AST · строки 457–487

```
458 Объявляет — bool found_colinear = true;
459 Цикл с условием — while(found_colinear && poly.size() >= 4)
460   Записывает в found_colinear значение false
461   Объявляет — typename std::vector<point_data<coordinate_type> >::iterator itr = poly.begin();
462   Обновляет itr операцией += с poly.size() - 1
463   Объявляет — typename std::vector<point_data<coordinate_type> >::iterator itr2 = poly.begin();
464   Объявляет — typename std::vector<point_data<coordinate_type> >::iterator itr3 = itr2;
465   Операция — ++itr3
466   Объявляет — std::size_t count = 0;
467   Цикл — for( ; itr3 < poly.end(); ++itr3)
468     Если (((*itr).x() == (*itr2).x() && (*itr).x() == (*itr3).x()) || ((*itr).y() == (*itr2).y() && (*itr).y() == (*itr3).y()) )
470       Операция — ++count
471       Записывает в found_colinear значение true
472     Иначе
473       Записывает в itr значение itr2
474       Операция — ++itr2
476     Записывает в *itr2 значение *itr3
478   Записывает в itr3 значение poly.begin()
479   Если (((*itr).x() == (*itr2).x() && (*itr).x() == (*itr3).x()) || ((*itr).y() == (*itr2).y() && (*itr).y() == (*itr3).y()) )
481     Операция — ++count
482     Записывает в found_colinear значение true
484   Вызывает poly.erase(poly.end() - count, poly.end())
486 Возвращает poly.size() >= 4
```

<a id="sym-1728386"></a>

## boost::polygon::polygon_90_set_data::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 490 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::bloat(typename coordinate_traits<coordinate_type>::unsigned_area_type west_bloating,typename coordinate_traits<coordinate_type>::unsigned_area_type east_bloating,typename coordinate_traits<coordinate_type>::unsigned_area_type south_bloating,typename coordinate_traits<coordinate_type>::unsigned_area_type north_bloating)
```

AST · строки 490–551

```
494 Объявляет — std::list<polygon_45_with_holes_data<coordinate_type> > polys;
495 Вызывает get(polys)
496 Вызывает clear()
497 Цикл — for(typename std::list<polygon_45_with_holes_data<coordinate_type> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
503   Вызывает resize_poly_up((*itr).self_.coords_, (coordinate_type)west_bloating, (coordinate_type)east_bloating, (coordinate_type)south_bloating, (coordinate_type)north_bloating)
505   Объявляет — iterator_geometry_to_set<polygon_90_concept, view_of<polygon_90_concept, polygon_45_data<coordinate_type> > > begin_input(view_as<polygon_90_concept>((*itr).self_), LOW, orient_, false, true, COUNTERCLOCKWISE), end_input(view_as<polygon_90_concept>((*itr).self_), HIGH, orient_, false, true, COUNTERCLOCKWISE);
508   Вызывает insert(begin_input, end_input, orient_)
515   Цикл — for(typename std::list<polygon_45_data<coordinate_type> >::iterator itrh = (*itr).holes_.begin(); itrh != (*itr).holes_.end(); ++itrh)
523     Если (resize_poly_down((*itrh).coords_,(coordinate_type)west_bloating, (coordinate_type)east_bloating, (coordinate_type)south_bloating, (coordinate_type)north_bloating))
525       Объявляет — iterator_geometry_to_set<polygon_90_concept, view_of<polygon_90_concept, polygon_45_data<coordinate_type> > > begin_input2(view_as<polygon_90_concept>(*itrh), LOW, orient_, true, true), end_input2(view_as<polygon_90_concept>(*itrh), HIGH, orient_, true, true);
528       Вызывает insert(begin_input2, end_input2, orient_)
550 Возвращает *this
```

<a id="sym-1728387"></a>

## boost::polygon::polygon_90_set_data::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 554 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::shrink(typename coordinate_traits<coordinate_type>::unsigned_area_type west_shrinking,typename coordinate_traits<coordinate_type>::unsigned_area_type east_shrinking,typename coordinate_traits<coordinate_type>::unsigned_area_type south_shrinking,typename coordinate_traits<coordinate_type>::unsigned_area_type north_shrinking)
```

AST · строки 554–618

```
558 Объявляет — std::list<polygon_45_with_holes_data<coordinate_type> > polys;
559 Вызывает get(polys)
560 Вызывает clear()
561 Цикл — for(typename std::list<polygon_45_with_holes_data<coordinate_type> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
568   Если (resize_poly_down((*itr).self_.coords_, -(coordinate_type)west_shrinking, -(coordinate_type)east_shrinking, -(coordinate_type)south_shrinking, -(coordinate_type)north_shrinking))
570     Объявляет — iterator_geometry_to_set<polygon_90_concept, view_of<polygon_90_concept, polygon_45_data<coordinate_type> > > begin_input(view_as<polygon_90_concept>((*itr).self_), LOW, orient_, false, true, COUNTERCLOCKWISE), end_input(view_as<polygon_90_concept>((*itr).self_), HIGH, orient_, false, true, COUNTERCLOCKWISE);
573     Вызывает insert(begin_input, end_input, orient_)
582     Цикл — for(typename std::list<polygon_45_data<coordinate_type> >::iterator itrh = (*itr).holes_.begin(); itrh != (*itr).holes_.end(); ++itrh)
590       Вызывает resize_poly_up((*itrh).coords_, -(coordinate_type)west_shrinking, -(coordinate_type)east_shrinking, -(coordinate_type)south_shrinking, -(coordinate_type)north_shrinking)
592       Объявляет — iterator_geometry_to_set<polygon_90_concept, view_of<polygon_90_concept, polygon_45_data<coordinate_type> > > begin_input2(view_as<polygon_90_concept>(*itrh), LOW, orient_, true, true), end_input2(view_as<polygon_90_concept>(*itrh), HIGH, orient_, true, true);
595       Вызывает insert(begin_input2, end_input2, orient_)
617 Возвращает *this
```

<a id="sym-1728388"></a>

## boost::polygon::polygon_90_set_data::shrink2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 621 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::shrink2(typename coordinate_traits<coordinate_type>::unsigned_area_type west_shrinking,typename coordinate_traits<coordinate_type>::unsigned_area_type east_shrinking,typename coordinate_traits<coordinate_type>::unsigned_area_type south_shrinking,typename coordinate_traits<coordinate_type>::unsigned_area_type north_shrinking)
```

AST · строки 621–652

```
625 Объявляет — rectangle_data<coordinate_type> externalBoundary;
626 Если (!extents(externalBoundary))
626   Возвращает *this
627 Вызывает ::boost::polygon::bloat(externalBoundary, 10)
629 Вызывает insert(externalBoundary, true)
630 Вызывает sort()
631 Объявляет — std::vector<rectangle_data<coordinate_type> > rects;
632 Вызывает rects.reserve(data_.size() / 2)
634 Вызывает form_rectangles(rects, data_.begin(), data_.end(), orient_, rectangle_concept())
635 Вызывает clear()
636 Объявляет — rectangle_data<coordinate_type> convolutionRectangle(interval_data<coordinate_type>(-((coordinate_type)east_shrinking), (coordinate_type)west_shrinking), interval_data<coordinate_type>(-((coordinate_type)north_shrinking), (coordinate_type)south_shrinking));
640 Цикл — for(typename std::vector<rectangle_data<coordinate_type> >::iterator itr = rects.begin(); itr != rects.end(); ++itr)
642   Объявляет — rectangle_data<coordinate_type>& rect = *itr;
643   Вызывает convolve(rect, convolutionRectangle)
645   Вызывает insert(rect, true)
647 Вызывает convolve(externalBoundary, convolutionRectangle)
649 Вызывает insert(externalBoundary)
650 Вызывает clean()
651 Возвращает *this
```

<a id="sym-1728389"></a>

## boost::polygon::polygon_90_set_data::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 655 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::shrink(direction_2d dir,typename coordinate_traits<coordinate_type>::unsigned_area_type shrinking)
```

AST · строки 655–663

```
656 Если (dir == WEST)
657   Возвращает shrink(shrinking, 0, 0, 0)
658 Если (dir == EAST)
659   Возвращает shrink(0, shrinking, 0, 0)
660 Если (dir == SOUTH)
661   Возвращает shrink(0, 0, shrinking, 0)
662 Возвращает shrink(0, 0, 0, shrinking)
```

<a id="sym-1728390"></a>

## boost::polygon::polygon_90_set_data::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 666 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::bloat(direction_2d dir,typename coordinate_traits<coordinate_type>::unsigned_area_type shrinking)
```

AST · строки 666–674

```
667 Если (dir == WEST)
668   Возвращает bloat(shrinking, 0, 0, 0)
669 Если (dir == EAST)
670   Возвращает bloat(0, shrinking, 0, 0)
671 Если (dir == SOUTH)
672   Возвращает bloat(0, 0, shrinking, 0)
673 Возвращает bloat(0, 0, 0, shrinking)
```

<a id="sym-1728391"></a>

## boost::polygon::polygon_90_set_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 677 · prototype

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::resize(coordinate_type west,coordinate_type east,coordinate_type south,coordinate_type north)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728392"></a>

## boost::polygon::polygon_90_set_data::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 679 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::move(coordinate_type x_delta,coordinate_type y_delta)
```

Границы Ctags · строки 679–691

```
680 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
682   Если (orient_ == orientation_2d(VERTICAL))
683     Обновляет (*itr).first операцией += с x_delta
684     Обновляет (*itr).second.first операцией += с y_delta
685   Иначе
686     Обновляет (*itr).second.first операцией += с x_delta
687     Обновляет (*itr).first операцией += с y_delta
690 Возвращает *this
```

<a id="sym-1728393"></a>

## boost::polygon::polygon_90_set_data::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 695 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::transform(const transformation_type & transformation)
```

Границы Ctags · строки 695–711

```
696 Объявляет — direction_2d dir1, dir2;
697 Вызывает transformation.get_directions(dir1, dir2)
698 Объявляет — int sign = dir1.get_sign() * dir2.get_sign();
699 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
701   Если (orient_ == orientation_2d(VERTICAL))
702     Вызывает transformation.transform((*itr).first, (*itr).second.first)
703   Иначе
704     Вызывает transformation.transform((*itr).second.first, (*itr).first)
706   Обновляет (*itr).second.second операцией *= с sign
708 Если (dir1 != EAST || dir2 != NORTH)
709   Записывает в unsorted_ значение true
710 Возвращает *this
```

<a id="sym-1728394"></a>

## boost::polygon::polygon_90_set_data::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 714 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::scale_up(typename coordinate_traits<coordinate_type>::unsigned_area_type factor)
```

Границы Ctags · строки 714–721

```
715 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
717   Обновляет (*itr).first операцией *= с (coordinate_type)factor
718   Обновляет (*itr).second.first операцией *= с (coordinate_type)factor
720 Возвращает *this
```

<a id="sym-1728395"></a>

## boost::polygon::polygon_90_set_data::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 722 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::scale_down(typename coordinate_traits<coordinate_type>::unsigned_area_type factor)
```

Границы Ctags · строки 722–731

```
723 Операция — typedef typename coordinate_traits<coordinate_type>::coordinate_distance dt;
724 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
726   Записывает в (*itr).first значение scaling_policy<coordinate_type>::round((dt)((*itr).first) / (dt)factor)
727   Записывает в (*itr).second.first значение scaling_policy<coordinate_type>::round((dt)((*itr).second.first) / (dt)factor)
729 Записывает в unsorted_ значение true
730 Возвращает *this
```

<a id="sym-1728396"></a>

## boost::polygon::polygon_90_set_data::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 733 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::scale(const anisotropic_scale_factor<scaling_type> & scaling)
```

Границы Ctags · строки 733–744

```
734 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
736   Если (orient_ == orientation_2d(VERTICAL))
737     Вызывает scaling.scale((*itr).first, (*itr).second.first)
738   Иначе
739     Вызывает scaling.scale((*itr).second.first, (*itr).first)
742 Записывает в unsorted_ значение true
743 Возвращает *this
```

<a id="sym-1728397"></a>

## boost::polygon::polygon_90_set_data::scale_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 746 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::scale_with(const scaling_type & scaling)
```

Границы Ctags · строки 746–757

```
747 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
749   Если (orient_ == orientation_2d(VERTICAL))
750     Вызывает scaling.scale((*itr).first, (*itr).second.first)
751   Иначе
752     Вызывает scaling.scale((*itr).second.first, (*itr).first)
755 Записывает в unsorted_ значение true
756 Возвращает *this
```

<a id="sym-1728398"></a>

## boost::polygon::polygon_90_set_data::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 758 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::scale(double factor)
```

Границы Ctags · строки 758–767

```
759 Операция — typedef typename coordinate_traits<coordinate_type>::coordinate_distance dt;
760 Цикл — for(typename std::vector<std::pair<coordinate_type, std::pair<coordinate_type, int> > >::iterator itr = data_.begin(); itr != data_.end(); ++itr)
762   Записывает в (*itr).first значение scaling_policy<coordinate_type>::round((dt)((*itr).first) * (dt)factor)
763   Записывает в (*itr).second.first значение scaling_policy<coordinate_type>::round((dt)((*itr).second.first) * (dt)factor)
765 Записывает в unsorted_ значение true
766 Возвращает *this
```

<a id="sym-1728399"></a>

## boost::polygon::polygon_90_set_data::self_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 769 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::self_xor()
```

Границы Ctags · строки 769–776

```
770 Вызывает sort()
771 Если (dirty_)
772   Вызывает boolean_op::default_arg_workaround<boolean_op::UnaryCount>::applyBooleanOr(data_)
773   Записывает в dirty_ значение false
775 Возвращает *this
```

<a id="sym-1728400"></a>

## boost::polygon::polygon_90_set_data::self_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 778 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::self_intersect()
```

Границы Ctags · строки 778–787

```
779 Вызывает sort()
780 Если (dirty_)
781   Объявляет — interval_data<coordinate_type> ivl((std::numeric_limits<coordinate_type>::min)(), (std::numeric_limits<coordinate_type>::max)());
782   Объявляет — rectangle_data<coordinate_type> rect(ivl, ivl);
783   Вызывает insert(rect, true)
784   Вызывает clean()
786 Возвращает *this
```

<a id="sym-1728401"></a>

## boost::polygon::polygon_90_set_data::interact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 789 · function

```
polygon_90_set_data & boost::polygon::polygon_90_set_data::interact(const polygon_90_set_data & that)
```

Границы Ctags · строки 789–810

```
790 Операция — typedef coordinate_type Unit;
791 Если (that.dirty_)
791   Вызывает that.clean()
792 Объявляет — typename touch_90_operation<Unit>::TouchSetData tsd;
793 Вызывает touch_90_operation<Unit>::populateTouchSetData(tsd, that.data_, 0)
794 Объявляет — std::vector<polygon_90_data<Unit> > polys;
795 Вызывает get(polys)
796 Объявляет — std::vector<std::set<int> > graph(polys.size()+1, std::set<int>());
797 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
798   Объявляет — polygon_90_set_data<Unit> psTmp(that.orient_);
799   Вызывает psTmp.insert(polys[i])
800   Вызывает psTmp.clean()
801   Вызывает touch_90_operation<Unit>::populateTouchSetData(tsd, psTmp.data_, i+1)
803 Вызывает touch_90_operation<Unit>::performTouch(graph, tsd)
804 Вызывает clear()
805 Цикл — for(std::set<int>::iterator itr = graph[0].begin(); itr != graph[0].end(); ++itr)
806   Вызывает insert(polys[(*itr)-1])
808 Записывает в dirty_ значение false
809 Возвращает *this
```

<a id="sym-1728402"></a>

## boost::polygon::polygon_90_set_data::applyBooleanBinaryOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 814 · function

```
void boost::polygon::polygon_90_set_data::applyBooleanBinaryOp(iterator_type_1 itr1,iterator_type_1 itr1_end,iterator_type_2 itr2,iterator_type_2 itr2_end,T2 defaultCount)
```

AST · строки 814–819

```
817 Вызывает data_.clear()
818 Вызывает boolean_op::applyBooleanBinaryOp(data_, itr1, itr1_end, itr2, itr2_end, defaultCount)
```

<a id="sym-1728403"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 830 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,rectangle_concept) const
```

AST · строки 830–833

```
831 Вызывает clean()
832 Вызывает form_rectangles(output, data_.begin(), data_.end(), orient_, rectangle_concept())
```

<a id="sym-1728404"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 835 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_90_concept tag) const
```

Передаёт управление get_fracture с аргументами output, true, tag. Сам вызов записан как отдельная инструкция.

AST · строки 835–837

```
836 Вызывает get_fracture(output, true, tag)
```

<a id="sym-1728405"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 840 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_90_concept tag,size_t vthreshold) const
```

Передаёт управление get_fracture с аргументами output, true, tag, vthreshold. Сам вызов записан как отдельная инструкция.

AST · строки 840–843

```
842 Вызывает get_fracture(output, true, tag, vthreshold)
```

<a id="sym-1728406"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 846 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_90_with_holes_concept tag) const
```

Передаёт управление get_fracture с аргументами output, false, tag. Сам вызов записан как отдельная инструкция.

AST · строки 846–848

```
847 Вызывает get_fracture(output, false, tag)
```

<a id="sym-1728407"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 851 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_90_with_holes_concept tag,size_t vthreshold) const
```

Передаёт управление get_fracture с аргументами output, false, tag, vthreshold. Сам вызов записан как отдельная инструкция.

AST · строки 851–854

```
853 Вызывает get_fracture(output, false, tag, vthreshold)
```

<a id="sym-1728408"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 858 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_45_concept tag) const
```

Передаёт управление get_fracture с аргументами output, true, tag. Сам вызов записан как отдельная инструкция.

AST · строки 858–860

```
859 Вызывает get_fracture(output, true, tag)
```

<a id="sym-1728409"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 862 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_45_with_holes_concept tag) const
```

Передаёт управление get_fracture с аргументами output, false, tag. Сам вызов записан как отдельная инструкция.

AST · строки 862–864

```
863 Вызывает get_fracture(output, false, tag)
```

<a id="sym-1728410"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 866 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_concept tag) const
```

Передаёт управление get_fracture с аргументами output, true, tag. Сам вызов записан как отдельная инструкция.

AST · строки 866–868

```
867 Вызывает get_fracture(output, true, tag)
```

<a id="sym-1728411"></a>

## boost::polygon::polygon_90_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 870 · function

```
void boost::polygon::polygon_90_set_data::get_dispatch(output_container & output,polygon_with_holes_concept tag) const
```

Передаёт управление get_fracture с аргументами output, false, tag. Сам вызов записан как отдельная инструкция.

AST · строки 870–872

```
871 Вызывает get_fracture(output, false, tag)
```

<a id="sym-1728412"></a>

## boost::polygon::polygon_90_set_data::get_fracture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 874 · function

```
void boost::polygon::polygon_90_set_data::get_fracture(output_container & container,bool fracture_holes,concept_type tag) const
```

AST · строки 874–877

```
875 Вызывает clean()
876 Вызывает ::boost::polygon::get_polygons(container, data_.begin(), data_.end(), orient_, fracture_holes, tag)
```

<a id="sym-1728413"></a>

## boost::polygon::polygon_90_set_data::get_fracture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 880 · function

```
void boost::polygon::polygon_90_set_data::get_fracture(output_container & container,bool fracture_holes,concept_type tag,size_t vthreshold) const
```

AST · строки 880–884

```
882 Вызывает clean()
883 Вызывает ::boost::polygon::get_polygons(container, data_.begin(), data_.end(), orient_, fracture_holes, tag, vthreshold)
```

<a id="sym-1728414"></a>

## boost::polygon::polygon_90_set_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 889 · function

```
polygon_90_set_data<coordinate_type> & boost::polygon::polygon_90_set_data::resize(coordinate_type west,coordinate_type east,coordinate_type south,coordinate_type north)
```

AST · строки 889–917

```
893 Вызывает move(-west, -south)
894 Объявляет — coordinate_type e_total = west + east;
895 Объявляет — coordinate_type n_total = south + north;
896 Если ((e_total < 0) ^ (n_total < 0))
898   Если (e_total < 0)
899     Вызывает shrink(0, -e_total, 0, 0)
900     Если (n_total != 0)
901       Возвращает bloat(0, 0, 0, n_total)
902     Иначе
903       Возвращает (*this)
904   Иначе
905     Вызывает shrink(0, 0, 0, -n_total)
906     Если (e_total != 0)
907       Возвращает bloat(0, e_total, 0, 0)
908     Иначе
909       Возвращает (*this)
911 Иначе
912   Если (e_total < 0)
913     Возвращает shrink(0, -e_total, 0, -n_total)
915   Возвращает bloat(0, e_total, 0, n_total)
```

<a id="sym-1728415"></a>

## boost::polygon::property_merge_90::property_merge_90

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 924 · function

```
boost::polygon::property_merge_90::property_merge_90()
```

AST · строки 924–924

```
924 Инициализирует — : pmd_()
924 Пустое тело функции.
```

<a id="sym-1728416"></a>

## boost::polygon::property_merge_90::property_merge_90

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 925 · function

```
boost::polygon::property_merge_90::property_merge_90(const property_merge_90 & that)
```

AST · строки 925–925

```
925 Инициализирует — : pmd_(that.pmd_)
925 Пустое тело функции.
```

<a id="sym-1728417"></a>

## boost::polygon::property_merge_90::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 926 · function

```
property_merge_90 & boost::polygon::property_merge_90::operator =(const property_merge_90 & that)
```

Границы Ctags · строки 926–926

```
926 Записывает в pmd_ значение that.pmd_
926 Возвращает *this
```

<a id="sym-1728418"></a>

## boost::polygon::property_merge_90::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 927 · function

```
void boost::polygon::property_merge_90::insert(const polygon_90_set_data<coordinate_type> & ps,const property_type & property)
```

AST · строки 927–930

```
928 Вызывает merge_scanline<coordinate_type, property_type, polygon_90_set_data<coordinate_type> >:: populate_property_merge_data(pmd_, ps.begin(), ps.end(), property, ps.orient())
```

<a id="sym-1728419"></a>

## boost::polygon::property_merge_90::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 932 · function

```
void boost::polygon::property_merge_90::insert(const GeoObjT & geoObj,const property_type & property)
```

AST · строки 932–936

```
933 Объявляет — polygon_90_set_data<coordinate_type> ps;
934 Вызывает ps.insert(geoObj)
935 Вызывает insert(ps, property)
```

<a id="sym-1728420"></a>

## boost::polygon::property_merge_90::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 942 · function

```
void boost::polygon::property_merge_90::merge(ResultType & result)
```

AST · строки 942–945

```
943 Объявляет — merge_scanline<coordinate_type, property_type, polygon_90_set_data<coordinate_type>, typename ResultType::key_type> ms;
944 Вызывает ms.perform_merge(result, pmd_)
```

<a id="sym-1728421"></a>

## boost::polygon::connectivity_extraction_90::connectivity_extraction_90

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 957 · function

```
boost::polygon::connectivity_extraction_90::connectivity_extraction_90()
```

AST · строки 957–957

```
957 Инициализирует — : tsd_(), nodeCount_(0)
957 Пустое тело функции.
```

<a id="sym-1728422"></a>

## boost::polygon::connectivity_extraction_90::connectivity_extraction_90

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 958 · function

```
boost::polygon::connectivity_extraction_90::connectivity_extraction_90(const connectivity_extraction_90 & that)
```

AST · строки 958–959

```
958 Инициализирует — : tsd_(that.tsd_), nodeCount_(that.nodeCount_)
959 Пустое тело функции.
```

<a id="sym-1728423"></a>

## boost::polygon::connectivity_extraction_90::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 960 · function

```
connectivity_extraction_90 & boost::polygon::connectivity_extraction_90::operator =(const connectivity_extraction_90 & that)
```

Границы Ctags · строки 960–964

```
961 Записывает в tsd_ значение that.tsd_
962 Записывает в nodeCount_ значение that.nodeCount_
963 Возвращает *this
```

<a id="sym-1728424"></a>

## boost::polygon::connectivity_extraction_90::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 967 · function

```
unsigned int boost::polygon::connectivity_extraction_90::insert(const polygon_90_set_data<coordinate_type> & ps)
```

AST · строки 967–971

```
968 Вызывает ps.clean()
969 Вызывает touch_90_operation<coordinate_type>::populateTouchSetData(tsd_, ps.begin(), ps.end(), nodeCount_)
970 Возвращает nodeCount_++
```

<a id="sym-1728425"></a>

## boost::polygon::connectivity_extraction_90::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 973 · function

```
unsigned int boost::polygon::connectivity_extraction_90::insert(const GeoObjT & geoObj)
```

AST · строки 973–977

```
974 Объявляет — polygon_90_set_data<coordinate_type> ps;
975 Вызывает ps.insert(geoObj)
976 Возвращает insert(ps)
```

<a id="sym-1728426"></a>

## boost::polygon::connectivity_extraction_90::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_data.hpp, строка 983 · function

```
void boost::polygon::connectivity_extraction_90::extract(GraphT & graph)
```

AST · строки 983–985

```
984 Вызывает touch_90_operation<coordinate_type>::performTouch(graph, tsd_)
```

<a id="sym-1728427"></a>

## boost::polygon::get_iterator_type_2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 75 · function

```
type boost::polygon::get_iterator_type_2::begin(const T & t)
```

Применяет унарный оператор & к t и возвращает результат.

AST · строки 75–75

```
75 Возвращает &t
```

<a id="sym-1728428"></a>

## boost::polygon::get_iterator_type_2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 76 · function

```
type boost::polygon::get_iterator_type_2::end(const T & t)
```

AST · строки 76–76

```
76 Объявляет — const T* tp = &t;
76 Операция — ++tp
76 Возвращает tp
```

<a id="sym-1728429"></a>

## boost::polygon::get_iterator_type::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 82 · function

```
type boost::polygon::get_iterator_type::begin(const T & t)
```

Возвращает результат indirect_type::begin с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает indirect_type::begin(t)
```

<a id="sym-1728430"></a>

## boost::polygon::get_iterator_type::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 83 · function

```
type boost::polygon::get_iterator_type::end(const T & t)
```

Возвращает результат indirect_type::end с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает indirect_type::end(t)
```

<a id="sym-1728431"></a>

## boost::polygon::get_iterator_type_2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 88 · function

```
type boost::polygon::get_iterator_type_2::begin(const T & t)
```

Возвращает результат t.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает t.begin()
```

<a id="sym-1728432"></a>

## boost::polygon::get_iterator_type_2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 89 · function

```
type boost::polygon::get_iterator_type_2::end(const T & t)
```

Возвращает результат t.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает t.end()
```

<a id="sym-1728433"></a>

## boost::polygon::polygon_90_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 142 · function

```
iterator_type boost::polygon::polygon_90_set_traits::begin(const T & polygon_set)
```

Возвращает результат indirection_type::begin с аргументами polygon_set. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает indirection_type::begin(polygon_set)
```

<a id="sym-1728434"></a>

## boost::polygon::polygon_90_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 146 · function

```
iterator_type boost::polygon::polygon_90_set_traits::end(const T & polygon_set)
```

Возвращает результат indirection_type::end с аргументами polygon_set. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает indirection_type::end(polygon_set)
```

<a id="sym-1728435"></a>

## boost::polygon::polygon_90_set_traits::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 150 · function

```
orientation_2d boost::polygon::polygon_90_set_traits::orient(const T &)
```

AST · строки 150–150

```
150 Возвращает HORIZONTAL
```

<a id="sym-1728436"></a>

## boost::polygon::polygon_90_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 152 · function

```
bool boost::polygon::polygon_90_set_traits::clean(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-1728437"></a>

## boost::polygon::polygon_90_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 154 · function

```
bool boost::polygon::polygon_90_set_traits::sorted(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–154

```
154 Возвращает false
```

<a id="sym-1728438"></a>

## boost::polygon::get_90_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 253 · function

```
void boost::polygon::get_90_dispatch(output_container_type & output,const pst & ps,orientation_2d orient,rectangle_concept)
```

AST · строки 253–256

```
255 Вызывает form_rectangles(output, ps.begin(), ps.end(), orient, rectangle_concept())
```

<a id="sym-1728439"></a>

## boost::polygon::get_90_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 259 · function

```
void boost::polygon::get_90_dispatch(output_container_type & output,const pst & ps,orientation_2d orient,polygon_90_concept tag)
```

AST · строки 259–262

```
261 Вызывает get_polygons(output, ps.begin(), ps.end(), orient, true, tag)
```

<a id="sym-1728440"></a>

## boost::polygon::get_90_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 265 · function

```
void boost::polygon::get_90_dispatch(output_container_type & output,const pst & ps,orientation_2d orient,polygon_90_with_holes_concept tag)
```

AST · строки 265–268

```
267 Вызывает get_polygons(output, ps.begin(), ps.end(), orient, false, tag)
```

<a id="sym-1728441"></a>

## boost::polygon::polygon_90_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 278 · function

```
void boost::polygon::polygon_90_set_mutable_traits::set(std::list<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end,orientation_2d orient)
```

AST · строки 278–285

```
279 Вызывает polygon_set.clear()
280 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<std::list<T> >::coordinate_type> ps(orient);
281 Вызывает ps.reserve(std::distance(input_begin, input_end))
282 Вызывает ps.insert(input_begin, input_end, orient)
283 Вызывает ps.clean()
284 Вызывает get_90_dispatch(polygon_set, ps, orient, concept_type())
```

<a id="sym-1728442"></a>

## boost::polygon::polygon_90_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 291 · function

```
void boost::polygon::polygon_90_set_mutable_traits::set(std::vector<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end,orientation_2d orient)
```

AST · строки 291–300

```
292 Вызывает polygon_set.clear()
293 Объявляет — size_t num_ele = std::distance(input_begin, input_end);
294 Вызывает polygon_set.reserve(num_ele)
295 Объявляет — polygon_90_set_data<typename polygon_90_set_traits<std::list<T> >::coordinate_type> ps(orient);
296 Вызывает ps.reserve(num_ele)
297 Вызывает ps.insert(input_begin, input_end, orient)
298 Вызывает ps.clean()
299 Вызывает get_90_dispatch(polygon_set, ps, orient, concept_type())
```

<a id="sym-1728443"></a>

## boost::polygon::polygon_90_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 307 · function

```
void boost::polygon::polygon_90_set_mutable_traits::set(polygon_90_set_data<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end,orientation_2d orient)
```

AST · строки 307–313

```
310 Вызывает polygon_set.clear()
311 Вызывает polygon_set.reserve(std::distance(input_begin, input_end))
312 Вызывает polygon_set.insert(input_begin, input_end, orient)
```

<a id="sym-1728444"></a>

## boost::polygon::polygon_90_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 323 · function

```
iterator_type boost::polygon::polygon_90_set_traits::begin(const polygon_90_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–325

```
324 Возвращает polygon_set.begin()
```

<a id="sym-1728445"></a>

## boost::polygon::polygon_90_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 327 · function

```
iterator_type boost::polygon::polygon_90_set_traits::end(const polygon_90_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–329

```
328 Возвращает polygon_set.end()
```

<a id="sym-1728446"></a>

## boost::polygon::polygon_90_set_traits::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 331 · function

```
orientation_2d boost::polygon::polygon_90_set_traits::orient(const polygon_90_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.orient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает polygon_set.orient()
```

<a id="sym-1728447"></a>

## boost::polygon::polygon_90_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 333 · function

```
bool boost::polygon::polygon_90_set_traits::clean(const polygon_90_set_data<T> & polygon_set)
```

AST · строки 333–333

```
333 Вызывает polygon_set.clean()
333 Возвращает true
```

<a id="sym-1728448"></a>

## boost::polygon::polygon_90_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_set_traits.hpp, строка 335 · function

```
bool boost::polygon::polygon_90_set_traits::sorted(const polygon_90_set_data<T> & polygon_set)
```

AST · строки 335–335

```
335 Вызывает polygon_set.sort()
335 Возвращает true
```

<a id="sym-1728449"></a>

## boost::polygon::polygon_90_with_holes_data::polygon_90_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 27 · function

```
boost::polygon::polygon_90_with_holes_data::polygon_90_with_holes_data()
```

AST · строки 27–27

```
27 Инициализирует — : self_(), holes_()
27 Пустое тело функции.
```

<a id="sym-1728450"></a>

## boost::polygon::polygon_90_with_holes_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 32 · function

```
polygon_90_with_holes_data & boost::polygon::polygon_90_with_holes_data::set(iT input_begin,iT input_end)
```

Границы Ctags · строки 32–35

```
33 Вызывает self_.set(input_begin, input_end)
34 Возвращает *this
```

<a id="sym-1728451"></a>

## boost::polygon::polygon_90_with_holes_data::set_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 40 · function

```
polygon_90_with_holes_data & boost::polygon::polygon_90_with_holes_data::set_compact(iT input_begin,iT input_end)
```

Границы Ctags · строки 40–43

```
41 Вызывает self_.set_compact(input_begin, input_end)
42 Возвращает *this
```

<a id="sym-1728452"></a>

## boost::polygon::polygon_90_with_holes_data::set_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 48 · function

```
polygon_90_with_holes_data & boost::polygon::polygon_90_with_holes_data::set_holes(iT input_begin,iT input_end)
```

Границы Ctags · строки 48–55

```
49 Вызывает holes_.clear()
50 Цикл — for( ; input_begin != input_end; ++ input_begin)
51   Вызывает holes_.push_back(hole_type())
52   Вызывает holes_.back().set_compact((*input_begin).begin_compact(), (*input_begin).end_compact())
54 Возвращает *this
```

<a id="sym-1728453"></a>

## boost::polygon::polygon_90_with_holes_data::polygon_90_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 58 · function

```
boost::polygon::polygon_90_with_holes_data::polygon_90_with_holes_data(const polygon_90_with_holes_data & that)
```

AST · строки 58–59

```
58 Инициализирует — : self_(that.self_), holes_(that.holes_)
59 Пустое тело функции.
```

<a id="sym-1728454"></a>

## boost::polygon::polygon_90_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 62 · function

```
polygon_90_with_holes_data & boost::polygon::polygon_90_with_holes_data::operator =(const polygon_90_with_holes_data & that)
```

Границы Ctags · строки 62–66

```
63 Записывает в self_ значение that.self_
64 Записывает в holes_ значение that.holes_
65 Возвращает *this
```

<a id="sym-1728455"></a>

## boost::polygon::polygon_90_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 69 · prototype

```
polygon_90_with_holes_data & boost::polygon::polygon_90_with_holes_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728456"></a>

## boost::polygon::polygon_90_with_holes_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 72 · function

```
const iterator_type boost::polygon::polygon_90_with_holes_data::begin() const
```

Возвращает результат self_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает self_.begin()
```

<a id="sym-1728457"></a>

## boost::polygon::polygon_90_with_holes_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 77 · function

```
const iterator_type boost::polygon::polygon_90_with_holes_data::end() const
```

Возвращает результат self_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает self_.end()
```

<a id="sym-1728458"></a>

## boost::polygon::polygon_90_with_holes_data::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 82 · function

```
const compact_iterator_type boost::polygon::polygon_90_with_holes_data::begin_compact() const
```

Возвращает результат self_.begin_compact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает self_.begin_compact()
```

<a id="sym-1728459"></a>

## boost::polygon::polygon_90_with_holes_data::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 87 · function

```
const compact_iterator_type boost::polygon::polygon_90_with_holes_data::end_compact() const
```

Возвращает результат self_.end_compact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает self_.end_compact()
```

<a id="sym-1728460"></a>

## boost::polygon::polygon_90_with_holes_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 91 · function

```
std::size_t boost::polygon::polygon_90_with_holes_data::size() const
```

Возвращает результат self_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает self_.size()
```

<a id="sym-1728461"></a>

## boost::polygon::polygon_90_with_holes_data::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 96 · function

```
const iterator_holes_type boost::polygon::polygon_90_with_holes_data::begin_holes() const
```

Возвращает результат holes_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает holes_.begin()
```

<a id="sym-1728462"></a>

## boost::polygon::polygon_90_with_holes_data::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 101 · function

```
const iterator_holes_type boost::polygon::polygon_90_with_holes_data::end_holes() const
```

Возвращает результат holes_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает holes_.end()
```

<a id="sym-1728463"></a>

## boost::polygon::polygon_90_with_holes_data::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_90_with_holes_data.hpp, строка 105 · function

```
std::size_t boost::polygon::polygon_90_with_holes_data::size_holes() const
```

Возвращает результат holes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает holes_.size()
```

<a id="sym-1728464"></a>

## boost::polygon::polygon_data::polygon_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 21 · function

```
boost::polygon::polygon_data::polygon_data()
```

AST · строки 21–21

```
21 Инициализирует — : coords_()
21 Пустое тело функции.
```

<a id="sym-1728465"></a>

## boost::polygon::polygon_data::polygon_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 24 · function

```
boost::polygon::polygon_data::polygon_data(iT input_begin,iT input_end)
```

AST · строки 24–24

```
24 Инициализирует — : coords_(input_begin, input_end)
24 Пустое тело функции.
```

<a id="sym-1728466"></a>

## boost::polygon::polygon_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 27 · function

```
polygon_data & boost::polygon::polygon_data::set(iT input_begin,iT input_end)
```

Границы Ctags · строки 27–31

```
28 Вызывает coords_.clear()
29 Вызывает coords_.insert(coords_.end(), input_begin, input_end)
30 Возвращает *this
```

<a id="sym-1728467"></a>

## boost::polygon::polygon_data::polygon_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 34 · function

```
boost::polygon::polygon_data::polygon_data(const polygon_data & that)
```

AST · строки 34–34

```
34 Инициализирует — : coords_(that.coords_)
34 Пустое тело функции.
```

<a id="sym-1728468"></a>

## boost::polygon::polygon_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 37 · function

```
polygon_data & boost::polygon::polygon_data::operator =(const polygon_data & that)
```

Границы Ctags · строки 37–40

```
38 Записывает в coords_ значение that.coords_
39 Возвращает *this
```

<a id="sym-1728469"></a>

## boost::polygon::polygon_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 43 · prototype

```
polygon_data & boost::polygon::polygon_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728470"></a>

## boost::polygon::polygon_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 45 · function

```
bool boost::polygon::polygon_data::operator ==(const polygon_data & that) const
```

AST · строки 45–51

```
46 Если (coords_.size() != that.coords_.size())
46   Возвращает false
47 Цикл — for(std::size_t i = 0; i < coords_.size(); ++i)
48   Если (coords_[i] != that.coords_[i])
48     Возвращает false
50 Возвращает true
```

<a id="sym-1728471"></a>

## boost::polygon::polygon_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 53 · function

```
bool boost::polygon::polygon_data::operator !=(const polygon_data & that) const
```

AST · строки 53–53

```
53 Возвращает !((*this) == that)
```

<a id="sym-1728472"></a>

## boost::polygon::polygon_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 56 · function

```
iterator_type boost::polygon::polygon_data::begin() const
```

Возвращает результат coords_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает coords_.begin()
```

<a id="sym-1728473"></a>

## boost::polygon::polygon_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 59 · function

```
iterator_type boost::polygon::polygon_data::end() const
```

Возвращает результат coords_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает coords_.end()
```

<a id="sym-1728474"></a>

## boost::polygon::polygon_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_data.hpp, строка 61 · function

```
std::size_t boost::polygon::polygon_data::size() const
```

Возвращает результат coords_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает coords_.size()
```

<a id="sym-1728475"></a>

## boost::polygon::begin_polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 27 · function

```
enable_if<typename is_any_polygon_set_type<polygon_set_type>::type,typename polygon_set_traits<polygon_set_type>::iterator_type>::type boost::polygon::begin_polygon_set_data(const polygon_set_type & polygon_set)
```

AST · строки 27–29

```
28 Возвращает polygon_set_traits<polygon_set_type>::begin(polygon_set)
```

<a id="sym-1728476"></a>

## boost::polygon::end_polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 34 · function

```
enable_if<typename is_any_polygon_set_type<polygon_set_type>::type,typename polygon_set_traits<polygon_set_type>::iterator_type>::type boost::polygon::end_polygon_set_data(const polygon_set_type & polygon_set)
```

AST · строки 34–36

```
35 Возвращает polygon_set_traits<polygon_set_type>::end(polygon_set)
```

<a id="sym-1728477"></a>

## boost::polygon::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 41 · function

```
enable_if<typename is_polygon_set_type<polygon_set_type>::type,bool>::type boost::polygon::clean(const polygon_set_type & polygon_set)
```

AST · строки 41–43

```
42 Возвращает polygon_set_traits<polygon_set_type>::clean(polygon_set)
```

<a id="sym-1728478"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 51 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_set_type<polygon_set_type_1>::type,typename is_any_polygon_set_type<polygon_set_type_2>::type>::type,polygon_set_type_1>::type & boost::polygon::assign(polygon_set_type_1 & lvalue,const polygon_set_type_2 & rvalue)
```

AST · строки 51–61

```
52 Если (clean(rvalue))
53   Вызывает polygon_set_mutable_traits<polygon_set_type_1>::set(lvalue, begin_polygon_set_data(rvalue), end_polygon_set_data(rvalue))
54 Иначе
55   Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type_2>::coordinate_type> ps;
56   Вызывает ps.insert(begin_polygon_set_data(rvalue), end_polygon_set_data(rvalue))
57   Вызывает ps.clean()
58   Вызывает polygon_set_mutable_traits<polygon_set_type_1>::set(lvalue, ps.begin(), ps.end())
60 Возвращает lvalue
```

<a id="sym-1728479"></a>

## boost::polygon::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 67 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,void>::type boost::polygon::get_trapezoids(output_container_type & output,const polygon_set_type & polygon_set)
```

AST · строки 67–71

```
68 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type>::coordinate_type> ps;
69 Вызывает assign(ps, polygon_set)
70 Вызывает ps.get_trapezoids(output)
```

<a id="sym-1728480"></a>

## boost::polygon::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 77 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,void>::type boost::polygon::get_trapezoids(output_container_type & output,const polygon_set_type & polygon_set,orientation_2d orient)
```

AST · строки 77–82

```
79 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type>::coordinate_type> ps;
80 Вызывает assign(ps, polygon_set)
81 Вызывает ps.get_trapezoids(output, orient)
```

<a id="sym-1728481"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 91 · function

```
boost::polygon::equivalence(const polygon_set_type_1 & lvalue,const polygon_set_type_2 & rvalue)
```

AST · строки 91–98

```
93 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type_1>::coordinate_type> ps1;
94 Вызывает assign(ps1, lvalue)
95 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type_2>::coordinate_type> ps2;
96 Вызывает assign(ps2, rvalue)
97 Возвращает ps1 == ps2
```

<a id="sym-1728482"></a>

## boost::polygon::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 104 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,void>::type boost::polygon::clear(polygon_set_type & polygon_set)
```

AST · строки 104–107

```
105 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type>::coordinate_type> ps;
106 Вызывает assign(polygon_set, ps)
```

<a id="sym-1728483"></a>

## boost::polygon::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 113 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,bool>::type boost::polygon::empty(const polygon_set_type & polygon_set)
```

AST · строки 113–119

```
114 Если (clean(polygon_set))
114   Возвращает begin_polygon_set_data(polygon_set) == end_polygon_set_data(polygon_set)
115 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type>::coordinate_type> ps;
116 Вызывает assign(ps, polygon_set)
117 Вызывает ps.clean()
118 Возвращает ps.empty()
```

<a id="sym-1728484"></a>

## boost::polygon::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 127 · function

```
boost::polygon::extents(rectangle_type & extents_rectangle,const polygon_set_type & polygon_set)
```

AST · строки 127–133

```
129 Вызывает clean(polygon_set)
130 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type>::coordinate_type> ps;
131 Вызывает assign(ps, polygon_set)
132 Возвращает ps.extents(extents_rectangle)
```

<a id="sym-1728485"></a>

## boost::polygon::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 139 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::area_type>::type boost::polygon::area(const polygon_set_type & polygon_set)
```

AST · строки 139–150

```
140 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
141 Операция — typedef polygon_with_holes_data<Unit> p_type;
142 Операция — typedef typename coordinate_traits<Unit>::area_type area_type;
143 Объявляет — std::vector<p_type> polys;
144 Вызывает assign(polys, polygon_set)
145 Объявляет — area_type retval = (area_type)0;
146 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
147   Обновляет retval операцией += с area(polys[i])
149 Возвращает retval
```

<a id="sym-1728486"></a>

## boost::polygon::simplify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 155 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,std::size_t>::type boost::polygon::simplify(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::coordinate_distance threshold)
```

AST · строки 155–174

```
158 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
159 Операция — typedef polygon_with_holes_data<Unit> p_type;
160 Объявляет — std::vector<p_type> polys;
161 Вызывает assign(polys, polygon_set)
162 Объявляет — std::size_t retval = 0;
163 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
164   Обновляет retval операцией += с detail::simplify_detail::simplify(polys[i].self_.coords_, polys[i].self_.coords_, threshold)
166   Цикл — for(typename std::list<polygon_data<Unit> >::iterator itrh = polys[i].holes_.begin(); itrh != (polys[i].holes_.end()); ++itrh)
168     Обновляет retval операцией += с detail::simplify_detail::simplify((*itrh).coords_, (*itrh).coords_, threshold)
172 Вызывает assign(polygon_set, polys)
173 Возвращает retval
```

<a id="sym-1728487"></a>

## boost::polygon::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 179 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::resize(polygon_set_type & polygon_set,coord_type resizing,bool corner_fill_arcs=false,int num_circle_segments=0)
```

AST · строки 179–187

```
180 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
181 Вызывает clean(polygon_set)
182 Объявляет — polygon_set_data<Unit> ps;
183 Вызывает assign(ps, polygon_set)
184 Вызывает ps.resize(resizing, corner_fill_arcs,num_circle_segments)
185 Вызывает assign(polygon_set, ps)
186 Возвращает polygon_set
```

<a id="sym-1728488"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 192 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::bloat(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type bloating)
```

Возвращает результат resize с аргументами polygon_set, bloating. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает resize(polygon_set, bloating)
```

<a id="sym-1728489"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 200 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::shrink(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type shrinking)
```

AST · строки 200–203

```
202 Возвращает resize(polygon_set, -(typename polygon_set_traits<polygon_set_type>::coordinate_type)shrinking)
```

<a id="sym-1728490"></a>

## boost::polygon::interact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 212 · function

```
boost::polygon::interact(polygon_set_type_1 & polygon_set_1,const polygon_set_type_2 & polygon_set_2)
```

AST · строки 212–220

```
213 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type_1>::coordinate_type> ps1;
214 Вызывает assign(ps1, polygon_set_1)
215 Объявляет — polygon_set_data<typename polygon_set_traits<polygon_set_type_2>::coordinate_type> ps2;
216 Вызывает assign(ps2, polygon_set_2)
217 Вызывает ps1.interact(ps2)
218 Вызывает assign(polygon_set_1, ps1)
219 Возвращает polygon_set_1
```

<a id="sym-1728491"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 225 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale_up(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 225–234

```
227 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
228 Вызывает clean(polygon_set)
229 Объявляет — polygon_set_data<Unit> ps;
230 Вызывает assign(ps, polygon_set)
231 Вызывает ps.scale_up(factor)
232 Вызывает assign(polygon_set, ps)
233 Возвращает polygon_set
```

<a id="sym-1728492"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 239 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::scale_down(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 239–248

```
241 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
242 Вызывает clean(polygon_set)
243 Объявляет — polygon_set_data<Unit> ps;
244 Вызывает assign(ps, polygon_set)
245 Вызывает ps.scale_down(factor)
246 Вызывает assign(polygon_set, ps)
247 Возвращает polygon_set
```

<a id="sym-1728493"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 254 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::transform(polygon_set_type & polygon_set,const transformation_type & transformation)
```

AST · строки 254–263

```
256 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
257 Вызывает clean(polygon_set)
258 Объявляет — polygon_set_data<Unit> ps;
259 Вызывает assign(ps, polygon_set)
260 Вызывает ps.transform(transformation)
261 Вызывает assign(polygon_set, ps)
262 Возвращает polygon_set
```

<a id="sym-1728494"></a>

## boost::polygon::keep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 269 · function

```
enable_if<typename is_mutable_polygon_set_type<polygon_set_type>::type,polygon_set_type>::type & boost::polygon::keep(polygon_set_type & polygon_set,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::area_type min_area,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::area_type max_area,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_width,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_width,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type min_height,typename coordinate_traits<typename polygon_set_traits<polygon_set_type>::coordinate_type>::unsigned_area_type max_height)
```

AST · строки 269–300

```
276 Операция — typedef typename polygon_set_traits<polygon_set_type>::coordinate_type Unit;
277 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type uat;
278 Объявляет — std::list<polygon_with_holes_data<Unit> > polys;
279 Вызывает assign(polys, polygon_set)
280 Объявляет — typename std::list<polygon_with_holes_data<Unit> >::iterator itr_nxt;
281 Цикл — for(typename std::list<polygon_with_holes_data<Unit> >::iterator itr = polys.begin(); itr != polys.end(); itr = itr_nxt)
282   Записывает в itr_nxt значение itr
283   Операция — ++itr_nxt
284   Объявляет — rectangle_data<Unit> bbox;
285   Вызывает extents(bbox, *itr)
286   Объявляет — uat pwidth = delta(bbox, HORIZONTAL);
287   Если (pwidth > min_width && pwidth <= max_width)
288     Объявляет — uat pheight = delta(bbox, VERTICAL);
289     Если (pheight > min_height && pheight <= max_height)
290       Объявляет — typename coordinate_traits<Unit>::area_type parea = area(*itr);
291       Если (parea <= max_area && parea >= min_area)
292         Переходит к следующей итерации — continue;
296   Вызывает polys.erase(itr)
298 Вызывает assign(polygon_set, polys)
299 Возвращает polygon_set
```

<a id="sym-1728495"></a>

## boost::polygon::operators::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 311 · function

```
boost::polygon::operators::operator |(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 311–314

```
312 Возвращает polygon_set_view<geometry_type_1, geometry_type_2, 0> (lvalue, rvalue)
```

<a id="sym-1728496"></a>

## boost::polygon::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 324 · function

```
boost::polygon::operators::operator +(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 324–327

```
325 Возвращает polygon_set_view<geometry_type_1, geometry_type_2, 0> (lvalue, rvalue)
```

<a id="sym-1728497"></a>

## boost::polygon::operators::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 337 · function

```
boost::polygon::operators::operator *(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 337–340

```
338 Возвращает polygon_set_view<geometry_type_1, geometry_type_2, 1> (lvalue, rvalue)
```

<a id="sym-1728498"></a>

## boost::polygon::operators::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 350 · function

```
boost::polygon::operators::operator &(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 350–353

```
351 Возвращает polygon_set_view<geometry_type_1, geometry_type_2, 1> (lvalue, rvalue)
```

<a id="sym-1728499"></a>

## boost::polygon::operators::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 363 · function

```
boost::polygon::operators::operator ^(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 363–366

```
364 Возвращает polygon_set_view<geometry_type_1, geometry_type_2, 2> (lvalue, rvalue)
```

<a id="sym-1728500"></a>

## boost::polygon::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 376 · function

```
boost::polygon::operators::operator -(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 376–379

```
377 Возвращает polygon_set_view<geometry_type_1, geometry_type_2, 3> (lvalue, rvalue)
```

<a id="sym-1728501"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 387 · function

```
boost::polygon::operators::operator +=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 387–389

```
388 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, 0>(lvalue, rvalue)
```

<a id="sym-1728502"></a>

## boost::polygon::operators::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 397 · function

```
boost::polygon::operators::operator |=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 397–399

```
398 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, 0>(lvalue, rvalue)
```

<a id="sym-1728503"></a>

## boost::polygon::operators::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 407 · function

```
boost::polygon::operators::operator *=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 407–409

```
408 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, 1>(lvalue, rvalue)
```

<a id="sym-1728504"></a>

## boost::polygon::operators::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 418 · function

```
boost::polygon::operators::operator &=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 418–420

```
419 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, 1>(lvalue, rvalue)
```

<a id="sym-1728505"></a>

## boost::polygon::operators::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 428 · function

```
boost::polygon::operators::operator ^=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 428–430

```
429 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, 2>(lvalue, rvalue)
```

<a id="sym-1728506"></a>

## boost::polygon::operators::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 439 · function

```
boost::polygon::operators::operator -=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 439–441

```
440 Возвращает self_assignment_boolean_op<geometry_type_1, geometry_type_2, 3>(lvalue, rvalue)
```

<a id="sym-1728507"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 451 · function

```
boost::polygon::operators::operator +=(geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

Возвращает результат resize с аргументами lvalue, rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–453

```
452 Возвращает resize(lvalue, rvalue)
```

<a id="sym-1728508"></a>

## boost::polygon::operators::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 462 · function

```
boost::polygon::operators::operator -=(geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

Возвращает результат resize с аргументами lvalue, -rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–464

```
463 Возвращает resize(lvalue, -rvalue)
```

<a id="sym-1728509"></a>

## boost::polygon::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 473 · function

```
boost::polygon::operators::operator +(const geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

AST · строки 473–477

```
474 Объявляет — geometry_type_1 retval(lvalue);
475 Обновляет retval операцией += с rvalue
476 Возвращает retval
```

<a id="sym-1728510"></a>

## boost::polygon::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 486 · function

```
boost::polygon::operators::operator -(const geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

AST · строки 486–490

```
487 Объявляет — geometry_type_1 retval(lvalue);
488 Обновляет retval операцией -= с rvalue
489 Возвращает retval
```

<a id="sym-1728511"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 500 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 500–508

```
500 Инициализирует — : tp(), polys()
501 Объявляет — std::vector<polygon_with_holes_data<coordinate_type> > gpolys;
502 Вызывает assign(gpolys, obj)
503 Цикл — for(typename std::vector<polygon_with_holes_data<coordinate_type> >::iterator itr = gpolys.begin(); itr != gpolys.end(); ++itr)
505   Вызывает polys.push_back(polygon_45_with_holes_data<coordinate_type>())
506   Вызывает assign(polys.back(), view_as<polygon_45_with_holes_concept>(*itr))
```

<a id="sym-1728512"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 509 · function

```
boost::polygon::view_of::view_of(T & obj)
```

AST · строки 509–517

```
509 Инициализирует — : tp(&obj), polys()
510 Объявляет — std::vector<polygon_with_holes_data<coordinate_type> > gpolys;
511 Вызывает assign(gpolys, obj)
512 Цикл — for(typename std::vector<polygon_with_holes_data<coordinate_type> >::iterator itr = gpolys.begin(); itr != gpolys.end(); ++itr)
514   Вызывает polys.push_back(polygon_45_with_holes_data<coordinate_type>())
515   Вызывает assign(polys.back(), view_as<polygon_45_with_holes_concept>(*itr))
```

<a id="sym-1728513"></a>

## boost::polygon::view_of::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 522 · function

```
iterator_type boost::polygon::view_of::begin() const
```

Возвращает результат polys.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–524

```
523 Возвращает polys.begin()
```

<a id="sym-1728514"></a>

## boost::polygon::view_of::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 526 · function

```
iterator_type boost::polygon::view_of::end() const
```

Возвращает результат polys.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–528

```
527 Возвращает polys.end()
```

<a id="sym-1728515"></a>

## boost::polygon::view_of::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 530 · function

```
orientation_2d boost::polygon::view_of::orient() const
```

AST · строки 530–530

```
530 Возвращает HORIZONTAL
```

<a id="sym-1728516"></a>

## boost::polygon::view_of::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 532 · function

```
bool boost::polygon::view_of::clean() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 532–532

```
532 Возвращает false
```

<a id="sym-1728517"></a>

## boost::polygon::view_of::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 534 · function

```
bool boost::polygon::view_of::sorted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 534–534

```
534 Возвращает false
```

<a id="sym-1728518"></a>

## boost::polygon::view_of::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 536 · function

```
T & boost::polygon::view_of::get()
```

Границы Ctags · строки 536–536

```
536 Возвращает *tp
```

<a id="sym-1728519"></a>

## boost::polygon::polygon_45_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 545 · function

```
iterator_type boost::polygon::polygon_45_set_traits::begin(const view_of<polygon_45_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–547

```
546 Возвращает polygon_set.begin()
```

<a id="sym-1728520"></a>

## boost::polygon::polygon_45_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 549 · function

```
iterator_type boost::polygon::polygon_45_set_traits::end(const view_of<polygon_45_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–551

```
550 Возвращает polygon_set.end()
```

<a id="sym-1728521"></a>

## boost::polygon::polygon_45_set_traits::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 553 · function

```
orientation_2d boost::polygon::polygon_45_set_traits::orient(const view_of<polygon_45_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.orient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–554

```
554 Возвращает polygon_set.orient()
```

<a id="sym-1728522"></a>

## boost::polygon::polygon_45_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 556 · function

```
bool boost::polygon::polygon_45_set_traits::clean(const view_of<polygon_45_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.clean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–557

```
557 Возвращает polygon_set.clean()
```

<a id="sym-1728523"></a>

## boost::polygon::polygon_45_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 559 · function

```
bool boost::polygon::polygon_45_set_traits::sorted(const view_of<polygon_45_set_concept,T> & polygon_set)
```

Возвращает результат polygon_set.sorted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–560

```
560 Возвращает polygon_set.sorted()
```

<a id="sym-1728524"></a>

## boost::polygon::get_iterator_type_2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 576 · function

```
type boost::polygon::get_iterator_type_2::begin(const view_of<polygon_45_set_concept,T> & t)
```

Возвращает результат t.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–576

```
576 Возвращает t.begin()
```

<a id="sym-1728525"></a>

## boost::polygon::get_iterator_type_2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_concept.hpp, строка 577 · function

```
type boost::polygon::get_iterator_type_2::end(const view_of<polygon_45_set_concept,T> & t)
```

Возвращает результат t.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–577

```
577 Возвращает t.end()
```

<a id="sym-1728526"></a>

## boost::polygon::round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 22 · function

```
T boost::polygon::round_down(double val)
```

AST · строки 22–27

```
23 Объявляет — T rounded_val = (T)(val);
24 Если (val < (double)rounded_val)
25   Операция — --rounded_val
26 Возвращает rounded_val
```

<a id="sym-1728527"></a>

## boost::polygon::round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 29 · function

```
point_data<T> boost::polygon::round_down(point_data<double> v)
```

AST · строки 29–31

```
30 Возвращает point_data<T>(round_down<T>(v.x()),round_down<T>(v.y()))
```

<a id="sym-1728528"></a>

## boost::polygon::polygon_set_data::polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 50 · function

```
boost::polygon::polygon_set_data::polygon_set_data()
```

AST · строки 50–50

```
50 Инициализирует — : data_(), dirty_(false), unsorted_(false), is_45_(true)
50 Пустое тело функции.
```

<a id="sym-1728529"></a>

## boost::polygon::polygon_set_data::polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 54 · function

```
boost::polygon::polygon_set_data::polygon_set_data(iT input_begin,iT input_end)
```

AST · строки 54–56

```
54 Инициализирует — : data_(), dirty_(false), unsorted_(false), is_45_(true)
55 Цикл — for( ; input_begin != input_end; ++input_begin)
55   Вызывает insert(*input_begin)
```

<a id="sym-1728530"></a>

## boost::polygon::polygon_set_data::polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 59 · function

```
boost::polygon::polygon_set_data::polygon_set_data(const polygon_set_data & that)
```

AST · строки 59–60

```
59 Инициализирует — : data_(that.data_), dirty_(that.dirty_), unsorted_(that.unsorted_), is_45_(that.is_45_)
60 Пустое тело функции.
```

<a id="sym-1728531"></a>

## boost::polygon::polygon_set_data::polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 64 · prototype

```
boost::polygon::polygon_set_data::polygon_set_data(const polygon_set_view<ltype,rtype,op_type> & that)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727469)

Комментарий исходника

```
copy constructor
```

<a id="sym-1728532"></a>

## boost::polygon::polygon_set_data::~polygon_set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 67 · function

```
boost::polygon::polygon_set_data::~polygon_set_data()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1728533"></a>

## boost::polygon::polygon_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 70 · function

```
polygon_set_data & boost::polygon::polygon_set_data::operator =(const polygon_set_data & that)
```

Границы Ctags · строки 70–77

```
71 Если (this == &that)
71   Возвращает *this
72 Записывает в data_ значение that.data_
73 Записывает в dirty_ значение that.dirty_
74 Записывает в unsorted_ значение that.unsorted_
75 Записывает в is_45_ значение that.is_45_
76 Возвращает *this
```

<a id="sym-1728534"></a>

## boost::polygon::polygon_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 80 · function

```
polygon_set_data & boost::polygon::polygon_set_data::operator =(const polygon_set_view<ltype,rtype,op_type> & geometry)
```

Границы Ctags · строки 80–85

```
81 Записывает в (*this) значение geometry.value()
82 Записывает в dirty_ значение false
83 Записывает в unsorted_ значение false
84 Возвращает *this
```

<a id="sym-1728535"></a>

## boost::polygon::polygon_set_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 88 · function

```
polygon_set_data & boost::polygon::polygon_set_data::operator =(const geometry_object & geometry)
```

Границы Ctags · строки 88–92

```
89 Вызывает data_.clear()
90 Вызывает insert(geometry)
91 Возвращает *this
```

<a id="sym-1728536"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 96 · function

```
void boost::polygon::polygon_set_data::insert(iterator_type input_begin,iterator_type input_end,bool is_hole=false)
```

AST · строки 96–104

```
97 Если (input_begin == input_end || (!data_.empty() && &(*input_begin) == &(*(data_.begin()))))
97   Завершает вызов без значения
98 Записывает в dirty_ значение true
99 Записывает в unsorted_ значение true
100 Цикл с условием — while(input_begin != input_end)
101   Вызывает insert(*input_begin, is_hole)
102   Операция — ++input_begin
```

<a id="sym-1728537"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 108 · function

```
void boost::polygon::polygon_set_data::insert(iT input_begin,iT input_end,bool is_hole=false)
```

AST · строки 108–113

```
109 Если (input_begin == input_end)
109   Завершает вызов без значения
110 Цикл — for(; input_begin != input_end; ++input_begin)
111   Вызывает insert(*input_begin, is_hole)
```

<a id="sym-1728538"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 116 · function

```
void boost::polygon::polygon_set_data::insert(const geometry_type & geometry_object,bool is_hole=false)
```

AST с фрагментами · строки 116–118

```
117 Фрагмент с неоднозначным синтаксисом — insert(geometry_object, is_hole, typename geometry_concept<geometry_type>::type())
117 Операция — ;
```

<a id="sym-1728539"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 121 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_type & polygon_object,bool is_hole,polygon_concept)
```

AST · строки 121–123

```
122 Вызывает insert_vertex_sequence(begin_points(polygon_object), end_points(polygon_object), winding(polygon_object), is_hole)
```

<a id="sym-1728540"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 125 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_set_data & ps,bool is_hole=false)
```

AST · строки 125–127

```
126 Вызывает insert(ps.data_.begin(), ps.data_.end(), is_hole)
```

<a id="sym-1728541"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 130 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_45_set_type & ps,bool is_hole,polygon_45_set_concept)
```

AST · строки 130–134

```
131 Объявляет — std::vector<polygon_45_with_holes_data<typename polygon_45_set_traits<polygon_45_set_type>::coordinate_type> > polys;
132 Вызывает assign(polys, ps)
133 Вызывает insert(polys.begin(), polys.end(), is_hole)
```

<a id="sym-1728542"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 137 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_90_set_type & ps,bool is_hole,polygon_90_set_concept)
```

AST · строки 137–141

```
138 Объявляет — std::vector<polygon_90_with_holes_data<typename polygon_90_set_traits<polygon_90_set_type>::coordinate_type> > polys;
139 Вызывает assign(polys, ps)
140 Вызывает insert(polys.begin(), polys.end(), is_hole)
```

<a id="sym-1728543"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 144 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_type & polygon_object,bool is_hole,polygon_45_concept)
```

AST · строки 144–145

```
145 Вызывает insert(polygon_object, is_hole, polygon_concept())
```

<a id="sym-1728544"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 148 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_type & polygon_object,bool is_hole,polygon_90_concept)
```

AST · строки 148–149

```
149 Вызывает insert(polygon_object, is_hole, polygon_concept())
```

<a id="sym-1728545"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 152 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_with_holes_type & polygon_with_holes_object,bool is_hole,polygon_with_holes_concept)
```

AST · строки 152–160

```
154 Вызывает insert(polygon_with_holes_object, is_hole, polygon_concept())
155 Цикл — for(typename polygon_with_holes_traits<polygon_with_holes_type>::iterator_holes_type itr = begin_holes(polygon_with_holes_object); itr != end_holes(polygon_with_holes_object); ++itr)
158   Вызывает insert(*itr, !is_hole, polygon_concept())
```

<a id="sym-1728546"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 163 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_with_holes_type & polygon_with_holes_object,bool is_hole,polygon_45_with_holes_concept)
```

AST · строки 163–165

```
165 Вызывает insert(polygon_with_holes_object, is_hole, polygon_with_holes_concept())
```

<a id="sym-1728547"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 168 · function

```
void boost::polygon::polygon_set_data::insert(const polygon_with_holes_type & polygon_with_holes_object,bool is_hole,polygon_90_with_holes_concept)
```

AST · строки 168–170

```
170 Вызывает insert(polygon_with_holes_object, is_hole, polygon_with_holes_concept())
```

<a id="sym-1728548"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 173 · function

```
void boost::polygon::polygon_set_data::insert(const rectangle_type & rectangle_object,bool is_hole,rectangle_concept)
```

AST · строки 173–177

```
174 Объявляет — polygon_90_data<coordinate_type> poly;
175 Вызывает assign(poly, rectangle_object)
176 Вызывает insert(poly, is_hole, polygon_concept())
```

<a id="sym-1728549"></a>

## boost::polygon::polygon_set_data::insert_clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 179 · function

```
void boost::polygon::polygon_set_data::insert_clean(const element_type & edge,bool is_hole=false)
```

AST · строки 179–190

```
180 Если ( ! scanline_base<coordinate_type>::is_45_degree(edge.first) && ! scanline_base<coordinate_type>::is_horizontal(edge.first) && ! scanline_base<coordinate_type>::is_vertical(edge.first) )
182   Записывает в is_45_ значение false
183 Вызывает data_.push_back(edge)
184 Если (data_.back().first.second < data_.back().first.first)
185   Вызывает std::swap(data_.back().first.second, data_.back().first.first)
186   Обновляет data_.back().second операцией *= с -1
188 Если (is_hole)
189   Обновляет data_.back().second операцией *= с -1
```

<a id="sym-1728550"></a>

## boost::polygon::polygon_set_data::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 192 · function

```
void boost::polygon::polygon_set_data::insert(const element_type & edge,bool is_hole=false)
```

AST · строки 192–196

```
193 Вызывает insert_clean(edge, is_hole)
194 Записывает в dirty_ значение true
195 Записывает в unsorted_ значение true
```

<a id="sym-1728551"></a>

## boost::polygon::polygon_set_data::insert_vertex_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 199 · function

```
void boost::polygon::polygon_set_data::insert_vertex_sequence(iT begin_vertex,iT end_vertex,direction_1d winding,bool is_hole)
```

AST · строки 199–232

```
200 Если (begin_vertex == end_vertex)
202   Завершает вызов без значения
205 Объявляет — iT vertex0 = begin_vertex;
206 Объявляет — iT vertex1 = begin_vertex;
207 Если (++vertex1 == end_vertex)
209   Завершает вызов без значения
211 Объявляет — int wmultiplier = (winding == COUNTERCLOCKWISE) ? 1 : -1;
212 Если (is_hole)
213   Записывает в wmultiplier значение -wmultiplier
215 Записывает в dirty_ значение true
216 Записывает в unsorted_ значение true
217 Цикл с условием — while (vertex0 != end_vertex)
218   Объявляет — point_type p0, p1;
219   Вызывает assign(p0, *vertex0)
220   Вызывает assign(p1, *vertex1)
221   Если (p0 != p1)
222     Объявляет — int hmultiplier = (p0.get(HORIZONTAL) == p1.get(HORIZONTAL)) ? -1 : 1;
223     Объявляет — element_type elem(edge_type(p0, p1), hmultiplier * wmultiplier);
224     Вызывает insert_clean(elem)
226   Операция — ++vertex0
227   Операция — ++vertex1
228   Если (vertex1 == end_vertex)
229     Записывает в vertex1 значение begin_vertex
```

<a id="sym-1728552"></a>

## boost::polygon::polygon_set_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 235 · function

```
void boost::polygon::polygon_set_data::get(output_container & output) const
```

AST с фрагментами · строки 235–237

```
236 Фрагмент с неоднозначным синтаксисом — get_dispatch(output, typename geometry_concept<typename output_container::value_type>::type())
236 Операция — ;
```

<a id="sym-1728553"></a>

## boost::polygon::polygon_set_data::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 242 · function

```
void boost::polygon::polygon_set_data::get_trapezoids(cT & container) const
```

AST · строки 242–254

```
243 Вызывает clean()
244 Объявляет — trapezoid_arbitrary_formation<coordinate_type> pf;
245 Операция — typedef typename polygon_arbitrary_formation<coordinate_type>::vertex_half_edge vertex_half_edge;
246 Объявляет — std::vector<vertex_half_edge> data;
247 Цикл — for(iterator_type itr = data_.begin(); itr != data_.end(); ++itr)
248   Вызывает data.push_back(vertex_half_edge((*itr).first.first, (*itr).first.second, (*itr).second))
249   Вызывает data.push_back(vertex_half_edge((*itr).first.second, (*itr).first.first, -1 * (*itr).second))
251 Вызывает polygon_sort(data.begin(), data.end())
252 Вызывает pf.scan(container, data.begin(), data.end())
```

<a id="sym-1728554"></a>

## boost::polygon::polygon_set_data::get_trapezoids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 258 · function

```
void boost::polygon::polygon_set_data::get_trapezoids(cT & container,orientation_2d slicing_orientation) const
```

AST · строки 258–271

```
259 Если (slicing_orientation == VERTICAL)
260   Вызывает get_trapezoids(container)
261 Иначе
262   Объявляет — polygon_set_data<T> ps(*this);
263   Вызывает ps.transform(axis_transformation(axis_transformation::SWAP_XY))
264   Объявляет — cT result;
265   Вызывает ps.get_trapezoids(result)
266   Цикл — for(typename cT::iterator itr = result.begin(); itr != result.end(); ++itr)
267     Вызывает ::boost::polygon::transform(*itr, axis_transformation(axis_transformation::SWAP_XY))
269   Вызывает container.insert(container.end(), result.begin(), result.end())
```

<a id="sym-1728555"></a>

## boost::polygon::polygon_set_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 274 · prototype

```
bool boost::polygon::polygon_set_data::operator ==(const polygon_set_data & p) const
```

Комментарий исходника

```
equivalence operator
```

<a id="sym-1728556"></a>

## boost::polygon::polygon_set_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 277 · function

```
bool boost::polygon::polygon_set_data::operator !=(const polygon_set_data & p) const
```

AST · строки 277–279

```
278 Возвращает !((*this) == p)
```

<a id="sym-1728557"></a>

## boost::polygon::polygon_set_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 282 · function

```
iterator_type boost::polygon::polygon_set_data::begin() const
```

Возвращает результат data_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает data_.begin()
```

<a id="sym-1728558"></a>

## boost::polygon::polygon_set_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 287 · function

```
iterator_type boost::polygon::polygon_set_data::end() const
```

Возвращает результат data_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–289

```
288 Возвращает data_.end()
```

<a id="sym-1728559"></a>

## boost::polygon::polygon_set_data::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 291 · function

```
const value_type & boost::polygon::polygon_set_data::value() const
```

Границы Ctags · строки 291–293

```
292 Возвращает data_
```

<a id="sym-1728560"></a>

## boost::polygon::polygon_set_data::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 296 · function

```
void boost::polygon::polygon_set_data::clear()
```

AST · строки 296–296

```
296 Вызывает data_.clear()
296 Записывает в dirty_ значение unsorted_ = false
```

<a id="sym-1728561"></a>

## boost::polygon::polygon_set_data::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 299 · function

```
bool boost::polygon::polygon_set_data::empty() const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает data_.empty()
```

<a id="sym-1728562"></a>

## boost::polygon::polygon_set_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 302 · function

```
std::size_t boost::polygon::polygon_set_data::size() const
```

AST · строки 302–302

```
302 Вызывает clean()
302 Возвращает data_.size()
```

<a id="sym-1728563"></a>

## boost::polygon::polygon_set_data::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 305 · function

```
std::size_t boost::polygon::polygon_set_data::capacity() const
```

Возвращает результат data_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает data_.capacity()
```

<a id="sym-1728564"></a>

## boost::polygon::polygon_set_data::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 308 · function

```
void boost::polygon::polygon_set_data::reserve(std::size_t size)
```

Возвращает результат data_.reserve с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает data_.reserve(size)
```

<a id="sym-1728565"></a>

## boost::polygon::polygon_set_data::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 311 · function

```
bool boost::polygon::polygon_set_data::sorted() const
```

Возвращает результат применения оператора ! к unsorted_.

AST · строки 311–311

```
311 Возвращает !unsorted_
```

<a id="sym-1728566"></a>

## boost::polygon::polygon_set_data::dirty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 314 · function

```
bool boost::polygon::polygon_set_data::dirty() const
```

AST · строки 314–314

```
314 Возвращает dirty_
```

<a id="sym-1728567"></a>

## boost::polygon::polygon_set_data::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 316 · prototype

```
void boost::polygon::polygon_set_data::clean() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1728.md#sym-1727447) · [вариант 2](symbols-1728.md#sym-1727448)

Употребления имени в той же области · [строка 243](symbols-1729.md#sym-1728553) · [строка 302](symbols-1729.md#sym-1728562) · [строка 342](symbols-1729.md#sym-1728571) · [строка 792](symbols-1729.md#sym-1728591)

<a id="sym-1728568"></a>

## boost::polygon::polygon_set_data::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 318 · function

```
void boost::polygon::polygon_set_data::sort() const
```

AST · строки 318–323

```
319 Если (unsorted_)
320   Вызывает polygon_sort(data_.begin(), data_.end())
321   Записывает в unsorted_ значение false
```

<a id="sym-1728569"></a>

## boost::polygon::polygon_set_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 326 · function

```
void boost::polygon::polygon_set_data::set(input_iterator_type input_begin,input_iterator_type input_end)
```

AST · строки 326–332

```
327 Вызывает clear()
328 Вызывает reserve(std::distance(input_begin,input_end))
329 Вызывает insert(input_begin, input_end)
330 Записывает в dirty_ значение true
331 Записывает в unsorted_ значение true
```

<a id="sym-1728570"></a>

## boost::polygon::polygon_set_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 334 · function

```
void boost::polygon::polygon_set_data::set(const value_type & value)
```

AST · строки 334–338

```
335 Записывает в data_ значение value
336 Записывает в dirty_ значение true
337 Записывает в unsorted_ значение true
```

<a id="sym-1728571"></a>

## boost::polygon::polygon_set_data::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 341 · function

```
bool boost::polygon::polygon_set_data::extents(rectangle_type & rect)
```

AST · строки 341–356

```
342 Вызывает clean()
343 Если (empty())
343   Возвращает false
344 Объявляет — bool first_iteration = true;
345 Цикл — for(iterator_type itr = begin(); itr != end(); ++itr)
347   Объявляет — rectangle_type edge_box;
348   Вызывает set_points(edge_box, (*itr).first.first, (*itr).first.second)
349   Если (first_iteration)
350     Записывает в rect значение edge_box
351   Иначе
352     Вызывает encompass(rect, edge_box)
353   Записывает в first_iteration значение false
355 Возвращает true
```

<a id="sym-1728572"></a>

## boost::polygon::polygon_set_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 359 · prototype

```
polygon_set_data & boost::polygon::polygon_set_data::resize(coordinate_type resizing,bool corner_fill_arc=false,unsigned int num_circle_segments=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728573"></a>

## boost::polygon::polygon_set_data::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 363 · function

```
polygon_set_data & boost::polygon::polygon_set_data::transform(const transform_type & tr)
```

AST · строки 363–374

```
364 Объявляет — std::vector<polygon_with_holes_data<T> > polys;
365 Вызывает get(polys)
366 Вызывает clear()
367 Цикл — for(std::size_t i = 0 ; i < polys.size(); ++i)
368   Вызывает ::boost::polygon::transform(polys[i], tr)
369   Вызывает insert(polys[i])
371 Записывает в unsorted_ значение true
372 Записывает в dirty_ значение true
373 Возвращает *this
```

<a id="sym-1728574"></a>

## boost::polygon::polygon_set_data::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 377 · function

```
polygon_set_data & boost::polygon::polygon_set_data::scale_up(typename coordinate_traits<coordinate_type>::unsigned_area_type factor)
```

AST · строки 377–383

```
378 Цикл — for(typename value_type::iterator itr = data_.begin(); itr != data_.end(); ++itr)
379   Вызывает ::boost::polygon::scale_up((*itr).first.first, factor)
380   Вызывает ::boost::polygon::scale_up((*itr).first.second, factor)
382 Возвращает *this
```

<a id="sym-1728575"></a>

## boost::polygon::polygon_set_data::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 386 · function

```
polygon_set_data & boost::polygon::polygon_set_data::scale_down(typename coordinate_traits<coordinate_type>::unsigned_area_type factor)
```

AST · строки 386–399

```
387 Цикл — for(typename value_type::iterator itr = data_.begin(); itr != data_.end(); ++itr)
388   Объявляет — bool vb = (*itr).first.first.x() == (*itr).first.second.x();
389   Вызывает ::boost::polygon::scale_down((*itr).first.first, factor)
390   Вызывает ::boost::polygon::scale_down((*itr).first.second, factor)
391   Объявляет — bool va = (*itr).first.first.x() == (*itr).first.second.x();
392   Если (!vb && va)
393     Обновляет (*itr).second операцией *= с -1
396 Записывает в unsorted_ значение true
397 Записывает в dirty_ значение true
398 Возвращает *this
```

<a id="sym-1728576"></a>

## boost::polygon::polygon_set_data::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 402 · function

```
polygon_set_data & boost::polygon::polygon_set_data::scale(polygon_set_data &,const scaling_type & scaling)
```

Границы Ctags · строки 402–416

```
404 Цикл — for(typename value_type::iterator itr = begin(); itr != end(); ++itr)
405   Объявляет — bool vb = (*itr).first.first.x() == (*itr).first.second.x();
406   Вызывает ::boost::polygon::scale((*itr).first.first, scaling)
407   Вызывает ::boost::polygon::scale((*itr).first.second, scaling)
408   Объявляет — bool va = (*itr).first.first.x() == (*itr).first.second.x();
409   Если (!vb && va)
410     Обновляет (*itr).second операцией *= с -1
413 Записывает в unsorted_ значение true
414 Записывает в dirty_ значение true
415 Возвращает *this
```

<a id="sym-1728577"></a>

## boost::polygon::polygon_set_data::compute_offset_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 418 · function

```
void boost::polygon::polygon_set_data::compute_offset_edge(point_data<long double> & pt1,point_data<long double> & pt2,const point_data<long double> & prev_pt,const point_data<long double> & current_pt,long double distance,int multiplier)
```

AST · строки 418–433

```
422 Объявляет — long double dx = current_pt.x() - prev_pt.x();
423 Объявляет — long double dy = current_pt.y() - prev_pt.y();
424 Объявляет — long double edge_length = std::sqrt(dx*dx + dy*dy);
425 Объявляет — long double dnx = dy;
426 Объявляет — long double dny = -dx;
427 Записывает в dnx значение dnx * (long double)distance / edge_length
428 Записывает в dny значение dny * (long double)distance / edge_length
429 Вызывает pt1.x(prev_pt.x() + (long double)dnx * (long double)multiplier)
430 Вызывает pt2.x(current_pt.x() + (long double)dnx * (long double)multiplier)
431 Вызывает pt1.y(prev_pt.y() + (long double)dny * (long double)multiplier)
432 Вызывает pt2.y(current_pt.y() + (long double)dny * (long double)multiplier)
```

<a id="sym-1728578"></a>

## boost::polygon::polygon_set_data::modify_pt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 435 · function

```
void boost::polygon::polygon_set_data::modify_pt(point_data<coordinate_type> & pt,const point_data<coordinate_type> & prev_pt,const point_data<coordinate_type> & current_pt,const point_data<coordinate_type> & next_pt,coordinate_type distance,coordinate_type multiplier)
```

AST · строки 435–465

```
438 Объявляет — std::pair<point_data<long double>, point_data<long double> > he1, he2;
439 Вызывает he1.first.x((long double)(prev_pt.x()))
440 Вызывает he1.first.y((long double)(prev_pt.y()))
441 Вызывает he1.second.x((long double)(current_pt.x()))
442 Вызывает he1.second.y((long double)(current_pt.y()))
443 Вызывает he2.first.x((long double)(current_pt.x()))
444 Вызывает he2.first.y((long double)(current_pt.y()))
445 Вызывает he2.second.x((long double)(next_pt.x()))
446 Вызывает he2.second.y((long double)(next_pt.y()))
447 Вызывает compute_offset_edge(he1.first, he1.second, prev_pt, current_pt, distance, multiplier)
448 Вызывает compute_offset_edge(he2.first, he2.second, current_pt, next_pt, distance, multiplier)
449 Операция — typedef scanline_base<long double>::compute_intersection_pack pack;
450 Объявляет — point_data<long double> rpt;
451 Объявляет — point_data<long double> bisectorpt((he1.second.x()+he2.first.x())/2, (he1.second.y()+he2.first.y())/2);
453 Объявляет — point_data<long double> orig_pt((long double)pt.x(), (long double)pt.y());
454 Если (euclidean_distance(bisectorpt, orig_pt) < distance/2)
455   Если (!pack::compute_lazy_intersection(rpt, he1, he2, true, false))
456     Записывает в rpt значение he1.second
458 Иначе
459   Если (!pack::compute_lazy_intersection(rpt, he1, std::pair<point_data<long double>, point_data<long double> >(orig_pt, bisectorpt), true, false))
460     Записывает в rpt значение he1.second
463 Вызывает pt.x((coordinate_type)(std::floor(rpt.x()+0.5)))
464 Вызывает pt.y((coordinate_type)(std::floor(rpt.y()+0.5)))
```

<a id="sym-1728579"></a>

## boost::polygon::polygon_set_data::resize_poly_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 467 · function

```
void boost::polygon::polygon_set_data::resize_poly_up(std::vector<point_data<coordinate_type>> & poly,coordinate_type distance,coordinate_type multiplier)
```

AST · строки 467–485

```
468 Объявляет — point_data<coordinate_type> first_pt = poly[0];
469 Объявляет — point_data<coordinate_type> second_pt = poly[1];
470 Объявляет — point_data<coordinate_type> prev_pt = poly[0];
471 Объявляет — point_data<coordinate_type> current_pt = poly[1];
472 Цикл — for(std::size_t i = 2; i < poly.size()-1; ++i)
473   Объявляет — point_data<coordinate_type> next_pt = poly[i];
474   Вызывает modify_pt(poly[i-1], prev_pt, current_pt, next_pt, distance, multiplier)
475   Записывает в prev_pt значение current_pt
476   Записывает в current_pt значение next_pt
478 Объявляет — point_data<coordinate_type> next_pt = first_pt;
479 Вызывает modify_pt(poly[poly.size()-2], prev_pt, current_pt, next_pt, distance, multiplier)
480 Записывает в prev_pt значение current_pt
481 Записывает в current_pt значение next_pt
482 Записывает в next_pt значение second_pt
483 Вызывает modify_pt(poly[0], prev_pt, current_pt, next_pt, distance, multiplier)
484 Записывает в poly.back() значение poly.front()
```

<a id="sym-1728580"></a>

## boost::polygon::polygon_set_data::resize_poly_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 486 · function

```
bool boost::polygon::polygon_set_data::resize_poly_down(std::vector<point_data<coordinate_type>> & poly,coordinate_type distance,coordinate_type multiplier)
```

AST · строки 486–527

```
487 Объявляет — std::vector<point_data<coordinate_type> > orig_poly(poly);
488 Объявляет — rectangle_data<coordinate_type> extents_rectangle;
489 Вызывает set_points(extents_rectangle, poly[0], poly[0])
490 Объявляет — point_data<coordinate_type> first_pt = poly[0];
491 Объявляет — point_data<coordinate_type> second_pt = poly[1];
492 Объявляет — point_data<coordinate_type> prev_pt = poly[0];
493 Объявляет — point_data<coordinate_type> current_pt = poly[1];
494 Вызывает encompass(extents_rectangle, current_pt)
495 Цикл — for(std::size_t i = 2; i < poly.size()-1; ++i)
496   Объявляет — point_data<coordinate_type> next_pt = poly[i];
497   Вызывает encompass(extents_rectangle, next_pt)
498   Вызывает modify_pt(poly[i-1], prev_pt, current_pt, next_pt, distance, multiplier)
499   Записывает в prev_pt значение current_pt
500   Записывает в current_pt значение next_pt
502 Если (delta(extents_rectangle, HORIZONTAL) <= std::abs(2*distance))
503   Возвращает false
504 Если (delta(extents_rectangle, VERTICAL) <= std::abs(2*distance))
505   Возвращает false
506 Объявляет — point_data<coordinate_type> next_pt = first_pt;
507 Вызывает modify_pt(poly[poly.size()-2], prev_pt, current_pt, next_pt, distance, multiplier)
508 Записывает в prev_pt значение current_pt
509 Записывает в current_pt значение next_pt
510 Записывает в next_pt значение second_pt
511 Вызывает modify_pt(poly[0], prev_pt, current_pt, next_pt, distance, multiplier)
512 Записывает в poly.back() значение poly.front()
516 Объявляет — bool non_inverting_edge = false;
517 Цикл — for(std::size_t i = 1; i < poly.size(); ++i)
518   Объявляет — std::pair<point_data<coordinate_type>, point_data<coordinate_type> > he1(poly[i], orig_poly[i]), he2(poly[i-1], orig_poly[i-1]);
521   Если (!scanline_base<coordinate_type>::intersects(he1, he2))
522     Записывает в non_inverting_edge значение true
523     Выходит из ближайшего цикла или switch — break;
526 Возвращает non_inverting_edge
```

<a id="sym-1728581"></a>

## boost::polygon::polygon_set_data::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 530 · function

```
polygon_set_data & boost::polygon::polygon_set_data::bloat(typename coordinate_traits<coordinate_type>::unsigned_area_type distance)
```

AST · строки 530–546

```
531 Объявляет — std::list<polygon_with_holes_data<coordinate_type> > polys;
532 Вызывает get(polys)
533 Вызывает clear()
534 Цикл — for(typename std::list<polygon_with_holes_data<coordinate_type> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
536   Вызывает resize_poly_up((*itr).self_.coords_, (coordinate_type)distance, (coordinate_type)1)
537   Вызывает insert_vertex_sequence((*itr).self_.begin(), (*itr).self_.end(), COUNTERCLOCKWISE, false)
538   Цикл — for(typename std::list<polygon_data<coordinate_type> >::iterator itrh = (*itr).holes_.begin(); itrh != (*itr).holes_.end(); ++itrh)
540     Если (resize_poly_down((*itrh).coords_, (coordinate_type)distance, (coordinate_type)1))
541       Вызывает insert_vertex_sequence((*itrh).coords_.begin(), (*itrh).coords_.end(), CLOCKWISE, true)
545 Возвращает *this
```

<a id="sym-1728582"></a>

## boost::polygon::polygon_set_data::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 549 · function

```
polygon_set_data & boost::polygon::polygon_set_data::shrink(typename coordinate_traits<coordinate_type>::unsigned_area_type distance)
```

AST · строки 549–565

```
550 Объявляет — std::list<polygon_with_holes_data<coordinate_type> > polys;
551 Вызывает get(polys)
552 Вызывает clear()
553 Цикл — for(typename std::list<polygon_with_holes_data<coordinate_type> >::iterator itr = polys.begin(); itr != polys.end(); ++itr)
555   Если (resize_poly_down((*itr).self_.coords_, (coordinate_type)distance, (coordinate_type)-1))
556     Вызывает insert_vertex_sequence((*itr).self_.begin(), (*itr).self_.end(), COUNTERCLOCKWISE, false)
557     Цикл — for(typename std::list<polygon_data<coordinate_type> >::iterator itrh = (*itr).holes_.begin(); itrh != (*itr).holes_.end(); ++itrh)
559       Вызывает resize_poly_up((*itrh).coords_, (coordinate_type)distance, (coordinate_type)-1)
560       Вызывает insert_vertex_sequence((*itrh).coords_.begin(), (*itrh).coords_.end(), CLOCKWISE, true)
564 Возвращает *this
```

<a id="sym-1728583"></a>

## boost::polygon::polygon_set_data::insert_with_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 570 · function

```
polygon_set_data & boost::polygon::polygon_set_data::insert_with_resize(const geometry_type & poly,coordinate_type resizing,bool corner_fill_arc=false,unsigned int num_circle_segments=0,bool hole=false)
```

AST с фрагментами · строки 570–572

```
571 Возвращает insert_with_resize_dispatch(poly, resizing, corner_fill_arc, num_circle_segments, hole, typename geometry_concept<geometry_type>::type())
```

<a id="sym-1728584"></a>

## boost::polygon::polygon_set_data::insert_with_resize_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 576 · function

```
polygon_set_data & boost::polygon::polygon_set_data::insert_with_resize_dispatch(const geometry_type & poly,coordinate_type resizing,bool corner_fill_arc,unsigned int num_circle_segments,bool hole,polygon_with_holes_concept)
```

AST · строки 576–585

```
578 Вызывает insert_with_resize_dispatch(poly, resizing, corner_fill_arc, num_circle_segments, hole, polygon_concept())
579 Цикл — for(typename polygon_with_holes_traits<geometry_type>::iterator_holes_type itr = begin_holes(poly); itr != end_holes(poly); ++itr)
582   Вызывает insert_with_resize_dispatch(*itr, resizing, corner_fill_arc, num_circle_segments, !hole, polygon_concept())
584 Возвращает *this
```

<a id="sym-1728585"></a>

## boost::polygon::polygon_set_data::insert_with_resize_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 589 · function

```
polygon_set_data & boost::polygon::polygon_set_data::insert_with_resize_dispatch(const geometry_type & poly,coordinate_type resizing,bool corner_fill_arc,unsigned int num_circle_segments,bool hole,polygon_concept)
```

AST · строки 589–727

```
592 Если (resizing==0)
593   Возвращает *this
603 Объявляет — direction_1d resize_wdir = resizing>0?COUNTERCLOCKWISE:CLOCKWISE;
605 Операция — typedef typename polygon_data<T>::iterator_type piterator;
606 Объявляет — piterator first, second, third, end, real_end;
607 Записывает в real_end значение end_points(poly)
608 Записывает в third значение begin_points(poly)
609 Записывает в first значение third
610 Если (first == real_end)
610   Возвращает *this
611 Операция — ++third
612 Если (third == real_end)
612   Возвращает *this
613 Записывает в second значение end = third
614 Операция — ++third
615 Если (third == real_end)
615   Возвращает *this
618 Объявляет — std::vector<point_data<T> > first_pts;
619 Объявляет — std::vector<point_data<T> > all_pts;
620 Объявляет — direction_1d first_wdir = CLOCKWISE;
623 Объявляет — polygon_set_data<T> sizingSet;
624 Объявляет — bool sizing_sign = resizing<0;
625 Объявляет — bool prev_concave = true;
626 Объявляет — point_data<T> prev_point;
631 Тело цикла — do
636   Объявляет — point_data<coordinate_type> normal1( second->y()-first->y(), first->x()-second->x());
637   Объявляет — point_data<coordinate_type> normal2( third->y()-second->y(), second->x()-third->x());
638   Объявляет — double direction = normal1.x()*normal2.y()- normal2.x()*normal1.y();
639   Объявляет — bool convex = direction>0;
641   Объявляет — bool treat_as_concave = !convex;
642   Если (sizing_sign)
643     Записывает в treat_as_concave значение convex
644   Объявляет — point_data<double> v;
645   Вызывает assign(v, normal1)
646   Объявляет — double s2 = (v.x()*v.x()+v.y()*v.y());
647   Объявляет — double s = std::sqrt(s2)/resizing;
648   Записывает в v значение point_data<double>(v.x()/s,v.y()/s)
649   Объявляет — point_data<T> curr_prev;
650   Если (prev_concave)
652     Записывает в curr_prev значение point_data<T>(first->x()+v.x(),first->y()+v.y())
653   Иначе
654     Записывает в curr_prev значение prev_point
658   Если ( treat_as_concave)
659     Объявляет — std::vector<point_data<T> > pts;
661     Вызывает pts.push_back(point_data<T>(second->x()+v.x(),second->y()+v.y()))
662     Вызывает pts.push_back(*second)
663     Вызывает pts.push_back(*first)
664     Вызывает pts.push_back(point_data<T>(curr_prev))
665     Если (first_pts.size())
666       Вызывает sizingSet.insert_vertex_sequence(pts.begin(),pts.end(), resize_wdir,false)
667     Иначе
668       Записывает в first_pts значение pts
669       Записывает в first_wdir значение resize_wdir
671   Иначе
675     Объявляет — std::vector< std::vector<point_data<T> > > pts;
676     Объявляет — direction_1d winding;
677     Записывает в winding значение convex?COUNTERCLOCKWISE:CLOCKWISE
678     Если (make_resizing_vertex_list(pts, curr_prev, prev_concave, *first, *second, *third, resizing , num_circle_segments, corner_fill_arc))
681       Если (first_pts.size())
682         Цикл — for (int i=0; i<pts.size(); i++)
683           Вызывает sizingSet.insert_vertex_sequence(pts[i].begin(),pts[i].end(),winding,false)
686       Иначе
687         Записывает в first_pts значение pts[0]
688         Записывает в first_wdir значение resize_wdir
689         Цикл — for (int i=1; i<pts.size(); i++)
690           Вызывает sizingSet.insert_vertex_sequence(pts[i].begin(),pts[i].end(),winding,false)
693       Записывает в prev_point значение curr_prev
695     Иначе
696       Записывает в treat_as_concave значение true
700   Записывает в prev_concave значение treat_as_concave
701   Записывает в first значение second
702   Записывает в second значение third
703   Операция — ++third
704   Если (third == real_end)
705     Записывает в third значение begin_points(poly)
706     Если (*second == *third)
707       Операция — ++third
631 Условие продолжения — (second != end)
713 Если (!prev_concave)
714   Записывает в first_pts[first_pts.size()-1] значение prev_point
716 Вызывает sizingSet.insert_vertex_sequence(first_pts.begin(),first_pts.end(),first_wdir,false)
718 Объявляет — polygon_set_data<coordinate_type> tmp;
721 Вызывает tmp.insert(poly, false, polygon_concept())
722 Если ((resizing < 0) ^ hole)
722   Обновляет tmp операцией -= с sizingSet
723 Иначе
723   Обновляет tmp операцией += с sizingSet
725 Вызывает insert(tmp, hole)
726 Возвращает (*this)
```

<a id="sym-1728586"></a>

## boost::polygon::polygon_set_data::interact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 731 · prototype

```
polygon_set_data & boost::polygon::polygon_set_data::interact(const polygon_set_data & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728587"></a>

## boost::polygon::polygon_set_data::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 733 · function

```
bool boost::polygon::polygon_set_data::downcast(polygon_45_set_data<coordinate_type> & result) const
```

AST · строки 733–754

```
734 Если (!is_45_)
734   Возвращает false
735 Цикл — for(iterator_type itr = begin(); itr != end(); ++itr)
736   Объявляет — const element_type& elem = *itr;
737   Объявляет — int count = elem.second;
738   Объявляет — int rise = 1;
739   Если (scanline_base<coordinate_type>::is_horizontal(elem.first))
739     Записывает в rise значение 0
740   Иначе
740     Если (scanline_base<coordinate_type>::is_vertical(elem.first))
740       Записывает в rise значение 2
741     Иначе
742       Если (!scanline_base<coordinate_type>::is_45_degree(elem.first))
743         Записывает в is_45_ значение false
744         Возвращает false
746       Если (elem.first.first.y() > elem.first.second.y())
746         Записывает в rise значение -1
748   Объявляет — typename polygon_45_set_data<coordinate_type>::Vertex45Compact vertex(elem.first.first, rise, count);
749   Вызывает result.insert(vertex)
750   Объявляет — typename polygon_45_set_data<coordinate_type>::Vertex45Compact vertex2(elem.first.second, rise, -count);
751   Вызывает result.insert(vertex2)
753 Возвращает true
```

<a id="sym-1728588"></a>

## boost::polygon::polygon_set_data::concept_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 756 · function

```
GEOMETRY_CONCEPT_ID boost::polygon::polygon_set_data::concept_downcast() const
```

AST · строки 756–771

```
757 Операция — typedef typename coordinate_traits<coordinate_type>::coordinate_difference delta_type;
758 Объявляет — bool is_45 = false;
759 Цикл — for(iterator_type itr = begin(); itr != end(); ++itr)
760   Объявляет — const element_type& elem = *itr;
761   Объявляет — delta_type h_delta = euclidean_distance(elem.first.first, elem.first.second, HORIZONTAL);
762   Объявляет — delta_type v_delta = euclidean_distance(elem.first.first, elem.first.second, VERTICAL);
763   Если (h_delta != 0 || v_delta != 0)
765     Если (v_delta != h_delta && v_delta != -h_delta)
765       Возвращает POLYGON_SET_CONCEPT
766     Иначе
766       Записывает в is_45 значение true
769 Если (is_45)
769   Возвращает POLYGON_45_SET_CONCEPT
770 Возвращает POLYGON_90_SET_CONCEPT
```

<a id="sym-1728589"></a>

## boost::polygon::polygon_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 783 · function

```
void boost::polygon::polygon_set_data::get_dispatch(output_container & output,polygon_concept tag) const
```

Передаёт управление get_fracture с аргументами output, true, tag. Сам вызов записан как отдельная инструкция.

AST · строки 783–785

```
784 Вызывает get_fracture(output, true, tag)
```

<a id="sym-1728590"></a>

## boost::polygon::polygon_set_data::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 787 · function

```
void boost::polygon::polygon_set_data::get_dispatch(output_container & output,polygon_with_holes_concept tag) const
```

Передаёт управление get_fracture с аргументами output, false, tag. Сам вызов записан как отдельная инструкция.

AST · строки 787–789

```
788 Вызывает get_fracture(output, false, tag)
```

<a id="sym-1728591"></a>

## boost::polygon::polygon_set_data::get_fracture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 791 · function

```
void boost::polygon::polygon_set_data::get_fracture(output_container & container,bool fracture_holes,concept_type) const
```

AST · строки 791–802

```
792 Вызывает clean()
793 Объявляет — polygon_arbitrary_formation<coordinate_type> pf(fracture_holes);
794 Операция — typedef typename polygon_arbitrary_formation<coordinate_type>::vertex_half_edge vertex_half_edge;
795 Объявляет — std::vector<vertex_half_edge> data;
796 Цикл — for(iterator_type itr = data_.begin(); itr != data_.end(); ++itr)
797   Вызывает data.push_back(vertex_half_edge((*itr).first.first, (*itr).first.second, (*itr).second))
798   Вызывает data.push_back(vertex_half_edge((*itr).first.second, (*itr).first.first, -1 * (*itr).second))
800 Вызывает polygon_sort(data.begin(), data.end())
801 Вызывает pf.scan(container, data.begin(), data.end())
```

<a id="sym-1728592"></a>

## boost::polygon::make_resizing_vertex_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 820 · function

```
int boost::polygon::make_resizing_vertex_list(std::vector<std::vector<point_data<T>>> & return_points,point_data<T> & curr_prev,bool ignore_prev_point,point_data<T> start,point_data<T> middle,point_data<T> end,double sizing_distance,unsigned int num_circle_segments,bool corner_fill_arc)
```

AST · строки 820–882

```
826 Объявляет — point_data<double> dn1( middle.y()-start.y(), start.x()-middle.x());
827 Объявляет — double size = sizing_distance/std::sqrt( dn1.x()*dn1.x()+dn1.y()*dn1.y());
828 Записывает в dn1 значение point_data<double>( dn1.x()*size, dn1.y()* size)
829 Объявляет — point_data<double> dn2( end.y()-middle.y(), middle.x()-end.x());
830 Записывает в size значение sizing_distance/std::sqrt( dn2.x()*dn2.x()+dn2.y()*dn2.y())
831 Записывает в dn2 значение point_data<double>( dn2.x()*size, dn2.y()* size)
832 Объявляет — point_data<double> start_offset((start.x()+dn1.x()),(start.y()+dn1.y()));
833 Объявляет — point_data<double> mid1_offset((middle.x()+dn1.x()),(middle.y()+dn1.y()));
834 Объявляет — point_data<double> end_offset((end.x()+dn2.x()),(end.y()+dn2.y()));
835 Объявляет — point_data<double> mid2_offset((middle.x()+dn2.x()),(middle.y()+dn2.y()));
836 Если (ignore_prev_point)
837   Записывает в curr_prev значение round_down<T>(start_offset)
840 Если (corner_fill_arc)
841   Объявляет — std::vector<point_data< T> > return_points1;
842   Вызывает return_points.push_back(return_points1)
843   Объявляет — std::vector<point_data< T> >& return_points_back = return_points[return_points.size()-1];
844   Вызывает return_points_back.push_back(round_down<T>(mid1_offset))
845   Вызывает return_points_back.push_back(middle)
846   Вызывает return_points_back.push_back(start)
847   Вызывает return_points_back.push_back(curr_prev)
848   Объявляет — point_data<double> dmid(middle.x(),middle.y());
849   Вызывает return_points.push_back(return_points1)
850   Объявляет — int num = make_arc(return_points[return_points.size()-1],mid1_offset,mid2_offset,dmid,sizing_distance,num_circle_segments);
851   Записывает в curr_prev значение round_down<T>(mid2_offset)
852   Возвращает num
856 Объявляет — std::pair<point_data<double>,point_data<double> > he1(start_offset,mid1_offset);
857 Объявляет — std::pair<point_data<double>,point_data<double> > he2(mid2_offset ,end_offset);
860 Объявляет — point_data<T> intersect;
861 Объявляет — typename scanline_base<T>::compute_intersection_pack pack;
862 Объявляет — bool res = pack.compute_intersection(intersect,he1,he2,true);
863 Если ( res )
864   Объявляет — std::vector<point_data< T> > return_points1;
865   Вызывает return_points.push_back(return_points1)
866   Объявляет — std::vector<point_data< T> >& return_points_back = return_points[return_points.size()-1];
867   Вызывает return_points_back.push_back(intersect)
868   Вызывает return_points_back.push_back(middle)
869   Вызывает return_points_back.push_back(start)
870   Вызывает return_points_back.push_back(curr_prev)
875   Записывает в curr_prev значение intersect
878   Возвращает return_points.size()
880 Возвращает 0
```

<a id="sym-1728593"></a>

## boost::polygon::make_arc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 891 · function

```
int boost::polygon::make_arc(std::vector<point_data<T>> & return_points,point_data<double> start,point_data<double> end,point_data<double> center,double r,unsigned int num_circle_segments)
```

AST · строки 891–931

```
894 Объявляет — const double our_pi=3.1415926535897932384626433832795028841971;
897 Объявляет — double ps = atan2(start.y()-center.y(), start.x()-center.x());
898 Объявляет — double pe = atan2(end.y()-center.y(), end.x()-center.x());
899 Если (ps < 0.0)
900   Обновляет ps операцией += с 2.0 * our_pi
901 Если (pe <= 0.0)
902   Обновляет pe операцией += с 2.0 * our_pi
903 Если (ps >= 2.0 * our_pi)
904   Обновляет ps операцией -= с 2.0 * our_pi
905 Цикл с условием — while (pe <= ps)
906   Обновляет pe операцией += с 2.0 * our_pi
907 Объявляет — double delta_angle = (2.0 * our_pi) / (double)num_circle_segments;
908 Если ( start==end)
910   Записывает в ps значение delta_angle*0.5
911   Записывает в pe значение ps + our_pi * 2.0
912   Объявляет — double x,y;
913   Записывает в x значение center.x() + r * cos(ps)
914   Записывает в y значение center.y() + r * sin(ps)
915   Записывает в start значение point_data<double>(x,y)
916   Записывает в end значение start
918 Вызывает return_points.push_back(round_down<T>(center))
919 Вызывает return_points.push_back(round_down<T>(start))
920 Объявляет — unsigned int i=0;
921 Объявляет — double curr_angle = ps+delta_angle;
922 Цикл с условием — while( curr_angle < pe - 0.01 && i < 2 * num_circle_segments)
923   Операция — i++
924   Объявляет — double x = center.x() + r * cos( curr_angle);
925   Объявляет — double y = center.y() + r * sin( curr_angle);
926   Вызывает return_points.push_back( round_down<T>((point_data<double>(x,y))))
927   Обновляет curr_angle операцией += с delta_angle
929 Вызывает return_points.push_back(round_down<T>(end))
930 Возвращает return_points.size()
```

<a id="sym-1728594"></a>

## boost::polygon::connectivity_extraction::connectivity_extraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 948 · function

```
boost::polygon::connectivity_extraction::connectivity_extraction()
```

AST · строки 948–948

```
948 Инициализирует — : ce_(), nodeCount_(0)
948 Пустое тело функции.
```

<a id="sym-1728595"></a>

## boost::polygon::connectivity_extraction::connectivity_extraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 949 · function

```
boost::polygon::connectivity_extraction::connectivity_extraction(const connectivity_extraction & that)
```

AST · строки 949–950

```
949 Инициализирует — : ce_(that.ce_), nodeCount_(that.nodeCount_)
950 Пустое тело функции.
```

<a id="sym-1728596"></a>

## boost::polygon::connectivity_extraction::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 951 · function

```
connectivity_extraction & boost::polygon::connectivity_extraction::operator =(const connectivity_extraction & that)
```

Границы Ctags · строки 951–955

```
952 Записывает в ce_ значение that.ce_
953 Записывает в nodeCount_ значение that.nodeCount_
954 Возвращает *this
```

<a id="sym-1728597"></a>

## boost::polygon::connectivity_extraction::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 958 · function

```
unsigned int boost::polygon::connectivity_extraction::insert(const polygon_set_data<coordinate_type> & ps)
```

AST · строки 958–962

```
959 Вызывает ps.clean()
960 Вызывает ce_.populateTouchSetData(ps.begin(), ps.end(), nodeCount_)
961 Возвращает nodeCount_++
```

<a id="sym-1728598"></a>

## boost::polygon::connectivity_extraction::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 964 · function

```
unsigned int boost::polygon::connectivity_extraction::insert(const GeoObjT & geoObj)
```

AST · строки 964–968

```
965 Объявляет — polygon_set_data<coordinate_type> ps;
966 Вызывает ps.insert(geoObj)
967 Возвращает insert(ps)
```

<a id="sym-1728599"></a>

## boost::polygon::connectivity_extraction::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 974 · function

```
void boost::polygon::connectivity_extraction::extract(GraphT & graph)
```

Передаёт управление ce_.execute с аргументами graph. Сам вызов записан как отдельная инструкция.

AST · строки 974–976

```
975 Вызывает ce_.execute(graph)
```

<a id="sym-1728600"></a>

## boost::polygon::polygon_set_data::interact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_data.hpp, строка 981 · function

```
polygon_set_data<T> & boost::polygon::polygon_set_data::interact(const polygon_set_data<T> & that)
```

AST · строки 981–997

```
982 Объявляет — connectivity_extraction<coordinate_type> ce;
983 Объявляет — std::vector<polygon_with_holes_data<T> > polys;
984 Вызывает get(polys)
985 Вызывает clear()
986 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
987   Вызывает ce.insert(polys[i])
989 Объявляет — int id = ce.insert(that);
990 Объявляет — std::vector<std::set<int> > graph(id+1);
991 Вызывает ce.extract(graph)
992 Цикл — for(std::set<int>::iterator itr = graph[id].begin(); itr != graph[id].end(); ++itr)
994   Вызывает insert(polys[*itr])
996 Возвращает *this
```

<a id="sym-1728601"></a>

## boost::polygon::polygon_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 21 · function

```
iterator_type boost::polygon::polygon_set_traits::begin(const T & polygon_set)
```

AST · строки 21–23

```
22 Возвращает get_iterator_type<T>::begin(polygon_set)
```

<a id="sym-1728602"></a>

## boost::polygon::polygon_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 25 · function

```
iterator_type boost::polygon::polygon_set_traits::end(const T & polygon_set)
```

AST · строки 25–27

```
26 Возвращает get_iterator_type<T>::end(polygon_set)
```

<a id="sym-1728603"></a>

## boost::polygon::polygon_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 29 · function

```
bool boost::polygon::polygon_set_traits::clean(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1728604"></a>

## boost::polygon::polygon_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 31 · function

```
bool boost::polygon::polygon_set_traits::sorted(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1728605"></a>

## boost::polygon::polygon_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 82 · function

```
void boost::polygon::polygon_set_mutable_traits::set(std::list<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end)
```

AST · строки 82–88

```
83 Вызывает polygon_set.clear()
84 Объявляет — polygon_set_data<typename polygon_set_traits<std::list<T> >::coordinate_type> ps;
85 Вызывает ps.reserve(std::distance(input_begin, input_end))
86 Вызывает ps.insert(input_begin, input_end)
87 Вызывает ps.get(polygon_set)
```

<a id="sym-1728606"></a>

## boost::polygon::polygon_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 93 · function

```
void boost::polygon::polygon_set_mutable_traits::set(std::vector<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end)
```

AST · строки 93–101

```
94 Вызывает polygon_set.clear()
95 Объявляет — size_t num_ele = std::distance(input_begin, input_end);
96 Вызывает polygon_set.reserve(num_ele)
97 Объявляет — polygon_set_data<typename polygon_set_traits<std::list<T> >::coordinate_type> ps;
98 Вызывает ps.reserve(num_ele)
99 Вызывает ps.insert(input_begin, input_end)
100 Вызывает ps.get(polygon_set)
```

<a id="sym-1728607"></a>

## boost::polygon::polygon_set_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 107 · function

```
void boost::polygon::polygon_set_mutable_traits::set(polygon_set_data<T> & polygon_set,input_iterator_type input_begin,input_iterator_type input_end)
```

Передаёт управление polygon_set.set с аргументами input_begin, input_end. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает polygon_set.set(input_begin, input_end)
```

<a id="sym-1728608"></a>

## boost::polygon::polygon_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 118 · function

```
iterator_type boost::polygon::polygon_set_traits::begin(const polygon_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает polygon_set.begin()
```

<a id="sym-1728609"></a>

## boost::polygon::polygon_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 122 · function

```
iterator_type boost::polygon::polygon_set_traits::end(const polygon_set_data<T> & polygon_set)
```

Возвращает результат polygon_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает polygon_set.end()
```

<a id="sym-1728610"></a>

## boost::polygon::polygon_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 126 · function

```
bool boost::polygon::polygon_set_traits::clean(const polygon_set_data<T> & polygon_set)
```

AST · строки 126–126

```
126 Вызывает polygon_set.clean()
126 Возвращает true
```

<a id="sym-1728611"></a>

## boost::polygon::polygon_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_set_traits.hpp, строка 128 · function

```
bool boost::polygon::polygon_set_traits::sorted(const polygon_set_data<T> & polygon_set)
```

AST · строки 128–128

```
128 Вызывает polygon_set.sort()
128 Возвращает true
```

<a id="sym-1728612"></a>

## boost::polygon::polygon_90_traits::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 18 · function

```
compact_iterator_type boost::polygon::polygon_90_traits::begin_compact(const T & t)
```

Возвращает результат t.begin_compact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–20

```
19 Возвращает t.begin_compact()
```

<a id="sym-1728613"></a>

## boost::polygon::polygon_90_traits::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 23 · function

```
compact_iterator_type boost::polygon::polygon_90_traits::end_compact(const T & t)
```

Возвращает результат t.end_compact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–25

```
24 Возвращает t.end_compact()
```

<a id="sym-1728614"></a>

## boost::polygon::polygon_90_traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 28 · function

```
std::size_t boost::polygon::polygon_90_traits::size(const T & t)
```

Возвращает результат t.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает t.size()
```

<a id="sym-1728615"></a>

## boost::polygon::polygon_90_traits::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 33 · function

```
winding_direction boost::polygon::polygon_90_traits::winding(const T &)
```

AST · строки 33–35

```
34 Возвращает unknown_winding
```

<a id="sym-1728616"></a>

## boost::polygon::polygon_traits_general::begin_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 45 · function

```
iterator_type boost::polygon::polygon_traits_general::begin_points(const T & t)
```

Возвращает результат t.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает t.begin()
```

<a id="sym-1728617"></a>

## boost::polygon::polygon_traits_general::end_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 50 · function

```
iterator_type boost::polygon::polygon_traits_general::end_points(const T & t)
```

Возвращает результат t.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает t.end()
```

<a id="sym-1728618"></a>

## boost::polygon::polygon_traits_general::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 55 · function

```
std::size_t boost::polygon::polygon_traits_general::size(const T & t)
```

Возвращает результат t.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает t.size()
```

<a id="sym-1728619"></a>

## boost::polygon::polygon_traits_general::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 60 · function

```
winding_direction boost::polygon::polygon_traits_general::winding(const T &)
```

AST · строки 60–62

```
61 Возвращает unknown_winding
```

<a id="sym-1728620"></a>

## boost::polygon::polygon_traits_90::begin_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 72 · function

```
iterator_type boost::polygon::polygon_traits_90::begin_points(const T & t)
```

AST · строки 72–75

```
73 Возвращает iterator_type(polygon_90_traits<T>::begin_compact(t), polygon_90_traits<T>::end_compact(t))
```

<a id="sym-1728621"></a>

## boost::polygon::polygon_traits_90::end_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 78 · function

```
iterator_type boost::polygon::polygon_traits_90::end_points(const T & t)
```

AST · строки 78–81

```
79 Возвращает iterator_type(polygon_90_traits<T>::end_compact(t), polygon_90_traits<T>::end_compact(t))
```

<a id="sym-1728622"></a>

## boost::polygon::polygon_traits_90::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 84 · function

```
std::size_t boost::polygon::polygon_traits_90::size(const T & t)
```

AST · строки 84–86

```
85 Возвращает polygon_90_traits<T>::size(t)
```

<a id="sym-1728623"></a>

## boost::polygon::polygon_traits_90::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 89 · function

```
winding_direction boost::polygon::polygon_traits_90::winding(const T & t)
```

AST · строки 89–91

```
90 Возвращает polygon_90_traits<T>::winding(t)
```

<a id="sym-1728624"></a>

## boost::polygon::polygon_with_holes_traits::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 155 · function

```
iterator_holes_type boost::polygon::polygon_with_holes_traits::begin_holes(const T & t)
```

Возвращает результат t.begin_holes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает t.begin_holes()
```

<a id="sym-1728625"></a>

## boost::polygon::polygon_with_holes_traits::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 160 · function

```
iterator_holes_type boost::polygon::polygon_with_holes_traits::end_holes(const T & t)
```

Возвращает результат t.end_holes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает t.end_holes()
```

<a id="sym-1728626"></a>

## boost::polygon::polygon_with_holes_traits::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 165 · function

```
std::size_t boost::polygon::polygon_with_holes_traits::size_holes(const T & t)
```

Возвращает результат t.size_holes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–167

```
166 Возвращает t.size_holes()
```

<a id="sym-1728627"></a>

## boost::polygon::polygon_90_mutable_traits::set_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 175 · function

```
T & boost::polygon::polygon_90_mutable_traits::set_compact(T & t,iT input_begin,iT input_end)
```

Границы Ctags · строки 175–178

```
176 Вызывает t.set_compact(input_begin, input_end)
177 Возвращает t
```

<a id="sym-1728628"></a>

## boost::polygon::polygon_mutable_traits::set_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 187 · function

```
T & boost::polygon::polygon_mutable_traits::set_points(T & t,iT input_begin,iT input_end)
```

Границы Ctags · строки 187–190

```
188 Вызывает t.set(input_begin, input_end)
189 Возвращает t
```

<a id="sym-1728629"></a>

## boost::polygon::polygon_with_holes_mutable_traits::set_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 199 · function

```
T & boost::polygon::polygon_with_holes_mutable_traits::set_holes(T & t,iT inputBegin,iT inputEnd)
```

Границы Ctags · строки 199–202

```
200 Вызывает t.set_holes(inputBegin, inputEnd)
201 Возвращает t
```

<a id="sym-1728630"></a>

## boost::polygon::set_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 377 · function

```
enable_if<typename is_any_mutable_polygon_type<T>::type,T>::type & boost::polygon::set_points(T & t,iT begin_points,iT end_points)
```

AST · строки 377–380

```
378 Вызывает polygon_mutable_traits<T>::set_points(t, begin_points, end_points)
379 Возвращает t
```

<a id="sym-1728631"></a>

## boost::polygon::set_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 394 · function

```
enable_if<typename gtl_or<typename is_mutable_polygon_90_type<T>::type,typename is_mutable_polygon_90_with_holes_type<T>::type>::type,T>::type & boost::polygon::set_compact(T & t,iT begin_compact_coordinates,iT end_compact_coordinates)
```

AST · строки 394–397

```
395 Вызывает polygon_90_mutable_traits<T>::set_compact(t, begin_compact_coordinates, end_compact_coordinates)
396 Возвращает t
```

<a id="sym-1728632"></a>

## boost::polygon::set_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 406 · function

```
boost::polygon::set_compact(T & t,iT begin_compact_coordinates,iT end_compact_coordinates)
```

AST · строки 406–411

```
407 Объявляет — iterator_compact_to_points<iT, point_data<typename polygon_traits<T>::coordinate_type> > itrb(begin_compact_coordinates, end_compact_coordinates), itre(end_compact_coordinates, end_compact_coordinates);
410 Возвращает set_points(t, itrb, itre)
```

<a id="sym-1728633"></a>

## boost::polygon::set_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 416 · function

```
enable_if<typename is_any_mutable_polygon_with_holes_type<T>::type,T>::type & boost::polygon::set_holes(T & t,iT begin_holes,iT end_holes)
```

AST · строки 416–419

```
417 Вызывает polygon_with_holes_mutable_traits<T>::set_holes(t, begin_holes, end_holes)
418 Возвращает t
```

<a id="sym-1728634"></a>

## boost::polygon::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 424 · function

```
polygon_90_traits<T>::compact_iterator_type boost::polygon::begin_compact(const T & polygon,typename enable_if<typename gtl_and<typename is_polygon_with_holes_type<T>::type,typename gtl_same_type<typename geometry_domain<typename geometry_concept<T>::type>::type,manhattan_domain>::type>::type>::type * =0)
```

AST · строки 424–431

```
430 Возвращает polygon_90_traits<T>::begin_compact(polygon)
```

<a id="sym-1728635"></a>

## boost::polygon::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 436 · function

```
polygon_90_traits<T>::compact_iterator_type boost::polygon::end_compact(const T & polygon,typename enable_if<typename gtl_and<typename is_polygon_with_holes_type<T>::type,typename gtl_same_type<typename geometry_domain<typename geometry_concept<T>::type>::type,manhattan_domain>::type>::type>::type * =0)
```

AST · строки 436–443

```
442 Возвращает polygon_90_traits<T>::end_compact(polygon)
```

<a id="sym-1728636"></a>

## boost::polygon::begin_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 450 · function

```
enable_if<typename gtl_if<typename is_polygon_with_holes_type<T>::type>::type,typename polygon_traits<T>::iterator_type>::type boost::polygon::begin_points(const T & polygon)
```

AST · строки 450–452

```
451 Возвращает polygon_traits<T>::begin_points(polygon)
```

<a id="sym-1728637"></a>

## boost::polygon::end_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 459 · function

```
enable_if<typename gtl_if<typename is_polygon_with_holes_type<T>::type>::type,typename polygon_traits<T>::iterator_type>::type boost::polygon::end_points(const T & polygon)
```

AST · строки 459–461

```
460 Возвращает polygon_traits<T>::end_points(polygon)
```

<a id="sym-1728638"></a>

## boost::polygon::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 467 · function

```
enable_if<typename is_polygon_with_holes_type<T>::type,std::size_t>::type boost::polygon::size(const T & polygon)
```

AST · строки 467–469

```
468 Возвращает polygon_traits<T>::size(polygon)
```

<a id="sym-1728639"></a>

## boost::polygon::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 476 · function

```
enable_if<typename gtl_if<typename is_polygon_with_holes_type<T>::type>::type,typename polygon_with_holes_traits<T>::iterator_holes_type>::type boost::polygon::begin_holes(const T & polygon)
```

AST · строки 476–478

```
477 Возвращает polygon_with_holes_traits<T>::begin_holes(polygon)
```

<a id="sym-1728640"></a>

## boost::polygon::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 485 · function

```
enable_if<typename gtl_if<typename is_polygon_with_holes_type<T>::type>::type,typename polygon_with_holes_traits<T>::iterator_holes_type>::type boost::polygon::end_holes(const T & polygon)
```

AST · строки 485–487

```
486 Возвращает polygon_with_holes_traits<T>::end_holes(polygon)
```

<a id="sym-1728641"></a>

## boost::polygon::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 493 · function

```
enable_if<typename is_polygon_with_holes_type<T>::type,std::size_t>::type boost::polygon::size_holes(const T & polygon)
```

AST · строки 493–495

```
494 Возвращает polygon_with_holes_traits<T>::size_holes(polygon)
```

<a id="sym-1728642"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 502 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_type<T1>::type,typename is_polygon_type<T2>::type>::type,T1>::type & boost::polygon::assign(T1 & lvalue,const T2 & rvalue)
```

AST · строки 502–506

```
503 Вызывает polygon_mutable_traits<T1>::set_points(lvalue, polygon_traits<T2>::begin_points(rvalue), polygon_traits<T2>::end_points(rvalue))
505 Возвращает lvalue
```

<a id="sym-1728643"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 513 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_with_holes_type<T1>::type,typename is_polygon_with_holes_type<T2>::type>::type,T1>::type & boost::polygon::assign(T1 & lvalue,const T2 & rvalue)
```

AST · строки 513–519

```
514 Вызывает polygon_mutable_traits<T1>::set_points(lvalue, polygon_traits<T2>::begin_points(rvalue), polygon_traits<T2>::end_points(rvalue))
516 Вызывает polygon_with_holes_mutable_traits<T1>::set_holes(lvalue, polygon_with_holes_traits<T2>::begin_holes(rvalue), polygon_with_holes_traits<T2>::end_holes(rvalue))
518 Возвращает lvalue
```

<a id="sym-1728644"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 524 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_45_type<T1>::type,typename is_polygon_45_type<T2>::type>::type,T1>::type & boost::polygon::assign(T1 & lvalue,const T2 & rvalue)
```

AST · строки 524–528

```
525 Вызывает polygon_mutable_traits<T1>::set_points(lvalue, polygon_traits<T2>::begin_points(rvalue), polygon_traits<T2>::end_points(rvalue))
527 Возвращает lvalue
```

<a id="sym-1728645"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 535 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_45_with_holes_type<T1>::type,typename is_polygon_45_with_holes_type<T2>::type>::type,T1>::type & boost::polygon::assign(T1 & lvalue,const T2 & rvalue)
```

AST · строки 535–541

```
536 Вызывает polygon_mutable_traits<T1>::set_points(lvalue, polygon_traits<T2>::begin_points(rvalue), polygon_traits<T2>::end_points(rvalue))
538 Вызывает polygon_with_holes_mutable_traits<T1>::set_holes(lvalue, polygon_with_holes_traits<T2>::begin_holes(rvalue), polygon_with_holes_traits<T2>::end_holes(rvalue))
540 Возвращает lvalue
```

<a id="sym-1728646"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 548 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_90_type<T1>::type,typename is_polygon_90_type<T2>::type>::type,T1>::type & boost::polygon::assign(T1 & lvalue,const T2 & rvalue)
```

AST · строки 548–552

```
549 Вызывает polygon_90_mutable_traits<T1>::set_compact(lvalue, polygon_90_traits<T2>::begin_compact(rvalue), polygon_90_traits<T2>::end_compact(rvalue))
551 Возвращает lvalue
```

<a id="sym-1728647"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 559 · function

```
enable_if<typename gtl_and<typename is_mutable_polygon_90_with_holes_type<T1>::type,typename is_polygon_90_with_holes_type<T2>::type>::type,T1>::type & boost::polygon::assign(T1 & lvalue,const T2 & rvalue)
```

AST · строки 559–565

```
560 Вызывает polygon_90_mutable_traits<T1>::set_compact(lvalue, polygon_90_traits<T2>::begin_compact(rvalue), polygon_90_traits<T2>::end_compact(rvalue))
562 Вызывает polygon_with_holes_mutable_traits<T1>::set_holes(lvalue, polygon_with_holes_traits<T2>::begin_holes(rvalue), polygon_with_holes_traits<T2>::end_holes(rvalue))
564 Возвращает lvalue
```

<a id="sym-1728648"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 572 · function

```
boost::polygon::assign(T1 & polygon,const T2 & rect)
```

AST · строки 572–577

```
573 Операция — typedef point_data<typename polygon_traits<T1>::coordinate_type> PT;
574 Объявляет — PT points[4] = {PT(xl(rect), yl(rect)), PT(xh(rect), yl(rect)), PT(xh(rect), yh(rect)), PT(xl(rect), yh(rect))};
575 Вызывает set_points(polygon, points, points+4)
576 Возвращает polygon
```

<a id="sym-1728649"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 584 · function

```
boost::polygon::convolve(polygon_type & polygon,const point_type & point)
```

AST · строки 584–595

```
585 Объявляет — std::vector<typename polygon_90_traits<polygon_type>::coordinate_type> coords;
586 Вызывает coords.reserve(::boost::polygon::size(polygon))
587 Объявляет — bool pingpong = true;
588 Цикл — for(typename polygon_90_traits<polygon_type>::compact_iterator_type iter = begin_compact(polygon); iter != end_compact(polygon); ++iter)
590   Вызывает coords.push_back((*iter) + (pingpong ? x(point) : y(point)))
591   Записывает в pingpong значение !pingpong
593 Вызывает polygon_90_mutable_traits<polygon_type>::set_compact(polygon, coords.begin(), coords.end())
594 Возвращает polygon
```

<a id="sym-1728650"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 604 · function

```
boost::polygon::convolve(polygon_type & polygon,const point_type & point)
```

AST · строки 604–614

```
605 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
606 Вызывает points.reserve(::boost::polygon::size(polygon))
607 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
609   Вызывает points.push_back(*iter)
610   Вызывает convolve(points.back(), point)
612 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
613 Возвращает polygon
```

<a id="sym-1728651"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 622 · function

```
boost::polygon::convolve(polygon_type & polygon,const point_type & point)
```

AST · строки 622–637

```
623 Операция — typedef typename polygon_with_holes_traits<polygon_type>::hole_type hole_type;
624 Объявляет — hole_type h;
625 Вызывает set_points(h, begin_points(polygon), end_points(polygon))
626 Вызывает convolve(h, point)
627 Объявляет — std::vector<hole_type> holes;
628 Вызывает holes.reserve(size_holes(polygon))
629 Цикл — for(typename polygon_with_holes_traits<polygon_type>::iterator_holes_type itr = begin_holes(polygon); itr != end_holes(polygon); ++itr)
631   Вызывает holes.push_back(*itr)
632   Вызывает convolve(holes.back(), point)
634 Вызывает assign(polygon, h)
635 Вызывает set_holes(polygon, holes.begin(), holes.end())
636 Возвращает polygon
```

<a id="sym-1728652"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 642 · function

```
enable_if<typename is_any_mutable_polygon_type<T>::type,T>::type & boost::polygon::move(T & polygon,orientation_2d orient,typename polygon_traits<T>::coordinate_type displacement)
```

AST · строки 642–646

```
643 Операция — typedef typename polygon_traits<T>::coordinate_type Unit;
644 Если (orient == HORIZONTAL)
644   Возвращает convolve(polygon, point_data<Unit>(displacement, Unit(0)))
645 Возвращает convolve(polygon, point_data<Unit>(Unit(0), displacement))
```

<a id="sym-1728653"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 656 · function

```
enable_if<typename is_any_mutable_polygon_without_holes_type<polygon_type>::type,polygon_type>::type & boost::polygon::transform(polygon_type & polygon,const transform_type & tr)
```

AST · строки 656–666

```
657 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
658 Вызывает points.reserve(::boost::polygon::size(polygon))
659 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
661   Вызывает points.push_back(*iter)
662   Вызывает transform(points.back(), tr)
664 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
665 Возвращает polygon
```

<a id="sym-1728654"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 671 · function

```
enable_if<typename is_any_mutable_polygon_with_holes_type<T>::type,T>::type & boost::polygon::transform(T & polygon,const transform_type & tr)
```

AST · строки 671–686

```
672 Операция — typedef typename polygon_with_holes_traits<T>::hole_type hole_type;
673 Объявляет — hole_type h;
674 Вызывает set_points(h, begin_points(polygon), end_points(polygon))
675 Вызывает transform(h, tr)
676 Объявляет — std::vector<hole_type> holes;
677 Вызывает holes.reserve(size_holes(polygon))
678 Цикл — for(typename polygon_with_holes_traits<T>::iterator_holes_type itr = begin_holes(polygon); itr != end_holes(polygon); ++itr)
680   Вызывает holes.push_back(*itr)
681   Вызывает transform(holes.back(), tr)
683 Вызывает assign(polygon, h)
684 Вызывает set_holes(polygon, holes.begin(), holes.end())
685 Возвращает polygon
```

<a id="sym-1728655"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 690 · function

```
enable_if<typename is_any_mutable_polygon_without_holes_type<polygon_type>::type,polygon_type>::type & boost::polygon::scale_up(polygon_type & polygon,typename coordinate_traits<typename polygon_traits<polygon_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 690–700

```
691 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
692 Вызывает points.reserve(::boost::polygon::size(polygon))
693 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
695   Вызывает points.push_back(*iter)
696   Вызывает scale_up(points.back(), factor)
698 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
699 Возвращает polygon
```

<a id="sym-1728656"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 704 · function

```
enable_if<typename is_any_mutable_polygon_with_holes_type<T>::type,T>::type & boost::polygon::scale_up(T & polygon,typename coordinate_traits<typename polygon_traits<T>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 704–719

```
705 Операция — typedef typename polygon_with_holes_traits<T>::hole_type hole_type;
706 Объявляет — hole_type h;
707 Вызывает set_points(h, begin_points(polygon), end_points(polygon))
708 Вызывает scale_up(h, factor)
709 Объявляет — std::vector<hole_type> holes;
710 Вызывает holes.reserve(size_holes(polygon))
711 Цикл — for(typename polygon_with_holes_traits<T>::iterator_holes_type itr = begin_holes(polygon); itr != end_holes(polygon); ++itr)
713   Вызывает holes.push_back(*itr)
714   Вызывает scale_up(holes.back(), factor)
716 Вызывает assign(polygon, h)
717 Вызывает set_holes(polygon, holes.begin(), holes.end())
718 Возвращает polygon
```

<a id="sym-1728657"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 729 · function

```
boost::polygon::scale_down(polygon_type & polygon,typename coordinate_traits<typename polygon_traits<polygon_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 729–739

```
730 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
731 Вызывает points.reserve(::boost::polygon::size(polygon))
732 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
734   Вызывает points.push_back(*iter)
735   Вызывает scale_down(points.back(), factor)
737 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
738 Возвращает polygon
```

<a id="sym-1728658"></a>

## boost::polygon::local_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 742 · function

```
Unit boost::polygon::local_abs(Unit value)
```

AST · строки 742–742

```
742 Возвращает value < 0 ? (Unit)-value : value
```

<a id="sym-1728659"></a>

## boost::polygon::snap_point_vector_to_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 745 · function

```
void boost::polygon::snap_point_vector_to_45(std::vector<point_data<Unit>> & pts)
```

AST · строки 745–821

```
746 Операция — typedef point_data<Unit> Point;
747 Если (pts.size() < 3)
747   Вызывает pts.clear()
747   Завершает вызов без значения
748 Объявляет — typename std::vector<point_data<Unit> >::iterator endLocation = std::unique(pts.begin(), pts.end());
749 Если (endLocation != pts.end())
750   Вызывает pts.resize(endLocation - pts.begin())
752 Если (pts.back() == pts[0])
752   Вызывает pts.pop_back()
754 Объявляет — int numPts = pts.size();
755 Объявляет — bool wrap_around = false;
756 Цикл — for(int i = 0; i < numPts; ++i)
757   Объявляет — Point& pt1 = pts[i];
758   Объявляет — Point& pt2 = pts[(i + 1) % numPts];
759   Объявляет — Point& pt3 = pts[(i + 2) % numPts];
761   Объявляет — Unit deltax = x(pt2) - x(pt1);
762   Объявляет — Unit deltay = y(pt2) - y(pt1);
763   Если (deltax && deltay && local_abs(deltax) != local_abs(deltay))
766     Объявляет — Unit ndx = x(pt3) - x(pt2);
767     Объявляет — Unit ndy = y(pt3) - y(pt2);
768     Если (ndx && ndy)
769       Объявляет — Unit diff = local_abs(local_abs(deltax) - local_abs(deltay));
770       Объявляет — Unit halfdiff = diff/2;
771       Если ((deltax > 0 && deltay > 0) || (deltax < 0 && deltay < 0))
774         Если (local_abs(deltax + halfdiff + (diff % 2)) == local_abs(deltay - halfdiff))
776           Вызывает x(pt2, x(pt2) + halfdiff + (diff % 2))
777           Вызывает y(pt2, y(pt2) - halfdiff)
778         Иначе
778           Если (local_abs(deltax - halfdiff - (diff % 2)) == local_abs(deltay + halfdiff))
780             Вызывает x(pt2, x(pt2) - halfdiff - (diff % 2))
781             Вызывает y(pt2, y(pt2) + halfdiff)
782           Иначе
785       Иначе
787         Если (local_abs(deltax + halfdiff + (diff % 2)) == local_abs(deltay + halfdiff))
789           Вызывает x(pt2, x(pt2) + halfdiff + (diff % 2))
790           Вызывает y(pt2, y(pt2) + halfdiff)
791         Иначе
791           Если (local_abs(deltax - halfdiff - (diff % 2)) == local_abs(deltay - halfdiff))
793             Вызывает x(pt2, x(pt2) - halfdiff - (diff % 2))
794             Вызывает y(pt2, y(pt2) - halfdiff)
795           Иначе
799       Если (i == numPts - 1 && (diff % 2))
801         Если (!wrap_around)
802           Записывает в wrap_around значение true
803           Записывает в i значение -1
806     Иначе
806       Если (ndx)
809         Объявляет — Unit newDeltaX = local_abs(deltay);
810         Если (deltax < 0)
810           Обновляет newDeltaX операцией *= с -1
811         Вызывает x(pt2, x(pt1) + newDeltaX)
812       Иначе
815         Объявляет — Unit newDeltaY = local_abs(deltax);
816         Если (deltay < 0)
816           Обновляет newDeltaY операцией *= с -1
817         Вызывает y(pt2, y(pt1) + newDeltaY)
```

<a id="sym-1728660"></a>

## boost::polygon::snap_to_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 825 · function

```
enable_if<typename is_any_mutable_polygon_without_holes_type<polygon_type>::type,polygon_type>::type & boost::polygon::snap_to_45(polygon_type & polygon)
```

AST · строки 825–835

```
826 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
827 Вызывает points.reserve(::boost::polygon::size(polygon))
828 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
830   Вызывает points.push_back(*iter)
832 Вызывает snap_point_vector_to_45(points)
833 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
834 Возвращает polygon
```

<a id="sym-1728661"></a>

## boost::polygon::snap_to_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 839 · function

```
enable_if<typename is_any_mutable_polygon_with_holes_type<polygon_type>::type,polygon_type>::type & boost::polygon::snap_to_45(polygon_type & polygon)
```

AST · строки 839–854

```
840 Операция — typedef typename polygon_with_holes_traits<polygon_type>::hole_type hole_type;
841 Объявляет — hole_type h;
842 Вызывает set_points(h, begin_points(polygon), end_points(polygon))
843 Вызывает snap_to_45(h)
844 Объявляет — std::vector<hole_type> holes;
845 Вызывает holes.reserve(size_holes(polygon))
846 Цикл — for(typename polygon_with_holes_traits<polygon_type>::iterator_holes_type itr = begin_holes(polygon); itr != end_holes(polygon); ++itr)
848   Вызывает holes.push_back(*itr)
849   Вызывает snap_to_45(holes.back())
851 Вызывает assign(polygon, h)
852 Вызывает set_holes(polygon, holes.begin(), holes.end())
853 Возвращает polygon
```

<a id="sym-1728662"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 864 · function

```
boost::polygon::scale_down(polygon_type & polygon,typename coordinate_traits<typename polygon_traits<polygon_type>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 864–875

```
865 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
866 Вызывает points.reserve(::boost::polygon::size(polygon))
867 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
869   Вызывает points.push_back(*iter)
870   Вызывает scale_down(points.back(), factor)
872 Вызывает snap_point_vector_to_45(points)
873 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
874 Возвращает polygon
```

<a id="sym-1728663"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 879 · function

```
enable_if<typename is_any_mutable_polygon_with_holes_type<T>::type,T>::type & boost::polygon::scale_down(T & polygon,typename coordinate_traits<typename polygon_traits<T>::coordinate_type>::unsigned_area_type factor)
```

AST · строки 879–894

```
880 Операция — typedef typename polygon_with_holes_traits<T>::hole_type hole_type;
881 Объявляет — hole_type h;
882 Вызывает set_points(h, begin_points(polygon), end_points(polygon))
883 Вызывает scale_down(h, factor)
884 Объявляет — std::vector<hole_type> holes;
885 Вызывает holes.reserve(size_holes(polygon))
886 Цикл — for(typename polygon_with_holes_traits<T>::iterator_holes_type itr = begin_holes(polygon); itr != end_holes(polygon); ++itr)
888   Вызывает holes.push_back(*itr)
889   Вызывает scale_down(holes.back(), factor)
891 Вызывает assign(polygon, h)
892 Вызывает set_holes(polygon, holes.begin(), holes.end())
893 Возвращает polygon
```

<a id="sym-1728664"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 904 · function

```
boost::polygon::scale(polygon_type & polygon,double factor)
```

AST · строки 904–914

```
905 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
906 Вызывает points.reserve(::boost::polygon::size(polygon))
907 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
909   Вызывает points.push_back(*iter)
910   Вызывает scale(points.back(), anisotropic_scale_factor<double>(factor, factor))
912 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
913 Возвращает polygon
```

<a id="sym-1728665"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 919 · function

```
polygon_type & boost::polygon::scale(polygon_type & polygon,double factor,typename enable_if<typename gtl_and<typename is_any_mutable_polygon_without_holes_type<polygon_type>::type,typename gtl_same_type<forty_five_domain,typename geometry_domain<typename geometry_concept<polygon_type>::type>::type>::type>::type>::type * =0)
```

AST · строки 919–936

```
926 Объявляет — std::vector<typename std::iterator_traits<typename polygon_traits<polygon_type>::iterator_type>::value_type> points;
927 Вызывает points.reserve(::boost::polygon::size(polygon))
928 Цикл — for(typename polygon_traits<polygon_type>::iterator_type iter = begin_points(polygon); iter != end_points(polygon); ++iter)
930   Вызывает points.push_back(*iter)
931   Вызывает scale(points.back(), anisotropic_scale_factor<double>(factor, factor))
933 Вызывает snap_point_vector_to_45(points)
934 Вызывает polygon_mutable_traits<polygon_type>::set_points(polygon, points.begin(), points.end())
935 Возвращает polygon
```

<a id="sym-1728666"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 940 · function

```
T & boost::polygon::scale(T & polygon,double factor,typename enable_if<typename is_any_mutable_polygon_with_holes_type<T>::type>::type * =0)
```

AST · строки 940–957

```
943 Операция — typedef typename polygon_with_holes_traits<T>::hole_type hole_type;
944 Объявляет — hole_type h;
945 Вызывает set_points(h, begin_points(polygon), end_points(polygon))
946 Вызывает scale(h, factor)
947 Объявляет — std::vector<hole_type> holes;
948 Вызывает holes.reserve(size_holes(polygon))
949 Цикл — for(typename polygon_with_holes_traits<T>::iterator_holes_type itr = begin_holes(polygon); itr != end_holes(polygon); ++itr)
951   Вызывает holes.push_back(*itr)
952   Вызывает scale(holes.back(), factor)
954 Вызывает assign(polygon, h)
955 Вызывает set_holes(polygon, holes.begin(), holes.end())
956 Возвращает polygon
```

<a id="sym-1728667"></a>

## boost::polygon::point_sequence_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 961 · function

```
area_type boost::polygon::point_sequence_area(iterator_type begin_range,iterator_type end_range)
```

AST · строки 961–999

```
962 Операция — typedef typename std::iterator_traits<iterator_type>::value_type point_type;
963 Если (begin_range == end_range)
963   Возвращает area_type(0)
964 Объявляет — point_type first = *begin_range;
965 Объявляет — point_type previous = first;
966 Операция — ++begin_range
968 Объявляет — area_type y_base = (area_type)y(first);
971 Объявляет — area_type area(0);
972 Цикл с условием — while (begin_range != end_range)
973   Объявляет — area_type x1 = (area_type)x(previous);
974   Объявляет — area_type x2 = (area_type)x(*begin_range);
975   Ветка препроцессора — #ifdef BOOST_POLYGON_ICC
976     Операция — #pragma warning (push)
977     Операция — #pragma warning (disable:1572)
979   Если (x1 != x2)
980     Ветка препроцессора — #ifdef BOOST_POLYGON_ICC
981       Операция — #pragma warning (pop)
984     Обновляет area операцией += с (x2 - x1) * (((area_type)y(*begin_range) - y_base) + ((area_type)y(previous) - y_base)) / 2
987   Записывает в previous значение *begin_range
989   Операция — ++begin_range
992 Если (!equivalence(first, previous))
993   Объявляет — area_type x1 = (area_type)x(previous);
994   Объявляет — area_type x2 = (area_type)x(first);
995   Обновляет area операцией += с (x2 - x1) * (((area_type)y(first) - y_base) + ((area_type)y(previous) - y_base)) / 2
998 Возвращает area
```

<a id="sym-1728668"></a>

## boost::polygon::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1006 · function

```
boost::polygon::area(const T & polygon)
```

AST · строки 1006–1022

```
1007 Операция — typedef typename area_type_by_domain< typename geometry_domain<typename geometry_concept<T>::type>::type, typename polygon_traits<T>::coordinate_type>::type area_type;
1009 Объявляет — area_type retval = point_sequence_area<typename polygon_traits<T>::iterator_type, area_type> (begin_points(polygon), end_points(polygon));
1011 Если (retval < 0)
1011   Обновляет retval операцией *= с -1
1012 Цикл — for(typename polygon_with_holes_traits<T>::iterator_holes_type itr = polygon_with_holes_traits<T>::begin_holes(polygon); itr != polygon_with_holes_traits<T>::end_holes(polygon); ++itr)
1015   Объявляет — area_type tmp_area = point_sequence_area <typename polygon_traits<typename polygon_with_holes_traits<T>::hole_type>::iterator_type, area_type> (begin_points(*itr), end_points(*itr));
1018   Если (tmp_area < 0)
1018     Обновляет tmp_area операцией *= с -1
1019   Обновляет retval операцией -= с tmp_area
1021 Возвращает retval
```

<a id="sym-1728669"></a>

## boost::polygon::point_sequence_is_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1025 · function

```
bool boost::polygon::point_sequence_is_45(iT itr,iT itr_end)
```

AST · строки 1025–1048

```
1026 Операция — typedef typename std::iterator_traits<iT>::value_type Point;
1027 Операция — typedef typename point_traits<Point>::coordinate_type Unit;
1028 Если (itr == itr_end)
1028   Возвращает true
1029 Объявляет — Point firstPt = *itr;
1030 Объявляет — Point prevPt = firstPt;
1031 Операция — ++itr
1032 Цикл с условием — while(itr != itr_end)
1033   Объявляет — Point pt = *itr;
1034   Объявляет — Unit deltax = x(pt) - x(prevPt);
1035   Объявляет — Unit deltay = y(pt) - y(prevPt);
1036   Если (deltax && deltay && local_abs(deltax) != local_abs(deltay))
1038     Возвращает false
1039   Записывает в prevPt значение pt
1040   Операция — ++itr
1042 Объявляет — Unit deltax = x(firstPt) - x(prevPt);
1043 Объявляет — Unit deltay = y(firstPt) - y(prevPt);
1044 Если (deltax && deltay && local_abs(deltax) != local_abs(deltay))
1046   Возвращает false
1047 Возвращает true
```

<a id="sym-1728670"></a>

## boost::polygon::is_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1052 · function

```
enable_if<typename is_polygon_with_holes_type<polygon_type>::type,bool>::type boost::polygon::is_45(const polygon_type & polygon)
```

AST · строки 1052–1062

```
1053 Объявляет — typename polygon_traits<polygon_type>::iterator_type itr = begin_points(polygon), itr_end = end_points(polygon);
1054 Если (!point_sequence_is_45(itr, itr_end))
1054   Возвращает false
1055 Объявляет — typename polygon_with_holes_traits<polygon_type>::iterator_holes_type itrh = begin_holes(polygon), itrh_end = end_holes(polygon);
1056 Операция — typedef typename polygon_with_holes_traits<polygon_type>::hole_type hole_type;
1057 Цикл — for(; itrh != itrh_end; ++ itrh)
1058   Объявляет — typename polygon_traits<hole_type>::iterator_type itr1 = begin_points(polygon), itr1_end = end_points(polygon);
1059   Если (!point_sequence_is_45(itr1, itr1_end))
1059     Возвращает false
1061 Возвращает true
```

<a id="sym-1728671"></a>

## boost::polygon::point_sequence_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1065 · function

```
distance_type boost::polygon::point_sequence_distance(iterator_type itr,iterator_type itr_end)
```

AST · строки 1065–1081

```
1066 Операция — typedef distance_type Unit;
1067 Операция — typedef iterator_type iterator;
1068 Операция — typedef typename std::iterator_traits<iterator>::value_type point_type;
1069 Объявляет — Unit return_value = Unit(0);
1070 Объявляет — point_type previous_point, first_point;
1071 Если (itr == itr_end)
1071   Возвращает return_value
1072 Записывает в previous_point значение first_point = *itr
1073 Операция — ++itr
1074 Цикл — for( ; itr != itr_end; ++itr)
1075   Объявляет — point_type current_point = *itr;
1076   Обновляет return_value операцией += с (Unit)euclidean_distance(current_point, previous_point)
1077   Записывает в previous_point значение current_point
1079 Обновляет return_value операцией += с (Unit)euclidean_distance(previous_point, first_point)
1080 Возвращает return_value
```

<a id="sym-1728672"></a>

## boost::polygon::perimeter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1086 · function

```
distance_type_by_domain<typename geometry_domain<typename geometry_concept<T>::type>::type,typename polygon_traits<T>::coordinate_type>::type boost::polygon::perimeter(const T & polygon,typename enable_if<typename is_polygon_with_holes_type<T>::type>::type * =0)
```

AST · строки 1086–1102

```
1090 Операция — typedef typename distance_type_by_domain <typename geometry_domain<typename geometry_concept<T>::type>::type, typename polygon_traits<T>::coordinate_type>::type Unit;
1092 Операция — typedef typename polygon_traits<T>::iterator_type iterator;
1093 Объявляет — iterator itr = begin_points(polygon);
1094 Объявляет — iterator itr_end = end_points(polygon);
1095 Объявляет — Unit return_value = point_sequence_distance<Unit, iterator>(itr, itr_end);
1096 Цикл — for(typename polygon_with_holes_traits<T>::iterator_holes_type itr_holes = begin_holes(polygon); itr_holes != end_holes(polygon); ++itr_holes)
1098   Операция — typedef typename polygon_traits<typename polygon_with_holes_traits<T>::hole_type>::iterator_type hitertype;
1099   Обновляет return_value операцией += с point_sequence_distance<Unit, hitertype>(begin_points(*itr_holes), end_points(*itr_holes))
1101 Возвращает return_value
```

<a id="sym-1728673"></a>

## boost::polygon::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1107 · function

```
enable_if<typename is_polygon_with_holes_type<T>::type,direction_1d>::type boost::polygon::winding(const T & polygon)
```

AST · строки 1107–1116

```
1108 Объявляет — winding_direction wd = polygon_traits<T>::winding(polygon);
1109 Если (wd != unknown_winding)
1110   Возвращает wd == clockwise_winding ? CLOCKWISE: COUNTERCLOCKWISE
1112 Операция — typedef typename area_type_by_domain< typename geometry_domain<typename geometry_concept<T>::type>::type, typename polygon_traits<T>::coordinate_type>::type area_type;
1114 Возвращает point_sequence_area<typename polygon_traits<T>::iterator_type, area_type>(begin_points(polygon), end_points(polygon)) < 0 ? COUNTERCLOCKWISE : CLOCKWISE
```

<a id="sym-1728674"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1128 · function

```
boost::polygon::contains(const T & polygon,const input_point_type & point,bool consider_touch=true)
```

AST · строки 1128–1178

```
1132 Операция — typedef T polygon_type;
1133 Операция — typedef typename polygon_traits<polygon_type>::coordinate_type coordinate_type;
1134 Операция — typedef typename polygon_traits<polygon_type>::iterator_type iterator;
1135 Операция — typedef typename std::iterator_traits<iterator>::value_type point_type;
1136 Объявляет — coordinate_type point_x = x(point);
1137 Объявляет — coordinate_type point_y = y(point);
1145 Объявляет — int num_full_intersections = 0;
1146 Объявляет — int num_half_intersections = 0;
1147 Цикл — for (iterator iter = begin_points(polygon); iter != end_points(polygon);)
1148   Объявляет — point_type curr_point = *iter;
1149   Операция — ++iter
1150   Объявляет — point_type next_point = (iter == end_points(polygon)) ? *begin_points(polygon) : *iter;
1151   Если (x(curr_point) == x(next_point))
1152     Если (x(curr_point) > point_x)
1153       Переходит к следующей итерации — continue;
1155     Объявляет — coordinate_type min_y = (std::min)(y(curr_point), y(next_point));
1156     Объявляет — coordinate_type max_y = (std::max)(y(curr_point), y(next_point));
1157     Если (point_y > min_y && point_y < max_y)
1158       Если (x(curr_point) == point_x)
1159         Возвращает consider_touch
1161       Операция — ++num_full_intersections
1163     Если (point_y == min_y || point_y == max_y)
1164       Обновляет num_half_intersections операцией += с (y(curr_point) < y(next_point) ? 1 : -1)
1166   Иначе
1167     Объявляет — coordinate_type min_x = (std::min)(x(curr_point), x(next_point));
1168     Объявляет — coordinate_type max_x = (std::max)(x(curr_point), x(next_point));
1169     Если (point_x >= min_x && point_x <= max_x)
1170       Если (y(curr_point) == point_y)
1171         Возвращает consider_touch
1176 Объявляет — int total_intersections = num_full_intersections + (num_half_intersections >> 1);
1177 Возвращает total_intersections & 1
```

<a id="sym-1728675"></a>

## boost::polygon::edge_utils::less_point::less_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1191 · function

```
boost::polygon::edge_utils::less_point::less_point()
```

AST · строки 1191–1191

```
1191 Пустое тело функции.
```

<a id="sym-1728676"></a>

## boost::polygon::edge_utils::less_point::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1192 · function

```
bool boost::polygon::edge_utils::less_point::operator () (const Point & pt1,const Point & pt2) const
```

AST · строки 1192–1198

```
1193 Если (pt1.get(HORIZONTAL) < pt2.get(HORIZONTAL))
1193   Возвращает true
1194 Если (pt1.get(HORIZONTAL) == pt2.get(HORIZONTAL))
1195   Если (pt1.get(VERTICAL) < pt2.get(VERTICAL))
1195     Возвращает true
1197 Возвращает false
```

<a id="sym-1728677"></a>

## boost::polygon::edge_utils::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1201 · function

```
bool boost::polygon::edge_utils::between(Point pt,Point pt1,Point pt2)
```

AST · строки 1201–1206

```
1202 Объявляет — less_point lp;
1203 Если (lp(pt1, pt2))
1204   Возвращает lp(pt, pt2) && lp(pt1, pt)
1205 Возвращает lp(pt, pt1) && lp(pt2, pt)
```

<a id="sym-1728678"></a>

## boost::polygon::edge_utils::equal_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1209 · function

```
bool boost::polygon::edge_utils::equal_slope(area_type dx1,area_type dy1,area_type dx2,area_type dy2)
```

AST · строки 1209–1220

```
1210 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type unsigned_product_type;
1211 Объявляет — unsigned_product_type cross_1 = (unsigned_product_type)(dx2 < 0 ? -dx2 :dx2) * (unsigned_product_type)(dy1 < 0 ? -dy1 : dy1);
1212 Объявляет — unsigned_product_type cross_2 = (unsigned_product_type)(dx1 < 0 ? -dx1 :dx1) * (unsigned_product_type)(dy2 < 0 ? -dy2 : dy2);
1213 Объявляет — int dx1_sign = dx1 < 0 ? -1 : 1;
1214 Объявляет — int dx2_sign = dx2 < 0 ? -1 : 1;
1215 Объявляет — int dy1_sign = dy1 < 0 ? -1 : 1;
1216 Объявляет — int dy2_sign = dy2 < 0 ? -1 : 1;
1217 Объявляет — int cross_1_sign = dx2_sign * dy1_sign;
1218 Объявляет — int cross_2_sign = dx1_sign * dy2_sign;
1219 Возвращает cross_1 == cross_2 && (cross_1_sign == cross_2_sign || cross_1 == 0)
```

<a id="sym-1728679"></a>

## boost::polygon::edge_utils::equal_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1222 · function

```
bool boost::polygon::edge_utils::equal_slope(const Unit & x,const Unit & y,const Point & pt1,const Point & pt2)
```

AST · строки 1222–1231

```
1224 Объявляет — const Point* pts[2] = {&pt1, &pt2};
1225 Операция — typedef typename coordinate_traits<Unit>::manhattan_area_type at;
1226 Объявляет — at dy2 = (at)pts[1]->get(VERTICAL) - (at)y;
1227 Объявляет — at dy1 = (at)pts[0]->get(VERTICAL) - (at)y;
1228 Объявляет — at dx2 = (at)pts[1]->get(HORIZONTAL) - (at)x;
1229 Объявляет — at dx1 = (at)pts[0]->get(HORIZONTAL) - (at)x;
1230 Возвращает equal_slope(dx1, dy1, dx2, dy2)
```

<a id="sym-1728680"></a>

## boost::polygon::edge_utils::less_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1234 · function

```
bool boost::polygon::edge_utils::less_slope(area_type dx1,area_type dy1,area_type dx2,area_type dy2)
```

AST · строки 1234–1263

```
1236 Если (dx1 < 0)
1237   Обновляет dy1 операцией *= с -1
1238   Обновляет dx1 операцией *= с -1
1239 Иначе
1239   Если (dx1 == 0)
1241     Возвращает false
1243 Если (dx2 < 0)
1244   Обновляет dy2 операцией *= с -1
1245   Обновляет dx2 операцией *= с -1
1246 Иначе
1246   Если (dx2 == 0)
1248     Возвращает dx1 != 0
1250 Операция — typedef typename coordinate_traits<Unit>::unsigned_area_type unsigned_product_type;
1251 Объявляет — unsigned_product_type cross_1 = (unsigned_product_type)(dx2 < 0 ? -dx2 :dx2) * (unsigned_product_type)(dy1 < 0 ? -dy1 : dy1);
1252 Объявляет — unsigned_product_type cross_2 = (unsigned_product_type)(dx1 < 0 ? -dx1 :dx1) * (unsigned_product_type)(dy2 < 0 ? -dy2 : dy2);
1253 Объявляет — int dx1_sign = dx1 < 0 ? -1 : 1;
1254 Объявляет — int dx2_sign = dx2 < 0 ? -1 : 1;
1255 Объявляет — int dy1_sign = dy1 < 0 ? -1 : 1;
1256 Объявляет — int dy2_sign = dy2 < 0 ? -1 : 1;
1257 Объявляет — int cross_1_sign = dx2_sign * dy1_sign;
1258 Объявляет — int cross_2_sign = dx1_sign * dy2_sign;
1259 Если (cross_1_sign < cross_2_sign)
1259   Возвращает true
1260 Если (cross_2_sign < cross_1_sign)
1260   Возвращает false
1261 Если (cross_1_sign == -1)
1261   Возвращает cross_2 < cross_1
1262 Возвращает cross_1 < cross_2
```

<a id="sym-1728681"></a>

## boost::polygon::edge_utils::less_slope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1265 · function

```
bool boost::polygon::edge_utils::less_slope(const Unit & x,const Unit & y,const Point & pt1,const Point & pt2)
```

AST · строки 1265–1275

```
1267 Объявляет — const Point* pts[2] = {&pt1, &pt2};
1269 Операция — typedef typename coordinate_traits<Unit>::manhattan_area_type at;
1270 Объявляет — at dy2 = (at)pts[1]->get(VERTICAL) - (at)y;
1271 Объявляет — at dy1 = (at)pts[0]->get(VERTICAL) - (at)y;
1272 Объявляет — at dx2 = (at)pts[1]->get(HORIZONTAL) - (at)x;
1273 Объявляет — at dx1 = (at)pts[0]->get(HORIZONTAL) - (at)x;
1274 Возвращает less_slope(dx1, dy1, dx2, dy2)
```

<a id="sym-1728682"></a>

## boost::polygon::edge_utils::on_above_or_below

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1279 · function

```
int boost::polygon::edge_utils::on_above_or_below(Point pt,const half_edge & he)
```

AST · строки 1279–1288

```
1280 Если (pt == he.first || pt == he.second)
1280   Возвращает 0
1281 Если (equal_slope(pt.get(HORIZONTAL), pt.get(VERTICAL), he.first, he.second))
1281   Возвращает 0
1282 Объявляет — bool less_result = less_slope(pt.get(HORIZONTAL), pt.get(VERTICAL), he.first, he.second);
1283 Объявляет — int retval = less_result ? -1 : 1;
1284 Объявляет — less_point lp;
1285 Если (lp(he.second, he.first))
1285   Обновляет retval операцией *= с -1
1286 Если (!between(pt, he.first, he.second))
1286   Обновляет retval операцией *= с -1
1287 Возвращает retval
```

<a id="sym-1728683"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1296 · function

```
boost::polygon::contains(const T & polygon,const input_point_type & point,bool consider_touch=true)
```

AST · строки 1296–1310

```
1297 Операция — typedef typename polygon_with_holes_traits<T>::iterator_holes_type holes_iterator;
1298 Объявляет — bool isInside = contains( view_as< typename polygon_from_polygon_with_holes_type< typename geometry_concept<T>::type>::type>( polygon ), point, consider_touch );
1300 Если (!isInside)
1300   Возвращает false
1301 Объявляет — holes_iterator itH = begin_holes( polygon );
1302 Цикл с условием — while( itH != end_holes( polygon ) )
1303   Если ( contains( *itH, point, !consider_touch ) )
1304     Записывает в isInside значение false
1305     Выходит из ближайшего цикла или switch — break;
1307   Операция — ++itH
1309 Возвращает isInside
```

<a id="sym-1728684"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1319 · function

```
boost::polygon::contains(const T & polygon,const input_point_type & point,bool consider_touch=true)
```

AST · строки 1319–1376

```
1320 Операция — typedef typename point_traits<input_point_type>::coordinate_type Unit;
1321 Операция — typedef point_data<Unit> Point;
1322 Операция — typedef std::pair<Point, Point> half_edge;
1323 Операция — typedef typename polygon_traits<T>::iterator_type iterator;
1324 Объявляет — iterator itr = begin_points(polygon);
1325 Объявляет — iterator itrEnd = end_points(polygon);
1326 Объявляет — half_edge he;
1327 Если (itr == itrEnd)
1327   Возвращает false
1328 Вызывает assign(he.first, *itr)
1329 Объявляет — Point firstPt;
1330 Вызывает assign(firstPt, *itr)
1331 Операция — ++itr
1332 Если (itr == itrEnd)
1332   Возвращает false
1333 Объявляет — bool done = false;
1334 Объявляет — int above = 0;
1335 Цикл с условием — while(!done)
1336   Объявляет — Point currentPt;
1337   Если (itr == itrEnd)
1338     Записывает в done значение true
1339     Записывает в currentPt значение firstPt
1340   Иначе
1341     Вызывает assign(currentPt, *itr)
1342     Операция — ++itr
1344   Если (currentPt == he.first)
1345     Переходит к следующей итерации — continue;
1346   Иначе
1347     Записывает в he.second значение currentPt
1348     Если (equivalence(point, currentPt))
1348       Возвращает consider_touch
1349     Объявляет — Unit xmin = (std::min)(x(he.first), x(he.second));
1350     Объявляет — Unit xmax = (std::max)(x(he.first), x(he.second));
1351     Если (x(point) >= xmin && x(point) < xmax)
1352       Объявляет — Point tmppt;
1353       Вызывает assign(tmppt, point)
1354       Объявляет — int oabedge = edge_utils<Unit>::on_above_or_below(tmppt, he);
1355       Если (oabedge == 0)
1355         Возвращает consider_touch
1356       Если (oabedge == 1)
1356         Операция — ++above
1357     Иначе
1357       Если (x(point) == xmax)
1358         Если (x(point) == xmin)
1359           Объявляет — Unit ymin = (std::min)(y(he.first), y(he.second));
1360           Объявляет — Unit ymax = (std::max)(y(he.first), y(he.second));
1361           Объявляет — Unit ypt = y(point);
1362           Если (ypt <= ymax && ypt >= ymin)
1363             Возвращает consider_touch
1364         Иначе
1365           Объявляет — Point tmppt;
1366           Вызывает assign(tmppt, point)
1367           Если ( edge_utils<Unit>::on_above_or_below(tmppt, he) == 0 )
1368             Возвращает consider_touch
1373   Записывает в he.first значение he.second
1375 Возвращает above % 2 != 0
```

<a id="sym-1728685"></a>

## boost::polygon::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1437 · function

```
boost::polygon::extents(T1 & bounding_box,const T2 & polygon)
```

AST · строки 1437–1451

```
1438 Операция — typedef typename polygon_traits<T2>::iterator_type iterator;
1439 Объявляет — bool first_iteration = true;
1440 Объявляет — iterator itr_end = end_points(polygon);
1441 Цикл — for(iterator itr = begin_points(polygon); itr != itr_end; ++itr)
1442   Если (first_iteration)
1443     Вызывает set_points(bounding_box, *itr, *itr)
1444     Записывает в first_iteration значение false
1445   Иначе
1446     Вызывает encompass(bounding_box, *itr)
1449 Если (first_iteration)
1449   Возвращает false
1450 Возвращает true
```

<a id="sym-1728686"></a>

## boost::polygon::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1458 · function

```
boost::polygon::center(T1 & center_point,const T2 & polygon)
```

AST · строки 1458–1463

```
1459 Операция — typedef typename polygon_traits<T2>::coordinate_type coordinate_type;
1460 Объявляет — rectangle_data<coordinate_type> bbox;
1461 Вызывает extents(bbox, polygon)
1462 Возвращает center(center_point, bbox)
```

<a id="sym-1728687"></a>

## boost::polygon::polygon_90_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1467 · function

```
polygon_90_data<T> & boost::polygon::polygon_90_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1467–1470

```
1468 Вызывает assign(*this, rvalue)
1469 Возвращает *this
```

<a id="sym-1728688"></a>

## boost::polygon::polygon_45_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1474 · function

```
polygon_45_data<T> & boost::polygon::polygon_45_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1474–1477

```
1475 Вызывает assign(*this, rvalue)
1476 Возвращает *this
```

<a id="sym-1728689"></a>

## boost::polygon::polygon_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1481 · function

```
polygon_data<T> & boost::polygon::polygon_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1481–1484

```
1482 Вызывает assign(*this, rvalue)
1483 Возвращает *this
```

<a id="sym-1728690"></a>

## boost::polygon::polygon_90_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1488 · function

```
polygon_90_with_holes_data<T> & boost::polygon::polygon_90_with_holes_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1488–1491

```
1489 Вызывает assign(*this, rvalue)
1490 Возвращает *this
```

<a id="sym-1728691"></a>

## boost::polygon::polygon_45_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1495 · function

```
polygon_45_with_holes_data<T> & boost::polygon::polygon_45_with_holes_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1495–1498

```
1496 Вызывает assign(*this, rvalue)
1497 Возвращает *this
```

<a id="sym-1728692"></a>

## boost::polygon::polygon_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1502 · function

```
polygon_with_holes_data<T> & boost::polygon::polygon_with_holes_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1502–1505

```
1503 Вызывает assign(*this, rvalue)
1504 Возвращает *this
```

<a id="sym-1728693"></a>

## boost::polygon::polygon_with_holes_traits::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1560 · function

```
iterator_holes_type boost::polygon::polygon_with_holes_traits::begin_holes(const hole_type & t)
```

Применяет унарный оператор & к t и возвращает результат.

AST · строки 1560–1560

```
1560 Возвращает &t
```

<a id="sym-1728694"></a>

## boost::polygon::polygon_with_holes_traits::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1561 · function

```
iterator_holes_type boost::polygon::polygon_with_holes_traits::end_holes(const hole_type & t)
```

Применяет унарный оператор & к t и возвращает результат.

AST · строки 1561–1561

```
1561 Возвращает &t
```

<a id="sym-1728695"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1569 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 1569–1581

```
1569 Инициализирует — : rect()
1570 Объявляет — point_data<coordinate_type> pts[2];
1571 Объявляет — typename polygon_traits<T>::iterator_type itr = begin_points(obj), itre = end_points(obj);
1573 Если (itr == itre)
1573   Завершает вызов без значения
1574 Вызывает assign(pts[0], *itr)
1575 Операция — ++itr
1576 Если (itr == itre)
1576   Завершает вызов без значения
1577 Операция — ++itr
1578 Если (itr == itre)
1578   Завершает вызов без значения
1579 Вызывает assign(pts[1], *itr)
1580 Вызывает set_points(rect, pts[0], pts[1])
```

<a id="sym-1728696"></a>

## boost::polygon::view_of::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1582 · function

```
interval_type boost::polygon::view_of::get(orientation_2d orient) const
```

Возвращает результат rect.get с аргументами orient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1582–1583

```
1583 Возвращает rect.get(orient)
```

<a id="sym-1728697"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1594 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 1594–1594

```
1594 Инициализирует — : t(&obj)
1594 Пустое тело функции.
```

<a id="sym-1728698"></a>

## boost::polygon::view_of::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1600 · function

```
iterator_type boost::polygon::view_of::begin() const
```

AST · строки 1600–1602

```
1601 Возвращает polygon_traits<T>::begin_points(*t)
```

<a id="sym-1728699"></a>

## boost::polygon::view_of::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1605 · function

```
iterator_type boost::polygon::view_of::end() const
```

AST · строки 1605–1607

```
1606 Возвращает polygon_traits<T>::end_points(*t)
```

<a id="sym-1728700"></a>

## boost::polygon::view_of::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1610 · function

```
std::size_t boost::polygon::view_of::size() const
```

AST · строки 1610–1612

```
1611 Возвращает polygon_traits<T>::size(*t)
```

<a id="sym-1728701"></a>

## boost::polygon::view_of::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1615 · function

```
winding_direction boost::polygon::view_of::winding() const
```

AST · строки 1615–1617

```
1616 Возвращает polygon_traits<T>::winding(*t)
```

<a id="sym-1728702"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1628 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 1628–1628

```
1628 Инициализирует — : t(&obj)
1628 Пустое тело функции.
```

<a id="sym-1728703"></a>

## boost::polygon::view_of::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1635 · function

```
compact_iterator_type boost::polygon::view_of::begin_compact() const
```

AST · строки 1635–1638

```
1636 Возвращает compact_iterator_type(polygon_traits<T>::begin_points(*t), polygon_traits<T>::end_points(*t))
```

<a id="sym-1728704"></a>

## boost::polygon::view_of::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1641 · function

```
compact_iterator_type boost::polygon::view_of::end_compact() const
```

AST · строки 1641–1644

```
1642 Возвращает compact_iterator_type(polygon_traits<T>::end_points(*t), polygon_traits<T>::end_points(*t))
```

<a id="sym-1728705"></a>

## boost::polygon::view_of::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1647 · function

```
std::size_t boost::polygon::view_of::size() const
```

AST · строки 1647–1649

```
1648 Возвращает polygon_traits<T>::size(*t)
```

<a id="sym-1728706"></a>

## boost::polygon::view_of::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1652 · function

```
winding_direction boost::polygon::view_of::winding() const
```

AST · строки 1652–1654

```
1653 Возвращает polygon_traits<T>::winding(*t)
```

<a id="sym-1728707"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1665 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 1665–1665

```
1665 Инициализирует — : t(&obj)
1665 Пустое тело функции.
```

<a id="sym-1728708"></a>

## boost::polygon::view_of::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1678 · function

```
boost::polygon::view_of::iterator_holes_type::iterator_holes_type()
```

AST · строки 1678–1678

```
1678 Инициализирует — : internal_itr()
1678 Пустое тело функции.
```

<a id="sym-1728709"></a>

## boost::polygon::view_of::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1679 · function

```
boost::polygon::view_of::iterator_holes_type::iterator_holes_type(iht iht_in)
```

AST · строки 1679–1679

```
1679 Инициализирует — : internal_itr(iht_in)
1679 Пустое тело функции.
```

<a id="sym-1728710"></a>

## boost::polygon::view_of::iterator_holes_type::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1680 · function

```
iterator_holes_type & boost::polygon::view_of::iterator_holes_type::operator ++()
```

Границы Ctags · строки 1680–1683

```
1681 Операция — ++internal_itr
1682 Возвращает *this
```

<a id="sym-1728711"></a>

## boost::polygon::view_of::iterator_holes_type::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1684 · function

```
const iterator_holes_type boost::polygon::view_of::iterator_holes_type::operator ++(int)
```

AST · строки 1684–1688

```
1685 Объявляет — iterator_holes_type tmp(*this);
1686 Операция — ++(*this)
1687 Возвращает tmp
```

<a id="sym-1728712"></a>

## boost::polygon::view_of::iterator_holes_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1689 · function

```
bool boost::polygon::view_of::iterator_holes_type::operator ==(const iterator_holes_type & that) const
```

AST · строки 1689–1691

```
1690 Возвращает (internal_itr == that.internal_itr)
```

<a id="sym-1728713"></a>

## boost::polygon::view_of::iterator_holes_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1692 · function

```
bool boost::polygon::view_of::iterator_holes_type::operator !=(const iterator_holes_type & that) const
```

AST · строки 1692–1694

```
1693 Возвращает (internal_itr != that.internal_itr)
```

<a id="sym-1728714"></a>

## boost::polygon::view_of::iterator_holes_type::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1695 · function

```
value_type boost::polygon::view_of::iterator_holes_type::operator *() const
```

AST · строки 1695–1697

```
1696 Возвращает view_as<polygon_45_concept>(*internal_itr)
```

<a id="sym-1728715"></a>

## boost::polygon::view_of::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1701 · function

```
iterator_type boost::polygon::view_of::begin() const
```

AST · строки 1701–1703

```
1702 Возвращает polygon_traits<T>::begin_points(*t)
```

<a id="sym-1728716"></a>

## boost::polygon::view_of::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1706 · function

```
iterator_type boost::polygon::view_of::end() const
```

AST · строки 1706–1708

```
1707 Возвращает polygon_traits<T>::end_points(*t)
```

<a id="sym-1728717"></a>

## boost::polygon::view_of::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1711 · function

```
std::size_t boost::polygon::view_of::size() const
```

AST · строки 1711–1713

```
1712 Возвращает polygon_traits<T>::size(*t)
```

<a id="sym-1728718"></a>

## boost::polygon::view_of::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1716 · function

```
winding_direction boost::polygon::view_of::winding() const
```

AST · строки 1716–1718

```
1717 Возвращает polygon_traits<T>::winding(*t)
```

<a id="sym-1728719"></a>

## boost::polygon::view_of::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1721 · function

```
iterator_holes_type boost::polygon::view_of::begin_holes() const
```

AST · строки 1721–1723

```
1722 Возвращает polygon_with_holes_traits<T>::begin_holes(*t)
```

<a id="sym-1728720"></a>

## boost::polygon::view_of::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1726 · function

```
iterator_holes_type boost::polygon::view_of::end_holes() const
```

AST · строки 1726–1728

```
1727 Возвращает polygon_with_holes_traits<T>::end_holes(*t)
```

<a id="sym-1728721"></a>

## boost::polygon::view_of::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1731 · function

```
std::size_t boost::polygon::view_of::size_holes() const
```

AST · строки 1731–1733

```
1732 Возвращает polygon_with_holes_traits<T>::size_holes(*t)
```

<a id="sym-1728722"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1745 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 1745–1745

```
1745 Инициализирует — : t(&obj)
1745 Пустое тело функции.
```

<a id="sym-1728723"></a>

## boost::polygon::view_of::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1759 · function

```
boost::polygon::view_of::iterator_holes_type::iterator_holes_type()
```

AST · строки 1759–1759

```
1759 Инициализирует — : internal_itr()
1759 Пустое тело функции.
```

<a id="sym-1728724"></a>

## boost::polygon::view_of::iterator_holes_type::iterator_holes_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1760 · function

```
boost::polygon::view_of::iterator_holes_type::iterator_holes_type(iht iht_in)
```

AST · строки 1760–1760

```
1760 Инициализирует — : internal_itr(iht_in)
1760 Пустое тело функции.
```

<a id="sym-1728725"></a>

## boost::polygon::view_of::iterator_holes_type::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1761 · function

```
iterator_holes_type & boost::polygon::view_of::iterator_holes_type::operator ++()
```

Границы Ctags · строки 1761–1764

```
1762 Операция — ++internal_itr
1763 Возвращает *this
```

<a id="sym-1728726"></a>

## boost::polygon::view_of::iterator_holes_type::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1765 · function

```
const iterator_holes_type boost::polygon::view_of::iterator_holes_type::operator ++(int)
```

AST · строки 1765–1769

```
1766 Объявляет — iterator_holes_type tmp(*this);
1767 Операция — ++(*this)
1768 Возвращает tmp
```

<a id="sym-1728727"></a>

## boost::polygon::view_of::iterator_holes_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1770 · function

```
bool boost::polygon::view_of::iterator_holes_type::operator ==(const iterator_holes_type & that) const
```

AST · строки 1770–1772

```
1771 Возвращает (internal_itr == that.internal_itr)
```

<a id="sym-1728728"></a>

## boost::polygon::view_of::iterator_holes_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1773 · function

```
bool boost::polygon::view_of::iterator_holes_type::operator !=(const iterator_holes_type & that) const
```

AST · строки 1773–1775

```
1774 Возвращает (internal_itr != that.internal_itr)
```

<a id="sym-1728729"></a>

## boost::polygon::view_of::iterator_holes_type::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1776 · function

```
value_type boost::polygon::view_of::iterator_holes_type::operator *() const
```

AST · строки 1776–1778

```
1777 Возвращает view_as<polygon_90_concept>(*internal_itr)
```

<a id="sym-1728730"></a>

## boost::polygon::view_of::begin_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1782 · function

```
compact_iterator_type boost::polygon::view_of::begin_compact() const
```

AST · строки 1782–1785

```
1783 Возвращает compact_iterator_type(polygon_traits<T>::begin_points(*t), polygon_traits<T>::end_points(*t))
```

<a id="sym-1728731"></a>

## boost::polygon::view_of::end_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1788 · function

```
compact_iterator_type boost::polygon::view_of::end_compact() const
```

AST · строки 1788–1791

```
1789 Возвращает compact_iterator_type(polygon_traits<T>::end_points(*t), polygon_traits<T>::end_points(*t))
```

<a id="sym-1728732"></a>

## boost::polygon::view_of::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1794 · function

```
std::size_t boost::polygon::view_of::size() const
```

AST · строки 1794–1796

```
1795 Возвращает polygon_traits<T>::size(*t)
```

<a id="sym-1728733"></a>

## boost::polygon::view_of::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1799 · function

```
winding_direction boost::polygon::view_of::winding() const
```

AST · строки 1799–1801

```
1800 Возвращает polygon_traits<T>::winding(*t)
```

<a id="sym-1728734"></a>

## boost::polygon::view_of::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1804 · function

```
iterator_holes_type boost::polygon::view_of::begin_holes() const
```

AST · строки 1804–1806

```
1805 Возвращает polygon_with_holes_traits<T>::begin_holes(*t)
```

<a id="sym-1728735"></a>

## boost::polygon::view_of::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1809 · function

```
iterator_holes_type boost::polygon::view_of::end_holes() const
```

AST · строки 1809–1811

```
1810 Возвращает polygon_with_holes_traits<T>::end_holes(*t)
```

<a id="sym-1728736"></a>

## boost::polygon::view_of::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1814 · function

```
std::size_t boost::polygon::view_of::size_holes() const
```

AST · строки 1814–1816

```
1815 Возвращает polygon_with_holes_traits<T>::size_holes(*t)
```

<a id="sym-1728737"></a>

## boost::polygon::view_of::view_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1828 · function

```
boost::polygon::view_of::view_of(const T & obj)
```

AST · строки 1828–1828

```
1828 Инициализирует — : t(&obj)
1828 Пустое тело функции.
```

<a id="sym-1728738"></a>

## boost::polygon::view_of::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1834 · function

```
iterator_type boost::polygon::view_of::begin() const
```

AST · строки 1834–1836

```
1835 Возвращает polygon_traits<T>::begin_points(*t)
```

<a id="sym-1728739"></a>

## boost::polygon::view_of::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1839 · function

```
iterator_type boost::polygon::view_of::end() const
```

AST · строки 1839–1841

```
1840 Возвращает polygon_traits<T>::end_points(*t)
```

<a id="sym-1728740"></a>

## boost::polygon::view_of::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1844 · function

```
std::size_t boost::polygon::view_of::size() const
```

AST · строки 1844–1846

```
1845 Возвращает polygon_traits<T>::size(*t)
```

<a id="sym-1728741"></a>

## boost::polygon::view_of::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_traits.hpp, строка 1849 · function

```
winding_direction boost::polygon::view_of::winding() const
```

AST · строки 1849–1851

```
1850 Возвращает polygon_traits<T>::winding(*t)
```

<a id="sym-1728742"></a>

## boost::polygon::polygon_with_holes_data::polygon_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 26 · function

```
boost::polygon::polygon_with_holes_data::polygon_with_holes_data()
```

AST · строки 26–26

```
26 Инициализирует — : self_(), holes_()
26 Пустое тело функции.
```

<a id="sym-1728743"></a>

## boost::polygon::polygon_with_holes_data::polygon_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 29 · function

```
boost::polygon::polygon_with_holes_data::polygon_with_holes_data(iT input_begin,iT input_end)
```

AST · строки 29–31

```
29 Инициализирует — : self_(), holes_()
30 Вызывает set(input_begin, input_end)
```

<a id="sym-1728744"></a>

## boost::polygon::polygon_with_holes_data::polygon_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 34 · function

```
boost::polygon::polygon_with_holes_data::polygon_with_holes_data(iT input_begin,iT input_end,hiT holes_begin,hiT holes_end)
```

AST · строки 34–37

```
34 Инициализирует — : self_(), holes_()
35 Вызывает set(input_begin, input_end)
36 Вызывает set_holes(holes_begin, holes_end)
```

<a id="sym-1728745"></a>

## boost::polygon::polygon_with_holes_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 40 · function

```
polygon_with_holes_data & boost::polygon::polygon_with_holes_data::set(iT input_begin,iT input_end)
```

Границы Ctags · строки 40–43

```
41 Вызывает self_.set(input_begin, input_end)
42 Возвращает *this
```

<a id="sym-1728746"></a>

## boost::polygon::polygon_with_holes_data::set_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 48 · function

```
polygon_with_holes_data & boost::polygon::polygon_with_holes_data::set_holes(iT input_begin,iT input_end)
```

Границы Ctags · строки 48–55

```
49 Вызывает holes_.clear()
50 Цикл — for( ; input_begin != input_end; ++ input_begin)
51   Вызывает holes_.push_back(hole_type())
52   Вызывает holes_.back().set((*input_begin).begin(), (*input_begin).end())
54 Возвращает *this
```

<a id="sym-1728747"></a>

## boost::polygon::polygon_with_holes_data::polygon_with_holes_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 58 · function

```
boost::polygon::polygon_with_holes_data::polygon_with_holes_data(const polygon_with_holes_data & that)
```

AST · строки 58–59

```
58 Инициализирует — : self_(that.self_), holes_(that.holes_)
59 Пустое тело функции.
```

<a id="sym-1728748"></a>

## boost::polygon::polygon_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 62 · function

```
polygon_with_holes_data & boost::polygon::polygon_with_holes_data::operator =(const polygon_with_holes_data & that)
```

Границы Ctags · строки 62–66

```
63 Записывает в self_ значение that.self_
64 Записывает в holes_ значение that.holes_
65 Возвращает *this
```

<a id="sym-1728749"></a>

## boost::polygon::polygon_with_holes_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 69 · prototype

```
polygon_with_holes_data & boost::polygon::polygon_with_holes_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728750"></a>

## boost::polygon::polygon_with_holes_data::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 72 · function

```
const iterator_type boost::polygon::polygon_with_holes_data::begin() const
```

Возвращает результат self_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает self_.begin()
```

<a id="sym-1728751"></a>

## boost::polygon::polygon_with_holes_data::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 77 · function

```
const iterator_type boost::polygon::polygon_with_holes_data::end() const
```

Возвращает результат self_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает self_.end()
```

<a id="sym-1728752"></a>

## boost::polygon::polygon_with_holes_data::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 81 · function

```
std::size_t boost::polygon::polygon_with_holes_data::size() const
```

Возвращает результат self_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает self_.size()
```

<a id="sym-1728753"></a>

## boost::polygon::polygon_with_holes_data::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 86 · function

```
const iterator_holes_type boost::polygon::polygon_with_holes_data::begin_holes() const
```

Возвращает результат holes_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает holes_.begin()
```

<a id="sym-1728754"></a>

## boost::polygon::polygon_with_holes_data::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 91 · function

```
const iterator_holes_type boost::polygon::polygon_with_holes_data::end_holes() const
```

Возвращает результат holes_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает holes_.end()
```

<a id="sym-1728755"></a>

## boost::polygon::polygon_with_holes_data::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/polygon_with_holes_data.hpp, строка 95 · function

```
std::size_t boost::polygon::polygon_with_holes_data::size_holes() const
```

Возвращает результат holes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает holes_.size()
```

<a id="sym-1728756"></a>

## boost::polygon::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 91 · function

```
boost::polygon::get(const T & rectangle,orientation_2d orient)
```

AST · строки 91–93

```
92 Возвращает rectangle_traits<T>::get(rectangle, orient)
```

<a id="sym-1728757"></a>

## boost::polygon::horizontal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 100 · function

```
boost::polygon::horizontal(const T & rectangle)
```

AST · строки 100–102

```
101 Возвращает rectangle_traits<T>::get(rectangle, HORIZONTAL)
```

<a id="sym-1728758"></a>

## boost::polygon::vertical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 109 · function

```
boost::polygon::vertical(const T & rectangle)
```

AST · строки 109–111

```
110 Возвращает rectangle_traits<T>::get(rectangle, VERTICAL)
```

<a id="sym-1728759"></a>

## boost::polygon::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 119 · function

```
boost::polygon::set(T & rectangle,const T2 & interval)
```

AST · строки 119–121

```
120 Вызывает rectangle_mutable_traits<T>::set(rectangle, orient, interval)
```

<a id="sym-1728760"></a>

## boost::polygon::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 129 · function

```
boost::polygon::set(T & rectangle,orientation_2d orient,const T2 & interval)
```

AST · строки 129–131

```
130 Вызывает rectangle_mutable_traits<T>::set(rectangle, orient, interval)
```

<a id="sym-1728761"></a>

## boost::polygon::horizontal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 139 · function

```
boost::polygon::horizontal(T & rectangle,const T2 & interval)
```

AST · строки 139–141

```
140 Вызывает rectangle_mutable_traits<T>::set(rectangle, HORIZONTAL, interval)
```

<a id="sym-1728762"></a>

## boost::polygon::vertical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 149 · function

```
boost::polygon::vertical(T & rectangle,const T2 & interval)
```

AST · строки 149–151

```
150 Вызывает rectangle_mutable_traits<T>::set(rectangle, VERTICAL, interval)
```

<a id="sym-1728763"></a>

## boost::polygon::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 158 · function

```
enable_if<typename gtl_and<y_r_construct,typename is_mutable_rectangle_concept<typename geometry_concept<T>::type>::type>::type,T>::type boost::polygon::construct(const T2 & interval_horizontal,const T3 & interval_vertical)
```

AST · строки 158–160

```
160 Возвращает rectangle_mutable_traits<T>::construct(interval_horizontal, interval_vertical)
```

<a id="sym-1728764"></a>

## boost::polygon::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 167 · function

```
enable_if<typename gtl_and<y_r_construct2,typename is_mutable_rectangle_concept<typename geometry_concept<T>::type>::type>::type,T>::type boost::polygon::construct(coord_type xl,coord_type yl,coord_type xh,coord_type yh)
```

AST · строки 167–170

```
168 Возвращает rectangle_mutable_traits<T>::construct(interval_data<coord_type>(xl, xh), interval_data<coord_type>(yl, yh))
```

<a id="sym-1728765"></a>

## boost::polygon::copy_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 180 · function

```
boost::polygon::copy_construct(const T2 & rectangle)
```

AST · строки 180–182

```
181 Возвращает construct<T> (get(rectangle, HORIZONTAL), get(rectangle, VERTICAL))
```

<a id="sym-1728766"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 192 · function

```
boost::polygon::assign(rectangle_type_1 & lvalue,const rectangle_type_2 & rvalue)
```

AST · строки 192–196

```
193 Вызывает set(lvalue, HORIZONTAL, get(rvalue, HORIZONTAL))
194 Вызывает set(lvalue, VERTICAL, get(rvalue, VERTICAL))
195 Возвращает lvalue
```

<a id="sym-1728767"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 206 · function

```
boost::polygon::equivalence(const T & rect1,const T2 & rect2)
```

AST · строки 206–209

```
207 Возвращает equivalence(get(rect1, HORIZONTAL), get(rect2, HORIZONTAL)) && equivalence(get(rect1, VERTICAL), get(rect2, VERTICAL))
```

<a id="sym-1728768"></a>

## boost::polygon::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 216 · function

```
boost::polygon::get(const rectangle_type & rectangle,orientation_2d orient,direction_1d dir)
```

AST · строки 216–218

```
217 Возвращает get(rectangle_traits<rectangle_type>::get(rectangle, orient), dir)
```

<a id="sym-1728769"></a>

## boost::polygon::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 224 · function

```
enable_if<typename gtl_and<y_r_set3,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,void>::type boost::polygon::set(rectangle_type & rectangle,orientation_2d orient,direction_1d dir,typename rectangle_coordinate_type<rectangle_type>::type value)
```

AST · строки 224–229

```
226 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = get(rectangle, orient);
227 Вызывает set(ivl, dir, value)
228 Вызывает set(rectangle, orient, ivl)
```

<a id="sym-1728770"></a>

## boost::polygon::xl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 236 · function

```
boost::polygon::xl(const rectangle_type & rectangle)
```

Возвращает результат get с аргументами rectangle, HORIZONTAL, LOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает get(rectangle, HORIZONTAL, LOW)
```

<a id="sym-1728771"></a>

## boost::polygon::xl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 244 · function

```
enable_if<typename gtl_and<y_r_xl2,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,void>::type boost::polygon::xl(rectangle_type & rectangle,typename rectangle_coordinate_type<rectangle_type>::type value)
```

Возвращает результат set с аргументами rectangle, HORIZONTAL, LOW, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает set(rectangle, HORIZONTAL, LOW, value)
```

<a id="sym-1728772"></a>

## boost::polygon::xh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 253 · function

```
boost::polygon::xh(const rectangle_type & rectangle)
```

Возвращает результат get с аргументами rectangle, HORIZONTAL, HIGH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает get(rectangle, HORIZONTAL, HIGH)
```

<a id="sym-1728773"></a>

## boost::polygon::xh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 261 · function

```
enable_if<typename gtl_and<y_r_xh2,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,void>::type boost::polygon::xh(rectangle_type & rectangle,typename rectangle_coordinate_type<rectangle_type>::type value)
```

Возвращает результат set с аргументами rectangle, HORIZONTAL, HIGH, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–263

```
262 Возвращает set(rectangle, HORIZONTAL, HIGH, value)
```

<a id="sym-1728774"></a>

## boost::polygon::yl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 270 · function

```
boost::polygon::yl(const rectangle_type & rectangle)
```

Возвращает результат get с аргументами rectangle, VERTICAL, LOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–272

```
271 Возвращает get(rectangle, VERTICAL, LOW)
```

<a id="sym-1728775"></a>

## boost::polygon::yl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 278 · function

```
enable_if<typename gtl_and<y_r_yl2,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,void>::type boost::polygon::yl(rectangle_type & rectangle,typename rectangle_coordinate_type<rectangle_type>::type value)
```

Возвращает результат set с аргументами rectangle, VERTICAL, LOW, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–280

```
279 Возвращает set(rectangle, VERTICAL, LOW, value)
```

<a id="sym-1728776"></a>

## boost::polygon::yh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 287 · function

```
boost::polygon::yh(const rectangle_type & rectangle)
```

Возвращает результат get с аргументами rectangle, VERTICAL, HIGH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–289

```
288 Возвращает get(rectangle, VERTICAL, HIGH)
```

<a id="sym-1728777"></a>

## boost::polygon::yh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 295 · function

```
enable_if<typename gtl_and<y_r_yh2,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,void>::type boost::polygon::yh(rectangle_type & rectangle,typename rectangle_coordinate_type<rectangle_type>::type value)
```

Возвращает результат set с аргументами rectangle, VERTICAL, HIGH, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–297

```
296 Возвращает set(rectangle, VERTICAL, HIGH, value)
```

<a id="sym-1728778"></a>

## boost::polygon::ll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 304 · function

```
boost::polygon::ll(const rectangle_type & rectangle)
```

AST · строки 304–306

```
305 Возвращает point_data<typename rectangle_coordinate_type<rectangle_type>::type> (xl(rectangle), yl(rectangle))
```

<a id="sym-1728779"></a>

## boost::polygon::lr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 313 · function

```
boost::polygon::lr(const rectangle_type & rectangle)
```

AST · строки 313–315

```
314 Возвращает point_data<typename rectangle_coordinate_type<rectangle_type>::type> (xh(rectangle), yl(rectangle))
```

<a id="sym-1728780"></a>

## boost::polygon::ul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 322 · function

```
boost::polygon::ul(const rectangle_type & rectangle)
```

AST · строки 322–324

```
323 Возвращает point_data<typename rectangle_coordinate_type<rectangle_type>::type> (xl(rectangle), yh(rectangle))
```

<a id="sym-1728781"></a>

## boost::polygon::ur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 331 · function

```
boost::polygon::ur(const rectangle_type & rectangle)
```

AST · строки 331–333

```
332 Возвращает point_data<typename rectangle_coordinate_type<rectangle_type>::type> (xh(rectangle), yh(rectangle))
```

<a id="sym-1728782"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 341 · function

```
boost::polygon::contains(const rectangle_type & rectangle,const rectangle_type_2 rectangle_contained,bool consider_touch=true)
```

AST · строки 341–345

```
343 Возвращает contains(horizontal(rectangle), horizontal(rectangle_contained), consider_touch) && contains(vertical(rectangle), vertical(rectangle_contained), consider_touch)
```

<a id="sym-1728783"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 352 · function

```
boost::polygon::contains(const rectangle_type & rectangle,const point_type point_contained,bool consider_touch=true)
```

AST · строки 352–356

```
354 Возвращает contains(horizontal(rectangle), x(point_contained), consider_touch) && contains(vertical(rectangle), y(point_contained), consider_touch)
```

<a id="sym-1728784"></a>

## boost::polygon::set_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 367 · function

```
boost::polygon::set_points(rectangle_type & rectangle,const point_type_1 & p1,const point_type_2 & p2)
```

AST · строки 367–377

```
369 Операция — typedef typename rectangle_coordinate_type<rectangle_type>::type Unit;
370 Объявляет — Unit x1(x(p1));
371 Объявляет — Unit x2(x(p2));
372 Объявляет — Unit y1(y(p1));
373 Объявляет — Unit y2(y(p2));
374 Вызывает horizontal(rectangle, construct<typename rectangle_interval_type<rectangle_type>::type>(x1, x2))
375 Вызывает vertical(rectangle, construct<typename rectangle_interval_type<rectangle_type>::type>(y1, y2))
376 Возвращает rectangle
```

<a id="sym-1728785"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 385 · function

```
enable_if<typename gtl_and<y_r_move,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::move(rectangle_type & rectangle,orientation_2d orient,typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::coordinate_difference delta)
```

AST · строки 385–391

```
387 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = get(rectangle, orient);
388 Вызывает move(ivl, delta)
389 Вызывает set(rectangle, orient, ivl)
390 Возвращает rectangle
```

<a id="sym-1728786"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 402 · function

```
boost::polygon::convolve(rectangle_type_1 & rectangle,const rectangle_type_2 & convolution_rectangle)
```

AST · строки 402–409

```
404 Объявляет — typename rectangle_interval_type<rectangle_type_1>::type ivl = horizontal(rectangle);
405 Вызывает horizontal(rectangle, convolve(ivl, horizontal(convolution_rectangle)))
406 Записывает в ivl значение vertical(rectangle)
407 Вызывает vertical(rectangle, convolve(ivl, vertical(convolution_rectangle)))
408 Возвращает rectangle
```

<a id="sym-1728787"></a>

## boost::polygon::deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 419 · function

```
boost::polygon::deconvolve(rectangle_type_1 & rectangle,const rectangle_type_2 & convolution_rectangle)
```

AST · строки 419–425

```
420 Объявляет — typename rectangle_interval_type<rectangle_type_1>::type ivl = horizontal(rectangle);
421 Вызывает horizontal(rectangle, deconvolve(ivl, horizontal(convolution_rectangle)))
422 Записывает в ivl значение vertical(rectangle)
423 Вызывает vertical(rectangle, deconvolve(ivl, vertical(convolution_rectangle)))
424 Возвращает rectangle
```

<a id="sym-1728788"></a>

## boost::polygon::reflected_convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 435 · function

```
boost::polygon::reflected_convolve(rectangle_type_1 & rectangle,const rectangle_type_2 & convolution_rectangle)
```

AST · строки 435–441

```
436 Объявляет — typename rectangle_interval_type<rectangle_type_1>::type ivl = horizontal(rectangle);
437 Вызывает horizontal(rectangle, reflected_convolve(ivl, horizontal(convolution_rectangle)))
438 Записывает в ivl значение vertical(rectangle)
439 Вызывает vertical(rectangle, reflected_convolve(ivl, vertical(convolution_rectangle)))
440 Возвращает rectangle
```

<a id="sym-1728789"></a>

## boost::polygon::reflected_deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 452 · function

```
boost::polygon::reflected_deconvolve(rectangle_type_1 & rectangle,const rectangle_type_2 & convolution_rectangle)
```

AST · строки 452–458

```
453 Объявляет — typename rectangle_interval_type<rectangle_type_1>::type ivl = horizontal(rectangle);
454 Вызывает horizontal(rectangle, reflected_deconvolve(ivl, horizontal(convolution_rectangle)))
455 Записывает в ivl значение vertical(rectangle)
456 Вызывает vertical(rectangle, reflected_deconvolve(ivl, vertical(convolution_rectangle)))
457 Возвращает rectangle
```

<a id="sym-1728790"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 467 · function

```
boost::polygon::convolve(rectangle_type & rectangle,const point_type & convolution_point)
```

AST · строки 467–473

```
468 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = horizontal(rectangle);
469 Вызывает horizontal(rectangle, convolve(ivl, x(convolution_point)))
470 Записывает в ivl значение vertical(rectangle)
471 Вызывает vertical(rectangle, convolve(ivl, y(convolution_point)))
472 Возвращает rectangle
```

<a id="sym-1728791"></a>

## boost::polygon::deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 482 · function

```
boost::polygon::deconvolve(rectangle_type & rectangle,const point_type & convolution_point)
```

AST · строки 482–488

```
483 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = horizontal(rectangle);
484 Вызывает horizontal(rectangle, deconvolve(ivl, x(convolution_point)))
485 Записывает в ivl значение vertical(rectangle)
486 Вызывает vertical(rectangle, deconvolve(ivl, y(convolution_point)))
487 Возвращает rectangle
```

<a id="sym-1728792"></a>

## boost::polygon::delta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 496 · function

```
boost::polygon::delta(const rectangle_type & rectangle,orientation_2d orient)
```

AST · строки 496–498

```
497 Возвращает delta(get(rectangle, orient))
```

<a id="sym-1728793"></a>

## boost::polygon::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 506 · function

```
boost::polygon::area(const rectangle_type & rectangle)
```

AST · строки 506–509

```
507 Операция — typedef typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::manhattan_area_type area_type;
508 Возвращает (area_type)delta(rectangle, HORIZONTAL) * (area_type)delta(rectangle, VERTICAL)
```

<a id="sym-1728794"></a>

## boost::polygon::guess_orientation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 517 · function

```
enable_if<typename gtl_and<y_r_go,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,orientation_2d>::type boost::polygon::guess_orientation(const rectangle_type & rectangle)
```

AST · строки 517–520

```
518 Возвращает delta(rectangle, HORIZONTAL) >= delta(rectangle, VERTICAL) ? HORIZONTAL : VERTICAL
```

<a id="sym-1728795"></a>

## boost::polygon::half_perimeter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 528 · function

```
boost::polygon::half_perimeter(const rectangle_type & rectangle)
```

AST · строки 528–530

```
529 Возвращает delta(rectangle, HORIZONTAL) + delta(rectangle, VERTICAL)
```

<a id="sym-1728796"></a>

## boost::polygon::perimeter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 538 · function

```
boost::polygon::perimeter(const rectangle_type & rectangle)
```

AST · строки 538–540

```
539 Возвращает 2 * half_perimeter(rectangle)
```

<a id="sym-1728797"></a>

## boost::polygon::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 553 · function

```
boost::polygon::intersects(const rectangle_type_1 & rectangle,const rectangle_type_2 & b,bool consider_touch=true)
```

AST · строки 553–556

```
554 Возвращает intersects(horizontal(rectangle), horizontal(b), consider_touch) && intersects(vertical(rectangle), vertical(b), consider_touch)
```

<a id="sym-1728798"></a>

## boost::polygon::boundaries_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 569 · function

```
boost::polygon::boundaries_intersect(const rectangle_type_1 & rectangle,const rectangle_type_2 & b,bool consider_touch=true)
```

AST · строки 569–574

```
571 Возвращает (intersects(rectangle, b, consider_touch) && !(contains(rectangle, b, !consider_touch)) && !(contains(b, rectangle, !consider_touch)))
```

<a id="sym-1728799"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 583 · function

```
boost::polygon::abuts(const rectangle_type_1 & rectangle,const rectangle_type_2 & b,direction_2d dir)
```

AST · строки 583–591

```
585 Возвращает abuts(get(rectangle, orientation_2d(dir)), get(b, orientation_2d(dir)), direction_1d(dir)) && intersects(get(rectangle, orientation_2d(dir).get_perpendicular()), get(b, orientation_2d(dir).get_perpendicular()), true)
```

<a id="sym-1728800"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 600 · function

```
boost::polygon::abuts(const rectangle_type_1 & rectangle,const rectangle_type_2 & b,orientation_2d orient)
```

AST · строки 600–606

```
602 Возвращает abuts(get(rectangle, orient), get(b, orient)) && intersects(get(rectangle, orient.get_perpendicular()), get(b, orient.get_perpendicular()), true)
```

<a id="sym-1728801"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 615 · function

```
boost::polygon::abuts(const rectangle_type_1 & rectangle,const rectangle_type_2 & b)
```

AST · строки 615–617

```
616 Возвращает abuts(rectangle, b, HORIZONTAL) || abuts(rectangle, b, VERTICAL)
```

<a id="sym-1728802"></a>

## boost::polygon::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 627 · function

```
boost::polygon::intersect(rectangle_type & rectangle,const interval_type & b,orientation_2d orient,bool consider_touch=true)
```

AST · строки 627–635

```
629 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = get(rectangle, orient);
630 Если (intersect(ivl, b, consider_touch))
631   Вызывает set(rectangle, orient, ivl)
632   Возвращает true
634 Возвращает false
```

<a id="sym-1728803"></a>

## boost::polygon::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 644 · function

```
boost::polygon::intersect(rectangle_type_1 & rectangle,const rectangle_type_2 & b,bool consider_touch=true)
```

AST · строки 644–651

```
645 Если (intersects(rectangle, b))
646   Вызывает intersect(rectangle, horizontal(b), HORIZONTAL, consider_touch)
647   Вызывает intersect(rectangle, vertical(b), VERTICAL, consider_touch)
648   Возвращает true
650 Возвращает false
```

<a id="sym-1728804"></a>

## boost::polygon::generalized_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 661 · function

```
boost::polygon::generalized_intersect(rectangle_type_1 & rectangle,const rectangle_type_2 & b)
```

AST · строки 661–669

```
662 Объявляет — typename rectangle_interval_type<rectangle_type_1>::type ivl = get(rectangle, HORIZONTAL);
663 Вызывает generalized_intersect(ivl, horizontal(b))
664 Вызывает horizontal(rectangle, ivl)
665 Записывает в ivl значение vertical(rectangle)
666 Вызывает generalized_intersect(ivl, vertical(b))
667 Вызывает vertical(rectangle, ivl)
668 Возвращает rectangle
```

<a id="sym-1728805"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 677 · function

```
enable_if<typename gtl_and<y_r_bloat,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::bloat(rectangle_type & rectangle,orientation_2d orient,typename rectangle_coordinate_type<rectangle_type>::type bloating)
```

AST · строки 677–683

```
679 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = get(rectangle, orient);
680 Вызывает bloat(ivl, bloating)
681 Вызывает set(rectangle, orient, ivl)
682 Возвращает rectangle
```

<a id="sym-1728806"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 691 · function

```
enable_if<typename gtl_and<y_r_bloat2,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::bloat(rectangle_type & rectangle,typename rectangle_coordinate_type<rectangle_type>::type bloating)
```

AST · строки 691–695

```
693 Вызывает bloat(rectangle, HORIZONTAL, bloating)
694 Возвращает bloat(rectangle, VERTICAL, bloating)
```

<a id="sym-1728807"></a>

## boost::polygon::bloat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 703 · function

```
enable_if<typename gtl_and<y_r_bloat3,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::bloat(rectangle_type & rectangle,direction_2d dir,typename rectangle_coordinate_type<rectangle_type>::type bloating)
```

AST · строки 703–709

```
705 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = get(rectangle, orientation_2d(dir));
706 Вызывает bloat(ivl, direction_1d(dir), bloating)
707 Вызывает set(rectangle, orientation_2d(dir), ivl)
708 Возвращает rectangle
```

<a id="sym-1728808"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 717 · function

```
enable_if<typename gtl_and<y_r_shrink,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::shrink(rectangle_type & rectangle,orientation_2d orient,typename rectangle_coordinate_type<rectangle_type>::type shrinking)
```

Возвращает результат bloat с аргументами rectangle, orient, -shrinking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает bloat(rectangle, orient, -shrinking)
```

<a id="sym-1728809"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 728 · function

```
enable_if<typename gtl_and<y_r_shrink2,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::shrink(rectangle_type & rectangle,typename rectangle_coordinate_type<rectangle_type>::type shrinking)
```

Возвращает результат bloat с аргументами rectangle, -shrinking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает bloat(rectangle, -shrinking)
```

<a id="sym-1728810"></a>

## boost::polygon::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 739 · function

```
enable_if<typename gtl_and<y_r_shrink3,typename is_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::shrink(rectangle_type & rectangle,direction_2d dir,typename rectangle_coordinate_type<rectangle_type>::type shrinking)
```

Возвращает результат bloat с аргументами rectangle, dir, -shrinking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает bloat(rectangle, dir, -shrinking)
```

<a id="sym-1728811"></a>

## boost::polygon::encompass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 753 · function

```
boost::polygon::encompass(rectangle_type & rectangle,const interval_type & b,orientation_2d orient)
```

AST · строки 753–760

```
754 Объявляет — typename rectangle_interval_type<rectangle_type>::type ivl = get(rectangle, orient);
755 Если (encompass(ivl, b))
756   Вызывает set(rectangle, orient, ivl)
757   Возвращает true
759 Возвращает false
```

<a id="sym-1728812"></a>

## boost::polygon::encompass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 771 · function

```
boost::polygon::encompass(rectangle_type_1 & rectangle,const rectangle_type_2 & b)
```

AST · строки 771–775

```
773 Возвращает encompass(rectangle, horizontal(b), HORIZONTAL) | encompass(rectangle, vertical(b), VERTICAL)
```

<a id="sym-1728813"></a>

## boost::polygon::encompass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 786 · function

```
boost::polygon::encompass(rectangle_type_1 & rectangle,const point_type & b)
```

AST · строки 786–797

```
787 Объявляет — typename rectangle_interval_type<rectangle_type_1>::type hivl, vivl;
788 Записывает в hivl значение horizontal(rectangle)
789 Записывает в vivl значение vertical(rectangle)
791 Объявляет — bool retval = encompass(hivl, x(b)) | encompass(vivl, y(b));
792 Если (retval)
793   Вызывает horizontal(rectangle, hivl)
794   Вызывает vertical(rectangle, vivl)
796 Возвращает retval
```

<a id="sym-1728814"></a>

## boost::polygon::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 807 · function

```
boost::polygon::center(point_type & center_point,const rectangle_type & rectangle)
```

AST · строки 807–811

```
808 Записывает в center_point значение construct<point_type>(center(horizontal(rectangle)), center(vertical(rectangle)))
810 Возвращает true
```

<a id="sym-1728815"></a>

## boost::polygon::get_corner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 820 · function

```
boost::polygon::get_corner(point_type & corner_point,const rectangle_type & rectangle,direction_2d direction_facing,direction_1d direction_turning)
```

AST · строки 820–827

```
821 Операция — typedef typename rectangle_coordinate_type<rectangle_type>::type Unit;
822 Объявляет — Unit u1 = get(rectangle, direction_facing);
823 Объявляет — Unit u2 = get(rectangle, direction_facing.turn(direction_turning));
824 Если (orientation_2d(direction_facing).to_int())
824   Вызывает std::swap(u1, u2)
825 Записывает в corner_point значение construct<point_type>(u1, u2)
826 Возвращает true
```

<a id="sym-1728816"></a>

## boost::polygon::get_half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 834 · function

```
enable_if<typename gtl_and<y_r_get_half,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type boost::polygon::get_half(const rectangle_type & rectangle,direction_2d dir)
```

AST · строки 834–838

```
835 Объявляет — rectangle_type retval(rectangle);
836 Вызывает set(retval, orientation_2d(dir), get_half(get(rectangle, orientation_2d(dir)), direction_1d(dir)))
837 Возвращает retval
```

<a id="sym-1728817"></a>

## boost::polygon::join_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 846 · function

```
boost::polygon::join_with(rectangle_type_1 & rectangle,const rectangle_type_2 & b)
```

AST · строки 846–862

```
847 Операция — typedef typename rectangle_interval_type<rectangle_type_1>::type Interval1;
848 Операция — typedef typename rectangle_interval_type<rectangle_type_2>::type Interval2;
849 Объявляет — Interval1 hi1 = get(rectangle, HORIZONTAL);
850 Объявляет — Interval1 vi1 = get(rectangle, VERTICAL);
851 Объявляет — Interval2 hi2 = get(b, HORIZONTAL), vi2 = get(b, VERTICAL);
852 Объявляет — Interval1 temp;
853 Если (equivalence(hi1, hi2) && join_with(vi1, vi2))
854   Вызывает vertical(rectangle, vi1)
855   Возвращает true
857 Если (equivalence(vi1, vi2) && join_with(hi1, hi2))
858   Вызывает horizontal(rectangle, hi1)
859   Возвращает true
861 Возвращает false
```

<a id="sym-1728818"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 871 · function

```
boost::polygon::euclidean_distance(const rectangle_type & lvalue,const point_type & rvalue,orientation_2d orient)
```

AST · строки 871–873

```
872 Возвращает euclidean_distance(get(lvalue, orient), get(rvalue, orient))
```

<a id="sym-1728819"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 883 · function

```
boost::polygon::euclidean_distance(const rectangle_type & lvalue,const rectangle_type_2 & rvalue,orientation_2d orient)
```

AST · строки 883–885

```
884 Возвращает euclidean_distance(get(lvalue, orient), get(rvalue, orient))
```

<a id="sym-1728820"></a>

## boost::polygon::square_euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 894 · function

```
boost::polygon::square_euclidean_distance(rectangle_type & lvalue,const point_type & rvalue)
```

AST · строки 894–899

```
895 Объявляет — typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::coordinate_difference xdist, ydist;
896 Записывает в xdist значение euclidean_distance(lvalue, rvalue, HORIZONTAL)
897 Записывает в ydist значение euclidean_distance(lvalue, rvalue, VERTICAL)
898 Возвращает (xdist * xdist) + (ydist * ydist)
```

<a id="sym-1728821"></a>

## boost::polygon::square_euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 908 · function

```
boost::polygon::square_euclidean_distance(const rectangle_type & lvalue,const rectangle_type_2 & rvalue)
```

AST · строки 908–913

```
909 Объявляет — typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::coordinate_difference xdist, ydist;
910 Записывает в xdist значение euclidean_distance(lvalue, rvalue, HORIZONTAL)
911 Записывает в ydist значение euclidean_distance(lvalue, rvalue, VERTICAL)
912 Возвращает (xdist * xdist) + (ydist * ydist)
```

<a id="sym-1728822"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 921 · function

```
boost::polygon::euclidean_distance(rectangle_type & lvalue,const point_type & rvalue)
```

AST · строки 921–923

```
922 Возвращает std::sqrt((double)(square_euclidean_distance(lvalue, rvalue)))
```

<a id="sym-1728823"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 931 · function

```
boost::polygon::euclidean_distance(const rectangle_type & lvalue,const rectangle_type_2 & rvalue)
```

AST · строки 931–934

```
932 Объявляет — double val = (int)square_euclidean_distance(lvalue, rvalue);
933 Возвращает std::sqrt(val)
```

<a id="sym-1728824"></a>

## boost::polygon::manhattan_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 943 · function

```
boost::polygon::manhattan_distance(rectangle_type & lvalue,const point_type & rvalue)
```

AST · строки 943–948

```
944 Объявляет — typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::coordinate_difference xdist, ydist;
945 Записывает в xdist значение euclidean_distance(lvalue, rvalue, HORIZONTAL)
946 Записывает в ydist значение euclidean_distance(lvalue, rvalue, VERTICAL)
947 Возвращает xdist + ydist
```

<a id="sym-1728825"></a>

## boost::polygon::manhattan_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 957 · function

```
boost::polygon::manhattan_distance(const rectangle_type & lvalue,const rectangle_type_2 & rvalue)
```

AST · строки 957–962

```
958 Объявляет — typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::coordinate_difference xdist, ydist;
959 Записывает в xdist значение euclidean_distance(lvalue, rvalue, HORIZONTAL)
960 Записывает в ydist значение euclidean_distance(lvalue, rvalue, VERTICAL)
961 Возвращает xdist + ydist
```

<a id="sym-1728826"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 969 · function

```
enable_if<typename gtl_and<y_r_scale_up,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::scale_up(rectangle_type & rectangle,typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::unsigned_area_type factor)
```

AST · строки 969–976

```
971 Объявляет — typename rectangle_interval_type<rectangle_type>::type h = horizontal(rectangle);
972 Вызывает horizontal(rectangle, scale_up(h, factor))
973 Объявляет — typename rectangle_interval_type<rectangle_type>::type v = vertical(rectangle);
974 Вызывает vertical(rectangle, scale_up(v, factor))
975 Возвращает rectangle
```

<a id="sym-1728827"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 983 · function

```
enable_if<typename gtl_and<y_r_scale_down,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::scale_down(rectangle_type & rectangle,typename coordinate_traits<typename rectangle_coordinate_type<rectangle_type>::type>::unsigned_area_type factor)
```

AST · строки 983–990

```
985 Объявляет — typename rectangle_interval_type<rectangle_type>::type h = horizontal(rectangle);
986 Вызывает horizontal(rectangle, scale_down(h, factor))
987 Объявляет — typename rectangle_interval_type<rectangle_type>::type v = vertical(rectangle);
988 Вызывает vertical(rectangle, scale_down(v, factor))
989 Возвращает rectangle
```

<a id="sym-1728828"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 997 · function

```
enable_if<typename gtl_and<y_r_scale,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::scale(rectangle_type & rectangle,const scaling_type & scaling)
```

AST · строки 997–1004

```
998 Объявляет — point_data<typename rectangle_coordinate_type<rectangle_type>::type> llp(xl(rectangle), yl(rectangle));
999 Объявляет — point_data<typename rectangle_coordinate_type<rectangle_type>::type> urp(xl(rectangle), yl(rectangle));
1000 Вызывает scale(llp, scaling)
1001 Вызывает scale(urp, scaling)
1002 Вызывает set_points(rectangle, llp, urp)
1003 Возвращает rectangle
```

<a id="sym-1728829"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 1011 · function

```
enable_if<typename gtl_and<y_r_transform,typename is_mutable_rectangle_concept<typename geometry_concept<rectangle_type>::type>::type>::type,rectangle_type>::type & boost::polygon::transform(rectangle_type & rectangle,const transformation_type & transformation)
```

AST · строки 1011–1018

```
1012 Объявляет — point_data<typename rectangle_coordinate_type<rectangle_type>::type> llp(xl(rectangle), yl(rectangle));
1013 Объявляет — point_data<typename rectangle_coordinate_type<rectangle_type>::type> urp(xh(rectangle), yh(rectangle));
1014 Вызывает transform(llp, transformation)
1015 Вызывает transform(urp, transformation)
1016 Вызывает set_points(rectangle, llp, urp)
1017 Возвращает rectangle
```

<a id="sym-1728830"></a>

## boost::polygon::less_rectangle_concept::less_rectangle_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 1025 · function

```
boost::polygon::less_rectangle_concept::less_rectangle_concept(orientation_2d orient=VERTICAL)
```

AST · строки 1025–1025

```
1025 Инициализирует — : orient_(orient)
1025 Пустое тело функции.
```

<a id="sym-1728831"></a>

## boost::polygon::less_rectangle_concept::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 1030 · function

```
boost::polygon::less_rectangle_concept::operator () (const rectangle_type_1 & a,const rectangle_type_2 & b) const
```

AST · строки 1030–1053

```
1032 Операция — typedef typename rectangle_coordinate_type<rectangle_type_1>::type Unit;
1033 Объявляет — Unit vl1 = get(get(a, orient_), LOW);
1034 Объявляет — Unit vl2 = get(get(b, orient_), LOW);
1035 Если (vl1 > vl2)
1035   Возвращает false
1036 Если (vl1 == vl2)
1037   Объявляет — orientation_2d perp = orient_.get_perpendicular();
1038   Объявляет — Unit hl1 = get(get(a, perp), LOW);
1039   Объявляет — Unit hl2 = get(get(b, perp), LOW);
1040   Если (hl1 > hl2)
1040     Возвращает false
1041   Если (hl1 == hl2)
1042     Объявляет — Unit vh1 = get(get(a, orient_), HIGH);
1043     Объявляет — Unit vh2 = get(get(b, orient_), HIGH);
1044     Если (vh1 > vh2)
1044       Возвращает false
1045     Если (vh1 == vh2)
1046       Объявляет — Unit hh1 = get(get(a, perp), HIGH);
1047       Объявляет — Unit hh2 = get(get(b, perp), HIGH);
1048       Возвращает hh1 < hh2
1052 Возвращает true
```

<a id="sym-1728832"></a>

## boost::polygon::rectangle_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 1059 · function

```
void boost::polygon::rectangle_data::set(orientation_2d orient,const interval_type_1 & interval)
```

AST · строки 1059–1061

```
1060 Вызывает assign(ranges_[orient.to_int()], interval)
```

<a id="sym-1728833"></a>

## boost::polygon::rectangle_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 1065 · function

```
rectangle_data<T> & boost::polygon::rectangle_data::operator =(const T2 & rvalue)
```

Границы Ctags · строки 1065–1068

```
1066 Вызывает assign(*this, rvalue)
1067 Возвращает *this
```

<a id="sym-1728834"></a>

## boost::polygon::rectangle_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_concept.hpp, строка 1072 · function

```
bool boost::polygon::rectangle_data::operator ==(const T2 & rvalue) const
```

Возвращает результат equivalence с аргументами *this, rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1074

```
1073 Возвращает equivalence(*this, rvalue)
```

<a id="sym-1728835"></a>

## boost::polygon::rectangle_data::rectangle_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 22 · function

```
boost::polygon::rectangle_data::rectangle_data()
```

AST · строки 22–22

```
22 Инициализирует — :ranges_()
22 Пустое тело функции.
```

<a id="sym-1728836"></a>

## boost::polygon::rectangle_data::rectangle_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 23 · function

```
boost::polygon::rectangle_data::rectangle_data(T xl,T yl,T xh,T yh)
```

AST · строки 23–28

```
23 Инициализирует — :ranges_()
24 Если (xl > xh)
24   Вызывает std::swap(xl, xh)
25 Если (yl > yh)
25   Вызывает std::swap(yl, yh)
26 Записывает в ranges_[HORIZONTAL] значение interval_data<T>(xl, xh)
27 Записывает в ranges_[VERTICAL] значение interval_data<T>(yl, yh)
```

<a id="sym-1728837"></a>

## boost::polygon::rectangle_data::rectangle_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 30 · function

```
boost::polygon::rectangle_data::rectangle_data(const interval_type_1 & hrange,const interval_type_2 & vrange)
```

AST · строки 30–32

```
31 Инициализирует — :ranges_()
32 Вызывает set(HORIZONTAL, hrange)
32 Вызывает set(VERTICAL, vrange)
```

<a id="sym-1728838"></a>

## boost::polygon::rectangle_data::rectangle_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 34 · function

```
boost::polygon::rectangle_data::rectangle_data(const rectangle_data & that)
```

AST · строки 34–34

```
34 Инициализирует — :ranges_()
34 Записывает в (*this) значение that
```

<a id="sym-1728839"></a>

## boost::polygon::rectangle_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 35 · function

```
rectangle_data & boost::polygon::rectangle_data::operator =(const rectangle_data & that)
```

Границы Ctags · строки 35–37

```
36 Записывает в ranges_[0] значение that.ranges_[0]
36 Записывает в ranges_[1] значение that.ranges_[1]
36 Возвращает *this
```

<a id="sym-1728840"></a>

## boost::polygon::rectangle_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 39 · prototype

```
rectangle_data & boost::polygon::rectangle_data::operator =(const T2 & rvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728841"></a>

## boost::polygon::rectangle_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 42 · prototype

```
bool boost::polygon::rectangle_data::operator ==(const T2 & rvalue) const
```

[Разбор связанной реализации](symbols-1729.md#sym-1728834)

<a id="sym-1728842"></a>

## boost::polygon::rectangle_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 44 · function

```
bool boost::polygon::rectangle_data::operator !=(const T2 & rvalue) const
```

AST · строки 44–44

```
44 Возвращает !((*this) == rvalue)
```

<a id="sym-1728843"></a>

## boost::polygon::rectangle_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 46 · function

```
interval_data<coordinate_type> boost::polygon::rectangle_data::get(orientation_2d orient) const
```

AST · строки 46–47

```
47 Возвращает ranges_[orient.to_int()]
```

<a id="sym-1728844"></a>

## boost::polygon::rectangle_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 48 · function

```
coordinate_type boost::polygon::rectangle_data::get(direction_2d dir) const
```

AST · строки 48–50

```
49 Возвращает ranges_[orientation_2d(dir).to_int()].get(direction_1d(dir))
```

<a id="sym-1728845"></a>

## boost::polygon::rectangle_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 51 · function

```
void boost::polygon::rectangle_data::set(direction_2d dir,coordinate_type value)
```

AST · строки 51–53

```
52 Возвращает ranges_[orientation_2d(dir).to_int()].set(direction_1d(dir), value)
```

<a id="sym-1728846"></a>

## boost::polygon::rectangle_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_data.hpp, строка 55 · prototype

```
void boost::polygon::rectangle_data::set(orientation_2d orient,const interval_type_1 & interval)
```

[Разбор связанной реализации](symbols-1729.md#sym-1728832)

<a id="sym-1728847"></a>

## boost::polygon::rectangle_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_traits.hpp, строка 24 · function

```
interval_type boost::polygon::rectangle_traits::get(const T & rectangle,orientation_2d orient)
```

Возвращает результат rectangle.get с аргументами orient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–25

```
25 Возвращает rectangle.get(orient)
```

<a id="sym-1728848"></a>

## boost::polygon::rectangle_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_traits.hpp, строка 31 · function

```
void boost::polygon::rectangle_mutable_traits::set(T & rectangle,orientation_2d orient,const T2 & interval)
```

Передаёт управление rectangle.set с аргументами orient, interval. Сам вызов записан как отдельная инструкция.

AST · строки 31–32

```
32 Вызывает rectangle.set(orient, interval)
```

<a id="sym-1728849"></a>

## boost::polygon::rectangle_mutable_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/rectangle_traits.hpp, строка 34 · function

```
T boost::polygon::rectangle_mutable_traits::construct(const T2 & interval_horizontal,const T3 & interval_vertical)
```

Возвращает результат T с аргументами interval_horizontal, interval_vertical. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
36 Возвращает T(interval_horizontal, interval_vertical)
```

<a id="sym-1728850"></a>

## boost::polygon::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 117 · function

```
boost::polygon::get(const Segment & segment,direction_1d dir)
```

AST · строки 117–119

```
118 Возвращает segment_traits<Segment>::get(segment, dir)
```

<a id="sym-1728851"></a>

## boost::polygon::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 134 · function

```
boost::polygon::set(Segment & segment,direction_1d dir,const Point & point)
```

AST · строки 134–136

```
135 Вызывает segment_mutable_traits<Segment>::set(segment, dir, point)
```

<a id="sym-1728852"></a>

## boost::polygon::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 154 · function

```
boost::polygon::construct(const Point1 & low,const Point2 & high)
```

Границы Ctags · строки 154–156

```
155 Возвращает segment_mutable_traits<Segment>::construct(low, high)
```

<a id="sym-1728853"></a>

## boost::polygon::copy_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 171 · function

```
boost::polygon::copy_construct(const Segment2 & segment)
```

Границы Ctags · строки 171–173

```
172 Возвращает construct<Segment1>(get(segment, LOW), get(segment, HIGH))
```

<a id="sym-1728854"></a>

## boost::polygon::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 188 · function

```
boost::polygon::assign(Segment1 & segment1,const Segment2 & segment2)
```

Границы Ctags · строки 188–190

```
189 Возвращает segment1 = copy_construct<Segment1>(segment2)
```

<a id="sym-1728855"></a>

## boost::polygon::equivalence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 205 · function

```
boost::polygon::equivalence(const Segment1 & segment1,const Segment2 & segment2)
```

AST · строки 205–208

```
206 Возвращает get(segment1, LOW) == get(segment2, LOW) && get(segment1, HIGH) == get(segment2, HIGH)
```

<a id="sym-1728856"></a>

## boost::polygon::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 220 · function

```
boost::polygon::low(const Segment & segment)
```

Возвращает результат get с аргументами segment, LOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает get(segment, LOW)
```

<a id="sym-1728857"></a>

## boost::polygon::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 234 · function

```
boost::polygon::high(const Segment & segment)
```

Возвращает результат get с аргументами segment, HIGH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–236

```
235 Возвращает get(segment, HIGH)
```

<a id="sym-1728858"></a>

## boost::polygon::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 249 · function

```
boost::polygon::center(const Segment & segment)
```

AST · строки 249–253

```
250 Возвращает construct<typename segment_point_type<Segment>::type>( (x(high(segment)) + x(low(segment)))/2, (y(high(segment)) + y(low(segment)))/2)
```

<a id="sym-1728859"></a>

## boost::polygon::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 268 · function

```
boost::polygon::low(Segment & segment,const Point & point)
```

Передаёт управление set с аргументами segment, LOW, point. Сам вызов записан как отдельная инструкция.

AST · строки 268–270

```
269 Вызывает set(segment, LOW, point)
```

<a id="sym-1728860"></a>

## boost::polygon::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 285 · function

```
boost::polygon::high(Segment & segment,const Point & point)
```

Передаёт управление set с аргументами segment, HIGH, point. Сам вызов записан как отдельная инструкция.

AST · строки 285–287

```
286 Вызывает set(segment, HIGH, point)
```

<a id="sym-1728861"></a>

## boost::polygon::orientation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 303 · function

```
boost::polygon::orientation(const Segment1 & segment1,const Segment2 & segment2)
```

AST · строки 303–329

```
304 Операция — typedef typename coordinate_traits< typename segment_traits<Segment1>::coordinate_type >::manhattan_area_type int_x2;
307 Операция — typedef typename coordinate_traits< typename segment_traits<Segment1>::coordinate_type >::unsigned_area_type uint_x2;
310 Объявляет — int_x2 a1 = (int_x2)x(high(segment1)) - (int_x2)x(low(segment1));
311 Объявляет — int_x2 b1 = (int_x2)y(high(segment1)) - (int_x2)y(low(segment1));
312 Объявляет — int_x2 a2 = (int_x2)x(high(segment2)) - (int_x2)x(low(segment2));
313 Объявляет — int_x2 b2 = (int_x2)y(high(segment2)) - (int_x2)y(low(segment2));
315 Объявляет — int sign1 = 0;
316 Объявляет — int sign2 = 0;
317 Если (a1 && b2)
318   Записывает в sign1 значение ((a1 > 0) ^ (b2 > 0)) ? -1 : 1
319 Если (a2 && b1)
320   Записывает в sign2 значение ((a2 > 0) ^ (b1 > 0)) ? -1 : 1
322 Если (sign1 != sign2)
323   Возвращает (sign1 < sign2) ? -1 : 1
324 Объявляет — uint_x2 a3 = (uint_x2)(a1 < 0 ? -a1 : a1) * (uint_x2)(b2 < 0 ? -b2 : b2);
325 Объявляет — uint_x2 b3 = (uint_x2)(b1 < 0 ? -b1 : b1) * (uint_x2)(a2 < 0 ? -a2 : a2);
326 Если (a3 == b3)
327   Возвращает 0
328 Возвращает ((a3 < b3) ^ (sign1 == 1)) ? 1 : -1
```

<a id="sym-1728862"></a>

## boost::polygon::orientation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 345 · function

```
boost::polygon::orientation(const Segment & segment,const Point & point)
```

AST · строки 345–348

```
346 Объявляет — Segment segment2 = construct<Segment>(high(segment), point);
347 Возвращает orientation(segment, segment2)
```

<a id="sym-1728863"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 363 · function

```
boost::polygon::contains(const Segment & segment,const Point & point,bool consider_touch=true)
```

AST · строки 363–376

```
365 Если (orientation(segment, point))
366   Возвращает false
367 Объявляет — rectangle_data<typename segment_coordinate_type<Segment>::type> rect;
368 Вызывает set_points(rect, low(segment), high(segment))
369 Если (!contains(rect, point, true))
370   Возвращает false
371 Если (!consider_touch && (equivalence(low(segment), point) || equivalence(high(segment), point)))
374   Возвращает false
375 Возвращает true
```

<a id="sym-1728864"></a>

## boost::polygon::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 391 · function

```
boost::polygon::contains(const Segment1 & segment1,const Segment2 & segment2,bool consider_touch=true)
```

AST · строки 391–395

```
393 Возвращает contains(segment1, get(segment2, LOW), consider_touch) && contains(segment1, get(segment2, HIGH), consider_touch)
```

<a id="sym-1728865"></a>

## boost::polygon::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 408 · function

```
boost::polygon::length(const Segment & segment)
```

AST · строки 408–410

```
409 Возвращает euclidean_distance(low(segment), high(segment))
```

<a id="sym-1728866"></a>

## boost::polygon::scale_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 422 · function

```
enable_if<typename gtl_and<y_s_scale_up,typename is_mutable_segment_concept<typename geometry_concept<Segment>::type>::type>::type,Segment>::type & boost::polygon::scale_up(Segment & segment,typename coordinate_traits<typename segment_coordinate_type<Segment>::type>::unsigned_area_type factor)
```

Границы Ctags · строки 422–431

```
426 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
427 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
428 Вызывает low(segment, scale_up(l, factor))
429 Вызывает high(segment, scale_up(h, factor))
430 Возвращает segment
```

<a id="sym-1728867"></a>

## boost::polygon::scale_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 443 · function

```
enable_if<typename gtl_and<y_s_scale_down,typename is_mutable_segment_concept<typename geometry_concept<Segment>::type>::type>::type,Segment>::type & boost::polygon::scale_down(Segment & segment,typename coordinate_traits<typename segment_coordinate_type<Segment>::type>::unsigned_area_type factor)
```

Границы Ctags · строки 443–452

```
447 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
448 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
449 Вызывает low(segment, scale_down(l, factor))
450 Вызывает high(segment, scale_down(h, factor))
451 Возвращает segment
```

<a id="sym-1728868"></a>

## boost::polygon::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 464 · function

```
enable_if<typename gtl_and<y_s_scale,typename is_mutable_segment_concept<typename geometry_concept<Segment>::type>::type>::type,Segment>::type & boost::polygon::scale(Segment & segment,const Scale & sc)
```

Границы Ctags · строки 464–470

```
465 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
466 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
467 Вызывает low(segment, scale(l, sc))
468 Вызывает high(segment, scale(h, sc))
469 Возвращает segment
```

<a id="sym-1728869"></a>

## boost::polygon::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 482 · function

```
enable_if<typename gtl_and<y_s_transform,typename is_mutable_segment_concept<typename geometry_concept<Segment>::type>::type>::type,Segment>::type & boost::polygon::transform(Segment & segment,const Transform & tr)
```

Границы Ctags · строки 482–488

```
483 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
484 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
485 Вызывает low(segment, transform(l, tr))
486 Вызывает high(segment, transform(h, tr))
487 Возвращает segment
```

<a id="sym-1728870"></a>

## boost::polygon::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 500 · function

```
enable_if<typename gtl_and<y_s_move,typename is_mutable_segment_concept<typename geometry_concept<Segment>::type>::type>::type,Segment>::type & boost::polygon::move(Segment & segment,orientation_2d orient,typename segment_coordinate_type<Segment>::type displacement)
```

Границы Ctags · строки 500–507

```
502 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
503 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
504 Вызывает low(segment, move(l, orient, displacement))
505 Вызывает high(segment, move(h, orient, displacement))
506 Возвращает segment
```

<a id="sym-1728871"></a>

## boost::polygon::convolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 522 · function

```
boost::polygon::convolve(Segment & segment,const Point & point)
```

Границы Ctags · строки 522–528

```
523 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
524 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
525 Вызывает low(segment, convolve(l, point))
526 Вызывает high(segment, convolve(h, point))
527 Возвращает segment
```

<a id="sym-1728872"></a>

## boost::polygon::deconvolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 543 · function

```
boost::polygon::deconvolve(Segment & segment,const Point & point)
```

Границы Ctags · строки 543–549

```
544 Объявляет — typename segment_point_type<Segment>::type l = low(segment);
545 Объявляет — typename segment_point_type<Segment>::type h = high(segment);
546 Вызывает low(segment, deconvolve(l, point))
547 Вызывает high(segment, deconvolve(h, point))
548 Возвращает segment
```

<a id="sym-1728873"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 564 · function

```
boost::polygon::abuts(const Segment1 & segment1,const Segment2 & segment2,direction_1d dir)
```

AST · строки 564–568

```
566 Возвращает dir.to_int() ? equivalence(low(segment2) , high(segment1)) : equivalence(low(segment1) , high(segment2))
```

<a id="sym-1728874"></a>

## boost::polygon::abuts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 583 · function

```
boost::polygon::abuts(const Segment1 & segment1,const Segment2 & segment2)
```

AST · строки 583–585

```
584 Возвращает abuts(segment1, segment2, HIGH) || abuts(segment1, segment2, LOW)
```

<a id="sym-1728875"></a>

## boost::polygon::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 601 · function

```
boost::polygon::intersects(const Segment1 & segment1,const Segment2 & segment2,bool consider_touch=true)
```

AST · строки 601–623

```
603 Объявляет — rectangle_data<typename segment_coordinate_type<Segment1>::type> rect1, rect2;
604 Вызывает set_points(rect1, low(segment1), high(segment1))
605 Вызывает set_points(rect2, low(segment2), high(segment2))
607 Если (!intersects(rect1, rect2, true))
608   Возвращает false
609 Объявляет — int or1_1 = orientation(segment1, low(segment2));
610 Объявляет — int or1_2 = orientation(segment1, high(segment2));
611 Если (or1_1 * or1_2 > 0)
612   Возвращает false
613 Объявляет — int or2_1 = orientation(segment2, low(segment1));
614 Объявляет — int or2_2 = orientation(segment2, high(segment1));
615 Если (or2_1 * or2_2 > 0)
616   Возвращает false
617 Если (consider_touch || (or1_1 && or1_2) || (or2_1 && or2_2))
618   Возвращает true
619 Если (or1_1 || or1_2)
620   Возвращает false
621 Возвращает intersects(vertical(rect1), vertical(rect2), false) || intersects(horizontal(rect1), horizontal(rect2), false)
```

<a id="sym-1728876"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 639 · function

```
boost::polygon::euclidean_distance(const Segment & segment,const Point & point)
```

AST · строки 639–663

```
640 Операция — typedef typename segment_distance_type<Segment>::type Unit;
641 Объявляет — Unit x1 = x(low(segment));
642 Объявляет — Unit y1 = y(low(segment));
643 Объявляет — Unit x2 = x(high(segment));
644 Объявляет — Unit y2 = y(high(segment));
645 Объявляет — Unit X = x(point);
646 Объявляет — Unit Y = y(point);
647 Объявляет — Unit A = X - x1;
648 Объявляет — Unit B = Y - y1;
649 Объявляет — Unit C = x2 - x1;
650 Объявляет — Unit D = y2 - y1;
651 Объявляет — Unit param = (A * C + B * D);
652 Объявляет — Unit length_sq = C * C + D * D;
653 Если (param > length_sq)
654   Возвращает euclidean_distance(high(segment), point)
655 Иначе
655   Если (param < 0.0)
656     Возвращает euclidean_distance(low(segment), point)
658 Если (length_sq == 0.0)
659   Возвращает 0.0
660 Объявляет — Unit denom = std::sqrt(length_sq);
661 Объявляет — Unit result = (A * D - C * B) / denom;
662 Возвращает (result < 0.0) ? -result : result
```

<a id="sym-1728877"></a>

## boost::polygon::euclidean_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_concept.hpp, строка 679 · function

```
boost::polygon::euclidean_distance(const Segment1 & segment1,const Segment2 & segment2)
```

AST · строки 679–692

```
680 Если (intersects(segment1, segment2))
681   Возвращает 0.0
682 Объявляет — typename segment_distance_type<Segment1>::type result1 = euclidean_distance(segment1, low(segment2)), result2 = euclidean_distance(segment1, high(segment2)), result3 = euclidean_distance(segment2, low(segment1)), result4 = euclidean_distance(segment2, high(segment1));
687 Если (result2 < result1)
688   Записывает в result1 значение result2
689 Если (result4 < result3)
690   Записывает в result3 значение result4
691 Возвращает (result1 < result3) ? result1 : result3
```

<a id="sym-1728878"></a>

## boost::polygon::segment_data::segment_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 27 · function

```
boost::polygon::segment_data::segment_data()
```

Границы Ctags · строки 27–31

```
31 Пустое тело функции.
```

<a id="sym-1728879"></a>

## boost::polygon::segment_data::segment_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 33 · function

```
boost::polygon::segment_data::segment_data(const point_type & low,const point_type & high)
```

AST · строки 33–36

```
34 Записывает в points_[LOW] значение low
35 Записывает в points_[HIGH] значение high
```

<a id="sym-1728880"></a>

## boost::polygon::segment_data::segment_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 38 · function

```
boost::polygon::segment_data::segment_data(const segment_data & that)
```

AST · строки 38–41

```
39 Записывает в points_[0] значение that.points_[0]
40 Записывает в points_[1] значение that.points_[1]
```

<a id="sym-1728881"></a>

## boost::polygon::segment_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 43 · function

```
segment_data & boost::polygon::segment_data::operator =(const segment_data & that)
```

Границы Ctags · строки 43–47

```
44 Записывает в points_[0] значение that.points_[0]
45 Записывает в points_[1] значение that.points_[1]
46 Возвращает *this
```

<a id="sym-1728882"></a>

## boost::polygon::segment_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 50 · function

```
segment_data & boost::polygon::segment_data::operator =(const SegmentType & that)
```

Границы Ctags · строки 50–53

```
51 Вызывает assign(*this, that)
52 Возвращает *this
```

<a id="sym-1728883"></a>

## boost::polygon::segment_data::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 55 · function

```
point_type boost::polygon::segment_data::get(direction_1d dir) const
```

AST · строки 55–57

```
56 Возвращает points_[dir.to_int()]
```

<a id="sym-1728884"></a>

## boost::polygon::segment_data::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 59 · function

```
void boost::polygon::segment_data::set(direction_1d dir,const point_type & point)
```

AST · строки 59–61

```
60 Записывает в points_[dir.to_int()] значение point
```

<a id="sym-1728885"></a>

## boost::polygon::segment_data::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 63 · function

```
point_type boost::polygon::segment_data::low() const
```

Возвращает результат индексирования points_ значением LOW. Проверка допустимости индекса внутри оператора [] зависит от типа points_.

AST · строки 63–65

```
64 Возвращает points_[LOW]
```

<a id="sym-1728886"></a>

## boost::polygon::segment_data::low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 67 · function

```
segment_data & boost::polygon::segment_data::low(const point_type & point)
```

Границы Ctags · строки 67–70

```
68 Записывает в points_[LOW] значение point
69 Возвращает *this
```

<a id="sym-1728887"></a>

## boost::polygon::segment_data::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 72 · function

```
point_type boost::polygon::segment_data::high() const
```

Возвращает результат индексирования points_ значением HIGH. Проверка допустимости индекса внутри оператора [] зависит от типа points_.

AST · строки 72–74

```
73 Возвращает points_[HIGH]
```

<a id="sym-1728888"></a>

## boost::polygon::segment_data::high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 76 · function

```
segment_data & boost::polygon::segment_data::high(const point_type & point)
```

Границы Ctags · строки 76–79

```
77 Записывает в points_[HIGH] значение point
78 Возвращает *this
```

<a id="sym-1728889"></a>

## boost::polygon::segment_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 81 · function

```
bool boost::polygon::segment_data::operator ==(const segment_data & that) const
```

AST · строки 81–84

```
82 Возвращает (points_[0] == that.points_[0]) && (points_[1] == that.points_[1])
```

<a id="sym-1728890"></a>

## boost::polygon::segment_data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 86 · function

```
bool boost::polygon::segment_data::operator !=(const segment_data & that) const
```

AST · строки 86–89

```
87 Возвращает (points_[0] != that.points_[0]) || (points_[1] != that.points_[1])
```

<a id="sym-1728891"></a>

## boost::polygon::segment_data::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 91 · function

```
bool boost::polygon::segment_data::operator <(const segment_data & that) const
```

AST · строки 91–96

```
92 Если (points_[0] != that.points_[0])
93   Возвращает points_[0] < that.points_[0]
95 Возвращает points_[1] < that.points_[1]
```

<a id="sym-1728892"></a>

## boost::polygon::segment_data::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 98 · function

```
bool boost::polygon::segment_data::operator <=(const segment_data & that) const
```

AST · строки 98–100

```
99 Возвращает !(that < *this)
```

<a id="sym-1728893"></a>

## boost::polygon::segment_data::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 102 · function

```
bool boost::polygon::segment_data::operator >(const segment_data & that) const
```

AST · строки 102–104

```
103 Возвращает that < *this
```

<a id="sym-1728894"></a>

## boost::polygon::segment_data::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_data.hpp, строка 106 · function

```
bool boost::polygon::segment_data::operator >=(const segment_data & that) const
```

AST · строки 106–108

```
107 Возвращает !((*this) < that)
```

<a id="sym-1728895"></a>

## boost::polygon::segment_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_traits.hpp, строка 26 · function

```
point_type boost::polygon::segment_traits::get(const segment_type & segment,direction_1d dir)
```

Возвращает результат segment.get с аргументами dir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает segment.get(dir)
```

<a id="sym-1728896"></a>

## boost::polygon::segment_mutable_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_traits.hpp, строка 38 · function

```
void boost::polygon::segment_mutable_traits::set(segment_type & segment,direction_1d dir,const point_type & point)
```

Передаёт управление segment.set с аргументами dir, point. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает segment.set(dir, point)
```

<a id="sym-1728897"></a>

## boost::polygon::segment_mutable_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_traits.hpp, строка 43 · function

```
segment_type boost::polygon::segment_mutable_traits::construct(const point_type & low,const point_type & high)
```

Возвращает результат segment_type с аргументами low, high. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает segment_type(low, high)
```

<a id="sym-1728898"></a>

## boost::polygon::intersect_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_utils.hpp, строка 42 · function

```
boost::polygon::intersect_segments(std::vector<std::pair<std::size_t,Segment>> & result,SegmentIterator first,SegmentIterator last)
```

AST · строки 42–73

```
45 Операция — typedef typename segment_traits<Segment>::coordinate_type Unit;
46 Операция — typedef typename scanline_base<Unit>::Point Point;
47 Операция — typedef typename scanline_base<Unit>::half_edge half_edge;
48 Операция — typedef int segment_id;
49 Объявляет — std::vector<std::pair<half_edge, segment_id> > half_edges;
50 Объявляет — std::vector<std::pair<half_edge, segment_id> > half_edges_out;
51 Объявляет — segment_id id_in = 0;
52 Вызывает half_edges.reserve(std::distance(first, last))
53 Цикл — for (; first != last; ++first)
54   Объявляет — Point l, h;
55   Вызывает assign(l, low(*first))
56   Вызывает assign(h, high(*first))
57   Вызывает half_edges.push_back(std::make_pair(half_edge(l, h), id_in++))
59 Вызывает half_edges_out.reserve(half_edges.size())
61 Если (half_edges.size() != 0)
62   Вызывает line_intersection<Unit>::validate_scan( half_edges_out, half_edges.begin(), half_edges.end())
66 Вызывает result.reserve(result.size() + half_edges_out.size())
67 Цикл — for (std::size_t i = 0; i < half_edges_out.size(); ++i)
68   Объявляет — std::size_t id = (std::size_t)(half_edges_out[i].second);
69   Объявляет — Point l = half_edges_out[i].first.first;
70   Объявляет — Point h = half_edges_out[i].first.second;
71   Вызывает result.push_back(std::make_pair(id, construct<Segment>(l, h)))
```

<a id="sym-1728899"></a>

## boost::polygon::intersect_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_utils.hpp, строка 95 · function

```
boost::polygon::intersect_segments(SegmentContainer & result,SegmentIterator first,SegmentIterator last)
```

AST · строки 95–127

```
99 Операция — typedef typename SegmentContainer::value_type segment_type;
100 Операция — typedef typename segment_traits<segment_type>::coordinate_type Unit;
101 Операция — typedef typename scanline_base<Unit>::Point Point;
102 Операция — typedef typename scanline_base<Unit>::half_edge half_edge;
103 Операция — typedef int segment_id;
104 Объявляет — std::vector<std::pair<half_edge, segment_id> > half_edges;
105 Объявляет — std::vector<std::pair<half_edge, segment_id> > half_edges_out;
106 Объявляет — segment_id id_in = 0;
107 Вызывает half_edges.reserve(std::distance(first, last))
108 Цикл — for (; first != last; ++first)
109   Объявляет — Point l, h;
110   Вызывает assign(l, low(*first))
111   Вызывает assign(h, high(*first))
112   Вызывает half_edges.push_back(std::make_pair(half_edge(l, h), id_in++))
114 Вызывает half_edges_out.reserve(half_edges.size())
116 Если (half_edges.size() != 0)
117   Вызывает line_intersection<Unit>::validate_scan( half_edges_out, half_edges.begin(), half_edges.end())
121 Вызывает result.reserve(result.size() + half_edges_out.size())
122 Цикл — for (std::size_t i = 0; i < half_edges_out.size(); ++i)
123   Объявляет — Point l = half_edges_out[i].first.first;
124   Объявляет — Point h = half_edges_out[i].first.second;
125   Вызывает result.push_back(construct<segment_type>(l, h))
```

<a id="sym-1728900"></a>

## boost::polygon::envelope_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/segment_utils.hpp, строка 147 · function

```
boost::polygon::envelope_segments(Rectangle & rect,SegmentIterator first,SegmentIterator last)
```

AST · строки 147–160

```
151 Цикл — for (SegmentIterator it = first; it != last; ++it)
152   Если (it == first)
153     Вызывает set_points(rect, low(*it), high(*it))
154   Иначе
155     Вызывает encompass(rect, low(*it))
156     Вызывает encompass(rect, high(*it))
159 Возвращает first != last
```

<a id="sym-1728901"></a>

## boost::polygon::axis_transformation::axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 88 · function

```
boost::polygon::axis_transformation::axis_transformation()
```

AST · строки 88–88

```
88 Инициализирует — : atr_(NULL_TRANSFORM)
88 Пустое тело функции.
```

<a id="sym-1728902"></a>

## boost::polygon::axis_transformation::axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 89 · function

```
boost::polygon::axis_transformation::axis_transformation(ATR atr)
```

AST · строки 89–89

```
89 Инициализирует — : atr_(atr)
89 Пустое тело функции.
```

<a id="sym-1728903"></a>

## boost::polygon::axis_transformation::axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 90 · function

```
boost::polygon::axis_transformation::axis_transformation(const axis_transformation & atr)
```

AST · строки 90–90

```
90 Инициализирует — : atr_(atr.atr_)
90 Пустое тело функции.
```

<a id="sym-1728904"></a>

## boost::polygon::axis_transformation::axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 92 · function

```
boost::polygon::axis_transformation::axis_transformation(const orientation_2d & orient)
```

AST · строки 92–98

```
93 Объявляет — const ATR tmp[2] = { NORTH_EAST, // sort x, then y EAST_NORTH // sort y, then x };
97 Записывает в atr_ значение tmp[orient.to_int()]
```

<a id="sym-1728905"></a>

## boost::polygon::axis_transformation::axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 100 · function

```
boost::polygon::axis_transformation::axis_transformation(const direction_2d & dir)
```

AST · строки 100–108

```
101 Объявляет — const ATR tmp[4] = { SOUTH_EAST, // sort x, then y NORTH_EAST, // sort x, then y EAST_SOUTH, // sort y, then x EAST_NORTH // sort y, then x };
107 Записывает в atr_ значение tmp[dir.to_int()]
```

<a id="sym-1728906"></a>

## boost::polygon::axis_transformation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 111 · function

```
axis_transformation & boost::polygon::axis_transformation::operator =(const axis_transformation & a)
```

Границы Ctags · строки 111–114

```
112 Записывает в atr_ значение a.atr_
113 Возвращает *this
```

<a id="sym-1728907"></a>

## boost::polygon::axis_transformation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 117 · function

```
axis_transformation & boost::polygon::axis_transformation::operator =(const ATR & atr)
```

Границы Ctags · строки 117–120

```
118 Записывает в atr_ значение atr
119 Возвращает *this
```

<a id="sym-1728908"></a>

## boost::polygon::axis_transformation::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 123 · function

```
bool boost::polygon::axis_transformation::operator ==(const axis_transformation & a) const
```

Результат определяет оператор == для левого операнда atr_ и правого операнда a.atr_.

AST · строки 123–125

```
124 Возвращает atr_ == a.atr_
```

<a id="sym-1728909"></a>

## boost::polygon::axis_transformation::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 128 · function

```
bool boost::polygon::axis_transformation::operator !=(const axis_transformation & a) const
```

AST · строки 128–130

```
129 Возвращает !(*this == a)
```

<a id="sym-1728910"></a>

## boost::polygon::axis_transformation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 133 · function

```
bool boost::polygon::axis_transformation::operator <(const axis_transformation & a) const
```

Результат определяет оператор < для левого операнда atr_ и правого операнда a.atr_.

AST · строки 133–135

```
134 Возвращает atr_ < a.atr_
```

<a id="sym-1728911"></a>

## boost::polygon::axis_transformation::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 138 · function

```
axis_transformation & boost::polygon::axis_transformation::operator +=(const axis_transformation & a)
```

Границы Ctags · строки 138–159

```
139 Объявляет — bool abit2 = (a.atr_ & 4) != 0;
140 Объявляет — bool abit1 = (a.atr_ & 2) != 0;
141 Объявляет — bool abit0 = (a.atr_ & 1) != 0;
142 Объявляет — bool bit2 = (atr_ & 4) != 0;
143 Объявляет — bool bit1 = (atr_ & 2) != 0;
144 Объявляет — bool bit0 = (atr_ & 1) != 0;
145 Объявляет — int indexes[2][2] = { { (int)bit2, (int)(!bit2) }, { (int)abit2, (int)(!abit2) } };
149 Объявляет — int zero_bits[2][2] = { {bit0, bit1}, {abit0, abit1} };
152 Объявляет — int nbit1 = zero_bits[0][1] ^ zero_bits[1][indexes[0][1]];
153 Объявляет — int nbit0 = zero_bits[0][0] ^ zero_bits[1][indexes[0][0]];
154 Записывает в indexes[0][0] значение indexes[1][indexes[0][0]]
155 Записывает в indexes[0][1] значение indexes[1][indexes[0][1]]
156 Объявляет — int nbit2 = indexes[0][0] & 1;
157 Записывает в atr_ значение (ATR)((nbit2 << 2) + (nbit1 << 1) + nbit0)
158 Возвращает *this
```

<a id="sym-1728912"></a>

## boost::polygon::axis_transformation::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 162 · function

```
axis_transformation boost::polygon::axis_transformation::operator +(const axis_transformation & a) const
```

AST · строки 162–165

```
163 Объявляет — axis_transformation retval(*this);
164 Возвращает retval+=a
```

<a id="sym-1728913"></a>

## boost::polygon::axis_transformation::populate_axis_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 169 · function

```
void boost::polygon::axis_transformation::populate_axis_array(INDIVIDUAL_AXIS axis_array[]) const
```

AST · строки 169–175

```
170 Объявляет — bool bit2 = (atr_ & 4) != 0;
171 Объявляет — bool bit1 = (atr_ & 2) != 0;
172 Объявляет — bool bit0 = (atr_ & 1) != 0;
173 Записывает в axis_array[1] значение (INDIVIDUAL_AXIS)(((int)(!bit2) << 1) + bit1)
174 Записывает в axis_array[0] значение (INDIVIDUAL_AXIS)(((int)(bit2) << 1) + bit0)
```

<a id="sym-1728914"></a>

## boost::polygon::axis_transformation::get_directions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 179 · function

```
void boost::polygon::axis_transformation::get_directions(direction_2d & horizontal_dir,direction_2d & vertical_dir) const
```

AST · строки 179–186

```
181 Объявляет — bool bit2 = (atr_ & 4) != 0;
182 Объявляет — bool bit1 = (atr_ & 2) != 0;
183 Объявляет — bool bit0 = (atr_ & 1) != 0;
184 Записывает в vertical_dir значение direction_2d((direction_2d_enum)(((int)(!bit2) << 1) + !bit1))
185 Записывает в horizontal_dir значение direction_2d((direction_2d_enum)(((int)(bit2) << 1) + !bit0))
```

<a id="sym-1728915"></a>

## boost::polygon::axis_transformation::combine_axis_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 190 · function

```
void boost::polygon::axis_transformation::combine_axis_arrays(INDIVIDUAL_AXIS this_array[],const INDIVIDUAL_AXIS that_array[])
```

AST · строки 190–203

```
192 Объявляет — int indexes[2] = { this_array[0] >> 1, this_array[1] >> 1 };
193 Объявляет — int zero_bits[2][2] = { { this_array[0] & 1, this_array[1] & 1 }, { that_array[0] & 1, that_array[1] & 1 } };
197 Записывает в this_array[0] значение (INDIVIDUAL_AXIS)((int)this_array[0] | ((int)zero_bits[0][0] ^ (int)zero_bits[1][indexes[0]]))
200 Записывает в this_array[1] значение (INDIVIDUAL_AXIS)((int)this_array[1] | ((int)zero_bits[0][1] ^ (int)zero_bits[1][indexes[1]]))
```

<a id="sym-1728916"></a>

## boost::polygon::axis_transformation::write_back_axis_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 207 · function

```
void boost::polygon::axis_transformation::write_back_axis_array(const INDIVIDUAL_AXIS this_array[])
```

AST · строки 207–212

```
208 Объявляет — int bit2 = ((int)this_array[0] & 2) != 0;
209 Объявляет — int bit1 = ((int)this_array[1] & 1);
210 Объявляет — int bit0 = ((int)this_array[0] & 1);
211 Записывает в atr_ значение ATR((bit2 << 2) + (bit1 << 1) + bit0)
```

<a id="sym-1728917"></a>

## boost::polygon::axis_transformation::set_directions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 216 · function

```
axis_transformation & boost::polygon::axis_transformation::set_directions(const direction_2d & horizontal_dir,const direction_2d & vertical_dir)
```

Границы Ctags · строки 216–223

```
218 Объявляет — int bit2 = (static_cast<orientation_2d>(horizontal_dir).to_int()) != 0;
219 Объявляет — int bit1 = !(vertical_dir.to_int() & 1);
220 Объявляет — int bit0 = !(horizontal_dir.to_int() & 1);
221 Записывает в atr_ значение ATR((bit2 << 2) + (bit1 << 1) + bit0)
222 Возвращает *this
```

<a id="sym-1728918"></a>

## boost::polygon::axis_transformation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 227 · function

```
void boost::polygon::axis_transformation::transform(coordinate_type & x,coordinate_type & y) const
```

AST · строки 227–234

```
228 Объявляет — int bit2 = (atr_ & 4) != 0;
229 Объявляет — int bit1 = (atr_ & 2) != 0;
230 Объявляет — int bit0 = (atr_ & 1) != 0;
231 Обновляет x операцией *= с -((bit0 << 1) - 1)
232 Обновляет y операцией *= с -((bit1 << 1) - 1)
233 Вызывает predicated_swap(bit2 != 0, x, y)
```

<a id="sym-1728919"></a>

## boost::polygon::axis_transformation::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 237 · function

```
axis_transformation & boost::polygon::axis_transformation::invert()
```

Границы Ctags · строки 237–247

```
238 Объявляет — int bit2 = ((atr_ & 4) != 0);
239 Объявляет — int bit1 = ((atr_ & 2) != 0);
240 Объявляет — int bit0 = ((atr_ & 1) != 0);
242 Вызывает predicated_swap(bit2 != 0, bit0, bit1)
243 Записывает в bit1 значение bit1 << 1
244 Записывает в atr_ значение (ATR)(atr_ & (32+16+8+4))
245 Записывает в atr_ значение (ATR)(atr_ | bit0 | bit1)
246 Возвращает *this
```

<a id="sym-1728920"></a>

## boost::polygon::axis_transformation::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 250 · function

```
axis_transformation boost::polygon::axis_transformation::inverse() const
```

AST · строки 250–253

```
251 Объявляет — axis_transformation retval(*this);
252 Возвращает retval.invert()
```

<a id="sym-1728921"></a>

## boost::polygon::anisotropic_scale_factor::anisotropic_scale_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 265 · function

```
boost::polygon::anisotropic_scale_factor::anisotropic_scale_factor()
```

AST · строки 265–268

```
266 Записывает в scale_[0] значение 1
267 Записывает в scale_[1] значение 1
```

<a id="sym-1728922"></a>

## boost::polygon::anisotropic_scale_factor::anisotropic_scale_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 269 · function

```
boost::polygon::anisotropic_scale_factor::anisotropic_scale_factor(scale_factor_type xscale,scale_factor_type yscale)
```

AST · строки 269–273

```
271 Записывает в scale_[0] значение xscale
272 Записывает в scale_[1] значение yscale
```

<a id="sym-1728923"></a>

## boost::polygon::anisotropic_scale_factor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 276 · function

```
scale_factor_type boost::polygon::anisotropic_scale_factor::get(orientation_2d orient) const
```

AST · строки 276–278

```
277 Возвращает scale_[orient.to_int()]
```

<a id="sym-1728924"></a>

## boost::polygon::anisotropic_scale_factor::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 281 · function

```
void boost::polygon::anisotropic_scale_factor::set(orientation_2d orient,scale_factor_type value)
```

AST · строки 281–283

```
282 Записывает в scale_[orient.to_int()] значение value
```

<a id="sym-1728925"></a>

## boost::polygon::anisotropic_scale_factor::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 285 · function

```
scale_factor_type boost::polygon::anisotropic_scale_factor::x() const
```

Возвращает результат индексирования scale_ значением HORIZONTAL. Проверка допустимости индекса внутри оператора [] зависит от типа scale_.

AST · строки 285–287

```
286 Возвращает scale_[HORIZONTAL]
```

<a id="sym-1728926"></a>

## boost::polygon::anisotropic_scale_factor::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 289 · function

```
scale_factor_type boost::polygon::anisotropic_scale_factor::y() const
```

Возвращает результат индексирования scale_ значением VERTICAL. Проверка допустимости индекса внутри оператора [] зависит от типа scale_.

AST · строки 289–291

```
290 Возвращает scale_[VERTICAL]
```

<a id="sym-1728927"></a>

## boost::polygon::anisotropic_scale_factor::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 293 · function

```
void boost::polygon::anisotropic_scale_factor::x(scale_factor_type value)
```

AST · строки 293–295

```
294 Записывает в scale_[HORIZONTAL] значение value
```

<a id="sym-1728928"></a>

## boost::polygon::anisotropic_scale_factor::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 297 · function

```
void boost::polygon::anisotropic_scale_factor::y(scale_factor_type value)
```

AST · строки 297–299

```
298 Записывает в scale_[VERTICAL] значение value
```

<a id="sym-1728929"></a>

## boost::polygon::anisotropic_scale_factor::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 302 · function

```
anisotropic_scale_factor boost::polygon::anisotropic_scale_factor::operator +(const anisotropic_scale_factor & s) const
```

AST · строки 302–305

```
303 Объявляет — anisotropic_scale_factor<scale_factor_type> retval(*this);
304 Возвращает retval += s
```

<a id="sym-1728930"></a>

## boost::polygon::anisotropic_scale_factor::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 308 · function

```
const anisotropic_scale_factor & boost::polygon::anisotropic_scale_factor::operator +=(const anisotropic_scale_factor & s)
```

Границы Ctags · строки 308–313

```
310 Обновляет scale_[0] операцией *= с s.scale_[0]
311 Обновляет scale_[1] операцией *= с s.scale_[1]
312 Возвращает *this
```

<a id="sym-1728931"></a>

## boost::polygon::anisotropic_scale_factor::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 316 · function

```
anisotropic_scale_factor & boost::polygon::anisotropic_scale_factor::transform(axis_transformation atr)
```

Границы Ctags · строки 316–324

```
317 Объявляет — direction_2d dirs[2];
318 Вызывает atr.get_directions(dirs[0], dirs[1])
319 Объявляет — scale_factor_type tmp[2] = {scale_[0], scale_[1]};
320 Цикл — for (int i = 0; i < 2; ++i)
321   Записывает в scale_[orientation_2d(dirs[i]).to_int()] значение tmp[i]
323 Возвращает *this
```

<a id="sym-1728932"></a>

## boost::polygon::anisotropic_scale_factor::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 328 · function

```
void boost::polygon::anisotropic_scale_factor::scale(coordinate_type & x,coordinate_type & y) const
```

AST · строки 328–333

```
329 Записывает в x значение scaling_policy<coordinate_type>::round( (scale_factor_type)x * get(HORIZONTAL))
331 Записывает в y значение scaling_policy<coordinate_type>::round( (scale_factor_type)y * get(HORIZONTAL))
```

<a id="sym-1728933"></a>

## boost::polygon::anisotropic_scale_factor::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 336 · function

```
anisotropic_scale_factor & boost::polygon::anisotropic_scale_factor::invert()
```

Границы Ctags · строки 336–340

```
337 Вызывает x(1/x())
338 Вызывает y(1/y())
339 Возвращает *this
```

<a id="sym-1728934"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 353 · function

```
boost::polygon::transformation::transformation()
```

AST · строки 353–353

```
353 Инициализирует — : atr_(), p_(0, 0)
353 Пустое тело функции.
```

<a id="sym-1728935"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 354 · function

```
boost::polygon::transformation::transformation(axis_transformation atr)
```

AST · строки 354–354

```
354 Инициализирует — : atr_(atr), p_(0, 0)
354 Пустое тело функции.
```

<a id="sym-1728936"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 355 · function

```
boost::polygon::transformation::transformation(axis_transformation::ATR atr)
```

AST · строки 355–355

```
355 Инициализирует — : atr_(atr), p_(0, 0)
355 Пустое тело функции.
```

<a id="sym-1728937"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 356 · function

```
boost::polygon::transformation::transformation(const transformation & tr)
```

AST · строки 356–356

```
356 Инициализирует — : atr_(tr.atr_), p_(tr.p_)
356 Пустое тело функции.
```

<a id="sym-1728938"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 359 · function

```
boost::polygon::transformation::transformation(const point_type & p)
```

AST · строки 359–361

```
359 Инициализирует — : atr_(), p_(0, 0)
360 Вызывает set_translation(p)
```

<a id="sym-1728939"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 364 · function

```
boost::polygon::transformation::transformation(axis_transformation atr,const point_type & p)
```

AST · строки 364–367

```
365 Инициализирует — : atr_(atr), p_(0, 0)
366 Вызывает set_translation(p)
```

<a id="sym-1728940"></a>

## boost::polygon::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 370 · function

```
boost::polygon::transformation::transformation(axis_transformation atr,const point_type & referencePt,const point_type & destinationPt)
```

AST · строки 370–383

```
372 Инициализирует — : atr_(), p_(0, 0)
373 Объявляет — transformation<coordinate_type> tmp(referencePt);
374 Объявляет — transformation<coordinate_type> rotRef(atr);
375 Объявляет — transformation<coordinate_type> tmpInverse = tmp.inverse();
376 Объявляет — point_type decon(referencePt);
377 Вызывает deconvolve(decon, destinationPt)
378 Объявляет — transformation<coordinate_type> displacement(decon);
379 Обновляет tmp операцией += с rotRef
380 Обновляет tmp операцией += с tmpInverse
381 Обновляет tmp операцией += с displacement
382 Записывает в (*this) значение tmp
```

<a id="sym-1728941"></a>

## boost::polygon::transformation::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 386 · function

```
bool boost::polygon::transformation::operator ==(const transformation & tr) const
```

AST · строки 386–388

```
387 Возвращает (atr_ == tr.atr_) && (p_ == tr.p_)
```

<a id="sym-1728942"></a>

## boost::polygon::transformation::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 391 · function

```
bool boost::polygon::transformation::operator !=(const transformation & tr) const
```

AST · строки 391–393

```
392 Возвращает !(*this == tr)
```

<a id="sym-1728943"></a>

## boost::polygon::transformation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 396 · function

```
bool boost::polygon::transformation::operator <(const transformation & tr) const
```

AST · строки 396–398

```
397 Возвращает (atr_ < tr.atr_) || ((atr_ == tr.atr_) && (p_ < tr.p_))
```

<a id="sym-1728944"></a>

## boost::polygon::transformation::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 401 · function

```
transformation boost::polygon::transformation::operator +(const transformation & tr) const
```

AST · строки 401–404

```
402 Объявляет — transformation<coordinate_type> retval(*this);
403 Возвращает retval+=tr
```

<a id="sym-1728945"></a>

## boost::polygon::transformation::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 407 · function

```
const transformation & boost::polygon::transformation::operator +=(const transformation & tr)
```

Границы Ctags · строки 407–416

```
408 Объявляет — coordinate_type x, y;
409 Объявляет — transformation<coordinate_type> inv = inverse();
410 Вызывает inv.transform(x, y)
411 Вызывает p_.set(HORIZONTAL, p_.get(HORIZONTAL) + x)
412 Вызывает p_.set(VERTICAL, p_.get(VERTICAL) + y)
414 Обновляет atr_ операцией += с tr.atr_
415 Возвращает *this
```

<a id="sym-1728946"></a>

## boost::polygon::transformation::get_axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 419 · function

```
axis_transformation boost::polygon::transformation::get_axis_transformation() const
```

AST · строки 419–421

```
420 Возвращает atr_
```

<a id="sym-1728947"></a>

## boost::polygon::transformation::set_axis_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 424 · function

```
void boost::polygon::transformation::set_axis_transformation(const axis_transformation & atr)
```

Выполняет присваивание atr_ из atr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–426

```
425 Записывает в atr_ значение atr
```

<a id="sym-1728948"></a>

## boost::polygon::transformation::get_translation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 430 · function

```
void boost::polygon::transformation::get_translation(point_type & p) const
```

Передаёт управление assign с аргументами p, p_. Сам вызов записан как отдельная инструкция.

AST · строки 430–432

```
431 Вызывает assign(p, p_)
```

<a id="sym-1728949"></a>

## boost::polygon::transformation::set_translation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 436 · function

```
void boost::polygon::transformation::set_translation(const point_type & p)
```

Передаёт управление assign с аргументами p_, p. Сам вызов записан как отдельная инструкция.

AST · строки 436–438

```
437 Вызывает assign(p_, p)
```

<a id="sym-1728950"></a>

## boost::polygon::transformation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 441 · function

```
void boost::polygon::transformation::transform(coordinate_type & x,coordinate_type & y) const
```

AST · строки 441–445

```
442 Обновляет y операцией -= с p_.get(VERTICAL)
443 Обновляет x операцией -= с p_.get(HORIZONTAL)
444 Вызывает atr_.transform(x, y)
```

<a id="sym-1728951"></a>

## boost::polygon::transformation::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 448 · function

```
transformation & boost::polygon::transformation::invert()
```

Границы Ctags · строки 448–456

```
449 Объявляет — coordinate_type x = p_.get(HORIZONTAL), y = p_.get(VERTICAL);
450 Вызывает atr_.transform(x, y)
451 Обновляет x операцией *= с -1
452 Обновляет y операцией *= с -1
453 Записывает в p_ значение point_data<coordinate_type>(x, y)
454 Вызывает atr_.invert()
455 Возвращает *this
```

<a id="sym-1728952"></a>

## boost::polygon::transformation::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 459 · function

```
transformation boost::polygon::transformation::inverse() const
```

AST · строки 459–462

```
460 Объявляет — transformation<coordinate_type> ret_val(*this);
461 Возвращает ret_val.invert()
```

<a id="sym-1728953"></a>

## boost::polygon::transformation::get_directions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/transform.hpp, строка 464 · function

```
void boost::polygon::transformation::get_directions(direction_2d & horizontal_dir,direction_2d & vertical_dir) const
```

Возвращает результат atr_.get_directions с аргументами horizontal_dir, vertical_dir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает atr_.get_directions(horizontal_dir, vertical_dir)
```

<a id="sym-1728954"></a>

## boost::polygon::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 37 · function

```
enable_if<typename gtl_if<typename is_point_concept<typename geometry_concept<Point>::type>::type>::type,std::size_t>::type boost::polygon::insert(const Point & point,VB * vb)
```

AST · строки 37–39

```
38 Возвращает vb->insert_point(x(point), y(point))
```

<a id="sym-1728955"></a>

## boost::polygon::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 51 · function

```
boost::polygon::insert(const PointIterator first,const PointIterator last,VB * vb)
```

AST · строки 51–55

```
52 Цикл — for (PointIterator it = first; it != last; ++it)
53   Вызывает insert(*it, vb)
```

<a id="sym-1728956"></a>

## boost::polygon::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 65 · function

```
enable_if<typename gtl_if<typename is_segment_concept<typename geometry_concept<Segment>::type>::type>::type,std::size_t>::type boost::polygon::insert(const Segment & segment,VB * vb)
```

AST · строки 65–69

```
66 Возвращает vb->insert_segment( x(low(segment)), y(low(segment)), x(high(segment)), y(high(segment)))
```

<a id="sym-1728957"></a>

## boost::polygon::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 81 · function

```
boost::polygon::insert(const SegmentIterator first,const SegmentIterator last,VB * vb)
```

AST · строки 81–87

```
84 Цикл — for (SegmentIterator it = first; it != last; ++it)
85   Вызывает insert(*it, vb)
```

<a id="sym-1728958"></a>

## boost::polygon::construct_voronoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 99 · function

```
boost::polygon::construct_voronoi(const PointIterator first,const PointIterator last,VD * vd)
```

AST · строки 99–105

```
102 Объявляет — default_voronoi_builder builder;
103 Вызывает insert(first, last, &builder)
104 Вызывает builder.construct(vd)
```

<a id="sym-1728959"></a>

## boost::polygon::construct_voronoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 117 · function

```
boost::polygon::construct_voronoi(const SegmentIterator first,const SegmentIterator last,VD * vd)
```

AST · строки 117–123

```
120 Объявляет — default_voronoi_builder builder;
121 Вызывает insert(first, last, &builder)
122 Вызывает builder.construct(vd)
```

<a id="sym-1728960"></a>

## boost::polygon::construct_voronoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi.hpp, строка 144 · function

```
boost::polygon::construct_voronoi(const PointIterator p_first,const PointIterator p_last,const SegmentIterator s_first,const SegmentIterator s_last,VD * vd)
```

AST · строки 144–153

```
149 Объявляет — default_voronoi_builder builder;
150 Вызывает insert(p_first, p_last, &builder)
151 Вызывает insert(s_first, s_last, &builder)
152 Вызывает builder.construct(vd)
```

<a id="sym-1728961"></a>

## boost::polygon::voronoi_builder::voronoi_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 56 · function

```
boost::polygon::voronoi_builder::voronoi_builder()
```

AST · строки 56–56

```
56 Инициализирует — : index_(0)
56 Пустое тело функции.
```

<a id="sym-1728962"></a>

## boost::polygon::voronoi_builder::insert_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 59 · function

```
std::size_t boost::polygon::voronoi_builder::insert_point(const int_type & x,const int_type & y)
```

AST · строки 59–64

```
60 Вызывает site_events_.push_back(site_event_type(x, y))
61 Вызывает site_events_.back().initial_index(index_)
62 Вызывает site_events_.back().source_category(SOURCE_CATEGORY_SINGLE_POINT)
63 Возвращает index_++
```

<a id="sym-1728963"></a>

## boost::polygon::voronoi_builder::insert_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 70 · function

```
std::size_t boost::polygon::voronoi_builder::insert_segment(const int_type & x1,const int_type & y1,const int_type & x2,const int_type & y2)
```

AST · строки 70–95

```
74 Объявляет — point_type p1(x1, y1);
75 Вызывает site_events_.push_back(site_event_type(p1))
76 Вызывает site_events_.back().initial_index(index_)
77 Вызывает site_events_.back().source_category(SOURCE_CATEGORY_SEGMENT_START_POINT)
80 Объявляет — point_type p2(x2, y2);
81 Вызывает site_events_.push_back(site_event_type(p2))
82 Вызывает site_events_.back().initial_index(index_)
83 Вызывает site_events_.back().source_category(SOURCE_CATEGORY_SEGMENT_END_POINT)
86 Если (point_comparison_(p1, p2))
87   Вызывает site_events_.push_back(site_event_type(p1, p2))
88   Вызывает site_events_.back().source_category(SOURCE_CATEGORY_INITIAL_SEGMENT)
89 Иначе
90   Вызывает site_events_.push_back(site_event_type(p2, p1))
91   Вызывает site_events_.back().source_category(SOURCE_CATEGORY_REVERSE_SEGMENT)
93 Вызывает site_events_.back().initial_index(index_)
94 Возвращает index_++
```

<a id="sym-1728964"></a>

## boost::polygon::voronoi_builder::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 99 · function

```
void boost::polygon::voronoi_builder::construct(OUTPUT * output)
```

AST · строки 99–130

```
101 Вызывает output->_reserve(site_events_.size())
102 Вызывает init_sites_queue()
103 Вызывает init_beach_line(output)
106 Объявляет — event_comparison_predicate event_comparison;
107 Цикл с условием — while (!circle_events_.empty() || !(site_event_iterator_ == site_events_.end()))
109   Если (circle_events_.empty())
110     Вызывает process_site_event(output)
111   Иначе
111     Если (site_event_iterator_ == site_events_.end())
112       Вызывает process_circle_event(output)
113     Иначе
114       Если (event_comparison(*site_event_iterator_, circle_events_.top().first))
116         Вызывает process_site_event(output)
117       Иначе
118         Вызывает process_circle_event(output)
121   Цикл с условием — while (!circle_events_.empty() && !circle_events_.top().first.is_active())
123     Вызывает circle_events_.pop()
126 Вызывает beach_line_.clear()
129 Вызывает output->_build()
```

<a id="sym-1728965"></a>

## boost::polygon::voronoi_builder::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 132 · function

```
void boost::polygon::voronoi_builder::clear()
```

AST · строки 132–135

```
133 Записывает в index_ значение 0
134 Вызывает site_events_.clear()
```

<a id="sym-1728966"></a>

## boost::polygon::voronoi_builder::event_comparison_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 161 · function

```
bool boost::polygon::voronoi_builder::event_comparison_type::operator ()(const event_type & lhs,const event_type & rhs) const
```

Возвращает результат predicate с аргументами rhs.first, lhs.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает predicate(rhs.first, lhs.first)
```

<a id="sym-1728967"></a>

## boost::polygon::voronoi_builder::init_sites_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 170 · function

```
void boost::polygon::voronoi_builder::init_sites_queue()
```

AST · строки 170–186

```
172 Вызывает std::sort(site_events_.begin(), site_events_.end(), event_comparison_predicate())
176 Вызывает site_events_.erase(std::unique( site_events_.begin(), site_events_.end()), site_events_.end())
180 Цикл — for (std::size_t cur = 0; cur < site_events_.size(); ++cur)
181   Вызывает site_events_[cur].sorted_index(cur)
185 Записывает в site_event_iterator_ значение site_events_.begin()
```

<a id="sym-1728968"></a>

## boost::polygon::voronoi_builder::init_beach_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 189 · function

```
void boost::polygon::voronoi_builder::init_beach_line(OUTPUT * output)
```

AST · строки 189–215

```
190 Если (site_events_.empty())
191   Завершает вызов без значения
192 Если (site_events_.size() == 1)
194   Вызывает output->_process_single_site(site_events_[0])
195   Операция — ++site_event_iterator_
196 Иначе
197   Объявляет — int skip = 0;
199   Цикл с условием — while (site_event_iterator_ != site_events_.end() && VP::is_vertical(site_event_iterator_->point0(), site_events_.begin()->point0()) && VP::is_vertical(*site_event_iterator_))
203     Операция — ++site_event_iterator_
204     Операция — ++skip
207   Если (skip == 1)
209     Вызывает init_beach_line_default(output)
210   Иначе
212     Вызывает init_beach_line_collinear_sites(output)
```

<a id="sym-1728969"></a>

## boost::polygon::voronoi_builder::init_beach_line_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 220 · function

```
void boost::polygon::voronoi_builder::init_beach_line_default(OUTPUT * output)
```

AST · строки 220–229

```
222 Объявляет — site_event_iterator_type it_first = site_events_.begin();
223 Объявляет — site_event_iterator_type it_second = site_events_.begin();
224 Операция — ++it_second
225 Вызывает insert_new_arc( *it_first, *it_first, *it_second, beach_line_.end(), output)
228 Операция — ++site_event_iterator_
```

<a id="sym-1728970"></a>

## boost::polygon::voronoi_builder::init_beach_line_collinear_sites

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 233 · function

```
void boost::polygon::voronoi_builder::init_beach_line_collinear_sites(OUTPUT * output)
```

AST · строки 233–252

```
234 Объявляет — site_event_iterator_type it_first = site_events_.begin();
235 Объявляет — site_event_iterator_type it_second = site_events_.begin();
236 Операция — ++it_second
237 Цикл с условием — while (it_second != site_event_iterator_)
239   Объявляет — key_type new_node(*it_first, *it_second);
242   Объявляет — edge_type* edge = output->_insert_new_edge(*it_first, *it_second).first;
245   Вызывает beach_line_.insert(beach_line_.end(), std::pair<key_type, value_type>(new_node, value_type(edge)))
249   Операция — ++it_first
250   Операция — ++it_second
```

<a id="sym-1728971"></a>

## boost::polygon::voronoi_builder::deactivate_circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 254 · function

```
void boost::polygon::voronoi_builder::deactivate_circle_event(value_type * value)
```

AST · строки 254–259

```
255 Если (value->circle_event())
256   Вызывает value->circle_event()->deactivate()
257   Вызывает value->circle_event(NULL)
```

<a id="sym-1728972"></a>

## boost::polygon::voronoi_builder::process_site_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 262 · function

```
void boost::polygon::voronoi_builder::process_site_event(OUTPUT * output)
```

AST · строки 262–362

```
264 Объявляет — site_event_type site_event = *site_event_iterator_;
267 Объявляет — site_event_iterator_type last = site_event_iterator_ + 1;
271 Если (!site_event.is_segment())
272   Цикл с условием — while (!end_points_.empty() && end_points_.top().first == site_event.point0())
274     Объявляет — beach_line_iterator b_it = end_points_.top().second;
275     Вызывает end_points_.pop()
276     Вызывает beach_line_.erase(b_it)
278 Иначе
279   Цикл с условием — while (last != site_events_.end() && last->is_segment() && last->point0() == site_event.point0())
281     Операция — ++last
286 Объявляет — key_type new_key(*site_event_iterator_);
287 Объявляет — beach_line_iterator right_it = beach_line_.lower_bound(new_key);
289 Цикл — for (; site_event_iterator_ != last; ++site_event_iterator_)
290   Записывает в site_event значение *site_event_iterator_
291   Объявляет — beach_line_iterator left_it = right_it;
296   Если (right_it == beach_line_.end())
299     Операция — --left_it
302     Объявляет — const site_event_type& site_arc = left_it->first.right_site();
305     Записывает в right_it значение insert_new_arc( site_arc, site_arc, site_event, right_it, output)
311     Вызывает activate_circle_event(left_it->first.left_site(), left_it->first.right_site(), site_event, right_it)
314   Иначе
314     Если (right_it == beach_line_.begin())
316       Объявляет — const site_event_type& site_arc = right_it->first.left_site();
319       Записывает в left_it значение insert_new_arc( site_arc, site_arc, site_event, right_it, output)
323       Если (site_event.is_segment())
324         Вызывает site_event.inverse()
330       Вызывает activate_circle_event(site_event, right_it->first.left_site(), right_it->first.right_site(), right_it)
332       Записывает в right_it значение left_it
333     Иначе
336       Объявляет — const site_event_type& site_arc2 = right_it->first.left_site();
337       Объявляет — const site_event_type& site3 = right_it->first.right_site();
340       Вызывает deactivate_circle_event(&right_it->second)
341       Операция — --left_it
342       Объявляет — const site_event_type& site_arc1 = left_it->first.right_site();
343       Объявляет — const site_event_type& site1 = left_it->first.left_site();
346       Объявляет — beach_line_iterator new_node_it = insert_new_arc(site_arc1, site_arc2, site_event, right_it, output);
352       Вызывает activate_circle_event(site1, site_arc1, site_event, new_node_it)
355       Если (site_event.is_segment())
356         Вызывает site_event.inverse()
358       Вызывает activate_circle_event(site_event, site_arc2, site3, right_it)
359       Записывает в right_it значение new_node_it
```

<a id="sym-1728973"></a>

## boost::polygon::voronoi_builder::process_circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 374 · function

```
void boost::polygon::voronoi_builder::process_circle_event(OUTPUT * output)
```

AST · строки 374–430

```
376 Объявляет — const event_type& e = circle_events_.top();
377 Объявляет — const circle_event_type& circle_event = e.first;
378 Объявляет — beach_line_iterator it_first = e.second;
379 Объявляет — beach_line_iterator it_last = it_first;
382 Объявляет — site_event_type site3 = it_first->first.right_site();
385 Объявляет — edge_type* bisector2 = it_first->second.edge();
388 Операция — --it_first
389 Объявляет — edge_type* bisector1 = it_first->second.edge();
392 Объявляет — site_event_type site1 = it_first->first.left_site();
394 Если (!site1.is_segment() && site3.is_segment() && site3.point1() == site1.point0())
396   Вызывает site3.inverse()
400 Вызывает const_cast<key_type&>(it_first->first).right_site(site3)
403 Вызывает it_first->second.edge(output->_insert_new_edge( site1, site3, circle_event, bisector1, bisector2).first)
407 Вызывает beach_line_.erase(it_last)
408 Записывает в it_last значение it_first
411 Вызывает circle_events_.pop()
415 Если (it_first != beach_line_.begin())
416   Вызывает deactivate_circle_event(&it_first->second)
417   Операция — --it_first
418   Объявляет — const site_event_type& site_l1 = it_first->first.left_site();
419   Вызывает activate_circle_event(site_l1, site1, site3, it_last)
424 Операция — ++it_last
425 Если (it_last != beach_line_.end())
426   Вызывает deactivate_circle_event(&it_last->second)
427   Объявляет — const site_event_type& site_r1 = it_last->first.right_site();
428   Вызывает activate_circle_event(site1, site3, site_r1, it_last)
```

<a id="sym-1728974"></a>

## boost::polygon::voronoi_builder::insert_new_arc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 434 · function

```
beach_line_iterator boost::polygon::voronoi_builder::insert_new_arc(const site_event_type & site_arc1,const site_event_type & site_arc2,const site_event_type & site_event,beach_line_iterator position,OUTPUT * output)
```

AST с фрагментами · строки 434–472

```
439 Объявляет — key_type new_left_node(site_arc1, site_event);
440 Объявляет — key_type new_right_node(site_event, site_arc2);
443 Если (site_event.is_segment())
444   Вызывает new_right_node.left_site().inverse()
448 Объявляет — std::pair<edge_type*, edge_type*> edges = output->_insert_new_edge(site_arc2, site_event);
450 Записывает в position значение beach_line_.insert(position, typename beach_line_type::value_type( new_right_node, value_type(edges.second)))
454 Если (site_event.is_segment())
458   Объявляет — key_type new_node(site_event, site_event);
459   Вызывает new_node.right_site().inverse()
460   Записывает в position значение beach_line_.insert(position, typename beach_line_type::value_type(new_node, value_type(NULL)))
464   Вызывает end_points_.push(std::make_pair(site_event.point1(), position))
467 Записывает в position значение beach_line_.insert(position, typename beach_line_type::value_type( new_left_node, value_type(edges.first)))
471 Возвращает position
```

<a id="sym-1728975"></a>

## boost::polygon::voronoi_builder::activate_circle_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 476 · function

```
void boost::polygon::voronoi_builder::activate_circle_event(const site_event_type & site1,const site_event_type & site2,const site_event_type & site3,beach_line_iterator bisector_node)
```

AST · строки 476–491

```
480 Объявляет — circle_event_type c_event;
482 Если (circle_formation_predicate_(site1, site2, site3, c_event))
486   Объявляет — event_type& e = circle_events_.push( std::pair<circle_event_type, beach_line_iterator>( c_event, bisector_node));
489   Вызывает bisector_node->second.circle_event(&e.first)
```

<a id="sym-1728976"></a>

## boost::polygon::voronoi_builder::end_point_comparison::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 496 · function

```
bool boost::polygon::voronoi_builder::end_point_comparison::operator () (const end_point_type & end1,const end_point_type & end2) const
```

Возвращает результат point_comparison с аргументами end2.first, end1.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает point_comparison(end2.first, end1.first)
```

<a id="sym-1728977"></a>

## boost::polygon::voronoi_builder::voronoi_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 513 · prototype

```
boost::polygon::voronoi_builder::voronoi_builder(const voronoi_builder &)
```

Комментарий исходника

```
Disallow copy constructor and operator=
```

<a id="sym-1728978"></a>

## boost::polygon::voronoi_builder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_builder.hpp, строка 514 · prototype

```
void boost::polygon::voronoi_builder::operator =(const voronoi_builder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1728979"></a>

## boost::polygon::voronoi_cell::voronoi_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 43 · function

```
boost::polygon::voronoi_cell::voronoi_cell(source_index_type source_index,source_category_type source_category)
```

AST · строки 43–47

```
44 Инициализирует — : source_index_(source_index), incident_edge_(NULL), color_(source_category)
47 Пустое тело функции.
```

<a id="sym-1728980"></a>

## boost::polygon::voronoi_cell::contains_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 50 · function

```
bool boost::polygon::voronoi_cell::contains_point() const
```

AST · строки 50–53

```
51 Объявляет — source_category_type source_category = this->source_category();
52 Возвращает belongs(source_category, GEOMETRY_CATEGORY_POINT)
```

<a id="sym-1728981"></a>

## boost::polygon::voronoi_cell::contains_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 56 · function

```
bool boost::polygon::voronoi_cell::contains_segment() const
```

AST · строки 56–59

```
57 Объявляет — source_category_type source_category = this->source_category();
58 Возвращает belongs(source_category, GEOMETRY_CATEGORY_SEGMENT)
```

<a id="sym-1728982"></a>

## boost::polygon::voronoi_cell::source_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 61 · function

```
source_index_type boost::polygon::voronoi_cell::source_index() const
```

AST · строки 61–63

```
62 Возвращает source_index_
```

<a id="sym-1728983"></a>

## boost::polygon::voronoi_cell::source_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 65 · function

```
source_category_type boost::polygon::voronoi_cell::source_category() const
```

AST · строки 65–67

```
66 Возвращает static_cast<source_category_type>(color_ & SOURCE_CATEGORY_BITMASK)
```

<a id="sym-1728984"></a>

## boost::polygon::voronoi_cell::is_degenerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 70 · function

```
bool boost::polygon::voronoi_cell::is_degenerate() const
```

Результат определяет оператор == для левого операнда incident_edge_ и правого операнда NULL.

AST · строки 70–70

```
70 Возвращает incident_edge_ == NULL
```

<a id="sym-1728985"></a>

## boost::polygon::voronoi_cell::incident_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 72 · function

```
voronoi_edge_type * boost::polygon::voronoi_cell::incident_edge()
```

AST · строки 72–72

```
72 Возвращает incident_edge_
```

<a id="sym-1728986"></a>

## boost::polygon::voronoi_cell::incident_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 73 · function

```
const voronoi_edge_type * boost::polygon::voronoi_cell::incident_edge() const
```

AST · строки 73–73

```
73 Возвращает incident_edge_
```

<a id="sym-1728987"></a>

## boost::polygon::voronoi_cell::incident_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 74 · function

```
void boost::polygon::voronoi_cell::incident_edge(voronoi_edge_type * e)
```

Выполняет присваивание incident_edge_ из e. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в incident_edge_ значение e
```

<a id="sym-1728988"></a>

## boost::polygon::voronoi_cell::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 76 · function

```
color_type boost::polygon::voronoi_cell::color() const
```

AST · строки 76–76

```
76 Возвращает color_ >> BITS_SHIFT
```

<a id="sym-1728989"></a>

## boost::polygon::voronoi_cell::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 77 · function

```
void boost::polygon::voronoi_cell::color(color_type color) const
```

AST · строки 77–80

```
78 Обновляет color_ операцией &= с BITS_MASK
79 Обновляет color_ операцией |= с color << BITS_SHIFT
```

<a id="sym-1728990"></a>

## boost::polygon::voronoi_vertex::voronoi_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 106 · function

```
boost::polygon::voronoi_vertex::voronoi_vertex(const coordinate_type & x,const coordinate_type & y)
```

AST · строки 106–110

```
106 Инициализирует — : x_(x), y_(y), incident_edge_(NULL), color_(0)
110 Пустое тело функции.
```

<a id="sym-1728991"></a>

## boost::polygon::voronoi_vertex::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 112 · function

```
const coordinate_type & boost::polygon::voronoi_vertex::x() const
```

Границы Ctags · строки 112–112

```
112 Возвращает x_
```

<a id="sym-1728992"></a>

## boost::polygon::voronoi_vertex::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 113 · function

```
const coordinate_type & boost::polygon::voronoi_vertex::y() const
```

Границы Ctags · строки 113–113

```
113 Возвращает y_
```

<a id="sym-1728993"></a>

## boost::polygon::voronoi_vertex::is_degenerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 115 · function

```
bool boost::polygon::voronoi_vertex::is_degenerate() const
```

Результат определяет оператор == для левого операнда incident_edge_ и правого операнда NULL.

AST · строки 115–115

```
115 Возвращает incident_edge_ == NULL
```

<a id="sym-1728994"></a>

## boost::polygon::voronoi_vertex::incident_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 117 · function

```
voronoi_edge_type * boost::polygon::voronoi_vertex::incident_edge()
```

AST · строки 117–117

```
117 Возвращает incident_edge_
```

<a id="sym-1728995"></a>

## boost::polygon::voronoi_vertex::incident_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 118 · function

```
const voronoi_edge_type * boost::polygon::voronoi_vertex::incident_edge() const
```

AST · строки 118–118

```
118 Возвращает incident_edge_
```

<a id="sym-1728996"></a>

## boost::polygon::voronoi_vertex::incident_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 119 · function

```
void boost::polygon::voronoi_vertex::incident_edge(voronoi_edge_type * e)
```

Выполняет присваивание incident_edge_ из e. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в incident_edge_ значение e
```

<a id="sym-1728997"></a>

## boost::polygon::voronoi_vertex::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 121 · function

```
color_type boost::polygon::voronoi_vertex::color() const
```

AST · строки 121–121

```
121 Возвращает color_ >> BITS_SHIFT
```

<a id="sym-1728998"></a>

## boost::polygon::voronoi_vertex::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 122 · function

```
void boost::polygon::voronoi_vertex::color(color_type color) const
```

AST · строки 122–125

```
123 Обновляет color_ операцией &= с BITS_MASK
124 Обновляет color_ операцией |= с color << BITS_SHIFT
```

<a id="sym-1728999"></a>

## boost::polygon::voronoi_edge::voronoi_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 158 · function

```
boost::polygon::voronoi_edge::voronoi_edge(bool is_linear,bool is_primary)
```

AST · строки 158–169

```
158 Инициализирует — : cell_(NULL), vertex_(NULL), twin_(NULL), next_(NULL), prev_(NULL), color_(0)
165 Если (is_linear)
166   Обновляет color_ операцией |= с BIT_IS_LINEAR
167 Если (is_primary)
168   Обновляет color_ операцией |= с BIT_IS_PRIMARY
```

<a id="sym-1729000"></a>

## boost::polygon::voronoi_edge::cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/voronoi_diagram.hpp, строка 171 · function

```
voronoi_cell_type * boost::polygon::voronoi_edge::cell()
```

AST · строки 171–171

```
171 Возвращает cell_
```

