# Записи 1656001–1657000

[По модулям](README.md) · [Предыдущий том](symbols-1656.md) · [Следующий том](symbols-1658.md)

<a id="sym-1656001"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 251 · function

```
void boost::geometry::projections::detail::transform_geometry_wrapper::finish()
```

Передаёт управление geometry::convert с аргументами m_temp, m_out. Сам вызов записан как отдельная инструкция.

AST · строки 251–251

```
251 Вызывает geometry::convert(m_temp, m_out)
```

<a id="sym-1656002"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::transform_geometry_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 268 · function

```
boost::geometry::projections::detail::transform_geometry_wrapper::transform_geometry_wrapper(OutGeometry const & in,OutGeometry & out,bool input_angles)
```

AST · строки 268–273

```
269 Инициализирует — : m_out(out)
271 Если (! same_object(in, out))
272   Вызывает transform::apply(in, out, input_angles)
```

<a id="sym-1656003"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::transform_geometry_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 276 · function

```
boost::geometry::projections::detail::transform_geometry_wrapper::transform_geometry_wrapper(InGeometry const & in,OutGeometry & out,bool input_angles)
```

AST · строки 276–280

```
277 Инициализирует — : m_out(out)
279 Вызывает transform::apply(in, out, input_angles)
```

<a id="sym-1656004"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 282 · function

```
OutGeometry & boost::geometry::projections::detail::transform_geometry_wrapper::get()
```

Границы Ctags · строки 282–282

```
282 Возвращает m_out
```

<a id="sym-1656005"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 283 · function

```
void boost::geometry::projections::detail::transform_geometry_wrapper::finish()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1656006"></a>

## boost::geometry::projections::detail::transform_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 299 · function

```
bool boost::geometry::projections::detail::transform_range::apply(Proj1 const & proj1,Par1 const & par1,Proj2 const & proj2,Par2 const & par2,RangeIn const & in,RangeOut & out,Grids const & grids1,Grids const & grids2)
```

AST с фрагментами · строки 299–326

```
305 Объявляет — bool const input_angles = !par1.is_geocent && par1.is_latlong;
307 Объявляет — transform_geometry_wrapper<RangeOut, CT> wrapper(in, out, input_angles);
309 Объявляет — bool res = true;
310 Защищённый блок — try
312   Записывает в res значение pj_transform(proj1, par1, proj2, par2, wrapper.get(), grids1, grids2)
314   Обработчик исключения — catch (projection_exception const&)
316     Записывает в res значение false
318   Обработчик исключения — catch(...)
320     Операция — BOOST_RETHROW
323 Вызывает wrapper.finish()
325 Возвращает res
```

<a id="sym-1656007"></a>

## boost::geometry::projections::detail::transform_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 339 · function

```
bool boost::geometry::projections::detail::transform_multi::apply(Proj1 const & proj1,Par1 const & par1,Proj2 const & proj2,Par2 const & par2,MultiIn const & in,MultiOut & out,Grids const & grids1,Grids const & grids2)
```

AST · строки 339–351

```
344 Если (! same_object(in, out))
345   Вызывает range::resize(out, boost::size(in))
347 Возвращает apply(proj1, par1, proj2, par2, boost::begin(in), boost::end(in), boost::begin(out), grids1, grids2)
```

<a id="sym-1656008"></a>

## boost::geometry::projections::detail::transform_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 361 · function

```
bool boost::geometry::projections::detail::transform_multi::apply(Proj1 const & proj1,Par1 const & par1,Proj2 const & proj2,Par2 const & par2,InIt in_first,InIt in_last,OutIt out_first,Grids const & grids1,Grids const & grids2)
```

AST · строки 361–375

```
366 Объявляет — bool res = true;
367 Цикл — for ( ; in_first != in_last ; ++in_first, ++out_first )
369   Если ( ! Policy::apply(proj1, par1, proj2, par2, *in_first, *out_first, grids1, grids2) )
371     Записывает в res значение false
374 Возвращает res
```

<a id="sym-1656009"></a>

## boost::geometry::projections::detail::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 398 · function

```
bool boost::geometry::projections::detail::transform::apply(Proj1 const & proj1,Par1 const & par1,Proj2 const & proj2,Par2 const & par2,PointIn const & in,PointOut & out,Grids const & grids1,Grids const & grids2)
```

AST с фрагментами · строки 398–430

```
404 Объявляет — bool const input_angles = !par1.is_geocent && par1.is_latlong;
406 Объявляет — transform_geometry_wrapper<PointOut, CT> wrapper(in, out, input_angles);
408 Операция — typedef typename transform_geometry_wrapper<PointOut, CT>::type point_type;
409 Объявляет — point_type * ptr = boost::addressof(wrapper.get());
411 Объявляет — std::pair<point_type *, point_type *> range = std::make_pair(ptr, ptr + 1);
413 Объявляет — bool res = true;
414 Защищённый блок — try
416   Записывает в res значение pj_transform(proj1, par1, proj2, par2, range, grids1, grids2)
418   Обработчик исключения — catch (projection_exception const&)
420     Записывает в res значение false
422   Обработчик исключения — catch(...)
424     Операция — BOOST_RETHROW
427 Вызывает wrapper.finish()
429 Возвращает res
```

<a id="sym-1656010"></a>

## boost::geometry::projections::detail::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 448 · function

```
bool boost::geometry::projections::detail::transform::apply(Proj1 const & proj1,Par1 const & par1,Proj2 const & proj2,Par2 const & par2,SegmentIn const & in,SegmentOut & out,Grids const & grids1,Grids const & grids2)
```

AST с фрагментами · строки 448–490

```
454 Объявляет — bool const input_angles = !par1.is_geocent && par1.is_latlong;
456 Объявляет — transform_geometry_wrapper<SegmentOut, CT> wrapper(in, out, input_angles);
458 Операция — typedef typename geometry::point_type < typename transform_geometry_wrapper<SegmentOut, CT>::type >::type point_type;
463 Объявляет — point_type points[2];
465 Вызывает geometry::detail::assign_point_from_index<0>(wrapper.get(), points[0])
466 Вызывает geometry::detail::assign_point_from_index<1>(wrapper.get(), points[1])
468 Объявляет — std::pair<point_type*, point_type*> range = std::make_pair(points, points + 2);
470 Объявляет — bool res = true;
471 Защищённый блок — try
473   Записывает в res значение pj_transform(proj1, par1, proj2, par2, range, grids1, grids2)
475   Обработчик исключения — catch (projection_exception const&)
477     Записывает в res значение false
479   Обработчик исключения — catch(...)
481     Операция — BOOST_RETHROW
484 Вызывает geometry::detail::assign_point_to_index<0>(points[0], wrapper.get())
485 Вызывает geometry::detail::assign_point_to_index<1>(points[1], wrapper.get())
487 Вызывает wrapper.finish()
489 Возвращает res
```

<a id="sym-1656011"></a>

## boost::geometry::projections::detail::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 518 · function

```
bool boost::geometry::projections::detail::transform::apply(Proj1 const & proj1,Par1 const & par1,Proj2 const & proj2,Par2 const & par2,PolygonIn const & in,PolygonOut & out,Grids const & grids1,Grids const & grids2)
```

AST · строки 518–538

```
523 Объявляет — bool r1 = transform_range < CT >::apply(proj1, par1, proj2, par2, geometry::exterior_ring(in), geometry::exterior_ring(out), grids1, grids2);
530 Объявляет — bool r2 = transform_multi < transform_range<CT> >::apply(proj1, par1, proj2, par2, geometry::interior_rings(in), geometry::interior_rings(out), grids1, grids2);
537 Возвращает r1 && r2
```

<a id="sym-1656012"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 581 · function

```
boost::geometry::srs::transformation::transformation()
```

AST · строки 581–582

```
582 Пустое тело функции.
```

<a id="sym-1656013"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 595 · function

```
boost::geometry::srs::transformation::transformation(Parameters1 const & parameters1)
```

AST · строки 595–597

```
596 Инициализирует — : m_proj1(parameters1)
597 Пустое тело функции.
```

<a id="sym-1656014"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 600 · function

```
boost::geometry::srs::transformation::transformation(Proj1 const & parameters1)
```

AST · строки 600–602

```
601 Инициализирует — : m_proj1(parameters1)
602 Пустое тело функции.
```

<a id="sym-1656015"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 617 · function

```
boost::geometry::srs::transformation::transformation(Parameters1 const & parameters1,Parameters2 const & parameters2)
```

AST · строки 617–621

```
619 Инициализирует — : m_proj1(parameters1) , m_proj2(parameters2)
621 Пустое тело функции.
```

<a id="sym-1656016"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 634 · function

```
boost::geometry::srs::transformation::transformation(Parameters1 const & parameters1,Proj2 const & parameters2)
```

AST · строки 634–638

```
636 Инициализирует — : m_proj1(parameters1) , m_proj2(parameters2)
638 Пустое тело функции.
```

<a id="sym-1656017"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 651 · function

```
boost::geometry::srs::transformation::transformation(Proj1 const & parameters1,Parameters2 const & parameters2)
```

AST · строки 651–655

```
653 Инициализирует — : m_proj1(parameters1) , m_proj2(parameters2)
655 Пустое тело функции.
```

<a id="sym-1656018"></a>

## boost::geometry::srs::transformation::transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 658 · function

```
boost::geometry::srs::transformation::transformation(Proj1 const & parameters1,Proj2 const & parameters2)
```

AST · строки 658–662

```
660 Инициализирует — : m_proj1(parameters1) , m_proj2(parameters2)
662 Пустое тело функции.
```

<a id="sym-1656019"></a>

## boost::geometry::srs::transformation::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 665 · function

```
bool boost::geometry::srs::transformation::forward(GeometryIn const & in,GeometryOut & out) const
```

AST · строки 665–668

```
667 Возвращает forward(in, out, transformation_grids<detail::empty_grids_storage>())
```

<a id="sym-1656020"></a>

## boost::geometry::srs::transformation::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 671 · function

```
bool boost::geometry::srs::transformation::inverse(GeometryIn const & in,GeometryOut & out) const
```

AST · строки 671–674

```
673 Возвращает inverse(in, out, transformation_grids<detail::empty_grids_storage>())
```

<a id="sym-1656021"></a>

## boost::geometry::srs::transformation::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 677 · function

```
bool boost::geometry::srs::transformation::forward(GeometryIn const & in,GeometryOut & out,transformation_grids<GridsStorage> const & grids) const
```

AST · строки 677–694

```
680 Вызывает BOOST_GEOMETRY_STATIC_ASSERT( (projections::detail::same_tags<GeometryIn, GeometryOut>::value), "Not supported combination of Geometries.", GeometryIn, GeometryOut)
685 Возвращает projections::detail::transform < GeometryOut, calc_t >::apply(m_proj1.proj(), m_proj1.proj().params(), m_proj2.proj(), m_proj2.proj().params(), in, out, grids.src_grids, grids.dst_grids)
```

<a id="sym-1656022"></a>

## boost::geometry::srs::transformation::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 697 · function

```
bool boost::geometry::srs::transformation::inverse(GeometryIn const & in,GeometryOut & out,transformation_grids<GridsStorage> const & grids) const
```

AST · строки 697–714

```
700 Вызывает BOOST_GEOMETRY_STATIC_ASSERT( (projections::detail::same_tags<GeometryIn, GeometryOut>::value), "Not supported combination of Geometries.", GeometryIn, GeometryOut)
705 Возвращает projections::detail::transform < GeometryOut, calc_t >::apply(m_proj2.proj(), m_proj2.proj().params(), m_proj1.proj(), m_proj1.proj().params(), in, out, grids.dst_grids, grids.src_grids)
```

<a id="sym-1656023"></a>

## boost::geometry::srs::transformation::initialize_grids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 717 · function

```
transformation_grids<GridsStorage> boost::geometry::srs::transformation::initialize_grids(GridsStorage & grids_storage) const
```

AST · строки 717–728

```
719 Объявляет — transformation_grids<GridsStorage> result(grids_storage);
721 Объявляет — using namespace projections::detail;
722 Вызывает pj_gridlist_from_nadgrids(m_proj1.proj().params(), result.src_grids)
724 Вызывает pj_gridlist_from_nadgrids(m_proj2.proj().params(), result.dst_grids)
727 Возвращает result
```

<a id="sym-1656024"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::distance_asymmetric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 51 · function

```
boost::geometry::strategy::buffer::distance_asymmetric::distance_asymmetric(NumericType const & left,NumericType const & right)
```

AST · строки 51–55

```
53 Инициализирует — : m_left(left) , m_right(right)
55 Пустое тело функции.
```

<a id="sym-1656025"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 60 · function

```
NumericType boost::geometry::strategy::buffer::distance_asymmetric::apply(Point const &,Point const &,buffer_side_selector side) const
```

AST · строки 60–65

```
63 Объявляет — NumericType result = side == buffer_side_left ? m_left : m_right;
64 Возвращает negative() ? math::abs(result) : result
```

<a id="sym-1656026"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 68 · function

```
int boost::geometry::strategy::buffer::distance_asymmetric::factor() const
```

AST · строки 68–71

```
70 Возвращает negative() ? -1 : 1
```

<a id="sym-1656027"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 74 · function

```
bool boost::geometry::strategy::buffer::distance_asymmetric::negative() const
```

AST · строки 74–77

```
76 Возвращает m_left < 0 && m_right < 0
```

<a id="sym-1656028"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 79 · function

```
bool boost::geometry::strategy::buffer::distance_asymmetric::empty(buffer_side_selector side) const
```

AST · строки 79–82

```
81 Возвращает side == buffer_side_left ? m_left == 0 : m_right == 0
```

<a id="sym-1656029"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 86 · function

```
NumericType boost::geometry::strategy::buffer::distance_asymmetric::max_distance(JoinStrategy const & join_strategy,EndStrategy const & end_strategy) const
```

AST · строки 86–96

```
89 Вызывает boost::ignore_unused(join_strategy, end_strategy)
91 Объявляет — NumericType const left = geometry::math::abs(m_left);
92 Объявляет — NumericType const right = geometry::math::abs(m_right);
93 Объявляет — NumericType const dist = (std::max)(left, right);
94 Возвращает (std::max)(join_strategy.max_distance(dist), end_strategy.max_distance(dist))
```

<a id="sym-1656030"></a>

## boost::geometry::strategy::buffer::distance_asymmetric::simplify_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_asymmetric.hpp, строка 99 · function

```
NumericType boost::geometry::strategy::buffer::distance_asymmetric::simplify_distance() const
```

AST · строки 99–104

```
101 Объявляет — NumericType const left = geometry::math::abs(m_left);
102 Объявляет — NumericType const right = geometry::math::abs(m_right);
103 Возвращает (std::min)(left, right) / 1000.0
```

<a id="sym-1656031"></a>

## boost::geometry::strategy::buffer::distance_symmetric::distance_symmetric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 52 · function

```
boost::geometry::strategy::buffer::distance_symmetric::distance_symmetric(NumericType const & distance)
```

AST · строки 52–54

```
53 Инициализирует — : m_distance(distance)
54 Пустое тело функции.
```

<a id="sym-1656032"></a>

## boost::geometry::strategy::buffer::distance_symmetric::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 59 · function

```
NumericType boost::geometry::strategy::buffer::distance_symmetric::apply(Point const &,Point const &,buffer_side_selector) const
```

AST · строки 59–63

```
62 Возвращает negative() ? geometry::math::abs(m_distance) : m_distance
```

<a id="sym-1656033"></a>

## boost::geometry::strategy::buffer::distance_symmetric::factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 66 · function

```
int boost::geometry::strategy::buffer::distance_symmetric::factor() const
```

AST · строки 66–69

```
68 Возвращает negative() ? -1 : 1
```

<a id="sym-1656034"></a>

## boost::geometry::strategy::buffer::distance_symmetric::negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 72 · function

```
bool boost::geometry::strategy::buffer::distance_symmetric::negative() const
```

Результат определяет оператор < для левого операнда m_distance и правого операнда 0.

AST · строки 72–75

```
74 Возвращает m_distance < 0
```

<a id="sym-1656035"></a>

## boost::geometry::strategy::buffer::distance_symmetric::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 77 · function

```
bool boost::geometry::strategy::buffer::distance_symmetric::empty(buffer_side_selector) const
```

Результат определяет оператор == для левого операнда m_distance и правого операнда 0.

AST · строки 77–80

```
79 Возвращает m_distance == 0
```

<a id="sym-1656036"></a>

## boost::geometry::strategy::buffer::distance_symmetric::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 84 · function

```
NumericType boost::geometry::strategy::buffer::distance_symmetric::max_distance(JoinStrategy const & join_strategy,EndStrategy const & end_strategy) const
```

AST · строки 84–92

```
87 Вызывает boost::ignore_unused(join_strategy, end_strategy)
89 Объявляет — NumericType const dist = geometry::math::abs(m_distance);
90 Возвращает (std::max)(join_strategy.max_distance(dist), end_strategy.max_distance(dist))
```

<a id="sym-1656037"></a>

## boost::geometry::strategy::buffer::distance_symmetric::simplify_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/buffer_distance_symmetric.hpp, строка 96 · function

```
NumericType boost::geometry::strategy::buffer::distance_symmetric::simplify_distance() const
```

AST · строки 96–99

```
98 Возвращает geometry::math::abs(m_distance) / 1000.0
```

<a id="sym-1656038"></a>

## boost::geometry::strategy::within::detail::decide_within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 48 · function

```
bool boost::geometry::strategy::within::detail::decide_within::apply(int side,bool & result)
```

AST · строки 48–56

```
50 Если (side != 1)
52   Записывает в result значение false
53   Возвращает false
55 Возвращает true
```

<a id="sym-1656039"></a>

## boost::geometry::strategy::within::detail::decide_covered_by::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 61 · function

```
bool boost::geometry::strategy::within::detail::decide_covered_by::apply(int side,bool & result)
```

AST · строки 61–69

```
63 Если (side != 1)
65   Записывает в result значение side >= 0
66   Возвращает false
68 Возвращает true
```

<a id="sym-1656040"></a>

## boost::geometry::strategy::within::detail::point_in_box_by_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 80 · function

```
bool boost::geometry::strategy::within::detail::point_in_box_by_side(Point const & point,Box const & box,Strategy const & strategy)
```

AST · строки 80–103

```
83 Вызывает boost::ignore_unused(strategy)
88 Объявляет — std::array<point_type_t<Box>, 5> bp;
89 Вызывает geometry::detail::assign_box_corners_oriented<true>(box, bp)
90 Записывает в bp[4] значение bp[0]
92 Объявляет — bool result = true;
93 Цикл — for (int i = 1; i < 5; i++)
95   Объявляет — int const side = strategy.apply(point, bp[i - 1], bp[i]);
96   Если (! Decide::apply(side, result))
98     Возвращает result
102 Возвращает result
```

<a id="sym-1656041"></a>

## boost::geometry::strategy::within::cartesian_point_box_by_side::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 118 · function

```
bool boost::geometry::strategy::within::cartesian_point_box_by_side::apply(Point const & point,Box const & box)
```

AST · строки 118–128

```
120 Операция — using side_strategy_type = typename strategy::side::services::default_strategy <cartesian_tag, CalculationType>::type;
124 Возвращает within::detail::point_in_box_by_side < within::detail::decide_within >(point, box, side_strategy_type())
```

<a id="sym-1656042"></a>

## boost::geometry::strategy::within::spherical_point_box_by_side::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 135 · function

```
bool boost::geometry::strategy::within::spherical_point_box_by_side::apply(Point const & point,Box const & box)
```

AST · строки 135–142

```
137 Возвращает within::detail::point_in_box_by_side < within::detail::decide_within >(point, box, strategy::side::spherical_side_formula<CalculationType>())
```

<a id="sym-1656043"></a>

## boost::geometry::strategy::within::geographic_point_box_by_side::geographic_point_box_by_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 153 · prototype

```
boost::geometry::strategy::within::geographic_point_box_by_side::geographic_point_box_by_side()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656044"></a>

## boost::geometry::strategy::within::geographic_point_box_by_side::geographic_point_box_by_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 155 · function

```
boost::geometry::strategy::within::geographic_point_box_by_side::geographic_point_box_by_side(Spheroid const & spheroid)
```

AST · строки 155–157

```
156 Инициализирует — : m_side(spheroid)
157 Пустое тело функции.
```

<a id="sym-1656045"></a>

## boost::geometry::strategy::within::geographic_point_box_by_side::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 160 · function

```
bool boost::geometry::strategy::within::geographic_point_box_by_side::apply(Point const & point,Box const & box) const
```

AST · строки 160–166

```
162 Возвращает within::detail::point_in_box_by_side < within::detail::decide_within >(point, box, m_side)
```

<a id="sym-1656046"></a>

## boost::geometry::strategy::within::geographic_point_box_by_side::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 168 · function

```
Spheroid const & boost::geometry::strategy::within::geographic_point_box_by_side::model() const
```

Возвращает результат m_side.model без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168–171

```
170 Возвращает m_side.model()
```

<a id="sym-1656047"></a>

## boost::geometry::strategy::covered_by::cartesian_point_box_by_side::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 192 · function

```
bool boost::geometry::strategy::covered_by::cartesian_point_box_by_side::apply(Point const & point,Box const & box)
```

AST · строки 192–201

```
194 Операция — using side_strategy_type = typename strategy::side::services::default_strategy <cartesian_tag, CalculationType>::type;
197 Возвращает within::detail::point_in_box_by_side < within::detail::decide_covered_by >(point, box, side_strategy_type())
```

<a id="sym-1656048"></a>

## boost::geometry::strategy::covered_by::spherical_point_box_by_side::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 208 · function

```
bool boost::geometry::strategy::covered_by::spherical_point_box_by_side::apply(Point const & point,Box const & box)
```

AST · строки 208–215

```
210 Возвращает within::detail::point_in_box_by_side < within::detail::decide_covered_by >(point, box, strategy::side::spherical_side_formula<CalculationType>())
```

<a id="sym-1656049"></a>

## boost::geometry::strategy::covered_by::geographic_point_box_by_side::geographic_point_box_by_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 226 · prototype

```
boost::geometry::strategy::covered_by::geographic_point_box_by_side::geographic_point_box_by_side()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656050"></a>

## boost::geometry::strategy::covered_by::geographic_point_box_by_side::geographic_point_box_by_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 228 · function

```
boost::geometry::strategy::covered_by::geographic_point_box_by_side::geographic_point_box_by_side(Spheroid const & spheroid)
```

AST · строки 228–230

```
229 Инициализирует — : m_side(spheroid)
230 Пустое тело функции.
```

<a id="sym-1656051"></a>

## boost::geometry::strategy::covered_by::geographic_point_box_by_side::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 233 · function

```
bool boost::geometry::strategy::covered_by::geographic_point_box_by_side::apply(Point const & point,Box const & box) const
```

AST · строки 233–239

```
235 Возвращает within::detail::point_in_box_by_side < within::detail::decide_covered_by >(point, box, m_side)
```

<a id="sym-1656052"></a>

## boost::geometry::strategy::covered_by::geographic_point_box_by_side::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_box_by_side.hpp, строка 241 · function

```
Spheroid const & boost::geometry::strategy::covered_by::geographic_point_box_by_side::model() const
```

Возвращает результат m_side.model без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–244

```
243 Возвращает m_side.model()
```

<a id="sym-1656053"></a>

## boost::geometry::strategy::within::oriented_winding::counter::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 81 · function

```
int boost::geometry::strategy::within::oriented_winding::counter::code() const
```

AST · строки 81–84

```
83 Возвращает m_touches ? 0 : m_count == 0 ? -1 : 1
```

<a id="sym-1656054"></a>

## boost::geometry::strategy::within::oriented_winding::counter::clockwise_oriented_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 85 · function

```
int boost::geometry::strategy::within::oriented_winding::counter::clockwise_oriented_code() const
```

AST · строки 85–88

```
87 Возвращает (m_sum_area > 0) ? code() : -code()
```

<a id="sym-1656055"></a>

## boost::geometry::strategy::within::oriented_winding::counter::oriented_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 89 · function

```
int boost::geometry::strategy::within::oriented_winding::counter::oriented_code() const
```

AST · строки 89–94

```
91 Возвращает Reverse ? -clockwise_oriented_code() : clockwise_oriented_code()
```

<a id="sym-1656056"></a>

## boost::geometry::strategy::within::oriented_winding::counter::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 99 · function

```
boost::geometry::strategy::within::oriented_winding::counter::counter()
```

AST · строки 99–103

```
100 Инициализирует — : m_count(0) , m_touches(false) , m_sum_area(0)
103 Пустое тело функции.
```

<a id="sym-1656057"></a>

## boost::geometry::strategy::within::oriented_winding::counter::add_to_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 105 · function

```
void boost::geometry::strategy::within::oriented_winding::counter::add_to_area(calculation_type triangle)
```

AST · строки 105–108

```
107 Обновляет m_sum_area операцией += с triangle
```

<a id="sym-1656058"></a>

## boost::geometry::strategy::within::oriented_winding::check_touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 114 · function

```
int boost::geometry::strategy::within::oriented_winding::check_touch(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,counter & state)
```

AST · строки 114–126

```
118 Объявляет — calculation_type const p = get<D>(point);
119 Объявляет — calculation_type const s1 = get<D>(seg1);
120 Объявляет — calculation_type const s2 = get<D>(seg2);
121 Если ((s1 <= p && s2 >= p) || (s2 <= p && s1 >= p))
123   Записывает в state.m_touches значение true
125 Возвращает 0
```

<a id="sym-1656059"></a>

## boost::geometry::strategy::within::oriented_winding::check_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 130 · function

```
int boost::geometry::strategy::within::oriented_winding::check_segment(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,counter & state)
```

AST · строки 130–156

```
134 Объявляет — calculation_type const p = get<D>(point);
135 Объявляет — calculation_type const s1 = get<D>(seg1);
136 Объявляет — calculation_type const s2 = get<D>(seg2);
140 Объявляет — bool eq1 = math::equals(s1, p);
141 Объявляет — bool eq2 = math::equals(s2, p);
143 Если (eq1 && eq2)
147   Возвращает check_touch<1 - D>(point, seg1, seg2, state)
150 Возвращает eq1 ? (s2 > p ? 1 : -1) // Point on level s1, UP/DOWN depending on s2 : eq2 ? (s1 > p ? -1 : 1) // idem : s1 < p && s2 > p ? 2 // Point between s1 -> s2 --> UP : s2 < p && s1 > p ? -2 // Point between s2 -> s1 --> DOWN : 0
```

<a id="sym-1656060"></a>

## boost::geometry::strategy::within::oriented_winding::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 168 · function

```
bool boost::geometry::strategy::within::oriented_winding::apply(Point const & point,PointOfSegment const & s1,PointOfSegment const & s2,counter & state)
```

AST · строки 168–196

```
172 Вызывает state.add_to_area(get<0>(s2) * get<1>(s1) - get<0>(s1) * get<1>(s2))
174 Объявляет — int count = check_segment<1>(point, s1, s2, state);
175 Если (count != 0)
177   Объявляет — int side = strategy_side_type::apply(s1, s2, point);
178   Если (side == 0)
181     Записывает в state.m_touches значение true
182     Записывает в state.m_count значение 0
183     Возвращает false
190   Если (side * count > 0)
192     Обновляет state.m_count операцией += с count
195 Возвращает ! state.m_touches
```

<a id="sym-1656061"></a>

## boost::geometry::strategy::within::oriented_winding::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_oriented_winding.hpp, строка 198 · function

```
int boost::geometry::strategy::within::oriented_winding::result(counter const & state)
```

Возвращает результат state.oriented_code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает state.oriented_code()
```

<a id="sym-1656062"></a>

## boost::geometry::strategy::within::winding::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_winding.hpp, строка 116 · function

```
boost::geometry::strategy::within::winding::winding()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1656063"></a>

## boost::geometry::strategy::within::winding::winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/point_in_poly_winding.hpp, строка 119 · function

```
boost::geometry::strategy::within::winding::winding(Model const & model)
```

AST · строки 119–121

```
120 Инициализирует — : base_t(model)
121 Пустое тело функции.
```

<a id="sym-1656064"></a>

## boost::geometry::strategy::simplify::douglas_peucker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/agnostic/simplify_douglas_peucker.hpp, строка 71 · function

```
OutputIterator boost::geometry::strategy::simplify::douglas_peucker::apply(Range const &,OutputIterator out,distance_type const &)
```

AST · строки 71–76

```
75 Возвращает out
```

<a id="sym-1656065"></a>

## boost::geometry::strategies::area::cartesian::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/cartesian.hpp, строка 31 · function

```
auto boost::geometry::strategies::area::cartesian::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr)
```

AST · строки 31–35

```
34 Возвращает strategy::area::cartesian<CalculationType>()
```

<a id="sym-1656066"></a>

## boost::geometry::strategies::area::cartesian::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/cartesian.hpp, строка 38 · function

```
auto boost::geometry::strategies::area::cartesian::area(Geometry const &,std::enable_if_t<util::is_box<Geometry>::value> * =nullptr)
```

AST · строки 38–42

```
41 Возвращает strategy::area::cartesian_box<CalculationType>()
```

<a id="sym-1656067"></a>

## boost::geometry::strategies::area::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/cartesian.hpp, строка 59 · function

```
auto boost::geometry::strategies::area::services::strategy_converter::get(strategy::area::cartesian<CT> const &)
```

AST · строки 59–62

```
61 Возвращает strategies::area::cartesian<CT>()
```

<a id="sym-1656068"></a>

## boost::geometry::strategies::area::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 39 · prototype

```
boost::geometry::strategies::area::geographic::geographic()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656069"></a>

## boost::geometry::strategies::area::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 41 · function

```
boost::geometry::strategies::area::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 41–43

```
42 Инициализирует — : base_t(spheroid)
43 Пустое тело функции.
```

<a id="sym-1656070"></a>

## boost::geometry::strategies::area::geographic::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 46 · function

```
auto boost::geometry::strategies::area::geographic::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 46–55

```
49 Возвращает strategy::area::geographic < FormulaPolicy, strategy::default_order<FormulaPolicy>::value, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656071"></a>

## boost::geometry::strategies::area::geographic::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 58 · function

```
auto boost::geometry::strategies::area::geographic::area(Geometry const &,std::enable_if_t<util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 58–65

```
61 Возвращает strategy::area::geographic_box < Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656072"></a>

## boost::geometry::strategies::area::services::strategy_converter::altered_strategy::altered_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 85 · function

```
boost::geometry::strategies::area::services::strategy_converter::altered_strategy::altered_strategy(S const & spheroid)
```

AST · строки 85–87

```
86 Инициализирует — : strategies::area::geographic<FP, S, CT>(spheroid)
87 Пустое тело функции.
```

<a id="sym-1656073"></a>

## boost::geometry::strategies::area::services::strategy_converter::altered_strategy::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 92 · function

```
auto boost::geometry::strategies::area::services::strategy_converter::altered_strategy::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 92–96

```
95 Возвращает strategy::area::geographic<FP, SO, S, CT>(this->m_spheroid)
```

<a id="sym-1656074"></a>

## boost::geometry::strategies::area::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/geographic.hpp, строка 99 · function

```
auto boost::geometry::strategies::area::services::strategy_converter::get(strategy::area::geographic<FP,SO,S,CT> const & strategy)
```

AST · строки 99–102

```
101 Возвращает altered_strategy(strategy.model())
```

<a id="sym-1656075"></a>

## boost::geometry::strategies::area::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/spherical.hpp, строка 38 · function

```
boost::geometry::strategies::area::spherical::spherical()
```

AST · строки 38–40

```
39 Инициализирует — : base_t()
40 Пустое тело функции.
```

<a id="sym-1656076"></a>

## boost::geometry::strategies::area::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/spherical.hpp, строка 43 · function

```
boost::geometry::strategies::area::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 43–45

```
44 Инициализирует — : base_t(radius_or_sphere)
45 Пустое тело функции.
```

<a id="sym-1656077"></a>

## boost::geometry::strategies::area::spherical::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/spherical.hpp, строка 48 · function

```
auto boost::geometry::strategies::area::spherical::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 48–55

```
51 Возвращает strategy::area::spherical < typename base_t::radius_type, CalculationType >(base_t::m_radius)
```

<a id="sym-1656078"></a>

## boost::geometry::strategies::area::spherical::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/spherical.hpp, строка 58 · function

```
auto boost::geometry::strategies::area::spherical::area(Geometry const &,std::enable_if_t<util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 58–65

```
61 Возвращает strategy::area::spherical_box < typename base_t::radius_type, CalculationType >(base_t::m_radius)
```

<a id="sym-1656079"></a>

## boost::geometry::strategies::area::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/area/spherical.hpp, строка 94 · function

```
auto boost::geometry::strategies::area::services::strategy_converter::get(strategy::area::spherical<R,CT> const & strategy)
```

AST · строки 94–97

```
96 Возвращает strategies::area::spherical<R, CT>(strategy.model())
```

<a id="sym-1656080"></a>

## boost::geometry::strategies::azimuth::cartesian::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/cartesian.hpp, строка 30 · function

```
auto boost::geometry::strategies::azimuth::cartesian::azimuth()
```

AST · строки 30–33

```
32 Возвращает strategy::azimuth::cartesian<CalculationType>()
```

<a id="sym-1656081"></a>

## boost::geometry::strategies::azimuth::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/cartesian.hpp, строка 50 · function

```
auto boost::geometry::strategies::azimuth::services::strategy_converter::get(strategy::azimuth::cartesian<CT> const &)
```

AST · строки 50–53

```
52 Возвращает strategies::azimuth::cartesian<CT>()
```

<a id="sym-1656082"></a>

## boost::geometry::strategies::azimuth::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/geographic.hpp, строка 38 · function

```
boost::geometry::strategies::azimuth::geographic::geographic()
```

AST · строки 38–40

```
39 Инициализирует — : base_t()
40 Пустое тело функции.
```

<a id="sym-1656083"></a>

## boost::geometry::strategies::azimuth::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/geographic.hpp, строка 42 · function

```
boost::geometry::strategies::azimuth::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 42–44

```
43 Инициализирует — : base_t(spheroid)
44 Пустое тело функции.
```

<a id="sym-1656084"></a>

## boost::geometry::strategies::azimuth::geographic::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/geographic.hpp, строка 46 · function

```
auto boost::geometry::strategies::azimuth::geographic::azimuth() const
```

AST · строки 46–52

```
48 Возвращает strategy::azimuth::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656085"></a>

## boost::geometry::strategies::azimuth::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/geographic.hpp, строка 69 · function

```
auto boost::geometry::strategies::azimuth::services::strategy_converter::get(strategy::azimuth::geographic<FP,S,CT> const & strategy)
```

AST · строки 69–72

```
71 Возвращает strategies::azimuth::geographic<FP, S, CT>(strategy.model())
```

<a id="sym-1656086"></a>

## boost::geometry::strategies::azimuth::spherical::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/spherical.hpp, строка 34 · function

```
auto boost::geometry::strategies::azimuth::spherical::azimuth()
```

AST · строки 34–37

```
36 Возвращает strategy::azimuth::spherical<CalculationType>()
```

<a id="sym-1656087"></a>

## boost::geometry::strategies::azimuth::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/azimuth/spherical.hpp, строка 54 · function

```
auto boost::geometry::strategies::azimuth::services::strategy_converter::get(strategy::azimuth::spherical<CT> const &)
```

AST · строки 54–57

```
56 Возвращает strategies::azimuth::spherical<CT>()
```

<a id="sym-1656088"></a>

## boost::geometry::strategy::buffer::get_point_count_for_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer.hpp, строка 63 · function

```
std::size_t boost::geometry::strategy::buffer::get_point_count_for_join(std::size_t count)
```

AST · строки 63–67

```
65 Объявляет — std::size_t const min_count = 4u;
66 Возвращает count > min_count ? count : min_count
```

<a id="sym-1656089"></a>

## boost::geometry::strategy::buffer::get_point_count_for_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer.hpp, строка 69 · function

```
std::size_t boost::geometry::strategy::buffer::get_point_count_for_end(std::size_t count)
```

AST · строки 69–73

```
71 Объявляет — std::size_t const min_count = 4u;
72 Возвращает count > min_count ? count : min_count
```

<a id="sym-1656090"></a>

## boost::geometry::strategy::buffer::get_point_count_for_circle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer.hpp, строка 75 · function

```
std::size_t boost::geometry::strategy::buffer::get_point_count_for_circle(std::size_t count)
```

AST · строки 75–79

```
77 Объявляет — std::size_t const min_count = 3u;
78 Возвращает count > min_count ? count : min_count
```

<a id="sym-1656091"></a>

## boost::geometry::strategies::buffer::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer/geographic.hpp, строка 37 · prototype

```
boost::geometry::strategies::buffer::geographic::geographic()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656092"></a>

## boost::geometry::strategies::buffer::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer/geographic.hpp, строка 39 · function

```
boost::geometry::strategies::buffer::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 39–41

```
40 Инициализирует — : base_t(spheroid)
41 Пустое тело функции.
```

<a id="sym-1656093"></a>

## boost::geometry::strategies::buffer::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer/spherical.hpp, строка 35 · prototype

```
boost::geometry::strategies::buffer::spherical::spherical()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656094"></a>

## boost::geometry::strategies::buffer::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/buffer/spherical.hpp, строка 38 · function

```
boost::geometry::strategies::buffer::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 38–40

```
39 Инициализирует — : base_t(radius_or_sphere)
40 Пустое тело функции.
```

<a id="sym-1656095"></a>

## boost::geometry::strategies::cartesian::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian.hpp, строка 48 · function

```
auto boost::geometry::strategies::cartesian::azimuth()
```

AST · строки 48–51

```
50 Возвращает strategy::azimuth::cartesian<CalculationType>()
```

<a id="sym-1656096"></a>

## boost::geometry::strategies::cartesian::point_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian.hpp, строка 53 · function

```
auto boost::geometry::strategies::cartesian::point_order()
```

AST · строки 53–56

```
55 Возвращает strategy::point_order::cartesian<CalculationType>()
```

<a id="sym-1656097"></a>

## boost::geometry::strategy::azimuth::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/azimuth.hpp, строка 45 · function

```
void boost::geometry::strategy::azimuth::cartesian::apply(T1 const & x1,T1 const & y1,T2 const & x2,T2 const & y2,Result & a1,Result & a2)
```

Передаёт управление compute с аргументами x1, y1, x2, y2, a1, a2. Сам вызов записан как отдельная инструкция.

AST · строки 45–50

```
49 Вызывает compute(x1, y1, x2, y2, a1, a2)
```

<a id="sym-1656098"></a>

## boost::geometry::strategy::azimuth::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/azimuth.hpp, строка 52 · function

```
void boost::geometry::strategy::azimuth::cartesian::apply(T1 const & x1,T1 const & y1,T2 const & x2,T2 const & y2,Result & a1)
```

Передаёт управление compute с аргументами x1, y1, x2, y2, a1, a1. Сам вызов записан как отдельная инструкция.

AST · строки 52–57

```
56 Вызывает compute(x1, y1, x2, y2, a1, a1)
```

<a id="sym-1656099"></a>

## boost::geometry::strategy::azimuth::cartesian::apply_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/azimuth.hpp, строка 59 · function

```
void boost::geometry::strategy::azimuth::cartesian::apply_reverse(T1 const & x1,T1 const & y1,T2 const & x2,T2 const & y2,Result & a2)
```

Передаёт управление compute с аргументами x1, y1, x2, y2, a2, a2. Сам вызов записан как отдельная инструкция.

AST · строки 59–64

```
63 Вызывает compute(x1, y1, x2, y2, a2, a2)
```

<a id="sym-1656100"></a>

## boost::geometry::strategy::azimuth::cartesian::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/azimuth.hpp, строка 68 · function

```
void boost::geometry::strategy::azimuth::cartesian::compute(T1 const & x1,T1 const & y1,T2 const & x2,T2 const & y2,Result & a1,Result & a2)
```

AST · строки 68–77

```
72 Операция — typedef typename result_type<T1, T2>::type calc_t;
76 Записывает в a1 значение a2 = atan2(calc_t(x2) - calc_t(x1), calc_t(y2) - calc_t(y1))
```

<a id="sym-1656101"></a>

## boost::geometry::strategy::within::detail::box_within_coord::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 47 · function

```
bool boost::geometry::strategy::within::detail::box_within_coord::apply(BoxContainedValue const & bed_min,BoxContainedValue const & bed_max,BoxContainingValue const & bing_min,BoxContainingValue const & bing_max)
```

AST · строки 47–54

```
52 Возвращает bing_min <= bed_min && bed_max <= bing_max // contained in containing && bed_min < bed_max
```

<a id="sym-1656102"></a>

## boost::geometry::strategy::within::detail::box_covered_by_coord::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 61 · function

```
bool boost::geometry::strategy::within::detail::box_covered_by_coord::apply(BoxContainedValue const & bed_min,BoxContainedValue const & bed_max,BoxContainingValue const & bing_min,BoxContainingValue const & bing_max)
```

AST · строки 61–67

```
66 Возвращает bed_min >= bing_min && bed_max <= bing_max
```

<a id="sym-1656103"></a>

## boost::geometry::strategy::within::detail::box_within_longitude_diff::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 74 · function

```
bool boost::geometry::strategy::within::detail::box_within_longitude_diff::apply(CalcT const & diff_ed)
```

AST · строки 74–77

```
76 Возвращает diff_ed > CalcT(0)
```

<a id="sym-1656104"></a>

## boost::geometry::strategy::within::detail::box_covered_by_longitude_diff::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 83 · function

```
bool boost::geometry::strategy::within::detail::box_covered_by_longitude_diff::apply(CalcT const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-1656105"></a>

## boost::geometry::strategy::within::detail::box_longitude_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 95 · function

```
bool boost::geometry::strategy::within::detail::box_longitude_range::apply(BoxContainedValue const & bed_min,BoxContainedValue const & bed_max,BoxContainingValue const & bing_min,BoxContainingValue const & bing_max)
```

AST · строки 95–136

```
100 Операция — typedef typename select_most_precise < BoxContainedValue, BoxContainingValue >::type calc_t;
105 Операция — typedef typename geometry::detail::cs_angular_units<Geometry>::type units_t;
106 Операция — typedef math::detail::constants_on_spheroid<calc_t, units_t> constants;
108 Если (CoordCheck::apply(bed_min, bed_max, bing_min, bing_max))
110   Возвращает true
114 Объявляет — calc_t const diff_ed = bed_max - bed_min;
115 Объявляет — calc_t const diff_ing = bing_max - bing_min;
118 Если (diff_ing >= constants::period())
120   Возвращает true
125 Если (diff_ing < diff_ed || ! InteriorCheck::apply(diff_ed))
127   Возвращает false
131 Объявляет — calc_t const diff_min = math::longitude_distance_unsigned<units_t>(bing_min, bed_min);
134 Возвращает bing_min + diff_min + diff_ed <= bing_max /*|| bing_max - diff_min - diff_ed >= bing_min*/
```

<a id="sym-1656106"></a>

## boost::geometry::strategy::within::detail::relate_box_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 150 · function

```
bool boost::geometry::strategy::within::detail::relate_box_box_loop::apply(Box1 const & b_contained,Box2 const & b_containing)
```

AST · строки 150–170

```
152 Вызывает assert_dimension_equal<Box1, Box2>()
154 Если (! SubStrategy<Box1, Dimension, CSTag>::apply( get<min_corner, Dimension>(b_contained), get<max_corner, Dimension>(b_contained), get<min_corner, Dimension>(b_containing), get<max_corner, Dimension>(b_containing) ) )
162   Возвращает false
165 Возвращает within::detail::relate_box_box_loop < SubStrategy, CSTag, Dimension + 1, DimensionCount >::apply(b_contained, b_containing)
```

<a id="sym-1656107"></a>

## boost::geometry::strategy::within::detail::relate_box_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 182 · function

```
bool boost::geometry::strategy::within::detail::relate_box_box_loop::apply(Box1 const &,Box2 const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–185

```
184 Возвращает true
```

<a id="sym-1656108"></a>

## boost::geometry::strategy::within::cartesian_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 231 · function

```
bool boost::geometry::strategy::within::cartesian_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 231–239

```
233 Возвращает within::detail::relate_box_box_loop < within::detail::box_within_range, cartesian_tag, 0, dimension<Box1>::type::value >::apply(box1, box2)
```

<a id="sym-1656109"></a>

## boost::geometry::strategy::within::spherical_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 245 · function

```
bool boost::geometry::strategy::within::spherical_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 245–253

```
247 Возвращает within::detail::relate_box_box_loop < within::detail::box_within_range, spherical_tag, 0, dimension<Box1>::type::value >::apply(box1, box2)
```

<a id="sym-1656110"></a>

## boost::geometry::strategy::covered_by::cartesian_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 267 · function

```
bool boost::geometry::strategy::covered_by::cartesian_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 267–275

```
269 Возвращает within::detail::relate_box_box_loop < within::detail::box_covered_by_range, cartesian_tag, 0, dimension<Box1>::type::value >::apply(box1, box2)
```

<a id="sym-1656111"></a>

## boost::geometry::strategy::covered_by::spherical_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/box_in_box.hpp, строка 281 · function

```
bool boost::geometry::strategy::covered_by::spherical_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 281–289

```
283 Возвращает within::detail::relate_box_box_loop < within::detail::box_covered_by_range, spherical_tag, 0, dimension<Box1>::type::value >::apply(box1, box2)
```

<a id="sym-1656112"></a>

## boost::geometry::strategy::buffer::end_flat::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_flat.hpp, строка 58 · function

```
void boost::geometry::strategy::buffer::end_flat::apply(Point const & penultimate_point,Point const & perp_left_point,Point const & ultimate_point,Point const & perp_right_point,buffer_side_selector side,DistanceStrategy const & distance,RangeOut & range_out) const
```

AST · строки 58–86

```
66 Объявляет — auto const dist_left = distance.apply(penultimate_point, ultimate_point, buffer_side_left);
67 Объявляет — auto const dist_right = distance.apply(penultimate_point, ultimate_point, buffer_side_right);
69 Объявляет — bool const reversed = (side == buffer_side_left && dist_right < 0 && -dist_right > dist_left) || (side == buffer_side_right && dist_left < 0 && -dist_left > dist_right);
73 Если (reversed)
75   Вызывает range_out.push_back(perp_right_point)
76   Вызывает range_out.push_back(perp_left_point)
78 Иначе
80   Вызывает range_out.push_back(perp_left_point)
81   Вызывает range_out.push_back(perp_right_point)
```

<a id="sym-1656113"></a>

## boost::geometry::strategy::buffer::end_flat::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_flat.hpp, строка 89 · function

```
NumericType boost::geometry::strategy::buffer::end_flat::max_distance(NumericType const & distance)
```

AST · строки 89–92

```
91 Возвращает distance
```

<a id="sym-1656114"></a>

## boost::geometry::strategy::buffer::end_flat::get_piece_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_flat.hpp, строка 95 · function

```
piece_type boost::geometry::strategy::buffer::end_flat::get_piece_type()
```

AST · строки 95–98

```
97 Возвращает buffered_flat_end
```

<a id="sym-1656115"></a>

## boost::geometry::strategy::buffer::end_round::generate_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_round.hpp, строка 67 · function

```
void boost::geometry::strategy::buffer::end_round::generate_points(Point const & point,PromotedType alpha,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 67–89

```
72 Объявляет — PromotedType const two_pi = geometry::math::two_pi<PromotedType>();
74 Объявляет — std::size_t point_buffer_count = m_points_per_circle;
76 Объявляет — PromotedType const diff = two_pi / PromotedType(point_buffer_count);
79 Обновляет point_buffer_count операцией /= с 2
80 Операция — point_buffer_count++
82 Цикл — for (std::size_t i = 0; i < point_buffer_count; i++, alpha -= diff)
84   Объявляет — typename boost::range_value<RangeOut>::type p;
85   Вызывает geometry::set<0>(p, geometry::get<0>(point) + buffer_distance * cos(alpha))
86   Вызывает geometry::set<1>(p, geometry::get<1>(point) + buffer_distance * sin(alpha))
87   Вызывает range_out.push_back(p)
```

<a id="sym-1656116"></a>

## boost::geometry::strategy::buffer::end_round::calculate_angle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_round.hpp, строка 92 · function

```
T boost::geometry::strategy::buffer::end_round::calculate_angle(P1 const & from_point,P2 const & to_point)
```

AST · строки 92–98

```
94 Операция — typedef P1 vector_type;
95 Объявляет — vector_type v = from_point;
96 Вызывает geometry::subtract_point(v, to_point)
97 Возвращает atan2(geometry::get<1>(v), geometry::get<0>(v))
```

<a id="sym-1656117"></a>

## boost::geometry::strategy::buffer::end_round::end_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_round.hpp, строка 104 · function

```
boost::geometry::strategy::buffer::end_round::end_round(std::size_t points_per_circle=default_points_per_circle)
```

AST · строки 104–106

```
105 Инициализирует — : m_points_per_circle(get_point_count_for_end(points_per_circle))
106 Пустое тело функции.
```

<a id="sym-1656118"></a>

## boost::geometry::strategy::buffer::end_round::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_round.hpp, строка 112 · function

```
void boost::geometry::strategy::buffer::end_round::apply(Point const & penultimate_point,Point const & perp_left_point,Point const & ultimate_point,Point const & perp_right_point,buffer_side_selector side,DistanceStrategy const & distance,RangeOut & range_out) const
```

AST · строки 112–159

```
120 Вызывает boost::ignore_unused(perp_left_point)
122 Операция — using promoted_type = typename geometry::select_most_precise < coordinate_type_t<Point>, double >::type;
128 Объявляет — promoted_type const dist_left = distance.apply(penultimate_point, ultimate_point, buffer_side_left);
129 Объявляет — promoted_type const dist_right = distance.apply(penultimate_point, ultimate_point, buffer_side_right);
130 Объявляет — promoted_type const alpha = calculate_angle<promoted_type>(penultimate_point, ultimate_point) - geometry::math::half_pi<promoted_type>();
134 Если (geometry::math::equals(dist_left, dist_right))
136   Вызывает generate_points(ultimate_point, alpha, dist_left, range_out)
138 Иначе
140   Объявляет — static promoted_type const two = 2.0;
141   Объявляет — promoted_type const dist_average = (dist_left + dist_right) / two;
142   Объявляет — promoted_type const dist_half = (side == buffer_side_right ? (dist_right - dist_left) : (dist_left - dist_right)) / two;
147   Объявляет — Point shifted_point;
148   Вызывает geometry::set<0>(shifted_point, geometry::get<0>(ultimate_point) + dist_half * cos(alpha))
149   Вызывает geometry::set<1>(shifted_point, geometry::get<1>(ultimate_point) + dist_half * sin(alpha))
150   Вызывает generate_points(shifted_point, alpha, dist_average, range_out)
153 Если (m_points_per_circle % 2 == 1)
157   Вызывает range_out.push_back(perp_right_point)
```

<a id="sym-1656119"></a>

## boost::geometry::strategy::buffer::end_round::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_round.hpp, строка 162 · function

```
NumericType boost::geometry::strategy::buffer::end_round::max_distance(NumericType const & distance)
```

AST · строки 162–165

```
164 Возвращает distance
```

<a id="sym-1656120"></a>

## boost::geometry::strategy::buffer::end_round::get_piece_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_end_round.hpp, строка 168 · function

```
piece_type boost::geometry::strategy::buffer::end_round::get_piece_type()
```

AST · строки 168–171

```
170 Возвращает buffered_round_end
```

<a id="sym-1656121"></a>

## boost::geometry::strategy::buffer::join_miter::join_miter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_miter.hpp, строка 58 · function

```
boost::geometry::strategy::buffer::join_miter::join_miter(double miter_limit=5.0)
```

AST · строки 58–60

```
59 Инициализирует — : m_miter_limit(valid_limit(miter_limit))
60 Пустое тело функции.
```

<a id="sym-1656122"></a>

## boost::geometry::strategy::buffer::join_miter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_miter.hpp, строка 65 · function

```
bool boost::geometry::strategy::buffer::join_miter::apply(Point const & ip,Point const & vertex,Point const & perp1,Point const & perp2,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 65–112

```
70 Объявляет — geometry::equal_to<Point> equals;
71 Если (equals(ip, vertex))
73   Возвращает false
75 Если (equals(perp1, perp2))
77   Возвращает false
80 Операция — using promoted_type = typename geometry::select_most_precise < coordinate_type_t<Point>, double >::type;
86 Объявляет — Point p = ip;
91 Объявляет — promoted_type const dx = get<0>(p) - get<0>(vertex);
92 Объявляет — promoted_type const dy = get<1>(p) - get<1>(vertex);
94 Объявляет — promoted_type const distance = geometry::math::sqrt(dx * dx + dy * dy);
96 Объявляет — promoted_type const max_distance = m_miter_limit * geometry::math::abs(buffer_distance);
99 Если (distance > max_distance)
101   Вызывает BOOST_GEOMETRY_ASSERT(distance != 0.0)
103   Объявляет — promoted_type const proportion = max_distance / distance;
104   Вызывает set<0>(p, get<0>(vertex) + dx * proportion)
105   Вызывает set<1>(p, get<1>(vertex) + dy * proportion)
108 Вызывает range_out.push_back(perp1)
109 Вызывает range_out.push_back(p)
110 Вызывает range_out.push_back(perp2)
111 Возвращает true
```

<a id="sym-1656123"></a>

## boost::geometry::strategy::buffer::join_miter::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_miter.hpp, строка 115 · function

```
NumericType boost::geometry::strategy::buffer::join_miter::max_distance(NumericType const & distance) const
```

AST · строки 115–118

```
117 Возвращает distance * m_miter_limit
```

<a id="sym-1656124"></a>

## boost::geometry::strategy::buffer::join_miter::valid_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_miter.hpp, строка 123 · function

```
double boost::geometry::strategy::buffer::join_miter::valid_limit(double miter_limit) const
```

AST · строки 123–131

```
125 Если (miter_limit < 1.0)
128   Записывает в miter_limit значение 1.0
130 Возвращает miter_limit
```

<a id="sym-1656125"></a>

## boost::geometry::strategy::buffer::join_round::join_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round.hpp, строка 63 · function

```
boost::geometry::strategy::buffer::join_round::join_round(std::size_t points_per_circle=default_points_per_circle)
```

AST · строки 63–65

```
64 Инициализирует — : m_points_per_circle(get_point_count_for_join(points_per_circle))
65 Пустое тело функции.
```

<a id="sym-1656126"></a>

## boost::geometry::strategy::buffer::join_round::generate_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round.hpp, строка 75 · function

```
void boost::geometry::strategy::buffer::join_round::generate_points(Point const & vertex,Point const & perp1,Point const & perp2,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 75–118

```
80 Объявляет — PromotedType const dx1 = get<0>(perp1) - get<0>(vertex);
81 Объявляет — PromotedType const dy1 = get<1>(perp1) - get<1>(vertex);
82 Объявляет — PromotedType const dx2 = get<0>(perp2) - get<0>(vertex);
83 Объявляет — PromotedType const dy2 = get<1>(perp2) - get<1>(vertex);
85 Объявляет — PromotedType const two_pi = geometry::math::two_pi<PromotedType>();
87 Объявляет — PromotedType const angle1 = atan2(dy1, dx1);
88 Объявляет — PromotedType angle2 = atan2(dy2, dx2);
89 Цикл с условием — while (angle2 > angle1)
91   Обновляет angle2 операцией -= с two_pi
93 Объявляет — PromotedType const angle_diff = angle1 - angle2;
104 Объявляет — std::size_t const n = (std::max)(static_cast<std::size_t>( ceil(m_points_per_circle * angle_diff / two_pi)), std::size_t(1));
107 Объявляет — PromotedType const diff = angle_diff / static_cast<PromotedType>(n);
108 Объявляет — PromotedType a = angle1 - diff;
111 Цикл — for (std::size_t i = 0; i < n - 1; i++, a -= diff)
113   Объявляет — Point p;
114   Вызывает set<0>(p, get<0>(vertex) + buffer_distance * cos(a))
115   Вызывает set<1>(p, get<1>(vertex) + buffer_distance * sin(a))
116   Вызывает range_out.push_back(p)
```

<a id="sym-1656127"></a>

## boost::geometry::strategy::buffer::join_round::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round.hpp, строка 126 · function

```
bool boost::geometry::strategy::buffer::join_round::apply(Point const & ip,Point const & vertex,Point const & perp1,Point const & perp2,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 126–152

```
131 Операция — using promoted_type = typename geometry::select_most_precise < coordinate_type_t<Point>, geometry::coordinate_type_t<typename boost::range_value<RangeOut>::type>, double >::type;
138 Объявляет — geometry::equal_to<Point> equals;
139 Если (equals(perp1, perp2))
141   Вызывает boost::ignore_unused(ip)
142   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_BUFFER_WARN
143     Операция — std::cout << "Corner for equal points " << geometry::wkt(ip) << " " << geometry::wkt(perp1) << std::endl
145   Возвращает false
148 Вызывает range_out.push_back(perp1)
149 Вызывает generate_points<promoted_type>(vertex, perp1, perp2, geometry::math::abs(buffer_distance), range_out)
150 Вызывает range_out.push_back(perp2)
151 Возвращает true
```

<a id="sym-1656128"></a>

## boost::geometry::strategy::buffer::join_round::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round.hpp, строка 155 · function

```
NumericType boost::geometry::strategy::buffer::join_round::max_distance(NumericType const & distance)
```

AST · строки 155–158

```
157 Возвращает distance
```

<a id="sym-1656129"></a>

## boost::geometry::strategy::buffer::join_round_by_divide::join_round_by_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round_by_divide.hpp, строка 34 · function

```
boost::geometry::strategy::buffer::join_round_by_divide::join_round_by_divide(std::size_t max_level=4)
```

AST · строки 34–36

```
35 Инициализирует — : m_max_level(max_level)
36 Пустое тело функции.
```

<a id="sym-1656130"></a>

## boost::geometry::strategy::buffer::join_round_by_divide::mid_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round_by_divide.hpp, строка 45 · function

```
void boost::geometry::strategy::buffer::join_round_by_divide::mid_points(Point const & vertex,Point const & p1,Point const & p2,DistanceType const & buffer_distance,RangeOut & range_out,std::size_t level=1) const
```

AST · строки 45–80

```
52 Объявляет — PromotedType const vp1_x = get<0>(p1) - get<0>(vertex);
53 Объявляет — PromotedType const vp1_y = get<1>(p1) - get<1>(vertex);
55 Объявляет — PromotedType const vp2_x = (get<0>(p2) - get<0>(vertex));
56 Объявляет — PromotedType const vp2_y = (get<1>(p2) - get<1>(vertex));
59 Объявляет — PromotedType const two = 2;
60 Объявляет — PromotedType const v_x = (vp1_x + vp2_x) / two;
61 Объявляет — PromotedType const v_y = (vp1_y + vp2_y) / two;
63 Объявляет — PromotedType const length2 = geometry::math::sqrt(v_x * v_x + v_y * v_y);
65 Объявляет — PromotedType const prop = buffer_distance / length2;
67 Объявляет — Point mid_point;
68 Вызывает set<0>(mid_point, get<0>(vertex) + v_x * prop)
69 Вызывает set<1>(mid_point, get<1>(vertex) + v_y * prop)
71 Если (level < m_max_level)
73   Вызывает mid_points<PromotedType>(vertex, p1, mid_point, buffer_distance, range_out, level + 1)
75 Вызывает range_out.push_back(mid_point)
76 Если (level < m_max_level)
78   Вызывает mid_points<PromotedType>(vertex, mid_point, p2, buffer_distance, range_out, level + 1)
```

<a id="sym-1656131"></a>

## boost::geometry::strategy::buffer::join_round_by_divide::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round_by_divide.hpp, строка 83 · function

```
bool boost::geometry::strategy::buffer::join_round_by_divide::apply(Point const & ip,Point const & vertex,Point const & perp1,Point const & perp2,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 83–132

```
88 Операция — using promoted_type = typename geometry::select_most_precise < coordinate_type_t<Point>, double >::type;
94 Объявляет — geometry::equal_to<Point> equals;
96 Если (equals(perp1, perp2))
98   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_BUFFER_WARN
99     Операция — std::cout << "Corner for equal points " << geometry::wkt(ip) << " " << geometry::wkt(perp1) << std::endl
101   Возвращает false
105 Объявляет — promoted_type const vix = (get<0>(ip) - get<0>(vertex));
106 Объявляет — promoted_type const viy = (get<1>(ip) - get<1>(vertex));
108 Объявляет — promoted_type const length_i = geometry::math::sqrt(vix * vix + viy * viy);
110 Объявляет — promoted_type const bd = geometry::math::abs(buffer_distance);
111 Объявляет — promoted_type const prop = bd / length_i;
113 Объявляет — Point bp;
114 Вызывает set<0>(bp, get<0>(vertex) + vix * prop)
115 Вызывает set<1>(bp, get<1>(vertex) + viy * prop)
117 Вызывает range_out.push_back(perp1)
119 Если (m_max_level > 1)
121   Вызывает mid_points<promoted_type>(vertex, perp1, bp, bd, range_out)
122   Вызывает range_out.push_back(bp)
123   Вызывает mid_points<promoted_type>(vertex, bp, perp2, bd, range_out)
125 Иначе
125   Если (m_max_level == 1)
127     Вызывает range_out.push_back(bp)
130 Вызывает range_out.push_back(perp2)
131 Возвращает true
```

<a id="sym-1656132"></a>

## boost::geometry::strategy::buffer::join_round_by_divide::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_join_round_by_divide.hpp, строка 135 · function

```
NumericType boost::geometry::strategy::buffer::join_round_by_divide::max_distance(NumericType const & distance)
```

AST · строки 135–138

```
137 Возвращает distance
```

<a id="sym-1656133"></a>

## boost::geometry::strategy::buffer::point_circle::point_circle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_point_circle.hpp, строка 61 · function

```
boost::geometry::strategy::buffer::point_circle::point_circle(std::size_t count=default_points_per_circle)
```

AST · строки 61–63

```
62 Инициализирует — : m_count(get_point_count_for_circle(count))
63 Пустое тело функции.
```

<a id="sym-1656134"></a>

## boost::geometry::strategy::buffer::point_circle::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_point_circle.hpp, строка 73 · function

```
void boost::geometry::strategy::buffer::point_circle::apply(Point const & point,DistanceStrategy const & distance_strategy,OutputRange & output_range) const
```

AST · строки 73–104

```
77 Операция — using output_point_type = typename boost::range_value<OutputRange>::type;
79 Операция — using promoted_type = typename geometry::select_most_precise < geometry::coordinate_type_t<Point>, geometry::coordinate_type_t<output_point_type>, double >::type;
86 Объявляет — promoted_type const buffer_distance = distance_strategy.apply(point, point, strategy::buffer::buffer_side_left);
89 Объявляет — promoted_type const two_pi = geometry::math::two_pi<promoted_type>();
91 Объявляет — promoted_type const diff = two_pi / promoted_type(m_count);
92 Объявляет — promoted_type a = 0;
94 Цикл — for (std::size_t i = 0; i < m_count; i++, a -= diff)
96   Объявляет — output_point_type p;
97   Вызывает set<0>(p, get<0>(point) + buffer_distance * cos(a))
98   Вызывает set<1>(p, get<1>(point) + buffer_distance * sin(a))
99   Вызывает output_range.push_back(p)
103 Вызывает output_range.push_back(output_range.front())
```

<a id="sym-1656135"></a>

## boost::geometry::strategy::buffer::point_square::add_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_point_square.hpp, строка 60 · function

```
void boost::geometry::strategy::buffer::point_square::add_point(Point const & point,DistanceType const & distance,MultiplierType const & x,MultiplierType const & y,OutputRange & output_range) const
```

AST · строки 60–70

```
66 Объявляет — typename boost::range_value<OutputRange>::type p;
67 Вызывает set<0>(p, get<0>(point) + x * distance)
68 Вызывает set<1>(p, get<1>(point) + y * distance)
69 Вызывает output_range.push_back(p)
```

<a id="sym-1656136"></a>

## boost::geometry::strategy::buffer::point_square::add_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_point_square.hpp, строка 78 · function

```
void boost::geometry::strategy::buffer::point_square::add_points(Point const & point,DistanceType const & distance,OutputRange & output_range) const
```

AST · строки 78–89

```
82 Вызывает add_point(point, distance, -1.0, -1.0, output_range)
83 Вызывает add_point(point, distance, -1.0, +1.0, output_range)
84 Вызывает add_point(point, distance, +1.0, +1.0, output_range)
85 Вызывает add_point(point, distance, +1.0, -1.0, output_range)
88 Вызывает output_range.push_back(output_range.front())
```

<a id="sym-1656137"></a>

## boost::geometry::strategy::buffer::point_square::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_point_square.hpp, строка 101 · function

```
void boost::geometry::strategy::buffer::point_square::apply(Point const & point,DistanceStrategy const & distance_strategy,OutputRange & output_range) const
```

AST · строки 101–107

```
105 Вызывает add_points(point, distance_strategy.apply(point, point, strategy::buffer::buffer_side_left), output_range)
```

<a id="sym-1656138"></a>

## boost::geometry::strategy::buffer::side_straight::equidistant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_side_straight.hpp, строка 52 · function

```
bool boost::geometry::strategy::buffer::side_straight::equidistant()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-1656139"></a>

## boost::geometry::strategy::buffer::side_straight::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/buffer_side_straight.hpp, строка 63 · function

```
result_code boost::geometry::strategy::buffer::side_straight::apply(Point const & input_p1,Point const & input_p2,buffer_side_selector side,DistanceStrategy const & distance,OutputRange & output_range)
```

AST · строки 63–134

```
69 Операция — using coordinate_type = coordinate_type_t<Point>;
70 Операция — using promoted_type = typename geometry::select_most_precise < coordinate_type, double >::type;
79 Объявляет — promoted_type const dx = get<0>(input_p2) - get<0>(input_p1);
80 Объявляет — promoted_type const dy = get<1>(input_p2) - get<1>(input_p1);
83 Объявляет — promoted_type const length = geometry::math::sqrt(dx * dx + dy * dy);
85 Если (! boost::math::isfinite(length))
89   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_BUFFER_WARN
90     Операция — std::cout << "Error in length calculation for points " << geometry::wkt(input_p1) << " " << geometry::wkt(input_p2) << " length: " << length << std::endl
94   Возвращает result_error_numerical
97 Если (geometry::math::equals(length, 0))
102   Возвращает result_no_output
105 Объявляет — promoted_type const d = distance.apply(input_p1, input_p2, side);
108 Объявляет — promoted_type const px = -dy / length;
109 Объявляет — promoted_type const py = dx / length;
111 Если (geometry::math::equals(px, 0) && geometry::math::equals(py, 0))
116   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_BUFFER_WARN
117     Операция — std::cout << "Error in perpendicular calculation for points " << geometry::wkt(input_p1) << " " << geometry::wkt(input_p2) << " length: " << length << " distance: " << d << std::endl
123   Возвращает result_no_output
126 Вызывает output_range.resize(2)
128 Вызывает set<0>(output_range.front(), get<0>(input_p1) + px * d)
129 Вызывает set<1>(output_range.front(), get<1>(input_p1) + py * d)
130 Вызывает set<0>(output_range.back(), get<0>(input_p2) + px * d)
131 Вызывает set<1>(output_range.back(), get<1>(input_p2) + py * d)
133 Возвращает result_normal
```

<a id="sym-1656140"></a>

## boost::geometry::strategy::centroid::average::sum::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_average.hpp, строка 63 · function

```
boost::geometry::strategy::centroid::average::sum::sum()
```

AST · строки 63–67

```
64 Инициализирует — : count(0)
66 Вызывает assign_zero(centroid)
```

<a id="sym-1656141"></a>

## boost::geometry::strategy::centroid::average::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_average.hpp, строка 78 · function

```
void boost::geometry::strategy::centroid::average::apply(GeometryPoint const & p,sum<GeometryPoint,ResultPoint> & state)
```

AST · строки 78–83

```
81 Вызывает add_point(state.centroid, p)
82 Операция — state.count++
```

<a id="sym-1656142"></a>

## boost::geometry::strategy::centroid::average::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_average.hpp, строка 86 · function

```
bool boost::geometry::strategy::centroid::average::result(sum<GeometryPoint,ResultPoint> const & state,ResultPoint & centroid)
```

AST · строки 86–97

```
89 Записывает в centroid значение state.centroid
90 Если ( state.count > 0 )
92   Операция — using coord_t = coordinate_type_t<ResultPoint>;
93   Вызывает divide_value(centroid, static_cast<coord_t>(state.count))
94   Возвращает true
96 Возвращает false
```

<a id="sym-1656143"></a>

## boost::geometry::strategy::centroid::bashein_detmer::sums::sums

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_bashein_detmer.hpp, строка 158 · function

```
boost::geometry::strategy::centroid::bashein_detmer::sums::sums()
```

AST · строки 158–163

```
159 Инициализирует — : count(0) , sum_a2(calc_type()) , sum_x(calc_type()) , sum_y(calc_type())
163 Пустое тело функции.
```

<a id="sym-1656144"></a>

## boost::geometry::strategy::centroid::bashein_detmer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_bashein_detmer.hpp, строка 174 · function

```
void boost::geometry::strategy::centroid::bashein_detmer::apply(GeometryPoint const & p1,GeometryPoint const & p2,sums<GeometryPoint,ResultPoint> & state)
```

AST · строки 174–200

```
188 Операция — typedef typename calculation_type<GeometryPoint, ResultPoint>::type calc_type;
191 Объявляет — calc_type const x1 = util::numeric_cast<calc_type>(get<0>(p1));
192 Объявляет — calc_type const y1 = util::numeric_cast<calc_type>(get<1>(p1));
193 Объявляет — calc_type const x2 = util::numeric_cast<calc_type>(get<0>(p2));
194 Объявляет — calc_type const y2 = util::numeric_cast<calc_type>(get<1>(p2));
195 Объявляет — calc_type const ai = geometry::detail::determinant<calc_type>(p1, p2);
196 Операция — state.count++
197 Обновляет state.sum_a2 операцией += с ai
198 Обновляет state.sum_x операцией += с ai * (x1 + x2)
199 Обновляет state.sum_y операцией += с ai * (y1 + y2)
```

<a id="sym-1656145"></a>

## boost::geometry::strategy::centroid::bashein_detmer::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_bashein_detmer.hpp, строка 203 · function

```
bool boost::geometry::strategy::centroid::bashein_detmer::result(sums<GeometryPoint,ResultPoint> const & state,ResultPoint & centroid)
```

AST · строки 203–231

```
206 Операция — typedef typename calculation_type<GeometryPoint, ResultPoint>::type calc_type;
208 Объявляет — calc_type const zero = calc_type();
209 Если (state.count > 0 && ! math::equals(state.sum_a2, zero))
211   Объявляет — calc_type const v3 = 3;
212   Объявляет — calc_type const a3 = v3 * state.sum_a2;
214   Операция — using coordinate_type = geometry::coordinate_type_t<ResultPoint>;
217   Если (boost::math::isfinite(a3))
222     Вызывает set<0>(centroid, util::numeric_cast<coordinate_type>(state.sum_x / a3))
224     Вызывает set<1>(centroid, util::numeric_cast<coordinate_type>(state.sum_y / a3))
226     Возвращает true
230 Возвращает false
```

<a id="sym-1656146"></a>

## boost::geometry::strategy::centroid::weighted_length::sums::sums

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_weighted_length.hpp, строка 84 · function

```
boost::geometry::strategy::centroid::weighted_length::sums::sums()
```

AST · строки 84–88

```
85 Инициализирует — : length(calc_type())
87 Вызывает geometry::assign_zero(average_sum)
```

<a id="sym-1656147"></a>

## boost::geometry::strategy::centroid::weighted_length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_weighted_length.hpp, строка 99 · function

```
void boost::geometry::strategy::centroid::weighted_length::apply(GeometryPoint const & p1,GeometryPoint const & p2,sums<GeometryPoint,ResultPoint> & state)
```

AST · строки 99–115

```
102 Операция — typedef typename calculation_type<GeometryPoint, ResultPoint>::type distance_type;
104 Объявляет — distance_type const d = pythagoras_strategy::apply(p1, p2);
105 Обновляет state.length операцией += с d
107 Объявляет — distance_type const d_half = d / distance_type(2);
108 Вызывает geometry::detail::for_each_dimension<ResultPoint>([&](auto dimension) { distance_type const coord1 = get<dimension>(p1); distance_type const coord2 = get<dimension>(p2); distance_type const wm = (coord1 + coord2) * d_half; // weighted median set<dimension>(state.average_sum, get<dimension>(state.average_sum) + wm); })
```

<a id="sym-1656148"></a>

## boost::geometry::strategy::centroid::weighted_length::apply::__anona1214a970102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_weighted_length.hpp, строка 109 · function

```
boost::geometry::strategy::centroid::weighted_length::apply::__anona1214a970102(auto dimension)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [&]
110 Объявляет — distance_type const coord1 = get<dimension>(p1);
111 Объявляет — distance_type const coord2 = get<dimension>(p2);
112 Объявляет — distance_type const wm = (coord1 + coord2) * d_half;
113 Вызывает set<dimension>(state.average_sum, get<dimension>(state.average_sum) + wm)
```

<a id="sym-1656149"></a>

## boost::geometry::strategy::centroid::weighted_length::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_weighted_length.hpp, строка 118 · function

```
bool boost::geometry::strategy::centroid::weighted_length::result(sums<GeometryPoint,ResultPoint> const & state,ResultPoint & centroid)
```

AST · строки 118–144

```
121 Операция — typedef typename calculation_type<GeometryPoint, ResultPoint>::type distance_type;
123 Объявляет — distance_type const zero = distance_type();
124 Если (! geometry::math::equals(state.length, zero) && boost::math::isfinite(state.length))
130   Вызывает geometry::detail::for_each_dimension<ResultPoint>([&](auto dimension) { using coordinate_type = geometry::coordinate_type_t<ResultPoint>; geometry::set<dimension>( centroid, util::numeric_cast<coordinate_type>( geometry::get<dimension>(state.average_sum) / state.length ) ); })
140   Возвращает true
143 Возвращает false
```

<a id="sym-1656150"></a>

## boost::geometry::strategy::centroid::weighted_length::result::__anona1214a970202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/centroid_weighted_length.hpp, строка 131 · function

```
boost::geometry::strategy::centroid::weighted_length::result::__anona1214a970202(auto dimension)
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — [&]
132 Операция — using coordinate_type = geometry::coordinate_type_t<ResultPoint>;
133 Вызывает geometry::set<dimension>( centroid, util::numeric_cast<coordinate_type>( geometry::get<dimension>(state.average_sum) / state.length ) )
```

<a id="sym-1656151"></a>

## boost::geometry::strategy::closest_points::detail::compute_closest_point_to_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/closest_points_pt_seg.hpp, строка 37 · function

```
auto boost::geometry::strategy::closest_points::detail::compute_closest_point_to_segment::apply(Point const & p,PointOfSegment const & p1,PointOfSegment const & p2)
```

AST · строки 37–94

```
41 Операция — using fp_point_type = model::point < CalculationType, dimension<PointOfSegment>::value, coordinate_system_t<PointOfSegment> >;
49 Операция — using fp_vector_type = fp_point_type;
63 Объявляет — fp_vector_type v, w, projected;
65 Вызывает geometry::convert(p2, v)
66 Вызывает geometry::convert(p, w)
67 Вызывает geometry::convert(p1, projected)
68 Вызывает subtract_point(v, projected)
69 Вызывает subtract_point(w, projected)
71 Объявляет — CalculationType const zero = CalculationType();
72 Объявляет — CalculationType const c1 = dot_product(w, v);
73 Если (c1 <= zero)
75   Объявляет — fp_vector_type fp_p1;
76   Вызывает geometry::convert(p1, fp_p1)
77   Возвращает fp_p1
79 Объявляет — CalculationType const c2 = dot_product(v, v);
80 Если (c2 <= c1)
82   Объявляет — fp_vector_type fp_p2;
83   Вызывает geometry::convert(p2, fp_p2)
84   Возвращает fp_p2
88 Объявляет — CalculationType const b = c1 / c2;
90 Вызывает multiply_value(v, b)
91 Вызывает add_point(projected, v)
93 Возвращает projected
```

<a id="sym-1656152"></a>

## boost::geometry::strategy::closest_points::projected_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/closest_points_pt_seg.hpp, строка 129 · function

```
auto boost::geometry::strategy::closest_points::projected_point::apply(Point const & p,PointOfSegment const & p1,PointOfSegment const & p2) const
```

AST · строки 129–136

```
131 Вызывает assert_dimension_equal<Point, PointOfSegment>()
133 Операция — using calculation_type = typename calculation_type<Point, PointOfSegment>::type;
135 Возвращает detail::compute_closest_point_to_segment<calculation_type>::apply(p, p1, p2)
```

<a id="sym-1656153"></a>

## boost::geometry::strategy::densify::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/densify.hpp, строка 54 · function

```
void boost::geometry::strategy::densify::cartesian::apply(Point const & p0,Point const & p1,AssignPolicy & policy,T const & length_threshold)
```

AST · строки 54–105

```
56 Операция — using out_point_t = typename AssignPolicy::point_type;
57 Операция — using out_coord_t = coordinate_type_t<out_point_t>;
58 Операция — using calc_t = typename select_most_precise < coordinate_type_t<Point>, out_coord_t, CalculationType >::type;
64 Операция — using calc_point_t = model::point<calc_t, geometry::dimension<Point>::value, cs::cartesian>;
66 Вызывает assert_dimension_equal<calc_point_t, out_point_t>()
68 Объявляет — calc_point_t cp0, dir01;
70 Вызывает geometry::detail::for_each_dimension<calc_point_t>([&](auto index) { calc_t const coord0 = util::numeric_cast<calc_t>(get<index>(p0)); calc_t const coord1 = util::numeric_cast<calc_t>(get<index>(p1)); set<index>(cp0, coord0); set<index>(dir01, coord1 - coord0); })
78 Объявляет — calc_t const dot01 = geometry::dot_product(dir01, dir01);
79 Объявляет — calc_t const len = math::sqrt(dot01);
81 Вызывает BOOST_GEOMETRY_ASSERT(length_threshold > T(0))
83 Объявляет — signed_size_type const n = signed_size_type(len / length_threshold);
84 Если (n <= 0)
86   Завершает вызов без значения
89 Объявляет — calc_t const den = calc_t(n + 1);
90 Цикл — for (signed_size_type i = 0 ; i < n ; ++i)
92   Объявляет — out_point_t out;
94   Объявляет — calc_t const num = calc_t(i + 1);
95   Вызывает geometry::detail::for_each_dimension<out_point_t>([&](auto index) { // out = p0 + d * dir01 calc_t const coord = get<index>(cp0) + get<index>(dir01) * num / den; set<index>(out, util::numeric_cast<out_coord_t>(coord)); })
103   Вызывает policy.apply(out)
```

<a id="sym-1656154"></a>

## boost::geometry::strategy::densify::cartesian::apply::__anon16b352400102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/densify.hpp, строка 71 · function

```
boost::geometry::strategy::densify::cartesian::apply::__anon16b352400102(auto index)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [&]
72 Объявляет — calc_t const coord0 = util::numeric_cast<calc_t>(get<index>(p0));
73 Объявляет — calc_t const coord1 = util::numeric_cast<calc_t>(get<index>(p1));
74 Вызывает set<index>(cp0, coord0)
75 Вызывает set<index>(dir01, coord1 - coord0)
```

<a id="sym-1656155"></a>

## boost::geometry::strategy::densify::cartesian::apply::__anon16b352400202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/densify.hpp, строка 96 · function

```
boost::geometry::strategy::densify::cartesian::apply::__anon16b352400202(auto index)
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — [&]
98 Объявляет — calc_t const coord = get<index>(cp0) + get<index>(dir01) * num / den;
100 Вызывает set<index>(out, util::numeric_cast<out_coord_t>(coord))
```

<a id="sym-1656156"></a>

## boost::geometry::strategy::disjoint::detail::box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_box_box.hpp, строка 48 · function

```
bool boost::geometry::strategy::disjoint::detail::box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 48–63

```
50 Если (get<max_corner, Dimension>(box1) < get<min_corner, Dimension>(box2))
52   Возвращает true
54 Если (get<min_corner, Dimension>(box1) > get<max_corner, Dimension>(box2))
56   Возвращает true
58 Возвращает box_box < Box1, Box2, Dimension + 1, DimensionCount >::apply(box1, box2)
```

<a id="sym-1656157"></a>

## boost::geometry::strategy::disjoint::detail::box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_box_box.hpp, строка 70 · function

```
bool boost::geometry::strategy::disjoint::detail::box_box::apply(Box1 const &,Box2 const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-1656158"></a>

## boost::geometry::strategy::disjoint::cartesian_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_box_box.hpp, строка 83 · function

```
bool boost::geometry::strategy::disjoint::cartesian_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 83–86

```
85 Возвращает detail::box_box<Box1, Box2>::apply(box1, box2)
```

<a id="sym-1656159"></a>

## boost::geometry::strategy::disjoint::detail::compute_tmin_tmax_per_dim::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_segment_box.hpp, строка 50 · function

```
void boost::geometry::strategy::disjoint::detail::compute_tmin_tmax_per_dim::apply(SegmentPoint const & p0,SegmentPoint const & p1,Box const & box,RelativeDistance & ti_min,RelativeDistance & ti_max,RelativeDistance & diff)
```

AST · строки 50–92

```
57 Операция — using box_coordinate_type = coordinate_type_t<Box>;
58 Операция — using point_coordinate_type = coordinate_type_t<SegmentPoint>;
60 Объявляет — RelativeDistance c_p0 = util::numeric_cast < point_coordinate_type >( geometry::get<I>(p0) );
65 Объявляет — RelativeDistance c_p1 = util::numeric_cast < point_coordinate_type >( geometry::get<I>(p1) );
70 Объявляет — RelativeDistance c_b_min = util::numeric_cast < box_coordinate_type >( geometry::get<geometry::min_corner, I>(box) );
75 Объявляет — RelativeDistance c_b_max = util::numeric_cast < box_coordinate_type >( geometry::get<geometry::max_corner, I>(box) );
80 Если ( geometry::get<I>(p1) >= geometry::get<I>(p0) )
82   Записывает в diff значение c_p1 - c_p0
83   Записывает в ti_min значение c_b_min - c_p0
84   Записывает в ti_max значение c_b_max - c_p0
86 Иначе
88   Записывает в diff значение c_p0 - c_p1
89   Записывает в ti_min значение c_p0 - c_b_max
90   Записывает в ti_max значение c_p0 - c_b_min
```

<a id="sym-1656160"></a>

## boost::geometry::strategy::disjoint::detail::disjoint_segment_box_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_segment_box.hpp, строка 107 · function

```
bool boost::geometry::strategy::disjoint::detail::disjoint_segment_box_impl::apply(SegmentPoint const & p0,SegmentPoint const & p1,Box const & box,RelativeDistancePair & t_min,RelativeDistancePair & t_max)
```

AST · строки 107–164

```
113 Объявляет — RelativeDistance ti_min, ti_max, diff;
115 Вызывает compute_tmin_tmax_per_dim<I>::apply(p0, p1, box, ti_min, ti_max, diff)
117 Если ( geometry::math::equals(diff, 0) )
119   Если ( (geometry::math::equals(t_min.second, 0) && t_min.first > ti_max) || (geometry::math::equals(t_max.second, 0) && t_max.first < ti_min) || (math::sign(ti_min) * math::sign(ti_max) > 0) )
127     Возвращает true
131 Объявляет — RelativeDistance t_min_x_diff = t_min.first * diff;
132 Объявляет — RelativeDistance t_max_x_diff = t_max.first * diff;
134 Если ( t_min_x_diff > ti_max * t_min.second || t_max_x_diff < ti_min * t_max.second )
137   Возвращает true
140 Если ( ti_min * t_min.second > t_min_x_diff )
142   Записывает в t_min.first значение ti_min
143   Записывает в t_min.second значение diff
145 Если ( ti_max * t_max.second < t_max_x_diff )
147   Записывает в t_max.first значение ti_max
148   Записывает в t_max.second значение diff
151 Если ( t_min.first > t_min.second || t_max.first < 0 )
153   Возвращает true
156 Возвращает disjoint_segment_box_impl < RelativeDistance, SegmentPoint, Box, I + 1, Dimension >::apply(p0, p1, box, t_min, t_max)
```

<a id="sym-1656161"></a>

## boost::geometry::strategy::disjoint::detail::disjoint_segment_box_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_segment_box.hpp, строка 180 · function

```
bool boost::geometry::strategy::disjoint::detail::disjoint_segment_box_impl::apply(SegmentPoint const & p0,SegmentPoint const & p1,Box const & box)
```

AST · строки 180–212

```
184 Объявляет — std::pair<RelativeDistance, RelativeDistance> t_min, t_max;
185 Объявляет — RelativeDistance diff;
187 Вызывает compute_tmin_tmax_per_dim<0>::apply(p0, p1, box, t_min.first, t_max.first, diff)
190 Если ( geometry::math::equals(diff, 0) )
192   Если ( geometry::math::equals(t_min.first, 0) )
192     Записывает в t_min.first значение -1
193   Если ( geometry::math::equals(t_max.first, 0) )
193     Записывает в t_max.first значение 1
195   Если (math::sign(t_min.first) * math::sign(t_max.first) > 0)
197     Возвращает true
201 Если ( t_min.first > diff || t_max.first < 0 )
203   Возвращает true
206 Записывает в t_min.second значение t_max.second = diff
208 Возвращает disjoint_segment_box_impl < RelativeDistance, SegmentPoint, Box, 1, Dimension >::apply(p0, p1, box, t_min, t_max)
```

<a id="sym-1656162"></a>

## boost::geometry::strategy::disjoint::detail::disjoint_segment_box_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_segment_box.hpp, строка 229 · function

```
bool boost::geometry::strategy::disjoint::detail::disjoint_segment_box_impl::apply(SegmentPoint const &,SegmentPoint const &,Box const &,RelativeDistancePair &,RelativeDistancePair &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–234

```
233 Возвращает false
```

<a id="sym-1656163"></a>

## boost::geometry::strategy::disjoint::segment_box::get_disjoint_point_box_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_segment_box.hpp, строка 247 · function

```
disjoint_point_box_strategy_type boost::geometry::strategy::disjoint::segment_box::get_disjoint_point_box_strategy()
```

Возвращает результат disjoint_point_box_strategy_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает disjoint_point_box_strategy_type()
```

<a id="sym-1656164"></a>

## boost::geometry::strategy::disjoint::segment_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/disjoint_segment_box.hpp, строка 253 · function

```
bool boost::geometry::strategy::disjoint::segment_box::apply(Segment const & segment,Box const & box)
```

AST · строки 253–272

```
255 Вызывает assert_dimension_equal<Segment, Box>()
257 Операция — using relative_distance_type = typename util::calculation_type::geometric::binary < Segment, Box, void >::type;
262 Операция — using segment_point_type = point_type_t<Segment>;
263 Объявляет — segment_point_type p0, p1;
264 Вызывает geometry::detail::assign_point_from_index<0>(segment, p0)
265 Вызывает geometry::detail::assign_point_from_index<1>(segment, p1)
267 Возвращает detail::disjoint_segment_box_impl < relative_distance_type, segment_point_type, Box, 0, dimension<Box>::value >::apply(p0, p1, box)
```

<a id="sym-1656165"></a>

## boost::geometry::strategy::distance::projected_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point.hpp, строка 102 · function

```
calculation_type<Point,PointOfSegment>::type boost::geometry::strategy::distance::projected_point::apply(Point const & p,PointOfSegment const & p1,PointOfSegment const & p2) const
```

AST · строки 102–112

```
104 Вызывает assert_dimension_equal<Point, PointOfSegment>()
106 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calculation_type;
108 Объявляет — auto closest_point = closest_points::detail::compute_closest_point_to_segment <calculation_type>::apply(p, p1, p2);
111 Возвращает Strategy().apply(p, closest_point)
```

<a id="sym-1656166"></a>

## boost::geometry::strategy::distance::projected_point::vertical_or_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point.hpp, строка 115 · function

```
CT boost::geometry::strategy::distance::projected_point::vertical_or_meridian(CT const & lat1,CT const & lat2) const
```

AST · строки 115–118

```
117 Возвращает lat1 - lat2
```

<a id="sym-1656167"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point.hpp, строка 161 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(projected_point<CalculationType,Strategy> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает comparable_type()
```

<a id="sym-1656168"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point.hpp, строка 175 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(projected_point<CalculationType,Strategy> const &,T const & value)
```

AST · строки 175–179

```
177 Объявляет — Strategy s;
178 Возвращает result_from_distance<Strategy, P, PS>::apply(s, value)
```

<a id="sym-1656169"></a>

## boost::geometry::strategy::distance::detail::projected_point_ax_result::projected_point_ax_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 67 · function

```
boost::geometry::strategy::distance::detail::projected_point_ax_result::projected_point_ax_result(T const & c=T (0))
```

AST · строки 67–69

```
68 Инициализирует — : atd(c), xtd(c)
69 Пустое тело функции.
```

<a id="sym-1656170"></a>

## boost::geometry::strategy::distance::detail::projected_point_ax_result::projected_point_ax_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 71 · function

```
boost::geometry::strategy::distance::detail::projected_point_ax_result::projected_point_ax_result(T const & a,T const & x)
```

AST · строки 71–73

```
72 Инициализирует — : atd(a), xtd(x)
73 Пустое тело функции.
```

<a id="sym-1656171"></a>

## boost::geometry::strategy::distance::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 75 · function

```
bool boost::geometry::strategy::distance::detail::operator <(projected_point_ax_result const & left,projected_point_ax_result const & right)
```

AST · строки 75–79

```
78 Возвращает left.xtd < right.xtd || left.atd < right.atd
```

<a id="sym-1656172"></a>

## boost::geometry::strategy::distance::detail::projected_point_ax_less::projected_point_ax_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 92 · function

```
boost::geometry::strategy::distance::detail::projected_point_ax_less::projected_point_ax_less(Distance const & max_distance)
```

AST · строки 92–94

```
93 Инициализирует — : m_max_distance(max_distance)
94 Пустое тело функции.
```

<a id="sym-1656173"></a>

## boost::geometry::strategy::distance::detail::projected_point_ax_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 96 · function

```
bool boost::geometry::strategy::distance::detail::projected_point_ax_less::operator ()(Distance const & left,Distance const & right) const
```

AST · строки 96–111

```
100 Операция — typedef typename Distance::value_type value_type;
102 Объявляет — value_type const lx = left.xtd > m_max_distance.xtd ? left.xtd - m_max_distance.xtd : 0;
103 Объявляет — value_type const rx = right.xtd > m_max_distance.xtd ? right.xtd - m_max_distance.xtd : 0;
104 Объявляет — value_type const la = left.atd > m_max_distance.atd ? left.atd - m_max_distance.atd : 0;
105 Объявляет — value_type const ra = right.atd > m_max_distance.atd ? right.atd - m_max_distance.atd : 0;
107 Объявляет — value_type const l = (std::max)(lx, la);
108 Объявляет — value_type const r = (std::max)(rx, ra);
110 Возвращает l < r
```

<a id="sym-1656174"></a>

## boost::geometry::strategy::distance::detail::projected_point_ax::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 161 · function

```
result_type<Point,PointOfSegment>::type boost::geometry::strategy::distance::detail::projected_point_ax::apply(Point const & p,PointOfSegment const & p1,PointOfSegment const & p2) const
```

AST · строки 161–235

```
163 Вызывает assert_dimension_equal<Point, PointOfSegment>()
165 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calculation_type;
169 Операция — typedef model::point < calculation_type, dimension<PointOfSegment>::value, coordinate_system_t<PointOfSegment> > fp_point_type;
177 Операция — typedef fp_point_type fp_vector_type;
191 Объявляет — fp_vector_type v, w, projected;
193 Вызывает geometry::convert(p2, v)
194 Вызывает geometry::convert(p, w)
195 Вызывает geometry::convert(p1, projected)
196 Вызывает subtract_point(v, projected)
197 Вызывает subtract_point(w, projected)
199 Объявляет — Strategy strategy;
200 Вызывает boost::ignore_unused(strategy)
202 Объявляет — typename result_type<Point, PointOfSegment>::type result;
204 Объявляет — calculation_type const zero = calculation_type();
205 Объявляет — calculation_type const c2 = dot_product(v, v);
206 Если ( math::equals(c2, zero) )
208   Записывает в result.xtd значение strategy.apply(p, projected)
210   Записывает в result.atd значение 0
211   Возвращает result
214 Объявляет — calculation_type const c1 = dot_product(w, v);
215 Объявляет — calculation_type const b = c1 / c2;
216 Вызывает multiply_value(v, b)
217 Вызывает add_point(projected, v)
219 Записывает в result.xtd значение strategy.apply(p, projected)
221 Если (c1 <= zero)
223   Записывает в result.atd значение strategy.apply(p1, projected)
225 Иначе
225   Если (c2 <= c1)
227     Записывает в result.atd значение strategy.apply(p2, projected)
229   Иначе
231     Записывает в result.atd значение 0
234 Возвращает result
```

<a id="sym-1656175"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 282 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(detail::projected_point_ax<CalculationType,Strategy> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает comparable_type()
```

<a id="sym-1656176"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_projected_point_ax.hpp, строка 296 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(detail::projected_point_ax<CalculationType,Strategy> const &,T const & value)
```

AST · строки 296–303

```
298 Объявляет — Strategy s;
299 Объявляет — return_type ret;
300 Записывает в ret.atd значение result_from_distance<Strategy, P, PS>::apply(s, value.atd)
301 Записывает в ret.xtd значение result_from_distance<Strategy, P, PS>::apply(s, value.xtd)
302 Возвращает ret
```

<a id="sym-1656177"></a>

## boost::geometry::strategy::distance::detail::compute_pythagoras::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 48 · function

```
T boost::geometry::strategy::distance::detail::compute_pythagoras::apply(Point1 const & p1,Point2 const & p2)
```

AST · строки 48–54

```
50 Объявляет — T const c1 = util::numeric_cast<T>(get<I-1>(p1));
51 Объявляет — T const c2 = util::numeric_cast<T>(get<I-1>(p2));
52 Объявляет — T const d = c1 - c2;
53 Возвращает d * d + compute_pythagoras<I-1, T>::apply(p1, p2)
```

<a id="sym-1656178"></a>

## boost::geometry::strategy::distance::detail::compute_pythagoras::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 61 · function

```
T boost::geometry::strategy::distance::detail::compute_pythagoras::apply(Point1 const &,Point2 const &)
```

AST · строки 61–64

```
63 Возвращает util::numeric_cast<T>(0)
```

<a id="sym-1656179"></a>

## boost::geometry::strategy::distance::comparable::pythagoras::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 100 · function

```
calculation_type<Point1,Point2>::type boost::geometry::strategy::distance::comparable::pythagoras::apply(Point1 const & p1,Point2 const & p2)
```

AST · строки 100–115

```
102 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point1>) )
103 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
108 Вызывает assert_dimension_equal<Point1, Point2>()
110 Возвращает detail::compute_pythagoras < dimension<Point1>::value, typename calculation_type<Point1, Point2>::type >::apply(p1, p2)
```

<a id="sym-1656180"></a>

## boost::geometry::strategy::distance::pythagoras::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 162 · function

```
calculation_type<P1,P2>::type boost::geometry::strategy::distance::pythagoras::apply(P1 const & p1,P2 const & p2)
```

AST · строки 162–172

```
165 Возвращает math::sqrt ( util::numeric_cast<typename calculation_type<P1, P2>::type> ( comparable::pythagoras<CalculationType>::apply(p1, p2) ) )
```

<a id="sym-1656181"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 205 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(pythagoras<CalculationType> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает comparable_type()
```

<a id="sym-1656182"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 219 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(pythagoras<CalculationType> const &,T const & value)
```

Возвращает результат return_type с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает return_type(value)
```

<a id="sym-1656183"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 254 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(comparable::pythagoras<CalculationType> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает comparable_type()
```

<a id="sym-1656184"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras.hpp, строка 268 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(comparable::pythagoras<CalculationType> const &,T const & value)
```

AST · строки 268–272

```
270 Объявляет — return_type const v = value;
271 Возвращает v * v
```

<a id="sym-1656185"></a>

## boost::geometry::strategy::distance::detail::compute_pythagoras_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 50 · function

```
void boost::geometry::strategy::distance::detail::compute_pythagoras_box_box::apply(Box1 const & box1,Box2 const & box2,T & result)
```

AST · строки 50–74

```
52 Объявляет — T const b1_min_coord = util::numeric_cast<T>(geometry::get<min_corner, I-1>(box1));
54 Объявляет — T const b1_max_coord = util::numeric_cast<T>(geometry::get<max_corner, I-1>(box1));
57 Объявляет — T const b2_min_coord = util::numeric_cast<T>(geometry::get<min_corner, I-1>(box2));
59 Объявляет — T const b2_max_coord = util::numeric_cast<T>(geometry::get<max_corner, I-1>(box2));
62 Если ( b1_max_coord < b2_min_coord )
64   Объявляет — T diff = b2_min_coord - b1_max_coord;
65   Обновляет result операцией += с diff * diff
67 Если ( b1_min_coord > b2_max_coord )
69   Объявляет — T diff = b1_min_coord - b2_max_coord;
70   Обновляет result операцией += с diff * diff
73 Вызывает compute_pythagoras_box_box<I-1>::apply(box1, box2, result)
```

<a id="sym-1656186"></a>

## boost::geometry::strategy::distance::detail::compute_pythagoras_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 81 · function

```
void boost::geometry::strategy::distance::detail::compute_pythagoras_box_box::apply(Box1 const &,Box2 const &,T &)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1656187"></a>

## boost::geometry::strategy::distance::comparable::pythagoras_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 118 · function

```
calculation_type<Box1,Box2>::type boost::geometry::strategy::distance::comparable::pythagoras_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 118–138

```
120 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstPoint<point_type_t<Box1>>) )
122 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstPoint<point_type_t<Box2>>) )
128 Вызывает assert_dimension_equal<Box1, Box2>()
130 Объявляет — typename calculation_type<Box1, Box2>::type result(0);
132 Вызывает detail::compute_pythagoras_box_box < dimension<Box1>::value >::apply(box1, box2, result)
137 Возвращает result
```

<a id="sym-1656188"></a>

## boost::geometry::strategy::distance::pythagoras_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 185 · function

```
calculation_type<Box1,Box2>::type boost::geometry::strategy::distance::pythagoras_box_box::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 185–201

```
188 Возвращает math::sqrt ( util::numeric_cast<typename calculation_type < Box1, Box2 >::type> ( comparable::pythagoras_box_box < CalculationType >::apply(box1, box2) ) )
```

<a id="sym-1656189"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 235 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(pythagoras_box_box<CalculationType> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает comparable_type()
```

<a id="sym-1656190"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 253 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(pythagoras_box_box<CalculationType> const &,T const & value)
```

Возвращает результат return_type с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает return_type(value)
```

<a id="sym-1656191"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 291 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(comparable_type const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает comparable_type()
```

<a id="sym-1656192"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_box_box.hpp, строка 312 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(comparable::pythagoras_box_box<CalculationType> const &,T const & value)
```

AST · строки 312–317

```
315 Объявляет — return_type const v = value;
316 Возвращает v * v
```

<a id="sym-1656193"></a>

## boost::geometry::strategy::distance::detail::compute_pythagoras_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 50 · function

```
void boost::geometry::strategy::distance::detail::compute_pythagoras_point_box::apply(Point const & point,Box const & box,T & result)
```

AST · строки 50–70

```
52 Объявляет — T const p_coord = util::numeric_cast<T>(geometry::get<I-1>(point));
53 Объявляет — T const b_min_coord = util::numeric_cast<T>(geometry::get<min_corner, I-1>(box));
55 Объявляет — T const b_max_coord = util::numeric_cast<T>(geometry::get<max_corner, I-1>(box));
58 Если ( p_coord < b_min_coord )
60   Объявляет — T diff = b_min_coord - p_coord;
61   Обновляет result операцией += с diff * diff
63 Если ( p_coord > b_max_coord )
65   Объявляет — T diff = p_coord - b_max_coord;
66   Обновляет result операцией += с diff * diff
69 Вызывает compute_pythagoras_point_box<I-1>::apply(point, box, result)
```

<a id="sym-1656194"></a>

## boost::geometry::strategy::distance::detail::compute_pythagoras_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 77 · function

```
void boost::geometry::strategy::distance::detail::compute_pythagoras_point_box::apply(Point const &,Box const &,T &)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1656195"></a>

## boost::geometry::strategy::distance::comparable::pythagoras_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 114 · function

```
calculation_type<Point,Box>::type boost::geometry::strategy::distance::comparable::pythagoras_point_box::apply(Point const & point,Box const & box)
```

AST · строки 114–133

```
116 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point>) )
117 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstPoint<point_type_t<Box>>) )
123 Вызывает assert_dimension_equal<Point, Box>()
125 Объявляет — typename calculation_type<Point, Box>::type result(0);
127 Вызывает detail::compute_pythagoras_point_box < dimension<Point>::value >::apply(point, box, result)
132 Возвращает result
```

<a id="sym-1656196"></a>

## boost::geometry::strategy::distance::pythagoras_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 180 · function

```
calculation_type<Point,Box>::type boost::geometry::strategy::distance::pythagoras_point_box::apply(Point const & point,Box const & box)
```

AST · строки 180–196

```
183 Возвращает math::sqrt ( util::numeric_cast<typename calculation_type < Point, Box >::type> ( comparable::pythagoras_point_box < CalculationType >::apply(point, box) ) )
```

<a id="sym-1656197"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 233 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(pythagoras_point_box<CalculationType> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает comparable_type()
```

<a id="sym-1656198"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 251 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(pythagoras_point_box<CalculationType> const &,T const & value)
```

Возвращает результат return_type с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает return_type(value)
```

<a id="sym-1656199"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 291 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(comparable_type const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает comparable_type()
```

<a id="sym-1656200"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_pythagoras_point_box.hpp, строка 312 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(comparable::pythagoras_point_box<CalculationType> const &,T const & value)
```

AST · строки 312–317

```
315 Объявляет — return_type const v = value;
316 Возвращает v * v
```

<a id="sym-1656201"></a>

## boost::geometry::strategy::distance::cartesian_segment_box::segment_below_of_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_segment_box.hpp, строка 56 · function

```
ReturnType boost::geometry::strategy::distance::cartesian_segment_box::segment_below_of_box(SegmentPoint const & p0,SegmentPoint const & p1,BoxPoint const &,BoxPoint const &,BoxPoint const &,BoxPoint const & bottom_right,Strategies const & strategies) const
```

AST · строки 56–75

```
65 Возвращает geometry::detail::distance::segment_to_box_2D < ReturnType, SegmentPoint, BoxPoint, Strategies >::template call_above_of_box < typename LessEqual::other >(p1, p0, bottom_right, strategies)
```

<a id="sym-1656202"></a>

## boost::geometry::strategy::distance::cartesian_segment_box::mirror

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_segment_box.hpp, строка 78 · function

```
void boost::geometry::strategy::distance::cartesian_segment_box::mirror(SPoint &,SPoint &,BPoint &,BPoint &,BPoint &,BPoint &)
```

AST · строки 78–84

```
84 Пустое тело функции.
```

<a id="sym-1656203"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_segment_box.hpp, строка 123 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(cartesian_segment_box<CalculationType,Strategy> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает comparable_type()
```

<a id="sym-1656204"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/distance_segment_box.hpp, строка 144 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(cartesian_segment_box<CalculationType,Strategy> const &,T const & value)
```

AST · строки 144–150

```
148 Объявляет — Strategy s;
149 Возвращает result_from_distance<Strategy, PS, PB>::apply(s, value)
```

<a id="sym-1656205"></a>

## boost::geometry::strategy::intersection::detail_usage::use_a::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 79 · function

```
bool boost::geometry::strategy::intersection::detail_usage::use_a::apply(Ct const & cla,Ct const & clb,Ev const & eva,Ev const & evb)
```

AST · строки 79–101

```
81 Объявляет — auto const clm = (std::max)(cla, clb);
82 Если (clm <= 0)
84   Возвращает true
88 Объявляет — auto const rcla = Ct(1.0) - cla / clm;
89 Объявляет — auto const rclb = Ct(1.0) - clb / clm;
97 Объявляет — Ev const mev = 5;
98 Объявляет — Ev const mrcl = 1;
100 Возвращает mev * eva + mrcl * rcla > mev * evb + mrcl * rclb
```

<a id="sym-1656206"></a>

## boost::geometry::strategy::intersection::detail_usage::use_a::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 109 · function

```
bool boost::geometry::strategy::intersection::detail_usage::use_a::apply(Ct const &,Ct const &,Ev const &,Ev const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-1656207"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::comparable_length_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 137 · function

```
promoted_type boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::comparable_length_a() const
```

AST · строки 137–140

```
139 Возвращает dx_a * dx_a + dy_a * dy_a
```

<a id="sym-1656208"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::comparable_length_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 142 · function

```
promoted_type boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::comparable_length_b() const
```

AST · строки 142–145

```
144 Возвращает dx_b * dx_b + dy_b * dy_b
```

<a id="sym-1656209"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 148 · function

```
void boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign_a(Point & point,Segment1 const & a,Segment2 const &) const
```

Передаёт управление assign с аргументами point, a, dx_a, dy_a, ra. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает assign(point, a, dx_a, dy_a, ra)
```

<a id="sym-1656210"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 153 · function

```
void boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign_b(Point & point,Segment1 const &,Segment2 const & b) const
```

Передаёт управление assign с аргументами point, b, dx_b, dy_b, rb. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает assign(point, b, dx_b, dy_b, rb)
```

<a id="sym-1656211"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 159 · function

```
void boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign(Point & point,Segment const & segment,CoordinateType const & dx,CoordinateType const & dy,SegmentRatio const & ratio) const
```

AST с фрагментами · строки 159–183

```
166 Вызывает BOOST_GEOMETRY_ASSERT(ratio.denominator() != typename SegmentRatio::int_type(0))
168 Операция — typedef typename promote_integral<CoordinateType>::type calc_type;
170 Объявляет — calc_type const numerator = util::numeric_cast<calc_type>(ratio.numerator());
172 Объявляет — calc_type const denominator = util::numeric_cast<calc_type>(ratio.denominator());
174 Объявляет — calc_type const dx_calc = util::numeric_cast<calc_type>(dx);
175 Объявляет — calc_type const dy_calc = util::numeric_cast<calc_type>(dy);
177 Вызывает set<0>(point, get<0, 0>(segment) + util::numeric_cast<CoordinateType>( math::divide<calc_type>(numerator * dx_calc, denominator)))
180 Вызывает set<1>(point, get<0, 1>(segment) + util::numeric_cast<CoordinateType>( math::divide<calc_type>(numerator * dy_calc, denominator)))
```

<a id="sym-1656212"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::exceeds_side_in_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 186 · function

```
bool boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::exceeds_side_in_dimension(Point & p,Segment const & s)
```

AST · строки 186–201

```
195 Объявляет — auto const& c = get<Dim>(p);
196 Объявляет — auto const& c0 = get<Index, Dim>(s);
197 Объявляет — auto const& c1 = get<1 - Index, Dim>(s);
198 Возвращает c0 < c1 ? math::smaller(c, c0) : c0 > c1 ? math::larger(c, c0) : false
```

<a id="sym-1656213"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::exceeds_side_of_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 204 · function

```
bool boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::exceeds_side_of_segment(Point & p,Segment const & s)
```

AST · строки 204–208

```
206 Возвращает exceeds_side_in_dimension<Index, 0>(p, s) || exceeds_side_in_dimension<Index, 1>(p, s)
```

<a id="sym-1656214"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign_if_exceeds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 211 · function

```
void boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::assign_if_exceeds(Point & point,Segment const & s)
```

AST · строки 211–221

```
213 Если (exceeds_side_of_segment<0>(point, s))
215   Вызывает detail::assign_point_from_index<0>(s, point)
217 Иначе
217   Если (exceeds_side_of_segment<1>(point, s))
219     Вызывает detail::assign_point_from_index<1>(s, point)
```

<a id="sym-1656215"></a>

## boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::calculate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 225 · function

```
void boost::geometry::strategy::intersection::cartesian_segments::segment_intersection_info::calculate(Point & point,Segment1 const & a,Segment2 const & b) const
```

AST · строки 225–255

```
227 Объявляет — bool const use_a = detail_usage::use_a < std::is_arithmetic<CoordinateType>::value >::apply(comparable_length_a(), comparable_length_b(), ra.edge_value(), rb.edge_value());
234 Если (use_a)
236   Вызывает assign_a(point, a, b)
238 Иначе
240   Вызывает assign_b(point, a, b)
245 Если (ra.possibly_collinear(1.0e-3) && rb.possibly_collinear(1.0e-3))
252   Вызывает assign_if_exceeds(point, a)
253   Вызывает assign_if_exceeds(point, b)
```

<a id="sym-1656216"></a>

## boost::geometry::strategy::intersection::cartesian_segments::cramers_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 264 · function

```
void boost::geometry::strategy::intersection::cartesian_segments::cramers_rule(D const & dx_a,D const & dy_a,D const & dx_b,D const & dy_b,W const & wx,W const & wy,ResultType & nominator,ResultType & denominator)
```

AST · строки 264–275

```
270 Записывает в nominator значение geometry::detail::determinant<ResultType>(dx_b, dy_b, wx, wy)
271 Записывает в denominator значение geometry::detail::determinant<ResultType>(dx_a, dy_a, dx_b, dy_b)
```

<a id="sym-1656217"></a>

## boost::geometry::strategy::intersection::cartesian_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 283 · function

```
Policy::return_type boost::geometry::strategy::intersection::cartesian_segments::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,Policy const & policy)
```

AST · строки 283–317

```
287 Операция — typedef typename UniqueSubRange1::point_type point1_type;
288 Операция — typedef typename UniqueSubRange2::point_type point2_type;
290 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<point1_type>) )
291 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<point2_type>) )
293 Объявляет — point1_type const& p1 = range_p.at(0);
294 Объявляет — point1_type const& p2 = range_p.at(1);
295 Объявляет — point2_type const& q1 = range_q.at(0);
296 Объявляет — point2_type const& q2 = range_q.at(1);
298 Операция — using coordinate_type = typename select_most_precise < geometry::coordinate_type_t<point1_type>, geometry::coordinate_type_t<point2_type> >::type;
304 Операция — using ratio_type = segment_ratio<coordinate_type>;
305 Объявляет — segment_intersection_info < typename select_calculation_type<point1_type, point2_type, CalculationType>::type, ratio_type > sinfo;
311 Записывает в sinfo.dx_a значение get<0>(p2) - get<0>(p1)
312 Записывает в sinfo.dx_b значение get<0>(q2) - get<0>(q1)
313 Записывает в sinfo.dy_a значение get<1>(p2) - get<1>(p1)
314 Записывает в sinfo.dy_b значение get<1>(q2) - get<1>(q1)
316 Возвращает unified<ratio_type>(sinfo, range_p, range_q, policy)
```

<a id="sym-1656218"></a>

## boost::geometry::strategy::intersection::cartesian_segments::disjoint_by_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 327 · function

```
bool boost::geometry::strategy::intersection::cartesian_segments::disjoint_by_range(PointP const & p1,PointP const & p2,PointQ const & q1,PointQ const & q2)
```

AST · строки 327–348

```
330 Объявляет — auto minp = get<Dimension>(p1);
331 Объявляет — auto maxp = get<Dimension>(p2);
332 Объявляет — auto minq = get<Dimension>(q1);
333 Объявляет — auto maxq = get<Dimension>(q2);
334 Если (minp > maxp)
336   Вызывает std::swap(minp, maxp)
338 Если (minq > maxq)
340   Вызывает std::swap(minq, maxq)
347 Возвращает math::smaller(maxp, minq) || math::smaller(maxq, minp)
```

<a id="sym-1656219"></a>

## boost::geometry::strategy::intersection::cartesian_segments::unified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 359 · function

```
Policy::return_type boost::geometry::strategy::intersection::cartesian_segments::unified(SegmentInfo & sinfo,UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,Policy const &)
```

AST · строки 359–503

```
364 Операция — using point1_type = typename UniqueSubRange1::point_type;
365 Операция — using point2_type = typename UniqueSubRange2::point_type;
367 Объявляет — point1_type const& p1 = range_p.at(0);
368 Объявляет — point1_type const& p2 = range_p.at(1);
369 Объявляет — point2_type const& q1 = range_q.at(0);
370 Объявляет — point2_type const& q2 = range_q.at(1);
372 Объявляет — bool const p_is_point = equals_point_point(p1, p2);
373 Объявляет — bool const q_is_point = equals_point_point(q1, q2);
377 Объявляет — model::referring_segment<point1_type const> const p(p1, p2);
378 Объявляет — model::referring_segment<point2_type const> const q(q1, q2);
380 Если (p_is_point && q_is_point)
382   Возвращает equals_point_point(p1, q2) ? Policy::degenerate(p, true) : Policy::disjoint()
388 Если (disjoint_by_range<0>(p1, p2, q1, q2) || disjoint_by_range<1>(p1, p2, q1, q2))
391   Возвращает Policy::disjoint()
394 Операция — using side_strategy_type = typename side::services::default_strategy <cartesian_tag, CalculationType>::type;
397 Объявляет — side_info sides;
398 Вызывает sides.set<0>(side_strategy_type::apply(q1, q2, p1), side_strategy_type::apply(q1, q2, p2))
401 Если (sides.same<0>())
404   Возвращает Policy::disjoint()
407 Вызывает sides.set<1>(side_strategy_type::apply(p1, p2, q1), side_strategy_type::apply(p1, p2, q2))
410 Если (sides.same<1>())
413   Возвращает Policy::disjoint()
416 Объявляет — bool collinear = sides.collinear();
420 Если (! collinear)
422   Операция — using coordinate_type = typename select_most_precise < geometry::coordinate_type_t<point1_type>, geometry::coordinate_type_t<point2_type> >::type;
428   Объявляет — coordinate_type denominator_a;
429   Объявляет — coordinate_type nominator_a;
430   Объявляет — coordinate_type denominator_b;
431   Объявляет — coordinate_type nominator_b;
433   Вызывает cramers_rule(sinfo.dx_a, sinfo.dy_a, sinfo.dx_b, sinfo.dy_b, get<0>(p1) - get<0>(q1), get<1>(p1) - get<1>(q1), nominator_a, denominator_a)
438   Вызывает cramers_rule(sinfo.dx_b, sinfo.dy_b, sinfo.dx_a, sinfo.dy_a, get<0>(q1) - get<0>(p1), get<1>(q1) - get<1>(p1), nominator_b, denominator_b)
443   Объявляет — math::detail::equals_factor_policy<coordinate_type> policy(sinfo.dx_a, sinfo.dy_a, sinfo.dx_b, sinfo.dy_b);
446   Объявляет — coordinate_type const zero = 0;
447   Если (math::detail::equals_by_policy(denominator_a, zero, policy) || math::detail::equals_by_policy(denominator_b, zero, policy))
451     Операция — sides.set<0>(0, 0)
452     Операция — sides.set<1>(0, 0)
453     Записывает в collinear значение true
455   Иначе
457     Вызывает sinfo.ra.assign(nominator_a, denominator_a)
458     Вызывает sinfo.rb.assign(nominator_b, denominator_b)
462 Если (collinear)
464   Объявляет — std::pair<bool, bool> const collinear_use_first = is_x_more_significant(geometry::math::abs(sinfo.dx_a), geometry::math::abs(sinfo.dy_a), geometry::math::abs(sinfo.dx_b), geometry::math::abs(sinfo.dy_b), p_is_point, q_is_point);
471   Если (collinear_use_first.second)
476     Если (collinear_use_first.first)
478       Возвращает relate_collinear<0, Policy, RatioType>(p, q, p1, p2, q1, q2, p_is_point, q_is_point)
482     Иначе
485       Возвращает relate_collinear<1, Policy, RatioType>(p, q, p1, p2, q1, q2, p_is_point, q_is_point)
492 Если (equals_point_point(p1, q1) || equals_point_point(p1, q2))
494   Возвращает Policy::segments_share_common_point(sides, sinfo, p1)
497 Если (equals_point_point(p2, q1) || equals_point_point(p2, q2))
499   Возвращает Policy::segments_share_common_point(sides, sinfo, p2)
502 Возвращает Policy::segments_crosses(sides, sinfo, p, q)
```

<a id="sym-1656220"></a>

## boost::geometry::strategy::intersection::cartesian_segments::is_x_more_significant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 510 · function

```
std::pair<bool,bool> boost::geometry::strategy::intersection::cartesian_segments::is_x_more_significant(CoordinateType const & abs_dx_a,CoordinateType const & abs_dy_a,CoordinateType const & abs_dx_b,CoordinateType const & abs_dy_b,bool const a_is_point,bool const b_is_point)
```

AST · строки 510–538

```
522 Если (a_is_point)
524   Возвращает std::make_pair(abs_dx_b >= abs_dy_b, true)
526 Иначе
526   Если (b_is_point)
528     Возвращает std::make_pair(abs_dx_a >= abs_dy_a, true)
530   Иначе
532     Объявляет — CoordinateType const min_dx = (std::min)(abs_dx_a, abs_dx_b);
533     Объявляет — CoordinateType const min_dy = (std::min)(abs_dy_a, abs_dy_b);
534     Возвращает min_dx == min_dy ? std::make_pair(true, min_dx > CoordinateType(0)) : std::make_pair(min_dx > min_dy, true)
```

<a id="sym-1656221"></a>

## boost::geometry::strategy::intersection::cartesian_segments::relate_collinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 551 · function

```
Policy::return_type boost::geometry::strategy::intersection::cartesian_segments::relate_collinear(Segment1 const & a,Segment2 const & b,Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const & b2,bool a_is_point,bool b_is_point)
```

AST · строки 551–576

```
557 Если (a_is_point)
559   Возвращает relate_one_degenerate<Policy, RatioType>(a, get<Dimension>(a1), get<Dimension>(b1), get<Dimension>(b2), true)
564 Если (b_is_point)
566   Возвращает relate_one_degenerate<Policy, RatioType>(b, get<Dimension>(b1), get<Dimension>(a1), get<Dimension>(a2), false)
571 Возвращает relate_collinear<Policy, RatioType>(a, b, get<Dimension>(a1), get<Dimension>(a2), get<Dimension>(b1), get<Dimension>(b2))
```

<a id="sym-1656222"></a>

## boost::geometry::strategy::intersection::cartesian_segments::relate_collinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 589 · function

```
Policy::return_type boost::geometry::strategy::intersection::cartesian_segments::relate_collinear(Segment1 const & a,Segment2 const & b,Type1 oa_1,Type1 oa_2,Type2 ob_1,Type2 ob_2)
```

AST · строки 589–678

```
623 Объявляет — Type1 const length_a = oa_2 - oa_1;
624 Объявляет — Type2 const length_b = ob_2 - ob_1;
626 Объявляет — RatioType ra_from(oa_1 - ob_1, length_b);
627 Объявляет — RatioType ra_to(oa_2 - ob_1, length_b);
628 Объявляет — RatioType rb_from(ob_1 - oa_1, length_a);
629 Объявляет — RatioType rb_to(ob_2 - oa_1, length_a);
633 Объявляет — int const a1_wrt_b = position_value(oa_1, ob_1, ob_2);
634 Объявляет — int const a2_wrt_b = position_value(oa_2, ob_1, ob_2);
635 Объявляет — int const b1_wrt_a = position_value(ob_1, oa_1, oa_2);
636 Объявляет — int const b2_wrt_a = position_value(ob_2, oa_1, oa_2);
645 Если (a1_wrt_b == 1)
647   Вызывает ra_from.assign(0, 1)
648   Вызывает rb_from.assign(0, 1)
650 Иначе
650   Если (a1_wrt_b == 3)
652     Вызывает ra_from.assign(1, 1)
653     Вызывает rb_to.assign(0, 1)
656 Если (a2_wrt_b == 1)
658   Вызывает ra_to.assign(0, 1)
659   Вызывает rb_from.assign(1, 1)
661 Иначе
661   Если (a2_wrt_b == 3)
663     Вызывает ra_to.assign(1, 1)
664     Вызывает rb_to.assign(1, 1)
667 Если ((a1_wrt_b < 1 && a2_wrt_b < 1) || (a1_wrt_b > 3 && a2_wrt_b > 3))
670   Возвращает Policy::disjoint()
673 Объявляет — bool const opposite = math::sign(length_a) != math::sign(length_b);
675 Возвращает Policy::segments_collinear(a, b, opposite, a1_wrt_b, a2_wrt_b, b1_wrt_a, b2_wrt_a, ra_from, ra_to, rb_from, rb_to)
```

<a id="sym-1656223"></a>

## boost::geometry::strategy::intersection::cartesian_segments::relate_one_degenerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 690 · function

```
Policy::return_type boost::geometry::strategy::intersection::cartesian_segments::relate_one_degenerate(DegenerateSegment const & degenerate_segment,Type1 d,Type2 s1,Type2 s2,bool a_degenerate)
```

AST · строки 690–706

```
698 Объявляет — RatioType const ratio(d - s1, s2 - s1);
700 Если (!ratio.on_segment())
702   Возвращает Policy::disjoint()
705 Возвращает Policy::one_degenerate(degenerate_segment, ratio, a_degenerate)
```

<a id="sym-1656224"></a>

## boost::geometry::strategy::intersection::cartesian_segments::position_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 709 · function

```
int boost::geometry::strategy::intersection::cartesian_segments::position_value(ProjCoord1 const & ca1,ProjCoord2 const & cb1,ProjCoord2 const & cb2)
```

AST · строки 709–724

```
715 Возвращает math::equals(ca1, cb1) ? 1 : math::equals(ca1, cb2) ? 3 : cb1 < cb2 ? ( ca1 < cb1 ? 0 : ca1 > cb2 ? 4 : 2 ) : ( ca1 > cb1 ? 0 : ca1 < cb2 ? 4 : 2 )
```

<a id="sym-1656225"></a>

## boost::geometry::strategy::intersection::cartesian_segments::equals_point_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/intersection.hpp, строка 727 · function

```
bool boost::geometry::strategy::intersection::cartesian_segments::equals_point_point(Point1 const & point1,Point2 const & point2)
```

Возвращает результат strategy::within::cartesian_point_point::apply с аргументами point1, point2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–730

```
729 Возвращает strategy::within::cartesian_point_point::apply(point1, point2)
```

<a id="sym-1656226"></a>

## boost::geometry::strategy::line_interpolate::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/line_interpolate.hpp, строка 52 · function

```
void boost::geometry::strategy::line_interpolate::cartesian::apply(Point const & p0,Point const & p1,Fraction const & fraction,Point & p,Distance const &) const
```

AST · строки 52–76

```
58 Операция — using calc_t = typename select_calculation_type_alt < CalculationType, Point >::type;
62 Операция — using coord_t = coordinate_type_t<Point>;
65 Объявляет — Fraction const one_minus_fraction = 1-fraction;
66 Вызывает geometry::detail::for_each_dimension<Point>([&](auto dimension) { // NOTE: numeric_cast is a leftover from convert, it could probably be ommited. // NOTE: the order of points is different than in the formula above // this is also a leftover from the previous implementation calc_t coord0 = util::numeric_cast<calc_t>(get<dimension>(p0)); calc_t coord1 = util::numeric_cast<calc_t>(get<dimension>(p1)); calc_t result = calc_t(coord1 * fraction) + calc_t(coord0 * one_minus_fraction); set<dimension>(p, util::numeric_cast<coord_t>(result)); })
```

<a id="sym-1656227"></a>

## boost::geometry::strategy::line_interpolate::cartesian::apply::__anon5029b47c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/line_interpolate.hpp, строка 67 · function

```
boost::geometry::strategy::line_interpolate::cartesian::apply::__anon5029b47c0102(auto dimension)
```

Лямбда AST · строки 67–75

```
66 Захват лямбды — [&]
71 Объявляет — calc_t coord0 = util::numeric_cast<calc_t>(get<dimension>(p0));
72 Объявляет — calc_t coord1 = util::numeric_cast<calc_t>(get<dimension>(p1));
73 Объявляет — calc_t result = calc_t(coord1 * fraction) + calc_t(coord0 * one_minus_fraction);
74 Вызывает set<dimension>(p, util::numeric_cast<coord_t>(result))
```

<a id="sym-1656228"></a>

## boost::geometry::strategy::within::detail::within_coord::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 44 · function

```
bool boost::geometry::strategy::within::detail::within_coord::apply(Value1 const & value,Value2 const & min_value,Value2 const & max_value)
```

AST · строки 44–47

```
46 Возвращает value > min_value && value < max_value
```

<a id="sym-1656229"></a>

## boost::geometry::strategy::within::detail::covered_by_coord::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 53 · function

```
bool boost::geometry::strategy::within::detail::covered_by_coord::apply(Value1 const & value,Value2 const & min_value,Value2 const & max_value)
```

AST · строки 53–56

```
55 Возвращает value >= min_value && value <= max_value
```

<a id="sym-1656230"></a>

## boost::geometry::strategy::within::detail::within_longitude_diff::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 77 · function

```
bool boost::geometry::strategy::within::detail::within_longitude_diff::apply(CalcT const & diff_min,CalcT const & min_value,CalcT const & max_value)
```

AST · строки 77–83

```
79 Объявляет — CalcT const c0 = 0;
80 Возвращает diff_min > c0 && (min_value + diff_min < max_value /*|| max_value - diff_min > min_value*/)
```

<a id="sym-1656231"></a>

## boost::geometry::strategy::within::detail::covered_by_longitude_diff::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 89 · function

```
bool boost::geometry::strategy::within::detail::covered_by_longitude_diff::apply(CalcT const & diff_min,CalcT const & min_value,CalcT const & max_value)
```

AST · строки 89–93

```
91 Возвращает min_value + diff_min <= max_value /*|| max_value - diff_min >= min_value*/
```

<a id="sym-1656232"></a>

## boost::geometry::strategy::within::detail::longitude_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 103 · function

```
bool boost::geometry::strategy::within::detail::longitude_range::apply(Value1 const & value,Value2 const & min_value,Value2 const & max_value)
```

AST · строки 103–130

```
105 Операция — typedef typename select_most_precise < Value1, Value2 >::type calc_t;
109 Операция — typedef typename geometry::detail::cs_angular_units<Geometry>::type units_t;
110 Операция — typedef math::detail::constants_on_spheroid<calc_t, units_t> constants;
112 Если (CoordCheck::apply(value, min_value, max_value))
114   Возвращает true
118 Объявляет — calc_t const diff_ing = max_value - min_value;
121 Если (diff_ing >= constants::period())
123   Возвращает true
127 Объявляет — calc_t const diff_min = math::longitude_distance_unsigned<units_t, calc_t>(min_value, value);
129 Возвращает DiffCheck::template apply<calc_t>(diff_min, min_value, max_value)
```

<a id="sym-1656233"></a>

## boost::geometry::strategy::within::detail::relate_point_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 157 · function

```
bool boost::geometry::strategy::within::detail::relate_point_box_loop::apply(Point const & point,Box const & box)
```

AST · строки 157–173

```
159 Если (! SubStrategy<Point, Dimension, CSTag>::apply(get<Dimension>(point), get<min_corner, Dimension>(box), get<max_corner, Dimension>(box)) )
164   Возвращает false
167 Возвращает relate_point_box_loop < SubStrategy, CSTag, Dimension + 1, DimensionCount >::apply(point, box)
```

<a id="sym-1656234"></a>

## boost::geometry::strategy::within::detail::relate_point_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 186 · function

```
bool boost::geometry::strategy::within::detail::relate_point_box_loop::apply(Point const &,Box const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–189

```
188 Возвращает true
```

<a id="sym-1656235"></a>

## boost::geometry::strategy::within::cartesian_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 198 · function

```
bool boost::geometry::strategy::within::cartesian_point_box::apply(Point const & point,Box const & box)
```

AST · строки 198–206

```
200 Возвращает detail::relate_point_box_loop < detail::within_range, cartesian_tag, 0, dimension<Point>::value >::apply(point, box)
```

<a id="sym-1656236"></a>

## boost::geometry::strategy::within::spherical_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 212 · function

```
bool boost::geometry::strategy::within::spherical_point_box::apply(Point const & point,Box const & box)
```

AST · строки 212–220

```
214 Возвращает detail::relate_point_box_loop < detail::within_range, spherical_tag, 0, dimension<Point>::value >::apply(point, box)
```

<a id="sym-1656237"></a>

## boost::geometry::strategy::covered_by::cartesian_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 265 · function

```
bool boost::geometry::strategy::covered_by::cartesian_point_box::apply(Point const & point,Box const & box)
```

AST · строки 265–273

```
267 Возвращает within::detail::relate_point_box_loop < within::detail::covered_by_range, cartesian_tag, 0, dimension<Point>::value >::apply(point, box)
```

<a id="sym-1656238"></a>

## boost::geometry::strategy::covered_by::spherical_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_box.hpp, строка 279 · function

```
bool boost::geometry::strategy::covered_by::spherical_point_box::apply(Point const & point,Box const & box)
```

AST · строки 279–287

```
281 Возвращает within::detail::relate_point_box_loop < within::detail::covered_by_range, spherical_tag, 0, dimension<Point>::value >::apply(point, box)
```

<a id="sym-1656239"></a>

## boost::geometry::detail::within::point_point_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_point.hpp, строка 49 · function

```
bool boost::geometry::detail::within::point_point_generic::apply(Point1 const & p1,Point2 const & p2)
```

AST · строки 49–57

```
51 Если (! geometry::math::equals(get<Dimension>(p1), get<Dimension>(p2)))
53   Возвращает false
55 Возвращает point_point_generic<Dimension + 1, DimensionCount>::apply(p1, p2)
```

<a id="sym-1656240"></a>

## boost::geometry::detail::within::point_point_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_point.hpp, строка 64 · function

```
bool boost::geometry::detail::within::point_point_generic::apply(Point1 const &,Point2 const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-1656241"></a>

## boost::geometry::strategy::within::cartesian_point_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_point.hpp, строка 82 · function

```
bool boost::geometry::strategy::within::cartesian_point_point::apply(Point1 const & point1,Point2 const & point2)
```

AST · строки 82–88

```
84 Возвращает geometry::detail::within::point_point_generic < 0, dimension<Point1>::type::value >::apply(point1, point2)
```

<a id="sym-1656242"></a>

## boost::geometry::strategy::within::crossings_multiply::flags::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_crossings_multiply.hpp, строка 74 · function

```
boost::geometry::strategy::within::crossings_multiply::flags::flags()
```

AST · строки 74–78

```
75 Инициализирует — : inside_flag(false) , first(true) , yflag0(false)
78 Пустое тело функции.
```

<a id="sym-1656243"></a>

## boost::geometry::strategy::within::crossings_multiply::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_crossings_multiply.hpp, строка 86 · function

```
bool boost::geometry::strategy::within::crossings_multiply::apply(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,flags & state)
```

AST · строки 86–116

```
90 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
92 Объявляет — calc_t const tx = get<0>(point);
93 Объявляет — calc_t const ty = get<1>(point);
94 Объявляет — calc_t const x0 = get<0>(seg1);
95 Объявляет — calc_t const y0 = get<1>(seg1);
96 Объявляет — calc_t const x1 = get<0>(seg2);
97 Объявляет — calc_t const y1 = get<1>(seg2);
99 Если (state.first)
101   Записывает в state.first значение false
102   Записывает в state.yflag0 значение y0 >= ty
106 Объявляет — bool yflag1 = y1 >= ty;
107 Если (state.yflag0 != yflag1)
109   Если ( ((y1-ty) * (x0-x1) >= (x1-tx) * (y0-y1)) == yflag1 )
111     Записывает в state.inside_flag значение ! state.inside_flag
114 Записывает в state.yflag0 значение yflag1
115 Возвращает true
```

<a id="sym-1656244"></a>

## boost::geometry::strategy::within::crossings_multiply::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_crossings_multiply.hpp, строка 118 · function

```
int boost::geometry::strategy::within::crossings_multiply::result(flags const & state)
```

Выбирает возвращаемое выражение по условию state.inside_flag. При истинном условии вычисляется 1, при ложном — -1.

AST · строки 118–121

```
120 Возвращает state.inside_flag ? 1 : -1
```

<a id="sym-1656245"></a>

## boost::geometry::strategy::within::franklin::crossings::crossings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_franklin.hpp, строка 76 · function

```
boost::geometry::strategy::within::franklin::crossings::crossings()
```

AST · строки 76–78

```
77 Инициализирует — : crosses(false)
78 Пустое тело функции.
```

<a id="sym-1656246"></a>

## boost::geometry::strategy::within::franklin::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_franklin.hpp, строка 86 · function

```
bool boost::geometry::strategy::within::franklin::apply(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,crossings & state)
```

AST · строки 86–107

```
90 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
92 Объявляет — calc_t const& px = get<0>(point);
93 Объявляет — calc_t const& py = get<1>(point);
94 Объявляет — calc_t const& x1 = get<0>(seg1);
95 Объявляет — calc_t const& y1 = get<1>(seg1);
96 Объявляет — calc_t const& x2 = get<0>(seg2);
97 Объявляет — calc_t const& y2 = get<1>(seg2);
99 Если ( ( (y2 <= py && py < y1) || (y1 <= py && py < y2) ) && (px < (x1 - x2) * (py - y2) / (y1 - y2) + x2) )
104   Записывает в state.crosses значение ! state.crosses
106 Возвращает true
```

<a id="sym-1656247"></a>

## boost::geometry::strategy::within::franklin::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_franklin.hpp, строка 109 · function

```
int boost::geometry::strategy::within::franklin::result(crossings const & state)
```

Выбирает возвращаемое выражение по условию state.crosses. При истинном условии вычисляется 1, при ложном — -1.

AST · строки 109–112

```
111 Возвращает state.crosses ? 1 : -1
```

<a id="sym-1656248"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::counter::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 70 · function

```
int boost::geometry::strategy::within::detail::cartesian_winding_base::counter::code() const
```

AST · строки 70–73

```
72 Возвращает m_touches ? 0 : m_count == 0 ? -1 : 1
```

<a id="sym-1656249"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::counter::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 78 · function

```
boost::geometry::strategy::within::detail::cartesian_winding_base::counter::counter()
```

AST · строки 78–81

```
79 Инициализирует — : m_count(0) , m_touches(false)
81 Пустое тело функции.
```

<a id="sym-1656250"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 92 · function

```
bool boost::geometry::strategy::within::detail::cartesian_winding_base::apply(Point const & point,PointOfSegment const & s1,PointOfSegment const & s2,counter & state)
```

AST · строки 92–131

```
96 Объявляет — bool eq1 = false;
97 Объявляет — bool eq2 = false;
99 Объявляет — int count = check_segment(point, s1, s2, state, eq1, eq2);
100 Если (count != 0)
102   Объявляет — int side = 0;
103   Если (count == 1 || count == -1)
105     Записывает в side значение side_equal(point, eq1 ? s1 : s2, count)
107   Иначе
110     Записывает в side значение SideStrategy::apply(s1, s2, point)
113   Если (side == 0)
116     Записывает в state.m_touches значение true
117     Записывает в state.m_count значение 0
118     Возвращает false
125   Если (side * count > 0)
127     Обновляет state.m_count операцией += с count
130 Возвращает ! state.m_touches
```

<a id="sym-1656251"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 133 · function

```
int boost::geometry::strategy::within::detail::cartesian_winding_base::result(counter const & state)
```

Возвращает результат state.code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает state.code()
```

<a id="sym-1656252"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::check_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 140 · function

```
int boost::geometry::strategy::within::detail::cartesian_winding_base::check_segment(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,counter & state,bool & eq1,bool & eq2)
```

AST · строки 140–152

```
146 Если (check_touch(point, seg1, seg2, state, eq1, eq2))
148   Возвращает 0
151 Возвращает calculate_count(point, seg1, seg2, eq1, eq2)
```

<a id="sym-1656253"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::check_touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 155 · function

```
bool boost::geometry::strategy::within::detail::cartesian_winding_base::check_touch(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,counter & state,bool & eq1,bool & eq2)
```

AST · строки 155–184

```
161 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
163 Объявляет — calc_t const px = get<0>(point);
164 Объявляет — calc_t const s1x = get<0>(seg1);
165 Объявляет — calc_t const s2x = get<0>(seg2);
167 Записывает в eq1 значение math::equals(s1x, px)
168 Записывает в eq2 значение math::equals(s2x, px)
172 Если (eq1 && eq2)
174   Объявляет — calc_t const py = get<1>(point);
175   Объявляет — calc_t const s1y = get<1>(seg1);
176   Объявляет — calc_t const s2y = get<1>(seg2);
177   Если ((s1y <= py && s2y >= py) || (s2y <= py && s1y >= py))
179     Записывает в state.m_touches значение true
181   Возвращает true
183 Возвращает false
```

<a id="sym-1656254"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::calculate_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 187 · function

```
int boost::geometry::strategy::within::detail::cartesian_winding_base::calculate_count(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,bool eq1,bool eq2)
```

AST · строки 187–203

```
192 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
194 Объявляет — calc_t const p = get<0>(point);
195 Объявляет — calc_t const s1 = get<0>(seg1);
196 Объявляет — calc_t const s2 = get<0>(seg2);
198 Возвращает eq1 ? (s2 > p ? 1 : -1) // Point on level s1, E/W depending on s2 : eq2 ? (s1 > p ? -1 : 1) // idem : s1 < p && s2 > p ? 2 // Point between s1 -> s2 --> E : s2 < p && s1 > p ? -2 // Point between s2 -> s1 --> W : 0
```

<a id="sym-1656255"></a>

## boost::geometry::strategy::within::detail::cartesian_winding_base::side_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_in_poly_winding.hpp, строка 206 · function

```
int boost::geometry::strategy::within::detail::cartesian_winding_base::side_equal(Point const & point,PointOfSegment const & se,int count)
```

AST · строки 206–217

```
211 Возвращает math::equals(get<1>(point), get<1>(se)) ? 0 : get<1>(point) < get<1>(se) ? // assuming count is equal to 1 or -1 -count : // ( count > 0 ? -1 : 1) : count
```

<a id="sym-1656256"></a>

## boost::geometry::strategy::point_order::cartesian::get_area_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/point_order.hpp, строка 33 · function

```
strategy::area::cartesian<CalculationType> boost::geometry::strategy::point_order::cartesian::get_area_strategy()
```

AST · строки 33–36

```
35 Возвращает strategy::area::cartesian<CalculationType>()
```

<a id="sym-1656257"></a>

## boost::geometry::strategy::side::side_rounded_input::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/side_rounded_input.hpp, строка 39 · function

```
int boost::geometry::strategy::side::side_rounded_input::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 39–58

```
41 Операция — using coor_t = typename select_calculation_type_alt<CalculationType, P1, P2, P>::type;
43 Объявляет — coor_t const p1_x = geometry::get<0>(p1);
44 Объявляет — coor_t const p1_y = geometry::get<1>(p1);
45 Объявляет — coor_t const p2_x = geometry::get<0>(p2);
46 Объявляет — coor_t const p2_y = geometry::get<1>(p2);
47 Объявляет — coor_t const p_x = geometry::get<0>(p);
48 Объявляет — coor_t const p_y = geometry::get<1>(p);
50 Объявляет — static coor_t const eps = std::numeric_limits<coor_t>::epsilon() / 2;
51 Объявляет — coor_t const det = (p1_x - p_x) * (p2_y - p_y) - (p1_y - p_y) * (p2_x - p_x);
52 Объявляет — coor_t const err_bound = (Coeff1 * eps + Coeff2 * eps * eps) * ( (geometry::math::abs(p1_x) + geometry::math::abs(p_x)) * (geometry::math::abs(p2_y) + geometry::math::abs(p_y)) + (geometry::math::abs(p2_x) + geometry::math::abs(p_x)) * (geometry::math::abs(p1_y) + geometry::math::abs(p_y)));
57 Возвращает (det > err_bound) - (det < -err_bound)
```

<a id="sym-1656258"></a>

## boost::geometry::strategy::buffer::turn_in_ring_winding::counter::is_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/turn_in_ring_winding.hpp, строка 81 · function

```
bool boost::geometry::strategy::buffer::turn_in_ring_winding::counter::is_inside() const
```

AST · строки 81–84

```
83 Возвращает count < 0 || count_on_origin > 0
```

<a id="sym-1656259"></a>

## boost::geometry::strategy::buffer::turn_in_ring_winding::counter::is_on_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/turn_in_ring_winding.hpp, строка 86 · function

```
bool boost::geometry::strategy::buffer::turn_in_ring_winding::counter::is_on_boundary() const
```

AST · строки 86–92

```
88 Возвращает count_on_origin == 0 && (count_on_offsetted > 0 || (count_on_edge > 0 && edge_min_fraction < 1.0e-3) )
```

<a id="sym-1656260"></a>

## boost::geometry::strategy::buffer::turn_in_ring_winding::is_in_vertical_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/turn_in_ring_winding.hpp, строка 99 · function

```
bool boost::geometry::strategy::buffer::turn_in_ring_winding::is_in_vertical_range(Point const & point,PointOfSegment const & s1,PointOfSegment const & s2)
```

AST · строки 99–108

```
103 Объявляет — CalculationType const py = get<1>(point);
104 Объявляет — CalculationType const s1y = get<1>(s1);
105 Объявляет — CalculationType const s2y = get<1>(s2);
107 Возвращает s1y < s2y ? (py >= s1y && py <= s2y) : (py >= s2y && py <= s1y)
```

<a id="sym-1656261"></a>

## boost::geometry::strategy::buffer::turn_in_ring_winding::apply_on_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/turn_in_ring_winding.hpp, строка 111 · function

```
void boost::geometry::strategy::buffer::turn_in_ring_winding::apply_on_boundary(Point const & point,PointOfSegment const & s1,PointOfSegment const & s2,place_on_ring_type place_on_ring,counter & the_state)
```

AST · строки 111–149

```
117 Если (place_on_ring == place_on_ring_offsetted)
119   Операция — the_state.count_on_offsetted++
121 Иначе
121   Если (place_on_ring == place_on_ring_to_offsetted || place_on_ring == place_on_ring_from_offsetted)
124     Операция — the_state.count_on_edge++
126     Объявляет — auto const line1 = detail::make::make_perpendicular_line<CalculationType>(s1, s2, s1);
127     Объявляет — auto const line2 = detail::make::make_perpendicular_line<CalculationType>(s2, s1, s2);
129     Объявляет — auto const value1 = arithmetic::side_value(line1, point);
130     Объявляет — auto const value2 = arithmetic::side_value(line2, point);
131     Если (value1 >= 0 && value2 >= 0)
133       Объявляет — auto const length_value = value1 + value2;
134       Если (length_value > 0)
137         Объявляет — auto const fraction = (place_on_ring == place_on_ring_to_offsetted ? value2 : value1) / length_value;
138         Если (fraction < the_state.edge_min_fraction)
140           Записывает в the_state.edge_min_fraction значение fraction
145   Иначе
147     Операция — the_state.count_on_origin++
```

<a id="sym-1656262"></a>

## boost::geometry::strategy::buffer::turn_in_ring_winding::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/cartesian/turn_in_ring_winding.hpp, строка 152 · function

```
bool boost::geometry::strategy::buffer::turn_in_ring_winding::apply(Point const & point,PointOfSegment const & s1,PointOfSegment const & s2,place_on_ring_type place_on_ring,bool is_convex,counter & the_state)
```

AST · строки 152–205

```
159 Объявляет — int const side = strategy::side::side_rounded_input<CalculationType>::apply(s1, s2, point);
161 Если (is_convex && side > 0)
165   Записывает в the_state.count значение 1
166   Возвращает false
169 Объявляет — CalculationType const px = get<0>(point);
170 Объявляет — CalculationType const s1x = get<0>(s1);
171 Объявляет — CalculationType const s2x = get<0>(s2);
173 Объявляет — bool const in_horizontal_range = s1x < s2x ? (px >= s1x && px <= s2x) : (px >= s2x && px <= s1x);
175 Объявляет — bool const vertical = s1x == s2x;
177 Если (in_horizontal_range || (vertical && is_in_vertical_range(point, s1, s2)))
179   Если (side == 0)
181     Вызывает apply_on_boundary(point, s1, s2, place_on_ring, the_state)
185 Если (in_horizontal_range)
187   Объявляет — auto const on_boundary = the_state.count_on_offsetted + the_state.count_on_edge + the_state.count_on_origin;
188   Если (on_boundary == 0)
193     Объявляет — bool const eq1 = s1x == px;
194     Объявляет — bool const eq2 = s2x == px;
198     Объявляет — int const multiplier = eq1 || eq2 ? 1 : 2;
200     Обновляет the_state.count операцией += с side * multiplier
204 Возвращает true
```

<a id="sym-1656263"></a>

## boost::geometry::strategies::centroid::detail::cartesian::centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 40 · function

```
auto boost::geometry::strategies::centroid::detail::cartesian::centroid(Geometry const &,std::enable_if_t<util::is_pointlike<Geometry>::value> * =nullptr)
```

AST · строки 40–47

```
46 Возвращает strategy::centroid::average<>()
```

<a id="sym-1656264"></a>

## boost::geometry::strategies::centroid::detail::cartesian::centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 50 · function

```
auto boost::geometry::strategies::centroid::detail::cartesian::centroid(Geometry const &,std::enable_if_t<util::is_polylinear<Geometry>::value> * =nullptr)
```

AST · строки 50–57

```
56 Возвращает strategy::centroid::weighted_length<void, void, CalculationType>()
```

<a id="sym-1656265"></a>

## boost::geometry::strategies::centroid::detail::cartesian::centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 60 · function

```
auto boost::geometry::strategies::centroid::detail::cartesian::centroid(Geometry const &,std::enable_if_t<util::is_polygonal<Geometry>::value> * =nullptr)
```

AST · строки 60–69

```
68 Возвращает strategy::centroid::bashein_detmer<void, void, CalculationType>()
```

<a id="sym-1656266"></a>

## boost::geometry::strategies::centroid::detail::cartesian::centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 73 · function

```
auto boost::geometry::strategies::centroid::detail::cartesian::centroid(Geometry const &,Point const &,std::enable_if_t<util::is_segment<Geometry>::value||util::is_box<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::centroid::not_applicable_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–81

```
80 Возвращает strategy::centroid::not_applicable_strategy()
```

<a id="sym-1656267"></a>

## boost::geometry::strategies::centroid::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 109 · function

```
auto boost::geometry::strategies::centroid::services::strategy_converter::get(strategy::centroid::average<PC,PG> const &)
```

AST · строки 109–112

```
111 Возвращает strategies::centroid::cartesian<>()
```

<a id="sym-1656268"></a>

## boost::geometry::strategies::centroid::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 118 · function

```
auto boost::geometry::strategies::centroid::services::strategy_converter::get(strategy::centroid::weighted_length<PC,PG> const &)
```

AST · строки 118–121

```
120 Возвращает strategies::centroid::cartesian<>()
```

<a id="sym-1656269"></a>

## boost::geometry::strategies::centroid::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/cartesian.hpp, строка 127 · function

```
auto boost::geometry::strategies::centroid::services::strategy_converter::get(strategy::centroid::bashein_detmer<PC,PG,CT> const &)
```

AST · строки 127–130

```
129 Возвращает strategies::centroid::cartesian<CT>()
```

<a id="sym-1656270"></a>

## boost::geometry::strategies::centroid::detail::geographic::centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/geographic.hpp, строка 36 · function

```
auto boost::geometry::strategies::centroid::detail::geographic::centroid(Geometry const &,Point const &,std::enable_if_t<util::is_segment<Geometry>::value||util::is_box<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::centroid::not_applicable_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–44

```
43 Возвращает strategy::centroid::not_applicable_strategy()
```

<a id="sym-1656271"></a>

## boost::geometry::strategies::centroid::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/geographic.hpp, строка 65 · prototype

```
boost::geometry::strategies::centroid::geographic::geographic()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656272"></a>

## boost::geometry::strategies::centroid::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/geographic.hpp, строка 67 · function

```
boost::geometry::strategies::centroid::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 67–69

```
68 Инициализирует — : base_t(spheroid)
69 Пустое тело функции.
```

<a id="sym-1656273"></a>

## boost::geometry::strategies::centroid::detail::spherical::centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/spherical.hpp, строка 36 · function

```
auto boost::geometry::strategies::centroid::detail::spherical::centroid(Geometry const &,Point const &,std::enable_if_t<util::is_segment<Geometry>::value||util::is_box<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::centroid::not_applicable_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–44

```
43 Возвращает strategy::centroid::not_applicable_strategy()
```

<a id="sym-1656274"></a>

## boost::geometry::strategies::centroid::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/centroid/spherical.hpp, строка 58 · prototype

```
boost::geometry::strategies::centroid::spherical::spherical()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656275"></a>

## boost::geometry::strategies::closest_points::cartesian::closest_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/cartesian.hpp, строка 45 · function

```
auto boost::geometry::strategies::closest_points::cartesian::closest_points(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 45–49

```
48 Возвращает strategy::closest_points::projected_point<CalculationType>()
```

<a id="sym-1656276"></a>

## boost::geometry::strategies::closest_points::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/geographic.hpp, строка 43 · prototype

```
boost::geometry::strategies::closest_points::geographic::geographic()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656277"></a>

## boost::geometry::strategies::closest_points::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/geographic.hpp, строка 45 · function

```
boost::geometry::strategies::closest_points::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 45–47

```
46 Инициализирует — : base_t(spheroid)
47 Пустое тело функции.
```

<a id="sym-1656278"></a>

## boost::geometry::strategies::closest_points::geographic::closest_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/geographic.hpp, строка 50 · function

```
auto boost::geometry::strategies::closest_points::geographic::closest_points(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 50–59

```
53 Возвращает strategy::closest_points::geographic_cross_track < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656279"></a>

## boost::geometry::strategies::closest_points::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/spherical.hpp, строка 41 · prototype

```
boost::geometry::strategies::closest_points::spherical::spherical()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656280"></a>

## boost::geometry::strategies::closest_points::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/spherical.hpp, строка 44 · function

```
boost::geometry::strategies::closest_points::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 44–46

```
45 Инициализирует — : base_t(radius_or_sphere)
46 Пустое тело функции.
```

<a id="sym-1656281"></a>

## boost::geometry::strategies::closest_points::spherical::closest_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/closest_points/spherical.hpp, строка 49 · function

```
auto boost::geometry::strategies::closest_points::spherical::closest_points(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 49–53

```
52 Возвращает strategy::closest_points::cross_track<CalculationType>(base_t::radius())
```

<a id="sym-1656282"></a>

## boost::geometry::strategy::compare::less::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 49 · function

```
bool boost::geometry::strategy::compare::less::apply(T1 const & l,T2 const & r)
```

Результат определяет оператор < для левого операнда l и правого операнда r.

AST · строки 49–52

```
51 Возвращает l < r
```

<a id="sym-1656283"></a>

## boost::geometry::strategy::compare::greater::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 58 · function

```
bool boost::geometry::strategy::compare::greater::apply(T1 const & l,T2 const & r)
```

Результат определяет оператор > для левого операнда l и правого операнда r.

AST · строки 58–61

```
60 Возвращает l > r
```

<a id="sym-1656284"></a>

## boost::geometry::strategy::compare::equal_to::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 67 · function

```
bool boost::geometry::strategy::compare::equal_to::apply(T1 const &,T2 const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-1656285"></a>

## boost::geometry::strategy::compare::equals_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 76 · function

```
bool boost::geometry::strategy::compare::equals_epsilon::apply(T1 const & l,T2 const & r)
```

Возвращает результат math::equals с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает math::equals(l, r)
```

<a id="sym-1656286"></a>

## boost::geometry::strategy::compare::equals_exact::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 85 · function

```
bool boost::geometry::strategy::compare::equals_exact::apply(T1 const & l,T2 const & r)
```

Результат определяет оператор == для левого операнда l и правого операнда r.

AST · строки 85–88

```
87 Возвращает l == r
```

<a id="sym-1656287"></a>

## boost::geometry::strategy::compare::detail::compare_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 107 · function

```
bool boost::geometry::strategy::compare::detail::compare_loop::apply(Point1 const & left,Point2 const & right)
```

AST · строки 107–125

```
109 Объявляет — auto const& cleft = geometry::get<Dimension>(left);
110 Объявляет — auto const& cright = geometry::get<Dimension>(right);
112 Если (EqualsPolicy::apply(cleft, cright))
114   Возвращает compare_loop < ComparePolicy, EqualsPolicy, Dimension + 1, DimensionCount >::apply(left, right)
121 Иначе
123   Возвращает ComparePolicy::apply(cleft, cright)
```

<a id="sym-1656288"></a>

## boost::geometry::strategy::compare::detail::compare_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 137 · function

```
bool boost::geometry::strategy::compare::detail::compare_loop::apply(Point1 const &,Point2 const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–142

```
141 Возвращает false
```

<a id="sym-1656289"></a>

## boost::geometry::strategy::compare::detail::compare_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 153 · function

```
bool boost::geometry::strategy::compare::detail::compare_loop::apply(Point1 const &,Point2 const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–158

```
157 Возвращает true
```

<a id="sym-1656290"></a>

## boost::geometry::strategy::compare::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 174 · function

```
bool boost::geometry::strategy::compare::cartesian::apply(Point1 const & left,Point2 const & right)
```

AST · строки 174–180

```
176 Возвращает compare::detail::compare_loop < ComparePolicy, EqualsPolicy, Dimension, Dimension + 1 >::apply(left, right)
```

<a id="sym-1656291"></a>

## boost::geometry::strategy::compare::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/compare.hpp, строка 192 · function

```
bool boost::geometry::strategy::compare::cartesian::apply(Point1 const & left,Point2 const & right)
```

AST · строки 192–202

```
194 Возвращает compare::detail::compare_loop < ComparePolicy, EqualsPolicy, 0, ((std::min)(geometry::dimension<Point1>::value, geometry::dimension<Point2>::value)) >::apply(left, right)
```

<a id="sym-1656292"></a>

## boost::geometry::concepts::AreaStrategy::check_methods::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/area_concept.hpp, строка 50 · function

```
void boost::geometry::concepts::AreaStrategy::check_methods::apply()
```

AST · строки 50–63

```
52 Объявляет — Strategy const* str = 0;
53 Объявляет — state_type *st = 0;
56 Объявляет — geometry::point_type_t<Geometry> const* sp = 0;
57 Вызывает str->apply(*sp, *sp, *st)
60 Объявляет — return_type r = str->result(*st);
62 Вызывает boost::ignore_unused(r, str)
```

<a id="sym-1656293"></a>

## boost::geometry::concepts::AreaStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/area_concept.hpp, строка 67 · function

```
boost::geometry::concepts::AreaStrategy::BOOST_CONCEPT_USAGE(AreaStrategy)
```

Передаёт управление check_methods::apply без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает check_methods::apply()
```

<a id="sym-1656294"></a>

## boost::geometry::concepts::CentroidStrategy::check_methods::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/centroid_concept.hpp, строка 46 · function

```
void boost::geometry::concepts::CentroidStrategy::check_methods::apply()
```

AST · строки 46–62

```
48 Объявляет — Strategy *str = 0;
49 Объявляет — state_type *st = 0;
53 Объявляет — spoint_type const* sp = 0;
54 Вызывает str->apply(*sp, *sp, *st)
58 Объявляет — point_type *c = 0;
59 Объявляет — bool r = str->result(*st, *c);
61 Вызывает boost::ignore_unused(str, r)
```

<a id="sym-1656295"></a>

## boost::geometry::concepts::CentroidStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/centroid_concept.hpp, строка 66 · function

```
boost::geometry::concepts::CentroidStrategy::BOOST_CONCEPT_USAGE(CentroidStrategy)
```

Передаёт управление check_methods::apply без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает check_methods::apply()
```

<a id="sym-1656296"></a>

## boost::geometry::concepts::ConvexHullStrategy::check_methods::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/convex_hull_concept.hpp, строка 52 · function

```
void boost::geometry::concepts::ConvexHullStrategy::check_methods::apply()
```

AST · строки 52–65

```
54 Объявляет — Strategy const* str = 0;
56 Объявляет — state_type* st = 0;
57 Объявляет — geometry_type* sp = 0;
58 Объявляет — std::vector<point_type> *v = 0;
61 Вызывает str->apply(*sp, *st)
64 Вызывает str->result(*st, std::back_inserter(*v), true, true)
```

<a id="sym-1656297"></a>

## boost::geometry::concepts::ConvexHullStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/convex_hull_concept.hpp, строка 69 · function

```
boost::geometry::concepts::ConvexHullStrategy::BOOST_CONCEPT_USAGE(ConvexHullStrategy)
```

Передаёт управление check_methods::apply без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает check_methods::apply()
```

<a id="sym-1656298"></a>

## boost::geometry::concepts::PointDistanceStrategy::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/distance_concept.hpp, строка 59 · function

```
void boost::geometry::concepts::PointDistanceStrategy::checker::apply(ApplyMethod)
```

AST · строки 59–121

```
62 Операция — typedef typename parameter_type_of < ApplyMethod, 0 >::type ptype1;
67 Операция — typedef typename parameter_type_of < ApplyMethod, 1 >::type ptype2;
73 Операция — typedef typename strategy::distance::services::return_type < Strategy, ptype1, ptype2 >::type rtype;
79 Операция — typedef typename strategy::distance::services::comparable_type < Strategy >::type ctype;
85 Операция — typedef typename strategy::distance::services::tag < Strategy >::type tag;
90 Объявляет — static const bool is_correct_strategy_tag = std::is_same<tag, strategy_tag_distance_point_point>::value || std::is_same<tag, strategy_tag_distance_point_box>::value || std::is_same<tag, strategy_tag_distance_box_box>::value;
95 Вызывает BOOST_GEOMETRY_STATIC_ASSERT( is_correct_strategy_tag, "Incorrect Strategy tag.", Strategy, tag)
101 Объявляет — Strategy* str = 0;
102 Объявляет — ptype1 *p1 = 0;
103 Объявляет — ptype2 *p2 = 0;
104 Объявляет — rtype r = str->apply(*p1, *p2);
107 Объявляет — ctype c = strategy::distance::services::get_comparable < Strategy >::apply(*str);
113 Записывает в r значение strategy::distance::services::result_from_distance < Strategy, ptype1, ptype2 >::apply(*str, 1.0)
119 Вызывает boost::ignore_unused<tag>()
120 Вызывает boost::ignore_unused(str, c, r)
```

<a id="sym-1656299"></a>

## boost::geometry::concepts::PointDistanceStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/distance_concept.hpp, строка 127 · function

```
boost::geometry::concepts::PointDistanceStrategy::BOOST_CONCEPT_USAGE(PointDistanceStrategy)
```

Передаёт управление checker::apply с аргументами &Strategy::template apply<Point1, Point2>. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает checker::apply(&Strategy::template apply<Point1, Point2>)
```

<a id="sym-1656300"></a>

## boost::geometry::concepts::PointSegmentDistanceStrategy::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/distance_concept.hpp, строка 148 · function

```
void boost::geometry::concepts::PointSegmentDistanceStrategy::checker::apply(ApplyMethod)
```

AST · строки 148–200

```
151 Операция — typedef typename parameter_type_of < ApplyMethod, 0 >::type ptype;
156 Операция — typedef typename parameter_type_of < ApplyMethod, 1 >::type sptype;
161 Операция — namespace services = strategy::distance::services;
163 Операция — typedef typename services::tag<Strategy>::type tag;
165 Вызывает BOOST_GEOMETRY_STATIC_ASSERT( (std::is_same < tag, strategy_tag_distance_point_segment >::value), "Incorrect Strategy tag.", Strategy, tag)
174 Операция — typedef typename services::return_type < Strategy, ptype, sptype >::type rtype;
180 Операция — typedef typename services::comparable_type<Strategy>::type ctype;
183 Объявляет — Strategy *str = 0;
184 Объявляет — ptype *p = 0;
185 Объявляет — sptype *sp1 = 0;
186 Объявляет — sptype *sp2 = 0;
188 Объявляет — rtype r = str->apply(*p, *sp1, *sp2);
191 Объявляет — ctype cstrategy = services::get_comparable<Strategy>::apply(*str);
194 Записывает в r значение services::result_from_distance < Strategy, ptype, sptype >::apply(*str, rtype(1.0))
199 Вызывает boost::ignore_unused(str, r, cstrategy)
```

<a id="sym-1656301"></a>

## boost::geometry::concepts::PointSegmentDistanceStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/distance_concept.hpp, строка 204 · function

```
boost::geometry::concepts::PointSegmentDistanceStrategy::BOOST_CONCEPT_USAGE(PointSegmentDistanceStrategy)
```

Передаёт управление checker::apply с аргументами &Strategy::template apply<Point, PointOfSegment>. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает checker::apply(&Strategy::template apply<Point, PointOfSegment>)
```

<a id="sym-1656302"></a>

## boost::geometry::concepts::SegmentIntersectStrategy::check_methods::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/segment_intersect_concept.hpp, строка 49 · function

```
void boost::geometry::concepts::SegmentIntersectStrategy::check_methods::apply()
```

AST · строки 49–62

```
51 Объявляет — Strategy const* str;
53 Объявляет — return_type* rt;
55 Объявляет — segment_type1 const* s1;
56 Объявляет — segment_type2 const* s2;
60 Записывает в *rt значение str->apply(*s1, *s2)
```

<a id="sym-1656303"></a>

## boost::geometry::concepts::SegmentIntersectStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/segment_intersect_concept.hpp, строка 67 · function

```
boost::geometry::concepts::SegmentIntersectStrategy::BOOST_CONCEPT_USAGE(SegmentIntersectStrategy)
```

Передаёт управление check_methods::apply без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает check_methods::apply()
```

<a id="sym-1656304"></a>

## boost::geometry::concepts::SimplifyStrategy::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/simplify_concept.hpp, строка 54 · function

```
void boost::geometry::concepts::SimplifyStrategy::checker::apply(ApplyMethod)
```

AST · строки 54–86

```
56 Операция — namespace ft = boost::function_types;
57 Операция — typedef typename ft::parameter_types < ApplyMethod >::type parameter_types;
62 Операция — typedef std::conditional_t < ft::is_member_function_pointer<ApplyMethod>::value, std::integral_constant<int, 1>, std::integral_constant<int, 0> > base_index;
69 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::PointSegmentDistanceStrategy<ds_type, Point, Point>) )
74 Объявляет — Strategy *str = 0;
75 Объявляет — std::vector<Point> const* v1 = 0;
76 Объявляет — std::vector<Point> * v2 = 0;
82 Вызывает str->apply(*v1, std::back_inserter(*v2), 1.0)
84 Вызывает boost::ignore_unused<parameter_types, base_index>()
85 Вызывает boost::ignore_unused(str)
```

<a id="sym-1656305"></a>

## boost::geometry::concepts::SimplifyStrategy::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/simplify_concept.hpp, строка 90 · function

```
boost::geometry::concepts::SimplifyStrategy::BOOST_CONCEPT_USAGE(SimplifyStrategy)
```

Передаёт управление checker::apply с аргументами &ds_type::template apply<Point, Point>. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает checker::apply(&ds_type::template apply<Point, Point>)
```

<a id="sym-1656306"></a>

## boost::geometry::concepts::WithinStrategyPolygonal::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 110 · function

```
void boost::geometry::concepts::WithinStrategyPolygonal::checker::apply(ApplyMethod,ResultMethod)
```

AST с фрагментами · строки 110–163

```
112 Операция — typedef typename parameter_type_of < ApplyMethod, 0 >::type point_type;
116 Операция — typedef typename parameter_type_of < ApplyMethod, 1 >::type segment_point_type;
122 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstPoint<point_type>) )
127 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstPoint<segment_point_type>) )
133 Вызывает BOOST_GEOMETRY_STATIC_ASSERT ( (std::is_same < bool, typename boost::function_types::result_type<ApplyMethod>::type >::value), "Wrong return type of apply().", bool, ApplyMethod )
142 Вызывает BOOST_GEOMETRY_STATIC_ASSERT ( (std::is_same < int, typename boost::function_types::result_type<ResultMethod>::type >::value), "Wrong return type of result().", int, ResultMethod )
154 Объявляет — strategy_type const* str = 0;
155 Объявляет — state_type* st = 0;
156 Объявляет — point_type const* p = 0;
157 Объявляет — segment_point_type const* sp = 0;
159 Объявляет — bool b = str->apply(*p, *sp, *sp, *st);
160 Объявляет — int r = str->result(*st);
162 Вызывает boost::ignore_unused(r, b, str)
```

<a id="sym-1656307"></a>

## boost::geometry::concepts::WithinStrategyPolygonal::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 168 · function

```
boost::geometry::concepts::WithinStrategyPolygonal::BOOST_CONCEPT_USAGE(WithinStrategyPolygonal)
```

Передаёт управление checker::apply с аргументами &strategy_type::template apply<Point, point_of_segment>, &strategy_type::result. Сам вызов записан как отдельная инструкция.

AST · строки 168–172

```
170 Вызывает checker::apply(&strategy_type::template apply<Point, point_of_segment>, &strategy_type::result)
```

<a id="sym-1656308"></a>

## boost::geometry::concepts::WithinStrategyPointBox::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 190 · function

```
void boost::geometry::concepts::WithinStrategyPointBox::checker::apply(ApplyMethod)
```

AST с фрагментами · строки 190–233

```
192 Операция — typedef typename parameter_type_of < ApplyMethod, 0 >::type point_type;
196 Операция — typedef typename parameter_type_of < ApplyMethod, 1 >::type box_type;
202 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstPoint<point_type>) )
207 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstBox<box_type>) )
213 Вызывает BOOST_GEOMETRY_STATIC_ASSERT ( (std::is_same < bool, typename boost::function_types::result_type<ApplyMethod>::type >::value), "Wrong return type of apply().", bool, ApplyMethod )
226 Объявляет — strategy_type const* str = 0;
227 Объявляет — point_type const* p = 0;
228 Объявляет — box_type const* bx = 0;
230 Объявляет — bool b = str->apply(*p, *bx);
232 Вызывает boost::ignore_unused(b, str)
```

<a id="sym-1656309"></a>

## boost::geometry::concepts::WithinStrategyPointBox::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 238 · function

```
boost::geometry::concepts::WithinStrategyPointBox::BOOST_CONCEPT_USAGE(WithinStrategyPointBox)
```

Передаёт управление checker::apply с аргументами &strategy_type::template apply<Point, Box>. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает checker::apply(&strategy_type::template apply<Point, Box>)
```

<a id="sym-1656310"></a>

## boost::geometry::concepts::WithinStrategyBoxBox::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 259 · function

```
void boost::geometry::concepts::WithinStrategyBoxBox::checker::apply(ApplyMethod const &)
```

AST с фрагментами · строки 259–302

```
261 Операция — typedef typename parameter_type_of < ApplyMethod, 0 >::type box_type1;
265 Операция — typedef typename parameter_type_of < ApplyMethod, 1 >::type box_type2;
271 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstBox<box_type1>) )
276 Вызывает BOOST_CONCEPT_ASSERT ( (concepts::ConstBox<box_type2>) )
282 Вызывает BOOST_GEOMETRY_STATIC_ASSERT ( (std::is_same < bool, typename boost::function_types::result_type<ApplyMethod>::type >::value), "Wrong return type of apply().", bool, ApplyMethod )
295 Объявляет — strategy_type const* str = 0;
296 Объявляет — box_type1 const* b1 = 0;
297 Объявляет — box_type2 const* b2 = 0;
299 Объявляет — bool b = str->apply(*b1, *b2);
301 Вызывает boost::ignore_unused(b, str)
```

<a id="sym-1656311"></a>

## boost::geometry::concepts::WithinStrategyBoxBox::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 307 · function

```
boost::geometry::concepts::WithinStrategyBoxBox::BOOST_CONCEPT_USAGE(WithinStrategyBoxBox)
```

Передаёт управление checker::apply с аргументами &strategy_type::template apply<Box1, Box2>. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает checker::apply(&strategy_type::template apply<Box1, Box2>)
```

<a id="sym-1656312"></a>

## boost::geometry::concepts::within::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/concepts/within_concept.hpp, строка 366 · function

```
void boost::geometry::concepts::within::check()
```

AST · строки 366–378

```
368 Объявляет — dispatch::check_within < Geometry1, Geometry2, tag_t<Geometry1>, tag_t<Geometry2>, tag_cast_t<tag_t<Geometry2>, areal_tag>, Strategy > c;
377 Вызывает boost::ignore_unused(c)
```

<a id="sym-1656313"></a>

## boost::geometry::strategies::convex_hull::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/cartesian.hpp, строка 36 · function

```
auto boost::geometry::strategies::convex_hull::cartesian::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::cartesian_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–44

```
43 Возвращает strategy::within::cartesian_point_point()
```

<a id="sym-1656314"></a>

## boost::geometry::strategies::convex_hull::cartesian::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/cartesian.hpp, строка 46 · function

```
auto boost::geometry::strategies::convex_hull::cartesian::side()
```

AST · строки 46–51

```
48 Операция — using side_strategy_type = strategy::side::side_robust<CalculationType, strategy::side::fp_equals_policy>;
50 Возвращает side_strategy_type()
```

<a id="sym-1656315"></a>

## boost::geometry::strategies::convex_hull::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/geographic.hpp, строка 41 · prototype

```
boost::geometry::strategies::convex_hull::geographic::geographic()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656316"></a>

## boost::geometry::strategies::convex_hull::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/geographic.hpp, строка 43 · function

```
boost::geometry::strategies::convex_hull::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 43–45

```
44 Инициализирует — : base_t(spheroid)
45 Пустое тело функции.
```

<a id="sym-1656317"></a>

## boost::geometry::strategies::convex_hull::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/geographic.hpp, строка 48 · function

```
auto boost::geometry::strategies::convex_hull::geographic::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–56

```
55 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656318"></a>

## boost::geometry::strategies::convex_hull::geographic::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/geographic.hpp, строка 58 · function

```
auto boost::geometry::strategies::convex_hull::geographic::side() const
```

AST · строки 58–66

```
60 Возвращает strategy::side::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656319"></a>

## boost::geometry::strategies::convex_hull::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/spherical.hpp, строка 35 · function

```
auto boost::geometry::strategies::convex_hull::spherical::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–43

```
42 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656320"></a>

## boost::geometry::strategies::convex_hull::spherical::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/convex_hull/spherical.hpp, строка 45 · function

```
auto boost::geometry::strategies::convex_hull::spherical::side()
```

AST · строки 45–48

```
47 Возвращает strategy::side::spherical_side_formula<CalculationType>()
```

<a id="sym-1656321"></a>

## boost::geometry::strategies::densify::cartesian::densify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/cartesian.hpp, строка 33 · function

```
auto boost::geometry::strategies::densify::cartesian::densify(Geometry const &)
```

AST · строки 33–36

```
35 Возвращает strategy::densify::cartesian<CalculationType>()
```

<a id="sym-1656322"></a>

## boost::geometry::strategies::densify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/cartesian.hpp, строка 53 · function

```
auto boost::geometry::strategies::densify::services::strategy_converter::get(strategy::densify::cartesian<CT> const &)
```

AST · строки 53–56

```
55 Возвращает strategies::densify::cartesian<CT>()
```

<a id="sym-1656323"></a>

## boost::geometry::strategies::densify::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/geographic.hpp, строка 38 · prototype

```
boost::geometry::strategies::densify::geographic::geographic()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656324"></a>

## boost::geometry::strategies::densify::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/geographic.hpp, строка 40 · function

```
boost::geometry::strategies::densify::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 40–42

```
41 Инициализирует — : base_t(spheroid)
42 Пустое тело функции.
```

<a id="sym-1656325"></a>

## boost::geometry::strategies::densify::geographic::densify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/geographic.hpp, строка 45 · function

```
auto boost::geometry::strategies::densify::geographic::densify(Geometry const &) const
```

AST · строки 45–51

```
47 Возвращает strategy::densify::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656326"></a>

## boost::geometry::strategies::densify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/geographic.hpp, строка 68 · function

```
auto boost::geometry::strategies::densify::services::strategy_converter::get(strategy::densify::geographic<FP,S,CT> const & s)
```

AST · строки 68–71

```
70 Возвращает strategies::densify::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656327"></a>

## boost::geometry::strategies::densify::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/spherical.hpp, строка 37 · prototype

```
boost::geometry::strategies::densify::spherical::spherical()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656328"></a>

## boost::geometry::strategies::densify::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/spherical.hpp, строка 40 · function

```
boost::geometry::strategies::densify::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 40–42

```
41 Инициализирует — : base_t(radius_or_sphere)
42 Пустое тело функции.
```

<a id="sym-1656329"></a>

## boost::geometry::strategies::densify::spherical::densify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/spherical.hpp, строка 45 · function

```
auto boost::geometry::strategies::densify::spherical::densify(Geometry const &) const
```

AST · строки 45–51

```
47 Возвращает strategy::densify::spherical < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656330"></a>

## boost::geometry::strategies::densify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/densify/spherical.hpp, строка 68 · function

```
auto boost::geometry::strategies::densify::services::strategy_converter::get(strategy::densify::spherical<R,CT> const & s)
```

AST · строки 68–71

```
70 Возвращает strategies::densify::spherical<R, CT>(s.radius())
```

<a id="sym-1656331"></a>

## boost::geometry::strategies::detail::spherical_base::spherical_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 65 · function

```
boost::geometry::strategies::detail::spherical_base::spherical_base()
```

AST · строки 65–67

```
66 Инициализирует — : m_radius(1.0)
67 Пустое тело функции.
```

<a id="sym-1656332"></a>

## boost::geometry::strategies::detail::spherical_base::spherical_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 70 · function

```
boost::geometry::strategies::detail::spherical_base::spherical_base(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 70–75

```
71 Инициализирует — : m_radius(strategy_detail::get_radius < RadiusOrSphere >::apply(radius_or_sphere))
75 Пустое тело функции.
```

<a id="sym-1656333"></a>

## boost::geometry::strategies::detail::spherical_base::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 77 · function

```
srs::sphere<radius_type> boost::geometry::strategies::detail::spherical_base::model() const
```

AST · строки 77–80

```
79 Возвращает srs::sphere<radius_type>(m_radius)
```

<a id="sym-1656334"></a>

## boost::geometry::strategies::detail::spherical_base::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 83 · function

```
radius_type const & boost::geometry::strategies::detail::spherical_base::radius() const
```

Границы Ctags · строки 83–86

```
85 Возвращает m_radius
```

<a id="sym-1656335"></a>

## boost::geometry::strategies::detail::spherical_base::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 100 · function

```
srs::sphere<radius_type> boost::geometry::strategies::detail::spherical_base::model() const
```

AST · строки 100–103

```
102 Возвращает srs::sphere<radius_type>(1.0)
```

<a id="sym-1656336"></a>

## boost::geometry::strategies::detail::spherical_base::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 106 · function

```
radius_type boost::geometry::strategies::detail::spherical_base::radius() const
```

AST · строки 106–109

```
108 Возвращает 1.0
```

<a id="sym-1656337"></a>

## boost::geometry::strategies::detail::geographic_base::geographic_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 118 · function

```
boost::geometry::strategies::detail::geographic_base::geographic_base()
```

AST · строки 118–120

```
119 Инициализирует — : m_spheroid()
120 Пустое тело функции.
```

<a id="sym-1656338"></a>

## boost::geometry::strategies::detail::geographic_base::geographic_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 122 · function

```
boost::geometry::strategies::detail::geographic_base::geographic_base(Spheroid const & spheroid)
```

AST · строки 122–124

```
123 Инициализирует — : m_spheroid(spheroid)
124 Пустое тело функции.
```

<a id="sym-1656339"></a>

## boost::geometry::strategies::detail::geographic_base::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/detail.hpp, строка 126 · function

```
Spheroid boost::geometry::strategies::detail::geographic_base::model() const
```

AST · строки 126–129

```
128 Возвращает m_spheroid
```

<a id="sym-1656340"></a>

## boost::geometry::strategies::discrete_distance::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/cartesian.hpp, строка 35 · function

```
auto boost::geometry::strategies::discrete_distance::cartesian::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 35–39

```
38 Возвращает strategy::distance::pythagoras<CalculationType>()
```

<a id="sym-1656341"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/cartesian.hpp, строка 56 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::pythagoras<CT> const &)
```

AST · строки 56–59

```
58 Возвращает strategies::discrete_distance::cartesian<CT>()
```

<a id="sym-1656342"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/cartesian.hpp, строка 65 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::comparable::pythagoras<CT> const &)
```

AST · строки 65–69

```
67 Возвращает strategies::distance::detail::make_comparable( strategies::discrete_distance::cartesian<CT>())
```

<a id="sym-1656343"></a>

## boost::geometry::strategies::discrete_distance::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 44 · prototype

```
boost::geometry::strategies::discrete_distance::geographic::geographic()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656344"></a>

## boost::geometry::strategies::discrete_distance::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 46 · function

```
boost::geometry::strategies::discrete_distance::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 46–48

```
47 Инициализирует — : base_t(spheroid)
48 Пустое тело функции.
```

<a id="sym-1656345"></a>

## boost::geometry::strategies::discrete_distance::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 51 · function

```
auto boost::geometry::strategies::discrete_distance::geographic::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 51–58

```
54 Возвращает strategy::distance::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656346"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 75 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::geographic<FP,S,CT> const & s)
```

AST · строки 75–78

```
77 Возвращает strategies::discrete_distance::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656347"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 84 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::andoyer<S,CT> const & s)
```

AST · строки 84–87

```
86 Возвращает strategies::discrete_distance::geographic<strategy::andoyer, S, CT>(s.model())
```

<a id="sym-1656348"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 93 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::thomas<S,CT> const & s)
```

AST · строки 93–96

```
95 Возвращает strategies::discrete_distance::geographic<strategy::thomas, S, CT>(s.model())
```

<a id="sym-1656349"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/geographic.hpp, строка 102 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::vincenty<S,CT> const & s)
```

AST · строки 102–105

```
104 Возвращает strategies::discrete_distance::geographic<strategy::vincenty, S, CT>(s.model())
```

<a id="sym-1656350"></a>

## boost::geometry::strategies::discrete_distance::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/spherical.hpp, строка 39 · prototype

```
boost::geometry::strategies::discrete_distance::spherical::spherical()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656351"></a>

## boost::geometry::strategies::discrete_distance::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/spherical.hpp, строка 42 · function

```
boost::geometry::strategies::discrete_distance::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 42–44

```
43 Инициализирует — : base_t(radius_or_sphere)
44 Пустое тело функции.
```

<a id="sym-1656352"></a>

## boost::geometry::strategies::discrete_distance::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/spherical.hpp, строка 47 · function

```
auto boost::geometry::strategies::discrete_distance::spherical::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 47–54

```
50 Возвращает strategy::distance::haversine < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656353"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/spherical.hpp, строка 71 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::haversine<R,CT> const & s)
```

AST · строки 71–74

```
73 Возвращает strategies::discrete_distance::spherical<R, CT>(s.radius())
```

<a id="sym-1656354"></a>

## boost::geometry::strategies::discrete_distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/discrete_distance/spherical.hpp, строка 80 · function

```
auto boost::geometry::strategies::discrete_distance::services::strategy_converter::get(strategy::distance::comparable::haversine<R,CT> const & s)
```

AST · строки 80–84

```
82 Возвращает strategies::distance::detail::make_comparable( strategies::discrete_distance::spherical<R, CT>(s.radius()))
```

<a id="sym-1656355"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::custom_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 61 · function

```
boost::geometry::strategies::distance::detail::custom_strategy::custom_strategy(Strategy const & strategy)
```

AST · строки 61–63

```
62 Инициализирует — : m_strategy(strategy)
63 Пустое тело функции.
```

<a id="sym-1656356"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 66 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 66–70

```
69 Возвращает m_strategy
```

<a id="sym-1656357"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 73 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 73–77

```
76 Возвращает strategy::distance::projected_point<void, Strategy>()
```

<a id="sym-1656358"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 80 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_pb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 80–84

```
83 Возвращает strategy::distance::pythagoras_point_box<>()
```

<a id="sym-1656359"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 87 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_sb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 87–91

```
90 Возвращает strategy::distance::cartesian_segment_box<void, Strategy>()
```

<a id="sym-1656360"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 94 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_bb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 94–98

```
97 Возвращает strategy::distance::pythagoras_box_box<>()
```

<a id="sym-1656361"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::custom_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 108 · function

```
boost::geometry::strategies::distance::detail::custom_strategy::custom_strategy(Strategy const & strategy)
```

AST · строки 108–110

```
109 Инициализирует — : m_strategy(strategy)
110 Пустое тело функции.
```

<a id="sym-1656362"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 113 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 113–117

```
116 Возвращает m_strategy
```

<a id="sym-1656363"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 120 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 120–124

```
123 Возвращает strategy::distance::cross_track<void, Strategy>(m_strategy)
```

<a id="sym-1656364"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 127 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_pb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 127–131

```
130 Возвращает strategy::distance::cross_track_point_box<void, Strategy>(m_strategy)
```

<a id="sym-1656365"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 134 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_sb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 134–138

```
137 Возвращает strategy::distance::spherical_segment_box<void, Strategy>(m_strategy)
```

<a id="sym-1656366"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 141 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_bb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 141–145

```
144 Возвращает strategy::distance::cross_track_box_box<void, Strategy>(m_strategy)
```

<a id="sym-1656367"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::custom_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 155 · function

```
boost::geometry::strategies::distance::detail::custom_strategy::custom_strategy(Strategy const & strategy)
```

AST · строки 155–157

```
156 Инициализирует — : m_strategy(strategy)
157 Пустое тело функции.
```

<a id="sym-1656368"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 160 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 160–164

```
163 Возвращает m_strategy
```

<a id="sym-1656369"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 167 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 167–171

```
170 Возвращает strategy::distance::geographic_cross_track<>()
```

<a id="sym-1656370"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 174 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_pb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 174–178

```
177 Возвращает strategy::distance::geographic_cross_track_point_box<>()
```

<a id="sym-1656371"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 181 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_sb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 181–185

```
184 Возвращает strategy::distance::geographic_segment_box<>()
```

<a id="sym-1656372"></a>

## boost::geometry::strategies::distance::detail::custom_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 188 · function

```
auto boost::geometry::strategies::distance::detail::custom_strategy::distance(Geometry1 const &,Geometry2 const &,enable_if_bb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 188–192

```
191 Возвращает strategy::distance::geographic_cross_track_box_box<>()
```

<a id="sym-1656373"></a>

## boost::geometry::strategies::distance::services::custom_strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 207 · function

```
auto boost::geometry::strategies::distance::services::custom_strategy_converter::get(Strategy const & strategy)
```

AST · строки 207–210

```
209 Возвращает detail::custom_strategy<Strategy, cartesian_tag>(strategy)
```

<a id="sym-1656374"></a>

## boost::geometry::strategies::distance::services::custom_strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 216 · function

```
auto boost::geometry::strategies::distance::services::custom_strategy_converter::get(Strategy const & strategy)
```

AST · строки 216–219

```
218 Возвращает detail::custom_strategy<Strategy, spherical_tag>(strategy)
```

<a id="sym-1656375"></a>

## boost::geometry::strategies::distance::services::custom_strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/backward_compatibility.hpp, строка 225 · function

```
auto boost::geometry::strategies::distance::services::custom_strategy_converter::get(Strategy const & strategy)
```

AST · строки 225–228

```
227 Возвращает detail::custom_strategy<Strategy, geographic_tag>(strategy)
```

<a id="sym-1656376"></a>

## boost::geometry::strategies::distance::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 44 · function

```
auto boost::geometry::strategies::distance::cartesian::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 44–48

```
47 Возвращает strategy::distance::pythagoras<CalculationType>()
```

<a id="sym-1656377"></a>

## boost::geometry::strategies::distance::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 51 · function

```
auto boost::geometry::strategies::distance::cartesian::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 51–59

```
54 Возвращает strategy::distance::projected_point < CalculationType, strategy::distance::pythagoras<CalculationType> >()
```

<a id="sym-1656378"></a>

## boost::geometry::strategies::distance::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 62 · function

```
auto boost::geometry::strategies::distance::cartesian::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_pb_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 62–66

```
65 Возвращает strategy::distance::pythagoras_point_box<CalculationType>()
```

<a id="sym-1656379"></a>

## boost::geometry::strategies::distance::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 69 · function

```
auto boost::geometry::strategies::distance::cartesian::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_sb_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 69–77

```
72 Возвращает strategy::distance::cartesian_segment_box < CalculationType, strategy::distance::pythagoras<CalculationType> >()
```

<a id="sym-1656380"></a>

## boost::geometry::strategies::distance::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 80 · function

```
auto boost::geometry::strategies::distance::cartesian::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_bb_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 80–84

```
83 Возвращает strategy::distance::pythagoras_box_box<CalculationType>()
```

<a id="sym-1656381"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 102 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(S const &)
```

AST · строки 102–105

```
104 Возвращает strategies::distance::cartesian<CT>()
```

<a id="sym-1656382"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 116 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::pythagoras_point_box<CT> const &)
```

AST · строки 116–119

```
118 Возвращает strategies::distance::cartesian<CT>()
```

<a id="sym-1656383"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 130 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::pythagoras_box_box<CT> const &)
```

AST · строки 130–133

```
132 Возвращает strategies::distance::cartesian<CT>()
```

<a id="sym-1656384"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 141 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(S const &)
```

AST · строки 141–145

```
143 Возвращает strategies::distance::detail::make_comparable( strategies::distance::cartesian<CT>())
```

<a id="sym-1656385"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 151 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::comparable::pythagoras_point_box<CT> const &)
```

AST · строки 151–155

```
153 Возвращает strategies::distance::detail::make_comparable( strategies::distance::cartesian<CT>())
```

<a id="sym-1656386"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/cartesian.hpp, строка 161 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::comparable::pythagoras_box_box<CT> const &)
```

AST · строки 161–165

```
163 Возвращает strategies::distance::detail::make_comparable( strategies::distance::cartesian<CT>())
```

<a id="sym-1656387"></a>

## boost::geometry::strategies::distance::detail::comparable::comparable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/comparable.hpp, строка 34 · prototype

```
boost::geometry::strategies::distance::detail::comparable::comparable()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656388"></a>

## boost::geometry::strategies::distance::detail::comparable::comparable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/comparable.hpp, строка 36 · function

```
boost::geometry::strategies::distance::detail::comparable::comparable(Strategies const & strategies)
```

AST · строки 36–38

```
37 Инициализирует — : Strategies(strategies)
38 Пустое тело функции.
```

<a id="sym-1656389"></a>

## boost::geometry::strategies::distance::detail::comparable::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/comparable.hpp, строка 41 · function

```
auto boost::geometry::strategies::distance::detail::comparable::distance(Geometry1 const & g1,Geometry2 const & g2) const
```

AST · строки 41–47

```
43 Возвращает strategy::distance::services::get_comparable < decltype(Strategies::distance(g1, g2)) >::apply(Strategies::distance(g1, g2))
```

<a id="sym-1656390"></a>

## boost::geometry::strategies::distance::detail::make_comparable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/comparable.hpp, строка 51 · function

```
comparable<Strategies> boost::geometry::strategies::distance::detail::make_comparable(Strategies const & strategies)
```

AST · строки 51–54

```
53 Возвращает comparable<Strategies>(strategies)
```

<a id="sym-1656391"></a>

## boost::geometry::strategies::distance::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 56 · prototype

```
boost::geometry::strategies::distance::geographic::geographic()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656392"></a>

## boost::geometry::strategies::distance::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 58 · function

```
boost::geometry::strategies::distance::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 58–60

```
59 Инициализирует — : base_t(spheroid)
60 Пустое тело функции.
```

<a id="sym-1656393"></a>

## boost::geometry::strategies::distance::geographic::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 64 · function

```
auto boost::geometry::strategies::distance::geographic::azimuth() const
```

AST · строки 64–70

```
66 Возвращает strategy::azimuth::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656394"></a>

## boost::geometry::strategies::distance::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 75 · function

```
auto boost::geometry::strategies::distance::geographic::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 75–82

```
78 Возвращает strategy::distance::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656395"></a>

## boost::geometry::strategies::distance::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 85 · function

```
auto boost::geometry::strategies::distance::geographic::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 85–92

```
88 Возвращает strategy::distance::geographic_cross_track < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656396"></a>

## boost::geometry::strategies::distance::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 95 · function

```
auto boost::geometry::strategies::distance::geographic::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_pb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 95–102

```
98 Возвращает strategy::distance::geographic_cross_track_point_box < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656397"></a>

## boost::geometry::strategies::distance::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 105 · function

```
auto boost::geometry::strategies::distance::geographic::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_sb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 105–112

```
108 Возвращает strategy::distance::geographic_segment_box < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656398"></a>

## boost::geometry::strategies::distance::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 115 · function

```
auto boost::geometry::strategies::distance::geographic::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_bb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 115–122

```
118 Возвращает strategy::distance::geographic_cross_track_box_box < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656399"></a>

## boost::geometry::strategies::distance::geographic::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 127 · function

```
auto boost::geometry::strategies::distance::geographic::normalize(Geometry const &,std::enable_if_t<util::is_point<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::normalize::spherical_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–134

```
133 Возвращает strategy::normalize::spherical_point()
```

<a id="sym-1656400"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 151 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::geographic<FP,S,CT> const & s)
```

AST · строки 151–154

```
153 Возвращает strategies::distance::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656401"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 160 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::andoyer<S,CT> const & s)
```

AST · строки 160–163

```
162 Возвращает strategies::distance::geographic<strategy::andoyer, S, CT>(s.model())
```

<a id="sym-1656402"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 169 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::thomas<S,CT> const & s)
```

AST · строки 169–172

```
171 Возвращает strategies::distance::geographic<strategy::thomas, S, CT>(s.model())
```

<a id="sym-1656403"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 178 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::vincenty<S,CT> const & s)
```

AST · строки 178–181

```
180 Возвращает strategies::distance::geographic<strategy::vincenty, S, CT>(s.model())
```

<a id="sym-1656404"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 187 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::geographic_cross_track<FP,S,CT> const & s)
```

AST · строки 187–190

```
189 Возвращает strategies::distance::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656405"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 196 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::geographic_cross_track_point_box<FP,S,CT> const & s)
```

AST · строки 196–199

```
198 Возвращает strategies::distance::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656406"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 205 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::geographic_segment_box<FP,S,CT> const & s)
```

AST · строки 205–208

```
207 Возвращает strategies::distance::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656407"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 214 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::geographic_cross_track_box_box<FP,S,CT> const & s)
```

AST · строки 214–217

```
216 Возвращает strategies::distance::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656408"></a>

## boost::geometry::strategies::distance::services::strategy_converter::altered_strategy::altered_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 232 · function

```
boost::geometry::strategies::distance::services::strategy_converter::altered_strategy::altered_strategy(S const & s)
```

AST · строки 232–232

```
232 Инициализирует — : base_t(s)
232 Пустое тело функции.
```

<a id="sym-1656409"></a>

## boost::geometry::strategies::distance::services::strategy_converter::altered_strategy::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 237 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::altered_strategy::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 237–244

```
240 Возвращает strategy::distance::detail::geographic_cross_track < FP, S, CT, B, ECP >(base_t::m_spheroid)
```

<a id="sym-1656410"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/geographic.hpp, строка 247 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(strategy::distance::detail::geographic_cross_track<FP,S,CT,B,ECP> const & s)
```

AST · строки 247–250

```
249 Возвращает altered_strategy(s.model())
```

<a id="sym-1656411"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/services.hpp, строка 46 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(Strategy const &)
```

Возвращает результат strategies::detail::not_implemented без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает strategies::detail::not_implemented()
```

<a id="sym-1656412"></a>

## boost::geometry::strategies::distance::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 51 · prototype

```
boost::geometry::strategies::distance::detail::spherical::spherical()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656413"></a>

## boost::geometry::strategies::distance::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 54 · function

```
boost::geometry::strategies::distance::detail::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 54–56

```
55 Инициализирует — : base_t(radius_or_sphere)
56 Пустое тело функции.
```

<a id="sym-1656414"></a>

## boost::geometry::strategies::distance::detail::spherical::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 60 · function

```
auto boost::geometry::strategies::distance::detail::spherical::azimuth()
```

AST · строки 60–63

```
62 Возвращает strategy::azimuth::spherical<CalculationType>()
```

<a id="sym-1656415"></a>

## boost::geometry::strategies::distance::detail::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 68 · function

```
auto boost::geometry::strategies::distance::detail::spherical::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 68–75

```
71 Возвращает strategy::distance::haversine < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656416"></a>

## boost::geometry::strategies::distance::detail::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 78 · function

```
auto boost::geometry::strategies::distance::detail::spherical::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 78–86

```
81 Возвращает strategy::distance::cross_track < CalculationType, strategy::distance::haversine<typename base_t::radius_type, CalculationType> >(base_t::radius())
```

<a id="sym-1656417"></a>

## boost::geometry::strategies::distance::detail::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 89 · function

```
auto boost::geometry::strategies::distance::detail::spherical::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_pb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 89–97

```
92 Возвращает strategy::distance::cross_track_point_box < CalculationType, strategy::distance::haversine<typename base_t::radius_type, CalculationType> >(base_t::radius())
```

<a id="sym-1656418"></a>

## boost::geometry::strategies::distance::detail::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 100 · function

```
auto boost::geometry::strategies::distance::detail::spherical::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_sb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 100–108

```
103 Возвращает strategy::distance::spherical_segment_box < CalculationType, strategy::distance::haversine<typename base_t::radius_type, CalculationType> >(base_t::radius())
```

<a id="sym-1656419"></a>

## boost::geometry::strategies::distance::detail::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 111 · function

```
auto boost::geometry::strategies::distance::detail::spherical::distance(Geometry1 const &,Geometry2 const &,detail::enable_if_bb_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 111–119

```
114 Возвращает strategy::distance::cross_track_box_box < CalculationType, strategy::distance::haversine<typename base_t::radius_type, CalculationType> >(base_t::radius())
```

<a id="sym-1656420"></a>

## boost::geometry::strategies::distance::detail::spherical::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 124 · function

```
auto boost::geometry::strategies::distance::detail::spherical::normalize(Geometry const &,std::enable_if_t<util::is_point<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::normalize::spherical_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–131

```
130 Возвращает strategy::normalize::spherical_point()
```

<a id="sym-1656421"></a>

## boost::geometry::strategies::distance::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 150 · prototype

```
boost::geometry::strategies::distance::spherical::spherical()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656422"></a>

## boost::geometry::strategies::distance::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 153 · function

```
boost::geometry::strategies::distance::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 153–155

```
154 Инициализирует — : base_t(radius_or_sphere)
155 Пустое тело функции.
```

<a id="sym-1656423"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 177 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(S const & s)
```

AST · строки 177–180

```
179 Возвращает strategies::distance::spherical<R, CT>(s.radius())
```

<a id="sym-1656424"></a>

## boost::geometry::strategies::distance::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/distance/spherical.hpp, строка 208 · function

```
auto boost::geometry::strategies::distance::services::strategy_converter::get(S const & s)
```

AST · строки 208–212

```
210 Возвращает strategies::distance::detail::make_comparable( strategies::distance::spherical<R, CT>(s.radius()))
```

<a id="sym-1656425"></a>

## boost::geometry::strategies::envelope::cartesian::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 39 · function

```
auto boost::geometry::strategies::envelope::cartesian::envelope(Geometry const &,Box const &,util::enable_if_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::cartesian_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–43

```
42 Возвращает strategy::envelope::cartesian_point()
```

<a id="sym-1656426"></a>

## boost::geometry::strategies::envelope::cartesian::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 46 · function

```
auto boost::geometry::strategies::envelope::cartesian::envelope(Geometry const &,Box const &,util::enable_if_multi_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::cartesian_multipoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–50

```
49 Возвращает strategy::envelope::cartesian_multipoint()
```

<a id="sym-1656427"></a>

## boost::geometry::strategies::envelope::cartesian::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 53 · function

```
auto boost::geometry::strategies::envelope::cartesian::envelope(Geometry const &,Box const &,util::enable_if_box_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::cartesian_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–57

```
56 Возвращает strategy::envelope::cartesian_box()
```

<a id="sym-1656428"></a>

## boost::geometry::strategies::envelope::cartesian::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 60 · function

```
auto boost::geometry::strategies::envelope::cartesian::envelope(Geometry const &,Box const &,util::enable_if_segment_t<Geometry> * =nullptr)
```

AST · строки 60–64

```
63 Возвращает strategy::envelope::cartesian_segment<CalculationType>()
```

<a id="sym-1656429"></a>

## boost::geometry::strategies::envelope::cartesian::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 67 · function

```
auto boost::geometry::strategies::envelope::cartesian::envelope(Geometry const &,Box const &,std::enable_if_t<util::is_linestring<Geometry>::value||util::is_ring<Geometry>::value||util::is_polygon<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::envelope::cartesian_range без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–76

```
75 Возвращает strategy::envelope::cartesian_range()
```

<a id="sym-1656430"></a>

## boost::geometry::strategies::envelope::cartesian::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 79 · function

```
auto boost::geometry::strategies::envelope::cartesian::envelope(Geometry const &,Box const &,std::enable_if_t<util::is_multi_linestring<Geometry>::value||util::is_multi_polygon<Geometry>::value||util::is_geometry_collection<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::envelope::cartesian_boxes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–88

```
87 Возвращает strategy::envelope::cartesian_boxes()
```

<a id="sym-1656431"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 105 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::cartesian_point const &)
```

AST · строки 105–108

```
107 Возвращает strategies::envelope::cartesian<>()
```

<a id="sym-1656432"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 114 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::cartesian_multipoint const &)
```

AST · строки 114–117

```
116 Возвращает strategies::envelope::cartesian<>()
```

<a id="sym-1656433"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 123 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::cartesian_box const &)
```

AST · строки 123–126

```
125 Возвращает strategies::envelope::cartesian<>()
```

<a id="sym-1656434"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 132 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::cartesian_segment<CT> const &)
```

AST · строки 132–135

```
134 Возвращает strategies::envelope::cartesian<CT>()
```

<a id="sym-1656435"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/cartesian.hpp, строка 141 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::cartesian<CT> const &)
```

AST · строки 141–144

```
143 Возвращает strategies::envelope::cartesian<CT>()
```

<a id="sym-1656436"></a>

## boost::geometry::strategies::envelope::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 42 · prototype

```
boost::geometry::strategies::envelope::geographic::geographic()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656437"></a>

## boost::geometry::strategies::envelope::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 44 · function

```
boost::geometry::strategies::envelope::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 44–46

```
45 Инициализирует — : base_t(spheroid)
46 Пустое тело функции.
```

<a id="sym-1656438"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 49 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,util::enable_if_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–53

```
52 Возвращает strategy::envelope::spherical_point()
```

<a id="sym-1656439"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 56 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,util::enable_if_multi_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_multipoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–60

```
59 Возвращает strategy::envelope::spherical_multipoint()
```

<a id="sym-1656440"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 63 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,util::enable_if_box_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–67

```
66 Возвращает strategy::envelope::spherical_box()
```

<a id="sym-1656441"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 70 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,util::enable_if_segment_t<Geometry> * =nullptr) const
```

AST · строки 70–77

```
73 Возвращает strategy::envelope::geographic_segment < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656442"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 80 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,util::enable_if_linestring_t<Geometry> * =nullptr) const
```

AST · строки 80–87

```
83 Возвращает strategy::envelope::geographic_linestring < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656443"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 90 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,std::enable_if_t<util::is_ring<Geometry>::value||util::is_polygon<Geometry>::value> * =nullptr) const
```

AST · строки 90–101

```
97 Возвращает strategy::envelope::geographic_ring < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656444"></a>

## boost::geometry::strategies::envelope::geographic::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 104 · function

```
auto boost::geometry::strategies::envelope::geographic::envelope(Geometry const &,Box const &,std::enable_if_t<util::is_multi_linestring<Geometry>::value||util::is_multi_polygon<Geometry>::value||util::is_geometry_collection<Geometry>::value> * =nullptr) const
```

Возвращает результат strategy::envelope::spherical_boxes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–113

```
112 Возвращает strategy::envelope::spherical_boxes()
```

<a id="sym-1656445"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 130 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::geographic_segment<FP,S,CT> const & s)
```

AST · строки 130–133

```
132 Возвращает strategies::envelope::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656446"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/geographic.hpp, строка 139 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::geographic<FP,S,CT> const & s)
```

AST · строки 139–142

```
141 Возвращает strategies::envelope::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656447"></a>

## boost::geometry::strategies::envelope::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 41 · prototype

```
boost::geometry::strategies::envelope::detail::spherical::spherical()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656448"></a>

## boost::geometry::strategies::envelope::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 44 · function

```
boost::geometry::strategies::envelope::detail::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 44–46

```
45 Инициализирует — : strategies::expand::detail::spherical<RadiusTypeOrSphere, CalculationType>(radius_or_sphere)
46 Пустое тело функции.
```

<a id="sym-1656449"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 49 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,util::enable_if_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–53

```
52 Возвращает strategy::envelope::spherical_point()
```

<a id="sym-1656450"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 56 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,util::enable_if_multi_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_multipoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–60

```
59 Возвращает strategy::envelope::spherical_multipoint()
```

<a id="sym-1656451"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 63 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,util::enable_if_box_t<Geometry> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–67

```
66 Возвращает strategy::envelope::spherical_box()
```

<a id="sym-1656452"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 70 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,util::enable_if_segment_t<Geometry> * =nullptr)
```

AST · строки 70–74

```
73 Возвращает strategy::envelope::spherical_segment<CalculationType>()
```

<a id="sym-1656453"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 77 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,util::enable_if_linestring_t<Geometry> * =nullptr)
```

AST · строки 77–81

```
80 Возвращает strategy::envelope::spherical_linestring<CalculationType>()
```

<a id="sym-1656454"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 84 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,std::enable_if_t<util::is_ring<Geometry>::value||util::is_polygon<Geometry>::value> * =nullptr)
```

AST · строки 84–92

```
91 Возвращает strategy::envelope::spherical_ring<CalculationType>()
```

<a id="sym-1656455"></a>

## boost::geometry::strategies::envelope::detail::spherical::envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 95 · function

```
auto boost::geometry::strategies::envelope::detail::spherical::envelope(Geometry const &,Box const &,std::enable_if_t<util::is_multi_linestring<Geometry>::value||util::is_multi_polygon<Geometry>::value||util::is_geometry_collection<Geometry>::value> * =nullptr)
```

Возвращает результат strategy::envelope::spherical_boxes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–104

```
103 Возвращает strategy::envelope::spherical_boxes()
```

<a id="sym-1656456"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 143 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::spherical_point const &)
```

AST · строки 143–146

```
145 Возвращает strategies::envelope::spherical<>()
```

<a id="sym-1656457"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 152 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::spherical_multipoint const &)
```

AST · строки 152–155

```
154 Возвращает strategies::envelope::spherical<>()
```

<a id="sym-1656458"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 161 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::spherical_box const &)
```

AST · строки 161–164

```
163 Возвращает strategies::envelope::spherical<>()
```

<a id="sym-1656459"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 170 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::spherical_segment<CT> const &)
```

AST · строки 170–173

```
172 Возвращает strategies::envelope::spherical<CT>()
```

<a id="sym-1656460"></a>

## boost::geometry::strategies::envelope::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/envelope/spherical.hpp, строка 179 · function

```
auto boost::geometry::strategies::envelope::services::strategy_converter::get(strategy::envelope::spherical<CT> const &)
```

AST · строки 179–182

```
181 Возвращает strategies::envelope::spherical<CT>()
```

<a id="sym-1656461"></a>

## boost::geometry::strategies::expand::cartesian::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/cartesian.hpp, строка 37 · function

```
auto boost::geometry::strategies::expand::cartesian::expand(Box const &,Geometry const &,typename util::enable_if_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::cartesian_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–41

```
40 Возвращает strategy::expand::cartesian_point()
```

<a id="sym-1656462"></a>

## boost::geometry::strategies::expand::cartesian::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/cartesian.hpp, строка 44 · function

```
auto boost::geometry::strategies::expand::cartesian::expand(Box const &,Geometry const &,typename util::enable_if_box_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::cartesian_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
47 Возвращает strategy::expand::cartesian_box()
```

<a id="sym-1656463"></a>

## boost::geometry::strategies::expand::cartesian::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/cartesian.hpp, строка 51 · function

```
auto boost::geometry::strategies::expand::cartesian::expand(Box const &,Geometry const &,typename util::enable_if_segment_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::cartesian_segment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает strategy::expand::cartesian_segment()
```

<a id="sym-1656464"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/cartesian.hpp, строка 72 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::cartesian_point const &)
```

AST · строки 72–75

```
74 Возвращает strategies::expand::cartesian<>()
```

<a id="sym-1656465"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/cartesian.hpp, строка 81 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::cartesian_box const &)
```

AST · строки 81–84

```
83 Возвращает strategies::expand::cartesian<>()
```

<a id="sym-1656466"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/cartesian.hpp, строка 90 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::cartesian_segment const &)
```

AST · строки 90–93

```
92 Возвращает strategies::expand::cartesian<>()
```

<a id="sym-1656467"></a>

## boost::geometry::strategies::expand::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/geographic.hpp, строка 40 · prototype

```
boost::geometry::strategies::expand::geographic::geographic()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656468"></a>

## boost::geometry::strategies::expand::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/geographic.hpp, строка 42 · function

```
boost::geometry::strategies::expand::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 42–44

```
43 Инициализирует — : base_t(spheroid)
44 Пустое тело функции.
```

<a id="sym-1656469"></a>

## boost::geometry::strategies::expand::geographic::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/geographic.hpp, строка 47 · function

```
auto boost::geometry::strategies::expand::geographic::expand(Box const &,Geometry const &,typename util::enable_if_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::spherical_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
50 Возвращает strategy::expand::spherical_point()
```

<a id="sym-1656470"></a>

## boost::geometry::strategies::expand::geographic::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/geographic.hpp, строка 54 · function

```
auto boost::geometry::strategies::expand::geographic::expand(Box const &,Geometry const &,typename util::enable_if_box_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::spherical_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–58

```
57 Возвращает strategy::expand::spherical_box()
```

<a id="sym-1656471"></a>

## boost::geometry::strategies::expand::geographic::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/geographic.hpp, строка 61 · function

```
auto boost::geometry::strategies::expand::geographic::expand(Box const &,Geometry const &,typename util::enable_if_segment_t<Geometry> * =nullptr) const
```

AST · строки 61–68

```
64 Возвращает strategy::expand::geographic_segment < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656472"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/geographic.hpp, строка 85 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::geographic_segment<FP,S,CT> const & s)
```

AST · строки 85–88

```
87 Возвращает strategies::expand::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656473"></a>

## boost::geometry::strategies::expand::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 41 · prototype

```
boost::geometry::strategies::expand::detail::spherical::spherical()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656474"></a>

## boost::geometry::strategies::expand::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 44 · function

```
boost::geometry::strategies::expand::detail::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 44–46

```
45 Инициализирует — : strategies::detail::spherical_base<RadiusTypeOrSphere>(radius_or_sphere)
46 Пустое тело функции.
```

<a id="sym-1656475"></a>

## boost::geometry::strategies::expand::detail::spherical::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 49 · function

```
auto boost::geometry::strategies::expand::detail::spherical::expand(Box const &,Geometry const &,typename util::enable_if_point_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::spherical_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–53

```
52 Возвращает strategy::expand::spherical_point()
```

<a id="sym-1656476"></a>

## boost::geometry::strategies::expand::detail::spherical::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 56 · function

```
auto boost::geometry::strategies::expand::detail::spherical::expand(Box const &,Geometry const &,typename util::enable_if_box_t<Geometry> * =nullptr)
```

Возвращает результат strategy::expand::spherical_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–60

```
59 Возвращает strategy::expand::spherical_box()
```

<a id="sym-1656477"></a>

## boost::geometry::strategies::expand::detail::spherical::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 63 · function

```
auto boost::geometry::strategies::expand::detail::spherical::expand(Box const &,Geometry const &,typename util::enable_if_segment_t<Geometry> * =nullptr)
```

AST · строки 63–67

```
66 Возвращает strategy::expand::spherical_segment<CalculationType>()
```

<a id="sym-1656478"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 106 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::spherical_point const &)
```

AST · строки 106–109

```
108 Возвращает strategies::expand::spherical<>()
```

<a id="sym-1656479"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 115 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::spherical_box const &)
```

AST · строки 115–118

```
117 Возвращает strategies::expand::spherical<>()
```

<a id="sym-1656480"></a>

## boost::geometry::strategies::expand::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/expand/spherical.hpp, строка 124 · function

```
auto boost::geometry::strategies::expand::services::strategy_converter::get(strategy::expand::spherical_segment<CT> const &)
```

AST · строки 124–127

```
126 Возвращает strategies::expand::spherical<CT>()
```

<a id="sym-1656481"></a>

## boost::geometry::strategies::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic.hpp, строка 54 · prototype

```
boost::geometry::strategies::geographic::geographic()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656482"></a>

## boost::geometry::strategies::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic.hpp, строка 56 · function

```
boost::geometry::strategies::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 56–58

```
57 Инициализирует — : base_t(spheroid)
58 Пустое тело функции.
```

<a id="sym-1656483"></a>

## boost::geometry::strategies::geographic::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic.hpp, строка 60 · function

```
auto boost::geometry::strategies::geographic::azimuth() const
```

AST · строки 60–66

```
62 Возвращает strategy::azimuth::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656484"></a>

## boost::geometry::strategies::geographic::point_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic.hpp, строка 68 · function

```
auto boost::geometry::strategies::geographic::point_order() const
```

AST · строки 68–74

```
70 Возвращает strategy::point_order::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656485"></a>

## boost::geometry::strategy::azimuth::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 50 · function

```
boost::geometry::strategy::azimuth::geographic::geographic()
```

AST · строки 50–52

```
51 Инициализирует — : m_spheroid()
52 Пустое тело функции.
```

<a id="sym-1656486"></a>

## boost::geometry::strategy::azimuth::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 54 · function

```
boost::geometry::strategy::azimuth::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 54–56

```
55 Инициализирует — : m_spheroid(spheroid)
56 Пустое тело функции.
```

<a id="sym-1656487"></a>

## boost::geometry::strategy::azimuth::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 58 · function

```
model_type const & boost::geometry::strategy::azimuth::geographic::model() const
```

Границы Ctags · строки 58–61

```
60 Возвращает m_spheroid
```

<a id="sym-1656488"></a>

## boost::geometry::strategy::azimuth::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 64 · function

```
void boost::geometry::strategy::azimuth::geographic::apply(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a1,Result & a2) const
```

AST · строки 64–71

```
68 Вызывает compute<true, true>(lon1_rad, lat1_rad, lon2_rad, lat2_rad, a1, a2)
```

<a id="sym-1656489"></a>

## boost::geometry::strategy::azimuth::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 73 · function

```
void boost::geometry::strategy::azimuth::geographic::apply(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a1) const
```

AST · строки 73–80

```
77 Вызывает compute<true, false>(lon1_rad, lat1_rad, lon2_rad, lat2_rad, a1, a1)
```

<a id="sym-1656490"></a>

## boost::geometry::strategy::azimuth::geographic::apply_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 82 · function

```
void boost::geometry::strategy::azimuth::geographic::apply_reverse(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a2) const
```

AST · строки 82–89

```
86 Вызывает compute<false, true>(lon1_rad, lat1_rad, lon2_rad, lat2_rad, a2, a2)
```

<a id="sym-1656491"></a>

## boost::geometry::strategy::azimuth::geographic::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/azimuth.hpp, строка 99 · function

```
void boost::geometry::strategy::azimuth::geographic::compute(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a1,Result & a2) const
```

AST · строки 99–126

```
103 Операция — typedef typename result_type<T1, T2>::type calc_t;
105 Операция — typedef typename FormulaPolicy::template inverse < calc_t, false, EnableAzimuth, EnableReverseAzimuth, false, false > inverse_type;
114 Операция — typedef typename inverse_type::result_type inverse_result;
115 Объявляет — inverse_result i_res = inverse_type::apply(calc_t(lon1_rad), calc_t(lat1_rad), calc_t(lon2_rad), calc_t(lat2_rad), m_spheroid);
118 Если (EnableAzimuth)
120   Записывает в a1 значение i_res.azimuth
122 Если (EnableReverseAzimuth)
124   Записывает в a2 значение i_res.reverse_azimuth
```

<a id="sym-1656492"></a>

## boost::geometry::strategy::buffer::geographic_end_round::geographic_end_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_end_round.hpp, строка 43 · function

```
boost::geometry::strategy::buffer::geographic_end_round::geographic_end_round(Spheroid const & spheroid,std::size_t points_per_circle=default_points_per_circle)
```

AST · строки 43–47

```
45 Инициализирует — : m_spheroid(spheroid) , m_points_per_circle(get_point_count_for_end(points_per_circle))
47 Пустое тело функции.
```

<a id="sym-1656493"></a>

## boost::geometry::strategy::buffer::geographic_end_round::geographic_end_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_end_round.hpp, строка 51 · function

```
boost::geometry::strategy::buffer::geographic_end_round::geographic_end_round(std::size_t points_per_circle=default_points_per_circle)
```

AST · строки 51–53

```
52 Инициализирует — : m_points_per_circle(get_point_count_for_end(points_per_circle))
53 Пустое тело функции.
```

<a id="sym-1656494"></a>

## boost::geometry::strategy::buffer::geographic_end_round::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_end_round.hpp, строка 57 · function

```
void boost::geometry::strategy::buffer::geographic_end_round::generate(T lon_rad,T lat_rad,T distance,T azimuth,RangeOut & range_out) const
```

AST · строки 57–71

```
59 Операция — using helper = geographic_buffer_helper<FormulaPolicy, T>;
60 Объявляет — std::size_t const n = m_points_per_circle / 2;
61 Объявляет — T const angle_diff = geometry::math::pi<T>() / n;
62 Объявляет — T azi = math::wrap_azimuth_in_radian(azimuth + angle_diff);
66 Цикл — for (std::size_t i = 1; i < n; i++)
68   Вызывает helper::append_point(lon_rad, lat_rad, distance, azi, m_spheroid, range_out)
69   Записывает в azi значение math::wrap_azimuth_in_radian(azi + angle_diff)
```

<a id="sym-1656495"></a>

## boost::geometry::strategy::buffer::geographic_end_round::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_end_round.hpp, строка 75 · function

```
void boost::geometry::strategy::buffer::geographic_end_round::apply(Point const & penultimate_point,Point const & perp_left_point,Point const & ultimate_point,Point const & perp_right_point,buffer_side_selector side,DistanceStrategy const & distance,RangeOut & range_out) const
```

AST · строки 75–129

```
80 Операция — using calc_t = typename select_calculation_type < Point, typename boost::range_value<RangeOut>::type, CalculationType >::type;
87 Операция — using helper = geographic_buffer_helper<FormulaPolicy, calc_t>;
89 Объявляет — calc_t const lon_rad = get_as_radian<0>(ultimate_point);
90 Объявляет — calc_t const lat_rad = get_as_radian<1>(ultimate_point);
92 Объявляет — auto const azimuth = helper::azimuth(lon_rad, lat_rad, perp_left_point, m_spheroid);
94 Объявляет — calc_t const dist_left = distance.apply(penultimate_point, ultimate_point, buffer_side_left);
95 Объявляет — calc_t const dist_right = distance.apply(penultimate_point, ultimate_point, buffer_side_right);
97 Объявляет — bool const reversed = (side == buffer_side_left && dist_right < 0 && -dist_right > dist_left) || (side == buffer_side_right && dist_left < 0 && -dist_left > dist_right) ;
101 Если (reversed)
103   Вызывает range_out.push_back(perp_right_point)
105   Вызывает range_out.push_back(perp_left_point)
107 Иначе
109   Вызывает range_out.push_back(perp_left_point)
111   Если (geometry::math::equals(dist_left, dist_right))
113     Вызывает generate(lon_rad, lat_rad, dist_left, azimuth, range_out)
115   Иначе
117     Объявляет — static calc_t const two = 2.0;
118     Объявляет — calc_t const dist_average = (dist_left + dist_right) / two;
119     Объявляет — calc_t const dist_half = (side == buffer_side_right ? (dist_right - dist_left) : (dist_left - dist_right)) / two;
123     Объявляет — auto const shifted = helper::direct::apply(lon_rad, lat_rad, dist_half, azimuth, m_spheroid);
124     Вызывает generate(shifted.lon2, shifted.lat2, dist_average, azimuth, range_out)
127   Вызывает range_out.push_back(perp_right_point)
```

<a id="sym-1656496"></a>

## boost::geometry::strategy::buffer::geographic_end_round::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_end_round.hpp, строка 132 · function

```
NumericType boost::geometry::strategy::buffer::geographic_end_round::max_distance(NumericType const & distance)
```

AST · строки 132–135

```
134 Возвращает distance
```

<a id="sym-1656497"></a>

## boost::geometry::strategy::buffer::geographic_end_round::get_piece_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_end_round.hpp, строка 138 · function

```
piece_type boost::geometry::strategy::buffer::geographic_end_round::get_piece_type()
```

AST · строки 138–141

```
140 Возвращает buffered_round_end
```

<a id="sym-1656498"></a>

## boost::geometry::strategy::buffer::geographic_buffer_helper::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_helper.hpp, строка 44 · function

```
CalculationType boost::geometry::strategy::buffer::geographic_buffer_helper::azimuth(T const & lon_rad,T const & lat_rad,Point const & p,Spheroid const & spheroid)
```

AST · строки 44–48

```
47 Возвращает inverse::apply(lon_rad, lat_rad, get_as_radian<0>(p), get_as_radian<1>(p), spheroid).azimuth
```

<a id="sym-1656499"></a>

## boost::geometry::strategy::buffer::geographic_buffer_helper::append_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_helper.hpp, строка 53 · function

```
void boost::geometry::strategy::buffer::geographic_buffer_helper::append_point(T const & lon_rad,T const & lat_rad,T const & distance,T const & angle,Spheroid const & spheroid,RangeOut & range_out)
```

AST · строки 53–63

```
57 Операция — using point_t = typename boost::range_value<RangeOut>::type;
58 Объявляет — point_t point;
59 Объявляет — auto const d = direct::apply(lon_rad, lat_rad, distance, angle, spheroid);
60 Вызывает set_from_radian<0>(point, d.lon2)
61 Вызывает set_from_radian<1>(point, d.lat2)
62 Вызывает range_out.emplace_back(point)
```

<a id="sym-1656500"></a>

## boost::geometry::strategy::buffer::geographic_buffer_helper::calculate_angles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_helper.hpp, строка 68 · function

```
bool boost::geometry::strategy::buffer::geographic_buffer_helper::calculate_angles(T const & lon_rad,T const & lat_rad,Point const & perp1,Point const & perp2,Spheroid const & spheroid,T & angle_diff,T & first_azimuth)
```

AST · строки 68–93

```
72 Объявляет — T const inv1 = azimuth(lon_rad, lat_rad, perp1, spheroid);
73 Объявляет — T const inv2 = azimuth(lon_rad, lat_rad, perp2, spheroid);
75 Объявляет — static CalculationType const two_pi = geometry::math::two_pi<CalculationType>();
76 Объявляет — static CalculationType const pi = geometry::math::pi<CalculationType>();
80 Записывает в angle_diff значение inv2 < inv1 ? (two_pi + inv2) - inv1 : inv2 - inv1
82 Если (angle_diff < 0 || angle_diff > pi)
85   Вызывает BOOST_GEOMETRY_ASSERT(angle_diff >= 0)
86   Вызывает BOOST_GEOMETRY_ASSERT(angle_diff <= pi)
87   Возвращает false
90 Записывает в first_azimuth значение inv1
92 Возвращает true
```

<a id="sym-1656501"></a>

## boost::geometry::strategy::buffer::geographic_join_miter::geographic_join_miter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_miter.hpp, строка 43 · function

```
boost::geometry::strategy::buffer::geographic_join_miter::geographic_join_miter(Spheroid const & spheroid,double miter_limit=5.0)
```

AST · строки 43–47

```
45 Инициализирует — : m_spheroid(spheroid) , m_miter_limit(valid_limit(miter_limit))
47 Пустое тело функции.
```

<a id="sym-1656502"></a>

## boost::geometry::strategy::buffer::geographic_join_miter::geographic_join_miter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_miter.hpp, строка 51 · function

```
boost::geometry::strategy::buffer::geographic_join_miter::geographic_join_miter(double miter_limit=5.0)
```

AST · строки 51–53

```
52 Инициализирует — : m_miter_limit(valid_limit(miter_limit))
53 Пустое тело функции.
```

<a id="sym-1656503"></a>

## boost::geometry::strategy::buffer::geographic_join_miter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_miter.hpp, строка 58 · function

```
bool boost::geometry::strategy::buffer::geographic_join_miter::apply(Point const &,Point const & vertex,Point const & perp1,Point const & perp2,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 58–103

```
63 Операция — using calc_t = typename select_calculation_type < Point, typename boost::range_value<RangeOut>::type, CalculationType >::type;
70 Операция — using helper = geographic_buffer_helper<FormulaPolicy, calc_t>;
72 Объявляет — calc_t const lon_rad = get_as_radian<0>(vertex);
73 Объявляет — calc_t const lat_rad = get_as_radian<1>(vertex);
75 Объявляет — calc_t first_azimuth;
76 Объявляет — calc_t angle_diff;
77 Если (! helper::calculate_angles(lon_rad, lat_rad, perp1, perp2, m_spheroid, angle_diff, first_azimuth))
80   Возвращает false
83 Объявляет — calc_t const half = 0.5;
84 Объявляет — calc_t const half_angle_diff = half * angle_diff;
85 Объявляет — calc_t const azi = math::wrap_azimuth_in_radian(first_azimuth + half_angle_diff);
87 Объявляет — calc_t const cos_angle = std::cos(half_angle_diff);
89 Если (cos_angle == 0)
92   Возвращает false
96 Объявляет — calc_t const max_distance = m_miter_limit * geometry::math::abs(buffer_distance);
97 Объявляет — calc_t const distance = (std::min)(max_distance, buffer_distance / cos_angle);
99 Вызывает range_out.push_back(perp1)
100 Вызывает helper::append_point(lon_rad, lat_rad, distance, azi, m_spheroid, range_out)
101 Вызывает range_out.push_back(perp2)
102 Возвращает true
```

<a id="sym-1656504"></a>

## boost::geometry::strategy::buffer::geographic_join_miter::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_miter.hpp, строка 106 · function

```
NumericType boost::geometry::strategy::buffer::geographic_join_miter::max_distance(NumericType const & distance) const
```

AST · строки 106–109

```
108 Возвращает distance * m_miter_limit
```

<a id="sym-1656505"></a>

## boost::geometry::strategy::buffer::geographic_join_miter::valid_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_miter.hpp, строка 114 · function

```
double boost::geometry::strategy::buffer::geographic_join_miter::valid_limit(double miter_limit) const
```

AST · строки 114–122

```
116 Если (miter_limit < 1.0)
119   Записывает в miter_limit значение 1.0
121 Возвращает miter_limit
```

<a id="sym-1656506"></a>

## boost::geometry::strategy::buffer::geographic_join_round::geographic_join_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_round.hpp, строка 44 · function

```
boost::geometry::strategy::buffer::geographic_join_round::geographic_join_round(Spheroid const & spheroid,std::size_t points_per_circle=default_points_per_circle)
```

AST · строки 44–48

```
46 Инициализирует — : m_spheroid(spheroid) , m_points_per_circle(get_point_count_for_join(points_per_circle))
48 Пустое тело функции.
```

<a id="sym-1656507"></a>

## boost::geometry::strategy::buffer::geographic_join_round::geographic_join_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_round.hpp, строка 52 · function

```
boost::geometry::strategy::buffer::geographic_join_round::geographic_join_round(std::size_t points_per_circle=default_points_per_circle)
```

AST · строки 52–54

```
53 Инициализирует — : m_points_per_circle(get_point_count_for_join(points_per_circle))
54 Пустое тело функции.
```

<a id="sym-1656508"></a>

## boost::geometry::strategy::buffer::geographic_join_round::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_round.hpp, строка 59 · function

```
bool boost::geometry::strategy::buffer::geographic_join_round::apply(Point const &,Point const & vertex,Point const & perp1,Point const & perp2,DistanceType const & buffer_distance,RangeOut & range_out) const
```

AST · строки 59–104

```
64 Операция — using calc_t = typename select_calculation_type < Point, typename boost::range_value<RangeOut>::type, CalculationType >::type;
71 Операция — using helper = geographic_buffer_helper<FormulaPolicy, calc_t>;
73 Объявляет — calc_t const lon_rad = get_as_radian<0>(vertex);
74 Объявляет — calc_t const lat_rad = get_as_radian<1>(vertex);
76 Объявляет — calc_t first_azimuth;
77 Объявляет — calc_t angle_diff;
78 Если (! helper::calculate_angles(lon_rad, lat_rad, perp1, perp2, m_spheroid, angle_diff, first_azimuth))
81   Возвращает false
84 Объявляет — static calc_t const two_pi = geometry::math::two_pi<calc_t>();
85 Объявляет — calc_t const circle_fraction = angle_diff / two_pi;
86 Объявляет — std::size_t const n = (std::max)(static_cast<std::size_t>( std::ceil(m_points_per_circle * circle_fraction)), std::size_t(1));
89 Объявляет — calc_t const diff = angle_diff / static_cast<calc_t>(n);
90 Объявляет — calc_t azi = math::wrap_azimuth_in_radian(first_azimuth + diff);
92 Вызывает range_out.push_back(perp1)
96 Цикл — for (std::size_t i = 1; i < n; i++)
98   Вызывает helper::append_point(lon_rad, lat_rad, buffer_distance, azi, m_spheroid, range_out)
99   Записывает в azi значение math::wrap_azimuth_in_radian(azi + diff)
102 Вызывает range_out.push_back(perp2)
103 Возвращает true
```

<a id="sym-1656509"></a>

## boost::geometry::strategy::buffer::geographic_join_round::max_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_join_round.hpp, строка 107 · function

```
NumericType boost::geometry::strategy::buffer::geographic_join_round::max_distance(NumericType const & distance)
```

AST · строки 107–110

```
109 Возвращает distance
```

<a id="sym-1656510"></a>

## boost::geometry::strategy::buffer::geographic_point_circle::geographic_point_circle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_point_circle.hpp, строка 66 · function

```
boost::geometry::strategy::buffer::geographic_point_circle::geographic_point_circle(Spheroid const & spheroid,std::size_t count=default_points_per_circle)
```

AST · строки 66–70

```
68 Инициализирует — : m_spheroid(spheroid) , m_count(get_point_count_for_circle(count))
70 Пустое тело функции.
```

<a id="sym-1656511"></a>

## boost::geometry::strategy::buffer::geographic_point_circle::geographic_point_circle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_point_circle.hpp, строка 74 · function

```
boost::geometry::strategy::buffer::geographic_point_circle::geographic_point_circle(std::size_t count=default_points_per_circle)
```

AST · строки 74–76

```
75 Инициализирует — : m_count(get_point_count_for_circle(count))
76 Пустое тело функции.
```

<a id="sym-1656512"></a>

## boost::geometry::strategy::buffer::geographic_point_circle::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_point_circle.hpp, строка 86 · function

```
void boost::geometry::strategy::buffer::geographic_point_circle::apply(Point const & point,DistanceStrategy const & distance_strategy,RangeOut & range_out) const
```

AST · строки 86–123

```
90 Операция — using calc_t = typename select_calculation_type < Point, typename boost::range_value<RangeOut>::type, CalculationType >::type;
97 Операция — using helper = geographic_buffer_helper<FormulaPolicy, calc_t>;
99 Объявляет — calc_t const lon_rad = get_as_radian<0>(point);
100 Объявляет — calc_t const lat_rad = get_as_radian<1>(point);
102 Объявляет — calc_t const buffer_distance = distance_strategy.apply(point, point, strategy::buffer::buffer_side_left);
105 Объявляет — calc_t const two_pi = geometry::math::two_pi<calc_t>();
106 Объявляет — calc_t const pi = geometry::math::pi<calc_t>();
108 Объявляет — calc_t const diff = two_pi / calc_t(m_count);
109 Объявляет — calc_t angle = -pi;
111 Цикл — for (std::size_t i = 0; i < m_count; i++, angle += diff)
114   Объявляет — calc_t const eps = angle == 0 ? 1.0e-10 : 0.0;
115   Вызывает helper::append_point(lon_rad, lat_rad, buffer_distance, angle + eps, m_spheroid, range_out)
120 Объявляет — auto const p = range_out.front();
121 Вызывает range_out.push_back(p)
```

<a id="sym-1656513"></a>

## boost::geometry::strategy::buffer::geographic_side_straight::geographic_side_straight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_side_straight.hpp, строка 48 · function

```
boost::geometry::strategy::buffer::geographic_side_straight::geographic_side_straight(Spheroid const & spheroid)
```

AST · строки 48–50

```
49 Инициализирует — : m_spheroid(spheroid)
50 Пустое тело функции.
```

<a id="sym-1656514"></a>

## boost::geometry::strategy::buffer::geographic_side_straight::geographic_side_straight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_side_straight.hpp, строка 53 · function

```
boost::geometry::strategy::buffer::geographic_side_straight::geographic_side_straight()
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-1656515"></a>

## boost::geometry::strategy::buffer::geographic_side_straight::equidistant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_side_straight.hpp, строка 58 · function

```
bool boost::geometry::strategy::buffer::geographic_side_straight::equidistant()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-1656516"></a>

## boost::geometry::strategy::buffer::geographic_side_straight::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/buffer_side_straight.hpp, строка 70 · function

```
result_code boost::geometry::strategy::buffer::geographic_side_straight::apply(Point const & input_p1,Point const & input_p2,buffer_side_selector side,DistanceStrategy const & distance_strategy,RangeOut & range_out) const
```

AST · строки 70–108

```
75 Операция — using calc_t = typename select_calculation_type < Point, typename boost::range_value<RangeOut>::type, CalculationType >::type;
82 Операция — using helper = geographic_buffer_helper<FormulaPolicy, calc_t>;
84 Объявляет — calc_t const lon1_rad = get_as_radian<0>(input_p1);
85 Объявляет — calc_t const lat1_rad = get_as_radian<1>(input_p1);
86 Объявляет — calc_t const lon2_rad = get_as_radian<0>(input_p2);
87 Объявляет — calc_t const lat2_rad = get_as_radian<1>(input_p2);
88 Если (lon1_rad == lon2_rad && lat1_rad == lat2_rad)
93   Возвращает result_no_output
99 Объявляет — auto const inv = helper::azimuth(lon1_rad, lat1_rad, input_p2, m_spheroid);
100 Объявляет — auto const angle = math::wrap_azimuth_in_radian(inv - geometry::math::half_pi<calc_t>());
103 Объявляет — auto const distance = distance_strategy.apply(input_p1, input_p2, side);
104 Вызывает helper::append_point(lon1_rad, lat1_rad, distance, angle, m_spheroid, range_out)
105 Вызывает helper::append_point(lon2_rad, lat2_rad, distance, angle, m_spheroid, range_out)
107 Возвращает result_normal
```

<a id="sym-1656517"></a>

## boost::geometry::strategy::closest_points::geographic_cross_track::geographic_cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/closest_points_pt_seg.hpp, строка 69 · function

```
boost::geometry::strategy::closest_points::geographic_cross_track::geographic_cross_track(Spheroid const & spheroid=Spheroid ())
```

AST · строки 69–71

```
70 Инициализирует — : base_t(spheroid)
71 Пустое тело функции.
```

<a id="sym-1656518"></a>

## boost::geometry::strategy::closest_points::geographic_cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/closest_points_pt_seg.hpp, строка 74 · function

```
auto boost::geometry::strategy::closest_points::geographic_cross_track::apply(Point const & p,PointOfSegment const & sp1,PointOfSegment const & sp2) const
```

AST · строки 74–94

```
78 Объявляет — auto result = base_t::apply(get_as_radian<0>(sp1), get_as_radian<1>(sp1), get_as_radian<0>(sp2), get_as_radian<1>(sp2), get_as_radian<0>(p), get_as_radian<1>(p), base_t::m_spheroid);
83 Объявляет — model::point < typename calculation_type<Point, PointOfSegment>::type, dimension<PointOfSegment>::value, coordinate_system_t<PointOfSegment> > cp;
90 Вызывает geometry::set_from_radian<0>(cp, result.lon)
91 Вызывает geometry::set_from_radian<1>(cp, result.lat)
93 Возвращает cp
```

<a id="sym-1656519"></a>

## boost::geometry::strategy::densify::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/densify.hpp, строка 55 · function

```
boost::geometry::strategy::densify::geographic::geographic()
```

AST · строки 55–57

```
56 Инициализирует — : m_spheroid()
57 Пустое тело функции.
```

<a id="sym-1656520"></a>

## boost::geometry::strategy::densify::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/densify.hpp, строка 59 · function

```
boost::geometry::strategy::densify::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 59–61

```
60 Инициализирует — : m_spheroid(spheroid)
61 Пустое тело функции.
```

<a id="sym-1656521"></a>

## boost::geometry::strategy::densify::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/densify.hpp, строка 64 · function

```
void boost::geometry::strategy::densify::geographic::apply(Point const & p0,Point const & p1,AssignPolicy & policy,T const & length_threshold) const
```

AST · строки 64–109

```
66 Операция — using out_point_t = typename AssignPolicy::point_type;
67 Операция — using calc_t = typename select_most_precise < coordinate_type_t<Point>, coordinate_type_t<out_point_t>, CalculationType >::type;
74 Операция — using direct_t = typename FormulaPolicy::template direct<calc_t, true, false, false, false>;
75 Операция — using inverse_t = typename FormulaPolicy::template inverse<calc_t, true, true, false, false, false>;
77 Объявляет — typename inverse_t::result_type inv_r = inverse_t::apply(get_as_radian<0>(p0), get_as_radian<1>(p0), get_as_radian<0>(p1), get_as_radian<1>(p1), m_spheroid);
82 Вызывает BOOST_GEOMETRY_ASSERT(length_threshold > T(0))
84 Объявляет — signed_size_type n = signed_size_type(inv_r.distance / length_threshold);
85 Если (n <= 0)
86   Завершает вызов без значения
88 Объявляет — calc_t step = inv_r.distance / (n + 1);
90 Объявляет — calc_t current = step;
91 Цикл — for (signed_size_type i = 0 ; i < n ; ++i, current += step)
93   Объявляет — typename direct_t::result_type dir_r = direct_t::apply(get_as_radian<0>(p0), get_as_radian<1>(p0), current, inv_r.azimuth, m_spheroid);
98   Объявляет — out_point_t p;
99   Вызывает set_from_radian<0>(p, dir_r.lon2)
100   Вызывает set_from_radian<1>(p, dir_r.lat2)
101   Вызывает geometry::detail::conversion::point_to_point < Point, out_point_t, 2, dimension<out_point_t>::value >::apply(p0, p)
107   Вызывает policy.apply(p)
```

<a id="sym-1656522"></a>

## boost::geometry::strategy::densify::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/densify.hpp, строка 111 · function

```
Spheroid const & boost::geometry::strategy::densify::geographic::model() const
```

Границы Ctags · строки 111–114

```
113 Возвращает m_spheroid
```

<a id="sym-1656523"></a>

## boost::geometry::strategy::disjoint::segment_box_geographic::segment_box_geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/disjoint_segment_box.hpp, строка 59 · function

```
boost::geometry::strategy::disjoint::segment_box_geographic::segment_box_geographic()
```

AST · строки 59–61

```
60 Инициализирует — : m_spheroid()
61 Пустое тело функции.
```

<a id="sym-1656524"></a>

## boost::geometry::strategy::disjoint::segment_box_geographic::segment_box_geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/disjoint_segment_box.hpp, строка 63 · function

```
boost::geometry::strategy::disjoint::segment_box_geographic::segment_box_geographic(Spheroid const & spheroid)
```

AST · строки 63–65

```
64 Инициализирует — : m_spheroid(spheroid)
65 Пустое тело функции.
```

<a id="sym-1656525"></a>

## boost::geometry::strategy::disjoint::segment_box_geographic::get_disjoint_point_box_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/disjoint_segment_box.hpp, строка 69 · function

```
disjoint_point_box_strategy_type boost::geometry::strategy::disjoint::segment_box_geographic::get_disjoint_point_box_strategy()
```

Возвращает результат disjoint_point_box_strategy_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает disjoint_point_box_strategy_type()
```

<a id="sym-1656526"></a>

## boost::geometry::strategy::disjoint::segment_box_geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/disjoint_segment_box.hpp, строка 75 · function

```
bool boost::geometry::strategy::disjoint::segment_box_geographic::apply(Segment const & segment,Box const & box) const
```

AST · строки 75–92

```
77 Объявляет — geometry::strategy::azimuth::geographic < FormulaPolicy, Spheroid, CalculationType > azimuth_geographic(m_spheroid);
84 Возвращает geometry::detail::disjoint::disjoint_segment_box_sphere_or_spheroid < geographic_tag >::apply(segment, box, azimuth_geographic, strategy::normalize::spherical_point(), strategy::covered_by::spherical_point_box(), strategy::disjoint::spherical_box_box())
```

<a id="sym-1656527"></a>

## boost::geometry::strategy::disjoint::segment_box_geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/disjoint_segment_box.hpp, строка 94 · function

```
Spheroid const & boost::geometry::strategy::disjoint::segment_box_geographic::model() const
```

Границы Ctags · строки 94–97

```
96 Возвращает m_spheroid
```

<a id="sym-1656528"></a>

## boost::geometry::strategy::distance::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 83 · function

```
boost::geometry::strategy::distance::geographic::geographic()
```

AST · строки 83–85

```
84 Инициализирует — : m_spheroid()
85 Пустое тело функции.
```

<a id="sym-1656529"></a>

## boost::geometry::strategy::distance::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 87 · function

```
boost::geometry::strategy::distance::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 87–89

```
88 Инициализирует — : m_spheroid(spheroid)
89 Пустое тело функции.
```

<a id="sym-1656530"></a>

## boost::geometry::strategy::distance::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 92 · function

```
CT boost::geometry::strategy::distance::geographic::apply(CT lon1,CT lat1,CT lon2,CT lat2,Spheroid const & spheroid)
```

AST · строки 92–112

```
95 Операция — typedef typename formula::meridian_inverse < CT, strategy::default_order<FormulaPolicy>::value > meridian_inverse;
100 Объявляет — typename meridian_inverse::result res = meridian_inverse::apply(lon1, lat1, lon2, lat2, spheroid);
103 Если (res.meridian)
105   Возвращает res.distance
108 Возвращает FormulaPolicy::template inverse < CT, true, false, false, false, false >::apply(lon1, lat1, lon2, lat2, spheroid).distance
```

<a id="sym-1656531"></a>

## boost::geometry::strategy::distance::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 116 · function

```
calculation_type<Point1,Point2>::type boost::geometry::strategy::distance::geographic::apply(Point1 const & point1,Point2 const & point2) const
```

AST · строки 116–126

```
118 Операция — typedef typename calculation_type<Point1, Point2>::type CT;
120 Объявляет — CT lon1 = get_as_radian<0>(point1);
121 Объявляет — CT lat1 = get_as_radian<1>(point1);
122 Объявляет — CT lon2 = get_as_radian<0>(point2);
123 Объявляет — CT lat2 = get_as_radian<1>(point2);
125 Возвращает apply(lon1, lat1, lon2, lat2, m_spheroid)
```

<a id="sym-1656532"></a>

## boost::geometry::strategy::distance::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 128 · function

```
Spheroid const & boost::geometry::strategy::distance::geographic::model() const
```

Границы Ctags · строки 128–131

```
130 Возвращает m_spheroid
```

<a id="sym-1656533"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 188 · function

```
geographic<FormulaPolicy,Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(geographic<FormulaPolicy,Spheroid,CalculationType> const & input)
```

AST · строки 188–191

```
190 Возвращает input
```

<a id="sym-1656534"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance.hpp, строка 206 · function

```
return_type<geographic<FormulaPolicy,Spheroid,CalculationType>,P1,P2>::type boost::geometry::strategy::distance::services::result_from_distance::apply(geographic<FormulaPolicy,Spheroid,CalculationType> const &,T const & value)
```

AST · строки 206–209

```
208 Возвращает value
```

<a id="sym-1656535"></a>

## boost::geometry::strategy::distance::andoyer::andoyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_andoyer.hpp, строка 63 · function

```
boost::geometry::strategy::distance::andoyer::andoyer()
```

AST · строки 63–65

```
64 Инициализирует — : base_type()
65 Пустое тело функции.
```

<a id="sym-1656536"></a>

## boost::geometry::strategy::distance::andoyer::andoyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_andoyer.hpp, строка 67 · function

```
boost::geometry::strategy::distance::andoyer::andoyer(Spheroid const & spheroid)
```

AST · строки 67–69

```
68 Инициализирует — : base_type(spheroid)
69 Пустое тело функции.
```

<a id="sym-1656537"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_andoyer.hpp, строка 100 · function

```
andoyer<Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(andoyer<Spheroid,CalculationType> const & input)
```

AST · строки 100–103

```
102 Возвращает input
```

<a id="sym-1656538"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_andoyer.hpp, строка 111 · function

```
return_type<andoyer<Spheroid,CalculationType>,P1,P2>::type boost::geometry::strategy::distance::services::result_from_distance::apply(andoyer<Spheroid,CalculationType> const &,T const & value)
```

AST · строки 111–114

```
113 Возвращает value
```

<a id="sym-1656539"></a>

## boost::geometry::strategy::distance::detail::set_result::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 71 · function

```
void boost::geometry::strategy::distance::detail::set_result::apply(CT const & distance,CT const &,CT const &,ResultType & result)
```

Выполняет присваивание result.distance из distance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–77

```
76 Записывает в result.distance значение distance
```

<a id="sym-1656540"></a>

## boost::geometry::strategy::distance::detail::set_result::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 84 · function

```
void boost::geometry::strategy::distance::detail::set_result::apply(CT const &,CT const & lon,CT const & lat,ResultType & result)
```

AST · строки 84–91

```
89 Записывает в result.lon значение lon
90 Записывает в result.lat значение lat
```

<a id="sym-1656541"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::geographic_cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 122 · prototype

```
boost::geometry::strategy::distance::detail::geographic_cross_track::geographic_cross_track()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656542"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::geographic_cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 124 · function

```
boost::geometry::strategy::distance::detail::geographic_cross_track::geographic_cross_track(Spheroid const & spheroid)
```

AST · строки 124–126

```
125 Инициализирует — : m_spheroid(spheroid)
126 Пустое тело функции.
```

<a id="sym-1656543"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 128 · function

```
Spheroid const & boost::geometry::strategy::distance::detail::geographic_cross_track::model() const
```

Границы Ctags · строки 128–131

```
130 Возвращает m_spheroid
```

<a id="sym-1656544"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 147 · function

```
auto boost::geometry::strategy::distance::detail::geographic_cross_track::apply(Point const & p,PointOfSegment const & sp1,PointOfSegment const & sp2) const
```

AST · строки 147–155

```
151 Возвращает apply(get_as_radian<0>(sp1), get_as_radian<1>(sp1), get_as_radian<0>(sp2), get_as_radian<1>(sp2), get_as_radian<0>(p), get_as_radian<1>(p), m_spheroid).distance
```

<a id="sym-1656545"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::vertical_or_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 159 · function

```
CT boost::geometry::strategy::distance::detail::geographic_cross_track::vertical_or_meridian(CT const & lat1,CT const & lat2) const
```

AST · строки 159–168

```
161 Операция — using meridian_inverse = typename formula::meridian_inverse < CT, strategy::default_order<FormulaPolicy>::value >;
167 Возвращает meridian_inverse::meridian_not_crossing_pole_dist(lat1, lat2, m_spheroid)
```

<a id="sym-1656546"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::result_type::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 175 · function

```
boost::geometry::strategy::distance::detail::geographic_cross_track::result_type::result_type()
```

AST · строки 175–179

```
176 Инициализирует — : distance(0) , lon(0) , lat(0)
179 Пустое тело функции.
```

<a id="sym-1656547"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 187 · function

```
CT boost::geometry::strategy::distance::detail::geographic_cross_track::normalize(CT const & g4,CT & der)
```

AST · строки 187–216

```
189 Объявляет — CT const pi = math::pi<CT>();
190 Объявляет — CT const c_1_5 = 1.5;
192 Если (g4 < -1.25*pi)
194   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
195     Операция — std::cout << "g4=" << g4 * math::r2d<CT>() << ", close to -270" << std::endl
197   Возвращает g4 + c_1_5 * pi
199 Иначе
199   Если (g4 > 1.25*pi)
201     Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
202       Операция — std::cout << "g4=" << g4 * math::r2d<CT>() << ", close to 270" << std::endl
204     Записывает в der значение -der
205     Возвращает - g4 + c_1_5 * pi
207   Иначе
207     Если (g4 < 0 && g4 > -0.75*pi)
209       Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
210         Операция — std::cout << "g4=" << g4 * math::r2d<CT>() << ", close to -90" << std::endl
212       Записывает в der значение -der
213       Возвращает -g4 - pi/2
215 Возвращает g4 - pi/2
```

<a id="sym-1656548"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::bisection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 220 · function

```
void boost::geometry::strategy::distance::detail::geographic_cross_track::bisection(CT const & lon1,CT const & lat1,CT const & lon2,CT const & lat2,CT const & lon3,CT const & lat3,Spheroid const & spheroid,CT const & s14_start,CT const & a12,result_type<CT> & result)
```

AST · строки 220–308

```
227 Операция — using direct_distance_type = typename FormulaPolicy::template direct<CT, true, false, false, false>;
229 Операция — using inverse_distance_type = typename FormulaPolicy::template inverse<CT, true, false, false, false, false>;
232 Объявляет — geometry::formula::result_direct<CT> res14;
234 Объявляет — int counter = 0;
235 Объявляет — bool dist_improve = true;
237 Объявляет — CT pl_lon = lon1;
238 Объявляет — CT pl_lat = lat1;
239 Объявляет — CT pr_lon = lon2;
240 Объявляет — CT pr_lat = lat2;
242 Объявляет — CT s14 = s14_start;
244 Тело цикла — do
246   Записывает в res14 значение direct_distance_type::apply(lon1, lat1, s14, a12, spheroid)
248   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
249     Операция — std::cout << "dist(pl,p3)=" << inverse_distance_type::apply(lon3, lat3, pr_lon, pr_lat, spheroid).distance << std::endl
252     Операция — std::cout << "dist(pr,p3)=" << inverse_distance_type::apply(lon3, lat3, pr_lon, pr_lat, spheroid).distance << std::endl
256   Объявляет — CT const dist_l = inverse_distance_type::apply(lon3, lat3, pl_lon, pl_lat, spheroid).distance;
258   Объявляет — CT const dist_r = inverse_distance_type::apply(lon3, lat3, pr_lon, pr_lat, spheroid).distance;
261   Если (dist_l < dist_r)
263     Обновляет s14 операцией -= с inverse_distance_type::apply(res14.lon2, res14.lat2, pl_lon, pl_lat, spheroid).distance/2
265     Записывает в pr_lon значение res14.lon2
266     Записывает в pr_lat значение res14.lat2
268   Иначе
270     Обновляет s14 операцией += с inverse_distance_type::apply(res14.lon2, res14.lat2, pr_lon, pr_lat, spheroid).distance/2
272     Записывает в pl_lon значение res14.lon2
273     Записывает в pl_lat значение res14.lat2
276   Объявляет — CT const new_distance = inverse_distance_type::apply(lon3, lat3, res14.lon2, res14.lat2, spheroid).distance;
279   Записывает в dist_improve значение new_distance != result.distance
281   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
282     Операция — std::cout << "p4=" << res14.lon2 * math::r2d<CT>() << "," << res14.lat2 * math::r2d<CT>() << std::endl
284     Операция — std::cout << "pl=" << pl_lon * math::r2d<CT>() << "," << pl_lat * math::r2d<CT>()<< std::endl
286     Операция — std::cout << "pr=" << pr_lon * math::r2d<CT>() << "," << pr_lat * math::r2d<CT>() << std::endl
288     Операция — std::cout << "new_s14=" << s14 << std::endl
289     Операция — std::cout << std::setprecision(16) << "result.distance =" << result.distance << std::endl
291     Операция — std::cout << std::setprecision(16) << "new_distance =" << new_distance << std::endl
293     Операция — std::cout << "---------end of step " << counter << std::endl<< std::endl
295     Если (!dist_improve)
297       Операция — std::cout << "Stop msg: res34.distance >= prev_distance" << std::endl
299     Если (counter == BOOST_GEOMETRY_DETAIL_POINT_SEGMENT_DISTANCE_MAX_STEPS)
301       Операция — std::cout << "Stop msg: counter" << std::endl
304   Вызывает set_result<EnableClosestPoint>::apply(new_distance, res14.lon2, res14.lat2, result)
244 Условие продолжения — (dist_improve && counter++ < BOOST_GEOMETRY_DETAIL_POINT_SEGMENT_DISTANCE_MAX_STEPS)
```

<a id="sym-1656549"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::newton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 311 · function

```
void boost::geometry::strategy::distance::detail::geographic_cross_track::newton(CT const & lon1,CT const & lat1,CT const & lon2,CT const & lat2,CT const & lon3,CT const & lat3,Spheroid const & spheroid,CT const & s14_start,CT const & a12,result_type<CT> & result)
```

AST · строки 311–464

```
318 Операция — using inverse_distance_azimuth_quantities_type = typename FormulaPolicy::template inverse<CT, true, true, false, true, true>;
321 Операция — using inverse_dist_azimuth_type = typename FormulaPolicy::template inverse<CT, false, true, false, false, false>;
324 Операция — using direct_distance_type = typename FormulaPolicy::template direct<CT, true, false, false, false>;
327 Объявляет — CT const half_pi = math::pi<CT>() / CT(2);
328 Объявляет — geometry::formula::result_direct<CT> res14;
329 Объявляет — geometry::formula::result_inverse<CT> res34;
330 Записывает в res34.distance значение -1
332 Объявляет — int counter = 0;
333 Объявляет — CT g4;
334 Объявляет — CT delta_g4 = 0;
335 Объявляет — bool dist_improve = true;
336 Объявляет — CT s14 = s14_start;
338 Тело цикла — do
339   Объявляет — auto prev_distance = res34.distance;
340   Объявляет — auto prev_res = res14;
343   Записывает в res14 значение direct_distance_type::apply(lon1, lat1, s14, a12, spheroid)
349   Объявляет — CT const a4 = inverse_dist_azimuth_type::apply(res14.lon2, res14.lat2, lon2, lat2, spheroid).azimuth;
351   Записывает в res34 значение inverse_distance_azimuth_quantities_type::apply(res14.lon2, res14.lat2, lon3, lat3, spheroid)
353   Записывает в g4 значение res34.azimuth - a4
356   Объявляет — CT M43 = res34.geodesic_scale;
357   Объявляет — CT m34 = res34.reduced_length;
359   Если (m34 != 0)
361     Объявляет — CT der = (M43 / m34) * sin(g4);
362     Записывает в delta_g4 значение normalize(g4, der)
363     Обновляет s14 операцией -= с der != 0 ? delta_g4 / der : 0
366   Записывает в dist_improve значение prev_distance > res34.distance || prev_distance == -1
368   Если (dist_improve)
370     Вызывает set_result<EnableClosestPoint>::apply(res34.distance, res14.lon2, res14.lat2, result)
373   Иначе
375     Вызывает set_result<EnableClosestPoint>::apply(prev_distance, prev_res.lon2, prev_res.lat2, result)
379   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
380     Операция — std::cout << "p4=" << res14.lon2 * math::r2d<CT>() << "," << res14.lat2 * math::r2d<CT>() << std::endl
382     Операция — std::cout << "a34=" << res34.azimuth * math::r2d<CT>() << std::endl
383     Операция — std::cout << "a4=" << a4 * math::r2d<CT>() << std::endl
384     Операция — std::cout << "g4(normalized)=" << g4 * math::r2d<CT>() << std::endl
385     Операция — std::cout << "delta_g4=" << delta_g4 * math::r2d<CT>() << std::endl
386     Операция — std::cout << "M43=" << M43 << std::endl
387     Операция — std::cout << "m34=" << m34 << std::endl
388     Операция — std::cout << "new_s14=" << s14 << std::endl
389     Операция — std::cout << std::setprecision(16) << "dist     =" << res34.distance << std::endl
391     Операция — std::cout << "---------end of step " << counter << std::endl<< std::endl
393     Если (g4 == half_pi)
395       Операция — std::cout << "Stop msg: g4 == half_pi" << std::endl
397     Если (!dist_improve)
399       Операция — std::cout << "Stop msg: res34.distance >= prev_distance" << std::endl
401     Если (delta_g4 == 0)
403       Операция — std::cout << "Stop msg: delta_g4 == 0" << std::endl
405     Если (counter == BOOST_GEOMETRY_DETAIL_POINT_SEGMENT_DISTANCE_MAX_STEPS)
407       Операция — std::cout << "Stop msg: counter" << std::endl
338 Условие продолжения — (g4 != half_pi && dist_improve && delta_g4 != 0 && counter++ < BOOST_GEOMETRY_DETAIL_POINT_SEGMENT_DISTANCE_MAX_STEPS)
415 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
416   Операция — std::cout << "distance=" << res34.distance << std::endl
418   Операция — std::cout << "s34(geo) =" << inverse_distance_azimuth_quantities_type ::apply(res14.lon2, res14.lat2, lon3, lat3, spheroid).distance << ", p4=(" << res14.lon2 * math::r2d<CT>() << "," << res14.lat2 * math::r2d<CT>() << ")" << std::endl
426   Объявляет — CT s31 = inverse_distance_azimuth_quantities_type::apply(lon3, lat3, lon1, lat1, spheroid) .distance;
428   Объявляет — CT s32 = inverse_distance_azimuth_quantities_type::apply(lon3, lat3, lon2, lat2, spheroid) .distance;
431   Объявляет — CT a4 = inverse_dist_azimuth_type::apply(res14.lon2, res14.lat2, lon2, lat2, spheroid) .azimuth;
434   Объявляет — geometry::formula::result_direct<CT> res4 = direct_distance_type::apply(res14.lon2, res14.lat2, .04, a4, spheroid);
437   Объявляет — CT p4_plus = inverse_distance_azimuth_quantities_type::apply(res4.lon2, res4.lat2, lon3, lat3, spheroid).distance;
440   Объявляет — geometry::formula::result_direct<CT> res1 = direct_distance_type::apply(lon1, lat1, s14-.04, a12, spheroid);
443   Объявляет — CT p4_minus = inverse_distance_azimuth_quantities_type::apply(res1.lon2, res1.lat2, lon3, lat3, spheroid).distance;
446   Операция — std::cout << "s31=" << s31 << "\ns32=" << s32 << "\np4_plus=" << p4_plus << ", p4=(" << res4.lon2 * math::r2d<CT>() << "," << res4.lat2 * math::r2d<CT>() << ")" << "\np4_minus=" << p4_minus << ", p4=(" << res1.lon2 * math::r2d<CT>() << "," << res1.lat2 * math::r2d<CT>() << ")" << std::endl
455   Если (res34.distance <= p4_plus && res34.distance <= p4_minus)
457     Операция — std::cout << "Closest point computed" << std::endl
459   Иначе
461     Операция — std::cout << "There is a closer point nearby" << std::endl
```

<a id="sym-1656550"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::non_iterative_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 468 · function

```
auto boost::geometry::strategy::distance::detail::geographic_cross_track::non_iterative_case(CT const &,CT const &,CT const & lon2,CT const & lat2,CT const & distance)
```

AST · строки 468–477

```
472 Объявляет — result_type<CT> result;
474 Вызывает set_result<EnableClosestPoint>::apply(distance, lon2, lat2, result)
476 Возвращает result
```

<a id="sym-1656551"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::non_iterative_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 480 · function

```
auto boost::geometry::strategy::distance::detail::geographic_cross_track::non_iterative_case(CT const & lon1,CT const & lat1,CT const & lon2,CT const & lat2,Spheroid const & spheroid)
```

AST · строки 480–492

```
484 Объявляет — CT distance = geometry::strategy::distance::geographic < FormulaPolicy, Spheroid, CT >::apply(lon1, lat1, lon2, lat2, spheroid);
491 Возвращает non_iterative_case(lon1, lat1, lon2, lat2, distance)
```

<a id="sym-1656552"></a>

## boost::geometry::strategy::distance::detail::geographic_cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 497 · function

```
auto boost::geometry::strategy::distance::detail::geographic_cross_track::apply(CT const & lo1,CT const & la1,CT const & lo2,CT const & la2,CT const & lo3,CT const & la3,Spheroid const & spheroid)
```

AST · строки 497–751

```
502 Операция — using inverse_dist_azimuth_type = typename FormulaPolicy::template inverse<CT, true, true, false, false, false>;
505 Операция — using inverse_dist_azimuth_reverse_type = typename FormulaPolicy::template inverse<CT, true, true, true, false, false>;
508 Объявляет — CT const earth_radius = geometry::formula::mean_radius<CT>(spheroid);
510 Объявляет — result_type<CT> result;
513 Если ((lo1 == lo3 && la1 == la3) || (lo2 == lo3 && la2 == la3))
515   Записывает в result.lon значение lo3
516   Записывает в result.lat значение la3
517   Возвращает result
522 Объявляет — CT const pi = math::pi<CT>();
523 Объявляет — CT const half_pi = pi / CT(2);
524 Объявляет — CT const c0 = CT(0);
526 Объявляет — CT lon1 = lo1;
527 Объявляет — CT lat1 = la1;
528 Объявляет — CT lon2 = lo2;
529 Объявляет — CT lat2 = la2;
530 Объявляет — CT const lon3 = lo3;
531 Объявляет — CT const lat3 = la3;
533 Если (lon1 > lon2)
535   Вызывает std::swap(lon1, lon2)
536   Вызывает std::swap(lat1, lat2)
539 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
540   Операция — std::cout << ">>\nSegment=(" << lon1 * math::r2d<CT>()
541   Операция — std::cout << "," << lat1 * math::r2d<CT>()
542   Операция — std::cout << "),(" << lon2 * math::r2d<CT>()
543   Операция — std::cout << "," << lat2 * math::r2d<CT>()
544   Операция — std::cout << ")\np=(" << lon3 * math::r2d<CT>()
545   Операция — std::cout << "," << lat3 * math::r2d<CT>()
546   Операция — std::cout << ")" << std::endl
552 Объявляет — CT const diff = geometry::math::longitude_distance_signed<geometry::radian>(lon1, lon2);
554 Операция — using meridian_inverse = typename formula::meridian_inverse<CT>;
556 Объявляет — bool const meridian_not_crossing_pole = meridian_inverse::meridian_not_crossing_pole(lat1, lat2, diff);
559 Объявляет — bool const meridian_crossing_pole = meridian_inverse::meridian_crossing_pole(diff);
562 Если (math::equals(lat1, c0) && math::equals(lat2, c0) && !meridian_crossing_pole)
565   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
566     Операция — std::cout << "Equatorial segment" << std::endl
567     Операция — std::cout << "segment=(" << lon1 * math::r2d<CT>()
568     Операция — std::cout << "," << lat1 * math::r2d<CT>()
569     Операция — std::cout << "),(" << lon2 * math::r2d<CT>()
570     Операция — std::cout << "," << lat2 * math::r2d<CT>()
571     Операция — std::cout << ")\np=(" << lon3 * math::r2d<CT>()
572     Операция — std::cout << "," << lat3 * math::r2d<CT>() << ")\n"
574   Если (lon3 <= lon1)
576     Возвращает non_iterative_case(lon3, lat3, lon1, lat1, spheroid)
578   Если (lon3 >= lon2)
580     Возвращает non_iterative_case(lon3, lat3, lon2, lat2, spheroid)
582   Возвращает non_iterative_case(lon3, lat3, lon3, lat1, spheroid)
585 Если ( (meridian_not_crossing_pole || meridian_crossing_pole ) && std::abs(lat1) > std::abs(lat2))
588   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
589     Операция — std::cout << "Meridian segment not crossing pole" << std::endl
591   Вызывает std::swap(lat1,lat2)
594 Если (meridian_crossing_pole)
596   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
597     Операция — std::cout << "Meridian segment crossing pole" << std::endl
599   Объявляет — CT const sign_non_zero = lat3 >= c0 ? 1 : -1;
601   Объявляет — auto const res13 = apply(lon1, lat1, lon1, half_pi * sign_non_zero, lon3, lat3, spheroid);
603   Объявляет — auto const res23 = apply(lon2, lat2, lon2, half_pi * sign_non_zero, lon3, lat3, spheroid);
605   Возвращает (res13.distance) < (res23.distance) ? res13 : res23
608 Объявляет — auto const res12 = inverse_dist_azimuth_reverse_type::apply(lon1, lat1, lon2, lat2, spheroid);
610 Объявляет — auto const res13 = inverse_dist_azimuth_type::apply(lon1, lat1, lon3, lat3, spheroid);
612 Если (geometry::math::equals(res12.distance, c0))
614   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
615     Операция — std::cout << "Degenerate segment" << std::endl
616     Операция — std::cout << "distance between points=" << res13.distance << std::endl
619   Объявляет — auto const res = meridian_inverse::apply(lon1, lat1, lon3, lat3, spheroid);
621   Возвращает non_iterative_case(lon3, lat3, lon1, lat2, res.meridian ? res.distance : res13.distance)
626 Объявляет — CT const a312 = res13.azimuth - res12.azimuth;
629 Если (geometry::math::equals(a312, c0) && meridian_not_crossing_pole)
631   Объявляет — auto const minmax_elem = std::minmax(lat1, lat2);
633   Если (lat3 >= std::get<0>(minmax_elem) && lat3 <= std::get<1>(minmax_elem))
636     Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
637       Операция — std::cout << "Point on meridian segment" << std::endl
639     Возвращает non_iterative_case(lon3, lat3, lon3, lat3, c0)
643 Объявляет — CT const projection1 = cos( a312 ) * res13.distance / res12.distance;
645 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
646   Операция — std::cout << "a1=" << res12.azimuth * math::r2d<CT>() << std::endl
647   Операция — std::cout << "a13=" << res13.azimuth * math::r2d<CT>() << std::endl
648   Операция — std::cout << "a312=" << a312 * math::r2d<CT>() << std::endl
649   Операция — std::cout << "cos(a312)=" << cos(a312) << std::endl
650   Операция — std::cout << "projection 1=" << projection1 << std::endl
653 Если (projection1 < c0)
655   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
656     Операция — std::cout << "projection closer to p1" << std::endl
661   Возвращает non_iterative_case(lon3, lat3, lon1, lat1, spheroid)
664 Объявляет — auto const res23 = inverse_dist_azimuth_type::apply(lon2, lat2, lon3, lat3, spheroid);
666 Объявляет — CT const a321 = res23.azimuth - res12.reverse_azimuth + pi;
667 Объявляет — CT const projection2 = cos( a321 ) * res23.distance / res12.distance;
669 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
670   Операция — std::cout << "a21=" << res12.reverse_azimuth * math::r2d<CT>() << std::endl
672   Операция — std::cout << "a23=" << res23.azimuth * math::r2d<CT>() << std::endl
673   Операция — std::cout << "a321=" << a321 * math::r2d<CT>() << std::endl
674   Операция — std::cout << "cos(a321)=" << cos(a321) << std::endl
675   Операция — std::cout << "projection 2=" << projection2 << std::endl
678 Если (projection2 < c0)
680   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
681     Операция — std::cout << "projection closer to p2" << std::endl
685   Возвращает non_iterative_case(lon3, lat3, lon2, lat2, spheroid)
689 Операция — using point = geometry::model::point < CT, 2, geometry::cs::spherical_equatorial<geometry::radian> >;
696 Объявляет — point const p1(lon1, lat1);
697 Объявляет — point const p2(lon2, lat2);
698 Объявляет — point const p3(lon3, lat3);
700 Операция — using haversine_t = geometry::strategy::distance::haversine<CT>;
701 Операция — using cross_track_t = geometry::strategy::distance::cross_track<void, haversine_t>;
703 Объявляет — cross_track_t const cross_track(earth_radius);
704 Объявляет — CT const s34_sph = cross_track.apply(p3, p1, p2);
706 Объявляет — haversine_t const str(earth_radius);
707 Объявляет — CT const s13_sph = str.apply(p1, p3);
710 Объявляет — CT const cos_frac = cos(s13_sph / earth_radius) / cos(s34_sph / earth_radius);
711 Объявляет — CT const s14_sph = cos_frac >= 1 ? CT(0) : cos_frac <= -1 ? pi * earth_radius : acos(cos_frac) * earth_radius;
715 Объявляет — CT const a12_sph = geometry::formula::spherical_azimuth<>(lon1, lat1, lon2, lat2);
717 Объявляет — auto const res = geometry::formula::spherical_direct<true, false>(lon1, lat1, s14_sph, a12_sph, srs::sphere<CT>(earth_radius));
724 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GEOGRAPHIC_CROSS_TRACK
725   Операция — std::cout << "s34=" << s34_sph << std::endl
726   Операция — std::cout << "s13=" << res13.distance << std::endl
727   Операция — std::cout << "s14=" << s14_sph << std::endl
728   Операция — std::cout << "===============" << std::endl
733 Если (Bisection)
735   Вызывает bisection(lon1, lat1, lon2, lat2, lon3, lat3, spheroid, res12.distance/2, res12.azimuth, result)
738 Иначе
740   Объявляет — CT const s14_start = geometry::strategy::distance::geographic < FormulaPolicy, Spheroid, CT >::apply(lon1, lat1, res.lon2, res.lat2, spheroid);
747   Вызывает newton(lon1, lat1, lon2, lat2, lon3, lat3, spheroid, s14_start, res12.azimuth, result)
750 Возвращает result
```

<a id="sym-1656553"></a>

## boost::geometry::strategy::distance::geographic_cross_track::geographic_cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 784 · function

```
boost::geometry::strategy::distance::geographic_cross_track::geographic_cross_track(Spheroid const & spheroid=Spheroid ())
```

AST · строки 784–786

```
785 Инициализирует — : base_t(spheroid)
786 Пустое тело функции.
```

<a id="sym-1656554"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 919 · function

```
geographic_cross_track<FormulaPolicy,Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(geographic_cross_track<FormulaPolicy,Spheroid,CalculationType> const & strategy)
```

AST · строки 919–922

```
921 Возвращает strategy
```

<a id="sym-1656555"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 937 · function

```
detail::geographic_cross_track<FormulaPolicy,Spheroid,CalculationType,Bisection,EnableClosestPoint> boost::geometry::strategy::distance::services::get_comparable::apply(detail::geographic_cross_track<FormulaPolicy,Spheroid,CalculationType,Bisection,EnableClosestPoint> const & strategy)
```

AST · строки 937–940

```
939 Возвращает strategy
```

<a id="sym-1656556"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 962 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(geographic_cross_track<FormulaPolicy,Spheroid,CalculationType> const &,T const & distance)
```

AST · строки 962–965

```
964 Возвращает distance
```

<a id="sym-1656557"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track.hpp, строка 988 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(detail::geographic_cross_track<FormulaPolicy,Spheroid,CalculationType,Bisection,EnableClosestPoint> const &,T const & distance)
```

AST · строки 988–991

```
990 Возвращает distance
```

<a id="sym-1656558"></a>

## boost::geometry::strategy::distance::geographic_cross_track_box_box::geographic_cross_track_box_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_box_box.hpp, строка 95 · function

```
boost::geometry::strategy::distance::geographic_cross_track_box_box::geographic_cross_track_box_box(Spheroid const & spheroid=Spheroid ())
```

AST · строки 95–97

```
96 Инициализирует — : m_spheroid(spheroid)
97 Пустое тело функции.
```

<a id="sym-1656559"></a>

## boost::geometry::strategy::distance::geographic_cross_track_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_box_box.hpp, строка 101 · function

```
return_type<Box1,Box2>::type boost::geometry::strategy::distance::geographic_cross_track_box_box::apply(Box1 const & box1,Box2 const & box2) const
```

AST с фрагментами · строки 101–121

```
116 Операция — typedef typename return_type<Box1, Box2>::type return_type;
117 Возвращает details::cross_track_box_box_generic <return_type>::apply(box1, box2, typename distance_pp_strategy::type(m_spheroid), typename distance_ps_strategy::type(m_spheroid))
```

<a id="sym-1656560"></a>

## boost::geometry::strategy::distance::geographic_cross_track_box_box::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_box_box.hpp, строка 123 · function

```
Spheroid boost::geometry::strategy::distance::geographic_cross_track_box_box::model() const
```

AST · строки 123–126

```
125 Возвращает m_spheroid
```

<a id="sym-1656561"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_box_box.hpp, строка 169 · function

```
geographic_cross_track_box_box<FormulaPolicy,Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(geographic_cross_track_box_box<FormulaPolicy,Spheroid,CalculationType> const & str)
```

AST · строки 169–172

```
171 Возвращает str
```

<a id="sym-1656562"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_box_box.hpp, строка 192 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(this_strategy const &,T const & distance)
```

AST · строки 192–195

```
194 Возвращает static_cast<return_type>(distance)
```

<a id="sym-1656563"></a>

## boost::geometry::strategy::distance::geographic_cross_track_point_box::geographic_cross_track_point_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_point_box.hpp, строка 77 · function

```
boost::geometry::strategy::distance::geographic_cross_track_point_box::geographic_cross_track_point_box(Spheroid const & spheroid=Spheroid ())
```

AST · строки 77–79

```
78 Инициализирует — : m_spheroid(spheroid)
79 Пустое тело функции.
```

<a id="sym-1656564"></a>

## boost::geometry::strategy::distance::geographic_cross_track_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_point_box.hpp, строка 83 · function

```
return_type<Point,Box>::type boost::geometry::strategy::distance::geographic_cross_track_point_box::apply(Point const & point,Box const & box) const
```

AST с фрагментами · строки 83–102

```
97 Операция — typedef typename return_type<Point, Box>::type return_type;
99 Возвращает details::cross_track_point_box_generic <return_type>::apply(point, box, typename distance_ps_strategy::type(m_spheroid))
```

<a id="sym-1656565"></a>

## boost::geometry::strategy::distance::geographic_cross_track_point_box::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_point_box.hpp, строка 104 · function

```
Spheroid boost::geometry::strategy::distance::geographic_cross_track_point_box::model() const
```

AST · строки 104–107

```
106 Возвращает m_spheroid
```

<a id="sym-1656566"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_point_box.hpp, строка 165 · function

```
geographic_cross_track_point_box<Strategy,Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(geographic_cross_track_point_box<Strategy,Spheroid,CalculationType> const & str)
```

AST · строки 165–168

```
167 Возвращает str
```

<a id="sym-1656567"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_cross_track_point_box.hpp, строка 188 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(this_strategy const & strategy,T const & distance)
```

AST · строки 188–195

```
191 Вызывает result_from_distance < Strategy, P, point_type_t<Box> >::apply(strategy, distance)
```

<a id="sym-1656568"></a>

## boost::geometry::strategy::distance::karney::karney

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_karney.hpp, строка 52 · function

```
boost::geometry::strategy::distance::karney::karney()
```

AST · строки 52–54

```
53 Инициализирует — : base_type()
54 Пустое тело функции.
```

<a id="sym-1656569"></a>

## boost::geometry::strategy::distance::karney::karney

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_karney.hpp, строка 56 · function

```
boost::geometry::strategy::distance::karney::karney(Spheroid const & spheroid)
```

AST · строки 56–58

```
57 Инициализирует — : base_type(spheroid)
58 Пустое тело функции.
```

<a id="sym-1656570"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_karney.hpp, строка 88 · function

```
karney<Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(karney<Spheroid,CalculationType> const & input)
```

AST · строки 88–91

```
90 Возвращает input
```

<a id="sym-1656571"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_karney.hpp, строка 99 · function

```
return_type<karney<Spheroid,CalculationType>,P1,P2>::type boost::geometry::strategy::distance::services::result_from_distance::apply(karney<Spheroid,CalculationType> const &,T const & value)
```

AST · строки 99–102

```
101 Возвращает value
```

<a id="sym-1656572"></a>

## boost::geometry::strategy::distance::geographic_segment_box::geographic_segment_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 65 · function

```
boost::geometry::strategy::distance::geographic_segment_box::geographic_segment_box(Spheroid const & spheroid=Spheroid ())
```

AST · строки 65–67

```
66 Инициализирует — : m_spheroid(spheroid)
67 Пустое тело функции.
```

<a id="sym-1656573"></a>

## boost::geometry::strategy::distance::geographic_segment_box::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 69 · function

```
Spheroid boost::geometry::strategy::distance::geographic_segment_box::model() const
```

AST · строки 69–72

```
71 Возвращает m_spheroid
```

<a id="sym-1656574"></a>

## boost::geometry::strategy::distance::geographic_segment_box::segment_below_of_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 82 · function

```
ReturnType boost::geometry::strategy::distance::geographic_segment_box::segment_below_of_box(SegmentPoint const & p0,SegmentPoint const & p1,BoxPoint const & top_left,BoxPoint const & top_right,BoxPoint const & bottom_left,BoxPoint const & bottom_right,Strategies const & strategies) const
```

AST · строки 82–96

```
90 Возвращает generic_segment_box::segment_below_of_box < LessEqual, ReturnType >(p0,p1,top_left,top_right,bottom_left,bottom_right, strategies)
```

<a id="sym-1656575"></a>

## boost::geometry::strategy::distance::geographic_segment_box::mirror

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 99 · function

```
void boost::geometry::strategy::distance::geographic_segment_box::mirror(SPoint & p0,SPoint & p1,BPoint & bottom_left,BPoint & bottom_right,BPoint & top_left,BPoint & top_right)
```

Передаёт управление generic_segment_box::mirror с аргументами p0, p1, bottom_left, bottom_right, top_left, top_right. Сам вызов записан как отдельная инструкция.

AST · строки 99–110

```
107 Вызывает generic_segment_box::mirror(p0, p1, bottom_left, bottom_right, top_left, top_right)
```

<a id="sym-1656576"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 209 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(geographic_segment_box<FormulaPolicy,Spheroid,CalculationType> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает comparable_type()
```

<a id="sym-1656577"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 233 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(geographic_segment_box<FormulaPolicy> const &,T const & distance)
```

AST · строки 233–236

```
235 Возвращает distance
```

<a id="sym-1656578"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_segment_box.hpp, строка 257 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(geographic_segment_box<FormulaPolicy,Spheroid,CalculationType> const &,T const & distance)
```

AST · строки 257–260

```
259 Возвращает distance
```

<a id="sym-1656579"></a>

## boost::geometry::strategy::distance::thomas::thomas

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_thomas.hpp, строка 57 · function

```
boost::geometry::strategy::distance::thomas::thomas()
```

AST · строки 57–59

```
58 Инициализирует — : base_type()
59 Пустое тело функции.
```

<a id="sym-1656580"></a>

## boost::geometry::strategy::distance::thomas::thomas

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_thomas.hpp, строка 61 · function

```
boost::geometry::strategy::distance::thomas::thomas(Spheroid const & spheroid)
```

AST · строки 61–63

```
62 Инициализирует — : base_type(spheroid)
63 Пустое тело функции.
```

<a id="sym-1656581"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_thomas.hpp, строка 93 · function

```
thomas<Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(thomas<Spheroid,CalculationType> const & input)
```

AST · строки 93–96

```
95 Возвращает input
```

<a id="sym-1656582"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_thomas.hpp, строка 104 · function

```
return_type<thomas<Spheroid,CalculationType>,P1,P2>::type boost::geometry::strategy::distance::services::result_from_distance::apply(thomas<Spheroid,CalculationType> const &,T const & value)
```

AST · строки 104–107

```
106 Возвращает value
```

<a id="sym-1656583"></a>

## boost::geometry::strategy::distance::vincenty::vincenty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_vincenty.hpp, строка 59 · function

```
boost::geometry::strategy::distance::vincenty::vincenty()
```

AST · строки 59–61

```
60 Инициализирует — : base_type()
61 Пустое тело функции.
```

<a id="sym-1656584"></a>

## boost::geometry::strategy::distance::vincenty::vincenty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_vincenty.hpp, строка 63 · function

```
boost::geometry::strategy::distance::vincenty::vincenty(Spheroid const & spheroid)
```

AST · строки 63–65

```
64 Инициализирует — : base_type(spheroid)
65 Пустое тело функции.
```

<a id="sym-1656585"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_vincenty.hpp, строка 95 · function

```
vincenty<Spheroid,CalculationType> boost::geometry::strategy::distance::services::get_comparable::apply(vincenty<Spheroid,CalculationType> const & input)
```

AST · строки 95–98

```
97 Возвращает input
```

<a id="sym-1656586"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/distance_vincenty.hpp, строка 106 · function

```
return_type<vincenty<Spheroid,CalculationType>,P1,P2>::type boost::geometry::strategy::distance::services::result_from_distance::apply(vincenty<Spheroid,CalculationType> const &,T const & value)
```

AST · строки 106–109

```
108 Возвращает value
```

<a id="sym-1656587"></a>

## boost::geometry::strategy::intersection::geographic_segments::segment_intersection_info::calculate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 89 · function

```
void boost::geometry::strategy::intersection::geographic_segments::segment_intersection_info::calculate(Point & point,Segment1 const & a,Segment2 const & b) const
```

AST · строки 89–113

```
91 Если (ip_flag == ipi_inters)
94   Вызывает set_from_radian<0>(point, lon)
95   Вызывает set_from_radian<1>(point, lat)
97 Иначе
97   Если (ip_flag == ipi_at_a1)
99     Вызывает detail::assign_point_from_index<0>(a, point)
101   Иначе
101     Если (ip_flag == ipi_at_a2)
103       Вызывает detail::assign_point_from_index<1>(a, point)
105     Иначе
105       Если (ip_flag == ipi_at_b1)
107         Вызывает detail::assign_point_from_index<0>(b, point)
109       Иначе
111         Вызывает detail::assign_point_from_index<1>(b, point)
```

<a id="sym-1656588"></a>

## boost::geometry::strategy::intersection::geographic_segments::geographic_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 122 · function

```
boost::geometry::strategy::intersection::geographic_segments::geographic_segments(Spheroid const & spheroid=Spheroid ())
```

AST · строки 122–124

```
123 Инициализирует — : m_spheroid(spheroid)
124 Пустое тело функции.
```

<a id="sym-1656589"></a>

## boost::geometry::strategy::intersection::geographic_segments::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 126 · function

```
Spheroid boost::geometry::strategy::intersection::geographic_segments::model() const
```

AST · строки 126–129

```
128 Возвращает m_spheroid
```

<a id="sym-1656590"></a>

## boost::geometry::strategy::intersection::geographic_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 138 · function

```
Policy::return_type boost::geometry::strategy::intersection::geographic_segments::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,Policy const &) const
```

AST · строки 138–177

```
142 Операция — typedef typename UniqueSubRange1::point_type point1_type;
143 Операция — typedef typename UniqueSubRange2::point_type point2_type;
144 Операция — typedef model::referring_segment<point1_type const> segment_type1;
145 Операция — typedef model::referring_segment<point2_type const> segment_type2;
147 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<point1_type>) )
148 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<point2_type>) )
161 Объявляет — point1_type const& p0 = range_p.at(0);
162 Объявляет — point1_type const& p1 = range_p.at(1);
163 Объявляет — point2_type const& q0 = range_q.at(0);
164 Объявляет — point2_type const& q1 = range_q.at(1);
166 Объявляет — bool const is_p_reversed = get<1>(p0) > get<1>(p1);
167 Объявляет — bool const is_q_reversed = get<1>(q0) > get<1>(q1);
170 Возвращает apply<Policy>(segment_type1(p0, p1), segment_type2(q0, q1), (is_p_reversed ? p1 : p0), (is_p_reversed ? p0 : p1), (is_q_reversed ? q1 : q0), (is_q_reversed ? q0 : q1), is_p_reversed, is_q_reversed)
```

<a id="sym-1656591"></a>

## boost::geometry::strategy::intersection::geographic_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 189 · function

```
Policy::return_type boost::geometry::strategy::intersection::geographic_segments::apply(Segment1 const & a,Segment2 const & b,Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const & b2,bool is_a_reversed,bool is_b_reversed) const
```

AST · строки 189–503

```
194 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstSegment<Segment1>) )
195 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstSegment<Segment2>) )
197 Операция — typedef typename select_calculation_type <Segment1, Segment2, CalculationType>::type calc_t;
200 Операция — typedef srs::spheroid<calc_t> spheroid_type;
202 Объявляет — static const calc_t c0 = 0;
205 Объявляет — spheroid_type spheroid = formula::unit_spheroid<spheroid_type>(m_spheroid);
208 Объявляет — bool a_is_point = equals_point_point(a1, a2);
209 Объявляет — bool b_is_point = equals_point_point(b1, b2);
211 Если (a_is_point && b_is_point)
213   Возвращает equals_point_point(a1, b2) ? Policy::degenerate(a, true) : Policy::disjoint()
219 Объявляет — calc_t const a1_lon = get_as_radian<0>(a1);
220 Объявляет — calc_t const a1_lat = get_as_radian<1>(a1);
221 Объявляет — calc_t const a2_lon = get_as_radian<0>(a2);
222 Объявляет — calc_t const a2_lat = get_as_radian<1>(a2);
223 Объявляет — calc_t const b1_lon = get_as_radian<0>(b1);
224 Объявляет — calc_t const b1_lat = get_as_radian<1>(b1);
225 Объявляет — calc_t const b2_lon = get_as_radian<0>(b2);
226 Объявляет — calc_t const b2_lat = get_as_radian<1>(b2);
228 Объявляет — side_info sides;
234 Операция — typedef typename FormulaPolicy::template inverse<calc_t, true, true, false, false, false> inverse_dist_azi;
235 Операция — typedef typename inverse_dist_azi::result_type inverse_result;
239 Объявляет — bool is_equal_a1_b1 = equals_point_point(a1, b1);
240 Объявляет — bool is_equal_a2_b1 = equals_point_point(a2, b1);
241 Объявляет — bool degen_neq_coords = false;
243 Объявляет — inverse_result res_b1_b2, res_b1_a1, res_b1_a2;
244 Если (! b_is_point)
246   Записывает в res_b1_b2 значение inverse_dist_azi::apply(b1_lon, b1_lat, b2_lon, b2_lat, spheroid)
247   Если (math::equals(res_b1_b2.distance, c0))
249     Записывает в b_is_point значение true
250     Записывает в degen_neq_coords значение true
252   Иначе
254     Записывает в res_b1_a1 значение inverse_dist_azi::apply(b1_lon, b1_lat, a1_lon, a1_lat, spheroid)
255     Если (math::equals(res_b1_a1.distance, c0))
257       Записывает в is_equal_a1_b1 значение true
259     Записывает в res_b1_a2 значение inverse_dist_azi::apply(b1_lon, b1_lat, a2_lon, a2_lat, spheroid)
260     Если (math::equals(res_b1_a2.distance, c0))
262       Записывает в is_equal_a2_b1 значение true
264     Операция — sides.set<0>(is_equal_a1_b1 ? 0 : formula::azimuth_side_value(res_b1_a1.azimuth, res_b1_b2.azimuth), is_equal_a2_b1 ? 0 : formula::azimuth_side_value(res_b1_a2.azimuth, res_b1_b2.azimuth))
266     Если (sides.same<0>())
269       Возвращает Policy::disjoint()
274 Объявляет — bool is_equal_a1_b2 = equals_point_point(a1, b2);
276 Объявляет — inverse_result res_a1_a2, res_a1_b1, res_a1_b2;
277 Если (! a_is_point)
279   Записывает в res_a1_a2 значение inverse_dist_azi::apply(a1_lon, a1_lat, a2_lon, a2_lat, spheroid)
280   Если (math::equals(res_a1_a2.distance, c0))
282     Записывает в a_is_point значение true
283     Записывает в degen_neq_coords значение true
285   Иначе
287     Записывает в res_a1_b1 значение inverse_dist_azi::apply(a1_lon, a1_lat, b1_lon, b1_lat, spheroid)
288     Если (math::equals(res_a1_b1.distance, c0))
290       Записывает в is_equal_a1_b1 значение true
292     Записывает в res_a1_b2 значение inverse_dist_azi::apply(a1_lon, a1_lat, b2_lon, b2_lat, spheroid)
293     Если (math::equals(res_a1_b2.distance, c0))
295       Записывает в is_equal_a1_b2 значение true
297     Операция — sides.set<1>(is_equal_a1_b1 ? 0 : formula::azimuth_side_value(res_a1_b1.azimuth, res_a1_a2.azimuth), is_equal_a1_b2 ? 0 : formula::azimuth_side_value(res_a1_b2.azimuth, res_a1_a2.azimuth))
299     Если (sides.same<1>())
302       Возвращает Policy::disjoint()
307 Если (a_is_point && b_is_point)
309   Возвращает is_equal_a1_b2 ? Policy::degenerate(a, true) : Policy::disjoint()
318 Объявляет — bool collinear = sides.collinear();
320 Если (! collinear)
326   Если (sides.get<0, 0>() == 0 && sides.get<0, 1>() == 0)
328     Записывает в collinear значение true
329     Операция — sides.set<1>(0, 0)
331   Иначе
331     Если (sides.get<1, 0>() == 0 && sides.get<1, 1>() == 0)
333       Записывает в collinear значение true
334       Операция — sides.set<0>(0, 0)
338 Если (collinear)
340   Если (a_is_point)
342     Возвращает collinear_one_degenerated<Policy, calc_t>(a, true, b1, b2, a1, a2, res_b1_b2, res_b1_a1, res_b1_a2, is_b_reversed, degen_neq_coords)
344   Иначе
344     Если (b_is_point)
346       Возвращает collinear_one_degenerated<Policy, calc_t>(b, false, a1, a2, b1, b2, res_a1_a2, res_a1_b1, res_a1_b2, is_a_reversed, degen_neq_coords)
348     Иначе
350       Объявляет — calc_t dist_a1_a2, dist_a1_b1, dist_a1_b2;
351       Объявляет — calc_t dist_b1_b2, dist_b1_a1, dist_b1_a2;
353       Если (res_a1_a2.distance <= res_b1_b2.distance)
355         Вызывает calculate_collinear_data(a1, a2, b1, b2, res_a1_a2, res_a1_b1, res_a1_b2, dist_a1_a2, dist_a1_b1)
356         Вызывает calculate_collinear_data(a1, a2, b2, b1, res_a1_a2, res_a1_b2, res_a1_b1, dist_a1_a2, dist_a1_b2)
357         Записывает в dist_b1_b2 значение dist_a1_b2 - dist_a1_b1
358         Записывает в dist_b1_a1 значение -dist_a1_b1
359         Записывает в dist_b1_a2 значение dist_a1_a2 - dist_a1_b1
361       Иначе
363         Вызывает calculate_collinear_data(b1, b2, a1, a2, res_b1_b2, res_b1_a1, res_b1_a2, dist_b1_b2, dist_b1_a1)
364         Вызывает calculate_collinear_data(b1, b2, a2, a1, res_b1_b2, res_b1_a2, res_b1_a1, dist_b1_b2, dist_b1_a2)
365         Записывает в dist_a1_a2 значение dist_b1_a2 - dist_b1_a1
366         Записывает в dist_a1_b1 значение -dist_b1_a1
367         Записывает в dist_a1_b2 значение dist_b1_b2 - dist_b1_a1
371       Объявляет — int a1_on_b = position_value(c0, dist_a1_b1, dist_a1_b2);
372       Объявляет — int a2_on_b = position_value(dist_a1_a2, dist_a1_b1, dist_a1_b2);
373       Объявляет — int b1_on_a = position_value(c0, dist_b1_a1, dist_b1_a2);
374       Объявляет — int b2_on_a = position_value(dist_b1_b2, dist_b1_a1, dist_b1_a2);
376       Если ((a1_on_b < 1 && a2_on_b < 1) || (a1_on_b > 3 && a2_on_b > 3))
378         Возвращает Policy::disjoint()
381       Если (a1_on_b == 1)
383         Записывает в dist_b1_a1 значение 0
384         Записывает в dist_a1_b1 значение 0
386       Иначе
386         Если (a1_on_b == 3)
388           Записывает в dist_b1_a1 значение dist_b1_b2
389           Записывает в dist_a1_b2 значение 0
392       Если (a2_on_b == 1)
394         Записывает в dist_b1_a2 значение 0
395         Записывает в dist_a1_b1 значение dist_a1_a2
397       Иначе
397         Если (a2_on_b == 3)
399           Записывает в dist_b1_a2 значение dist_b1_b2
400           Записывает в dist_a1_b2 значение dist_a1_a2
403       Объявляет — bool opposite = ! same_direction(res_a1_a2.azimuth, res_b1_b2.azimuth);
406       Если (is_a_reversed)
409         Записывает в opposite значение ! opposite
411         Вызывает std::swap(a1_on_b, a2_on_b)
412         Записывает в b1_on_a значение 4 - b1_on_a
413         Записывает в b2_on_a значение 4 - b2_on_a
415         Вызывает std::swap(dist_b1_a1, dist_b1_a2)
416         Записывает в dist_a1_b1 значение dist_a1_a2 - dist_a1_b1
417         Записывает в dist_a1_b2 значение dist_a1_a2 - dist_a1_b2
419       Если (is_b_reversed)
422         Записывает в opposite значение ! opposite
424         Записывает в a1_on_b значение 4 - a1_on_b
425         Записывает в a2_on_b значение 4 - a2_on_b
426         Вызывает std::swap(b1_on_a, b2_on_a)
428         Записывает в dist_b1_a1 значение dist_b1_b2 - dist_b1_a1
429         Записывает в dist_b1_a2 значение dist_b1_b2 - dist_b1_a2
430         Вызывает std::swap(dist_a1_b1, dist_a1_b2)
433       Объявляет — segment_ratio<calc_t> ra_from(dist_b1_a1, dist_b1_b2);
434       Объявляет — segment_ratio<calc_t> ra_to(dist_b1_a2, dist_b1_b2);
435       Объявляет — segment_ratio<calc_t> rb_from(dist_a1_b1, dist_a1_a2);
436       Объявляет — segment_ratio<calc_t> rb_to(dist_a1_b2, dist_a1_a2);
438       Возвращает Policy::segments_collinear(a, b, opposite, a1_on_b, a2_on_b, b1_on_a, b2_on_a, ra_from, ra_to, rb_from, rb_to)
443 Иначе
445   Если (a_is_point || b_is_point)
447     Возвращает Policy::disjoint()
450   Объявляет — calc_t lon = 0, lat = 0;
451   Объявляет — intersection_point_flag ip_flag;
452   Объявляет — calc_t dist_a1_a2, dist_a1_i1, dist_b1_b2, dist_b1_i1;
453   Если (calculate_ip_data(a1, a2, b1, b2, a1_lon, a1_lat, a2_lon, a2_lat, b1_lon, b1_lat, b2_lon, b2_lat, res_a1_a2, res_a1_b1, res_a1_b2, res_b1_b2, res_b1_a1, res_b1_a2, sides, spheroid, lon, lat, dist_a1_a2, dist_a1_i1, dist_b1_b2, dist_b1_i1, ip_flag))
464     Если (is_a_reversed)
467       Вызывает sides_reverse_segment<0>(sides)
469       Записывает в dist_a1_i1 значение dist_a1_a2 - dist_a1_i1
471       Вызывает ip_flag_reverse_segment(ip_flag, ipi_at_a1, ipi_at_a2)
473     Если (is_b_reversed)
476       Вызывает sides_reverse_segment<1>(sides)
478       Записывает в dist_b1_i1 значение dist_b1_b2 - dist_b1_i1
480       Вызывает ip_flag_reverse_segment(ip_flag, ipi_at_b1, ipi_at_b2)
484     Объявляет — segment_intersection_info < calc_t, segment_ratio<calc_t> > sinfo;
490     Записывает в sinfo.lon значение lon
491     Записывает в sinfo.lat значение lat
492     Вызывает sinfo.ra.assign(dist_a1_i1, dist_a1_a2)
493     Вызывает sinfo.rb.assign(dist_b1_i1, dist_b1_b2)
494     Записывает в sinfo.ip_flag значение ip_flag
496     Возвращает Policy::segments_crosses(sides, sinfo, a, b)
498   Иначе
500     Возвращает Policy::disjoint()
```

<a id="sym-1656592"></a>

## boost::geometry::strategy::intersection::geographic_segments::collinear_one_degenerated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 507 · function

```
Policy::return_type boost::geometry::strategy::intersection::geographic_segments::collinear_one_degenerated(Segment const & segment,bool degenerated_a,Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const & b2,ResultInverse const & res_a1_a2,ResultInverse const & res_a1_b1,ResultInverse const & res_a1_b2,bool is_other_reversed,bool degen_neq_coords)
```

AST · строки 507–530

```
516 Объявляет — CalcT dist_1_2, dist_1_o;
517 Если (! calculate_collinear_data(a1, a2, b1, b2, res_a1_a2, res_a1_b1, res_a1_b2, dist_1_2, dist_1_o, degen_neq_coords))
519   Возвращает Policy::disjoint()
523 Если (is_other_reversed)
526   Записывает в dist_1_o значение dist_1_2 - dist_1_o
529 Возвращает Policy::one_degenerate(segment, segment_ratio<CalcT>(dist_1_o, dist_1_2), degenerated_a)
```

<a id="sym-1656593"></a>

## boost::geometry::strategy::intersection::geographic_segments::calculate_collinear_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 535 · function

```
bool boost::geometry::strategy::intersection::geographic_segments::calculate_collinear_data(Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const &,ResultInverse const & res_a1_a2,ResultInverse const & res_a1_b1,ResultInverse const & res_a1_b2,CalcT & dist_a1_a2,CalcT & dist_a1_b1,bool degen_neq_coords=false)
```

AST · строки 535–583

```
544 Записывает в dist_a1_a2 значение res_a1_a2.distance
546 Записывает в dist_a1_b1 значение res_a1_b1.distance
547 Если (! same_direction(res_a1_b1.azimuth, res_a1_a2.azimuth))
549   Записывает в dist_a1_b1 значение -dist_a1_b1
553 Если (is_endpoint_equal(dist_a1_b1, a1, b1))
555   Записывает в dist_a1_b1 значение 0
556   Возвращает true
559 Иначе
559   Если (is_endpoint_equal(dist_a1_a2 - dist_a1_b1, a2, b1))
561     Записывает в dist_a1_b1 значение dist_a1_a2
562     Возвращает true
566 Если (degen_neq_coords)
568   Объявляет — static CalcT const c0 = 0;
569   Если (math::equals(res_a1_b2.distance, c0))
571     Записывает в dist_a1_b1 значение 0
572     Возвращает true
574   Иначе
574     Если (math::equals(dist_a1_a2 - res_a1_b2.distance, c0))
576       Записывает в dist_a1_b1 значение dist_a1_a2
577       Возвращает true
582 Возвращает segment_ratio<CalcT>(dist_a1_b1, dist_a1_a2).on_segment()
```

<a id="sym-1656594"></a>

## boost::geometry::strategy::intersection::geographic_segments::calculate_ip_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 586 · function

```
bool boost::geometry::strategy::intersection::geographic_segments::calculate_ip_data(Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const & b2,CalcT const & a1_lon,CalcT const & a1_lat,CalcT const & a2_lon,CalcT const & a2_lat,CalcT const & b1_lon,CalcT const & b1_lat,CalcT const & b2_lon,CalcT const & b2_lat,ResultInverse const & res_a1_a2,ResultInverse const & res_a1_b1,ResultInverse const & res_a1_b2,ResultInverse const & res_b1_b2,ResultInverse const & res_b1_a1,ResultInverse const & res_b1_a2,side_info const & sides,Spheroid_ const & spheroid,CalcT & lon,CalcT & lat,CalcT & dist_a1_a2,CalcT & dist_a1_ip,CalcT & dist_b1_b2,CalcT & dist_b1_ip,intersection_point_flag & ip_flag)
```

AST · строки 586–807

```
605 Записывает в dist_a1_a2 значение res_a1_a2.distance
606 Записывает в dist_b1_b2 значение res_b1_b2.distance
609 Если (equals_point_point(a1, b1))
611   Записывает в lon значение a1_lon
612   Записывает в lat значение a1_lat
613   Записывает в dist_a1_ip значение 0
614   Записывает в dist_b1_ip значение 0
615   Записывает в ip_flag значение ipi_at_a1
616   Возвращает true
618 Иначе
618   Если (equals_point_point(a1, b2))
620     Записывает в lon значение a1_lon
621     Записывает в lat значение a1_lat
622     Записывает в dist_a1_ip значение 0
623     Записывает в dist_b1_ip значение dist_b1_b2
624     Записывает в ip_flag значение ipi_at_a1
625     Возвращает true
627   Иначе
627     Если (equals_point_point(a2, b1))
629       Записывает в lon значение a2_lon
630       Записывает в lat значение a2_lat
631       Записывает в dist_a1_ip значение dist_a1_a2
632       Записывает в dist_b1_ip значение 0
633       Записывает в ip_flag значение ipi_at_a2
634       Возвращает true
636     Иначе
636       Если (equals_point_point(a2, b2))
638         Записывает в lon значение a2_lon
639         Записывает в lat значение a2_lat
640         Записывает в dist_a1_ip значение dist_a1_a2
641         Записывает в dist_b1_ip значение dist_b1_b2
642         Записывает в ip_flag значение ipi_at_a2
643         Возвращает true
648 Если (sides.template get<0, 0>() == 0)
650   Если (res_b1_a1.distance <= res_b1_b2.distance && same_direction(res_b1_a1.azimuth, res_b1_b2.azimuth))
653     Записывает в lon значение a1_lon
654     Записывает в lat значение a1_lat
655     Записывает в dist_a1_ip значение 0
656     Записывает в dist_b1_ip значение res_b1_a1.distance
657     Записывает в ip_flag значение ipi_at_a1
658     Возвращает true
660   Иначе
662     Возвращает false
665 Иначе
665   Если (sides.template get<0, 1>() == 0)
667     Если (res_b1_a2.distance <= res_b1_b2.distance && same_direction(res_b1_a2.azimuth, res_b1_b2.azimuth))
670       Записывает в lon значение a2_lon
671       Записывает в lat значение a2_lat
672       Записывает в dist_a1_ip значение res_a1_a2.distance
673       Записывает в dist_b1_ip значение res_b1_a2.distance
674       Записывает в ip_flag значение ipi_at_a2
675       Возвращает true
677     Иначе
679       Возвращает false
682   Иначе
682     Если (sides.template get<1, 0>() == 0)
684       Если (res_a1_b1.distance <= res_a1_a2.distance && same_direction(res_a1_b1.azimuth, res_a1_a2.azimuth))
687         Записывает в lon значение b1_lon
688         Записывает в lat значение b1_lat
689         Записывает в dist_a1_ip значение res_a1_b1.distance
690         Записывает в dist_b1_ip значение 0
691         Записывает в ip_flag значение ipi_at_b1
692         Возвращает true
694       Иначе
696         Возвращает false
699     Иначе
699       Если (sides.template get<1, 1>() == 0)
701         Если (res_a1_b2.distance <= res_a1_a2.distance && same_direction(res_a1_b2.azimuth, res_a1_a2.azimuth))
704           Записывает в lon значение b2_lon
705           Записывает в lat значение b2_lat
706           Записывает в dist_a1_ip значение res_a1_b2.distance
707           Записывает в dist_b1_ip значение res_b1_b2.distance
708           Записывает в ip_flag значение ipi_at_b2
709           Возвращает true
711         Иначе
713           Возвращает false
721 Объявляет — bool const ok = formula::sjoberg_intersection<CalcT, FormulaPolicy::template inverse, Order> ::apply(a1_lon, a1_lat, a2_lon, a2_lat, res_a1_a2.azimuth, b1_lon, b1_lat, b2_lon, b2_lat, res_b1_b2.azimuth, lon, lat, spheroid);
726 Если (! ok)
728   Возвращает false
731 Операция — typedef typename FormulaPolicy::template inverse<CalcT, true, true, false, false, false> inverse_dist_azi;
732 Операция — typedef typename inverse_dist_azi::result_type inverse_result;
734 Объявляет — inverse_result const res_a1_ip = inverse_dist_azi::apply(a1_lon, a1_lat, lon, lat, spheroid);
735 Записывает в dist_a1_ip значение res_a1_ip.distance
736 Если (! same_direction(res_a1_ip.azimuth, res_a1_a2.azimuth))
738   Записывает в dist_a1_ip значение -dist_a1_ip
741 Объявляет — bool is_on_a = segment_ratio<CalcT>(dist_a1_ip, dist_a1_a2).on_segment();
743 Объявляет — bool is_on_a1 = math::equals(lon, a1_lon) && math::equals(lat, a1_lat);
744 Объявляет — bool is_on_a2 = math::equals(lon, a2_lon) && math::equals(lat, a2_lat);
746 Если (! (is_on_a || is_on_a1 || is_on_a2))
748   Возвращает false
751 Объявляет — inverse_result const res_b1_ip = inverse_dist_azi::apply(b1_lon, b1_lat, lon, lat, spheroid);
752 Записывает в dist_b1_ip значение res_b1_ip.distance
753 Если (! same_direction(res_b1_ip.azimuth, res_b1_b2.azimuth))
755   Записывает в dist_b1_ip значение -dist_b1_ip
758 Объявляет — bool is_on_b = segment_ratio<CalcT>(dist_b1_ip, dist_b1_b2).on_segment();
760 Объявляет — bool is_on_b1 = math::equals(lon, b1_lon) && math::equals(lat, b1_lat);
761 Объявляет — bool is_on_b2 = math::equals(lon, b2_lon) && math::equals(lat, b2_lat);
763 Если (! (is_on_b || is_on_b1 || is_on_b2))
765   Возвращает false
768 Операция — typedef typename FormulaPolicy::template inverse<CalcT, true, false, false, false, false> inverse_dist;
770 Записывает в ip_flag значение ipi_inters
772 Если (is_on_b1)
774   Записывает в lon значение b1_lon
775   Записывает в lat значение b1_lat
776   Записывает в dist_a1_ip значение inverse_dist::apply(a1_lon, a1_lat, lon, lat, spheroid).distance
777   Записывает в dist_b1_ip значение 0
778   Записывает в ip_flag значение ipi_at_b1
780 Иначе
780   Если (is_on_b2)
782     Записывает в lon значение b2_lon
783     Записывает в lat значение b2_lat
784     Записывает в dist_a1_ip значение inverse_dist::apply(a1_lon, a1_lat, lon, lat, spheroid).distance
785     Записывает в dist_b1_ip значение res_b1_b2.distance
786     Записывает в ip_flag значение ipi_at_b2
789 Если (is_on_a1)
791   Записывает в lon значение a1_lon
792   Записывает в lat значение a1_lat
793   Записывает в dist_a1_ip значение 0
794   Записывает в dist_b1_ip значение inverse_dist::apply(b1_lon, b1_lat, lon, lat, spheroid).distance
795   Записывает в ip_flag значение ipi_at_a1
797 Иначе
797   Если (is_on_a2)
799     Записывает в lon значение a2_lon
800     Записывает в lat значение a2_lat
801     Записывает в dist_a1_ip значение res_a1_a2.distance
802     Записывает в dist_b1_ip значение inverse_dist::apply(b1_lon, b1_lat, lon, lat, spheroid).distance
803     Записывает в ip_flag значение ipi_at_a2
806 Возвращает true
```

<a id="sym-1656595"></a>

## boost::geometry::strategy::intersection::geographic_segments::is_endpoint_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 810 · function

```
bool boost::geometry::strategy::intersection::geographic_segments::is_endpoint_equal(CalcT const & dist,P1 const & ai,P2 const & b1)
```

AST · строки 810–815

```
813 Объявляет — static CalcT const c0 = 0;
814 Возвращает is_near(dist) && (math::equals(dist, c0) || equals_point_point(ai, b1))
```

<a id="sym-1656596"></a>

## boost::geometry::strategy::intersection::geographic_segments::is_near

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 818 · function

```
bool boost::geometry::strategy::intersection::geographic_segments::is_near(CalcT const & dist)
```

AST · строки 818–823

```
821 Объявляет — CalcT const small_number = CalcT(std::is_same<CalcT, float>::value ? 0.0001 : 0.00000001);
822 Возвращает math::abs(dist) <= small_number
```

<a id="sym-1656597"></a>

## boost::geometry::strategy::intersection::geographic_segments::position_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 826 · function

```
int boost::geometry::strategy::intersection::geographic_segments::position_value(ProjCoord1 const & ca1,ProjCoord2 const & cb1,ProjCoord2 const & cb2)
```

AST · строки 826–841

```
832 Возвращает math::equals(ca1, cb1) ? 1 : math::equals(ca1, cb2) ? 3 : cb1 < cb2 ? ( ca1 < cb1 ? 0 : ca1 > cb2 ? 4 : 2 ) : ( ca1 > cb1 ? 0 : ca1 < cb2 ? 4 : 2 )
```

<a id="sym-1656598"></a>

## boost::geometry::strategy::intersection::geographic_segments::same_direction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 844 · function

```
bool boost::geometry::strategy::intersection::geographic_segments::same_direction(CalcT const & azimuth1,CalcT const & azimuth2)
```

AST · строки 844–849

```
847 Объявляет — CalcT const angle_diff = math::longitude_distance_signed<radian>(azimuth1, azimuth2);
848 Возвращает math::abs(angle_diff) <= math::half_pi<CalcT>()
```

<a id="sym-1656599"></a>

## boost::geometry::strategy::intersection::geographic_segments::sides_reverse_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 852 · function

```
void boost::geometry::strategy::intersection::geographic_segments::sides_reverse_segment(side_info & sides)
```

AST · строки 852–862

```
855 Объявляет — int a1_wrt_b = sides.template get<Which, 0>();
856 Объявляет — int a2_wrt_b = sides.template get<Which, 1>();
857 Вызывает std::swap(a1_wrt_b, a2_wrt_b)
858 Вызывает sides.template set<Which>(a1_wrt_b, a2_wrt_b)
859 Объявляет — int b1_wrt_a = sides.template get<1 - Which, 0>();
860 Объявляет — int b2_wrt_a = sides.template get<1 - Which, 1>();
861 Вызывает sides.template set<1 - Which>(-b1_wrt_a, -b2_wrt_a)
```

<a id="sym-1656600"></a>

## boost::geometry::strategy::intersection::geographic_segments::ip_flag_reverse_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 864 · function

```
void boost::geometry::strategy::intersection::geographic_segments::ip_flag_reverse_segment(intersection_point_flag & ip_flag,intersection_point_flag const & ipi_at_p1,intersection_point_flag const & ipi_at_p2)
```

AST · строки 864–871

```
868 Записывает в ip_flag значение ip_flag == ipi_at_p1 ? ipi_at_p2 : ip_flag == ipi_at_p2 ? ipi_at_p1 : ip_flag
```

<a id="sym-1656601"></a>

## boost::geometry::strategy::intersection::geographic_segments::equals_point_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection.hpp, строка 874 · function

```
bool boost::geometry::strategy::intersection::geographic_segments::equals_point_point(Point1 const & point1,Point2 const & point2)
```

Возвращает результат strategy::within::spherical_point_point::apply с аргументами point1, point2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает strategy::within::spherical_point_point::apply(point1, point2)
```

<a id="sym-1656602"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::great_elliptic_segments_calc_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 31 · function

```
boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::great_elliptic_segments_calc_policy(Spheroid const & spheroid=Spheroid ())
```

AST · строки 31–33

```
32 Инициализирует — : m_spheroid(spheroid)
33 Пустое тело функции.
```

<a id="sym-1656603"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::from_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 36 · function

```
Point boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::from_cart3d(Point3d const & point_3d) const
```

AST · строки 36–39

```
38 Возвращает formula::cart3d_to_geo<Point>(point_3d, m_spheroid)
```

<a id="sym-1656604"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 42 · function

```
Point3d boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::to_cart3d(Point const & point) const
```

AST · строки 42–45

```
44 Возвращает formula::geo_to_cart3d<Point3d>(point, m_spheroid)
```

<a id="sym-1656605"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 55 · function

```
boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::plane(Point3d const & p1,Point3d const & p2)
```

AST · строки 55–57

```
56 Инициализирует — : normal(cross_product(p1, p2))
57 Пустое тело функции.
```

<a id="sym-1656606"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 59 · function

```
int boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::side_value(Point3d const & pt) const
```

Возвращает результат formula::sph_side_value с аргументами normal, pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает formula::sph_side_value(normal, pt)
```

<a id="sym-1656607"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::cos_angle_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 64 · function

```
coord_t boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::cos_angle_between(Point3d const & p1,Point3d const & p2) const
```

AST · строки 64–72

```
66 Объявляет — Point3d v1 = p1;
67 Вызывает detail::vec_normalize(v1)
68 Объявляет — Point3d v2 = p2;
69 Вызывает detail::vec_normalize(v2)
71 Возвращает dot_product(v1, v2)
```

<a id="sym-1656608"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::cos_angle_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 74 · function

```
coord_t boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::plane::cos_angle_between(Point3d const & p1,Point3d const & p2,bool & is_forward) const
```

AST · строки 74–85

```
76 Объявляет — coord_t const c0 = 0;
78 Объявляет — Point3d v1 = p1;
79 Вызывает detail::vec_normalize(v1)
80 Объявляет — Point3d v2 = p2;
81 Вызывает detail::vec_normalize(v2)
83 Записывает в is_forward значение dot_product(normal, cross_product(v1, v2)) >= c0
84 Возвращает dot_product(v1, v2)
```

<a id="sym-1656609"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::get_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 91 · function

```
plane<Point3d> boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::get_plane(Point3d const & p1,Point3d const & p2) const
```

AST · строки 91–94

```
93 Возвращает plane<Point3d>(p1, p2)
```

<a id="sym-1656610"></a>

## boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::intersection_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 97 · function

```
bool boost::geometry::strategy::intersection::great_elliptic_segments_calc_policy::intersection_points(plane<Point3d> const & plane1,plane<Point3d> const & plane2,Point3d & ip1,Point3d & ip2) const
```

AST · строки 97–113

```
101 Операция — using coord_t = coordinate_type_t<Point3d>;
103 Объявляет — Point3d id = cross_product(plane1.normal, plane2.normal);
107 Записывает в ip1 значение formula::projected_to_surface(id, m_spheroid)
109 Записывает в ip2 значение ip1
110 Вызывает multiply_value(ip2, coord_t(-1))
112 Возвращает true
```

<a id="sym-1656611"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::experimental_elliptic_segments_calc_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 122 · function

```
boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::experimental_elliptic_segments_calc_policy(Spheroid const & spheroid=Spheroid ())
```

AST · строки 122–124

```
123 Инициализирует — : m_spheroid(spheroid)
124 Пустое тело функции.
```

<a id="sym-1656612"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::from_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 127 · function

```
Point boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::from_cart3d(Point3d const & point_3d) const
```

AST · строки 127–130

```
129 Возвращает formula::cart3d_to_geo<Point>(point_3d, m_spheroid)
```

<a id="sym-1656613"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 133 · function

```
Point3d boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::to_cart3d(Point const & point) const
```

AST · строки 133–136

```
135 Возвращает formula::geo_to_cart3d<Point3d>(point, m_spheroid)
```

<a id="sym-1656614"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 146 · function

```
boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::plane(Point3d const & p1,Point3d const & p2,Spheroid const & spheroid)
```

AST · строки 146–150

```
147 Инициализирует — : m_spheroid(spheroid)
149 Вызывает formula::experimental_elliptic_plane(p1, p2, origin, normal, m_spheroid)
```

<a id="sym-1656615"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 152 · function

```
int boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::side_value(Point3d const & pt) const
```

Возвращает результат formula::elliptic_side_value с аргументами origin, normal, pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает formula::elliptic_side_value(origin, normal, pt)
```

<a id="sym-1656616"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::cos_angle_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 157 · function

```
coord_t boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::cos_angle_between(Point3d const & p1,Point3d const & p2) const
```

AST · строки 157–162

```
159 Объявляет — Point3d const v1 = normalized_vec(p1);
160 Объявляет — Point3d const v2 = normalized_vec(p2);
161 Возвращает dot_product(v1, v2)
```

<a id="sym-1656617"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::cos_angle_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 164 · function

```
coord_t boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::cos_angle_between(Point3d const & p1,Point3d const & p2,bool & is_forward) const
```

AST · строки 164–173

```
166 Объявляет — coord_t const c0 = 0;
168 Объявляет — Point3d const v1 = normalized_vec(p1);
169 Объявляет — Point3d const v2 = normalized_vec(p2);
171 Записывает в is_forward значение dot_product(normal, cross_product(v1, v2)) >= c0
172 Возвращает dot_product(v1, v2)
```

<a id="sym-1656618"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::normalized_vec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 179 · function

```
Point3d boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::plane::normalized_vec(Point3d const & p) const
```

AST · строки 179–185

```
181 Объявляет — Point3d v = p;
182 Вызывает subtract_point(v, origin)
183 Вызывает detail::vec_normalize(v)
184 Возвращает v
```

<a id="sym-1656619"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::get_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 191 · function

```
plane<Point3d> boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::get_plane(Point3d const & p1,Point3d const & p2) const
```

AST · строки 191–194

```
193 Возвращает plane<Point3d>(p1, p2, m_spheroid)
```

<a id="sym-1656620"></a>

## boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::intersection_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/intersection_elliptic.hpp, строка 197 · function

```
bool boost::geometry::strategy::intersection::experimental_elliptic_segments_calc_policy::intersection_points(plane<Point3d> const & plane1,plane<Point3d> const & plane2,Point3d & ip1,Point3d & ip2) const
```

Возвращает результат formula::planes_spheroid_intersection с аргументами plane1.origin, plane1.normal, plane2.origin, plane2.normal, ip1, ip2, m_spheroid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–204

```
201 Возвращает formula::planes_spheroid_intersection(plane1.origin, plane1.normal, plane2.origin, plane2.normal, ip1, ip2, m_spheroid)
```

<a id="sym-1656621"></a>

## boost::geometry::strategy::line_interpolate::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/line_interpolate.hpp, строка 53 · prototype

```
boost::geometry::strategy::line_interpolate::geographic::geographic()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656622"></a>

## boost::geometry::strategy::line_interpolate::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/line_interpolate.hpp, строка 55 · function

```
boost::geometry::strategy::line_interpolate::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 55–57

```
56 Инициализирует — : m_spheroid(spheroid)
57 Пустое тело функции.
```

<a id="sym-1656623"></a>

## boost::geometry::strategy::line_interpolate::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/line_interpolate.hpp, строка 60 · function

```
void boost::geometry::strategy::line_interpolate::geographic::apply(Point const & p0,Point const & p1,Fraction const & fraction,Point & p,Distance const & distance) const
```

AST · строки 60–89

```
66 Операция — typedef typename select_calculation_type_alt < CalculationType, Point >::type calc_t;
72 Операция — typedef typename FormulaPolicy::template inverse <calc_t, false, true, false, false, false> inverse_t;
75 Объявляет — calc_t azimuth = inverse_t::apply(get_as_radian<0>(p0), get_as_radian<1>(p0), get_as_radian<0>(p1), get_as_radian<1>(p1), m_spheroid).azimuth;
79 Операция — typedef typename FormulaPolicy::template direct <calc_t, true, false, false, false> direct_t;
82 Объявляет — typename direct_t::result_type dir_r = direct_t::apply(get_as_radian<0>(p0), get_as_radian<1>(p0), distance * fraction, azimuth, m_spheroid);
87 Вызывает set_from_radian<0>(p, dir_r.lon2)
88 Вызывает set_from_radian<1>(p, dir_r.lat2)
```

<a id="sym-1656624"></a>

## boost::geometry::strategy::line_interpolate::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/line_interpolate.hpp, строка 91 · function

```
Spheroid boost::geometry::strategy::line_interpolate::geographic::model() const
```

AST · строки 91–94

```
93 Возвращает m_spheroid
```

<a id="sym-1656625"></a>

## boost::geometry::strategy::side::detail::mapper::mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 51 · function

```
boost::geometry::strategy::side::detail::mapper::mapper(Spheroid const &)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1656626"></a>

## boost::geometry::strategy::side::detail::mapper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 54 · function

```
CalculationType const & boost::geometry::strategy::side::detail::mapper::apply(CalculationType const & lat)
```

Границы Ctags · строки 54–57

```
56 Возвращает lat
```

<a id="sym-1656627"></a>

## boost::geometry::strategy::side::detail::mapper::mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 68 · function

```
boost::geometry::strategy::side::detail::mapper::mapper(Spheroid const & spheroid)
```

AST · строки 68–73

```
70 Объявляет — fraction_type const a = geometry::get_radius<0>(spheroid);
71 Объявляет — fraction_type const b = geometry::get_radius<2>(spheroid);
72 Записывает в b_div_a значение b / a
```

<a id="sym-1656628"></a>

## boost::geometry::strategy::side::detail::mapper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 76 · function

```
CalculationType boost::geometry::strategy::side::detail::mapper::apply(CalculationType const & lat) const
```

AST · строки 76–79

```
78 Возвращает atan(static_cast<CalculationType>(b_div_a) * tan(lat))
```

<a id="sym-1656629"></a>

## boost::geometry::strategy::side::detail::mapper::mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 92 · function

```
boost::geometry::strategy::side::detail::mapper::mapper(Spheroid const & spheroid)
```

AST · строки 92–98

```
94 Объявляет — fraction_type const a = geometry::get_radius<0>(spheroid);
95 Объявляет — fraction_type const b = geometry::get_radius<2>(spheroid);
96 Записывает в sqr_b_div_a значение b / a
97 Обновляет sqr_b_div_a операцией *= с sqr_b_div_a
```

<a id="sym-1656630"></a>

## boost::geometry::strategy::side::detail::mapper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 101 · function

```
CalculationType boost::geometry::strategy::side::detail::mapper::apply(CalculationType const & lat) const
```

AST · строки 101–104

```
103 Возвращает atan(static_cast<CalculationType>(sqr_b_div_a) * tan(lat))
```

<a id="sym-1656631"></a>

## boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 130 · function

```
boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula()
```

AST · строки 130–132

```
131 Инициализирует — : m_mapper(Spheroid())
132 Пустое тело функции.
```

<a id="sym-1656632"></a>

## boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 134 · function

```
boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula(Spheroid const & spheroid)
```

AST · строки 134–136

```
135 Инициализирует — : m_mapper(spheroid)
136 Пустое тело функции.
```

<a id="sym-1656633"></a>

## boost::geometry::strategy::side::mapping_spherical_side_formula::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 139 · function

```
int boost::geometry::strategy::side::mapping_spherical_side_formula::apply(P1 const & p1,P2 const & p2,P const & p) const
```

AST · строки 139–158

```
141 Операция — typedef typename promote_floating_point < typename select_calculation_type_alt < CalculationType, P1, P2, P >::type >::type calculation_type;
150 Объявляет — calculation_type lon1 = get_as_radian<0>(p1);
151 Объявляет — calculation_type lat1 = m_mapper.template apply<calculation_type>(get_as_radian<1>(p1));
152 Объявляет — calculation_type lon2 = get_as_radian<0>(p2);
153 Объявляет — calculation_type lat2 = m_mapper.template apply<calculation_type>(get_as_radian<1>(p2));
154 Объявляет — calculation_type lon = get_as_radian<0>(p);
155 Объявляет — calculation_type lat = m_mapper.template apply<calculation_type>(get_as_radian<1>(p));
157 Возвращает detail::spherical_side_formula(lon1, lat1, lon2, lat2, lon, lat)
```

<a id="sym-1656634"></a>

## boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 171 · function

```
boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1656635"></a>

## boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 172 · function

```
boost::geometry::strategy::side::mapping_spherical_side_formula::mapping_spherical_side_formula(Spheroid const &)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1656636"></a>

## boost::geometry::strategy::side::mapping_spherical_side_formula::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/mapping_ssf.hpp, строка 175 · function

```
int boost::geometry::strategy::side::mapping_spherical_side_formula::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 175–178

```
177 Возвращает spherical_side_formula<CalculationType>::apply(p1, p2, p)
```

<a id="sym-1656637"></a>

## boost::geometry::strategy::within::geographic_winding::geographic_winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_in_poly_winding.hpp, строка 61 · function

```
boost::geometry::strategy::within::geographic_winding::geographic_winding()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1656638"></a>

## boost::geometry::strategy::within::geographic_winding::geographic_winding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_in_poly_winding.hpp, строка 64 · function

```
boost::geometry::strategy::within::geographic_winding::geographic_winding(Spheroid const & model)
```

AST · строки 64–66

```
65 Инициализирует — : base_t(model)
66 Пустое тело функции.
```

<a id="sym-1656639"></a>

## boost::geometry::strategy::within::geographic_winding::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_in_poly_winding.hpp, строка 68 · function

```
Spheroid const & boost::geometry::strategy::within::geographic_winding::model() const
```

Возвращает результат base_t::m_side_strategy.model без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–71

```
70 Возвращает base_t::m_side_strategy.model()
```

<a id="sym-1656640"></a>

## boost::geometry::strategy::point_order::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_order.hpp, строка 51 · function

```
boost::geometry::strategy::point_order::geographic::geographic()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-1656641"></a>

## boost::geometry::strategy::point_order::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_order.hpp, строка 54 · function

```
boost::geometry::strategy::point_order::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 54–56

```
55 Инициализирует — : m_spheroid(spheroid)
56 Пустое тело функции.
```

<a id="sym-1656642"></a>

## boost::geometry::strategy::point_order::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_order.hpp, строка 59 · function

```
bool boost::geometry::strategy::point_order::geographic::apply(Point const & p1,Point const & p2,typename result_type<Point>::type & azi,typename result_type<Point>::type & razi) const
```

AST · строки 59–83

```
63 Операция — typedef typename result_type<Point>::type calc_t;
65 Если (equals_point_point(p1, p2))
67   Возвращает false
70 Объявляет — formula::result_inverse<calc_t> res = FormulaPolicy::template inverse < calc_t, false, true, true, false, false >::apply(geometry::get_as_radian<0>(p1), geometry::get_as_radian<1>(p1), geometry::get_as_radian<0>(p2), geometry::get_as_radian<1>(p2), m_spheroid);
79 Записывает в azi значение res.azimuth
80 Записывает в razi значение res.reverse_azimuth
82 Возвращает true
```

<a id="sym-1656643"></a>

## boost::geometry::strategy::point_order::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_order.hpp, строка 87 · function

```
result_type<Point>::type boost::geometry::strategy::point_order::geographic::apply(Point const &,Point const &,Point const &,typename result_type<Point>::type const & azi1,typename result_type<Point>::type const & azi2) const
```

AST · строки 87–93

```
92 Возвращает math::longitude_distance_signed<radian>(azi1, azi2)
```

<a id="sym-1656644"></a>

## boost::geometry::strategy::point_order::geographic::equals_point_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/point_order.hpp, строка 97 · function

```
bool boost::geometry::strategy::point_order::geographic::equals_point_point(Point const & p0,Point const & p1)
```

Возвращает результат strategy::within::spherical_point_point::apply с аргументами p0, p1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает strategy::within::spherical_point_point::apply(p0, p1)
```

<a id="sym-1656645"></a>

## boost::geometry::strategy::side::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side.hpp, строка 70 · prototype

```
boost::geometry::strategy::side::geographic::geographic()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656646"></a>

## boost::geometry::strategy::side::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side.hpp, строка 72 · function

```
boost::geometry::strategy::side::geographic::geographic(Spheroid const & model)
```

AST · строки 72–74

```
73 Инициализирует — : m_model(model)
74 Пустое тело функции.
```

<a id="sym-1656647"></a>

## boost::geometry::strategy::side::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side.hpp, строка 77 · function

```
int boost::geometry::strategy::side::geographic::apply(P1 const & p1,P2 const & p2,P const & p) const
```

AST · строки 77–103

```
79 Операция — typedef strategy::within::spherical_point_point equals_point_point_strategy_type;
80 Если (equals_point_point_strategy_type::apply(p, p1) || equals_point_point_strategy_type::apply(p, p2) || equals_point_point_strategy_type::apply(p1, p2))
84   Возвращает 0
87 Операция — typedef typename promote_floating_point < typename select_calculation_type_alt < CalculationType, P1, P2, P >::type >::type calc_t;
96 Операция — typedef typename FormulaPolicy::template inverse <calc_t, false, true, false, false, false> inverse_formula;
99 Объявляет — calc_t a1p = azimuth<calc_t, inverse_formula>(p1, p, m_model);
100 Объявляет — calc_t a12 = azimuth<calc_t, inverse_formula>(p1, p2, m_model);
102 Возвращает formula::azimuth_side_value(a1p, a12)
```

<a id="sym-1656648"></a>

## boost::geometry::strategy::side::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side.hpp, строка 105 · function

```
Spheroid const & boost::geometry::strategy::side::geographic::model() const
```

Границы Ctags · строки 105–108

```
107 Возвращает m_model
```

<a id="sym-1656649"></a>

## boost::geometry::strategy::side::geographic::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side.hpp, строка 116 · function

```
ResultType boost::geometry::strategy::side::geographic::azimuth(Point1 const & point1,Point2 const & point2,ModelT const & model)
```

AST · строки 116–124

```
119 Возвращает InverseFormulaType::apply(get_as_radian<0>(point1), get_as_radian<1>(point1), get_as_radian<0>(point2), get_as_radian<1>(point2), model).azimuth
```

<a id="sym-1656650"></a>

## boost::geometry::strategy::side::andoyer::andoyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side_andoyer.hpp, строка 46 · function

```
boost::geometry::strategy::side::andoyer::andoyer()
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-1656651"></a>

## boost::geometry::strategy::side::andoyer::andoyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side_andoyer.hpp, строка 49 · function

```
boost::geometry::strategy::side::andoyer::andoyer(Spheroid const & model)
```

AST · строки 49–51

```
50 Инициализирует — : base_t(model)
51 Пустое тело функции.
```

<a id="sym-1656652"></a>

## boost::geometry::strategy::side::thomas::thomas

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side_thomas.hpp, строка 46 · function

```
boost::geometry::strategy::side::thomas::thomas()
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-1656653"></a>

## boost::geometry::strategy::side::thomas::thomas

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side_thomas.hpp, строка 49 · function

```
boost::geometry::strategy::side::thomas::thomas(Spheroid const & model)
```

AST · строки 49–51

```
50 Инициализирует — : base_t(model)
51 Пустое тело функции.
```

<a id="sym-1656654"></a>

## boost::geometry::strategy::side::vincenty::vincenty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side_vincenty.hpp, строка 46 · function

```
boost::geometry::strategy::side::vincenty::vincenty()
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-1656655"></a>

## boost::geometry::strategy::side::vincenty::vincenty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/geographic/side_vincenty.hpp, строка 49 · function

```
boost::geometry::strategy::side::vincenty::vincenty(Spheroid const & model)
```

AST · строки 49–51

```
50 Инициализирует — : base_t(model)
51 Пустое тело функции.
```

<a id="sym-1656656"></a>

## boost::geometry::strategies::index::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/index/geographic.hpp, строка 37 · prototype

```
boost::geometry::strategies::index::geographic::geographic()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656657"></a>

## boost::geometry::strategies::index::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/index/geographic.hpp, строка 39 · function

```
boost::geometry::strategies::index::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 39–41

```
40 Инициализирует — : base_t(spheroid)
41 Пустое тело функции.
```

<a id="sym-1656658"></a>

## boost::geometry::strategies::index::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/index/spherical.hpp, строка 39 · prototype

```
boost::geometry::strategies::index::detail::spherical::spherical()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656659"></a>

## boost::geometry::strategies::index::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/index/spherical.hpp, строка 42 · function

```
boost::geometry::strategies::index::detail::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 42–44

```
43 Инициализирует — : base_t(radius_or_sphere)
44 Пустое тело функции.
```

<a id="sym-1656660"></a>

## boost::geometry::fraction_type::fraction_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/intersection_result.hpp, строка 32 · function

```
boost::geometry::fraction_type::fraction_type()
```

AST · строки 32–34

```
33 Инициализирует — : initialized(false)
34 Пустое тело функции.
```

<a id="sym-1656661"></a>

## boost::geometry::fraction_type::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/intersection_result.hpp, строка 37 · function

```
void boost::geometry::fraction_type::assign(Info const & info)
```

AST · строки 37–42

```
39 Записывает в initialized значение true
40 Записывает в ra значение info.ra
41 Записывает в rb значение info.rb
```

<a id="sym-1656662"></a>

## boost::geometry::fraction_type::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/intersection_result.hpp, строка 44 · function

```
void boost::geometry::fraction_type::assign(SegmentRatio const & a,SegmentRatio const & b)
```

AST · строки 44–49

```
46 Записывает в initialized значение true
47 Записывает в ra значение a
48 Записывает в rb значение b
```

<a id="sym-1656663"></a>

## boost::geometry::segment_intersection_points::segment_intersection_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/intersection_result.hpp, строка 72 · function

```
boost::geometry::segment_intersection_points::segment_intersection_points()
```

AST · строки 72–74

```
73 Инициализирует — : count(0)
74 Пустое тело функции.
```

<a id="sym-1656664"></a>

## boost::geometry::strategies::io::cartesian::point_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/cartesian.hpp, строка 33 · function

```
auto boost::geometry::strategies::io::cartesian::point_order()
```

AST · строки 33–36

```
35 Возвращает strategy::point_order::cartesian<CalculationType>()
```

<a id="sym-1656665"></a>

## boost::geometry::strategies::io::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/cartesian.hpp, строка 39 · function

```
auto boost::geometry::strategies::io::cartesian::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::cartesian_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–47

```
46 Возвращает strategy::within::cartesian_point_point()
```

<a id="sym-1656666"></a>

## boost::geometry::strategies::io::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/cartesian.hpp, строка 50 · function

```
auto boost::geometry::strategies::io::cartesian::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr)
```

AST · строки 50–59

```
58 Возвращает strategy::within::cartesian_winding<void, void, CalculationType>()
```

<a id="sym-1656667"></a>

## boost::geometry::strategies::io::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/geographic.hpp, строка 40 · prototype

```
boost::geometry::strategies::io::geographic::geographic()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656668"></a>

## boost::geometry::strategies::io::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/geographic.hpp, строка 42 · function

```
boost::geometry::strategies::io::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 42–44

```
43 Инициализирует — : base_t(spheroid)
44 Пустое тело функции.
```

<a id="sym-1656669"></a>

## boost::geometry::strategies::io::geographic::point_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/geographic.hpp, строка 46 · function

```
auto boost::geometry::strategies::io::geographic::point_order() const
```

AST · строки 46–52

```
48 Возвращает strategy::point_order::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656670"></a>

## boost::geometry::strategies::io::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/geographic.hpp, строка 55 · function

```
auto boost::geometry::strategies::io::geographic::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–63

```
62 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656671"></a>

## boost::geometry::strategies::io::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/geographic.hpp, строка 66 · function

```
auto boost::geometry::strategies::io::geographic::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr) const
```

AST · строки 66–79

```
74 Возвращает strategy::within::geographic_winding < void, void, FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656672"></a>

## boost::geometry::strategies::io::spherical::point_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/spherical.hpp, строка 33 · function

```
auto boost::geometry::strategies::io::spherical::point_order()
```

AST · строки 33–36

```
35 Возвращает strategy::point_order::spherical<CalculationType>()
```

<a id="sym-1656673"></a>

## boost::geometry::strategies::io::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/spherical.hpp, строка 39 · function

```
auto boost::geometry::strategies::io::spherical::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–47

```
46 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656674"></a>

## boost::geometry::strategies::io::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/io/spherical.hpp, строка 50 · function

```
auto boost::geometry::strategies::io::spherical::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr)
```

AST · строки 50–59

```
58 Возвращает strategy::within::spherical_winding<void, void, CalculationType>()
```

<a id="sym-1656675"></a>

## boost::geometry::strategies::is_convex::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/is_convex/cartesian.hpp, строка 44 · function

```
auto boost::geometry::strategies::is_convex::services::strategy_converter::get(strategy::side::side_robust<CT> const &)
```

AST · строки 44–47

```
46 Возвращает strategies::is_convex::cartesian<CT>()
```

<a id="sym-1656676"></a>

## boost::geometry::strategies::is_convex::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/is_convex/cartesian.hpp, строка 53 · function

```
auto boost::geometry::strategies::is_convex::services::strategy_converter::get(strategy::side::side_by_triangle<CT> const &)
```

AST · строки 53–56

```
55 Возвращает strategies::is_convex::cartesian<CT>()
```

<a id="sym-1656677"></a>

## boost::geometry::strategies::is_convex::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/is_convex/geographic.hpp, строка 47 · function

```
auto boost::geometry::strategies::is_convex::services::strategy_converter::get(strategy::side::geographic<FP,S,CT> const & s)
```

AST · строки 47–50

```
49 Возвращает strategies::is_convex::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656678"></a>

## boost::geometry::strategies::is_convex::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/is_convex/spherical.hpp, строка 42 · function

```
auto boost::geometry::strategies::is_convex::services::strategy_converter::get(strategy::side::spherical_side_formula<CT> const &)
```

AST · строки 42–45

```
44 Возвращает strategies::is_convex::spherical<CT>()
```

<a id="sym-1656679"></a>

## boost::geometry::strategies::length::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/cartesian.hpp, строка 34 · function

```
auto boost::geometry::strategies::length::cartesian::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 34–38

```
37 Возвращает strategy::distance::pythagoras<CalculationType>()
```

<a id="sym-1656680"></a>

## boost::geometry::strategies::length::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/cartesian.hpp, строка 55 · function

```
auto boost::geometry::strategies::length::services::strategy_converter::get(strategy::distance::pythagoras<CT> const &)
```

AST · строки 55–58

```
57 Возвращает strategies::length::cartesian<CT>()
```

<a id="sym-1656681"></a>

## boost::geometry::strategies::length::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 43 · prototype

```
boost::geometry::strategies::length::geographic::geographic()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656682"></a>

## boost::geometry::strategies::length::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 45 · function

```
boost::geometry::strategies::length::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 45–47

```
46 Инициализирует — : base_t(spheroid)
47 Пустое тело функции.
```

<a id="sym-1656683"></a>

## boost::geometry::strategies::length::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 50 · function

```
auto boost::geometry::strategies::length::geographic::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 50–57

```
53 Возвращает strategy::distance::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656684"></a>

## boost::geometry::strategies::length::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 74 · function

```
auto boost::geometry::strategies::length::services::strategy_converter::get(strategy::distance::geographic<FP,S,CT> const & s)
```

AST · строки 74–77

```
76 Возвращает strategies::length::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656685"></a>

## boost::geometry::strategies::length::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 83 · function

```
auto boost::geometry::strategies::length::services::strategy_converter::get(strategy::distance::andoyer<S,CT> const & s)
```

AST · строки 83–86

```
85 Возвращает strategies::length::geographic<strategy::andoyer, S, CT>(s.model())
```

<a id="sym-1656686"></a>

## boost::geometry::strategies::length::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 92 · function

```
auto boost::geometry::strategies::length::services::strategy_converter::get(strategy::distance::thomas<S,CT> const & s)
```

AST · строки 92–95

```
94 Возвращает strategies::length::geographic<strategy::thomas, S, CT>(s.model())
```

<a id="sym-1656687"></a>

## boost::geometry::strategies::length::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/geographic.hpp, строка 101 · function

```
auto boost::geometry::strategies::length::services::strategy_converter::get(strategy::distance::vincenty<S,CT> const & s)
```

AST · строки 101–104

```
103 Возвращает strategies::length::geographic<strategy::vincenty, S, CT>(s.model())
```

<a id="sym-1656688"></a>

## boost::geometry::strategies::length::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/spherical.hpp, строка 38 · prototype

```
boost::geometry::strategies::length::spherical::spherical()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656689"></a>

## boost::geometry::strategies::length::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/spherical.hpp, строка 41 · function

```
boost::geometry::strategies::length::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 41–43

```
42 Инициализирует — : base_t(radius_or_sphere)
43 Пустое тело функции.
```

<a id="sym-1656690"></a>

## boost::geometry::strategies::length::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/spherical.hpp, строка 46 · function

```
auto boost::geometry::strategies::length::spherical::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 46–53

```
49 Возвращает strategy::distance::haversine < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656691"></a>

## boost::geometry::strategies::length::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/length/spherical.hpp, строка 70 · function

```
auto boost::geometry::strategies::length::services::strategy_converter::get(strategy::distance::haversine<R,CT> const & s)
```

AST · строки 70–73

```
72 Возвращает strategies::length::spherical<R, CT>(s.radius())
```

<a id="sym-1656692"></a>

## boost::geometry::strategies::line_interpolate::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/cartesian.hpp, строка 35 · function

```
auto boost::geometry::strategies::line_interpolate::cartesian::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 35–39

```
38 Возвращает strategy::distance::pythagoras<CalculationType>()
```

<a id="sym-1656693"></a>

## boost::geometry::strategies::line_interpolate::cartesian::line_interpolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/cartesian.hpp, строка 42 · function

```
auto boost::geometry::strategies::line_interpolate::cartesian::line_interpolate(Geometry const &)
```

AST · строки 42–45

```
44 Возвращает strategy::line_interpolate::cartesian<CalculationType>()
```

<a id="sym-1656694"></a>

## boost::geometry::strategies::line_interpolate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/cartesian.hpp, строка 62 · function

```
auto boost::geometry::strategies::line_interpolate::services::strategy_converter::get(strategy::line_interpolate::cartesian<CT,DS> const &)
```

AST · строки 62–65

```
64 Возвращает strategies::line_interpolate::cartesian<CT>()
```

<a id="sym-1656695"></a>

## boost::geometry::strategies::line_interpolate::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/geographic.hpp, строка 41 · prototype

```
boost::geometry::strategies::line_interpolate::geographic::geographic()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656696"></a>

## boost::geometry::strategies::line_interpolate::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/geographic.hpp, строка 43 · function

```
boost::geometry::strategies::line_interpolate::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 43–45

```
44 Инициализирует — : base_t(spheroid)
45 Пустое тело функции.
```

<a id="sym-1656697"></a>

## boost::geometry::strategies::line_interpolate::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/geographic.hpp, строка 48 · function

```
auto boost::geometry::strategies::line_interpolate::geographic::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 48–55

```
51 Возвращает strategy::distance::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656698"></a>

## boost::geometry::strategies::line_interpolate::geographic::line_interpolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/geographic.hpp, строка 58 · function

```
auto boost::geometry::strategies::line_interpolate::geographic::line_interpolate(Geometry const &) const
```

AST · строки 58–64

```
60 Возвращает strategy::line_interpolate::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656699"></a>

## boost::geometry::strategies::line_interpolate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/geographic.hpp, строка 81 · function

```
auto boost::geometry::strategies::line_interpolate::services::strategy_converter::get(strategy::line_interpolate::geographic<FP,S,CT> const & s)
```

AST · строки 81–84

```
83 Возвращает strategies::line_interpolate::geographic<FP, S, CT>(s.model())
```

<a id="sym-1656700"></a>

## boost::geometry::strategies::line_interpolate::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/spherical.hpp, строка 39 · prototype

```
boost::geometry::strategies::line_interpolate::spherical::spherical()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656701"></a>

## boost::geometry::strategies::line_interpolate::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/spherical.hpp, строка 42 · function

```
boost::geometry::strategies::line_interpolate::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 42–44

```
43 Инициализирует — : base_t(radius_or_sphere)
44 Пустое тело функции.
```

<a id="sym-1656702"></a>

## boost::geometry::strategies::line_interpolate::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/spherical.hpp, строка 47 · function

```
auto boost::geometry::strategies::line_interpolate::spherical::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 47–54

```
50 Возвращает strategy::distance::haversine < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656703"></a>

## boost::geometry::strategies::line_interpolate::spherical::line_interpolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/spherical.hpp, строка 57 · function

```
auto boost::geometry::strategies::line_interpolate::spherical::line_interpolate(Geometry const &) const
```

AST · строки 57–61

```
60 Возвращает strategy::line_interpolate::spherical<CalculationType>(base_t::radius())
```

<a id="sym-1656704"></a>

## boost::geometry::strategies::line_interpolate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/line_interpolate/spherical.hpp, строка 78 · function

```
auto boost::geometry::strategies::line_interpolate::services::strategy_converter::get(strategy::line_interpolate::spherical<CT,DS> const & s)
```

AST · строки 78–82

```
80 Операция — typedef typename strategy::line_interpolate::spherical<CT, DS>::radius_type radius_type;
81 Возвращает strategies::line_interpolate::spherical<radius_type, CT>(s.radius())
```

<a id="sym-1656705"></a>

## boost::geometry::strategy::normalize::detail::do_nothing::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 45 · function

```
void boost::geometry::strategy::normalize::detail::do_nothing::apply(GeometryIn const &,GeometryOut &)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1656706"></a>

## boost::geometry::strategy::normalize::detail::assign_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 55 · function

```
void boost::geometry::strategy::normalize::detail::assign_loop::apply(CoordinateType const & longitude,CoordinateType const & latitude,PointIn const & point_in,PointOut & point_out)
```

AST · строки 55–69

```
60 Вызывает geometry::set<Dimension>(point_out, util::numeric_cast < coordinate_type_t<PointOut> >(geometry::get<Dimension>(point_in)))
65 Вызывает assign_loop < Dimension + 1, DimensionCount >::apply(longitude, latitude, point_in, point_out)
```

<a id="sym-1656707"></a>

## boost::geometry::strategy::normalize::detail::assign_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 76 · function

```
void boost::geometry::strategy::normalize::detail::assign_loop::apply(CoordinateType const &,CoordinateType const &,PointIn const &,PointOut &)
```

AST · строки 76–81

```
80 Пустое тело функции.
```

<a id="sym-1656708"></a>

## boost::geometry::strategy::normalize::detail::assign_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 88 · function

```
void boost::geometry::strategy::normalize::detail::assign_loop::apply(CoordinateType const & longitude,CoordinateType const & latitude,PointIn const & point_in,PointOut & point_out)
```

AST · строки 88–99

```
93 Вызывает geometry::set<0>(point_out, util::numeric_cast<coordinate_type_t<PointOut>>(longitude))
95 Вызывает assign_loop < 1, DimensionCount >::apply(longitude, latitude, point_in, point_out)
```

<a id="sym-1656709"></a>

## boost::geometry::strategy::normalize::detail::assign_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 106 · function

```
void boost::geometry::strategy::normalize::detail::assign_loop::apply(CoordinateType const & longitude,CoordinateType const & latitude,PointIn const & point_in,PointOut & point_out)
```

AST · строки 106–120

```
111 Вызывает geometry::set<1>(point_out, util::numeric_cast < coordinate_type_t<PointOut> >(latitude))
116 Вызывает assign_loop < 2, DimensionCount >::apply(longitude, latitude, point_in, point_out)
```

<a id="sym-1656710"></a>

## boost::geometry::strategy::normalize::detail::normalize_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 127 · function

```
void boost::geometry::strategy::normalize::detail::normalize_point::apply(PointIn const & point_in,PointOut & point_out,bool exact=true)
```

AST · строки 127–145

```
129 Операция — using in_coordinate_type = coordinate_type_t<PointIn>;
131 Объявляет — in_coordinate_type longitude = geometry::get<0>(point_in);
132 Объявляет — in_coordinate_type latitude = geometry::get<1>(point_in);
134 Вызывает math::normalize_spheroidal_coordinates < typename geometry::detail::cs_angular_units<PointIn>::type, IsEquatorial, in_coordinate_type >(longitude, latitude, exact)
141 Вызывает assign_loop < 0, dimension<PointIn>::value >::apply(longitude, latitude, point_in, point_out)
```

<a id="sym-1656711"></a>

## boost::geometry::strategy::normalize::detail::normalize_box::apply_to_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 153 · function

```
void boost::geometry::strategy::normalize::detail::normalize_box::apply_to_coordinates(CoordinateInType & lon_min,CoordinateInType & lat_min,CoordinateInType & lon_max,CoordinateInType & lat_max,BoxIn const & box_in,BoxOut & box_out)
```

AST · строки 153–183

```
160 Объявляет — geometry::detail::indexed_point_view<BoxOut, min_corner> p_min_out(box_out);
161 Вызывает assign_loop < 0, dimension<BoxIn>::value >::apply(lon_min, lat_min, geometry::detail::indexed_point_view < BoxIn const, min_corner >(box_in), p_min_out)
172 Объявляет — geometry::detail::indexed_point_view<BoxOut, max_corner> p_max_out(box_out);
173 Вызывает assign_loop < 0, dimension<BoxIn>::value >::apply(lon_max, lat_max, geometry::detail::indexed_point_view < BoxIn const, max_corner >(box_in), p_max_out)
```

<a id="sym-1656712"></a>

## boost::geometry::strategy::normalize::detail::normalize_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 186 · function

```
void boost::geometry::strategy::normalize::detail::normalize_box::apply(BoxIn const & box_in,BoxOut & box_out)
```

AST · строки 186–207

```
188 Операция — using in_coordinate_type = coordinate_type_t<BoxIn>;
190 Объявляет — in_coordinate_type lon_min = geometry::get<min_corner, 0>(box_in);
191 Объявляет — in_coordinate_type lat_min = geometry::get<min_corner, 1>(box_in);
192 Объявляет — in_coordinate_type lon_max = geometry::get<max_corner, 0>(box_in);
193 Объявляет — in_coordinate_type lat_max = geometry::get<max_corner, 1>(box_in);
195 Вызывает math::normalize_spheroidal_box_coordinates < typename geometry::detail::cs_angular_units<BoxIn>::type, IsEquatorial, in_coordinate_type >(lon_min, lat_min, lon_max, lat_max)
202 Вызывает apply_to_coordinates < typename geometry::detail::cs_angular_units<BoxIn>::type, typename geometry::detail::cs_angular_units<BoxOut>::type >(lon_min, lat_min, lon_max, lat_max, box_in, box_out)
```

<a id="sym-1656713"></a>

## boost::geometry::strategy::normalize::spherical_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 225 · function

```
void boost::geometry::strategy::normalize::spherical_point::apply(PointIn const & point_in,PointOut & point_out,bool exact=true)
```

AST · строки 225–232

```
227 Вызывает detail::normalize_point < PointIn, PointOut, (! std::is_same<cs_tag_t<PointIn>, spherical_polar_tag>::value) >::apply(point_in, point_out, exact)
```

<a id="sym-1656714"></a>

## boost::geometry::strategy::normalize::spherical_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/normalize.hpp, строка 238 · function

```
void boost::geometry::strategy::normalize::spherical_box::apply(BoxIn const & box_in,BoxOut & box_out)
```

AST · строки 238–245

```
240 Вызывает detail::normalize_box < BoxIn, BoxOut, (! std::is_same<cs_tag_t<BoxIn>, spherical_polar_tag>::value) >::apply(box_in, box_out)
```

<a id="sym-1656715"></a>

## boost::geometry::strategies::relate::cartesian::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 53 · function

```
auto boost::geometry::strategies::relate::cartesian::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr)
```

AST · строки 53–57

```
56 Возвращает strategy::area::cartesian<CalculationType>()
```

<a id="sym-1656716"></a>

## boost::geometry::strategies::relate::cartesian::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 60 · function

```
auto boost::geometry::strategies::relate::cartesian::area(Geometry const &,std::enable_if_t<util::is_box<Geometry>::value> * =nullptr)
```

AST · строки 60–64

```
63 Возвращает strategy::area::cartesian_box<CalculationType>()
```

<a id="sym-1656717"></a>

## boost::geometry::strategies::relate::cartesian::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 69 · function

```
auto boost::geometry::strategies::relate::cartesian::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::covered_by::cartesian_point_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–77

```
76 Возвращает strategy::covered_by::cartesian_point_box()
```

<a id="sym-1656718"></a>

## boost::geometry::strategies::relate::cartesian::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 80 · function

```
auto boost::geometry::strategies::relate::cartesian::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::covered_by::cartesian_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–88

```
87 Возвращает strategy::covered_by::cartesian_box_box()
```

<a id="sym-1656719"></a>

## boost::geometry::strategies::relate::cartesian::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 93 · function

```
auto boost::geometry::strategies::relate::cartesian::disjoint(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::disjoint::cartesian_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–101

```
100 Возвращает strategy::disjoint::cartesian_box_box()
```

<a id="sym-1656720"></a>

## boost::geometry::strategies::relate::cartesian::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 104 · function

```
auto boost::geometry::strategies::relate::cartesian::disjoint(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_segment<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::disjoint::segment_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–113

```
112 Возвращает strategy::disjoint::segment_box()
```

<a id="sym-1656721"></a>

## boost::geometry::strategies::relate::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 118 · function

```
auto boost::geometry::strategies::relate::cartesian::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::cartesian_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–126

```
125 Возвращает strategy::within::cartesian_point_point()
```

<a id="sym-1656722"></a>

## boost::geometry::strategies::relate::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 129 · function

```
auto boost::geometry::strategies::relate::cartesian::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr)
```

AST · строки 129–138

```
137 Возвращает strategy::within::cartesian_winding<void, void, CalculationType>()
```

<a id="sym-1656723"></a>

## boost::geometry::strategies::relate::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 148 · function

```
auto boost::geometry::strategies::relate::cartesian::relate()
```

AST · строки 148–158

```
157 Возвращает strategy::intersection::cartesian_segments<CalculationType>()
```

<a id="sym-1656724"></a>

## boost::geometry::strategies::relate::cartesian::comparable_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 161 · function

```
auto boost::geometry::strategies::relate::cartesian::comparable_distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 161–165

```
164 Возвращает strategy::distance::comparable::pythagoras<CalculationType>()
```

<a id="sym-1656725"></a>

## boost::geometry::strategies::relate::cartesian::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 169 · function

```
auto boost::geometry::strategies::relate::cartesian::side()
```

AST · строки 169–175

```
171 Операция — using side_strategy_type = typename strategy::side::services::default_strategy <cartesian_tag, CalculationType>::type;
174 Возвращает side_strategy_type()
```

<a id="sym-1656726"></a>

## boost::geometry::strategies::relate::cartesian::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 180 · function

```
auto boost::geometry::strategies::relate::cartesian::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::cartesian_point_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–188

```
187 Возвращает strategy::within::cartesian_point_box()
```

<a id="sym-1656727"></a>

## boost::geometry::strategies::relate::cartesian::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 191 · function

```
auto boost::geometry::strategies::relate::cartesian::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::cartesian_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–199

```
198 Возвращает strategy::within::cartesian_box_box()
```

<a id="sym-1656728"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 224 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::cartesian_point_point const &)
```

AST · строки 224–227

```
226 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656729"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 233 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::cartesian_point_box const &)
```

AST · строки 233–236

```
235 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656730"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 242 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::cartesian_point_box const &)
```

AST · строки 242–245

```
244 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656731"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 251 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::cartesian_box_box const &)
```

AST · строки 251–254

```
253 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656732"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 260 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::disjoint::cartesian_box_box const &)
```

AST · строки 260–263

```
262 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656733"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 269 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::disjoint::segment_box const &)
```

AST · строки 269–272

```
271 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656734"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 278 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::cartesian_box_box const &)
```

AST · строки 278–281

```
280 Возвращает strategies::relate::cartesian<>()
```

<a id="sym-1656735"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 287 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::cartesian_winding<P1,P2,CalculationType> const &)
```

AST · строки 287–290

```
289 Возвращает strategies::relate::cartesian<CalculationType>()
```

<a id="sym-1656736"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 296 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::intersection::cartesian_segments<CalculationType> const &)
```

AST · строки 296–299

```
298 Возвращает strategies::relate::cartesian<CalculationType>()
```

<a id="sym-1656737"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 309 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

AST · строки 309–317

```
316 Возвращает strategy::covered_by::cartesian_point_box_by_side<CalculationType>()
```

<a id="sym-1656738"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 320 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

AST · строки 320–328

```
327 Возвращает strategy::within::cartesian_point_box_by_side<CalculationType>()
```

<a id="sym-1656739"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 331 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::cartesian_point_box_by_side<CalculationType> const &)
```

Возвращает результат altered_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает altered_strategy()
```

<a id="sym-1656740"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 336 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::cartesian_point_box_by_side<CalculationType> const &)
```

Возвращает результат altered_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает altered_strategy()
```

<a id="sym-1656741"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 354 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr)
```

AST · строки 354–363

```
362 Возвращает strategy::within::franklin<void, void, CalculationType>()
```

<a id="sym-1656742"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 366 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::franklin<P1,P2,CalculationType> const &)
```

Возвращает результат altered_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает altered_strategy()
```

<a id="sym-1656743"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 379 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr)
```

AST · строки 379–388

```
387 Возвращает strategy::within::crossings_multiply<void, void, CalculationType>()
```

<a id="sym-1656744"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 391 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::crossings_multiply<P1,P2,CalculationType> const &)
```

Возвращает результат altered_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает altered_strategy()
```

<a id="sym-1656745"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 401 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::side::side_by_triangle<CalculationType> const &)
```

AST · строки 401–404

```
403 Возвращает strategies::relate::cartesian<CalculationType>()
```

<a id="sym-1656746"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/cartesian.hpp, строка 410 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::side::side_robust<CalculationType> const &)
```

AST · строки 410–413

```
412 Возвращает strategies::relate::cartesian<CalculationType>()
```

<a id="sym-1656747"></a>

## boost::geometry::strategies::relate::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 53 · prototype

```
boost::geometry::strategies::relate::geographic::geographic()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656748"></a>

## boost::geometry::strategies::relate::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 55 · function

```
boost::geometry::strategies::relate::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 55–57

```
56 Инициализирует — : base_t(spheroid)
57 Пустое тело функции.
```

<a id="sym-1656749"></a>

## boost::geometry::strategies::relate::geographic::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 62 · function

```
auto boost::geometry::strategies::relate::geographic::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 62–71

```
65 Возвращает strategy::area::geographic < FormulaPolicy, strategy::default_order<FormulaPolicy>::value, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656750"></a>

## boost::geometry::strategies::relate::geographic::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 74 · function

```
auto boost::geometry::strategies::relate::geographic::area(Geometry const &,std::enable_if_t<util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 74–81

```
77 Возвращает strategy::area::geographic_box < Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656751"></a>

## boost::geometry::strategies::relate::geographic::comparable_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 84 · function

```
auto boost::geometry::strategies::relate::geographic::comparable_distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 84–91

```
87 Возвращает strategy::distance::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656752"></a>

## boost::geometry::strategies::relate::geographic::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 96 · function

```
auto boost::geometry::strategies::relate::geographic::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::covered_by::spherical_point_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–104

```
103 Возвращает strategy::covered_by::spherical_point_box()
```

<a id="sym-1656753"></a>

## boost::geometry::strategies::relate::geographic::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 107 · function

```
auto boost::geometry::strategies::relate::geographic::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::covered_by::spherical_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–115

```
114 Возвращает strategy::covered_by::spherical_box_box()
```

<a id="sym-1656754"></a>

## boost::geometry::strategies::relate::geographic::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 120 · function

```
auto boost::geometry::strategies::relate::geographic::disjoint(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::disjoint::spherical_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–128

```
127 Возвращает strategy::disjoint::spherical_box_box()
```

<a id="sym-1656755"></a>

## boost::geometry::strategies::relate::geographic::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 131 · function

```
auto boost::geometry::strategies::relate::geographic::disjoint(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_segment<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr) const
```

AST · строки 131–144

```
140 Возвращает strategy::disjoint::segment_box_geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656756"></a>

## boost::geometry::strategies::relate::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 149 · function

```
auto boost::geometry::strategies::relate::geographic::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–157

```
156 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656757"></a>

## boost::geometry::strategies::relate::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 160 · function

```
auto boost::geometry::strategies::relate::geographic::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr) const
```

AST · строки 160–172

```
168 Возвращает strategy::within::geographic_winding < void, void, FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656758"></a>

## boost::geometry::strategies::relate::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 175 · function

```
auto boost::geometry::strategies::relate::geographic::relate() const
```

AST · строки 175–190

```
184 Возвращает strategy::intersection::geographic_segments < FormulaPolicy, strategy::default_order<FormulaPolicy>::value, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656759"></a>

## boost::geometry::strategies::relate::geographic::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 194 · function

```
auto boost::geometry::strategies::relate::geographic::side() const
```

AST · строки 194–200

```
196 Возвращает strategy::side::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656760"></a>

## boost::geometry::strategies::relate::geographic::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 205 · function

```
auto boost::geometry::strategies::relate::geographic::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–213

```
212 Возвращает strategy::within::spherical_point_box()
```

<a id="sym-1656761"></a>

## boost::geometry::strategies::relate::geographic::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 216 · function

```
auto boost::geometry::strategies::relate::geographic::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–224

```
223 Возвращает strategy::within::spherical_box_box()
```

<a id="sym-1656762"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 249 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::disjoint::segment_box_geographic<FormulaPolicy,Spheroid,CalculationType> const & s)
```

AST · строки 249–257

```
251 Возвращает strategies::relate::geographic < FormulaPolicy, Spheroid, CalculationType >(s.model())
```

<a id="sym-1656763"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 263 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::geographic_winding<P1,P2,FormulaPolicy,Spheroid,CalculationType> const & s)
```

AST · строки 263–271

```
265 Возвращает strategies::relate::geographic < FormulaPolicy, Spheroid, CalculationType >(s.model())
```

<a id="sym-1656764"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::altered_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 282 · function

```
boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::altered_strategy(Spheroid const & spheroid)
```

AST · строки 282–284

```
283 Инициализирует — : base_t(spheroid)
284 Пустое тело функции.
```

<a id="sym-1656765"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 287 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::area(Geometry const &) const
```

AST · строки 287–293

```
289 Возвращает strategy::area::geographic < FormulaPolicy, SeriesOrder, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656766"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 297 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::relate() const
```

AST · строки 297–303

```
299 Возвращает strategy::intersection::geographic_segments < FormulaPolicy, SeriesOrder, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656767"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 314 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::intersection::geographic_segments<FormulaPolicy,SeriesOrder,Spheroid,CalculationType> const & s)
```

AST · строки 314–317

```
316 Возвращает altered_strategy(s.model())
```

<a id="sym-1656768"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::altered_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 326 · function

```
boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::altered_strategy(Spheroid const & spheroid)
```

AST · строки 326–328

```
327 Инициализирует — : strategies::relate::geographic<FormulaPolicy, Spheroid, CalculationType>(spheroid)
328 Пустое тело функции.
```

<a id="sym-1656769"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 331 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr) const
```

AST · строки 331–342

```
338 Возвращает strategy::covered_by::geographic_point_box_by_side < FormulaPolicy, Spheroid, CalculationType >(this->model())
```

<a id="sym-1656770"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 345 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr) const
```

AST · строки 345–356

```
352 Возвращает strategy::within::geographic_point_box_by_side < FormulaPolicy, Spheroid, CalculationType >(this->model())
```

<a id="sym-1656771"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 359 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::geographic_point_box_by_side<FormulaPolicy,Spheroid,CalculationType> const & s)
```

AST · строки 359–362

```
361 Возвращает altered_strategy(s.model())
```

<a id="sym-1656772"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/geographic.hpp, строка 364 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::geographic_point_box_by_side<FormulaPolicy,Spheroid,CalculationType> const & s)
```

AST · строки 364–367

```
366 Возвращает altered_strategy(s.model())
```

<a id="sym-1656773"></a>

## boost::geometry::strategies::relate::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 53 · prototype

```
boost::geometry::strategies::relate::detail::spherical::spherical()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656774"></a>

## boost::geometry::strategies::relate::detail::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 56 · function

```
boost::geometry::strategies::relate::detail::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 56–58

```
57 Инициализирует — : strategies::envelope::detail::spherical<RadiusTypeOrSphere, CalculationType>(radius_or_sphere)
58 Пустое тело функции.
```

<a id="sym-1656775"></a>

## boost::geometry::strategies::relate::detail::spherical::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 63 · function

```
auto boost::geometry::strategies::relate::detail::spherical::area(Geometry const &,std::enable_if_t<!util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 63–70

```
66 Возвращает strategy::area::spherical < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656776"></a>

## boost::geometry::strategies::relate::detail::spherical::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 73 · function

```
auto boost::geometry::strategies::relate::detail::spherical::area(Geometry const &,std::enable_if_t<util::is_box<Geometry>::value> * =nullptr) const
```

AST · строки 73–80

```
76 Возвращает strategy::area::spherical_box < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656777"></a>

## boost::geometry::strategies::relate::detail::spherical::comparable_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 83 · function

```
auto boost::geometry::strategies::relate::detail::spherical::comparable_distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 83–90

```
86 Возвращает strategy::distance::comparable::haversine < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656778"></a>

## boost::geometry::strategies::relate::detail::spherical::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 95 · function

```
auto boost::geometry::strategies::relate::detail::spherical::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::covered_by::spherical_point_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–103

```
102 Возвращает strategy::covered_by::spherical_point_box()
```

<a id="sym-1656779"></a>

## boost::geometry::strategies::relate::detail::spherical::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 106 · function

```
auto boost::geometry::strategies::relate::detail::spherical::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::covered_by::spherical_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–114

```
113 Возвращает strategy::covered_by::spherical_box_box()
```

<a id="sym-1656780"></a>

## boost::geometry::strategies::relate::detail::spherical::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 119 · function

```
auto boost::geometry::strategies::relate::detail::spherical::disjoint(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::disjoint::spherical_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–127

```
126 Возвращает strategy::disjoint::spherical_box_box()
```

<a id="sym-1656781"></a>

## boost::geometry::strategies::relate::detail::spherical::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 130 · function

```
auto boost::geometry::strategies::relate::detail::spherical::disjoint(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_segment<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::disjoint::segment_box_spherical без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–139

```
138 Возвращает strategy::disjoint::segment_box_spherical()
```

<a id="sym-1656782"></a>

## boost::geometry::strategies::relate::detail::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 144 · function

```
auto boost::geometry::strategies::relate::detail::spherical::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–152

```
151 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656783"></a>

## boost::geometry::strategies::relate::detail::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 155 · function

```
auto boost::geometry::strategies::relate::detail::spherical::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && (util::is_linear<Geometry2>::value||util::is_polygonal<Geometry2>::value)> * =nullptr)
```

AST · строки 155–164

```
163 Возвращает strategy::within::spherical_winding<void, void, CalculationType>()
```

<a id="sym-1656784"></a>

## boost::geometry::strategies::relate::detail::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 167 · function

```
auto boost::geometry::strategies::relate::detail::spherical::relate()
```

AST · строки 167–177

```
176 Возвращает strategy::intersection::spherical_segments<CalculationType>()
```

<a id="sym-1656785"></a>

## boost::geometry::strategies::relate::detail::spherical::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 181 · function

```
auto boost::geometry::strategies::relate::detail::spherical::side()
```

AST · строки 181–184

```
183 Возвращает strategy::side::spherical_side_formula<CalculationType>()
```

<a id="sym-1656786"></a>

## boost::geometry::strategies::relate::detail::spherical::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 189 · function

```
auto boost::geometry::strategies::relate::detail::spherical::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–197

```
196 Возвращает strategy::within::spherical_point_box()
```

<a id="sym-1656787"></a>

## boost::geometry::strategies::relate::detail::spherical::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 200 · function

```
auto boost::geometry::strategies::relate::detail::spherical::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_box<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_box_box без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–208

```
207 Возвращает strategy::within::spherical_box_box()
```

<a id="sym-1656788"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 255 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::spherical_point_point const &)
```

AST · строки 255–258

```
257 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656789"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 264 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::spherical_point_box const &)
```

AST · строки 264–267

```
266 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656790"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 273 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::spherical_point_box const &)
```

AST · строки 273–276

```
275 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656791"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 282 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::spherical_box_box const &)
```

AST · строки 282–285

```
284 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656792"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 291 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::disjoint::spherical_box_box const &)
```

AST · строки 291–294

```
293 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656793"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 300 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::disjoint::segment_box_spherical const &)
```

AST · строки 300–303

```
302 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656794"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 309 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::spherical_box_box const &)
```

AST · строки 309–312

```
311 Возвращает strategies::relate::spherical<>()
```

<a id="sym-1656795"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 318 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::spherical_winding<P1,P2,CalculationType> const &)
```

AST · строки 318–321

```
320 Возвращает strategies::relate::spherical<CalculationType>()
```

<a id="sym-1656796"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 327 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::intersection::spherical_segments<CalculationType> const &)
```

AST · строки 327–330

```
329 Возвращает strategies::relate::spherical<CalculationType>()
```

<a id="sym-1656797"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 340 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::covered_by(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

AST · строки 340–348

```
347 Возвращает strategy::covered_by::spherical_point_box_by_side<CalculationType>()
```

<a id="sym-1656798"></a>

## boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 351 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::altered_strategy::within(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_box<Geometry2>::value> * =nullptr)
```

AST · строки 351–359

```
358 Возвращает strategy::within::spherical_point_box_by_side<CalculationType>()
```

<a id="sym-1656799"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 362 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::covered_by::spherical_point_box_by_side<CalculationType> const &)
```

Возвращает результат altered_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает altered_strategy()
```

<a id="sym-1656800"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 367 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::within::spherical_point_box_by_side<CalculationType> const &)
```

Возвращает результат altered_strategy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает altered_strategy()
```

<a id="sym-1656801"></a>

## boost::geometry::strategies::relate::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/relate/spherical.hpp, строка 382 · function

```
auto boost::geometry::strategies::relate::services::strategy_converter::get(strategy::side::spherical_side_formula<CalculationType> const &)
```

AST · строки 382–385

```
384 Возвращает strategies::relate::spherical<CalculationType>()
```

<a id="sym-1656802"></a>

## boost::geometry::side_info::side_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 43 · function

```
boost::geometry::side_info::side_info(int side_a1=0,int side_a2=0,int side_b1=0,int side_b2=0)
```

AST · строки 43–50

```
46 Записывает в sides[0].first значение side_a1
47 Записывает в sides[0].second значение side_a2
48 Записывает в sides[1].first значение side_b1
49 Записывает в sides[1].second значение side_b2
```

<a id="sym-1656803"></a>

## boost::geometry::side_info::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 53 · function

```
void boost::geometry::side_info::set(int first,int second)
```

AST · строки 53–57

```
55 Записывает в sides[Which].first значение first
56 Записывает в sides[Which].second значение second
```

<a id="sym-1656804"></a>

## boost::geometry::side_info::correct_to_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 60 · function

```
void boost::geometry::side_info::correct_to_zero()
```

AST · строки 60–70

```
62 Если (Index == 0)
64   Записывает в sides[Which].first значение 0
66 Иначе
68   Записывает в sides[Which].second значение 0
```

<a id="sym-1656805"></a>

## boost::geometry::side_info::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 73 · function

```
int boost::geometry::side_info::get() const
```

AST · строки 73–76

```
75 Возвращает Index == 0 ? sides[Which].first : sides[Which].second
```

<a id="sym-1656806"></a>

## boost::geometry::side_info::same

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 82 · function

```
bool boost::geometry::side_info::same() const
```

AST · строки 82–85

```
84 Возвращает sides[Which].first * sides[Which].second == 1
```

<a id="sym-1656807"></a>

## boost::geometry::side_info::collinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 87 · function

```
bool boost::geometry::side_info::collinear() const
```

AST · строки 87–93

```
89 Возвращает sides[0].first == 0 && sides[0].second == 0 && sides[1].first == 0 && sides[1].second == 0
```

<a id="sym-1656808"></a>

## boost::geometry::side_info::crossing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 95 · function

```
bool boost::geometry::side_info::crossing() const
```

AST · строки 95–99

```
97 Возвращает sides[0].first * sides[0].second == -1 && sides[1].first * sides[1].second == -1
```

<a id="sym-1656809"></a>

## boost::geometry::side_info::touching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 101 · function

```
bool boost::geometry::side_info::touching() const
```

AST · строки 101–107

```
103 Возвращает (sides[0].first * sides[1].first == -1 && sides[0].second == 0 && sides[1].second == 0) || (sides[1].first * sides[0].first == -1 && sides[1].second == 0 && sides[0].second == 0)
```

<a id="sym-1656810"></a>

## boost::geometry::side_info::one_touching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 110 · function

```
bool boost::geometry::side_info::one_touching() const
```

AST · строки 110–116

```
114 Возвращает one_zero<Which>() && sides[1 - Which].first * sides[1 - Which].second == 1
```

<a id="sym-1656811"></a>

## boost::geometry::side_info::meeting

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 118 · function

```
bool boost::geometry::side_info::meeting() const
```

AST · строки 118–122

```
121 Возвращает one_zero<0>() && one_zero<1>()
```

<a id="sym-1656812"></a>

## boost::geometry::side_info::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 125 · function

```
bool boost::geometry::side_info::zero() const
```

AST · строки 125–128

```
127 Возвращает sides[Which].first == 0 && sides[Which].second == 0
```

<a id="sym-1656813"></a>

## boost::geometry::side_info::one_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 131 · function

```
bool boost::geometry::side_info::one_zero() const
```

AST · строки 131–135

```
133 Возвращает (sides[Which].first == 0 && sides[Which].second != 0) || (sides[Which].first != 0 && sides[Which].second == 0)
```

<a id="sym-1656814"></a>

## boost::geometry::side_info::one_of_all_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 137 · function

```
bool boost::geometry::side_info::one_of_all_zero() const
```

AST · строки 137–144

```
139 Объявляет — int const sum = std::abs(sides[0].first) + std::abs(sides[0].second) + std::abs(sides[1].first) + std::abs(sides[1].second);
143 Возвращает sum == 3
```

<a id="sym-1656815"></a>

## boost::geometry::side_info::zero_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 148 · function

```
int boost::geometry::side_info::zero_index() const
```

AST · строки 148–151

```
150 Возвращает sides[Which].first == 0 ? 0 : 1
```

<a id="sym-1656816"></a>

## boost::geometry::side_info::debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 154 · function

```
void boost::geometry::side_info::debug() const
```

AST · строки 154–161

```
156 Операция — std::cout << sides[0].first << " " << sides[0].second << " " << sides[1].first << " " << sides[1].second << std::endl
```

<a id="sym-1656817"></a>

## boost::geometry::side_info::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/side_info.hpp, строка 164 · function

```
void boost::geometry::side_info::reverse()
```

Передаёт управление std::swap с аргументами sides[0], sides[1]. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает std::swap(sides[0], sides[1])
```

<a id="sym-1656818"></a>

## boost::geometry::strategies::simplify::cartesian::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/cartesian.hpp, строка 41 · function

```
auto boost::geometry::strategies::simplify::cartesian::area(Geometry const &)
```

AST · строки 41–44

```
43 Возвращает strategy::area::cartesian<CalculationType>()
```

<a id="sym-1656819"></a>

## boost::geometry::strategies::simplify::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/cartesian.hpp, строка 48 · function

```
auto boost::geometry::strategies::simplify::cartesian::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 48–52

```
51 Возвращает strategy::distance::pythagoras<CalculationType>()
```

<a id="sym-1656820"></a>

## boost::geometry::strategies::simplify::cartesian::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/cartesian.hpp, строка 56 · function

```
auto boost::geometry::strategies::simplify::cartesian::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr)
```

AST · строки 56–64

```
59 Возвращает strategy::distance::projected_point < CalculationType, strategy::distance::pythagoras<CalculationType> >()
```

<a id="sym-1656821"></a>

## boost::geometry::strategies::simplify::cartesian::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/cartesian.hpp, строка 68 · function

```
auto boost::geometry::strategies::simplify::cartesian::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::cartesian_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–76

```
75 Возвращает strategy::within::cartesian_point_point()
```

<a id="sym-1656822"></a>

## boost::geometry::strategies::simplify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/cartesian.hpp, строка 101 · function

```
auto boost::geometry::strategies::simplify::services::strategy_converter::get(Strategy const &)
```

AST · строки 101–114

```
103 Операция — typedef strategies::simplify::cartesian<CT> strategy_type;
104 Возвращает std::conditional_t < std::is_same < S, typename strategy::distance::services::comparable_type<S>::type >::value, strategies::distance::detail::comparable<strategy_type>, strategy_type >()
```

<a id="sym-1656823"></a>

## boost::geometry::strategies::simplify::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 43 · prototype

```
boost::geometry::strategies::simplify::geographic::geographic()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656824"></a>

## boost::geometry::strategies::simplify::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 45 · function

```
boost::geometry::strategies::simplify::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 45–47

```
46 Инициализирует — : base_t(spheroid)
47 Пустое тело функции.
```

<a id="sym-1656825"></a>

## boost::geometry::strategies::simplify::geographic::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 51 · function

```
auto boost::geometry::strategies::simplify::geographic::area(Geometry const &) const
```

AST · строки 51–60

```
53 Возвращает strategy::area::geographic < FormulaPolicy, strategy::default_order<FormulaPolicy>::value, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656826"></a>

## boost::geometry::strategies::simplify::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 64 · function

```
auto boost::geometry::strategies::simplify::geographic::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 64–71

```
67 Возвращает strategy::distance::geographic < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656827"></a>

## boost::geometry::strategies::simplify::geographic::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 75 · function

```
auto boost::geometry::strategies::simplify::geographic::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 75–82

```
78 Возвращает strategy::distance::geographic_cross_track < FormulaPolicy, Spheroid, CalculationType >(base_t::m_spheroid)
```

<a id="sym-1656828"></a>

## boost::geometry::strategies::simplify::geographic::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 86 · function

```
auto boost::geometry::strategies::simplify::geographic::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–94

```
93 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656829"></a>

## boost::geometry::strategies::simplify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/geographic.hpp, строка 119 · function

```
auto boost::geometry::strategies::simplify::services::strategy_converter::get(Strategy const &)
```

AST · строки 119–122

```
121 Возвращает strategies::simplify::geographic<FP, S, CT>()
```

<a id="sym-1656830"></a>

## boost::geometry::strategies::simplify::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 44 · prototype

```
boost::geometry::strategies::simplify::spherical::spherical()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656831"></a>

## boost::geometry::strategies::simplify::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 47 · function

```
boost::geometry::strategies::simplify::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 47–49

```
48 Инициализирует — : base_t(radius_or_sphere)
49 Пустое тело функции.
```

<a id="sym-1656832"></a>

## boost::geometry::strategies::simplify::spherical::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 53 · function

```
auto boost::geometry::strategies::simplify::spherical::area(Geometry const &) const
```

AST · строки 53–59

```
55 Возвращает strategy::area::spherical < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656833"></a>

## boost::geometry::strategies::simplify::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 63 · function

```
auto boost::geometry::strategies::simplify::spherical::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_pp_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 63–70

```
66 Возвращает strategy::distance::haversine < typename base_t::radius_type, CalculationType >(base_t::radius())
```

<a id="sym-1656834"></a>

## boost::geometry::strategies::simplify::spherical::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 74 · function

```
auto boost::geometry::strategies::simplify::spherical::distance(Geometry1 const &,Geometry2 const &,distance::detail::enable_if_ps_t<Geometry1,Geometry2> * =nullptr) const
```

AST · строки 74–82

```
77 Возвращает strategy::distance::cross_track < CalculationType, strategy::distance::haversine<typename base_t::radius_type, CalculationType> >(base_t::radius())
```

<a id="sym-1656835"></a>

## boost::geometry::strategies::simplify::spherical::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 86 · function

```
auto boost::geometry::strategies::simplify::spherical::relate(Geometry1 const &,Geometry2 const &,std::enable_if_t<util::is_pointlike<Geometry1>::value && util::is_pointlike<Geometry2>::value> * =nullptr)
```

Возвращает результат strategy::within::spherical_point_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–94

```
93 Возвращает strategy::within::spherical_point_point()
```

<a id="sym-1656836"></a>

## boost::geometry::strategies::simplify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 118 · function

```
auto boost::geometry::strategies::simplify::services::strategy_converter::get(Strategy const &)
```

AST · строки 118–121

```
120 Возвращает strategies::simplify::spherical<typename S::radius_type, CT>()
```

<a id="sym-1656837"></a>

## boost::geometry::strategies::simplify::services::strategy_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/simplify/spherical.hpp, строка 135 · function

```
auto boost::geometry::strategies::simplify::services::strategy_converter::get(Strategy const &)
```

AST · строки 135–141

```
137 Возвращает strategies::distance::detail::comparable < strategies::simplify::spherical<typename S::radius_type, CT> >()
```

<a id="sym-1656838"></a>

## boost::geometry::strategies::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical.hpp, строка 53 · prototype

```
boost::geometry::strategies::spherical::spherical()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656839"></a>

## boost::geometry::strategies::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical.hpp, строка 56 · function

```
boost::geometry::strategies::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 56–58

```
57 Инициализирует — : base_t(radius_or_sphere)
58 Пустое тело функции.
```

<a id="sym-1656840"></a>

## boost::geometry::strategies::spherical::azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical.hpp, строка 60 · function

```
auto boost::geometry::strategies::spherical::azimuth()
```

AST · строки 60–63

```
62 Возвращает strategy::azimuth::spherical<CalculationType>()
```

<a id="sym-1656841"></a>

## boost::geometry::strategies::spherical::point_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical.hpp, строка 65 · function

```
auto boost::geometry::strategies::spherical::point_order()
```

AST · строки 65–68

```
67 Возвращает strategy::point_order::spherical<CalculationType>()
```

<a id="sym-1656842"></a>

## boost::geometry::strategy::azimuth::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/azimuth.hpp, строка 43 · function

```
void boost::geometry::strategy::azimuth::spherical::apply(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a1,Result & a2)
```

AST · строки 43–50

```
47 Вызывает compute<true, true>(lon1_rad, lat1_rad, lon2_rad, lat2_rad, a1, a2)
```

<a id="sym-1656843"></a>

## boost::geometry::strategy::azimuth::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/azimuth.hpp, строка 52 · function

```
void boost::geometry::strategy::azimuth::spherical::apply(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a1)
```

AST · строки 52–59

```
56 Вызывает compute<true, false>(lon1_rad, lat1_rad, lon2_rad, lat2_rad, a1, a1)
```

<a id="sym-1656844"></a>

## boost::geometry::strategy::azimuth::spherical::apply_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/azimuth.hpp, строка 61 · function

```
void boost::geometry::strategy::azimuth::spherical::apply_reverse(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a2)
```

AST · строки 61–68

```
65 Вызывает compute<false, true>(lon1_rad, lat1_rad, lon2_rad, lat2_rad, a2, a2)
```

<a id="sym-1656845"></a>

## boost::geometry::strategy::azimuth::spherical::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/azimuth.hpp, строка 77 · function

```
void boost::geometry::strategy::azimuth::spherical::compute(T1 const & lon1_rad,T1 const & lat1_rad,T2 const & lon2_rad,T2 const & lat2_rad,Result & a1,Result & a2)
```

AST · строки 77–99

```
81 Операция — typedef typename result_type<T1, T2>::type calc_t;
83 Объявляет — geometry::formula::result_spherical<calc_t> result = geometry::formula::spherical_azimuth < calc_t, EnableReverseAzimuth >(calc_t(lon1_rad), calc_t(lat1_rad), calc_t(lon2_rad), calc_t(lat2_rad));
91 Если (EnableAzimuth)
93   Записывает в a1 значение result.azimuth
95 Если (EnableReverseAzimuth)
97   Записывает в a2 значение result.reverse_azimuth
```

<a id="sym-1656846"></a>

## boost::geometry::strategy::closest_points::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/closest_points_pt_seg.hpp, строка 75 · prototype

```
boost::geometry::strategy::closest_points::cross_track::cross_track()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656847"></a>

## boost::geometry::strategy::closest_points::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/closest_points_pt_seg.hpp, строка 77 · function

```
boost::geometry::strategy::closest_points::cross_track::cross_track(typename Strategy::radius_type const & r)
```

AST · строки 77–79

```
78 Инициализирует — : m_strategy(r)
79 Пустое тело функции.
```

<a id="sym-1656848"></a>

## boost::geometry::strategy::closest_points::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/closest_points_pt_seg.hpp, строка 81 · function

```
boost::geometry::strategy::closest_points::cross_track::cross_track(Strategy const & s)
```

AST · строки 81–83

```
82 Инициализирует — : m_strategy(s)
83 Пустое тело функции.
```

<a id="sym-1656849"></a>

## boost::geometry::strategy::closest_points::cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/closest_points_pt_seg.hpp, строка 86 · function

```
auto boost::geometry::strategy::closest_points::cross_track::apply(Point const & p,PointOfSegment const & sp1,PointOfSegment const & sp2) const
```

AST · строки 86–187

```
90 Операция — using CT = typename calculation_type<Point, PointOfSegment>::type;
92 Объявляет — model::point < CT, dimension<PointOfSegment>::value, coordinate_system_t<PointOfSegment> > result;
100 Объявляет — CT d3 = m_strategy.apply(sp1, sp2);
102 Если (geometry::math::equals(d3, 0.0))
105   Вызывает geometry::detail::conversion::convert_point_to_point(sp1, result)
106   Возвращает result
109 Объявляет — CT d1 = m_strategy.apply(sp1, p);
110 Объявляет — CT d2 = m_strategy.apply(sp2, p);
112 Объявляет — auto d_crs_pair = distance::detail::compute_cross_track_pair<CT>::apply( p, sp1, sp2);
116 Объявляет — CT projection1 = cos(d_crs_pair.first) * d1 / d3;
117 Объявляет — CT projection2 = cos(d_crs_pair.second) * d2 / d3;
119 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK
120   Операция — std::cout << "Course " << dsv(sp1) << " to " << dsv(p) << " " << crs_AD * geometry::math::r2d<CT>() << std::endl
122   Операция — std::cout << "Course " << dsv(sp1) << " to " << dsv(sp2) << " " << crs_AB * geometry::math::r2d<CT>() << std::endl
124   Операция — std::cout << "Course " << dsv(sp2) << " to " << dsv(sp1) << " " << crs_BA * geometry::math::r2d<CT>() << std::endl
126   Операция — std::cout << "Course " << dsv(sp2) << " to " << dsv(p) << " " << crs_BD * geometry::math::r2d<CT>() << std::endl
128   Операция — std::cout << "Projection AD-AB " << projection1 << " : " << d_crs1 * geometry::math::r2d<CT>() << std::endl
130   Операция — std::cout << "Projection BD-BA " << projection2 << " : " << d_crs2 * geometry::math::r2d<CT>() << std::endl
132   Операция — std::cout << " d1: " << (d1 ) << " d2: " << (d2 ) << std::endl
137 Если (projection1 > 0.0 && projection2 > 0.0)
139   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK
140     Объявляет — CT XTD = radius() * geometry::math::abs( asin( sin( d1 ) * sin( d_crs1 ) ));
142     Операция — std::cout << "Projection ON the segment" << std::endl
143     Операция — std::cout << "XTD: " << XTD << " d1: " << (d1 * radius()) << " d2: " << (d2 * radius()) << std::endl
148   Объявляет — auto distance = distance::detail::compute_cross_track_distance::apply( d_crs_pair.first, d1);
151   Объявляет — CT lon1 = geometry::get_as_radian<0>(sp1);
152   Объявляет — CT lat1 = geometry::get_as_radian<1>(sp1);
153   Объявляет — CT lon2 = geometry::get_as_radian<0>(sp2);
154   Объявляет — CT lat2 = geometry::get_as_radian<1>(sp2);
156   Объявляет — CT dist = CT(2) * asin(math::sqrt(distance)) * m_strategy.radius();
157   Объявляет — CT dist_d1 = CT(2) * asin(math::sqrt(d1)) * m_strategy.radius();
161   Объявляет — CT earth_radius = m_strategy.radius();
162   Объявляет — CT cos_frac = cos(dist_d1 / earth_radius) / cos(dist / earth_radius);
163   Объявляет — CT s14_sph = cos_frac >= 1 ? CT(0) : cos_frac <= -1 ? math::pi<CT>() * earth_radius : acos(cos_frac) * earth_radius;
167   Объявляет — CT a12 = geometry::formula::spherical_azimuth<>(lon1, lat1, lon2, lat2);
168   Объявляет — auto res_direct = geometry::formula::spherical_direct < true, false >(lon1, lat1, s14_sph, a12, srs::sphere<CT>(earth_radius));
174   Вызывает geometry::set_from_radian<0>(result, res_direct.lon2)
175   Вызывает geometry::set_from_radian<1>(result, res_direct.lat2)
177   Возвращает result
179 Иначе
181   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK
182     Операция — std::cout << "Projection OUTSIDE the segment" << std::endl
184   Вызывает geometry::detail::conversion::convert_point_to_point(d1 < d2 ? sp1 : sp2, result)
185   Возвращает result
```

<a id="sym-1656850"></a>

## boost::geometry::strategy::closest_points::cross_track::vertical_or_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/closest_points_pt_seg.hpp, строка 190 · function

```
radius_type boost::geometry::strategy::closest_points::cross_track::vertical_or_meridian(T1 lat1,T2 lat2) const
```

AST · строки 190–193

```
192 Возвращает m_strategy.radius() * (lat1 - lat2)
```

<a id="sym-1656851"></a>

## boost::geometry::strategy::closest_points::cross_track::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/closest_points_pt_seg.hpp, строка 195 · function

```
Strategy::radius_type boost::geometry::strategy::closest_points::cross_track::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–196

```
196 Возвращает m_strategy.radius()
```

<a id="sym-1656852"></a>

## boost::geometry::strategy::compare::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 49 · function

```
geometry::coordinate_type_t<P> boost::geometry::strategy::compare::detail::get(P const & p,std::true_type)
```

AST · строки 49–52

```
51 Возвращает geometry::get<I>(p)
```

<a id="sym-1656853"></a>

## boost::geometry::strategy::compare::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 56 · function

```
geometry::coordinate_type_t<P> boost::geometry::strategy::compare::detail::get(P const & p,std::false_type)
```

AST · строки 56–59

```
58 Возвращает geometry::get_as_radian<I>(p)
```

<a id="sym-1656854"></a>

## boost::geometry::strategy::compare::detail::spherical_latitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 78 · function

```
bool boost::geometry::strategy::compare::detail::spherical_latitude::apply(Point1 const & left,Point2 const & right,T1 const & l1,T2 const & r1)
```

AST · строки 78–93

```
82 Если (EqualsPolicy::apply(l1, r1))
84   Возвращает compare::detail::compare_loop < ComparePolicy, EqualsPolicy, 2, DimensionCount >::apply(left, right)
89 Иначе
91   Возвращает ComparePolicy::apply(l1, r1)
```

<a id="sym-1656855"></a>

## boost::geometry::strategy::compare::detail::spherical_latitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 95 · function

```
bool boost::geometry::strategy::compare::detail::spherical_latitude::apply(Point1 const & left,Point2 const & right)
```

AST · строки 95–101

```
97 Объявляет — coordinate1_type const& l1 = compare::detail::get<1>(left, same_units_type());
98 Объявляет — coordinate2_type const& r1 = compare::detail::get<1>(right, same_units_type());
100 Возвращает apply(left, right, l1, r1)
```

<a id="sym-1656856"></a>

## boost::geometry::strategy::compare::detail::spherical_latitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 114 · function

```
bool boost::geometry::strategy::compare::detail::spherical_latitude::apply(Point1 const & left,Point2 const & right,T1 const &,T2 const &)
```

Возвращает результат apply с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–118

```
117 Возвращает apply(left, right)
```

<a id="sym-1656857"></a>

## boost::geometry::strategy::compare::detail::spherical_latitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 120 · function

```
bool boost::geometry::strategy::compare::detail::spherical_latitude::apply(Point1 const & left,Point2 const & right)
```

AST · строки 120–126

```
122 Возвращает compare::detail::compare_loop < ComparePolicy, EqualsPolicy, 1, 1 >::apply(left, right)
```

<a id="sym-1656858"></a>

## boost::geometry::strategy::compare::detail::spherical_longitude::are_both_at_antimeridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 149 · function

```
bool boost::geometry::strategy::compare::detail::spherical_longitude::are_both_at_antimeridian(coordinate1_type const & l0,coordinate2_type const & r0,bool & is_left_at,bool & is_right_at)
```

AST · строки 149–157

```
154 Записывает в is_left_at значение math::is_longitude_antimeridian<units_type>(l0)
155 Записывает в is_right_at значение math::is_longitude_antimeridian<units_type>(r0)
156 Возвращает is_left_at && is_right_at
```

<a id="sym-1656859"></a>

## boost::geometry::strategy::compare::detail::spherical_longitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 159 · function

```
bool boost::geometry::strategy::compare::detail::spherical_longitude::apply(Point1 const & left,Point2 const & right)
```

AST · строки 159–201

```
162 Объявляет — coordinate1_type const& l0 = compare::detail::get<0>(left, same_units_type());
163 Объявляет — coordinate2_type const& r0 = compare::detail::get<0>(right, same_units_type());
164 Объявляет — coordinate1_type const& l1 = compare::detail::get<1>(left, same_units_type());
165 Объявляет — coordinate2_type const& r1 = compare::detail::get<1>(right, same_units_type());
167 Объявляет — bool is_left_at_antimeridian = false;
168 Объявляет — bool is_right_at_antimeridian = false;
171 Если (EqualsPolicy::apply(l0, r0) // both at antimeridian || are_both_at_antimeridian(l0, r0, is_left_at_antimeridian, is_right_at_antimeridian) // both at pole || (EqualsPolicy::apply(l1, r1) && math::is_latitude_pole<units_type, is_equatorial>(l1)))
178   Возвращает spherical_latitude < ComparePolicy, EqualsPolicy, Point1, Point2, DimensionCount >::apply(left, right, l1, r1)
185 Иначе
185   Если (is_left_at_antimeridian)
188     Возвращает ComparePolicy::apply(1, 0)
192   Иначе
192     Если (is_right_at_antimeridian)
195       Возвращает ComparePolicy::apply(0, 1)
197     Иначе
199       Возвращает ComparePolicy::apply(l0, r0)
```

<a id="sym-1656860"></a>

## boost::geometry::strategy::compare::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 231 · function

```
bool boost::geometry::strategy::compare::spherical::apply(Point1 const & left,Point2 const & right)
```

AST · строки 231–246

```
233 Возвращает compare::detail::spherical_longitude < ComparePolicy, EqualsPolicy, Point1, Point2, std::conditional_t < (dimension<Point1>::value < dimension<Point2>::value), std::integral_constant<std::size_t, dimension<Point1>::value>, std::integral_constant<std::size_t, dimension<Point2>::value> >::value >::apply(left, right)
```

<a id="sym-1656861"></a>

## boost::geometry::strategy::compare::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 254 · function

```
bool boost::geometry::strategy::compare::spherical::apply(Point1 const & left,Point2 const & right)
```

AST · строки 254–260

```
256 Возвращает compare::detail::spherical_longitude < ComparePolicy, EqualsPolicy, Point1, Point2, 1 >::apply(left, right)
```

<a id="sym-1656862"></a>

## boost::geometry::strategy::compare::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/compare.hpp, строка 268 · function

```
bool boost::geometry::strategy::compare::spherical::apply(Point1 const & left,Point2 const & right)
```

AST · строки 268–274

```
270 Возвращает compare::detail::spherical_latitude < ComparePolicy, EqualsPolicy, Point1, Point2, 2 >::apply(left, right)
```

<a id="sym-1656863"></a>

## boost::geometry::strategy::densify::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/densify.hpp, строка 67 · function

```
boost::geometry::strategy::densify::spherical::spherical()
```

AST · строки 67–69

```
68 Инициализирует — : m_radius(1.0)
69 Пустое тело функции.
```

<a id="sym-1656864"></a>

## boost::geometry::strategy::densify::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/densify.hpp, строка 72 · function

```
boost::geometry::strategy::densify::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 72–77

```
73 Инициализирует — : m_radius(strategy_detail::get_radius < RadiusOrSphere >::apply(radius_or_sphere))
77 Пустое тело функции.
```

<a id="sym-1656865"></a>

## boost::geometry::strategy::densify::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/densify.hpp, строка 80 · function

```
void boost::geometry::strategy::densify::spherical::apply(Point const & p0,Point const & p1,AssignPolicy & policy,T const & length_threshold) const
```

AST · строки 80–119

```
82 Операция — using out_point_t = typename AssignPolicy::point_type;
83 Операция — using calc_t = typename select_most_precise < coordinate_type_t<Point>, coordinate_type_t<out_point_t>, CalculationType >::type;
90 Объявляет — calc_t angle01;
92 Объявляет — formula::interpolate_point_spherical<calc_t> formula;
93 Вызывает formula.compute_angle(p0, p1, angle01)
95 Вызывает BOOST_GEOMETRY_ASSERT(length_threshold > T(0))
97 Объявляет — signed_size_type n = signed_size_type(angle01 * m_radius / length_threshold);
98 Если (n <= 0)
99   Завершает вызов без значения
101 Вызывает formula.compute_axis(p0, angle01)
103 Объявляет — calc_t step = angle01 / (n + 1);
105 Объявляет — calc_t a = step;
106 Цикл — for (signed_size_type i = 0 ; i < n ; ++i, a += step)
108   Объявляет — out_point_t p;
109   Вызывает formula.compute_point(a, p)
111   Вызывает geometry::detail::conversion::point_to_point < Point, out_point_t, 2, dimension<out_point_t>::value >::apply(p0, p)
117   Вызывает policy.apply(p)
```

<a id="sym-1656866"></a>

## boost::geometry::strategy::densify::spherical::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/densify.hpp, строка 121 · function

```
radius_type boost::geometry::strategy::densify::spherical::radius() const
```

AST · строки 121–124

```
123 Возвращает m_radius
```

<a id="sym-1656867"></a>

## boost::geometry::strategy::disjoint::detail::box_box_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/disjoint_box_box.hpp, строка 45 · function

```
bool boost::geometry::strategy::disjoint::detail::box_box_on_spheroid::apply(Box1 const & box1,Box2 const & box2)
```

AST · строки 45–91

```
47 Операция — typedef typename geometry::select_most_precise < coordinate_type_t<Box1>, coordinate_type_t<Box2> >::type calc_t;
52 Операция — typedef typename geometry::detail::cs_angular_units<Box1>::type units_t;
53 Операция — typedef math::detail::constants_on_spheroid<calc_t, units_t> constants;
55 Объявляет — calc_t const b1_min = get<min_corner, 0>(box1);
56 Объявляет — calc_t const b1_max = get<max_corner, 0>(box1);
57 Объявляет — calc_t const b2_min = get<min_corner, 0>(box2);
58 Объявляет — calc_t const b2_max = get<max_corner, 0>(box2);
61 Объявляет — calc_t const diff1 = b1_max - b1_min;
62 Объявляет — calc_t const diff2 = b2_max - b2_min;
65 Если (diff1 < constants::period() && diff2 < constants::period())
68   Объявляет — calc_t const diff_min = math::longitude_distance_unsigned<units_t>(b1_min, b2_min);
69   Объявляет — calc_t const b2_min_transl = b1_min + diff_min;
70   Объявляет — calc_t b2_max_transl = b2_min_transl - constants::period() + diff2;
75   Если (math::abs(b2_max_transl - b2_max) < constants::period() / 2)
77     Записывает в b2_max_transl значение b2_max
80   Если (b2_min_transl > b1_max // b2_min right of b1_max && b2_max_transl < b1_min)
83     Возвращает true
87 Возвращает box_box < Box1, Box2, 1 >::apply(box1, box2)
```

<a id="sym-1656868"></a>

## boost::geometry::strategy::disjoint::spherical_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/disjoint_box_box.hpp, строка 101 · function

```
bool boost::geometry::strategy::disjoint::spherical_box_box::apply(Box1 const & box1,Box2 const & box2)
```

Возвращает результат detail::box_box_on_spheroid::apply с аргументами box1, box2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает detail::box_box_on_spheroid::apply(box1, box2)
```

<a id="sym-1656869"></a>

## boost::geometry::strategy::disjoint::segment_box_spherical::get_disjoint_point_box_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/disjoint_segment_box.hpp, строка 49 · function

```
disjoint_point_box_strategy_type boost::geometry::strategy::disjoint::segment_box_spherical::get_disjoint_point_box_strategy()
```

Возвращает результат disjoint_point_box_strategy_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает disjoint_point_box_strategy_type()
```

<a id="sym-1656870"></a>

## boost::geometry::strategy::disjoint::segment_box_spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/disjoint_segment_box.hpp, строка 55 · function

```
bool boost::geometry::strategy::disjoint::segment_box_spherical::apply(Segment const & segment,Box const & box)
```

AST · строки 55–67

```
57 Объявляет — geometry::strategy::azimuth::spherical<coordinate_type_t<point_type_t<Segment>>> azimuth_strategy;
59 Возвращает geometry::detail::disjoint::disjoint_segment_box_sphere_or_spheroid < spherical_equatorial_tag >::apply(segment, box, azimuth_strategy, strategy::normalize::spherical_point(), strategy::covered_by::spherical_point_box(), strategy::disjoint::spherical_box_box())
```

<a id="sym-1656871"></a>

## boost::geometry::strategy::distance::detail::compute_cross_track_pair::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 60 · function

```
auto boost::geometry::strategy::distance::detail::compute_cross_track_pair::apply(Point const & p,PointOfSegment const & sp1,PointOfSegment const & sp2)
```

AST · строки 60–97

```
64 Объявляет — CalculationType lon1 = geometry::get_as_radian<0>(sp1);
65 Объявляет — CalculationType lat1 = geometry::get_as_radian<1>(sp1);
66 Объявляет — CalculationType lon2 = geometry::get_as_radian<0>(sp2);
67 Объявляет — CalculationType lat2 = geometry::get_as_radian<1>(sp2);
68 Объявляет — CalculationType lon = geometry::get_as_radian<0>(p);
69 Объявляет — CalculationType lat = geometry::get_as_radian<1>(p);
71 Объявляет — CalculationType const crs_AD = geometry::formula::spherical_azimuth < CalculationType, false >(lon1, lat1, lon, lat).azimuth;
77 Объявляет — auto result = geometry::formula::spherical_azimuth < CalculationType, true >(lon1, lat1, lon2, lat2);
83 Объявляет — CalculationType crs_AB = result.azimuth;
84 Объявляет — CalculationType crs_BA = result.reverse_azimuth - geometry::math::pi<CalculationType>();
87 Объявляет — CalculationType crs_BD = geometry::formula::spherical_azimuth < CalculationType, false >(lon2, lat2, lon, lat).azimuth;
93 Объявляет — CalculationType d_crs1 = crs_AD - crs_AB;
94 Объявляет — CalculationType d_crs2 = crs_BD - crs_BA;
96 Возвращает std::pair<CalculationType, CalculationType>(d_crs1, d_crs2)
```

<a id="sym-1656872"></a>

## boost::geometry::strategy::distance::detail::compute_cross_track_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 103 · function

```
auto boost::geometry::strategy::distance::detail::compute_cross_track_distance::apply(CalculationType const & d_crs1,CalculationType const & d1)
```

AST · строки 103–123

```
106 Объявляет — CalculationType const half(0.5);
107 Объявляет — CalculationType const quarter(0.25);
109 Объявляет — CalculationType sin_d_crs1 = sin(d_crs1);
120 Объявляет — CalculationType d1_x_sin = d1 * sin_d_crs1;
121 Объявляет — CalculationType d = d1_x_sin * (sin_d_crs1 - d1_x_sin);
122 Возвращает d / (half + math::sqrt(quarter - d))
```

<a id="sym-1656873"></a>

## boost::geometry::strategy::distance::comparable::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 424 · prototype

```
boost::geometry::strategy::distance::comparable::cross_track::cross_track()
```

Явное объявление · строки 424–424

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656874"></a>

## boost::geometry::strategy::distance::comparable::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 426 · function

```
boost::geometry::strategy::distance::comparable::cross_track::cross_track(typename Strategy::radius_type const & r)
```

AST · строки 426–428

```
427 Инициализирует — : m_strategy(r)
428 Пустое тело функции.
```

<a id="sym-1656875"></a>

## boost::geometry::strategy::distance::comparable::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 430 · function

```
boost::geometry::strategy::distance::comparable::cross_track::cross_track(Strategy const & s)
```

AST · строки 430–432

```
431 Инициализирует — : m_strategy(s)
432 Пустое тело функции.
```

<a id="sym-1656876"></a>

## boost::geometry::strategy::distance::comparable::cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 441 · function

```
return_type<Point,PointOfSegment>::type boost::geometry::strategy::distance::comparable::cross_track::apply(Point const & p,PointOfSegment const & sp1,PointOfSegment const & sp2) const
```

AST · строки 441–512

```
444 Ветка препроцессора — #if !defined(BOOST_MSVC)
445   Вызывает BOOST_CONCEPT_ASSERT ( (concepts::PointDistanceStrategy<Strategy, Point, PointOfSegment>) )
451 Операция — using return_type = typename return_type<Point, PointOfSegment>::type;
454 Объявляет — return_type d1 = m_strategy.apply(sp1, p);
455 Объявляет — return_type d3 = m_strategy.apply(sp1, sp2);
457 Если (geometry::math::equals(d3, 0.0))
460   Возвращает d1
463 Объявляет — return_type d2 = m_strategy.apply(sp2, p);
465 Объявляет — auto d_crs_pair = detail::compute_cross_track_pair<return_type>::apply( p, sp1, sp2);
469 Объявляет — return_type projection1 = cos(d_crs_pair.first) * d1 / d3;
470 Объявляет — return_type projection2 = cos(d_crs_pair.second) * d2 / d3;
472 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK
473   Операция — std::cout << "Course " << dsv(sp1) << " to " << dsv(p) << " " << crs_AD * geometry::math::r2d<return_type>() << std::endl
475   Операция — std::cout << "Course " << dsv(sp1) << " to " << dsv(sp2) << " " << crs_AB * geometry::math::r2d<return_type>() << std::endl
477   Операция — std::cout << "Course " << dsv(sp2) << " to " << dsv(sp1) << " " << crs_BA * geometry::math::r2d<return_type>() << std::endl
479   Операция — std::cout << "Course " << dsv(sp2) << " to " << dsv(p) << " " << crs_BD * geometry::math::r2d<return_type>() << std::endl
481   Операция — std::cout << "Projection AD-AB " << projection1 << " : " << d_crs1 * geometry::math::r2d<return_type>() << std::endl
483   Операция — std::cout << "Projection BD-BA " << projection2 << " : " << d_crs2 * geometry::math::r2d<return_type>() << std::endl
485   Операция — std::cout << " d1: " << (d1 ) << " d2: " << (d2 ) << std::endl
490 Если (projection1 > 0.0 && projection2 > 0.0)
492   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK
493     Объявляет — return_type XTD = radius() * geometry::math::abs( asin( sin( d1 ) * sin( d_crs1 ) ));
495     Операция — std::cout << "Projection ON the segment" << std::endl
496     Операция — std::cout << "XTD: " << XTD << " d1: " << (d1 * radius()) << " d2: " << (d2 * radius()) << std::endl
501   Возвращает detail::compute_cross_track_distance::apply( d_crs_pair.first, d1)
504 Иначе
506   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK
507     Операция — std::cout << "Projection OUTSIDE the segment" << std::endl
510   Возвращает return_type( (std::min)( d1 , d2 ) )
```

<a id="sym-1656877"></a>

## boost::geometry::strategy::distance::comparable::cross_track::vertical_or_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 515 · function

```
radius_type boost::geometry::strategy::distance::comparable::cross_track::vertical_or_meridian(T1 lat1,T2 lat2) const
```

AST · строки 515–518

```
517 Возвращает m_strategy.radius() * (lat1 - lat2)
```

<a id="sym-1656878"></a>

## boost::geometry::strategy::distance::comparable::cross_track::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 520 · function

```
Strategy::radius_type boost::geometry::strategy::distance::comparable::cross_track::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–521

```
521 Возвращает m_strategy.radius()
```

<a id="sym-1656879"></a>

## boost::geometry::strategy::distance::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 568 · function

```
boost::geometry::strategy::distance::cross_track::cross_track()
```

AST · строки 568–569

```
569 Пустое тело функции.
```

<a id="sym-1656880"></a>

## boost::geometry::strategy::distance::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 571 · function

```
boost::geometry::strategy::distance::cross_track::cross_track(typename Strategy::radius_type const & r)
```

AST · строки 571–573

```
572 Инициализирует — : m_strategy(r)
573 Пустое тело функции.
```

<a id="sym-1656881"></a>

## boost::geometry::strategy::distance::cross_track::cross_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 575 · function

```
boost::geometry::strategy::distance::cross_track::cross_track(Strategy const & s)
```

AST · строки 575–577

```
576 Инициализирует — : m_strategy(s)
577 Пустое тело функции.
```

<a id="sym-1656882"></a>

## boost::geometry::strategy::distance::cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 585 · function

```
auto boost::geometry::strategy::distance::cross_track::apply(Point const & p,PointOfSegment const & sp1,PointOfSegment const & sp2) const
```

AST · строки 585–610

```
590 Ветка препроцессора — #if !defined(BOOST_MSVC)
591   Вызывает BOOST_CONCEPT_ASSERT ( (concepts::PointDistanceStrategy<Strategy, Point, PointOfSegment>) )
596 Операция — using return_type = typename return_type<Point, PointOfSegment>::type;
597 Операция — using this_type = cross_track<CalculationType, Strategy>;
599 Операция — using comparable_type = typename services::comparable_type < this_type >::type;
604 Объявляет — comparable_type cstrategy = services::get_comparable<this_type>::apply(m_strategy);
607 Объявляет — return_type const a = cstrategy.apply(p, sp1, sp2);
608 Объявляет — return_type const c = return_type(2.0) * asin(math::sqrt(a));
609 Возвращает c * radius()
```

<a id="sym-1656883"></a>

## boost::geometry::strategy::distance::cross_track::vertical_or_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 613 · function

```
radius_type boost::geometry::strategy::distance::cross_track::vertical_or_meridian(T1 lat1,T2 lat2) const
```

AST · строки 613–616

```
615 Возвращает m_strategy.radius() * (lat1 - lat2)
```

<a id="sym-1656884"></a>

## boost::geometry::strategy::distance::cross_track::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 618 · function

```
Strategy::radius_type boost::geometry::strategy::distance::cross_track::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–619

```
619 Возвращает m_strategy.radius()
```

<a id="sym-1656885"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 668 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(cross_track<CalculationType,Strategy> const & strategy)
```

AST · строки 668–671

```
670 Возвращает comparable_type(strategy.radius())
```

<a id="sym-1656886"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 692 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(cross_track<CalculationType,Strategy> const &,T const & distance)
```

AST · строки 692–695

```
694 Возвращает distance
```

<a id="sym-1656887"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 735 · function

```
this_type boost::geometry::strategy::distance::services::get_comparable::apply(this_type const & input)
```

AST · строки 735–738

```
737 Возвращает input
```

<a id="sym-1656888"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track.hpp, строка 759 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(strategy_type const & strategy,T const & distance)
```

AST · строки 759–765

```
762 Объявляет — return_type const s = sin( (distance / strategy.radius()) / return_type(2.0) );
764 Возвращает s * s
```

<a id="sym-1656889"></a>

## boost::geometry::strategy::distance::details::cross_track_box_box_generic::diagonal_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 51 · function

```
ReturnType boost::geometry::strategy::distance::details::cross_track_box_box_generic::diagonal_case(Point1 const & topA,Point2 const & topB,Point1 const & bottomA,Point2 const & bottomB,bool north_shortest,bool non_overlap,PPStrategy const & pp_strategy,PSStrategy const & ps_strategy)
```

AST · строки 51–73

```
60 Если (north_shortest && non_overlap)
62   Возвращает pp_strategy.apply(topA, bottomB)
64 Если (north_shortest && !non_overlap)
66   Возвращает ps_strategy.apply(topA, topB, bottomB)
68 Если (!north_shortest && non_overlap)
70   Возвращает pp_strategy.apply(bottomA, topB)
72 Возвращает ps_strategy.apply(bottomA, topB, bottomB)
```

<a id="sym-1656890"></a>

## boost::geometry::strategy::distance::details::cross_track_box_box_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 83 · function

```
ReturnType boost::geometry::strategy::distance::details::cross_track_box_box_generic::apply(Box1 const & box1,Box2 const & box2,PPStrategy const & pp_strategy,PSStrategy const & ps_strategy)
```

AST · строки 83–253

```
92 Операция — using box_point_type1 = point_type_t<Box1>;
93 Операция — using box_point_type2 = point_type_t<Box2>;
95 Объявляет — box_point_type1 bottom_left1, bottom_right1, top_left1, top_right1;
96 Вызывает geometry::detail::assign_box_corners(box1, bottom_left1, bottom_right1, top_left1, top_right1)
100 Объявляет — box_point_type2 bottom_left2, bottom_right2, top_left2, top_right2;
101 Вызывает geometry::detail::assign_box_corners(box2, bottom_left2, bottom_right2, top_left2, top_right2)
105 Объявляет — ReturnType lon_min1 = geometry::get_as_radian<0>(bottom_left1);
106 Объявляет — ReturnType const lat_min1 = geometry::get_as_radian<1>(bottom_left1);
107 Объявляет — ReturnType lon_max1 = geometry::get_as_radian<0>(top_right1);
108 Объявляет — ReturnType const lat_max1 = geometry::get_as_radian<1>(top_right1);
110 Объявляет — ReturnType lon_min2 = geometry::get_as_radian<0>(bottom_left2);
111 Объявляет — ReturnType const lat_min2 = geometry::get_as_radian<1>(bottom_left2);
112 Объявляет — ReturnType lon_max2 = geometry::get_as_radian<0>(top_right2);
113 Объявляет — ReturnType const lat_max2 = geometry::get_as_radian<1>(top_right2);
115 Объявляет — ReturnType const two_pi = math::two_pi<ReturnType>();
119 Объявляет — bool right_wrap;
121 Если (lon_min2 > 0 && lon_max2 < 0)
123   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
124     Операция — std::cout << "(box2 crosses antimeridian)"
126   Записывает в right_wrap значение lon_min2 - lon_max1 < lon_min1 - lon_max2
127   Обновляет lon_max2 операцией += с two_pi
128   Если (lon_min1 > 0 && lon_max1 < 0)
130     Обновляет lon_max1 операцией += с two_pi
133 Иначе
133   Если (lon_min1 > 0 && lon_max1 < 0)
135     Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
136       Операция — std::cout << "(box1 crosses antimeridian)"
138     Возвращает apply(box2, box1, pp_strategy, ps_strategy)
140   Иначе
142     Записывает в right_wrap значение lon_max1 <= lon_min2 ? lon_min2 - lon_max1 < two_pi - (lon_max2 - lon_min1) : lon_min1 - lon_max2 > two_pi - (lon_max1 - lon_min2)
153 Объявляет — bool lon_min12 = lon_min1 <= lon_min2;
154 Объявляет — bool right = lon_max1 <= lon_min2;
155 Объявляет — bool left = lon_min1 >= lon_max2;
156 Объявляет — bool lon_max12 = lon_max1 <= lon_max2;
158 Если ((lon_min12 && !right) || (!left && !lon_max12) || (!lon_min12 && lon_max12))
162   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
163     Операция — std::cout << "(up-down)\n"
165   Если (lat_min1 > lat_max2)
167     Возвращает geometry::strategy::distance::services::result_from_distance < PSStrategy, box_point_type1, box_point_type2 >::apply(ps_strategy, ps_strategy .vertical_or_meridian(lat_min1, lat_max2))
173   Иначе
173     Если (lat_max1 < lat_min2)
175       Возвращает geometry::strategy::distance::services::result_from_distance < PSStrategy, box_point_type1, box_point_type2 >::apply(ps_strategy, ps_strategy .vertical_or_meridian(lat_min2, lat_max1))
181     Иначе
184       Возвращает ReturnType(0)
190 Объявляет — bool bottom_max;
192 Объявляет — ReturnType top_common = (std::min)(lat_max1, lat_max2);
193 Объявляет — ReturnType bottom_common = (std::max)(lat_min1, lat_min2);
196 Объявляет — bool north_shortest = top_common + bottom_common > 0;
198 Объявляет — bool non_overlap = top_common < bottom_common;
200 Если (north_shortest)
202   Записывает в bottom_max значение lat_max1 >= lat_max2
204 Иначе
206   Записывает в bottom_max значение lat_min1 <= lat_min2
209 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
210   Операция — std::cout << "(diagonal)"
212 Если (bottom_max && !right_wrap)
214   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
215     Операция — std::cout << "(bottom left)"
217   Возвращает diagonal_case(top_right2, top_left1, bottom_right2, bottom_left1, north_shortest, non_overlap, pp_strategy, ps_strategy)
222 Если (bottom_max && right_wrap)
224   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
225     Операция — std::cout << "(bottom right)"
227   Возвращает diagonal_case(top_left2, top_right1, bottom_left2, bottom_right1, north_shortest, non_overlap, pp_strategy, ps_strategy)
232 Если (!bottom_max && !right_wrap)
234   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
235     Операция — std::cout << "(top left)"
237   Возвращает diagonal_case(top_left1, top_right2, bottom_left1, bottom_right2, north_shortest, non_overlap, pp_strategy, ps_strategy)
242 Если (!bottom_max && right_wrap)
244   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_CROSS_TRACK_BOX_BOX
245     Операция — std::cout << "(top right)"
247   Возвращает diagonal_case(top_right1, top_left2, bottom_right1, bottom_left2, north_shortest, non_overlap, pp_strategy, ps_strategy)
252 Возвращает ReturnType(0)
```

<a id="sym-1656891"></a>

## boost::geometry::strategy::distance::cross_track_box_box::cross_track_box_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 317 · function

```
boost::geometry::strategy::distance::cross_track_box_box::cross_track_box_box()
```

AST · строки 317–318

```
318 Пустое тело функции.
```

<a id="sym-1656892"></a>

## boost::geometry::strategy::distance::cross_track_box_box::cross_track_box_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 320 · function

```
boost::geometry::strategy::distance::cross_track_box_box::cross_track_box_box(typename Strategy::radius_type const & r)
```

AST · строки 320–322

```
321 Инициализирует — : m_strategy(r)
322 Пустое тело функции.
```

<a id="sym-1656893"></a>

## boost::geometry::strategy::distance::cross_track_box_box::cross_track_box_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 324 · function

```
boost::geometry::strategy::distance::cross_track_box_box::cross_track_box_box(Strategy const & s)
```

AST · строки 324–326

```
325 Инициализирует — : m_strategy(s)
326 Пустое тело функции.
```

<a id="sym-1656894"></a>

## boost::geometry::strategy::distance::cross_track_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 335 · function

```
return_type<Box1,Box2>::type boost::geometry::strategy::distance::cross_track_box_box::apply(Box1 const & box1,Box2 const & box2) const
```

AST · строки 335–353

```
337 Ветка препроцессора — #if !defined(BOOST_MSVC)
338   Вызывает BOOST_CONCEPT_ASSERT ( (concepts::PointDistanceStrategy < Strategy, point_type_t<Box1>, point_type_t<Box2> >) )
348 Операция — typedef typename return_type<Box1, Box2>::type return_type;
349 Возвращает details::cross_track_box_box_generic <return_type>::apply(box1, box2, m_strategy, ps_strategy_type(m_strategy))
```

<a id="sym-1656895"></a>

## boost::geometry::strategy::distance::cross_track_box_box::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 355 · function

```
Strategy::radius_type boost::geometry::strategy::distance::cross_track_box_box::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает m_strategy.radius()
```

<a id="sym-1656896"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 403 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(this_strategy const & strategy)
```

AST · строки 403–406

```
405 Возвращает comparable_type(strategy.radius())
```

<a id="sym-1656897"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_box_box.hpp, строка 426 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(this_strategy const & strategy,T const & distance)
```

AST · строки 426–437

```
429 Объявляет — Strategy s(strategy.radius());
431 Возвращает result_from_distance < Strategy, point_type_t<Box1>, point_type_t<Box2> >::apply(s, distance)
```

<a id="sym-1656898"></a>

## boost::geometry::strategy::distance::details::cross_track_point_box_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 61 · function

```
ReturnType boost::geometry::strategy::distance::details::cross_track_point_box_generic::apply(Point const & point,Box const & box,Strategy ps_strategy)
```

AST · строки 61–181

```
68 Операция — using box_point_type = point_type_t<Box>;
70 Объявляет — box_point_type bottom_left, bottom_right, top_left, top_right;
71 Вызывает geometry::detail::assign_box_corners(box, bottom_left, bottom_right, top_left, top_right)
75 Объявляет — ReturnType const plon = geometry::get_as_radian<0>(point);
76 Объявляет — ReturnType const plat = geometry::get_as_radian<1>(point);
78 Объявляет — ReturnType const lon_min = geometry::get_as_radian<0>(bottom_left);
79 Объявляет — ReturnType const lat_min = geometry::get_as_radian<1>(bottom_left);
80 Объявляет — ReturnType const lon_max = geometry::get_as_radian<0>(top_right);
81 Объявляет — ReturnType const lat_max = geometry::get_as_radian<1>(top_right);
83 Объявляет — ReturnType const pi = math::pi<ReturnType>();
84 Объявляет — ReturnType const two_pi = math::two_pi<ReturnType>();
86 Операция — using box_point_type = point_type_t<Box>;
97 Если ((plon >= lon_min && plon <= lon_max) || plon + two_pi <= lon_max)
99   Если (plat > lat_max)
101     Возвращает geometry::strategy::distance::services::result_from_distance < Strategy, Point, box_point_type >::apply(ps_strategy, ps_strategy .vertical_or_meridian(plat, lat_max))
107   Иначе
107     Если (plat < lat_min)
109       Возвращает geometry::strategy::distance::services::result_from_distance < Strategy, Point, box_point_type >::apply(ps_strategy, ps_strategy .vertical_or_meridian(lat_min, plat))
115     Иначе
117       Вызывает BOOST_GEOMETRY_ASSERT(plat >= lat_min && plat <= lat_max)
118       Возвращает ReturnType(0)
130 Объявляет — ReturnType const two = 2.0;
131 Объявляет — bool use_left_segment;
132 Если (lon_max > pi)
137   Объявляет — ReturnType const lon_midway = (lon_min - lon_max) / two + pi;
138   Вызывает BOOST_GEOMETRY_ASSERT(lon_midway >= -pi && lon_midway <= pi)
140   Записывает в use_left_segment значение plon > lon_midway
142 Иначе
146   Объявляет — ReturnType const lon_sum = lon_min + lon_max;
147   Если (math::equals(lon_sum, ReturnType(0)))
152     Записывает в use_left_segment значение plon < lon_min
154   Иначе
157     Объявляет — ReturnType lon_midway = (lon_min + lon_max) / two - pi;
160     Если (lon_midway > pi)
162       Обновляет lon_midway операцией -= с two_pi
164     Иначе
164       Если (lon_midway < -pi)
166         Обновляет lon_midway операцией += с two_pi
168     Вызывает BOOST_GEOMETRY_ASSERT(lon_midway >= -pi && lon_midway <= pi)
172     Записывает в use_left_segment значение lon_sum > 0 ? (plon < lon_min && plon >= lon_midway) : (plon <= lon_max || plon > lon_midway)
178 Возвращает use_left_segment ? ps_strategy.apply(point, bottom_left, top_left) : ps_strategy.apply(point, bottom_right, top_right)
```

<a id="sym-1656899"></a>

## boost::geometry::strategy::distance::cross_track_point_box::cross_track_point_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 242 · function

```
boost::geometry::strategy::distance::cross_track_point_box::cross_track_point_box()
```

AST · строки 242–243

```
243 Пустое тело функции.
```

<a id="sym-1656900"></a>

## boost::geometry::strategy::distance::cross_track_point_box::cross_track_point_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 245 · function

```
boost::geometry::strategy::distance::cross_track_point_box::cross_track_point_box(typename Strategy::radius_type const & r)
```

AST · строки 245–247

```
246 Инициализирует — : m_strategy(r)
247 Пустое тело функции.
```

<a id="sym-1656901"></a>

## boost::geometry::strategy::distance::cross_track_point_box::cross_track_point_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 249 · function

```
boost::geometry::strategy::distance::cross_track_point_box::cross_track_point_box(Strategy const & s)
```

AST · строки 249–251

```
250 Инициализирует — : m_strategy(s)
251 Пустое тело функции.
```

<a id="sym-1656902"></a>

## boost::geometry::strategy::distance::cross_track_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 262 · function

```
return_type<Point,Box>::type boost::geometry::strategy::distance::cross_track_point_box::apply(Point const & point,Box const & box) const
```

AST · строки 262–277

```
264 Ветка препроцессора — #if !defined(BOOST_MSVC)
265   Вызывает BOOST_CONCEPT_ASSERT ( (concepts::PointDistanceStrategy < Strategy, Point, point_type_t<Box> >) )
273 Операция — typedef typename return_type<Point, Box>::type return_type;
274 Возвращает details::cross_track_point_box_generic <return_type>::apply(point, box, ps_strategy_type(m_strategy))
```

<a id="sym-1656903"></a>

## boost::geometry::strategy::distance::cross_track_point_box::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 279 · function

```
Strategy::radius_type boost::geometry::strategy::distance::cross_track_point_box::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает m_strategy.radius()
```

<a id="sym-1656904"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 327 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(this_strategy const & strategy)
```

AST · строки 327–330

```
329 Возвращает comparable_type(strategy.radius())
```

<a id="sym-1656905"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_cross_track_point_box.hpp, строка 350 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(this_strategy const & strategy,T const & distance)
```

AST · строки 350–359

```
353 Объявляет — Strategy s(strategy.radius());
355 Возвращает result_from_distance < Strategy, P, point_type_t<Box> >::apply(s, distance)
```

<a id="sym-1656906"></a>

## boost::geometry::strategy::distance::comparable::haversine::haversine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 84 · function

```
boost::geometry::strategy::distance::comparable::haversine::haversine()
```

AST · строки 84–86

```
85 Инициализирует — : m_radius(1.0)
86 Пустое тело функции.
```

<a id="sym-1656907"></a>

## boost::geometry::strategy::distance::comparable::haversine::haversine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 89 · function

```
boost::geometry::strategy::distance::comparable::haversine::haversine(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 89–94

```
90 Инициализирует — : m_radius(strategy_detail::get_radius < RadiusOrSphere >::apply(radius_or_sphere))
94 Пустое тело функции.
```

<a id="sym-1656908"></a>

## boost::geometry::strategy::distance::comparable::haversine::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 98 · function

```
calculation_type<Point1,Point2>::type boost::geometry::strategy::distance::comparable::haversine::apply(Point1 const & p1,Point2 const & p2)
```

AST · строки 98–104

```
100 Возвращает calculate<typename calculation_type<Point1, Point2>::type>( get_as_radian<0>(p1), get_as_radian<1>(p1), get_as_radian<0>(p2), get_as_radian<1>(p2) )
```

<a id="sym-1656909"></a>

## boost::geometry::strategy::distance::comparable::haversine::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 106 · function

```
radius_type boost::geometry::strategy::distance::comparable::haversine::radius() const
```

AST · строки 106–109

```
108 Возвращает m_radius
```

<a id="sym-1656910"></a>

## boost::geometry::strategy::distance::comparable::haversine::calculate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 114 · function

```
R boost::geometry::strategy::distance::comparable::haversine::calculate(T1 const & lon1,T1 const & lat1,T2 const & lon2,T2 const & lat2)
```

AST · строки 114–119

```
117 Возвращает math::hav(lat2 - lat1) + cos(lat1) * cos(lat2) * math::hav(lon2 - lon1)
```

<a id="sym-1656911"></a>

## boost::geometry::strategy::distance::haversine::haversine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 164 · function

```
boost::geometry::strategy::distance::haversine::haversine()
```

AST · строки 164–166

```
165 Инициализирует — : m_radius(1.0)
166 Пустое тело функции.
```

<a id="sym-1656912"></a>

## boost::geometry::strategy::distance::haversine::haversine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 173 · function

```
boost::geometry::strategy::distance::haversine::haversine(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 173–178

```
174 Инициализирует — : m_radius(strategy_detail::get_radius < RadiusOrSphere >::apply(radius_or_sphere))
178 Пустое тело функции.
```

<a id="sym-1656913"></a>

## boost::geometry::strategy::distance::haversine::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 188 · function

```
calculation_type<Point1,Point2>::type boost::geometry::strategy::distance::haversine::apply(Point1 const & p1,Point2 const & p2) const
```

AST · строки 188–194

```
190 Операция — typedef typename calculation_type<Point1, Point2>::type calculation_type;
191 Объявляет — calculation_type const a = comparable_type::apply(p1, p2);
192 Объявляет — calculation_type const c = calculation_type(2.0) * asin(math::sqrt(a));
193 Возвращает calculation_type(m_radius) * c
```

<a id="sym-1656914"></a>

## boost::geometry::strategy::distance::haversine::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 200 · function

```
radius_type boost::geometry::strategy::distance::haversine::radius() const
```

AST · строки 200–203

```
202 Возвращает m_radius
```

<a id="sym-1656915"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 241 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(this_type const & input)
```

AST · строки 241–244

```
243 Возвращает comparable_type(input.radius())
```

<a id="sym-1656916"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 255 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(this_type const &,T const & value)
```

Возвращает результат return_type с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает return_type(value)
```

<a id="sym-1656917"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 289 · function

```
this_type boost::geometry::strategy::distance::services::get_comparable::apply(this_type const & input)
```

AST · строки 289–292

```
291 Возвращает input
```

<a id="sym-1656918"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_haversine.hpp, строка 304 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(strategy_type const & strategy,T const & distance)
```

AST · строки 304–308

```
306 Объявляет — return_type const s = sin((distance / strategy.radius()) / return_type(2));
307 Возвращает s * s
```

<a id="sym-1656919"></a>

## boost::geometry::strategy::distance::generic_segment_box::segment_below_of_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 48 · function

```
ReturnType boost::geometry::strategy::distance::generic_segment_box::segment_below_of_box(SegmentPoint const & p0,SegmentPoint const & p1,BoxPoint const &,BoxPoint const & top_right,BoxPoint const & bottom_left,BoxPoint const & bottom_right,Strategies const & strategies)
```

AST · строки 48–172

```
57 Объявляет — ReturnType result;
58 Объявляет — typename LessEqual::other less_equal;
59 Операция — typedef geometry::model::segment<SegmentPoint> segment_type;
61 Операция — typedef std::conditional_t < std::is_same<typename Strategies::cs_tag, spherical_tag>::value, std::conditional_t < std::is_same < geometry::cs_tag_t<segment_type>, spherical_polar_tag >::value, spherical_polar_tag, spherical_equatorial_tag >, typename Strategies::cs_tag > cs_tag;
75 Операция — typedef geometry::detail::disjoint:: disjoint_segment_box_sphere_or_spheroid<cs_tag> disjoint_sb;
78 Операция — typedef typename disjoint_sb::disjoint_info disjoint_info_type;
80 Объявляет — segment_type seg(p0, p1);
82 Объявляет — geometry::model::box<BoxPoint> input_box;
83 Вызывает geometry::set_from_radian<geometry::min_corner, 0> (input_box, geometry::get_as_radian<0>(bottom_left))
85 Вызывает geometry::set_from_radian<geometry::min_corner, 1> (input_box, geometry::get_as_radian<1>(bottom_left))
87 Вызывает geometry::set_from_radian<geometry::max_corner, 0> (input_box, geometry::get_as_radian<0>(top_right))
89 Вызывает geometry::set_from_radian<geometry::max_corner, 1> (input_box, geometry::get_as_radian<1>(top_right))
92 Объявляет — SegmentPoint p_max;
96 Объявляет — disjoint_info_type disjoint_result = disjoint_sb:: apply(seg, input_box, p_max, strategies.azimuth(), strategies.normalize(p0), strategies.covered_by(p0, input_box), // disjoint strategies.disjoint(input_box, input_box));
103 Если (disjoint_result == disjoint_info_type::intersect)
105   Возвращает 0
108 Если (disjoint_result == disjoint_info_type::disjoint_no_vertex)
110   Операция — using coor_t = coordinate_type_t<SegmentPoint>;
112   Объявляет — geometry::model::box<SegmentPoint> mbr;
113   Вызывает geometry::envelope(seg, mbr, strategies)
115   Объявляет — coor_t lon1 = geometry::get_as_radian<0>(p0);
116   Объявляет — coor_t lat1 = geometry::get_as_radian<1>(p0);
117   Объявляет — coor_t lon2 = geometry::get_as_radian<0>(p1);
118   Объявляет — coor_t lat2 = geometry::get_as_radian<1>(p1);
120   Если (lon1 > lon2)
122     Вызывает std::swap(lon1, lon2)
123     Вызывает std::swap(lat1, lat2)
126   Объявляет — coor_t vertex_lat;
127   Объявляет — coor_t lat_sum = lat1 + lat2;
128   Если (lat_sum > coor_t(0))
130     Записывает в vertex_lat значение geometry::get_as_radian<geometry::max_corner, 1>(mbr)
131   Иначе
132     Записывает в vertex_lat значение geometry::get_as_radian<geometry::min_corner, 1>(mbr)
135   Объявляет — coor_t alp1;
136   Вызывает strategies.azimuth().apply(lon1, lat1, lon2, lat2, alp1)
139   Объявляет — coor_t vertex_lon = geometry::formula::vertex_longitude < coor_t, cs_tag >::apply(lon1, lat1, lon2, lat2, vertex_lat, alp1, strategies.azimuth());
146   Вызывает geometry::set_from_radian<0>(p_max, vertex_lon)
147   Вызывает geometry::set_from_radian<1>(p_max, vertex_lat)
151 Если (less_equal(geometry::get_as_radian<0>(bottom_left), geometry::get_as_radian<0>(p_max)))
154   Записывает в result значение util::numeric_cast<ReturnType>( strategies.distance(bottom_left, seg).apply(bottom_left, p0, p1))
157 Иначе
160   Записывает в result значение geometry::detail::distance::segment_to_box_2D < ReturnType, SegmentPoint, BoxPoint, Strategies >::template call_above_of_box < typename LessEqual::other >(p1, p0, p_max, bottom_right, strategies)
171 Возвращает result
```

<a id="sym-1656920"></a>

## boost::geometry::strategy::distance::generic_segment_box::mirror

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 175 · function

```
void boost::geometry::strategy::distance::generic_segment_box::mirror(SPoint & p0,SPoint & p1,BPoint & bottom_left,BPoint & bottom_right,BPoint & top_left,BPoint & top_right)
```

AST · строки 175–194

```
183 Если (geometry::get<1>(p0) + geometry::get<1>(p1) < 0)
185   Объявляет — BPoint bl = bottom_left;
186   Объявляет — BPoint br = bottom_right;
187   Вызывает geometry::set<1>(p0, geometry::get<1>(p0) * -1)
188   Вызывает geometry::set<1>(p1, geometry::get<1>(p1) * -1)
189   Вызывает geometry::set<1>(bottom_left, geometry::get<1>(top_left) * -1)
190   Вызывает geometry::set<1>(top_left, geometry::get<1>(bl) * -1)
191   Вызывает geometry::set<1>(bottom_right, geometry::get<1>(top_right) * -1)
192   Вызывает geometry::set<1>(top_right, geometry::get<1>(br) * -1)
```

<a id="sym-1656921"></a>

## boost::geometry::strategy::distance::spherical_segment_box::spherical_segment_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 223 · function

```
boost::geometry::strategy::distance::spherical_segment_box::spherical_segment_box()
```

AST · строки 223–224

```
224 Пустое тело функции.
```

<a id="sym-1656922"></a>

## boost::geometry::strategy::distance::spherical_segment_box::spherical_segment_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 226 · function

```
boost::geometry::strategy::distance::spherical_segment_box::spherical_segment_box(typename Strategy::radius_type const & r)
```

AST · строки 226–228

```
227 Инициализирует — : m_strategy(r)
228 Пустое тело функции.
```

<a id="sym-1656923"></a>

## boost::geometry::strategy::distance::spherical_segment_box::spherical_segment_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 230 · function

```
boost::geometry::strategy::distance::spherical_segment_box::spherical_segment_box(Strategy const & s)
```

AST · строки 230–232

```
231 Инициализирует — : m_strategy(s)
232 Пустое тело функции.
```

<a id="sym-1656924"></a>

## boost::geometry::strategy::distance::spherical_segment_box::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 234 · function

```
Strategy::radius_type boost::geometry::strategy::distance::spherical_segment_box::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает m_strategy.radius()
```

<a id="sym-1656925"></a>

## boost::geometry::strategy::distance::spherical_segment_box::segment_below_of_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 247 · function

```
ReturnType boost::geometry::strategy::distance::spherical_segment_box::segment_below_of_box(SegmentPoint const & p0,SegmentPoint const & p1,BoxPoint const & top_left,BoxPoint const & top_right,BoxPoint const & bottom_left,BoxPoint const & bottom_right,Strategies const & strategies) const
```

AST · строки 247–261

```
255 Возвращает generic_segment_box::segment_below_of_box < LessEqual, ReturnType >(p0,p1,top_left,top_right,bottom_left,bottom_right, strategies)
```

<a id="sym-1656926"></a>

## boost::geometry::strategy::distance::spherical_segment_box::mirror

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 264 · function

```
void boost::geometry::strategy::distance::spherical_segment_box::mirror(SPoint & p0,SPoint & p1,BPoint & bottom_left,BPoint & bottom_right,BPoint & top_left,BPoint & top_right)
```

Передаёт управление generic_segment_box::mirror с аргументами p0, p1, bottom_left, bottom_right, top_left, top_right. Сам вызов записан как отдельная инструкция.

AST · строки 264–275

```
272 Вызывает generic_segment_box::mirror(p0, p1, bottom_left, bottom_right, top_left, top_right)
```

<a id="sym-1656927"></a>

## boost::geometry::strategy::distance::services::get_comparable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 317 · function

```
comparable_type boost::geometry::strategy::distance::services::get_comparable::apply(spherical_segment_box<CalculationType,Strategy> const &)
```

Возвращает результат comparable_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает comparable_type()
```

<a id="sym-1656928"></a>

## boost::geometry::strategy::distance::services::result_from_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/distance_segment_box.hpp, строка 338 · function

```
return_type boost::geometry::strategy::distance::services::result_from_distance::apply(spherical_segment_box<CalculationType,Strategy> const &,T const & value)
```

AST · строки 338–344

```
342 Объявляет — Strategy s;
343 Возвращает result_from_distance<Strategy, PS, PB>::apply(s, value)
```

<a id="sym-1656929"></a>

## boost::geometry::strategy_detail::get_radius::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/get_radius.hpp, строка 40 · function

```
type boost::geometry::strategy_detail::get_radius::apply(RadiusTypeOrSphere const & sphere)
```

AST · строки 40–43

```
42 Возвращает geometry::get_radius<0>(sphere)
```

<a id="sym-1656930"></a>

## boost::geometry::strategy_detail::get_radius::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/get_radius.hpp, строка 50 · function

```
type boost::geometry::strategy_detail::get_radius::apply(RadiusTypeOrSphere const & radius)
```

AST · строки 50–53

```
52 Возвращает radius
```

<a id="sym-1656931"></a>

## boost::geometry::strategy_detail::get_radius::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/get_radius.hpp, строка 68 · function

```
get_radius<RadiusOrSphere>::type boost::geometry::strategy_detail::get_radius::apply(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 68–71

```
70 Возвращает get_radius<RadiusOrSphere>::apply(radius_or_sphere)
```

<a id="sym-1656932"></a>

## boost::geometry::strategy::intersection::ecef_segments::segment_intersection_info::segment_intersection_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 105 · function

```
boost::geometry::strategy::intersection::ecef_segments::segment_intersection_info::segment_intersection_info(CalcPolicy const & calc)
```

AST · строки 105–107

```
106 Инициализирует — : calc_policy(calc)
107 Пустое тело функции.
```

<a id="sym-1656933"></a>

## boost::geometry::strategy::intersection::ecef_segments::segment_intersection_info::calculate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 110 · function

```
void boost::geometry::strategy::intersection::ecef_segments::segment_intersection_info::calculate(Point & point,Segment1 const & a,Segment2 const & b) const
```

AST · строки 110–133

```
112 Если (ip_flag == ipi_inters)
115   Записывает в point значение calc_policy.template from_cart3d<Point>(intersection_point)
117 Иначе
117   Если (ip_flag == ipi_at_a1)
119     Вызывает detail::assign_point_from_index<0>(a, point)
121   Иначе
121     Если (ip_flag == ipi_at_a2)
123       Вызывает detail::assign_point_from_index<1>(a, point)
125     Иначе
125       Если (ip_flag == ipi_at_b1)
127         Вызывает detail::assign_point_from_index<0>(b, point)
129       Иначе
131         Вызывает detail::assign_point_from_index<1>(b, point)
```

<a id="sym-1656934"></a>

## boost::geometry::strategy::intersection::ecef_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 151 · function

```
Policy::return_type boost::geometry::strategy::intersection::ecef_segments::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,Policy const &)
```

AST · строки 151–439

```
158 Объявляет — CalcPolicy const calc_policy = CalcPolicy();
160 Операция — typedef typename UniqueSubRange1::point_type point1_type;
161 Операция — typedef typename UniqueSubRange2::point_type point2_type;
163 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<point1_type>) )
164 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<point2_type>) )
166 Объявляет — point1_type const& a1 = range_p.at(0);
167 Объявляет — point1_type const& a2 = range_p.at(1);
168 Объявляет — point2_type const& b1 = range_q.at(0);
169 Объявляет — point2_type const& b2 = range_q.at(1);
171 Операция — typedef model::referring_segment<point1_type const> segment1_type;
172 Операция — typedef model::referring_segment<point2_type const> segment2_type;
173 Объявляет — segment1_type const a(a1, a2);
174 Объявляет — segment2_type const b(b1, b2);
177 Объявляет — bool a_is_point = equals_point_point(a1, a2);
178 Объявляет — bool b_is_point = equals_point_point(b1, b2);
180 Если (a_is_point && b_is_point)
182   Возвращает equals_point_point(a1, b2) ? Policy::degenerate(a, true) : Policy::disjoint()
188 Операция — typedef typename select_calculation_type <segment1_type, segment2_type, CalculationType>::type calc_t;
191 Объявляет — calc_t const c0 = 0;
192 Объявляет — calc_t const c1 = 1;
194 Операция — typedef model::point<calc_t, 3, cs::cartesian> vec3d_t;
196 Объявляет — vec3d_t const a1v = calc_policy.template to_cart3d<vec3d_t>(a1);
197 Объявляет — vec3d_t const a2v = calc_policy.template to_cart3d<vec3d_t>(a2);
198 Объявляет — vec3d_t const b1v = calc_policy.template to_cart3d<vec3d_t>(b1);
199 Объявляет — vec3d_t const b2v = calc_policy.template to_cart3d<vec3d_t>(b2);
201 Объявляет — bool degen_neq_coords = false;
202 Объявляет — side_info sides;
204 Объявляет — typename CalcPolicy::template plane<vec3d_t> plane2 = calc_policy.get_plane(b1v, b2v);
207 Объявляет — calc_t dist_b1_b2 = 0;
208 Если (! b_is_point)
210   Вызывает calculate_dist(b1v, b2v, plane2, dist_b1_b2)
211   Если (math::equals(dist_b1_b2, c0))
213     Записывает в degen_neq_coords значение true
214     Записывает в b_is_point значение true
215     Записывает в dist_b1_b2 значение 0
217   Иначе
220     Операция — sides.set<0>(plane2.side_value(a1v), plane2.side_value(a2v))
221     Если (sides.same<0>())
224       Возвращает Policy::disjoint()
229 Объявляет — typename CalcPolicy::template plane<vec3d_t> plane1 = calc_policy.get_plane(a1v, a2v);
232 Объявляет — calc_t dist_a1_a2 = 0;
233 Если (! a_is_point)
235   Вызывает calculate_dist(a1v, a2v, plane1, dist_a1_a2)
236   Если (math::equals(dist_a1_a2, c0))
238     Записывает в degen_neq_coords значение true
239     Записывает в a_is_point значение true
240     Записывает в dist_a1_a2 значение 0
242   Иначе
245     Операция — sides.set<1>(plane1.side_value(b1v), plane1.side_value(b2v))
246     Если (sides.same<1>())
249       Возвращает Policy::disjoint()
256 Объявляет — calc_t len1 = 0;
258 Если (! a_is_point && ! detail::vec_normalize(plane1.normal, len1))
260   Записывает в a_is_point значение true
261   Если (sides.get<0, 0>() == 0 || sides.get<0, 1>() == 0)
263     Операция — sides.set<0>(0, 0)
267 Объявляет — calc_t len2 = 0;
268 Если (! b_is_point && ! detail::vec_normalize(plane2.normal, len2))
270   Записывает в b_is_point значение true
271   Если (sides.get<1, 0>() == 0 || sides.get<1, 1>() == 0)
273     Операция — sides.set<1>(0, 0)
278 Если (a_is_point && b_is_point)
280   Возвращает equals_point_point(a1, b2) ? Policy::degenerate(a, true) : Policy::disjoint()
289 Объявляет — bool collinear = sides.collinear();
291 Если (! collinear)
303   Если (sides.get<0, 0>() == 0 && sides.get<0, 1>() == 0)
305     Записывает в collinear значение true
306     Операция — sides.set<1>(0, 0)
308   Иначе
308     Если (sides.get<1, 0>() == 0 && sides.get<1, 1>() == 0)
310       Записывает в collinear значение true
311       Операция — sides.set<0>(0, 0)
315 Объявляет — calc_t dot_n1n2 = dot_product(plane1.normal, plane2.normal);
321 Если (! collinear && math::equals(math::abs(dot_n1n2), c1))
323   Записывает в collinear значение true
324   Операция — sides.set<0>(0, 0)
325   Операция — sides.set<1>(0, 0)
328 Если (collinear)
330   Если (a_is_point)
332     Возвращает collinear_one_degenerated<Policy, calc_t>(a, true, b1, b2, a1, a2, b1v, b2v, plane2, a1v, a2v, dist_b1_b2, degen_neq_coords)
335   Иначе
335     Если (b_is_point)
338       Возвращает collinear_one_degenerated<Policy, calc_t>(b, false, a1, a2, b1, b2, a1v, a2v, plane1, b1v, b2v, dist_a1_a2, degen_neq_coords)
341     Иначе
343       Объявляет — calc_t dist_a1_b1, dist_a1_b2;
344       Объявляет — calc_t dist_b1_a1, dist_b1_a2;
345       Вызывает calculate_collinear_data(a1, a2, b1, b2, a1v, a2v, plane1, b1v, b2v, dist_a1_a2, dist_a1_b1)
346       Вызывает calculate_collinear_data(a1, a2, b2, b1, a1v, a2v, plane1, b2v, b1v, dist_a1_a2, dist_a1_b2)
347       Вызывает calculate_collinear_data(b1, b2, a1, a2, b1v, b2v, plane2, a1v, a2v, dist_b1_b2, dist_b1_a1)
348       Вызывает calculate_collinear_data(b1, b2, a2, a1, b1v, b2v, plane2, a2v, a1v, dist_b1_b2, dist_b1_a2)
359       Объявляет — segment_ratio<calc_t> ra_from(dist_b1_a1, dist_b1_b2);
360       Объявляет — segment_ratio<calc_t> ra_to(dist_b1_a2, dist_b1_b2);
361       Объявляет — segment_ratio<calc_t> rb_from(dist_a1_b1, dist_a1_a2);
362       Объявляет — segment_ratio<calc_t> rb_to(dist_a1_b2, dist_a1_a2);
365       Объявляет — int const a1_wrt_b = position_value(c0, dist_a1_b1, dist_a1_b2);
366       Объявляет — int const a2_wrt_b = position_value(dist_a1_a2, dist_a1_b1, dist_a1_b2);
367       Объявляет — int const b1_wrt_a = position_value(c0, dist_b1_a1, dist_b1_a2);
368       Объявляет — int const b2_wrt_a = position_value(dist_b1_b2, dist_b1_a1, dist_b1_a2);
370       Если (a1_wrt_b == 1)
372         Вызывает ra_from.assign(0, dist_b1_b2)
373         Вызывает rb_from.assign(0, dist_a1_a2)
375       Иначе
375         Если (a1_wrt_b == 3)
377           Вызывает ra_from.assign(dist_b1_b2, dist_b1_b2)
378           Вызывает rb_to.assign(0, dist_a1_a2)
381       Если (a2_wrt_b == 1)
383         Вызывает ra_to.assign(0, dist_b1_b2)
384         Вызывает rb_from.assign(dist_a1_a2, dist_a1_a2)
386       Иначе
386         Если (a2_wrt_b == 3)
388           Вызывает ra_to.assign(dist_b1_b2, dist_b1_b2)
389           Вызывает rb_to.assign(dist_a1_a2, dist_a1_a2)
392       Если ((a1_wrt_b < 1 && a2_wrt_b < 1) || (a1_wrt_b > 3 && a2_wrt_b > 3))
394         Возвращает Policy::disjoint()
397       Объявляет — bool const opposite = dot_n1n2 < c0;
399       Возвращает Policy::segments_collinear(a, b, opposite, a1_wrt_b, a2_wrt_b, b1_wrt_a, b2_wrt_a, ra_from, ra_to, rb_from, rb_to)
404 Иначе
406   Если (a_is_point || b_is_point)
408     Возвращает Policy::disjoint()
411   Объявляет — vec3d_t i1;
412   Объявляет — intersection_point_flag ip_flag;
413   Объявляет — calc_t dist_a1_i1, dist_b1_i1;
414   Если (calculate_ip_data(a1, a2, b1, b2, a1v, a2v, b1v, b2v, plane1, plane2, calc_policy, sides, dist_a1_a2, dist_b1_b2, i1, dist_a1_i1, dist_b1_i1, ip_flag))
420     Объявляет — segment_intersection_info < calc_t, segment_ratio<calc_t>, vec3d_t > sinfo(calc_policy);
427     Вызывает sinfo.ra.assign(dist_a1_i1, dist_a1_a2)
428     Вызывает sinfo.rb.assign(dist_b1_i1, dist_b1_b2)
429     Записывает в sinfo.intersection_point значение i1
430     Записывает в sinfo.ip_flag значение ip_flag
432     Возвращает Policy::segments_crosses(sides, sinfo, a, b)
434   Иначе
436     Возвращает Policy::disjoint()
```

<a id="sym-1656935"></a>

## boost::geometry::strategy::intersection::ecef_segments::collinear_one_degenerated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 444 · function

```
Policy::return_type boost::geometry::strategy::intersection::ecef_segments::collinear_one_degenerated(Segment const & segment,bool degenerated_a,Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const & b2,Vec3d const & a1v,Vec3d const & a2v,Plane const & plane,Vec3d const & b1v,Vec3d const & b2v,CalcT const & dist_1_2,bool degen_neq_coords)
```

AST · строки 444–457

```
453 Объявляет — CalcT dist_1_o;
454 Возвращает ! calculate_collinear_data(a1, a2, b1, b2, a1v, a2v, plane, b1v, b2v, dist_1_2, dist_1_o, degen_neq_coords) ? Policy::disjoint() : Policy::one_degenerate(segment, segment_ratio<CalcT>(dist_1_o, dist_1_2), degenerated_a)
```

<a id="sym-1656936"></a>

## boost::geometry::strategy::intersection::ecef_segments::calculate_collinear_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 460 · function

```
bool boost::geometry::strategy::intersection::ecef_segments::calculate_collinear_data(Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const &,Vec3d const & a1v,Vec3d const & a2v,Plane const & plane1,Vec3d const & b1v,Vec3d const & b2v,CalcT const & dist_a1_a2,CalcT & dist_a1_b1,bool degen_neq_coords=false)
```

AST · строки 460–509

```
472 Вызывает calculate_dist(a1v, a2v, plane1, b1v, dist_a1_b1)
475 Если (is_endpoint_equal(dist_a1_b1, a1, b1))
477   Записывает в dist_a1_b1 значение 0
478   Возвращает true
481 Иначе
481   Если (is_endpoint_equal(dist_a1_a2 - dist_a1_b1, a2, b1))
483     Записывает в dist_a1_b1 значение dist_a1_a2
484     Возвращает true
488 Если (degen_neq_coords)
490   Объявляет — static CalcT const c0 = 0;
492   Объявляет — CalcT dist_a1_b2 = 0;
493   Вызывает calculate_dist(a1v, a2v, plane1, b2v, dist_a1_b2)
495   Если (math::equals(dist_a1_b2, c0))
497     Записывает в dist_a1_b1 значение 0
498     Возвращает true
500   Иначе
500     Если (math::equals(dist_a1_a2 - dist_a1_b2, c0))
502       Записывает в dist_a1_b1 значение dist_a1_a2
503       Возвращает true
508 Возвращает segment_ratio<CalcT>(dist_a1_b1, dist_a1_a2).on_segment()
```

<a id="sym-1656937"></a>

## boost::geometry::strategy::intersection::ecef_segments::calculate_ip_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 512 · function

```
bool boost::geometry::strategy::intersection::ecef_segments::calculate_ip_data(Point1 const & a1,Point1 const & a2,Point2 const & b1,Point2 const & b2,Vec3d const & a1v,Vec3d const & a2v,Vec3d const & b1v,Vec3d const & b2v,Plane const & plane1,Plane const & plane2,CalcPolicy const & calc_policy,side_info const & sides,CalcT const & dist_a1_a2,CalcT const & dist_b1_b2,Vec3d & ip,CalcT & dist_a1_ip,CalcT & dist_b1_ip,intersection_point_flag & ip_flag)
```

AST · строки 512–655

```
527 Объявляет — Vec3d ip1, ip2;
528 Вызывает calc_policy.intersection_points(plane1, plane2, ip1, ip2)
530 Вызывает calculate_dist(a1v, a2v, plane1, ip1, dist_a1_ip)
531 Записывает в ip значение ip1
535 Объявляет — CalcT const d = abs_distance(dist_a1_a2, dist_a1_ip);
536 Если (d > CalcT(0))
540   Объявляет — CalcT const dist_a1_i2 = dist_of_i2(dist_a1_ip);
541   Объявляет — CalcT const d2 = abs_distance(dist_a1_a2, dist_a1_i2);
542   Если (d2 < d)
544     Записывает в dist_a1_ip значение dist_a1_i2
545     Записывает в ip значение ip2
550 Объявляет — bool is_on_a = false, is_near_a1 = false, is_near_a2 = false;
551 Если (! is_potentially_crossing(dist_a1_a2, dist_a1_ip, is_on_a, is_near_a1, is_near_a2))
553   Возвращает false
556 Вызывает calculate_dist(b1v, b2v, plane2, ip, dist_b1_ip)
558 Объявляет — bool is_on_b = false, is_near_b1 = false, is_near_b2 = false;
559 Если (! is_potentially_crossing(dist_b1_b2, dist_b1_ip, is_on_b, is_near_b1, is_near_b2))
561   Возвращает false
565 Если (is_near_a1)
567   Если (is_near_b1 && equals_point_point(a1, b1))
569     Записывает в dist_a1_ip значение 0
570     Записывает в dist_b1_ip значение 0
572     Записывает в ip_flag значение ipi_at_a1
573     Возвращает true
576   Если (is_near_b2 && equals_point_point(a1, b2))
578     Записывает в dist_a1_ip значение 0
579     Записывает в dist_b1_ip значение dist_b1_b2
581     Записывает в ip_flag значение ipi_at_a1
582     Возвращает true
586 Если (is_near_a2)
588   Если (is_near_b1 && equals_point_point(a2, b1))
590     Записывает в dist_a1_ip значение dist_a1_a2
591     Записывает в dist_b1_ip значение 0
593     Записывает в ip_flag значение ipi_at_a2
594     Возвращает true
597   Если (is_near_b2 && equals_point_point(a2, b2))
599     Записывает в dist_a1_ip значение dist_a1_a2
600     Записывает в dist_b1_ip значение dist_b1_b2
602     Записывает в ip_flag значение ipi_at_a2
603     Возвращает true
610 Если (is_on_a)
612   Если (is_near_b1 && sides.template get<1, 0>() == 0)
614     Вызывает calculate_dist(a1v, a2v, plane1, b1v, dist_a1_ip)
615     Записывает в dist_b1_ip значение 0
617     Записывает в ip_flag значение ipi_at_b1
618     Возвращает true
621   Если (is_near_b2 && sides.template get<1, 1>() == 0)
623     Вызывает calculate_dist(a1v, a2v, plane1, b2v, dist_a1_ip)
624     Записывает в dist_b1_ip значение dist_b1_b2
626     Записывает в ip_flag значение ipi_at_b2
627     Возвращает true
631 Если (is_on_b)
633   Если (is_near_a1 && sides.template get<0, 0>() == 0)
635     Записывает в dist_a1_ip значение 0
636     Вызывает calculate_dist(b1v, b2v, plane2, a1v, dist_b1_ip)
638     Записывает в ip_flag значение ipi_at_a1
639     Возвращает true
642   Если (is_near_a2 && sides.template get<0, 1>() == 0)
644     Записывает в dist_a1_ip значение dist_a1_a2
645     Вызывает calculate_dist(b1v, b2v, plane2, a2v, dist_b1_ip)
647     Записывает в ip_flag значение ipi_at_a2
648     Возвращает true
652 Записывает в ip_flag значение ipi_inters
654 Возвращает is_on_a && is_on_b
```

<a id="sym-1656938"></a>

## boost::geometry::strategy::intersection::ecef_segments::calculate_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 658 · function

```
void boost::geometry::strategy::intersection::ecef_segments::calculate_dist(Vec3d const & a1v,Vec3d const & a2v,Plane const & plane1,CalcT & dist_a1_a2)
```

AST · строки 658–666

```
663 Объявляет — static CalcT const c1 = 1;
664 Объявляет — CalcT const cos_a1_a2 = plane1.cos_angle_between(a1v, a2v);
665 Записывает в dist_a1_a2 значение -cos_a1_a2 + c1
```

<a id="sym-1656939"></a>

## boost::geometry::strategy::intersection::ecef_segments::calculate_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 669 · function

```
void boost::geometry::strategy::intersection::ecef_segments::calculate_dist(Vec3d const & a1v,Vec3d const &,Plane const & plane1,Vec3d const & i1,CalcT & dist_a1_i1)
```

AST · строки 669–690

```
675 Объявляет — static CalcT const c1 = 1;
676 Объявляет — static CalcT const c2 = 2;
677 Объявляет — static CalcT const c4 = 4;
679 Объявляет — bool is_forward = true;
680 Объявляет — CalcT cos_a1_i1 = plane1.cos_angle_between(a1v, i1, is_forward);
681 Записывает в dist_a1_i1 значение -cos_a1_i1 + c1
682 Если (! is_forward)
684   Записывает в dist_a1_i1 значение -dist_a1_i1
686 Если (dist_a1_i1 <= -c2)
688   Обновляет dist_a1_i1 операцией += с c4
```

<a id="sym-1656940"></a>

## boost::geometry::strategy::intersection::ecef_segments::dist_of_i2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 706 · function

```
CalcT boost::geometry::strategy::intersection::ecef_segments::dist_of_i2(CalcT const & dist_a1_i1)
```

AST · строки 706–717

```
708 Объявляет — CalcT const c2 = 2;
709 Объявляет — CalcT const c4 = 4;
711 Объявляет — CalcT dist_a1_i2 = dist_a1_i1 - c2;
712 Если (dist_a1_i2 <= -c2)
714   Обновляет dist_a1_i2 операцией += с c4
716 Возвращает dist_a1_i2
```

<a id="sym-1656941"></a>

## boost::geometry::strategy::intersection::ecef_segments::abs_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 720 · function

```
CalcT boost::geometry::strategy::intersection::ecef_segments::abs_distance(CalcT const & dist_a1_a2,CalcT const & dist_a1_i1)
```

AST · строки 720–728

```
722 Если (dist_a1_i1 < CalcT(0))
723   Возвращает -dist_a1_i1
724 Иначе
724   Если (dist_a1_i1 > dist_a1_a2)
725     Возвращает dist_a1_i1 - dist_a1_a2
726   Иначе
727     Возвращает CalcT(0)
```

<a id="sym-1656942"></a>

## boost::geometry::strategy::intersection::ecef_segments::is_potentially_crossing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 731 · function

```
bool boost::geometry::strategy::intersection::ecef_segments::is_potentially_crossing(CalcT const & dist_a1_a2,CalcT const & dist_a1_i1,bool & is_on_a,bool & is_near_a1,bool & is_near_a2)
```

AST · строки 731–738

```
734 Записывает в is_on_a значение segment_ratio<CalcT>(dist_a1_i1, dist_a1_a2).on_segment()
735 Записывает в is_near_a1 значение is_near(dist_a1_i1)
736 Записывает в is_near_a2 значение is_near(dist_a1_a2 - dist_a1_i1)
737 Возвращает is_on_a || is_near_a1 || is_near_a2
```

<a id="sym-1656943"></a>

## boost::geometry::strategy::intersection::ecef_segments::is_endpoint_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 741 · function

```
bool boost::geometry::strategy::intersection::ecef_segments::is_endpoint_equal(CalcT const & dist,P1 const & ai,P2 const & b1)
```

AST · строки 741–746

```
744 Объявляет — static CalcT const c0 = 0;
745 Возвращает is_near(dist) && (math::equals(dist, c0) || equals_point_point(ai, b1))
```

<a id="sym-1656944"></a>

## boost::geometry::strategy::intersection::ecef_segments::is_near

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 749 · function

```
bool boost::geometry::strategy::intersection::ecef_segments::is_near(CalcT const & dist)
```

AST · строки 749–753

```
751 Объявляет — CalcT const small_number = CalcT(std::is_same<CalcT, float>::value ? 0.0001 : 0.00000001);
752 Возвращает math::abs(dist) <= small_number
```

<a id="sym-1656945"></a>

## boost::geometry::strategy::intersection::ecef_segments::position_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 756 · function

```
int boost::geometry::strategy::intersection::ecef_segments::position_value(ProjCoord1 const & ca1,ProjCoord2 const & cb1,ProjCoord2 const & cb2)
```

AST · строки 756–771

```
762 Возвращает math::equals(ca1, cb1) ? 1 : math::equals(ca1, cb2) ? 3 : cb1 < cb2 ? ( ca1 < cb1 ? 0 : ca1 > cb2 ? 4 : 2 ) : ( ca1 > cb1 ? 0 : ca1 < cb2 ? 4 : 2 )
```

<a id="sym-1656946"></a>

## boost::geometry::strategy::intersection::ecef_segments::equals_point_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 774 · function

```
bool boost::geometry::strategy::intersection::ecef_segments::equals_point_point(Point1 const & point1,Point2 const & point2)
```

Возвращает результат strategy::within::spherical_point_point::apply с аргументами point1, point2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает strategy::within::spherical_point_point::apply(point1, point2)
```

<a id="sym-1656947"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::from_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 783 · function

```
Point boost::geometry::strategy::intersection::spherical_segments_calc_policy::from_cart3d(Point3d const & point_3d)
```

AST · строки 783–786

```
785 Возвращает formula::cart3d_to_sph<Point>(point_3d)
```

<a id="sym-1656948"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 789 · function

```
Point3d boost::geometry::strategy::intersection::spherical_segments_calc_policy::to_cart3d(Point const & point)
```

AST · строки 789–792

```
791 Возвращает formula::sph_to_cart3d<Point3d>(point)
```

<a id="sym-1656949"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 800 · function

```
boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::plane(Point3d const & p1,Point3d const & p2)
```

AST · строки 800–802

```
801 Инициализирует — : normal(cross_product(p1, p2))
802 Пустое тело функции.
```

<a id="sym-1656950"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 804 · function

```
int boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::side_value(Point3d const & pt) const
```

Возвращает результат formula::sph_side_value с аргументами normal, pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает formula::sph_side_value(normal, pt)
```

<a id="sym-1656951"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::cos_angle_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 809 · function

```
coord_t boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::cos_angle_between(Point3d const & p1,Point3d const & p2)
```

Возвращает результат dot_product с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает dot_product(p1, p2)
```

<a id="sym-1656952"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::cos_angle_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 814 · function

```
coord_t boost::geometry::strategy::intersection::spherical_segments_calc_policy::plane::cos_angle_between(Point3d const & p1,Point3d const & p2,bool & is_forward) const
```

AST · строки 814–819

```
816 Объявляет — coord_t const c0 = 0;
817 Записывает в is_forward значение dot_product(normal, cross_product(p1, p2)) >= c0
818 Возвращает dot_product(p1, p2)
```

<a id="sym-1656953"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::get_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 825 · function

```
plane<Point3d> boost::geometry::strategy::intersection::spherical_segments_calc_policy::get_plane(Point3d const & p1,Point3d const & p2)
```

AST · строки 825–828

```
827 Возвращает plane<Point3d>(p1, p2)
```

<a id="sym-1656954"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::intersection_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 831 · function

```
bool boost::geometry::strategy::intersection::spherical_segments_calc_policy::intersection_points(plane<Point3d> const & plane1,plane<Point3d> const & plane2,Point3d & ip1,Point3d & ip2)
```

AST · строки 831–851

```
835 Операция — using coord_t = coordinate_type_t<Point3d>;
837 Записывает в ip1 значение cross_product(plane1.normal, plane2.normal)
842 Объявляет — coord_t const len = math::sqrt(dot_product(ip1, ip1));
843 Вызывает geometry::detail::for_each_dimension<Point3d>([&](auto index) { coord_t const coord = get<index>(ip1) / len; // normalize set<index>(ip1, coord); set<index>(ip2, -coord); })
850 Возвращает true
```

<a id="sym-1656955"></a>

## boost::geometry::strategy::intersection::spherical_segments_calc_policy::intersection_points::__anona53629e60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/intersection.hpp, строка 844 · function

```
boost::geometry::strategy::intersection::spherical_segments_calc_policy::intersection_points::__anona53629e60102(auto index)
```

Лямбда AST · строки 844–848

```
843 Захват лямбды — [&]
845 Объявляет — coord_t const coord = get<index>(ip1) / len;
846 Вызывает set<index>(ip1, coord)
847 Вызывает set<index>(ip2, -coord)
```

<a id="sym-1656956"></a>

## boost::geometry::strategy::line_interpolate::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/line_interpolate.hpp, строка 55 · prototype

```
boost::geometry::strategy::line_interpolate::spherical::spherical()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656957"></a>

## boost::geometry::strategy::line_interpolate::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/line_interpolate.hpp, строка 57 · function

```
boost::geometry::strategy::line_interpolate::spherical::spherical(typename DistanceStrategy::radius_type const & r)
```

AST · строки 57–59

```
58 Инициализирует — : m_strategy(r)
59 Пустое тело функции.
```

<a id="sym-1656958"></a>

## boost::geometry::strategy::line_interpolate::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/line_interpolate.hpp, строка 61 · function

```
boost::geometry::strategy::line_interpolate::spherical::spherical(DistanceStrategy const & s)
```

AST · строки 61–63

```
62 Инициализирует — : m_strategy(s)
63 Пустое тело функции.
```

<a id="sym-1656959"></a>

## boost::geometry::strategy::line_interpolate::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/line_interpolate.hpp, строка 66 · function

```
void boost::geometry::strategy::line_interpolate::spherical::apply(Point const & p0,Point const & p1,Fraction const & fraction,Point & p,Distance const &) const
```

AST · строки 66–86

```
72 Операция — typedef typename select_calculation_type_alt < CalculationType, Point >::type calc_t;
78 Объявляет — formula::interpolate_point_spherical<calc_t> formula;
80 Объявляет — calc_t angle01;
81 Вызывает formula.compute_angle(p0, p1, angle01)
82 Вызывает formula.compute_axis(p0, angle01)
84 Объявляет — calc_t a = angle01 * fraction;
85 Вызывает formula.compute_point(a, p)
```

<a id="sym-1656960"></a>

## boost::geometry::strategy::line_interpolate::spherical::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/line_interpolate.hpp, строка 88 · function

```
radius_type boost::geometry::strategy::line_interpolate::spherical::radius() const
```

Возвращает результат m_strategy.radius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает m_strategy.radius()
```

<a id="sym-1656961"></a>

## boost::geometry::detail::within::point_point_on_spheroid::are_same_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_point.hpp, строка 69 · function

```
bool boost::geometry::detail::within::point_point_on_spheroid::are_same_points::apply(Point1 const & point1,Point2 const & point2)
```

AST · строки 69–84

```
71 Операция — using helper_point_type1 = typename helper_geometry<Point1>::type;
72 Операция — using helper_point_type2 = typename helper_geometry<Point2>::type;
74 Объявляет — helper_point_type1 point1_normalized;
75 Объявляет — bool const exact_normalized = false;
76 Вызывает strategy::normalize::spherical_point::apply(point1, point1_normalized, exact_normalized)
77 Объявляет — helper_point_type2 point2_normalized;
78 Вызывает strategy::normalize::spherical_point::apply(point2, point2_normalized, exact_normalized)
80 Возвращает point_point_generic < 0, dimension<Point1>::value >::apply(point1_normalized, point2_normalized)
```

<a id="sym-1656962"></a>

## boost::geometry::detail::within::point_point_on_spheroid::are_same_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_point.hpp, строка 90 · function

```
bool boost::geometry::detail::within::point_point_on_spheroid::are_same_points::apply(Point1 const & point1,Point2 const & point2)
```

AST · строки 90–115

```
92 Операция — using calculation_type = typename geometry::select_most_precise < typename fp_coordinate_type<Point1>::type, typename fp_coordinate_type<Point2>::type >::type;
98 Объявляет — typename helper_geometry < Point1, calculation_type, radian >::type helper_point1, helper_point2;
103 Объявляет — Point1 point1_normalized;
104 Вызывает strategy::normalize::spherical_point::apply(point1, point1_normalized)
105 Объявляет — Point2 point2_normalized;
106 Вызывает strategy::normalize::spherical_point::apply(point2, point2_normalized)
108 Вызывает geometry::transform(point1_normalized, helper_point1)
109 Вызывает geometry::transform(point2_normalized, helper_point2)
111 Возвращает point_point_generic < 0, dimension<Point1>::value >::apply(helper_point1, helper_point2)
```

<a id="sym-1656963"></a>

## boost::geometry::detail::within::point_point_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_point.hpp, строка 120 · function

```
bool boost::geometry::detail::within::point_point_on_spheroid::apply(Point1 const & point1,Point2 const & point2)
```

AST · строки 120–132

```
122 Возвращает are_same_points < Point1, Point2, std::is_same < typename detail::cs_angular_units<Point1>::type, typename detail::cs_angular_units<Point2>::type >::value >::apply(point1, point2)
```

<a id="sym-1656964"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::counter::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 75 · function

```
int boost::geometry::strategy::within::detail::spherical_winding_base::counter::code() const
```

AST · строки 75–97

```
77 Если (m_touches)
79   Возвращает 0
82 Если (m_raw_count != 0 && m_raw_count_anti != 0)
84   Если (m_raw_count > 0)
86     Возвращает (m_count + m_count_s) == 0 ? -1 : 1
88   Иначе
92     Возвращает m_count == 0 ? -1 : 1
96 Возвращает m_count == 0 ? -1 : 1
```

<a id="sym-1656965"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::counter::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 102 · function

```
boost::geometry::strategy::within::detail::spherical_winding_base::counter::counter()
```

AST · строки 102–109

```
103 Инициализирует — : m_count(0) //, m_count_n(0) , m_count_s(0) , m_raw_count(0) , m_raw_count_anti(0) , m_touches(false)
109 Пустое тело функции.
```

<a id="sym-1656966"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::count_info::count_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 115 · function

```
boost::geometry::strategy::within::detail::spherical_winding_base::count_info::count_info(int c=0,bool ia=false)
```

AST · строки 115–118

```
116 Инициализирует — : count(c) , is_anti(ia)
118 Пустое тело функции.
```

<a id="sym-1656967"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::spherical_winding_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 127 · prototype

```
boost::geometry::strategy::within::detail::spherical_winding_base::spherical_winding_base()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1656968"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::spherical_winding_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 130 · function

```
boost::geometry::strategy::within::detail::spherical_winding_base::spherical_winding_base(Model const & model)
```

AST · строки 130–132

```
131 Инициализирует — : m_side_strategy(model)
132 Пустое тело функции.
```

<a id="sym-1656969"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 138 · function

```
bool boost::geometry::strategy::within::detail::spherical_winding_base::apply(Point const & point,PointOfSegment const & s1,PointOfSegment const & s2,counter & state) const
```

AST · строки 138–216

```
142 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
143 Операция — typedef typename geometry::detail::cs_angular_units<Point>::type units_t;
144 Операция — typedef math::detail::constants_on_spheroid<calc_t, units_t> constants;
146 Объявляет — bool eq1 = false;
147 Объявляет — bool eq2 = false;
148 Объявляет — bool s_antipodal = false;
150 Объявляет — count_info ci = check_segment(point, s1, s2, state, eq1, eq2, s_antipodal);
151 Если (ci.count != 0)
153   Если (! ci.is_anti)
155     Объявляет — int side = 0;
156     Если (ci.count == 1 || ci.count == -1)
158       Записывает в side значение side_equal(point, eq1 ? s1 : s2, ci)
160     Иначе
162       Если (! s_antipodal)
165         Записывает в side значение m_side_strategy.apply(s1, s2, point)
167       Иначе
169         Объявляет — calc_t const pi = constants::half_period();
170         Объявляет — calc_t const s1_lat = get<1>(s1);
171         Объявляет — calc_t const s2_lat = get<1>(s2);
173         Записывает в side значение math::sign(ci.count) * (pi - s1_lat - s2_lat <= pi // segment goes through north pole ? -1 // going right all points will be on right side : 1)
180     Если (side == 0)
183       Записывает в state.m_touches значение true
184       Записывает в state.m_count значение 0
185       Возвращает false
192     Если (side * ci.count > 0)
194       Обновляет state.m_count операцией += с ci.count
197     Обновляет state.m_raw_count операцией += с ci.count
199   Иначе
210     Обновляет state.m_count_s операцией -= с ci.count
212     Обновляет state.m_raw_count_anti операцией -= с ci.count
215 Возвращает ! state.m_touches
```

<a id="sym-1656970"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 218 · function

```
int boost::geometry::strategy::within::detail::spherical_winding_base::result(counter const & state)
```

Возвращает результат state.code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает state.code()
```

<a id="sym-1656971"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::check_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 225 · function

```
count_info boost::geometry::strategy::within::detail::spherical_winding_base::check_segment(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,counter & state,bool & eq1,bool & eq2,bool & s_antipodal)
```

AST · строки 225–237

```
231 Если (check_touch(point, seg1, seg2, state, eq1, eq2, s_antipodal))
233   Возвращает count_info(0, false)
236 Возвращает calculate_count(point, seg1, seg2, eq1, eq2, s_antipodal)
```

<a id="sym-1656972"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::check_touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 240 · function

```
int boost::geometry::strategy::within::detail::spherical_winding_base::check_touch(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,counter & state,bool & eq1,bool & eq2,bool & s_antipodal)
```

AST · строки 240–366

```
248 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
249 Операция — typedef typename geometry::detail::cs_angular_units<Point>::type units_t;
250 Операция — typedef math::detail::constants_on_spheroid<calc_t, units_t> constants;
252 Объявляет — calc_t const c0 = 0;
253 Объявляет — calc_t const c2 = 2;
254 Объявляет — calc_t const pi = constants::half_period();
255 Объявляет — calc_t const half_pi = pi / c2;
257 Объявляет — calc_t const p_lon = get<0>(point);
258 Объявляет — calc_t const s1_lon = get<0>(seg1);
259 Объявляет — calc_t const s2_lon = get<0>(seg2);
260 Объявляет — calc_t const p_lat = get<1>(point);
261 Объявляет — calc_t const s1_lat = get<1>(seg1);
262 Объявляет — calc_t const s2_lat = get<1>(seg2);
269 Объявляет — bool eq1_strict = longitudes_equal<units_t>(s1_lon, p_lon);
270 Объявляет — bool eq2_strict = longitudes_equal<units_t>(s2_lon, p_lon);
271 Объявляет — bool eq1_anti = false;
272 Объявляет — bool eq2_anti = false;
274 Объявляет — calc_t const anti_p_lon = p_lon + (p_lon <= c0 ? pi : -pi);
276 Записывает в eq1 значение eq1_strict // lon strictly equal to s1 || (eq1_anti = longitudes_equal<units_t>(s1_lon, anti_p_lon))
278 Записывает в eq2 значение eq2_strict // lon strictly equal to s2 || (eq2_anti = longitudes_equal<units_t>(s2_lon, anti_p_lon))
282 Объявляет — calc_t const s_lon_diff = math::longitude_distance_signed<units_t>(s1_lon, s2_lon);
283 Записывает в s_antipodal значение math::equals(s_lon_diff, pi)
284 Если (s_antipodal)
286   Записывает в eq1 значение eq2 = eq1 || eq2
289   Если (math::equals(math::abs(p_lat), half_pi))
291     Записывает в eq1 значение eq2 = true
296 Если (math::longitude_distance_signed<units_t>(s2_lon, p_lon) == c0)
298   Объявляет — bool const s1_north = math::equals(get<1>(seg1), half_pi);
299   Объявляет — bool const s1_south = math::equals(get<1>(seg1), -half_pi);
300   Если (s1_north || s1_south)
302     Записывает в state.m_touches значение s1_south ? s2_lat > p_lat : s2_lat < p_lat
303     Возвращает state.m_touches
306 Если (math::longitude_distance_signed<units_t>(s1_lon, p_lon) == c0)
308   Объявляет — bool const s2_north = math::equals(get<1>(seg2), half_pi);
309   Объявляет — bool const s2_south = math::equals(get<1>(seg2), -half_pi);
310   Если (s2_north || s2_south)
312     Записывает в state.m_touches значение s2_south ? s1_lat > p_lat : s1_lat < p_lat
313     Возвращает state.m_touches
319 Если (eq1 && eq2)
322   Если (! s_antipodal)
325     Если ( (s1_lat <= p_lat && s2_lat >= p_lat) || (s2_lat <= p_lat && s1_lat >= p_lat) )
327       Если (!eq1_anti || !eq2_anti)
329         Записывает в state.m_touches значение true
333   Иначе
336     Если (pi - s1_lat - s2_lat <= pi)
338       Если ( (eq1_strict && s1_lat <= p_lat) || (eq2_strict && s2_lat <= p_lat) // north || math::equals(p_lat, half_pi) )
341         Записывает в state.m_touches значение true
343       Иначе
343         Если (! eq1_strict && ! eq2_strict && math::equals(p_lat, -half_pi) )
345           Возвращает false
348     Иначе
350       Если ( (eq1_strict && s1_lat >= p_lat) || (eq2_strict && s2_lat >= p_lat) // south || math::equals(p_lat, -half_pi) )
353         Записывает в state.m_touches значение true
355       Иначе
355         Если (! eq1_strict && ! eq2_strict && math::equals(p_lat, half_pi) )
357           Возвращает false
362   Возвращает true
365 Возвращает false
```

<a id="sym-1656973"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::calculate_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 370 · function

```
count_info boost::geometry::strategy::within::detail::spherical_winding_base::calculate_count(Point const & point,PointOfSegment const & seg1,PointOfSegment const & seg2,bool eq1,bool eq2,bool s_antipodal)
```

AST · строки 370–438

```
375 Операция — typedef typename calculation_type<Point, PointOfSegment>::type calc_t;
376 Операция — typedef typename geometry::detail::cs_angular_units<Point>::type units_t;
377 Операция — typedef math::detail::constants_on_spheroid<calc_t, units_t> constants;
384 Объявляет — calc_t const c0 = 0;
385 Объявляет — calc_t const c2 = 2;
386 Объявляет — calc_t const pi = constants::half_period();
387 Объявляет — calc_t const half_pi = pi / c2;
389 Объявляет — bool const s1_is_pole = math::equals(std::abs(get<1>(seg1)), half_pi);
390 Объявляет — bool const s2_is_pole = math::equals(std::abs(get<1>(seg2)), half_pi);
392 Если (s1_is_pole && s2_is_pole)
394   Возвращает count_info(0, false)
397 Объявляет — calc_t const p = get<0>(point);
398 Объявляет — calc_t s1 = get<0>(seg1);
399 Объявляет — calc_t s2 = get<0>(seg2);
403 Если (s1_is_pole)
403   Записывает в s1 значение (p != 0) ? 0 : 1
404 Если (s2_is_pole)
404   Записывает в s2 значение (p != 0) ? 0 : 1
406 Объявляет — calc_t const s1_p = math::longitude_distance_signed<units_t>(s1, p);
408 Если (s_antipodal)
410   Возвращает count_info(s1_p < c0 ? -2 : 2, false)
413 Объявляет — calc_t const s1_s2 = math::longitude_distance_signed<units_t>(s1, s2);
415 Если (eq1 || eq2)
417   Возвращает count_info(s1_s2 < c0 ? -1 : 1, // choose W/E longitudes_equal<units_t>(p + pi, (eq1 ? s1 : s2)))
422 Если ( math::sign(s1_p) == math::sign(s1_s2) && math::abs(s1_p) < math::abs(s1_s2) )
425   Возвращает count_info(s1_s2 < c0 ? -2 : 2, false)
428 Объявляет — calc_t const s1_p_anti = math::longitude_distance_signed<units_t>(s1, p + pi);
431 Если ( math::sign(s1_p_anti) == math::sign(s1_s2) && math::abs(s1_p_anti) < math::abs(s1_s2) )
434   Возвращает count_info(s1_s2 < c0 ? -2 : 2, true)
437 Возвращает count_info(0, false)
```

<a id="sym-1656974"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::side_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 464 · function

```
int boost::geometry::strategy::within::detail::spherical_winding_base::side_equal(Point const & point,PointOfSegment const & se,count_info const & ci) const
```

AST · строки 464–496

```
468 Операция — using scoord_t = coordinate_type_t<PointOfSegment>;
469 Операция — using units_t = typename geometry::detail::cs_angular_units<Point>::type;
471 Если (math::equals(get<1>(point), get<1>(se)))
473   Возвращает 0
478 Объявляет — PointOfSegment ss1, ss2;
479 Вызывает set<1>(ss1, get<1>(se))
480 Вызывает set<0>(ss1, get<0>(se))
481 Вызывает set<1>(ss2, get<1>(se))
482 Объявляет — scoord_t ss20 = get<0>(se);
483 Если (ci.count > 0)
485   Обновляет ss20 операцией += с small_angle<scoord_t, units_t>()
487 Иначе
489   Обновляет ss20 операцией -= с small_angle<scoord_t, units_t>()
491 Вызывает math::normalize_longitude<units_t>(ss20)
492 Вызывает set<0>(ss2, ss20)
495 Возвращает m_side_strategy.apply(ss1, ss2, point)
```

<a id="sym-1656975"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::small_angle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 500 · function

```
CalcT boost::geometry::strategy::within::detail::spherical_winding_base::small_angle()
```

AST · строки 500–505

```
502 Операция — typedef math::detail::constants_on_spheroid<CalcT, Units> constants;
504 Возвращает constants::half_period() / CalcT(180)
```

<a id="sym-1656976"></a>

## boost::geometry::strategy::within::detail::spherical_winding_base::longitudes_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_in_poly_winding.hpp, строка 508 · function

```
bool boost::geometry::strategy::within::detail::spherical_winding_base::longitudes_equal(CalcT const & lon1,CalcT const & lon2)
```

AST · строки 508–513

```
510 Возвращает math::equals( math::longitude_distance_signed<Units>(lon1, lon2), CalcT(0))
```

<a id="sym-1656977"></a>

## boost::geometry::strategy::point_order::spherical::get_area_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/point_order.hpp, строка 117 · function

```
strategy::area::spherical<double,CalculationType> boost::geometry::strategy::point_order::spherical::get_area_strategy()
```

AST · строки 117–120

```
119 Возвращает strategy::area::spherical<double, CalculationType>()
```

<a id="sym-1656978"></a>

## boost::geometry::strategy::side::side_by_cross_track::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/side_by_cross_track.hpp, строка 51 · function

```
int boost::geometry::strategy::side::side_by_cross_track::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 51–89

```
53 Операция — typedef strategy::within::spherical_point_point equals_point_point_strategy_type;
55 Если (equals_point_point_strategy_type::apply(p, p1) || equals_point_point_strategy_type::apply(p, p2) || equals_point_point_strategy_type::apply(p1, p2))
59   Возвращает 0
62 Операция — typedef typename promote_floating_point < typename select_calculation_type_alt < CalculationType, P1, P2, P >::type >::type calc_t;
71 Объявляет — calc_t d1 = 0.001;
73 Объявляет — calc_t lon1 = geometry::get_as_radian<0>(p1);
74 Объявляет — calc_t lat1 = geometry::get_as_radian<1>(p1);
75 Объявляет — calc_t lon2 = geometry::get_as_radian<0>(p2);
76 Объявляет — calc_t lat2 = geometry::get_as_radian<1>(p2);
77 Объявляет — calc_t lon = geometry::get_as_radian<0>(p);
78 Объявляет — calc_t lat = geometry::get_as_radian<1>(p);
80 Объявляет — calc_t crs_AD = geometry::formula::spherical_azimuth<calc_t, false> (lon1, lat1, lon, lat).azimuth;
83 Объявляет — calc_t crs_AB = geometry::formula::spherical_azimuth<calc_t, false> (lon1, lat1, lon2, lat2).azimuth;
86 Объявляет — calc_t XTD = asin(sin(d1) * sin(crs_AD - crs_AB));
88 Возвращает math::equals(XTD, 0) ? 0 : XTD < 0 ? 1 : -1
```

<a id="sym-1656979"></a>

## boost::geometry::strategy::side::detail::spherical_side_formula

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/ssf.hpp, строка 45 · function

```
int boost::geometry::strategy::side::detail::spherical_side_formula(T const & lambda1,T const & delta1,T const & lambda2,T const & delta2,T const & lambda,T const & delta)
```

AST · строки 45–73

```
50 Объявляет — T const cos_delta1 = cos(delta1);
51 Объявляет — T const c1x = cos_delta1 * cos(lambda1);
52 Объявляет — T const c1y = cos_delta1 * sin(lambda1);
53 Объявляет — T const c1z = sin(delta1);
55 Объявляет — T const cos_delta2 = cos(delta2);
56 Объявляет — T const c2x = cos_delta2 * cos(lambda2);
57 Объявляет — T const c2y = cos_delta2 * sin(lambda2);
58 Объявляет — T const c2z = sin(delta2);
61 Объявляет — T const cos_delta = cos(delta);
64 Объявляет — T const dist = (c1y * c2z - c1z * c2y) * cos_delta * cos(lambda) + (c1z * c2x - c1x * c2z) * cos_delta * sin(lambda) + (c1x * c2y - c1y * c2x) * sin(delta);
69 Объявляет — T zero = T();
70 Возвращает math::equals(dist, zero) ? 0 : dist > zero ? 1 : -1
```

<a id="sym-1656980"></a>

## boost::geometry::strategy::side::spherical_side_formula::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/spherical/ssf.hpp, строка 92 · function

```
int boost::geometry::strategy::side::spherical_side_formula::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 92–113

```
94 Операция — typedef typename promote_floating_point < typename select_calculation_type_alt < CalculationType, P1, P2, P >::type >::type calculation_type;
103 Объявляет — calculation_type const lambda1 = get_as_radian<0>(p1);
104 Объявляет — calculation_type const delta1 = get_as_radian<1>(p1);
105 Объявляет — calculation_type const lambda2 = get_as_radian<0>(p2);
106 Объявляет — calculation_type const delta2 = get_as_radian<1>(p2);
107 Объявляет — calculation_type const lambda = get_as_radian<0>(p);
108 Объявляет — calculation_type const delta = get_as_radian<1>(p);
110 Возвращает detail::spherical_side_formula(lambda1, delta1, lambda2, delta2, lambda, delta)
```

<a id="sym-1656981"></a>

## boost::geometry::strategy::transform::detail::transform_coordinates::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 57 · function

```
void boost::geometry::strategy::transform::detail::transform_coordinates::transform(Src const & source,Dst & dest,T value)
```

AST · строки 57–64

```
59 Операция — typedef typename select_coordinate_type<Src, Dst>::type coordinate_type;
61 Объявляет — F<coordinate_type> function;
62 Вызывает set<D>(dest, util::numeric_cast<coordinate_type>(function(get<D>(source), value)))
63 Вызывает transform_coordinates<Src, Dst, D + 1, N, F>::transform(source, dest, value)
```

<a id="sym-1656982"></a>

## boost::geometry::strategy::transform::detail::transform_coordinates::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 76 · function

```
void boost::geometry::strategy::transform::detail::transform_coordinates::transform(Src const &,Dst &,T)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1656983"></a>

## boost::geometry::strategy::transform::copy_direct::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 93 · function

```
bool boost::geometry::strategy::transform::copy_direct::apply(P const & p1,P & p2) const
```

AST · строки 93–97

```
95 Записывает в p2 значение p1
96 Возвращает true
```

<a id="sym-1656984"></a>

## boost::geometry::strategy::transform::copy_per_coordinate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 109 · function

```
bool boost::geometry::strategy::transform::copy_per_coordinate::apply(P1 const & p1,P2 & p2) const
```

AST · строки 109–116

```
112 Вызывает assert_dimension_equal<P1, P2>()
114 Вызывает geometry::convert(p1, p2)
115 Возвращает true
```

<a id="sym-1656985"></a>

## boost::geometry::strategy::transform::degree_radian_vv::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 130 · function

```
bool boost::geometry::strategy::transform::degree_radian_vv::apply(P1 const & p1,P2 & p2) const
```

AST · строки 130–148

```
135 Вызывает assert_dimension<P1, 2>()
136 Вызывает assert_dimension<P2, 2>()
138 Операция — typedef typename promote_floating_point < typename select_coordinate_type<P1, P2>::type >::type calculation_type;
143 Вызывает detail::transform_coordinates < P1, P2, 0, 2, F >::transform(p1, p2, math::d2r<calculation_type>())
147 Возвращает true
```

<a id="sym-1656986"></a>

## boost::geometry::strategy::transform::degree_radian_vv_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 154 · function

```
bool boost::geometry::strategy::transform::degree_radian_vv_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 154–172

```
156 Вызывает assert_dimension<P1, 3>()
157 Вызывает assert_dimension<P2, 3>()
159 Операция — typedef typename promote_floating_point < typename select_coordinate_type<P1, P2>::type >::type calculation_type;
164 Вызывает detail::transform_coordinates < P1, P2, 0, 2, F >::transform(p1, p2, math::d2r<calculation_type>())
170 Вызывает set<2>(p2, get<2>(p1))
171 Возвращает true
```

<a id="sym-1656987"></a>

## boost::geometry::strategy::transform::detail::spherical_polar_to_cartesian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 182 · function

```
void boost::geometry::strategy::transform::detail::spherical_polar_to_cartesian(T phi,T theta,R r,P & p)
```

AST · строки 182–203

```
184 Вызывает assert_dimension<P, 3>()
195 Объявляет — T r_sin_theta = r;
196 Объявляет — T r_cos_theta = r;
197 Обновляет r_sin_theta операцией *= с sin(theta)
198 Обновляет r_cos_theta операцией *= с cos(theta)
200 Вызывает set<0>(p, r_sin_theta * cos(phi))
201 Вызывает set<1>(p, r_sin_theta * sin(phi))
202 Вызывает set<2>(p, r_cos_theta)
```

<a id="sym-1656988"></a>

## boost::geometry::strategy::transform::detail::spherical_equatorial_to_cartesian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 207 · function

```
void boost::geometry::strategy::transform::detail::spherical_equatorial_to_cartesian(T lambda,T delta,R r,P & p)
```

AST · строки 207–222

```
209 Вызывает assert_dimension<P, 3>()
214 Объявляет — T r_cos_delta = r;
215 Объявляет — T r_sin_delta = r;
216 Обновляет r_cos_delta операцией *= с cos(delta)
217 Обновляет r_sin_delta операцией *= с sin(delta)
219 Вызывает set<0>(p, r_cos_delta * cos(lambda))
220 Вызывает set<1>(p, r_cos_delta * sin(lambda))
221 Вызывает set<2>(p, r_sin_delta)
```

<a id="sym-1656989"></a>

## boost::geometry::strategy::transform::detail::cartesian_to_spherical2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 227 · function

```
bool boost::geometry::strategy::transform::detail::cartesian_to_spherical2(T x,T y,T z,P & p)
```

AST · строки 227–248

```
229 Вызывает assert_dimension<P, 2>()
233 Ветка препроцессора — #if defined(BOOST_GEOMETRY_TRANSFORM_CHECK_UNIT_SPHERE)
235   Объявляет — T const r = /*sqrt not necessary, sqrt(1)=1*/ (x * x + y * y + z * z);
238   Если (geometry::math::abs(r - 1.0) > T(1e-6))
240     Возвращает false
245 Вызывает set_from_radian<0>(p, atan2(y, x))
246 Вызывает set_from_radian<1>(p, acos(z))
247 Возвращает true
```

<a id="sym-1656990"></a>

## boost::geometry::strategy::transform::detail::cartesian_to_spherical_equatorial2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 251 · function

```
bool boost::geometry::strategy::transform::detail::cartesian_to_spherical_equatorial2(T x,T y,T z,P & p)
```

AST · строки 251–258

```
253 Вызывает assert_dimension<P, 2>()
255 Вызывает set_from_radian<0>(p, atan2(y, x))
256 Вызывает set_from_radian<1>(p, asin(z))
257 Возвращает true
```

<a id="sym-1656991"></a>

## boost::geometry::strategy::transform::detail::cartesian_to_spherical3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 262 · function

```
bool boost::geometry::strategy::transform::detail::cartesian_to_spherical3(T x,T y,T z,P & p)
```

AST · строки 262–276

```
264 Вызывает assert_dimension<P, 3>()
267 Объявляет — T const r = math::sqrt(x * x + y * y + z * z);
268 Вызывает set<2>(p, r)
269 Вызывает set_from_radian<0>(p, atan2(y, x))
270 Если (r > 0.0)
272   Вызывает set_from_radian<1>(p, acos(z / r))
273   Возвращает true
275 Возвращает false
```

<a id="sym-1656992"></a>

## boost::geometry::strategy::transform::detail::cartesian_to_spherical_equatorial3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 279 · function

```
bool boost::geometry::strategy::transform::detail::cartesian_to_spherical_equatorial3(T x,T y,T z,P & p)
```

AST · строки 279–293

```
281 Вызывает assert_dimension<P, 3>()
284 Объявляет — T const r = math::sqrt(x * x + y * y + z * z);
285 Вызывает set<2>(p, r)
286 Вызывает set_from_radian<0>(p, atan2(y, x))
287 Если (r > 0.0)
289   Вызывает set_from_radian<1>(p, asin(z / r))
290   Возвращает true
292 Возвращает false
```

<a id="sym-1656993"></a>

## boost::geometry::strategy::transform::from_spherical_polar_2_to_cartesian_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 309 · function

```
bool boost::geometry::strategy::transform::from_spherical_polar_2_to_cartesian_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 309–314

```
311 Вызывает assert_dimension<P1, 2>()
312 Вызывает detail::spherical_polar_to_cartesian(get_as_radian<0>(p1), get_as_radian<1>(p1), 1.0, p2)
313 Возвращает true
```

<a id="sym-1656994"></a>

## boost::geometry::strategy::transform::from_spherical_equatorial_2_to_cartesian_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 320 · function

```
bool boost::geometry::strategy::transform::from_spherical_equatorial_2_to_cartesian_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 320–325

```
322 Вызывает assert_dimension<P1, 2>()
323 Вызывает detail::spherical_equatorial_to_cartesian(get_as_radian<0>(p1), get_as_radian<1>(p1), 1.0, p2)
324 Возвращает true
```

<a id="sym-1656995"></a>

## boost::geometry::strategy::transform::from_spherical_polar_3_to_cartesian_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 338 · function

```
bool boost::geometry::strategy::transform::from_spherical_polar_3_to_cartesian_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 338–344

```
340 Вызывает assert_dimension<P1, 3>()
341 Вызывает detail::spherical_polar_to_cartesian( get_as_radian<0>(p1), get_as_radian<1>(p1), get<2>(p1), p2)
343 Возвращает true
```

<a id="sym-1656996"></a>

## boost::geometry::strategy::transform::from_spherical_equatorial_3_to_cartesian_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 350 · function

```
bool boost::geometry::strategy::transform::from_spherical_equatorial_3_to_cartesian_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 350–356

```
352 Вызывает assert_dimension<P1, 3>()
353 Вызывает detail::spherical_equatorial_to_cartesian( get_as_radian<0>(p1), get_as_radian<1>(p1), get<2>(p1), p2)
355 Возвращает true
```

<a id="sym-1656997"></a>

## boost::geometry::strategy::transform::from_cartesian_3_to_spherical_polar_2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 371 · function

```
bool boost::geometry::strategy::transform::from_cartesian_3_to_spherical_polar_2::apply(P1 const & p1,P2 & p2) const
```

AST · строки 371–375

```
373 Вызывает assert_dimension<P1, 3>()
374 Возвращает detail::cartesian_to_spherical2(get<0>(p1), get<1>(p1), get<2>(p1), p2)
```

<a id="sym-1656998"></a>

## boost::geometry::strategy::transform::from_cartesian_3_to_spherical_equatorial_2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 381 · function

```
bool boost::geometry::strategy::transform::from_cartesian_3_to_spherical_equatorial_2::apply(P1 const & p1,P2 & p2) const
```

AST · строки 381–385

```
383 Вызывает assert_dimension<P1, 3>()
384 Возвращает detail::cartesian_to_spherical_equatorial2(get<0>(p1), get<1>(p1), get<2>(p1), p2)
```

<a id="sym-1656999"></a>

## boost::geometry::strategy::transform::from_cartesian_3_to_spherical_polar_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 398 · function

```
bool boost::geometry::strategy::transform::from_cartesian_3_to_spherical_polar_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 398–402

```
400 Вызывает assert_dimension<P1, 3>()
401 Возвращает detail::cartesian_to_spherical3(get<0>(p1), get<1>(p1), get<2>(p1), p2)
```

<a id="sym-1657000"></a>

## boost::geometry::strategy::transform::from_cartesian_3_to_spherical_equatorial_3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/strategy_transform.hpp, строка 408 · function

```
bool boost::geometry::strategy::transform::from_cartesian_3_to_spherical_equatorial_3::apply(P1 const & p1,P2 & p2) const
```

AST · строки 408–412

```
410 Вызывает assert_dimension<P1, 3>()
411 Возвращает detail::cartesian_to_spherical_equatorial3(get<0>(p1), get<1>(p1), get<2>(p1), p2)
```

