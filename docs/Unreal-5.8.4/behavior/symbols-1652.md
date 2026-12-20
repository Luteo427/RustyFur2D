# Записи 1651001–1652000

[По модулям](README.md) · [Предыдущий том](symbols-1651.md) · [Следующий том](symbols-1653.md)

<a id="sym-1651001"></a>

## boost::geometry::resolve_strategy::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/interface.hpp, строка 85 · function

```
void boost::geometry::resolve_strategy::expand::apply(Box & box,Geometry const & geometry,default_strategy)
```

AST · строки 85–95

```
89 Операция — typedef typename strategies::expand::services::default_strategy < Box, Geometry >::type strategy_type;
94 Вызывает dispatch::expand<Box, Geometry>::apply(box, geometry, strategy_type())
```

<a id="sym-1651002"></a>

## boost::geometry::resolve_dynamic::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/interface.hpp, строка 108 · function

```
void boost::geometry::resolve_dynamic::expand::apply(Box & box,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 108–117

```
112 Вызывает concepts::check<Box>()
113 Вызывает concepts::check<Geometry const>()
114 Вызывает concepts::check_concepts_and_equal_dimensions<Box, Geometry const>()
116 Вызывает resolve_strategy::expand<Strategy>::apply(box, geometry, strategy)
```

<a id="sym-1651003"></a>

## boost::geometry::resolve_dynamic::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/interface.hpp, строка 124 · function

```
void boost::geometry::resolve_dynamic::expand::apply(Box & box,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 124–132

```
128 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { expand<util::remove_cref_t<decltype(g)>>::apply(box, g, strategy); }, geometry)
```

<a id="sym-1651004"></a>

## boost::geometry::resolve_dynamic::expand::apply::__anonea2891e60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/interface.hpp, строка 129 · function

```
boost::geometry::resolve_dynamic::expand::apply::__anonea2891e60102(auto const& g)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [&]
130 Вызывает expand<util::remove_cref_t<decltype(g)>>::apply(box, g, strategy)
```

<a id="sym-1651005"></a>

## boost::geometry::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/interface.hpp, строка 153 · function

```
void boost::geometry::expand(Box & box,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 153–156

```
155 Вызывает resolve_dynamic::expand<Geometry>::apply(box, geometry, strategy)
```

<a id="sym-1651006"></a>

## boost::geometry::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/interface.hpp, строка 171 · function

```
void boost::geometry::expand(Box & box,Geometry const & geometry)
```

AST · строки 171–174

```
173 Вызывает resolve_dynamic::expand<Geometry>::apply(box, geometry, default_strategy())
```

<a id="sym-1651007"></a>

## boost::geometry::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/point.hpp, строка 51 · function

```
void boost::geometry::dispatch::expand::apply(BoxOut & box,Point const & point,Strategy const & strategy)
```

AST · строки 51–58

```
56 Операция — using strategy_t = decltype(strategy.expand(box, point));
57 Вызывает strategy_t::apply(box, point)
```

<a id="sym-1651008"></a>

## boost::geometry::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand/segment.hpp, строка 48 · function

```
void boost::geometry::dispatch::expand::apply(Box & box,Segment const & segment,Strategy const & strategy)
```

AST · строки 48–53

```
52 Вызывает strategy.expand(box, segment).apply(box, segment)
```

<a id="sym-1651009"></a>

## boost::geometry::detail::expand::corner_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 42 · function

```
void boost::geometry::detail::expand::corner_by_epsilon::apply(Point & point)
```

AST · строки 42–51

```
44 Операция — using coord_type = coordinate_type_t<Point>;
45 Объявляет — coord_type const coord = get<I>(point);
46 Объявляет — coord_type const seps = math::scaled_epsilon(coord);
48 Вызывает set<I>(point, PlusOrMinus<coord_type>()(coord, seps))
50 Вызывает corner_by_epsilon<Point, PlusOrMinus, I+1>::apply(point)
```

<a id="sym-1651010"></a>

## boost::geometry::detail::expand::corner_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 53 · function

```
void boost::geometry::detail::expand::corner_by_epsilon::apply(Point & point,coordinate_type_t<Point> const & eps)
```

AST · строки 53–63

```
56 Операция — using coord_type = coordinate_type_t<Point>;
57 Объявляет — coord_type const coord = get<I>(point);
58 Объявляет — coord_type const seps = math::scaled_epsilon(coord, eps);
60 Вызывает set<I>(point, PlusOrMinus<coord_type>()(coord, seps))
62 Вызывает corner_by_epsilon<Point, PlusOrMinus, I + 1>::apply(point)
```

<a id="sym-1651011"></a>

## boost::geometry::detail::expand::corner_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 74 · function

```
void boost::geometry::detail::expand::corner_by_epsilon::apply(Point const &)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1651012"></a>

## boost::geometry::detail::expand::corner_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 75 · function

```
void boost::geometry::detail::expand::corner_by_epsilon::apply(Point const &,coordinate_type_t<Point> const &)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1651013"></a>

## boost::geometry::detail::expand::expand_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 85 · function

```
void boost::geometry::detail::expand::expand_by_epsilon::apply(Box & box)
```

AST · строки 85–94

```
87 Операция — typedef detail::indexed_point_view<Box, min_corner> min_type;
88 Объявляет — min_type min_point(box);
89 Вызывает corner_by_epsilon<min_type, std::minus>::apply(min_point)
91 Операция — typedef detail::indexed_point_view<Box, max_corner> max_type;
92 Объявляет — max_type max_point(box);
93 Вызывает corner_by_epsilon<max_type, std::plus>::apply(max_point)
```

<a id="sym-1651014"></a>

## boost::geometry::detail::expand::expand_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 96 · function

```
void boost::geometry::detail::expand::expand_by_epsilon::apply(Box & box,coordinate_type_t<Box> const & eps)
```

AST · строки 96–106

```
99 Операция — typedef detail::indexed_point_view<Box, min_corner> min_type;
100 Объявляет — min_type min_point(box);
101 Вызывает corner_by_epsilon<min_type, std::minus>::apply(min_point, eps)
103 Операция — typedef detail::indexed_point_view<Box, max_corner> max_type;
104 Объявляет — max_type max_point(box);
105 Вызывает corner_by_epsilon<max_type, std::plus>::apply(max_point, eps)
```

<a id="sym-1651015"></a>

## boost::geometry::detail::expand::expand_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 112 · function

```
void boost::geometry::detail::expand::expand_by_epsilon::apply(Box &)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1651016"></a>

## boost::geometry::detail::expand::expand_by_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 113 · function

```
void boost::geometry::detail::expand::expand_by_epsilon::apply(Box &,coordinate_type_t<Box> const &)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1651017"></a>

## boost::geometry::detail::expand_by_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 119 · function

```
void boost::geometry::detail::expand_by_epsilon(Box & box)
```

AST · строки 119–122

```
121 Вызывает expand::expand_by_epsilon<Box>::apply(box)
```

<a id="sym-1651018"></a>

## boost::geometry::detail::expand_by_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/expand_by_epsilon.hpp, строка 125 · function

```
void boost::geometry::detail::expand_by_epsilon(Box & box,coordinate_type_t<Box> const & eps)
```

AST · строки 125–128

```
127 Вызывает expand::expand_by_epsilon<Box>::apply(box, eps)
```

<a id="sym-1651019"></a>

## boost::geometry::detail::extreme_points::compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 58 · function

```
bool boost::geometry::detail::extreme_points::compare::operator ()(Point const & lhs,Point const & rhs)
```

AST · строки 58–61

```
60 Возвращает geometry::get<Dimension>(lhs) < geometry::get<Dimension>(rhs)
```

<a id="sym-1651020"></a>

## boost::geometry::detail::extreme_points::move_along_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 66 · function

```
void boost::geometry::detail::extreme_points::move_along_vector(PointType & point,PointType const & extreme,CoordinateType const & base_value)
```

AST · строки 66–107

```
79 Объявляет — CoordinateType const value = geometry::get<Dimension>(point);
81 Если (value >= base_value)
83   Завершает вызов без значения
86 Объявляет — PointType vector = point;
87 Вызывает subtract_point(vector, extreme)
89 Объявляет — CoordinateType const diff = geometry::get<Dimension>(vector);
94 Если (geometry::math::equals(diff, 0))
96   Завершает вызов без значения
99 Объявляет — CoordinateType const base_diff = base_value - geometry::get<Dimension>(extreme);
101 Вызывает multiply_value(vector, base_diff)
102 Вызывает divide_value(vector, diff)
105 Записывает в point значение extreme
106 Вызывает add_point(point, vector)
```

<a id="sym-1651021"></a>

## boost::geometry::detail::extreme_points::move_along_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 111 · function

```
void boost::geometry::detail::extreme_points::move_along_vector(Range & range,CoordinateType const & base_value)
```

AST · строки 111–118

```
113 Если (range.size() >= 3)
115   Вызывает move_along_vector<Dimension>(range.front(), *(range.begin() + 1), base_value)
116   Вызывает move_along_vector<Dimension>(range.back(), *(range.rbegin() + 1), base_value)
```

<a id="sym-1651022"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 129 · function

```
bool boost::geometry::detail::extreme_points::extreme_points_on_ring::extend(CirclingIterator & it,std::size_t n,coordinate_type max_coordinate_value,Points & points,int direction)
```

AST · строки 129–149

```
134 Объявляет — std::size_t safe_index = 0;
135 Тело цикла — do
137   Обновляет it операцией += с direction
139   Вызывает points.push_back(*it)
141   Если (safe_index++ >= n)
144     Возвращает false
135 Условие продолжения — (geometry::math::equals(geometry::get<Dimension>(*it), max_coordinate_value))
148 Возвращает true
```

<a id="sym-1651023"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 153 · function

```
bool boost::geometry::detail::extreme_points::extreme_points_on_ring::extend(CirclingIterator & it,std::size_t n,coordinate_type max_coordinate_value,int direction)
```

AST · строки 153–171

```
158 Объявляет — std::size_t safe_index = 0;
159 Тело цикла — do
161   Обновляет it операцией += с direction
163   Если (safe_index++ >= n)
166     Возвращает false
159 Условие продолжения — (geometry::math::equals(geometry::get<Dimension>(*it), max_coordinate_value))
170 Возвращает true
```

<a id="sym-1651024"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::extent_both_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 174 · function

```
bool boost::geometry::detail::extreme_points::extreme_points_on_ring::extent_both_sides(Ring const & ring,point_type extreme,CirclingIterator & left,CirclingIterator & right)
```

AST · строки 174–192

```
179 Объявляет — std::size_t const n = boost::size(ring);
180 Объявляет — coordinate_type const max_coordinate_value = geometry::get<Dimension>(extreme);
182 Если (! extend(left, n, max_coordinate_value, -1))
184   Возвращает false
186 Если (! extend(right, n, max_coordinate_value, +1))
188   Возвращает false
191 Возвращает true
```

<a id="sym-1651025"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 195 · function

```
bool boost::geometry::detail::extreme_points::extreme_points_on_ring::collect(Ring const & ring,point_type extreme,Collection & points,CirclingIterator & left,CirclingIterator & right)
```

AST · строки 195–217

```
201 Объявляет — std::size_t const n = boost::size(ring);
202 Объявляет — coordinate_type const max_coordinate_value = geometry::get<Dimension>(extreme);
205 Если (! extend(left, n, max_coordinate_value, points, -1))
207   Возвращает false
209 Вызывает std::reverse(points.begin(), points.end())
210 Вызывает points.push_back(extreme)
211 Если (! extend(right, n, max_coordinate_value, points, +1))
213   Возвращает false
216 Возвращает true
```

<a id="sym-1651026"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::get_intruders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 220 · function

```
void boost::geometry::detail::extreme_points::extreme_points_on_ring::get_intruders(Ring const & ring,CirclingIterator left,CirclingIterator right,Extremes const & extremes,Intruders & intruders,SideStrategy const & strategy)
```

AST · строки 220–267

```
225 Если (boost::size(extremes) < 3)
227   Завершает вызов без значения
229 Объявляет — coordinate_type const min_value = geometry::get<Dimension>(*std::min_element(boost::begin(extremes), boost::end(extremes), compare<Dimension>()));
232 Объявляет — coordinate_type const other_min = geometry::get<1 - Dimension>(*std::min_element(boost::begin(extremes), boost::end(extremes), compare<1 - Dimension>()));
233 Объявляет — coordinate_type const other_max = geometry::get<1 - Dimension>(*std::max_element(boost::begin(extremes), boost::end(extremes), compare<1 - Dimension>()));
235 Объявляет — std::size_t defensive_check_index = 0;
236 Объявляет — std::size_t const n = boost::size(ring);
237 Цикл с условием — while (left != right && defensive_check_index < n)
239   Объявляет — coordinate_type const coordinate = geometry::get<Dimension>(*right);
240   Объявляет — coordinate_type const other_coordinate = geometry::get<1 - Dimension>(*right);
241   Если (coordinate > min_value && other_coordinate > other_min && other_coordinate < other_max)
243     Объявляет — int const factor = geometry::point_order<Ring>::value == geometry::clockwise ? 1 : -1;
244     Объявляет — int const first_side = strategy.apply(*right, extremes.front(), *(extremes.begin() + 1)) * factor;
245     Объявляет — int const last_side = strategy.apply(*right, *(extremes.rbegin() + 1), extremes.back()) * factor;
248     Если (first_side != 1 && last_side != 1)
253       Объявляет — CirclingIterator left_intrusion_it = right;
254       Объявляет — typename boost::range_value<Intruders>::type intruder;
255       Вызывает collect(ring, *right, intruder, left_intrusion_it, right)
259       Вызывает move_along_vector<Dimension>(intruder, min_value)
260       Вызывает intruders.push_back(intruder)
261       Операция — --right
264   Операция — ++right
265   Операция — defensive_check_index++
```

<a id="sym-1651027"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::get_intruders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 270 · function

```
void boost::geometry::detail::extreme_points::extreme_points_on_ring::get_intruders(Ring const & ring,Extremes const & extremes,Intruders & intruders,SideStrategy const & strategy)
```

AST · строки 270–284

```
275 Объявляет — std::size_t const n = boost::size(ring);
276 Если (n >= 3)
278   Объявляет — geometry::ever_circling_range_iterator<Ring const> left(ring);
279   Объявляет — geometry::ever_circling_range_iterator<Ring const> right(ring);
280   Операция — ++right
282   Вызывает get_intruders(ring, left, right, extremes, intruders, strategy)
```

<a id="sym-1651028"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::right_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 287 · function

```
bool boost::geometry::detail::extreme_points::extreme_points_on_ring::right_turn(Ring const & ring,Iterator it,SideStrategy const & strategy)
```

AST · строки 287–308

```
289 Объявляет — auto const index = std::distance(boost::begin(ring), it);
290 Объявляет — geometry::ever_circling_range_iterator<Ring const> left(ring);
291 Объявляет — geometry::ever_circling_range_iterator<Ring const> right(ring);
292 Обновляет left операцией += с index
293 Обновляет right операцией += с index
295 Если (! extent_both_sides(ring, *it, left, right))
297   Возвращает false
300 Объявляет — int const factor = geometry::point_order<Ring>::value == geometry::clockwise ? 1 : -1;
301 Объявляет — int const first_side = strategy.apply(*(right - 1), *right, *left) * factor;
302 Объявляет — int const last_side = strategy.apply(*left, *(left + 1), *right) * factor;
307 Возвращает first_side != 1 && last_side != 1
```

<a id="sym-1651029"></a>

## boost::geometry::detail::extreme_points::extreme_points_on_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 313 · function

```
bool boost::geometry::detail::extreme_points::extreme_points_on_ring::apply(Ring const & ring,Extremes & extremes,Intruders & intruders,SideStrategy const & strategy)
```

AST · строки 313–376

```
318 Объявляет — std::size_t const n = boost::size(ring);
319 Если (n < 3)
321   Возвращает false
326 Объявляет — auto max_it = boost::begin(ring);
327 Объявляет — compare<Dimension> smaller;
328 Цикл — for (auto it = max_it + 1; it != boost::end(ring); ++it)
330   Если (smaller(*max_it, *it) && right_turn(ring, it, strategy))
332     Записывает в max_it значение it
336 Если (max_it == boost::end(ring))
338   Возвращает false
341 Объявляет — auto const index = std::distance(boost::begin(ring), max_it);
344 Объявляет — geometry::ever_circling_range_iterator<Ring const> left(ring);
345 Объявляет — geometry::ever_circling_range_iterator<Ring const> right(ring);
346 Обновляет left операцией += с index
347 Обновляет right операцией += с index
350 Объявляет — std::vector<point_type> points;
351 Вызывает points.reserve(3)
352 Если (! collect(ring, *max_it, points, left, right))
354   Возвращает false
359 Объявляет — coordinate_type const front_value = geometry::get<Dimension>(points.front());
360 Объявляет — coordinate_type const back_value = geometry::get<Dimension>(points.back());
361 Объявляет — coordinate_type const base_value = (std::max)(front_value, back_value);
362 Если (front_value < back_value)
364   Вызывает move_along_vector<Dimension>(points.front(), *(points.begin() + 1), base_value)
366 Иначе
368   Вызывает move_along_vector<Dimension>(points.back(), *(points.rbegin() + 1), base_value)
371 Вызывает std::copy(points.begin(), points.end(), std::back_inserter(extremes))
373 Вызывает get_intruders(ring, left, right, extremes, intruders, strategy)
375 Возвращает true
```

<a id="sym-1651030"></a>

## boost::geometry::dispatch::extreme_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 412 · function

```
bool boost::geometry::dispatch::extreme_points::apply(Polygon const & polygon,Extremes & extremes,Intruders & intruders,SideStrategy const & strategy)
```

AST · строки 412–434

```
415 Операция — using ring_implementation = detail::extreme_points::extreme_points_on_ring < geometry::ring_type_t<Polygon>, Dimension >;
420 Если (! ring_implementation::apply(geometry::exterior_ring(polygon), extremes, intruders, strategy))
423   Возвращает false
427 Объявляет — auto const& rings = interior_rings(polygon);
428 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it)
430   Вызывает ring_implementation::get_intruders(*it, extremes, intruders, strategy)
433 Возвращает true
```

<a id="sym-1651031"></a>

## boost::geometry::dispatch::extreme_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 441 · function

```
bool boost::geometry::dispatch::extreme_points::apply(Box const & box,Extremes & extremes,Intruders &,SideStrategy const &)
```

AST · строки 441–448

```
444 Вызывает extremes.resize(4)
445 Вызывает geometry::detail::assign_box_corners_oriented<false>(box, extremes)
447 Возвращает true
```

<a id="sym-1651032"></a>

## boost::geometry::dispatch::extreme_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 455 · function

```
bool boost::geometry::dispatch::extreme_points::apply(Box const & box,Extremes & extremes,Intruders &,SideStrategy const &)
```

AST · строки 455–463

```
458 Вызывает extremes.resize(4)
459 Вызывает geometry::detail::assign_box_corners_oriented<false>(box, extremes)
461 Вызывает std::rotate(extremes.begin(), extremes.begin() + 1, extremes.end())
462 Возвращает true
```

<a id="sym-1651033"></a>

## boost::geometry::dispatch::extreme_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 470 · function

```
bool boost::geometry::dispatch::extreme_points::apply(MultiPolygon const & multi,Extremes & extremes,Intruders & intruders,SideStrategy const & strategy)
```

AST · строки 470–487

```
476 Если (boost::size(multi) >= 1)
478   Возвращает extreme_points < typename boost::range_value<MultiPolygon const>::type, Dimension, polygon_tag >::apply(*boost::begin(multi), extremes, intruders, strategy)
486 Возвращает false
```

<a id="sym-1651034"></a>

## boost::geometry::extreme_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 507 · function

```
bool boost::geometry::extreme_points(Geometry const & geometry,Extremes & extremes,Intruders & intruders,SideStrategy const & strategy)
```

AST · строки 507–534

```
512 Вызывает concepts::check<Geometry const>()
516 Вызывает concepts::check<typename boost::range_value<Extremes>::type>()
520 Вызывает concepts::check < typename boost::range_value < typename boost::range_value<Intruders>::type >::type const >()
529 Возвращает dispatch::extreme_points < Geometry, Edge >::apply(geometry, extremes, intruders, strategy)
```

<a id="sym-1651035"></a>

## boost::geometry::extreme_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/extreme_points.hpp, строка 544 · function

```
bool boost::geometry::extreme_points(Geometry const & geometry,Extremes & extremes,Intruders & intruders)
```

AST · строки 544–554

```
548 Операция — using strategy_type = typename strategy::side::services::default_strategy < cs_tag_t<Geometry> >::type;
553 Возвращает geometry::extreme_points<Edge>(geometry,extremes, intruders, strategy_type())
```

<a id="sym-1651036"></a>

## boost::geometry::detail::for_each::fe_range_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 53 · function

```
bool boost::geometry::detail::for_each::fe_range_point::apply(Point & point,Functor && f)
```

AST · строки 53–57

```
55 Объявляет — Point* ptr = boost::addressof(point);
56 Возвращает f(std::pair<Point*, Point*>(ptr, ptr + 1))
```

<a id="sym-1651037"></a>

## boost::geometry::detail::for_each::fe_range_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 65 · function

```
bool boost::geometry::detail::for_each::fe_range_segment::apply(Segment & segment,Functor && f)
```

AST · строки 65–68

```
67 Возвращает f(segment_view<typename std::remove_const<Segment>::type>(segment))
```

<a id="sym-1651038"></a>

## boost::geometry::detail::for_each::fe_range_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 76 · function

```
bool boost::geometry::detail::for_each::fe_range_range::apply(Range & range,Functor && f)
```

Возвращает результат f с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает f(range)
```

<a id="sym-1651039"></a>

## boost::geometry::detail::for_each::fe_range_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 87 · function

```
bool boost::geometry::detail::for_each::fe_range_polygon::apply(Polygon & polygon,Functor && f)
```

AST · строки 87–93

```
89 Возвращает f(exterior_ring(polygon))
```

<a id="sym-1651040"></a>

## boost::geometry::detail::for_each::fe_range_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 100 · function

```
bool boost::geometry::detail::for_each::fe_range_box::apply(Box & box,Functor && f)
```

AST · строки 100–103

```
102 Возвращает f(box_view<typename std::remove_const<Box>::type>(box))
```

<a id="sym-1651041"></a>

## boost::geometry::detail::for_each::fe_range_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 110 · function

```
bool boost::geometry::detail::for_each::fe_range_multi::apply(Multi & multi,Functor && f)
```

AST · строки 110–121

```
112 Объявляет — auto const end = boost::end(multi);
113 Цикл — for (auto it = boost::begin(multi); it != end; ++it)
115   Если (! SinglePolicy::apply(*it, f))
117     Возвращает false
120 Возвращает true
```

<a id="sym-1651042"></a>

## boost::geometry::detail::all_ranges_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 232 · function

```
bool boost::geometry::detail::all_ranges_of(Geometry const & geometry,UnaryPredicate p)
```

AST · строки 232–235

```
234 Возвращает dispatch::for_each_range<Geometry const>::apply(geometry, p)
```

<a id="sym-1651043"></a>

## boost::geometry::detail::any_range_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 241 · function

```
bool boost::geometry::detail::any_range_of(Geometry const & geometry,UnaryPredicate p)
```

AST · строки 241–248

```
243 Возвращает ! dispatch::for_each_range<Geometry const>::apply(geometry, [&](auto&& range) { return ! p(range); })
```

<a id="sym-1651044"></a>

## boost::geometry::detail::any_range_of::__anon60f4af890102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 245 · function

```
boost::geometry::detail::any_range_of::__anon60f4af890102(auto&& range)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [&]
246 Возвращает ! p(range)
```

<a id="sym-1651045"></a>

## boost::geometry::detail::none_range_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 254 · function

```
bool boost::geometry::detail::none_range_of(Geometry const & geometry,UnaryPredicate p)
```

AST · строки 254–261

```
256 Возвращает dispatch::for_each_range<Geometry const>::apply(geometry, [&](auto&& range) { return ! p(range); })
```

<a id="sym-1651046"></a>

## boost::geometry::detail::none_range_of::__anon60f4af890202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 258 · function

```
boost::geometry::detail::none_range_of::__anon60f4af890202(auto&& range)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [&]
259 Возвращает ! p(range)
```

<a id="sym-1651047"></a>

## boost::geometry::detail::for_each_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 267 · function

```
Functor boost::geometry::detail::for_each_range(Geometry const & geometry,Functor f)
```

AST · строки 267–277

```
269 Вызывает dispatch::for_each_range<Geometry const>::apply(geometry, [&](auto&& range) { f(range); // TODO: Implement separate function? return true; })
276 Возвращает f
```

<a id="sym-1651048"></a>

## boost::geometry::detail::for_each_range::__anon60f4af890302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/for_each_range.hpp, строка 271 · function

```
boost::geometry::detail::for_each_range::__anon60f4af890302(auto&& range)
```

Лямбда AST · строки 271–275

```
270 Захват лямбды — [&]
272 Вызывает f(range)
274 Возвращает true
```

<a id="sym-1651049"></a>

## boost::geometry::detail::gc_element_id::gc_element_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_group_elements.hpp, строка 41 · function

```
boost::geometry::detail::gc_element_id::gc_element_id(unsigned int source_id_,std::size_t gc_id_)
```

AST · строки 41–43

```
42 Инициализирует — : source_id(source_id_), gc_id(gc_id_)
43 Пустое тело функции.
```

<a id="sym-1651050"></a>

## boost::geometry::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_group_elements.hpp, строка 48 · function

```
bool boost::geometry::detail::operator <(gc_element_id const & left,gc_element_id const & right)
```

AST · строки 48–52

```
50 Возвращает left.source_id < right.source_id || (left.source_id == right.source_id && left.gc_id < right.gc_id)
```

<a id="sym-1651051"></a>

## boost::geometry::detail::gc_group_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_group_elements.hpp, строка 56 · function

```
void boost::geometry::detail::gc_group_elements(GC1View const & gc1_view,GC2View const & gc2_view,Strategy const & strategy,IntersectingFun && intersecting_fun,DisjointFun && disjoint_fun,bool const group_self=false)
```

AST · строки 56–188

```
65 Объявляет — std::map<gc_element_id, std::set<gc_element_id>> adjacent;
68 Объявляет — auto const rtree2 = gc_make_rtree_indexes(gc2_view, strategy);
69 Если (! group_self)
71   Цикл — for (std::size_t i = 0; i < boost::size(gc1_view); ++i)
73     Вызывает traits::iter_visit<GC1View>::apply([&](auto const& g1) { using g1_t = util::remove_cref_t<decltype(g1)>; using box1_t = gc_make_rtree_box_t<g1_t>; box1_t b1 = geometry::return_envelope<box1_t>(g1, strategy); detail::expand_by_epsilon(b1); gc_element_id id1 = {0, i}; for (auto qit = rtree2.qbegin(index::intersects(b1)); qit != rtree2.qend(); ++qit) { gc_element_id id2 = {1, qit->second}; adjacent[id1].insert(id2); adjacent[id2].insert(id1); } }, boost::begin(gc1_view) + i)
90 Иначе
92   Объявляет — auto const rtree1 = gc_make_rtree_indexes(gc1_view, strategy);
93   Цикл — for (auto it1 = rtree1.begin() ; it1 != rtree1.end() ; ++it1)
95     Объявляет — auto const b1 = it1->first;
96     Объявляет — gc_element_id id1 = {0, it1->second};
97     Цикл — for (auto qit2 = rtree2.qbegin(index::intersects(b1)); qit2 != rtree2.qend(); ++qit2)
99       Объявляет — gc_element_id id2 = {1, qit2->second};
100       Вызывает adjacent[id1].insert(id2)
101       Вызывает adjacent[id2].insert(id1)
103     Цикл — for (auto qit1 = rtree1.qbegin(index::intersects(b1)); qit1 != rtree1.qend(); ++qit1)
105       Если (id1.gc_id != qit1->second)
107         Объявляет — gc_element_id id11 = {0, qit1->second};
108         Вызывает adjacent[id1].insert(id11)
109         Вызывает adjacent[id11].insert(id1)
113   Цикл — for (auto it2 = rtree2.begin(); it2 != rtree2.end(); ++it2)
115     Объявляет — auto const b2 = it2->first;
116     Объявляет — gc_element_id id2 = {1, it2->second};
117     Цикл — for (auto qit2 = rtree2.qbegin(index::intersects(b2)); qit2 != rtree2.qend(); ++qit2)
119       Если (id2.gc_id != qit2->second)
121         Объявляет — gc_element_id id22 = {1, qit2->second};
122         Вызывает adjacent[id2].insert(id22)
123         Вызывает adjacent[id22].insert(id2)
130 Объявляет — std::deque<gc_element_id> queue;
131 Объявляет — std::array<std::vector<bool>, 2> visited = { std::vector<bool>(boost::size(gc1_view), false), std::vector<bool>(boost::size(gc2_view), false) };
135 Перебор — for (auto const& elem : adjacent)
137   Объявляет — std::vector<gc_element_id> group;
138   Если (! visited[elem.first.source_id][elem.first.gc_id])
140     Вызывает queue.push_back(elem.first)
141     Записывает в visited[elem.first.source_id][elem.first.gc_id] значение true
142     Вызывает group.push_back(elem.first)
143     Цикл с условием — while (! queue.empty())
145       Объявляет — gc_element_id e = queue.front();
146       Вызывает queue.pop_front()
147       Перебор — for (auto const& n : adjacent[e])
149         Если (! visited[n.source_id][n.gc_id])
151           Вызывает queue.push_back(n)
152           Записывает в visited[n.source_id][n.gc_id] значение true
153           Вызывает group.push_back(n)
158   Если (! group.empty())
160     Если (! intersecting_fun(group))
162       Завершает вызов без значения
168 Объявляет — std::vector<gc_element_id> group;
169 Цикл — for (std::size_t i = 0; i < visited[0].size(); ++i)
171   Если (! visited[0][i])
173     Вызывает group.emplace_back(0, i)
176 Цикл — for (std::size_t i = 0; i < visited[1].size(); ++i)
178   Если (! visited[1][i])
180     Вызывает group.emplace_back(1, i)
183 Если (! group.empty())
185   Вызывает disjoint_fun(group)
```

<a id="sym-1651052"></a>

## boost::geometry::detail::gc_group_elements::__anon413459580102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_group_elements.hpp, строка 74 · function

```
boost::geometry::detail::gc_group_elements::__anon413459580102(auto const& g1)
```

Лямбда AST · строки 74–87

```
73 Захват лямбды — [&]
75 Операция — using g1_t = util::remove_cref_t<decltype(g1)>;
76 Операция — using box1_t = gc_make_rtree_box_t<g1_t>;
77 Объявляет — box1_t b1 = geometry::return_envelope<box1_t>(g1, strategy);
78 Вызывает detail::expand_by_epsilon(b1)
80 Объявляет — gc_element_id id1 = {0, i};
81 Цикл — for (auto qit = rtree2.qbegin(index::intersects(b1)); qit != rtree2.qend(); ++qit)
83   Объявляет — gc_element_id id2 = {1, qit->second};
84   Вызывает adjacent[id1].insert(id2)
85   Вызывает adjacent[id2].insert(id1)
```

<a id="sym-1651053"></a>

## boost::geometry::detail::gc_make_rtree_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_make_rtree.hpp, строка 48 · function

```
auto boost::geometry::detail::gc_make_rtree_iterators(GC & gc,Strategy const & strategy)
```

AST · строки 48–72

```
50 Операция — using box_t = gc_make_rtree_box_t<GC>;
51 Операция — using iter_t = typename boost::range_iterator<GC>::type;
53 Операция — using rtree_param_t = index::rstar<4>;
54 Операция — using rtree_parameters_t = index::parameters<rtree_param_t, Strategy>;
55 Операция — using value_t = std::pair<box_t, iter_t>;
56 Операция — using rtree_t = index::rtree<value_t, rtree_parameters_t>;
59 Объявляет — auto const size = boost::size(gc);
60 Объявляет — std::vector<value_t> values;
61 Вызывает values.reserve(size)
63 Вызывает visit_breadth_first_impl<true>::apply([&](auto const& g, auto iter) { box_t b = geometry::return_envelope<box_t>(g, strategy); detail::expand_by_epsilon(b); values.emplace_back(b, iter); return true; }, gc)
71 Возвращает rtree_t(values.begin(), values.end(), rtree_parameters_t(rtree_param_t(), strategy))
```

<a id="sym-1651054"></a>

## boost::geometry::detail::gc_make_rtree_iterators::__anonf42ee2ee0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_make_rtree.hpp, строка 64 · function

```
boost::geometry::detail::gc_make_rtree_iterators::__anonf42ee2ee0102(auto const& g, auto iter)
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [&]
65 Объявляет — box_t b = geometry::return_envelope<box_t>(g, strategy);
66 Вызывает detail::expand_by_epsilon(b)
67 Вызывает values.emplace_back(b, iter)
68 Возвращает true
```

<a id="sym-1651055"></a>

## boost::geometry::detail::gc_make_rtree_indexes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_make_rtree.hpp, строка 76 · function

```
auto boost::geometry::detail::gc_make_rtree_indexes(GCView const & gc,Strategy const & strategy)
```

AST · строки 76–109

```
79 Объявляет — static const bool is_random_access = is_random_access_range<GCView>::value;
80 Объявляет — static const bool is_not_recursive = ! is_geometry_collection_recursive<GCView>::value;
81 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((is_random_access && is_not_recursive), "This algorithm requires random-access, non-recursive geometry collection or view.", GCView)
85 Операция — using box_t = gc_make_rtree_box_t<GCView>;
87 Операция — using rtree_param_t = index::rstar<4>;
88 Операция — using rtree_parameters_t = index::parameters<rtree_param_t, Strategy>;
89 Операция — using value_t = std::pair<box_t, std::size_t>;
90 Операция — using rtree_t = index::rtree<value_t, rtree_parameters_t>;
93 Объявляет — std::size_t const size = boost::size(gc);
94 Объявляет — std::vector<value_t> values;
95 Вызывает values.reserve(size)
97 Объявляет — auto const begin = boost::begin(gc);
98 Цикл — for (std::size_t i = 0; i < size; ++i)
100   Вызывает traits::iter_visit<GCView>::apply([&](auto const& g) { box_t b = geometry::return_envelope<box_t>(g, strategy); detail::expand_by_epsilon(b); values.emplace_back(b, i); }, begin + i)
108 Возвращает rtree_t(values.begin(), values.end(), rtree_parameters_t(rtree_param_t(), strategy))
```

<a id="sym-1651056"></a>

## boost::geometry::detail::gc_make_rtree_indexes::__anonf42ee2ee0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_make_rtree.hpp, строка 101 · function

```
boost::geometry::detail::gc_make_rtree_indexes::__anonf42ee2ee0202(auto const& g)
```

Лямбда AST · строки 101–105

```
100 Захват лямбды — [&]
102 Объявляет — box_t b = geometry::return_envelope<box_t>(g, strategy);
103 Вызывает detail::expand_by_epsilon(b)
104 Вызывает values.emplace_back(b, i)
```

<a id="sym-1651057"></a>

## boost::geometry::detail::gc_topological_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_topological_dimension.hpp, строка 30 · function

```
int boost::geometry::detail::gc_topological_dimension(GeometryCollection const & geometry)
```

AST · строки 30–43

```
32 Объявляет — int result = -1;
33 Вызывает detail::visit_breadth_first([&](auto const& g) { if (! geometry::is_empty(g)) { static const int d = geometry::topological_dimension<decltype(g)>::value; result = (std::max)(result, d); } return result >= 2; }, geometry)
42 Возвращает result
```

<a id="sym-1651058"></a>

## boost::geometry::detail::gc_topological_dimension::__anon9c2fe8b10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/gc_topological_dimension.hpp, строка 34 · function

```
boost::geometry::detail::gc_topological_dimension::__anon9c2fe8b10102(auto const& g)
```

Лямбда AST · строки 34–41

```
33 Захват лямбды — [&]
35 Если (! geometry::is_empty(g))
37   Объявляет — static const int d = geometry::topological_dimension<decltype(g)>::value;
38   Записывает в result значение (std::max)(result, d)
40 Возвращает result >= 2
```

<a id="sym-1651059"></a>

## boost::geometry::detail::get_max_size_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/get_max_size.hpp, строка 36 · function

```
coordinate_type_t<Box> boost::geometry::detail::get_max_size_box::apply(Box const & box)
```

AST · строки 36–42

```
38 Объявляет — coordinate_type_t<Box> s = geometry::math::abs(geometry::get<1, Dimension>(box) - geometry::get<0, Dimension>(box));
41 Возвращает (std::max)(s, get_max_size_box<Box, Dimension - 1>::apply(box))
```

<a id="sym-1651060"></a>

## boost::geometry::detail::get_max_size_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/get_max_size.hpp, строка 48 · function

```
coordinate_type_t<Box> boost::geometry::detail::get_max_size_box::apply(Box const & box)
```

AST · строки 48–51

```
50 Возвращает geometry::math::abs(geometry::get<1, 0>(box) - geometry::get<0, 0>(box))
```

<a id="sym-1651061"></a>

## boost::geometry::detail::get_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/get_max_size.hpp, строка 57 · function

```
coordinate_type_t<Box> boost::geometry::detail::get_max_size(Box const & box)
```

AST · строки 57–60

```
59 Возвращает get_max_size_box<Box, dimension<Box>::value - 1>::apply(box)
```

<a id="sym-1651062"></a>

## boost::geometry::overlay_invalid_input_exception::overlay_invalid_input_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/has_self_intersections.hpp, строка 52 · function

```
boost::geometry::overlay_invalid_input_exception::overlay_invalid_input_exception()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1651063"></a>

## boost::geometry::overlay_invalid_input_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/has_self_intersections.hpp, строка 54 · function

```
char const * boost::geometry::overlay_invalid_input_exception::what() const
```

AST · строки 54–57

```
56 Возвращает "Boost.Geometry Overlay invalid input exception"
```

<a id="sym-1651064"></a>

## boost::geometry::detail::overlay::has_self_intersections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/has_self_intersections.hpp, строка 69 · function

```
bool boost::geometry::detail::overlay::has_self_intersections(Geometry const & geometry,Strategy const & strategy,bool throw_on_self_intersection=true)
```

AST · строки 69–132

```
73 Операция — using point_type = point_type_t<Geometry>;
74 Операция — using turn_info = turn_info < point_type, typename segment_ratio_type<point_type>::type >;
79 Объявляет — std::deque<turn_info> turns;
80 Объявляет — detail::disjoint::disjoint_interrupt_policy policy;
82 Вызывает detail::self_get_turn_points::self_turns < false, detail::overlay::assign_null_policy >(geometry, strategy, turns, policy, 0, false)
88 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_HAS_SELF_INTERSECTIONS
89   Объявляет — bool first = true;
91 Перебор — for (auto const& info : turns)
93   Объявляет — bool const both_union_turn = info.operations[0].operation == detail::overlay::operation_union && info.operations[1].operation == detail::overlay::operation_union;
96   Объявляет — bool const both_intersection_turn = info.operations[0].operation == detail::overlay::operation_intersection && info.operations[1].operation == detail::overlay::operation_intersection;
100   Объявляет — bool const valid = (both_union_turn || both_intersection_turn) && (info.method == detail::overlay::method_touch || info.method == detail::overlay::method_touch_interior);
104   Если (! valid)
106     Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_HAS_SELF_INTERSECTIONS
107       Если (first)
109         Операция — std::cout << "turn points: " << std::endl
110         Записывает в first значение false
112       Операция — std::cout << method_char(info.method)
113       Цикл — for (int i = 0; i < 2; i++)
115         Операция — std::cout << " " << operation_char(info.operations[i].operation)
116         Операция — std::cout << " " << info.operations[i].seg_id
118       Операция — std::cout << " " << geometry::dsv(info.point) << std::endl
121     Ветка препроцессора — #if ! defined(BOOST_GEOMETRY_OVERLAY_NO_THROW)
122       Если (throw_on_self_intersection)
124         Вызывает BOOST_THROW_EXCEPTION(overlay_invalid_input_exception())
127     Возвращает true
131 Возвращает false
```

<a id="sym-1651065"></a>

## boost::geometry::detail::intersection::intersection_areal_areal_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/areal_areal.hpp, строка 46 · function

```
void boost::geometry::detail::intersection::intersection_areal_areal_::apply(Areal1 const & areal1,Areal2 const & areal2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 46–59

```
51 Вызывает geometry::dispatch::intersection_insert < Areal1, Areal2, typename boost::range_value<GeometryOut>::type, overlay_intersection >::apply(areal1, areal2, geometry::range::back_inserter(geometry_out), strategy)
```

<a id="sym-1651066"></a>

## boost::geometry::detail::intersection::intersection_areal_areal_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/areal_areal.hpp, строка 73 · function

```
void boost::geometry::detail::intersection::intersection_areal_areal_::apply(Areal1 const & areal1,Areal2 const & areal2,TupledOut & geometry_out,Strategy const & strategy)
```

AST · строки 73–153

```
78 Операция — using single_out = typename geometry::detail::output_geometry_value < TupledOut >::type;
83 Вызывает boost::ignore_unused < geometry::detail::expect_output < Areal1, Areal2, single_out, point_tag, linestring_tag, polygon_tag > >()
92 Операция — using areal = geometry::detail::output_geometry_access < single_out, polygon_tag, polygon_tag >;
96 Операция — using linear = geometry::detail::output_geometry_access < single_out, linestring_tag, linestring_tag >;
100 Операция — using pointlike = geometry::detail::output_geometry_access < single_out, point_tag, point_tag >;
106 Вызывает call_intersection(areal1, areal2, areal::get(geometry_out), strategy)
110 Объявляет — bool const is_areal_empty = boost::empty(areal::get(geometry_out));
111 Объявляет — TupledOut temp_out;
114 Вызывает call_intersection(geometry::detail::boundary_view<Areal1 const>(areal1), geometry::detail::boundary_view<Areal2 const>(areal2), ! is_areal_empty ? temp_out : geometry_out, strategy)
121 Если (! is_areal_empty)
127   Операция — using areal_out_type = typename geometry::tuples::element < areal::index, TupledOut >::type;
132   Операция — using areal_out_boundary_type = geometry::detail::boundary_view < areal_out_type const >;
137   Объявляет — areal_out_boundary_type areal_out_boundary(areal::get(geometry_out));
140   Вызывает call_difference(linear::get(temp_out), areal_out_boundary, linear::get(geometry_out), strategy)
146   Вызывает call_difference(pointlike::get(temp_out), areal_out_boundary, pointlike::get(geometry_out), strategy)
152 Завершает вызов без значения
```

<a id="sym-1651067"></a>

## boost::geometry::detail::intersection::intersection_areal_areal_::call_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/areal_areal.hpp, строка 163 · function

```
void boost::geometry::detail::intersection::intersection_areal_areal_::call_intersection(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 163–181

```
168 Вызывает geometry::dispatch::intersection_insert < Geometry1, Geometry2, typename geometry::detail::output_geometry_value < GeometryOut >::type, overlay_intersection >::apply(geometry1, geometry2, geometry::detail::output_geometry_back_inserter(geometry_out), strategy)
```

<a id="sym-1651068"></a>

## boost::geometry::detail::intersection::intersection_areal_areal_::call_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/areal_areal.hpp, строка 190 · function

```
void boost::geometry::detail::intersection::intersection_areal_areal_::call_difference(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 190–205

```
195 Вызывает geometry::dispatch::intersection_insert < Geometry1, Geometry2, typename boost::range_value<GeometryOut>::type, overlay_difference >::apply(geometry1, geometry2, geometry::range::back_inserter(geometry_out), strategy)
```

<a id="sym-1651069"></a>

## boost::geometry::detail::intersection::intersection_areal_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/areal_areal.hpp, строка 218 · function

```
bool boost::geometry::detail::intersection::intersection_areal_areal::apply(Areal1 const & areal1,Areal2 const & areal2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 218–229

```
223 Вызывает intersection_areal_areal_ < GeometryOut >::apply(areal1, areal2, geometry_out, strategy)
228 Возвращает true
```

<a id="sym-1651070"></a>

## boost::geometry::detail::intersection::intersection_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/box_box_implementation.hpp, строка 37 · function

```
bool boost::geometry::detail::intersection::intersection_box_box::apply(Box1 const & box1,Box2 const & box2,BoxOut & box_out,Strategy const & strategy)
```

AST · строки 37–64

```
42 Объявляет — auto max1 = get<max_corner, Dimension>(box1);
43 Объявляет — auto min2 = get<min_corner, Dimension>(box2);
45 Если (max1 < min2)
47   Возвращает false
50 Объявляет — auto max2 = get<max_corner, Dimension>(box2);
51 Объявляет — auto min1 = get<min_corner, Dimension>(box1);
53 Если (max2 < min1)
55   Возвращает false
59 Вызывает set<min_corner, Dimension>(box_out, min1 < min2 ? min2 : min1)
60 Вызывает set<max_corner, Dimension>(box_out, max1 > max2 ? max2 : max1)
62 Возвращает intersection_box_box<Dimension + 1, DimensionCount> ::apply(box1, box2, box_out, strategy)
```

<a id="sym-1651071"></a>

## boost::geometry::detail::intersection::intersection_box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/box_box_implementation.hpp, строка 76 · function

```
bool boost::geometry::detail::intersection::intersection_box_box::apply(Box1 const &,Box2 const &,BoxOut &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-1651072"></a>

## boost::geometry::detail::intersection::gc_move_one_elem_multi_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 60 · function

```
void boost::geometry::detail::intersection::gc_move_one_elem_multi_back(GC & gc,Multi && multi)
```

AST · строки 60–63

```
62 Вызывает range::emplace_back(gc, std::move(*boost::begin(multi)))
```

<a id="sym-1651073"></a>

## boost::geometry::detail::intersection::gc_move_one_elem_multi_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 70 · function

```
void boost::geometry::detail::intersection::gc_move_one_elem_multi_back(GC & gc,Multi && multi)
```

AST · строки 70–75

```
72 Объявляет — typename gc_can_convert_element<GC, Multi>::found_type single_out;
73 Вызывает geometry::convert(*boost::begin(multi), single_out)
74 Вызывает range::emplace_back(gc, std::move(single_out))
```

<a id="sym-1651074"></a>

## boost::geometry::detail::intersection::gc_move_one_elem_multi_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 82 · function

```
void boost::geometry::detail::intersection::gc_move_one_elem_multi_back(GC & gc,Multi && multi)
```

AST · строки 82–85

```
84 Вызывает range::emplace_back(gc, std::move(multi))
```

<a id="sym-1651075"></a>

## boost::geometry::detail::intersection::gc_move_multi_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 88 · function

```
void boost::geometry::detail::intersection::gc_move_multi_back(GC & gc,Multi && multi)
```

AST · строки 88–101

```
90 Если (! boost::empty(multi))
92   Если (boost::size(multi) == 1)
94     Вызывает gc_move_one_elem_multi_back(gc, std::move(multi))
96   Иначе
98     Вызывает range::emplace_back(gc, std::move(multi))
```

<a id="sym-1651076"></a>

## boost::geometry::resolve_collection::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 142 · function

```
bool boost::geometry::resolve_collection::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 142–163

```
147 Объявляет — bool result = false;
148 Объявляет — tuple_out_t out;
150 Объявляет — auto const rtree2 = detail::gc_make_rtree_iterators(geometry2, strategy);
151 Вызывает detail::visit_breadth_first([&](auto const& g1) { bool r = g1_prod_gc2(g1, rtree2, out, strategy); result = result || r; return true; }, geometry1)
158 Вызывает detail::intersection::gc_move_multi_back(geometry_out, boost::get<0>(out))
159 Вызывает detail::intersection::gc_move_multi_back(geometry_out, boost::get<1>(out))
160 Вызывает detail::intersection::gc_move_multi_back(geometry_out, boost::get<2>(out))
162 Возвращает result
```

<a id="sym-1651077"></a>

## boost::geometry::resolve_collection::intersection::apply::__anon8eae55360102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 152 · function

```
boost::geometry::resolve_collection::intersection::apply::__anon8eae55360102(auto const& g1)
```

Лямбда AST · строки 152–156

```
151 Захват лямбды — [&]
153 Объявляет — bool r = g1_prod_gc2(g1, rtree2, out, strategy);
154 Записывает в result значение result || r
155 Возвращает true
```

<a id="sym-1651078"></a>

## boost::geometry::resolve_collection::intersection::g1_prod_gc2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 168 · function

```
bool boost::geometry::resolve_collection::intersection::g1_prod_gc2(G1 const & g1,Rtree2 const & rtree2,TupleOut & out,Strategy const & strategy)
```

AST · строки 168–200

```
170 Объявляет — bool result = false;
172 Операция — using box1_t = detail::gc_make_rtree_box_t<G1>;
173 Объявляет — box1_t b1 = geometry::return_envelope<box1_t>(g1, strategy);
174 Вызывает detail::expand_by_epsilon(b1)
176 Цикл — for (auto qit = rtree2.qbegin(index::intersects(b1)); qit != rtree2.qend(); ++qit)
178   Вызывает traits::iter_visit<Geometry2>::apply([&](auto const& g2) { TupleOut inters_result; using g2_t = util::remove_cref_t<decltype(g2)>; intersection<G1, g2_t, TupleOut>::apply(g1, g2, inters_result, strategy); // TODO: If possible merge based on adjacency lists, i.e. merge // only the intersections of elements that intersect each other // as subgroups. So the result could contain merged intersections // of several groups, not only one. // TODO: It'd probably be better to gather all of the parts first
                //       and then merge them with merge_elements.
                // NOTE: template explicitly called because gcc-6 doesn't compile it // otherwise. bool const r0 = intersection::template merge_result<0>(inters_result, out, strategy); bool const r1 = intersection::template merge_result<1>(inters_result, out, strategy); bool const r2 = intersection::template merge_result<2>(inters_result, out, strategy); result = result || r0 || r1 || r2; }, qit->second)
199 Возвращает result
```

<a id="sym-1651079"></a>

## boost::geometry::resolve_collection::intersection::g1_prod_gc2::__anon8eae55360202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 179 · function

```
boost::geometry::resolve_collection::intersection::g1_prod_gc2::__anon8eae55360202(auto const& g2)
```

Лямбда AST · строки 179–196

```
178 Захват лямбды — [&]
180 Объявляет — TupleOut inters_result;
181 Операция — using g2_t = util::remove_cref_t<decltype(g2)>;
182 Вызывает intersection<G1, g2_t, TupleOut>::apply(g1, g2, inters_result, strategy)
192 Объявляет — bool const r0 = intersection::template merge_result<0>(inters_result, out, strategy);
193 Объявляет — bool const r1 = intersection::template merge_result<1>(inters_result, out, strategy);
194 Объявляет — bool const r2 = intersection::template merge_result<2>(inters_result, out, strategy);
195 Записывает в result значение result || r0 || r1 || r2
```

<a id="sym-1651080"></a>

## boost::geometry::resolve_collection::intersection::merge_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 203 · function

```
bool boost::geometry::resolve_collection::intersection::merge_result(Out const & inters_result,Out & out,Strategy const & strategy)
```

AST · строки 203–215

```
205 Объявляет — auto const& multi_result = boost::get<Index>(inters_result);
206 Объявляет — auto& multi_out = boost::get<Index>(out);
207 Если (! boost::empty(multi_result))
209   Объявляет — std::remove_reference_t<decltype(multi_out)> temp_result;
210   Вызывает merge_two(multi_out, multi_result, temp_result, strategy)
211   Записывает в multi_out значение std::move(temp_result)
212   Возвращает true
214 Возвращает false
```

<a id="sym-1651081"></a>

## boost::geometry::resolve_collection::intersection::merge_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 218 · function

```
void boost::geometry::resolve_collection::intersection::merge_two(Out const & g1,Out const & g2,Out & out,Strategy const & strategy)
```

AST · строки 218–228

```
220 Вызывает geometry::dispatch::intersection_insert < Out, Out, typename boost::range_value<Out>::type, overlay_union >::apply(g1, g2, geometry::range::back_inserter(out), strategy)
```

<a id="sym-1651082"></a>

## boost::geometry::resolve_collection::intersection::merge_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 231 · function

```
void boost::geometry::resolve_collection::intersection::merge_two(Out const & g1,Out const & g2,Out & out,Strategy const & strategy)
```

AST · строки 231–240

```
233 Вызывает detail::overlay::union_pointlike_pointlike_point < Out, Out, typename boost::range_value<Out>::type >::apply(g1, g2, geometry::range::back_inserter(out), strategy)
```

<a id="sym-1651083"></a>

## boost::geometry::resolve_collection::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 254 · function

```
bool boost::geometry::resolve_collection::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 254–264

```
259 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry1>;
260 Возвращает intersection < gc_view_t, Geometry2, GeometryOut >::apply(gc_view_t(geometry1), geometry2, geometry_out, strategy)
```

<a id="sym-1651084"></a>

## boost::geometry::resolve_collection::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 278 · function

```
bool boost::geometry::resolve_collection::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 278–288

```
283 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry2>;
284 Возвращает intersection < Geometry1, gc_view_t, GeometryOut >::apply(geometry1, gc_view_t(geometry2), geometry_out, strategy)
```

<a id="sym-1651085"></a>

## boost::geometry::resolve_collection::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/gc.hpp, строка 302 · function

```
bool boost::geometry::resolve_collection::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 302–313

```
307 Операция — using gc1_view_t = geometry::detail::geometry_collection_view<Geometry1>;
308 Операция — using gc2_view_t = geometry::detail::geometry_collection_view<Geometry2>;
309 Возвращает intersection < gc1_view_t, gc2_view_t, GeometryOut >::apply(gc1_view_t(geometry1), gc2_view_t(geometry2), geometry_out, strategy)
```

<a id="sym-1651086"></a>

## boost::geometry::dispatch::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 47 · function

```
bool boost::geometry::dispatch::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 47–66

```
52 Операция — using single_out = typename geometry::detail::output_geometry_value < GeometryOut >::type;
57 Вызывает intersection_insert < Geometry1, Geometry2, single_out, overlay_intersection >::apply(geometry1, geometry2, geometry::detail::output_geometry_back_inserter(geometry_out), strategy)
65 Возвращает true
```

<a id="sym-1651087"></a>

## boost::geometry::dispatch::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 86 · function

```
bool boost::geometry::dispatch::intersection::apply(Geometry1 const & g1,Geometry2 const & g2,GeometryOut & out,Strategy const & strategy)
```

AST · строки 86–98

```
92 Возвращает intersection < Geometry2, Geometry1, Tag2, Tag1, false >::apply(g2, g1, out, strategy)
```

<a id="sym-1651088"></a>

## boost::geometry::resolve_collection::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 119 · function

```
bool boost::geometry::resolve_collection::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 119–128

```
122 Возвращает dispatch::intersection < Geometry1, Geometry2 >::apply(geometry1, geometry2, geometry_out, strategy)
```

<a id="sym-1651089"></a>

## boost::geometry::resolve_strategy::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 149 · function

```
bool boost::geometry::resolve_strategy::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 149–158

```
154 Возвращает resolve_collection::intersection < Geometry1, Geometry2, GeometryOut >::apply(geometry1, geometry2, geometry_out, strategy)
```

<a id="sym-1651090"></a>

## boost::geometry::resolve_strategy::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 170 · function

```
bool boost::geometry::resolve_strategy::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 170–181

```
175 Объявляет — using strategies::relate::services::strategy_converter;
176 Возвращает intersection < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry1, geometry2, geometry_out, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1651091"></a>

## boost::geometry::resolve_strategy::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 193 · function

```
bool boost::geometry::resolve_strategy::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,default_strategy)
```

AST · строки 193–207

```
198 Операция — using strategy_type = typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type;
203 Возвращает intersection < strategy_type >::apply(geometry1, geometry2, geometry_out, strategy_type())
```

<a id="sym-1651092"></a>

## boost::geometry::resolve_dynamic::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 225 · function

```
bool boost::geometry::resolve_dynamic::intersection::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 225–235

```
228 Вызывает concepts::check<Geometry1 const>()
229 Вызывает concepts::check<Geometry2 const>()
231 Возвращает resolve_strategy::intersection < Strategy >::apply(geometry1, geometry2, geometry_out, strategy)
```

<a id="sym-1651093"></a>

## boost::geometry::resolve_dynamic::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 243 · function

```
bool boost::geometry::resolve_dynamic::intersection::apply(DynamicGeometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 243–256

```
246 Объявляет — bool result = false;
247 Вызывает traits::visit<DynamicGeometry1>::apply([&](auto const& g1) { result = intersection < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, geometry_out, strategy); }, geometry1)
255 Возвращает result
```

<a id="sym-1651094"></a>

## boost::geometry::resolve_dynamic::intersection::apply::__anon1c51893d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 248 · function

```
boost::geometry::resolve_dynamic::intersection::apply::__anon1c51893d0102(auto const& g1)
```

Лямбда AST · строки 248–254

```
247 Захват лямбды — [&]
249 Записывает в result значение intersection < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, geometry_out, strategy)
```

<a id="sym-1651095"></a>

## boost::geometry::resolve_dynamic::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 264 · function

```
bool boost::geometry::resolve_dynamic::intersection::apply(Geometry1 const & geometry1,DynamicGeometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 264–277

```
267 Объявляет — bool result = false;
268 Вызывает traits::visit<DynamicGeometry2>::apply([&](auto const& g2) { result = intersection < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, geometry_out, strategy); }, geometry2)
276 Возвращает result
```

<a id="sym-1651096"></a>

## boost::geometry::resolve_dynamic::intersection::apply::__anon1c51893d0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 269 · function

```
boost::geometry::resolve_dynamic::intersection::apply::__anon1c51893d0202(auto const& g2)
```

Лямбда AST · строки 269–275

```
268 Захват лямбды — [&]
270 Записывает в result значение intersection < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, geometry_out, strategy)
```

<a id="sym-1651097"></a>

## boost::geometry::resolve_dynamic::intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 285 · function

```
bool boost::geometry::resolve_dynamic::intersection::apply(DynamicGeometry1 const & geometry1,DynamicGeometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 285–298

```
288 Объявляет — bool result = false;
289 Вызывает traits::visit<DynamicGeometry1, DynamicGeometry2>::apply([&](auto const& g1, auto const& g2) { result = intersection < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, geometry_out, strategy); }, geometry1, geometry2)
297 Возвращает result
```

<a id="sym-1651098"></a>

## boost::geometry::resolve_dynamic::intersection::apply::__anon1c51893d0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 290 · function

```
boost::geometry::resolve_dynamic::intersection::apply::__anon1c51893d0302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 290–296

```
289 Захват лямбды — [&]
291 Записывает в result значение intersection < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, geometry_out, strategy)
```

<a id="sym-1651099"></a>

## boost::geometry::intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 329 · function

```
bool boost::geometry::intersection(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 329–339

```
334 Возвращает resolve_dynamic::intersection < Geometry1, Geometry2 >::apply(geometry1, geometry2, geometry_out, strategy)
```

<a id="sym-1651100"></a>

## boost::geometry::intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/interface.hpp, строка 363 · function

```
bool boost::geometry::intersection(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out)
```

AST · строки 363–372

```
367 Возвращает resolve_dynamic::intersection < Geometry1, Geometry2 >::apply(geometry1, geometry2, geometry_out, default_strategy())
```

<a id="sym-1651101"></a>

## boost::geometry::detail::intersection::intersection_multi_linestring_multi_linestring_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/multi.hpp, строка 58 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_multi_linestring_multi_linestring_point::apply(MultiLinestring1 const & ml1,MultiLinestring2 const & ml2,OutputIterator out,Strategy const & strategy)
```

AST · строки 58–75

```
65 Цикл — for (auto it1 = boost::begin(ml1); it1 != boost::end(ml1); ++it1)
67   Цикл — for (auto it2 = boost::begin(ml2); it2 != boost::end(ml2); ++it2)
69     Записывает в out значение intersection_linestring_linestring_point<PointOut> ::apply(*it1, *it2, out, strategy)
74 Возвращает out
```

<a id="sym-1651102"></a>

## boost::geometry::detail::intersection::intersection_linestring_multi_linestring_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/multi.hpp, строка 87 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_linestring_multi_linestring_point::apply(Linestring const & linestring,MultiLinestring const & ml,OutputIterator out,Strategy const & strategy)
```

AST · строки 87–99

```
92 Цикл — for (auto it = boost::begin(ml); it != boost::end(ml); ++it)
94   Записывает в out значение intersection_linestring_linestring_point<PointOut> ::apply(linestring, *it, out, strategy)
98 Возвращает out
```

<a id="sym-1651103"></a>

## boost::geometry::detail::intersection::intersection_of_multi_linestring_with_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/multi.hpp, строка 119 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_of_multi_linestring_with_areal::apply(MultiLinestring const & ml,Areal const & areal,OutputIterator out,Strategy const & strategy)
```

AST · строки 119–133

```
123 Цикл — for (auto it = boost::begin(ml); it != boost::end(ml); ++it)
125   Записывает в out значение intersection_of_linestring_with_areal < ReverseAreal, LineStringOut, OverlayType, FollowIsolatedPoints >::apply(*it, areal, out, strategy)
131 Возвращает out
```

<a id="sym-1651104"></a>

## boost::geometry::detail::intersection::intersection_of_areal_with_multi_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/multi.hpp, строка 151 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_of_areal_with_multi_linestring::apply(Areal const & areal,MultiLinestring const & ml,OutputIterator out,Strategy const & strategy)
```

AST · строки 151–159

```
155 Возвращает intersection_of_multi_linestring_with_areal < ReverseAreal, LineStringOut, OverlayType, FollowIsolatedPoints >::apply(ml, areal, out, strategy)
```

<a id="sym-1651105"></a>

## boost::geometry::detail::intersection::clip_multi_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersection/multi.hpp, строка 172 · function

```
OutputIterator boost::geometry::detail::intersection::clip_multi_linestring::apply(MultiLinestring const & multi_linestring,Box const & box,OutputIterator out,Strategy const &)
```

AST · строки 172–183

```
176 Объявляет — strategy::intersection::liang_barsky<Box, point_type_t<LinestringOut>> lb_strategy;
177 Цикл — for (auto it = boost::begin(multi_linestring); it != boost::end(multi_linestring); ++it)
179   Записывает в out значение detail::intersection::clip_range_with_box <LinestringOut>(box, *it, out, lb_strategy)
182 Возвращает out
```

<a id="sym-1651106"></a>

## boost::geometry::detail::intersects::self_intersects::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersects/implementation.hpp, строка 45 · function

```
bool boost::geometry::detail::intersects::self_intersects::apply(Geometry const & geometry)
```

AST · строки 45–73

```
47 Вызывает concepts::check<Geometry const>()
49 Операция — using point_type = geometry::point_type_t<Geometry>;
50 Операция — using strategy_type = typename strategies::relate::services::default_strategy < Geometry, Geometry >::type;
55 Операция — using turn_info = detail::overlay::turn_info<point_type>;
57 Объявляет — std::deque<turn_info> turns;
59 Операция — using turn_policy = detail::overlay::get_turn_info < detail::overlay::assign_null_policy >;
64 Объявляет — strategy_type strategy;
66 Объявляет — detail::disjoint::disjoint_interrupt_policy policy;
68 Вызывает detail::self_get_turn_points::get_turns < false, turn_policy >::apply(geometry, strategy, turns, policy, 0, true)
72 Возвращает policy.has_intersections
```

<a id="sym-1651107"></a>

## boost::geometry::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersects/interface.hpp, строка 58 · function

```
bool boost::geometry::intersects(Geometry const & geometry)
```

AST · строки 58–61

```
60 Возвращает detail::intersects::self_intersects<Geometry>::apply(geometry)
```

<a id="sym-1651108"></a>

## boost::geometry::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersects/interface.hpp, строка 79 · function

```
bool boost::geometry::intersects(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 79–87

```
83 Вызывает concepts::check<Geometry1 const>()
84 Вызывает concepts::check<Geometry2 const>()
86 Возвращает ! geometry::disjoint(geometry1, geometry2, strategy)
```

<a id="sym-1651109"></a>

## boost::geometry::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/intersects/interface.hpp, строка 103 · function

```
bool boost::geometry::intersects(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 103–109

```
105 Вызывает concepts::check<Geometry1 const>()
106 Вызывает concepts::check<Geometry2 const>()
108 Возвращает ! geometry::disjoint(geometry1, geometry2)
```

<a id="sym-1651110"></a>

## boost::geometry::detail::is_simple::always_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/always_simple.hpp, строка 32 · function

```
bool boost::geometry::detail::is_simple::always_simple::apply(Geometry const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1651111"></a>

## boost::geometry::detail::is_simple::is_simple_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 41 · function

```
bool boost::geometry::detail::is_simple::is_simple_ring(Ring const & ring,Strategy const & strategy)
```

AST · строки 41–46

```
43 Объявляет — simplicity_failure_policy policy;
44 Возвращает ! boost::empty(ring) && ! detail::is_valid::has_duplicates<Ring>::apply(ring, policy, strategy)
```

<a id="sym-1651112"></a>

## boost::geometry::detail::is_simple::are_simple_interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 49 · function

```
bool boost::geometry::detail::is_simple::are_simple_interior_rings(InteriorRings const & interior_rings,Strategy const & strategy)
```

AST · строки 49–59

```
52 Возвращает std::all_of(boost::begin(interior_rings), boost::end(interior_rings), [&](auto const& r) { return is_simple_ring(r, strategy); })
```

<a id="sym-1651113"></a>

## boost::geometry::detail::is_simple::are_simple_interior_rings::__anon9b97621f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 55 · function

```
boost::geometry::detail::is_simple::are_simple_interior_rings::__anon9b97621f0102(auto const& r)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&]
56 Возвращает is_simple_ring(r, strategy)
```

<a id="sym-1651114"></a>

## boost::geometry::detail::is_simple::is_simple_polygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 62 · function

```
bool boost::geometry::detail::is_simple::is_simple_polygon(Polygon const & polygon,Strategy const & strategy)
```

AST · строки 62–66

```
64 Возвращает is_simple_ring(geometry::exterior_ring(polygon), strategy) && are_simple_interior_rings(geometry::interior_rings(polygon), strategy)
```

<a id="sym-1651115"></a>

## boost::geometry::dispatch::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 88 · function

```
bool boost::geometry::dispatch::is_simple::apply(Ring const & ring,Strategy const & strategy)
```

Возвращает результат detail::is_simple::is_simple_ring с аргументами ring, strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает detail::is_simple::is_simple_ring(ring, strategy)
```

<a id="sym-1651116"></a>

## boost::geometry::dispatch::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 102 · function

```
bool boost::geometry::dispatch::is_simple::apply(Polygon const & polygon,Strategy const & strategy)
```

Возвращает результат detail::is_simple::is_simple_polygon с аргументами polygon, strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает detail::is_simple::is_simple_polygon(polygon, strategy)
```

<a id="sym-1651117"></a>

## boost::geometry::dispatch::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 117 · function

```
bool boost::geometry::dispatch::is_simple::apply(MultiPolygon const & multipolygon,Strategy const & strategy)
```

AST · строки 117–124

```
119 Возвращает std::none_of(boost::begin(multipolygon), boost::end(multipolygon), [&](auto const& po) { return ! detail::is_simple::is_simple_polygon(po, strategy); })
```

<a id="sym-1651118"></a>

## boost::geometry::dispatch::is_simple::apply::__anon9b97621f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/areal.hpp, строка 120 · function

```
boost::geometry::dispatch::is_simple::apply::__anon9b97621f0202(auto const& po)
```

Лямбда AST · строки 120–122

```
120 Захват лямбды — [&]
121 Возвращает ! detail::is_simple::is_simple_polygon(po, strategy)
```

<a id="sym-1651119"></a>

## boost::geometry::detail::is_simple::debug_boundary_points_printer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/debug_print_boundary_points.hpp, строка 54 · function

```
void boost::geometry::detail::is_simple::debug_boundary_points_printer::apply(Linestring const & linestring)
```

AST · строки 54–60

```
56 Операция — std::cout << "boundary points: "
57 Операция — std::cout << " " << geometry::dsv(range::front(linestring))
58 Операция — std::cout << " " << geometry::dsv(range::back(linestring))
59 Операция — std::cout << std::endl << std::endl
```

<a id="sym-1651120"></a>

## boost::geometry::detail::is_simple::debug_boundary_points_printer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/debug_print_boundary_points.hpp, строка 66 · function

```
void boost::geometry::detail::is_simple::debug_boundary_points_printer::apply(MultiLinestring const & multilinestring)
```

AST · строки 66–88

```
68 Объявляет — std::vector<point_type_t<MultiLinestring>> boundary_points;
69 Цикл — for (auto it = boost::begin(multilinestring); it != boost::end(multilinestring); ++it)
71   Если ( boost::size(*it) > 1 && !geometry::equals(range::front(*it), range::back(*it)) )
74     Вызывает boundary_points.push_back( range::front(*it) )
75     Вызывает boundary_points.push_back( range::back(*it) )
79 Вызывает std::sort(boundary_points.begin(), boundary_points.end(), geometry::less<point_type>())
82 Операция — std::cout << "boundary points: "
83 Перебор — for (auto const& p : boundary_points)
85   Операция — std::cout << " " << geometry::dsv(p)
87 Операция — std::cout << std::endl << std::endl
```

<a id="sym-1651121"></a>

## boost::geometry::detail::is_simple::debug_print_boundary_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/debug_print_boundary_points.hpp, строка 93 · function

```
void boost::geometry::detail::is_simple::debug_print_boundary_points(Linear const & linear)
```

AST · строки 93–96

```
95 Вызывает debug_boundary_points_printer<Linear>::apply(linear)
```

<a id="sym-1651122"></a>

## boost::geometry::detail::is_simple::simplicity_failure_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/failure_policy.hpp, строка 28 · function

```
bool boost::geometry::detail::is_simple::simplicity_failure_policy::apply()
```

Результат определяет оператор == для левого операнда Failure и правого операнда no_failure.

AST · строки 28–31

```
30 Возвращает Failure == no_failure
```

<a id="sym-1651123"></a>

## boost::geometry::detail::is_simple::simplicity_failure_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/failure_policy.hpp, строка 34 · function

```
bool boost::geometry::detail::is_simple::simplicity_failure_policy::apply(Data const &)
```

AST · строки 34–37

```
36 Возвращает apply<Failure>()
```

<a id="sym-1651124"></a>

## boost::geometry::detail::is_simple::simplicity_failure_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/failure_policy.hpp, строка 40 · function

```
bool boost::geometry::detail::is_simple::simplicity_failure_policy::apply(Data1 const &,Data2 const &)
```

AST · строки 40–43

```
42 Возвращает apply<Failure>()
```

<a id="sym-1651125"></a>

## boost::geometry::resolve_strategy::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 41 · function

```
bool boost::geometry::resolve_strategy::is_simple::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 41–45

```
44 Возвращает dispatch::is_simple<Geometry>::apply(geometry, strategy)
```

<a id="sym-1651126"></a>

## boost::geometry::resolve_strategy::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 52 · function

```
bool boost::geometry::resolve_strategy::is_simple::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 52–60

```
55 Объявляет — using strategies::relate::services::strategy_converter;
56 Возвращает dispatch::is_simple < Geometry >::apply(geometry, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1651127"></a>

## boost::geometry::resolve_strategy::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 67 · function

```
bool boost::geometry::resolve_strategy::is_simple::apply(Geometry const & geometry,default_strategy)
```

AST · строки 67–77

```
71 Операция — typedef typename strategies::relate::services::default_strategy < Geometry, Geometry >::type strategy_type;
76 Возвращает dispatch::is_simple<Geometry>::apply(geometry, strategy_type())
```

<a id="sym-1651128"></a>

## boost::geometry::resolve_variant::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 89 · function

```
bool boost::geometry::resolve_variant::is_simple::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 89–94

```
91 Вызывает concepts::check<Geometry const>()
93 Возвращает resolve_strategy::is_simple<Strategy>::apply(geometry, strategy)
```

<a id="sym-1651129"></a>

## boost::geometry::resolve_variant::is_simple::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 105 · function

```
boost::geometry::resolve_variant::is_simple::visitor::visitor(Strategy const & strategy)
```

AST · строки 105–107

```
106 Инициализирует — : m_strategy(strategy)
107 Пустое тело функции.
```

<a id="sym-1651130"></a>

## boost::geometry::resolve_variant::is_simple::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 110 · function

```
bool boost::geometry::resolve_variant::is_simple::visitor::operator ()(Geometry const & geometry) const
```

AST · строки 110–113

```
112 Возвращает is_simple<Geometry>::apply(geometry, m_strategy)
```

<a id="sym-1651131"></a>

## boost::geometry::resolve_variant::is_simple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 118 · function

```
bool boost::geometry::resolve_variant::is_simple::apply(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & geometry,Strategy const & strategy)
```

AST · строки 118–122

```
121 Возвращает boost::apply_visitor(visitor<Strategy>(strategy), geometry)
```

<a id="sym-1651132"></a>

## boost::geometry::is_simple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 141 · function

```
bool boost::geometry::is_simple(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 141–144

```
143 Возвращает resolve_variant::is_simple<Geometry>::apply(geometry, strategy)
```

<a id="sym-1651133"></a>

## boost::geometry::is_simple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/interface.hpp, строка 157 · function

```
bool boost::geometry::is_simple(Geometry const & geometry)
```

AST · строки 157–160

```
159 Возвращает resolve_variant::is_simple<Geometry>::apply(geometry, default_strategy())
```

<a id="sym-1651134"></a>

## boost::geometry::detail::is_simple::check_segment_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 68 · function

```
bool boost::geometry::detail::is_simple::check_segment_indices(Turn const & turn,signed_size_type last_index)
```

AST · строки 68–76

```
71 Возвращает (turn.operations[0].seg_id.segment_index == 0 && turn.operations[1].seg_id.segment_index == last_index) || (turn.operations[1].seg_id.segment_index == 0 && turn.operations[0].seg_id.segment_index == last_index)
```

<a id="sym-1651135"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::is_acceptable_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 93 · function

```
boost::geometry::detail::is_simple::is_acceptable_turn::is_acceptable_turn(Linestring const & linestring,Strategy const & strategy)
```

AST · строки 93–97

```
94 Инициализирует — : m_linestring(linestring) , m_is_closed(geometry::detail::equals::equals_point_point( range::front(linestring), range::back(linestring), strategy))
97 Пустое тело функции.
```

<a id="sym-1651136"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 100 · function

```
bool boost::geometry::detail::is_simple::is_acceptable_turn::apply(Turn const & turn) const
```

AST · строки 100–107

```
102 Вызывает BOOST_GEOMETRY_ASSERT(boost::size(m_linestring) > 1)
103 Возвращает m_is_closed && turn.method == overlay::method_none && check_segment_indices(turn, boost::size(m_linestring) - 2) && turn.operations[0].fraction.is_zero()
```

<a id="sym-1651137"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::is_boundary_point_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 119 · function

```
bool boost::geometry::detail::is_simple::is_acceptable_turn::is_boundary_point_of(Point const & point,Linestring const & linestring) const
```

AST · строки 119–126

```
121 Вызывает BOOST_GEOMETRY_ASSERT(boost::size(linestring) > 1)
122 Объявляет — using geometry::detail::equals::equals_point_point;
123 Возвращает ! equals_point_point(range::front(linestring), range::back(linestring), m_strategy) && (equals_point_point(point, range::front(linestring), m_strategy) || equals_point_point(point, range::back(linestring), m_strategy))
```

<a id="sym-1651138"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::is_closing_point_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 129 · function

```
bool boost::geometry::detail::is_simple::is_acceptable_turn::is_closing_point_of(Turn const & turn,Linestring const & linestring) const
```

AST · строки 129–137

```
131 Вызывает BOOST_GEOMETRY_ASSERT(boost::size(linestring) > 1)
132 Объявляет — using geometry::detail::equals::equals_point_point;
133 Возвращает turn.method == overlay::method_none && check_segment_indices(turn, boost::size(linestring) - 2) && equals_point_point(range::front(linestring), range::back(linestring), m_strategy) && turn.operations[0].fraction.is_zero()
```

<a id="sym-1651139"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::have_same_boundary_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 140 · function

```
bool boost::geometry::detail::is_simple::is_acceptable_turn::have_same_boundary_points(Linestring1 const & ls1,Linestring2 const & ls2) const
```

AST · строки 140–147

```
142 Объявляет — using geometry::detail::equals::equals_point_point;
143 Возвращает equals_point_point(range::front(ls1), range::front(ls2), m_strategy) ? equals_point_point(range::back(ls1), range::back(ls2), m_strategy) : (equals_point_point(range::front(ls1), range::back(ls2), m_strategy) && equals_point_point(range::back(ls1), range::front(ls2), m_strategy))
```

<a id="sym-1651140"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::is_acceptable_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 150 · function

```
boost::geometry::detail::is_simple::is_acceptable_turn::is_acceptable_turn(MultiLinestring const & multilinestring,Strategy const & strategy)
```

AST · строки 150–153

```
151 Инициализирует — : m_multilinestring(multilinestring) , m_strategy(strategy)
153 Пустое тело функции.
```

<a id="sym-1651141"></a>

## boost::geometry::detail::is_simple::is_acceptable_turn::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 156 · function

```
bool boost::geometry::detail::is_simple::is_acceptable_turn::apply(Turn const & turn) const
```

AST · строки 156–179

```
158 Операция — typedef typename boost::range_value<MultiLinestring>::type linestring_type;
160 Объявляет — linestring_type const& ls1 = range::at(m_multilinestring, turn.operations[0].seg_id.multi_index);
163 Объявляет — linestring_type const& ls2 = range::at(m_multilinestring, turn.operations[1].seg_id.multi_index);
166 Если (turn.operations[0].seg_id.multi_index == turn.operations[1].seg_id.multi_index)
169   Возвращает is_closing_point_of(turn, ls1)
172 Возвращает is_boundary_point_of(turn.point, ls1) && is_boundary_point_of(turn.point, ls2) && ( boost::size(ls1) != 2 || boost::size(ls2) != 2 || ! have_same_boundary_points(ls1, ls2) )
```

<a id="sym-1651142"></a>

## boost::geometry::detail::is_simple::has_self_intersections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 188 · function

```
bool boost::geometry::detail::is_simple::has_self_intersections(Linear const & linear,Strategy const & strategy)
```

AST · строки 188–223

```
190 Операция — using point_type = point_type_t<Linear>;
191 Операция — using turn_info = detail::overlay::turn_info<point_type>;
192 Операция — using turn_policy = detail::overlay::get_turn_info < detail::disjoint::assign_disjoint_policy >;
196 Операция — using is_acceptable_turn_type = is_acceptable_turn < Linear, Strategy >;
202 Объявляет — std::deque<turn_info> turns;
204 Объявляет — is_acceptable_turn_type predicate(linear, strategy);
205 Объявляет — detail::overlay::predicate_based_interrupt_policy < is_acceptable_turn_type > interrupt_policy(predicate);
211 Вызывает detail::self_get_turn_points::get_turns < false, turn_policy >::apply(linear, strategy, turns, interrupt_policy, 0, true)
219 Вызывает detail::is_valid::debug_print_turns(turns.begin(), turns.end())
220 Вызывает debug_print_boundary_points(linear)
222 Возвращает interrupt_policy.has_intersections
```

<a id="sym-1651143"></a>

## boost::geometry::detail::is_simple::is_simple_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 230 · function

```
bool boost::geometry::detail::is_simple::is_simple_linestring::apply(Linestring const & linestring,Strategy const & strategy)
```

AST · строки 230–237

```
233 Объявляет — simplicity_failure_policy policy;
234 Возвращает ! boost::empty(linestring) && ! detail::is_valid::has_duplicates<Linestring>::apply(linestring, policy, strategy) && ! detail::is_valid::has_spikes<Linestring>::apply(linestring, policy, strategy)
```

<a id="sym-1651144"></a>

## boost::geometry::detail::is_simple::is_simple_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 244 · function

```
bool boost::geometry::detail::is_simple::is_simple_linestring::apply(Linestring const & linestring,Strategy const & strategy)
```

AST · строки 244–249

```
247 Возвращает is_simple_linestring<Linestring, false>::apply(linestring, strategy) && ! has_self_intersections(linestring, strategy)
```

<a id="sym-1651145"></a>

## boost::geometry::detail::is_simple::is_simple_multilinestring::not_simple::not_simple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 260 · function

```
boost::geometry::detail::is_simple::is_simple_multilinestring::not_simple::not_simple(Strategy const & strategy)
```

AST · строки 260–262

```
261 Инициализирует — : m_strategy(strategy)
262 Пустое тело функции.
```

<a id="sym-1651146"></a>

## boost::geometry::detail::is_simple::is_simple_multilinestring::not_simple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 265 · function

```
bool boost::geometry::detail::is_simple::is_simple_multilinestring::not_simple::operator ()(Linestring const & linestring) const
```

AST · строки 265–272

```
267 Возвращает ! detail::is_simple::is_simple_linestring < Linestring, false // do not compute self-intersections >::apply(linestring, m_strategy)
```

<a id="sym-1651147"></a>

## boost::geometry::detail::is_simple::is_simple_multilinestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/linear.hpp, строка 279 · function

```
bool boost::geometry::detail::is_simple::is_simple_multilinestring::apply(MultiLinestring const & multilinestring,Strategy const & strategy)
```

AST · строки 279–297

```
287 Операция — using not_simple = not_simple<Strategy>;
289 Если (std::any_of(boost::begin(multilinestring), boost::end(multilinestring), not_simple(strategy)))
293   Возвращает false
296 Возвращает ! has_self_intersections(multilinestring, strategy)
```

<a id="sym-1651148"></a>

## boost::geometry::detail::is_simple::is_simple_multipoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_simple/multipoint.hpp, строка 46 · function

```
bool boost::geometry::detail::is_simple::is_simple_multipoint::apply(MultiPoint const & multipoint,Strategy const & strategy)
```

AST · строки 46–65

```
48 Операция — typedef geometry::less < point_type_t<MultiPoint>, -1, Strategy > less_type;
55 Если (boost::empty(multipoint))
57   Возвращает true
60 Объявляет — MultiPoint mp(multipoint);
61 Вызывает std::sort(boost::begin(mp), boost::end(mp), less_type())
63 Объявляет — simplicity_failure_policy policy;
64 Возвращает ! detail::is_valid::has_duplicates<MultiPoint>::apply(mp, policy, strategy)
```

<a id="sym-1651149"></a>

## boost::geometry::detail::is_valid::has_valid_corners::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/box.hpp, строка 39 · function

```
bool boost::geometry::detail::is_valid::has_valid_corners::apply(Box const & box,VisitPolicy & visitor)
```

AST · строки 39–54

```
41 Если (math::equals(geometry::get<geometry::min_corner, I-1>(box), geometry::get<geometry::max_corner, I-1>(box)))
44   Возвращает visitor.template apply<failure_wrong_topological_dimension>()
47 Иначе
47   Если (geometry::get<geometry::min_corner, I-1>(box) > geometry::get<geometry::max_corner, I-1>(box))
51     Возвращает visitor.template apply<failure_wrong_corner_order>()
53 Возвращает has_valid_corners<Box, I-1>::apply(box, visitor)
```

<a id="sym-1651150"></a>

## boost::geometry::detail::is_valid::has_valid_corners::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/box.hpp, строка 62 · function

```
bool boost::geometry::detail::is_valid::has_valid_corners::apply(Box const &,VisitPolicy & visitor)
```

AST · строки 62–67

```
64 Вызывает boost::ignore_unused(visitor)
66 Возвращает visitor.template apply<no_failure>()
```

<a id="sym-1651151"></a>

## boost::geometry::detail::is_valid::is_valid_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/box.hpp, строка 75 · function

```
bool boost::geometry::detail::is_valid::is_valid_box::apply(Box const & box,VisitPolicy & visitor,Strategy const &)
```

AST · строки 75–81

```
77 Возвращает ! has_invalid_coordinate<Box>::apply(box, visitor) && has_valid_corners<Box, dimension<Box>::value>::apply(box, visitor)
```

<a id="sym-1651152"></a>

## boost::geometry::detail::is_valid::complement_graph_vertex::complement_graph_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 40 · function

```
boost::geometry::detail::is_valid::complement_graph_vertex::complement_graph_vertex(std::size_t id)
```

AST · строки 40–43

```
41 Инициализирует — : m_id(id) , m_turn_point(NULL)
43 Пустое тело функции.
```

<a id="sym-1651153"></a>

## boost::geometry::detail::is_valid::complement_graph_vertex::complement_graph_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 45 · function

```
boost::geometry::detail::is_valid::complement_graph_vertex::complement_graph_vertex(TurnPoint const * turn_point,std::size_t expected_id)
```

AST · строки 45–49

```
47 Инициализирует — : m_id(expected_id) , m_turn_point(turn_point)
49 Пустое тело функции.
```

<a id="sym-1651154"></a>

## boost::geometry::detail::is_valid::complement_graph_vertex::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 51 · function

```
std::size_t boost::geometry::detail::is_valid::complement_graph_vertex::id() const
```

AST · строки 51–51

```
51 Возвращает m_id
```

<a id="sym-1651155"></a>

## boost::geometry::detail::is_valid::complement_graph_vertex::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 53 · function

```
bool boost::geometry::detail::is_valid::complement_graph_vertex::operator <(complement_graph_vertex const & other) const
```

AST · строки 53–67

```
55 Если ( m_turn_point != NULL && other.m_turn_point != NULL )
57   Возвращает geometry::less < TurnPoint, -1, Strategy >()(*m_turn_point, *other.m_turn_point)
62 Если ( m_turn_point == NULL && other.m_turn_point == NULL )
64   Возвращает m_id < other.m_id
66 Возвращает m_turn_point == NULL
```

<a id="sym-1651156"></a>

## boost::geometry::detail::is_valid::complement_graph::vertex_handle_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 94 · function

```
bool boost::geometry::detail::is_valid::complement_graph::vertex_handle_less::operator ()(vertex_handle v1,vertex_handle v2) const
```

AST · строки 94–97

```
96 Возвращает v1->id() < v2->id()
```

<a id="sym-1651157"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::has_cycles_dfs_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 105 · function

```
boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::has_cycles_dfs_data(std::size_t num_nodes)
```

AST · строки 105–108

```
106 Инициализирует — : m_visited(num_nodes, false) , m_parent_id(num_nodes, -1)
108 Пустое тело функции.
```

<a id="sym-1651158"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::parent_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 110 · function

```
signed_size_type boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::parent_id(vertex_handle v) const
```

AST · строки 110–113

```
112 Возвращает m_parent_id[v->id()]
```

<a id="sym-1651159"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::set_parent_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 115 · function

```
void boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::set_parent_id(vertex_handle v,signed_size_type id)
```

AST · строки 115–118

```
117 Записывает в m_parent_id[v->id()] значение id
```

<a id="sym-1651160"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::visited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 120 · function

```
bool boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::visited(vertex_handle v) const
```

AST · строки 120–123

```
122 Возвращает m_visited[v->id()]
```

<a id="sym-1651161"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::set_visited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 125 · function

```
void boost::geometry::detail::is_valid::complement_graph::has_cycles_dfs_data::set_visited(vertex_handle v,bool value)
```

AST · строки 125–128

```
127 Записывает в m_visited[v->id()] значение value
```

<a id="sym-1651162"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 135 · function

```
bool boost::geometry::detail::is_valid::complement_graph::has_cycles(vertex_handle start_vertex,has_cycles_dfs_data & data) const
```

AST · строки 135–166

```
138 Объявляет — std::stack<vertex_handle> stack;
139 Вызывает stack.push(start_vertex)
141 Цикл с условием — while ( !stack.empty() )
143   Объявляет — vertex_handle v = stack.top();
144   Вызывает stack.pop()
146   Вызывает data.set_visited(v, true)
147   Цикл — for (typename neighbor_container::const_iterator nit = m_neighbors[v->id()].begin(); nit != m_neighbors[v->id()].end(); ++nit)
151     Если ( static_cast<signed_size_type>((*nit)->id()) != data.parent_id(v) )
153       Если ( data.visited(*nit) )
155         Возвращает true
157       Иначе
159         Вызывает data.set_parent_id(*nit, static_cast<signed_size_type>(v->id()))
160         Вызывает stack.push(*nit)
165 Возвращает false
```

<a id="sym-1651163"></a>

## boost::geometry::detail::is_valid::complement_graph::complement_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 170 · function

```
boost::geometry::detail::is_valid::complement_graph::complement_graph(std::size_t num_rings)
```

AST · строки 170–175

```
171 Инициализирует — : m_num_rings(num_rings) , m_num_turns(0) , m_vertices() , m_neighbors(num_rings)
175 Пустое тело функции.
```

<a id="sym-1651164"></a>

## boost::geometry::detail::is_valid::complement_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 179 · function

```
vertex_handle boost::geometry::detail::is_valid::complement_graph::add_vertex(signed_size_type id)
```

AST · строки 179–182

```
181 Возвращает m_vertices.insert(vertex(static_cast<std::size_t>(id))).first
```

<a id="sym-1651165"></a>

## boost::geometry::detail::is_valid::complement_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 185 · function

```
vertex_handle boost::geometry::detail::is_valid::complement_graph::add_vertex(TurnPoint const & turn_point)
```

AST · строки 185–199

```
187 Объявляет — std::pair<vertex_handle, bool> res = m_vertices.insert(vertex(boost::addressof(turn_point), m_num_rings + m_num_turns) );
192 Если ( res.second )
195   Вызывает m_neighbors.push_back(neighbor_container())
196   Операция — ++m_num_turns
198 Возвращает res.first
```

<a id="sym-1651166"></a>

## boost::geometry::detail::is_valid::complement_graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 201 · function

```
void boost::geometry::detail::is_valid::complement_graph::add_edge(vertex_handle v1,vertex_handle v2)
```

AST · строки 201–207

```
203 Вызывает BOOST_GEOMETRY_ASSERT( v1 != m_vertices.end() )
204 Вызывает BOOST_GEOMETRY_ASSERT( v2 != m_vertices.end() )
205 Вызывает m_neighbors[v1->id()].insert(v2)
206 Вызывает m_neighbors[v2->id()].insert(v1)
```

<a id="sym-1651167"></a>

## boost::geometry::detail::is_valid::complement_graph::has_cycles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/complement_graph.hpp, строка 209 · function

```
bool boost::geometry::detail::is_valid::complement_graph::has_cycles() const
```

AST · строки 209–225

```
213 Объявляет — has_cycles_dfs_data data(m_num_rings + m_num_turns);
216 Цикл — for (vertex_handle it = m_vertices.begin(); it != m_vertices.end(); ++it)
219   Если ( !data.visited(it) && has_cycles(it, data) )
221     Возвращает true
224 Возвращает false
```

<a id="sym-1651168"></a>

## boost::geometry::detail::is_valid::debug_print_complement_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/debug_complement_graph.hpp, строка 31 · function

```
void boost::geometry::detail::is_valid::debug_print_complement_graph(OutputStream & os,complement_graph<TurnPoint,Strategy> const & graph)
```

AST · строки 31–60

```
34 Операция — typedef typename complement_graph<TurnPoint, Strategy>::vertex_handle vertex_handle;
36 Операция — os << "num rings: " << graph.m_num_rings << std::endl
37 Операция — os << "vertex ids: {"
38 Цикл — for (vertex_handle it = graph.m_vertices.begin(); it != graph.m_vertices.end(); ++it)
41   Операция — os << " " << it->id()
43 Операция — os << " }" << std::endl
45 Цикл — for (vertex_handle it = graph.m_vertices.begin(); it != graph.m_vertices.end(); ++it)
48   Операция — os << "neighbors of " << it->id() << ": {"
49   Цикл — for (typename complement_graph < TurnPoint, Strategy >::neighbor_container::const_iterator nit = graph.m_neighbors[it->id()].begin(); nit != graph.m_neighbors[it->id()].end(); ++nit)
56     Операция — os << " " << (*nit)->id()
58   Операция — os << "}" << std::endl
```

<a id="sym-1651169"></a>

## boost::geometry::detail::is_valid::debug_print_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/debug_print_turns.hpp, строка 29 · function

```
void boost::geometry::detail::is_valid::debug_print_turn(Turn const & turn)
```

AST · строки 29–52

```
31 Операция — std::cout << " [" << geometry::method_char(turn.method) << "," << geometry::operation_char(turn.operations[0].operation) << "/" << geometry::operation_char(turn.operations[1].operation) << " {" << turn.operations[0].seg_id.multi_index << ", " << turn.operations[1].seg_id.multi_index << "} {" << turn.operations[0].seg_id.ring_index << ", " << turn.operations[1].seg_id.ring_index << "} {" << turn.operations[0].seg_id.segment_index << ", " << turn.operations[1].seg_id.segment_index << "} " << geometry::dsv(turn.point) << "]"
```

<a id="sym-1651170"></a>

## boost::geometry::detail::is_valid::debug_print_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/debug_print_turns.hpp, строка 55 · function

```
void boost::geometry::detail::is_valid::debug_print_turns(TurnIterator first,TurnIterator beyond)
```

AST · строки 55–63

```
57 Операция — std::cout << "turns:"
58 Цикл — for (TurnIterator tit = first; tit != beyond; ++tit)
60   Вызывает debug_print_turn(*tit)
62 Операция — std::cout << std::endl << std::endl
```

<a id="sym-1651171"></a>

## boost::geometry::detail::is_valid::debug_validity_phase::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/debug_validity_phase.hpp, строка 30 · function

```
void boost::geometry::detail::is_valid::debug_validity_phase::apply(int)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1651172"></a>

## boost::geometry::detail::is_valid::debug_validity_phase::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/debug_validity_phase.hpp, строка 39 · function

```
void boost::geometry::detail::is_valid::debug_validity_phase::apply(int phase)
```

AST · строки 39–60

```
41 Выбор ветви — switch (phase)
43   Ветка 1
44     Операция — std::cout << "checking exterior ring..." << std::endl
45     Выходит из ближайшего цикла или switch — break;
46   Ветка 2
47     Операция — std::cout << "checking interior rings..." << std::endl
48     Выходит из ближайшего цикла или switch — break;
49   Ветка 3
50     Операция — std::cout << "computing and analyzing turns..." << std::endl
51     Выходит из ближайшего цикла или switch — break;
52   Ветка 4
53     Операция — std::cout << "checking if interior rings are inside " << "the exterior ring..." << std::endl
55     Выходит из ближайшего цикла или switch — break;
56   Ветка 5
57     Операция — std::cout << "checking connectivity of interior..." << std::endl
58     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1651173"></a>

## boost::geometry::detail::is_valid::has_duplicates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_duplicates.hpp, строка 40 · function

```
bool boost::geometry::detail::is_valid::has_duplicates::apply(Range const & range,VisitPolicy & visitor,Strategy const &)
```

AST · строки 40–70

```
43 Вызывает boost::ignore_unused(visitor)
45 Объявляет — detail::closed_view<Range const> const view(range);
47 Если ( boost::size(view) < 2 )
49   Возвращает ! visitor.template apply<no_failure>()
52 Объявляет — geometry::equal_to < typename boost::range_value<Range>::type, -1, typename Strategy::cs_tag > equal;
59 Объявляет — auto it = boost::begin(view);
60 Объявляет — auto const end = boost::end(view);
61 Объявляет — auto next = it;
62 Цикл — for (++next; next != end; ++it, ++next)
64   Если ( equal(*it, *next) )
66     Возвращает ! visitor.template apply<failure_duplicate_points>(*it)
69 Возвращает ! visitor.template apply<no_failure>()
```

<a id="sym-1651174"></a>

## boost::geometry::detail::is_valid::always_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_invalid_coordinate.hpp, строка 39 · function

```
bool boost::geometry::detail::is_valid::always_valid::apply(Geometry const &,VisitPolicy & visitor)
```

AST · строки 39–42

```
41 Возвращает ! visitor.template apply<no_failure>()
```

<a id="sym-1651175"></a>

## boost::geometry::detail::is_valid::point_has_invalid_coordinate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_invalid_coordinate.hpp, строка 48 · function

```
bool boost::geometry::detail::is_valid::point_has_invalid_coordinate::apply(Point const & point,VisitPolicy & visitor)
```

AST · строки 48–58

```
50 Вызывает boost::ignore_unused(visitor)
52 Возвращает geometry::has_non_finite_coordinate(point) ? (! visitor.template apply<failure_invalid_coordinate>()) : (! visitor.template apply<no_failure>())
```

<a id="sym-1651176"></a>

## boost::geometry::detail::is_valid::point_has_invalid_coordinate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_invalid_coordinate.hpp, строка 61 · function

```
bool boost::geometry::detail::is_valid::point_has_invalid_coordinate::apply(Point const & point)
```

Возвращает результат geometry::has_non_finite_coordinate с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает geometry::has_non_finite_coordinate(point)
```

<a id="sym-1651177"></a>

## boost::geometry::detail::is_valid::indexed_has_invalid_coordinate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_invalid_coordinate.hpp, строка 70 · function

```
bool boost::geometry::detail::is_valid::indexed_has_invalid_coordinate::apply(Geometry const & geometry,VisitPolicy & visitor)
```

AST · строки 70–77

```
72 Объявляет — geometry::detail::indexed_point_view<Geometry const, 0> p0(geometry);
73 Объявляет — geometry::detail::indexed_point_view<Geometry const, 1> p1(geometry);
75 Возвращает point_has_invalid_coordinate::apply(p0, visitor) || point_has_invalid_coordinate::apply(p1, visitor)
```

<a id="sym-1651178"></a>

## boost::geometry::detail::is_valid::range_has_invalid_coordinate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_invalid_coordinate.hpp, строка 84 · function

```
bool boost::geometry::detail::is_valid::range_has_invalid_coordinate::apply(Geometry const & geometry,VisitPolicy & visitor)
```

AST · строки 84–102

```
86 Вызывает boost::ignore_unused(visitor)
88 Объявляет — auto const points_end = geometry::points_end(geometry);
89 Объявляет — bool const has_valid_coordinates = std::none_of ( geometry::points_begin(geometry), points_end, []( auto const& point ){ return point_has_invalid_coordinate::apply(point); } );
97 Возвращает has_valid_coordinates ? (! visitor.template apply<no_failure>()) : (! visitor.template apply<failure_invalid_coordinate>())
```

<a id="sym-1651179"></a>

## boost::geometry::detail::is_valid::range_has_invalid_coordinate::apply::__anon59811fe90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_invalid_coordinate.hpp, строка 92 · function

```
boost::geometry::detail::is_valid::range_has_invalid_coordinate::apply::__anon59811fe90102( auto const& point )
```

Лямбда AST · строки 92–94

```
92 Захват лямбды — []
93 Возвращает point_has_invalid_coordinate::apply(point)
```

<a id="sym-1651180"></a>

## boost::geometry::detail::is_valid::has_spikes::find_different_from_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_spikes.hpp, строка 54 · function

```
Iterator boost::geometry::detail::is_valid::has_spikes::find_different_from_first(Iterator first,Iterator last,Strategy const & strategy)
```

AST · строки 54–67

```
58 Если (first == last)
60   Возвращает last
62 Объявляет — auto const& front = *first;
63 Операция — ++first
64 Возвращает std::find_if(first, last, [&](auto const& pt) { return ! equals::equals_point_point(pt, front, strategy); })
```

<a id="sym-1651181"></a>

## boost::geometry::detail::is_valid::has_spikes::find_different_from_first::__anon350d4b4a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_spikes.hpp, строка 64 · function

```
boost::geometry::detail::is_valid::has_spikes::find_different_from_first::__anon350d4b4a0102(auto const& pt)
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — [&]
65 Возвращает ! equals::equals_point_point(pt, front, strategy)
```

<a id="sym-1651182"></a>

## boost::geometry::detail::is_valid::has_spikes::apply_at_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_spikes.hpp, строка 70 · function

```
bool boost::geometry::detail::is_valid::has_spikes::apply_at_closure(View const & view,VisitPolicy & visitor,Strategy const & strategy,bool is_linear)
```

AST · строки 70–90

```
74 Вызывает boost::ignore_unused(visitor)
76 Объявляет — auto cur = boost::begin(view);
77 Объявляет — auto prev = find_different_from_first(boost::rbegin(view), boost::rend(view), strategy);
81 Объявляет — auto next = find_different_from_first(cur, boost::end(view), strategy);
82 Если (detail::is_spike_or_equal(*next, *cur, *prev, strategy.side()))
84   Возвращает ! visitor.template apply<failure_spikes>(is_linear, *cur)
86 Иначе
88   Возвращает ! visitor.template apply<no_failure>()
```

<a id="sym-1651183"></a>

## boost::geometry::detail::is_valid::has_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_spikes.hpp, строка 94 · function

```
bool boost::geometry::detail::is_valid::has_spikes::apply(Range const & range,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 94–144

```
97 Вызывает boost::ignore_unused(visitor)
99 Объявляет — bool const is_linestring = util::is_linestring<Range>::value;
101 Объявляет — detail::closed_view<Range const> const view(range);
103 Объявляет — auto prev = boost::begin(view);
104 Объявляет — auto const end = boost::end(view);
106 Объявляет — auto cur = find_different_from_first(prev, boost::end(view), strategy);
107 Если (cur == end)
111   Возвращает ! visitor.template apply<no_failure>()
114 Объявляет — auto next = find_different_from_first(cur, boost::end(view), strategy);
115 Если (next == end)
119   Возвращает ! visitor.template apply<no_failure>()
122 Цикл с условием — while (next != end)
128   Если (detail::is_spike_or_equal(*next, *cur, *prev, strategy.side()))
130     Возвращает ! visitor.template apply<failure_spikes>(is_linestring, *cur)
132   Записывает в prev значение cur
133   Записывает в cur значение next
134   Записывает в next значение find_different_from_first(cur, boost::end(view), strategy)
137 Если (equals::equals_point_point(range::front(view), range::back(view), strategy))
140   Возвращает apply_at_closure(view, visitor, strategy, is_linestring)
143 Возвращает ! visitor.template apply<no_failure>()
```

<a id="sym-1651184"></a>

## boost::geometry::detail::is_valid::has_valid_self_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_valid_self_turns.hpp, строка 58 · function

```
bool boost::geometry::detail::is_valid::has_valid_self_turns::apply(Geometry const & geometry,Turns & turns,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 58–86

```
63 Вызывает boost::ignore_unused(visitor)
65 Объявляет — detail::overlay::stateless_predicate_based_interrupt_policy < is_acceptable_turn<Geometry> > interrupt_policy;
71 Вызывает detail::self_get_turn_points::self_turns < false, detail::overlay::assign_null_policy >(geometry, strategy, turns, interrupt_policy, 0, true)
77 Если (interrupt_policy.has_intersections)
79   Вызывает BOOST_GEOMETRY_ASSERT(! boost::empty(turns))
80   Возвращает visitor.template apply<failure_self_intersections>(turns)
82 Иначе
84   Возвращает visitor.template apply<no_failure>()
```

<a id="sym-1651185"></a>

## boost::geometry::detail::is_valid::has_valid_self_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/has_valid_self_turns.hpp, строка 90 · function

```
bool boost::geometry::detail::is_valid::has_valid_self_turns::apply(Geometry const & geometry,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 90–94

```
92 Объявляет — std::vector<turn_type> turns;
93 Возвращает apply(geometry, turns, visitor, strategy)
```

<a id="sym-1651186"></a>

## boost::geometry::resolve_strategy::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 45 · function

```
bool boost::geometry::resolve_strategy::is_valid::apply(Geometry const & geometry,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 45–50

```
49 Возвращает dispatch::is_valid<Geometry>::apply(geometry, visitor, strategy)
```

<a id="sym-1651187"></a>

## boost::geometry::resolve_strategy::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 58 · function

```
bool boost::geometry::resolve_strategy::is_valid::apply(Geometry const & geometry,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 58–68

```
62 Объявляет — using strategies::relate::services::strategy_converter;
63 Возвращает dispatch::is_valid < Geometry >::apply(geometry, visitor, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1651188"></a>

## boost::geometry::resolve_strategy::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 75 · function

```
bool boost::geometry::resolve_strategy::is_valid::apply(Geometry const & geometry,VisitPolicy & visitor,default_strategy)
```

AST · строки 75–87

```
80 Операция — typedef typename strategies::relate::services::default_strategy < Geometry, Geometry >::type strategy_type;
85 Возвращает dispatch::is_valid<Geometry>::apply(geometry, visitor, strategy_type())
```

<a id="sym-1651189"></a>

## boost::geometry::resolve_dynamic::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 99 · function

```
bool boost::geometry::resolve_dynamic::is_valid::apply(Geometry const & geometry,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 99–109

```
103 Вызывает concepts::check<Geometry const>()
105 Возвращает resolve_strategy::is_valid < Strategy >::apply(geometry, visitor, strategy)
```

<a id="sym-1651190"></a>

## boost::geometry::resolve_dynamic::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 116 · function

```
bool boost::geometry::resolve_dynamic::is_valid::apply(Geometry const & geometry,VisitPolicy & policy_visitor,Strategy const & strategy)
```

AST · строки 116–126

```
120 Объявляет — bool result = true;
121 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = is_valid<util::remove_cref_t<decltype(g)>>::apply(g, policy_visitor, strategy); }, geometry)
125 Возвращает result
```

<a id="sym-1651191"></a>

## boost::geometry::resolve_dynamic::is_valid::apply::__anondc6a6fd10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 122 · function

```
boost::geometry::resolve_dynamic::is_valid::apply::__anondc6a6fd10102(auto const& g)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&]
123 Записывает в result значение is_valid<util::remove_cref_t<decltype(g)>>::apply(g, policy_visitor, strategy)
```

<a id="sym-1651192"></a>

## boost::geometry::resolve_dynamic::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 133 · function

```
bool boost::geometry::resolve_dynamic::is_valid::apply(Geometry const & geometry,VisitPolicy & policy_visitor,Strategy const & strategy)
```

AST · строки 133–144

```
137 Объявляет — bool result = true;
138 Вызывает detail::visit_breadth_first([&](auto const& g) { result = is_valid<util::remove_cref_t<decltype(g)>>::apply(g, policy_visitor, strategy); return result; }, geometry)
143 Возвращает result
```

<a id="sym-1651193"></a>

## boost::geometry::resolve_dynamic::is_valid::apply::__anondc6a6fd10202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 139 · function

```
boost::geometry::resolve_dynamic::is_valid::apply::__anondc6a6fd10202(auto const& g)
```

Лямбда AST · строки 139–142

```
138 Захват лямбды — [&]
140 Записывает в result значение is_valid<util::remove_cref_t<decltype(g)>>::apply(g, policy_visitor, strategy)
141 Возвращает result
```

<a id="sym-1651194"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 152 · function

```
bool boost::geometry::is_valid(Geometry const & geometry,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 152–157

```
156 Возвращает resolve_dynamic::is_valid<Geometry>::apply(geometry, visitor, strategy)
```

<a id="sym-1651195"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 177 · function

```
bool boost::geometry::is_valid(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 177–181

```
179 Объявляет — is_valid_default_policy<> visitor;
180 Возвращает resolve_dynamic::is_valid<Geometry>::apply(geometry, visitor, strategy)
```

<a id="sym-1651196"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 197 · function

```
bool boost::geometry::is_valid(Geometry const & geometry)
```

AST · строки 197–200

```
199 Возвращает is_valid(geometry, default_strategy())
```

<a id="sym-1651197"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 222 · function

```
bool boost::geometry::is_valid(Geometry const & geometry,validity_failure_type & failure,Strategy const & strategy)
```

AST · строки 222–228

```
224 Объявляет — failure_type_policy<> visitor;
225 Объявляет — bool result = resolve_dynamic::is_valid<Geometry>::apply(geometry, visitor, strategy);
226 Записывает в failure значение visitor.failure()
227 Возвращает result
```

<a id="sym-1651198"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 247 · function

```
bool boost::geometry::is_valid(Geometry const & geometry,validity_failure_type & failure)
```

AST · строки 247–250

```
249 Возвращает is_valid(geometry, failure, default_strategy())
```

<a id="sym-1651199"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 272 · function

```
bool boost::geometry::is_valid(Geometry const & geometry,std::string & message,Strategy const & strategy)
```

AST · строки 272–279

```
274 Объявляет — std::ostringstream stream;
275 Объявляет — failing_reason_policy<> visitor(stream);
276 Объявляет — bool result = resolve_dynamic::is_valid<Geometry>::apply(geometry, visitor, strategy);
277 Записывает в message значение stream.str()
278 Возвращает result
```

<a id="sym-1651200"></a>

## boost::geometry::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/interface.hpp, строка 298 · function

```
bool boost::geometry::is_valid(Geometry const & geometry,std::string & message)
```

AST · строки 298–301

```
300 Возвращает is_valid(geometry, message, default_strategy())
```

<a id="sym-1651201"></a>

## boost::geometry::detail::is_valid::is_acceptable_turn::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/is_acceptable_turn.hpp, строка 80 · function

```
bool boost::geometry::detail::is_valid::is_acceptable_turn::apply(Turn const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-1651202"></a>

## boost::geometry::detail::is_valid::is_acceptable_turn::check_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/is_acceptable_turn.hpp, строка 91 · function

```
bool boost::geometry::detail::is_valid::is_acceptable_turn::check_turn(Turn const & turn,Method method,Operation operation)
```

AST · строки 91–98

```
95 Возвращает turn.method == method && turn.operations[0].operation == operation && turn.operations[1].operation == operation
```

<a id="sym-1651203"></a>

## boost::geometry::detail::is_valid::is_acceptable_turn::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/is_acceptable_turn.hpp, строка 103 · function

```
bool boost::geometry::detail::is_valid::is_acceptable_turn::apply(Turn const & turn)
```

AST · строки 103–118

```
105 Объявляет — using namespace detail::overlay;
107 Если ( turn.operations[0].seg_id.ring_index == turn.operations[1].seg_id.ring_index )
110   Возвращает false
113 Объявляет — operation_type const op = acceptable_operation<Polygon>::value;
115 Возвращает check_turn(turn, method_touch_interior, op) || check_turn(turn, method_touch, op)
```

<a id="sym-1651204"></a>

## boost::geometry::detail::is_valid::is_acceptable_turn::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/is_acceptable_turn.hpp, строка 131 · function

```
bool boost::geometry::detail::is_valid::is_acceptable_turn::apply(Turn const & turn)
```

AST · строки 131–153

```
133 Объявляет — using namespace detail::overlay;
135 Если ( turn.operations[0].seg_id.multi_index == turn.operations[1].seg_id.multi_index )
138   Возвращает base::apply(turn)
141 Объявляет — operation_type const op = acceptable_operation<MultiPolygon>::value;
142 Если ( base::check_turn(turn, method_touch_interior, op) || base::check_turn(turn, method_touch, op))
145   Возвращает true
150 Возвращает (turn.method == method_touch || turn.method == method_touch_interior) && turn.touch_only
```

<a id="sym-1651205"></a>

## boost::geometry::detail::is_valid::is_valid_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/linear.hpp, строка 50 · function

```
bool boost::geometry::detail::is_valid::is_valid_linestring::apply(Linestring const & linestring,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 50–88

```
56 Если (has_invalid_coordinate<Linestring>::apply(linestring, visitor))
58   Возвращает false
61 Если (boost::size(linestring) < 2)
63   Возвращает visitor.template apply<failure_few_points>()
66 Объявляет — std::size_t num_distinct = detail::num_distinct_consecutive_points < Linestring, 3u, true >::apply(linestring, strategy);
71 Если (num_distinct < 2u)
73   Возвращает visitor.template apply<failure_wrong_topological_dimension>()
77 Если (num_distinct == 2u)
79   Возвращает visitor.template apply<no_failure>()
87 Возвращает ! has_spikes<Linestring>::apply(linestring, visitor, strategy)
```

<a id="sym-1651206"></a>

## boost::geometry::dispatch::is_valid::per_linestring::per_linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/linear.hpp, строка 138 · function

```
boost::geometry::dispatch::is_valid::per_linestring::per_linestring(VisitPolicy & policy,Strategy const & strategy)
```

AST · строки 138–141

```
139 Инициализирует — : m_policy(policy) , m_strategy(strategy)
141 Пустое тело функции.
```

<a id="sym-1651207"></a>

## boost::geometry::dispatch::is_valid::per_linestring::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/linear.hpp, строка 144 · function

```
bool boost::geometry::dispatch::is_valid::per_linestring::operator ()(Linestring const & linestring) const
```

AST · строки 144–150

```
146 Возвращает detail::is_valid::is_valid_linestring < Linestring >::apply(linestring, m_policy, m_strategy)
```

<a id="sym-1651208"></a>

## boost::geometry::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/linear.hpp, строка 158 · function

```
bool boost::geometry::dispatch::is_valid::apply(MultiLinestring const & multilinestring,VisitPolicy & visitor,Strategy const & strategy)
```

AST с фрагментами · строки 158–175

```
162 Фрагмент с неоднозначным синтаксисом — if
162 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (AllowEmptyMultiGeometries)
170 Операция — using per_ls = per_linestring<VisitPolicy, Strategy>;
172 Возвращает std::all_of(boost::begin(multilinestring), boost::end(multilinestring), per_ls(visitor, strategy))
```

<a id="sym-1651209"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::are_polygon_interiors_disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 86 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::are_polygon_interiors_disjoint(PolygonIterator polygons_first,PolygonIterator polygons_beyond,TurnIterator turns_first,TurnIterator turns_beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST с фрагментами · строки 86–139

```
93 Вызывает boost::ignore_unused(visitor)
96 Объявляет — std::set<signed_size_type> multi_indices;
97 Цикл — for (TurnIterator tit = turns_first; tit != turns_beyond; ++tit)
99   Если (! tit->touch_only)
101     Вызывает multi_indices.insert(tit->operations[0].seg_id.multi_index)
102     Вызывает multi_indices.insert(tit->operations[1].seg_id.multi_index)
106 Операция — using box_type = geometry::model::box<point_type_t<MultiPolygon>>;
107 Операция — using item_type = typename base::template partition_item<PolygonIterator, box_type>;
110 Объявляет — std::vector<item_type> polygon_iterators;
111 Объявляет — signed_size_type multi_index = 0;
112 Цикл — for (PolygonIterator it = polygons_first; it != polygons_beyond; ++it, ++multi_index)
115   Если (multi_indices.find(multi_index) == multi_indices.end())
117     Вызывает polygon_iterators.push_back(item_type(it))
122 Объявляет — typename base::template item_visitor_type<Strategy> item_visitor(strategy);
124 Фрагмент с неоднозначным синтаксисом — geometry::partition < geometry::model::box<point_type_t<MultiPolygon>> >::apply(polygon_iterators, item_visitor, typename base::template expand_box<Strategy>(strategy), typename base::template overlaps_box<Strategy>(strategy))
129 Операция — ;
131 Если (item_visitor.items_overlap)
133   Возвращает visitor.template apply<failure_intersecting_interiors>()
135 Иначе
137   Возвращает visitor.template apply<no_failure>()
```

<a id="sym-1651210"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::has_multi_index::has_multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 146 · function

```
boost::geometry::detail::is_valid::is_valid_multipolygon::has_multi_index::has_multi_index(signed_size_type multi_index)
```

AST · строки 146–148

```
147 Инициализирует — : m_multi_index(multi_index)
148 Пустое тело функции.
```

<a id="sym-1651211"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::has_multi_index::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 151 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::has_multi_index::operator ()(Turn const & turn) const
```

AST · строки 151–155

```
153 Возвращает turn.operations[0].seg_id.multi_index == m_multi_index && turn.operations[1].seg_id.multi_index == m_multi_index
```

<a id="sym-1651212"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::has_property_per_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 173 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::has_property_per_polygon::apply(PolygonIterator polygons_first,PolygonIterator polygons_beyond,TurnIterator turns_first,TurnIterator turns_beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 173–209

```
180 Объявляет — signed_size_type multi_index = 0;
181 Цикл — for (PolygonIterator it = polygons_first; it != polygons_beyond; ++it, ++multi_index)
184   Объявляет — has_multi_index index_predicate(multi_index);
186   Операция — typedef boost::filter_iterator < has_multi_index, TurnIterator > filtered_turn_iterator;
191   Объявляет — filtered_turn_iterator filtered_turns_first(index_predicate, turns_first, turns_beyond);
195   Объявляет — filtered_turn_iterator filtered_turns_beyond(index_predicate, turns_beyond, turns_beyond);
199   Если (! Predicate::apply(*it, filtered_turns_first, filtered_turns_beyond, visitor, strategy))
205     Возвращает false
208 Возвращает true
```

<a id="sym-1651213"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::have_holes_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 221 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::have_holes_inside(PolygonIterator polygons_first,PolygonIterator polygons_beyond,TurnIterator turns_first,TurnIterator turns_beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 221–233

```
228 Возвращает has_property_per_polygon < typename base::has_holes_inside >::apply(polygons_first, polygons_beyond, turns_first, turns_beyond, visitor, strategy)
```

<a id="sym-1651214"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::have_connected_interior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 244 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::have_connected_interior(PolygonIterator polygons_first,PolygonIterator polygons_beyond,TurnIterator turns_first,TurnIterator turns_beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 244–256

```
251 Возвращает has_property_per_polygon < typename base::has_connected_interior >::apply(polygons_first, polygons_beyond, turns_first, turns_beyond, visitor, strategy)
```

<a id="sym-1651215"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::is_invalid_polygon::is_invalid_polygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 262 · function

```
boost::geometry::detail::is_valid::is_valid_multipolygon::is_invalid_polygon::is_invalid_polygon(VisitPolicy & policy,Strategy const & strategy)
```

AST · строки 262–265

```
263 Инициализирует — : m_policy(policy) , m_strategy(strategy)
265 Пустое тело функции.
```

<a id="sym-1651216"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::is_invalid_polygon::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 268 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::is_invalid_polygon::operator ()(Polygon const & polygon) const
```

AST · строки 268–271

```
270 Возвращает ! base::apply(polygon, m_policy, m_strategy)
```

<a id="sym-1651217"></a>

## boost::geometry::detail::is_valid::is_valid_multipolygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/multipolygon.hpp, строка 279 · function

```
bool boost::geometry::detail::is_valid::is_valid_multipolygon::apply(MultiPolygon const & multipolygon,VisitPolicy & visitor,Strategy const & strategy)
```

AST с фрагментами · строки 279–359

```
283 Операция — using debug_phase = debug_validity_phase<MultiPolygon>;
285 Фрагмент с неоднозначным синтаксисом — if
285 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (AllowEmptyMultiGeometries)
294 Вызывает debug_phase::apply(1)
296 Если (std::any_of(boost::begin(multipolygon), boost::end(multipolygon), is_invalid_polygon<VisitPolicy, Strategy>(visitor, strategy)))
299   Возвращает false
303 Вызывает debug_phase::apply(2)
305 Операция — using has_valid_turns = has_valid_self_turns < MultiPolygon, typename Strategy::cs_tag >;
311 Объявляет — std::deque<typename has_valid_turns::turn_type> turns;
312 Объявляет — bool has_invalid_turns = ! has_valid_turns::apply(multipolygon, turns, visitor, strategy);
314 Вызывает debug_print_turns(turns.begin(), turns.end())
316 Если (has_invalid_turns)
318   Возвращает false
324 Вызывает debug_phase::apply(3)
326 Если (! have_holes_inside(boost::begin(multipolygon), boost::end(multipolygon), turns.begin(), turns.end(), visitor, strategy))
333   Возвращает false
338 Вызывает debug_phase::apply(4)
340 Если (! have_connected_interior(boost::begin(multipolygon), boost::end(multipolygon), turns.begin(), turns.end(), visitor, strategy))
347   Возвращает false
352 Вызывает debug_phase::apply(5)
353 Возвращает are_polygon_interiors_disjoint(boost::begin(multipolygon), boost::end(multipolygon), turns.begin(), turns.end(), visitor, strategy)
```

<a id="sym-1651218"></a>

## boost::geometry::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/pointlike.hpp, строка 41 · function

```
bool boost::geometry::dispatch::is_valid::apply(Point const & point,VisitPolicy & visitor,Strategy const &)
```

AST · строки 41–48

```
43 Вызывает boost::ignore_unused(visitor)
44 Возвращает ! detail::is_valid::has_invalid_coordinate < Point >::apply(point, visitor)
```

<a id="sym-1651219"></a>

## boost::geometry::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/pointlike.hpp, строка 61 · function

```
bool boost::geometry::dispatch::is_valid::apply(MultiPoint const & multipoint,VisitPolicy & visitor,Strategy const &)
```

AST с фрагментами · строки 61–82

```
65 Вызывает boost::ignore_unused(multipoint, visitor)
67 Если (! AllowEmptyMultiGeometries)
69   Если (boost::empty(multipoint))
72     Возвращает visitor.template apply<failure_few_points>()
78 Возвращает ! detail::is_valid::has_invalid_coordinate < MultiPoint >::apply(multipoint, visitor)
```

<a id="sym-1651220"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::is_invalid_ring::is_invalid_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 90 · function

```
boost::geometry::detail::is_valid::is_valid_polygon::is_invalid_ring::is_invalid_ring(VisitPolicy & policy,Strategy const & strategy)
```

AST · строки 90–93

```
91 Инициализирует — : m_policy(policy) , m_strategy(strategy)
93 Пустое тело функции.
```

<a id="sym-1651221"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::is_invalid_ring::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 96 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::is_invalid_ring::operator ()(Ring const & ring) const
```

AST · строки 96–102

```
98 Возвращает ! detail::is_valid::is_valid_ring < Ring, false, true >::apply(ring, m_policy, m_strategy)
```

<a id="sym-1651222"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::has_valid_interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 109 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::has_valid_interior_rings(InteriorRings const & interior_rings,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 109–116

```
113 Возвращает std::none_of(boost::begin(interior_rings), boost::end(interior_rings), is_invalid_ring<VisitPolicy, Strategy>(visitor, strategy))
```

<a id="sym-1651223"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::has_valid_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 121 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::has_valid_rings::apply(Polygon const & polygon,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 121–145

```
125 Операция — using debug_phase = debug_validity_phase<Polygon>;
128 Вызывает debug_phase::apply(1)
130 Если (! detail::is_valid::is_valid_ring < ring_type_t<Polygon>, false // do not check self intersections >::apply(exterior_ring(polygon), visitor, strategy))
136   Возвращает false
140 Вызывает debug_phase::apply(2)
142 Возвращает has_valid_interior_rings(geometry::interior_rings(polygon), visitor, strategy)
```

<a id="sym-1651224"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::partition_item::partition_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 153 · function

```
boost::geometry::detail::is_valid::is_valid_polygon::partition_item::partition_item(Iterator it)
```

AST · строки 153–156

```
154 Инициализирует — : m_it(it) , m_is_initialized(false)
156 Пустое тело функции.
```

<a id="sym-1651225"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::partition_item::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 158 · function

```
Iterator boost::geometry::detail::is_valid::is_valid_polygon::partition_item::get() const
```

AST · строки 158–161

```
160 Возвращает m_it
```

<a id="sym-1651226"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::partition_item::get_envelope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 164 · function

```
Box const & boost::geometry::detail::is_valid::is_valid_polygon::partition_item::get_envelope(EnvelopeStrategy const & strategy) const
```

Границы Ctags · строки 164–172

```
166 Если (! m_is_initialized)
168   Записывает в m_box значение geometry::return_envelope<Box>(*m_it, strategy)
169   Записывает в m_is_initialized значение true
171 Возвращает m_box
```

<a id="sym-1651227"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::expand_box::expand_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 184 · function

```
boost::geometry::detail::is_valid::is_valid_polygon::expand_box::expand_box(Strategy const & strategy)
```

AST · строки 184–186

```
185 Инициализирует — : m_strategy(strategy)
186 Пустое тело функции.
```

<a id="sym-1651228"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::expand_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 189 · function

```
void boost::geometry::detail::is_valid::is_valid_polygon::expand_box::apply(Box & total,partition_item<Iterator,Box> const & item) const
```

AST · строки 189–194

```
191 Вызывает geometry::expand(total, item.get_envelope(m_strategy), m_strategy)
```

<a id="sym-1651229"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::overlaps_box::overlaps_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 202 · function

```
boost::geometry::detail::is_valid::is_valid_polygon::overlaps_box::overlaps_box(Strategy const & strategy)
```

AST · строки 202–204

```
203 Инициализирует — : m_strategy(strategy)
204 Пустое тело функции.
```

<a id="sym-1651230"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::overlaps_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 207 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::overlaps_box::apply(Box const & box,partition_item<Iterator,Box> const & item) const
```

AST · строки 207–212

```
209 Возвращает ! geometry::disjoint(item.get_envelope(m_strategy), box, m_strategy)
```

<a id="sym-1651231"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::item_visitor_type::item_visitor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 224 · function

```
boost::geometry::detail::is_valid::is_valid_polygon::item_visitor_type::item_visitor_type(Strategy const & strategy)
```

AST · строки 224–227

```
225 Инициализирует — : items_overlap(false) , m_strategy(strategy)
227 Пустое тело функции.
```

<a id="sym-1651232"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::item_visitor_type::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 230 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::item_visitor_type::apply(partition_item<Iterator,Box> const & item1,partition_item<Iterator,Box> const & item2)
```

AST · строки 230–247

```
233 Операция — typedef util::type_sequence < geometry::de9im::static_mask<'T'>, geometry::de9im::static_mask<'*', 'T'>, geometry::de9im::static_mask<'*', '*', '*', 'T'> > relate_mask_t;
240 Если ( ! items_overlap && geometry::relate(*item1.get(), *item2.get(), relate_mask_t(), m_strategy) )
243   Записывает в items_overlap значение true
244   Возвращает false
246 Возвращает true
```

<a id="sym-1651233"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::are_holes_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 260 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::are_holes_inside(RingIterator rings_first,RingIterator rings_beyond,ExteriorRing const & exterior_ring,TurnIterator turns_first,TurnIterator turns_beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 260–341

```
268 Вызывает boost::ignore_unused(visitor)
272 Объявляет — std::set<signed_size_type> ring_indices;
273 Цикл — for (TurnIterator tit = turns_first; tit != turns_beyond; ++tit)
275   Если (tit->operations[0].seg_id.ring_index == -1)
277     Вызывает BOOST_GEOMETRY_ASSERT(tit->operations[1].seg_id.ring_index != -1)
278     Вызывает ring_indices.insert(tit->operations[1].seg_id.ring_index)
280   Иначе
280     Если (tit->operations[1].seg_id.ring_index == -1)
282       Вызывает BOOST_GEOMETRY_ASSERT(tit->operations[0].seg_id.ring_index != -1)
283       Вызывает ring_indices.insert(tit->operations[0].seg_id.ring_index)
287 Объявляет — signed_size_type ring_index = 0;
288 Цикл — for (RingIterator it = rings_first; it != rings_beyond; ++it, ++ring_index)
293   Если (ring_indices.find(ring_index) == ring_indices.end() && ! geometry::covered_by(range::front(*it), exterior_ring, strategy))
296     Возвращает visitor.template apply<failure_interior_rings_outside>()
301 Цикл — for (TurnIterator tit = turns_first; tit != turns_beyond; ++tit)
303   Вызывает ring_indices.insert(tit->operations[0].seg_id.ring_index)
304   Вызывает ring_indices.insert(tit->operations[1].seg_id.ring_index)
307 Операция — using box_type = geometry::model::box<point_type_t<Polygon>>;
308 Операция — using item_type = partition_item<RingIterator, box_type>;
311 Объявляет — std::vector<item_type> ring_iterators;
312 Записывает в ring_index значение 0
313 Цикл — for (RingIterator it = rings_first; it != rings_beyond; ++it, ++ring_index)
316   Если (ring_indices.find(ring_index) == ring_indices.end())
318     Вызывает ring_iterators.push_back(item_type(it))
324 Объявляет — item_visitor_type<Strategy> item_visitor(strategy);
326 Вызывает geometry::partition < box_type >::apply(ring_iterators, item_visitor, expand_box<Strategy>(strategy), overlaps_box<Strategy>(strategy))
333 Если (item_visitor.items_overlap)
335   Возвращает visitor.template apply<failure_nested_interior_rings>()
337 Иначе
339   Возвращает visitor.template apply<no_failure>()
```

<a id="sym-1651234"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::are_holes_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 351 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::are_holes_inside(InteriorRings const & interior_rings,ExteriorRing const & exterior_ring,TurnIterator first,TurnIterator beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 351–365

```
358 Возвращает are_holes_inside(boost::begin(interior_rings), boost::end(interior_rings), exterior_ring, first, beyond, visitor, strategy)
```

<a id="sym-1651235"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::has_holes_inside::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 370 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::has_holes_inside::apply(Polygon const & polygon,TurnIterator first,TurnIterator beyond,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 370–382

```
376 Возвращает are_holes_inside(geometry::interior_rings(polygon), geometry::exterior_ring(polygon), first, beyond, visitor, strategy)
```

<a id="sym-1651236"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::has_connected_interior::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 391 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::has_connected_interior::apply(Polygon const & polygon,TurnIterator first,TurnIterator beyond,VisitPolicy & visitor,Strategy const &)
```

AST · строки 391–434

```
397 Вызывает boost::ignore_unused(visitor)
399 Операция — typedef typename std::iterator_traits < TurnIterator >::value_type turn_type;
403 Операция — typedef complement_graph < typename turn_type::point_type, Strategy > graph;
409 Объявляет — graph g(geometry::num_interior_rings(polygon) + 1);
410 Цикл — for (TurnIterator tit = first; tit != beyond; ++tit)
412   Объявляет — typename graph::vertex_handle v1 = g.add_vertex ( tit->operations[0].seg_id.ring_index + 1 );
414   Объявляет — typename graph::vertex_handle v2 = g.add_vertex ( tit->operations[1].seg_id.ring_index + 1 );
416   Объявляет — typename graph::vertex_handle vip = g.add_vertex(tit->point);
418   Вызывает g.add_edge(v1, vip)
419   Вызывает g.add_edge(v2, vip)
422 Ветка препроцессора — #ifdef BOOST_GEOMETRY_TEST_DEBUG
423   Вызывает debug_print_complement_graph(std::cout, g)
426 Если (g.has_cycles())
428   Возвращает visitor.template apply<failure_disconnected_interior>()
430 Иначе
432   Возвращает visitor.template apply<no_failure>()
```

<a id="sym-1651237"></a>

## boost::geometry::detail::is_valid::is_valid_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/polygon.hpp, строка 439 · function

```
bool boost::geometry::detail::is_valid::is_valid_polygon::apply(Polygon const & polygon,VisitPolicy & visitor,Strategy const & strategy)
```

AST с фрагментами · строки 439–490

```
443 Если (! has_valid_rings::apply(polygon, visitor, strategy))
445   Возвращает false
448 Если (CheckRingValidityOnly)
450   Возвращает true
452 Иначе
455   Операция — using debug_phase = debug_validity_phase<Polygon>;
456   Вызывает debug_phase::apply(3)
458   Операция — using has_valid_turns = has_valid_self_turns<Polygon, typename Strategy::cs_tag>;
460   Объявляет — std::deque<typename has_valid_turns::turn_type> turns;
461   Объявляет — bool has_invalid_turns = ! has_valid_turns::apply(polygon, turns, visitor, strategy);
463   Вызывает debug_print_turns(turns.begin(), turns.end())
465   Если (has_invalid_turns)
467     Возвращает false
471   Вызывает debug_phase::apply(4)
473   Если (! has_holes_inside::apply(polygon, turns.begin(), turns.end(), visitor, strategy))
478     Возвращает false
482   Вызывает debug_phase::apply(5)
484   Возвращает has_connected_interior::apply(polygon, turns.begin(), turns.end(), visitor, strategy)
```

<a id="sym-1651238"></a>

## boost::geometry::detail::is_valid::is_topologically_closed::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/ring.hpp, строка 66 · function

```
bool boost::geometry::detail::is_valid::is_topologically_closed::apply(Ring const &,VisitPolicy & visitor,Strategy const &)
```

AST · строки 66–71

```
68 Вызывает boost::ignore_unused(visitor)
70 Возвращает visitor.template apply<no_failure>()
```

<a id="sym-1651239"></a>

## boost::geometry::detail::is_valid::is_topologically_closed::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/ring.hpp, строка 78 · function

```
bool boost::geometry::detail::is_valid::is_topologically_closed::apply(Ring const & ring,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 78–91

```
80 Вызывает boost::ignore_unused(visitor)
82 Объявляет — using geometry::detail::equals::equals_point_point;
83 Если (equals_point_point(range::front(ring), range::back(ring), strategy))
85   Возвращает visitor.template apply<no_failure>()
87 Иначе
89   Возвращает visitor.template apply<failure_not_closed>()
```

<a id="sym-1651240"></a>

## boost::geometry::detail::is_valid::is_properly_oriented::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/ring.hpp, строка 100 · function

```
bool boost::geometry::detail::is_valid::is_properly_oriented::apply(Ring const & ring,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 100–117

```
103 Вызывает boost::ignore_unused(visitor)
106 Объявляет — auto const area = detail::area::ring_area::apply(ring, strategy);
107 Объявляет — decltype(area) const zero = 0;
109 Если (IsInteriorRing ? (area < zero) : (area > zero))
111   Возвращает visitor.template apply<no_failure>()
113 Иначе
115   Возвращает visitor.template apply<failure_wrong_orientation>()
```

<a id="sym-1651241"></a>

## boost::geometry::detail::is_valid::is_valid_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/ring.hpp, строка 131 · function

```
bool boost::geometry::detail::is_valid::is_valid_ring::apply(Ring const & ring,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 131–177

```
148 Если (has_invalid_coordinate<Ring>::apply(ring, visitor))
150   Возвращает false
153 Если (boost::size(ring) < detail::minimum_ring_size<Ring>::value)
155   Возвращает visitor.template apply<failure_few_points>()
158 Объявляет — detail::closed_view<Ring const> const view(ring);
160 Если (detail::num_distinct_consecutive_points < decltype(view), 4u, true >::apply(view, strategy) < 4u)
166   Возвращает visitor.template apply<failure_wrong_topological_dimension>()
170 Возвращает is_topologically_closed<Ring>::apply(ring, visitor, strategy) && ! has_duplicates<Ring>::apply(ring, visitor, strategy) && ! has_spikes<Ring>::apply(ring, visitor, strategy) && (! CheckSelfIntersections || has_valid_self_turns<Ring, typename Strategy::cs_tag>::apply(ring, visitor, strategy)) && is_properly_oriented<Ring, IsInteriorRing>::apply(ring, visitor, strategy)
```

<a id="sym-1651242"></a>

## boost::geometry::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/is_valid/segment.hpp, строка 48 · function

```
bool boost::geometry::dispatch::is_valid::apply(Segment const & segment,VisitPolicy & visitor,Strategy const & strategy)
```

AST · строки 48–72

```
50 Вызывает boost::ignore_unused(visitor)
52 Объявляет — point_type_t<Segment> p[2];
53 Вызывает detail::assign_point_from_index<0>(segment, p[0])
54 Вызывает detail::assign_point_from_index<1>(segment, p[1])
56 Если (detail::is_valid::has_invalid_coordinate < Segment >::apply(segment, visitor))
61   Возвращает false
63 Иначе
63   Если (! detail::equals::equals_point_point(p[0], p[1], strategy))
65     Возвращает visitor.template apply<no_failure>()
67   Иначе
69     Возвращает visitor.template apply<failure_wrong_topological_dimension>()
```

<a id="sym-1651243"></a>

## boost::geometry::detail::make::make_infinite_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/make/make.hpp, строка 24 · function

```
model::infinite_line<Type> boost::geometry::detail::make::make_infinite_line(Coordinate1 const & x1,Coordinate1 const & y1,Coordinate2 const & x2,Coordinate2 const & y2)
```

AST · строки 24–32

```
27 Объявляет — model::infinite_line<Type> result;
28 Записывает в result.a значение y1 - y2
29 Записывает в result.b значение x2 - x1
30 Записывает в result.c значение -result.a * x1 - result.b * y1
31 Возвращает result
```

<a id="sym-1651244"></a>

## boost::geometry::detail::make::make_infinite_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/make/make.hpp, строка 36 · function

```
model::infinite_line<Type> boost::geometry::detail::make::make_infinite_line(PointA const & a,PointB const & b)
```

AST · строки 36–40

```
38 Возвращает make_infinite_line<Type>(geometry::get<0>(a), geometry::get<1>(a), geometry::get<0>(b), geometry::get<1>(b))
```

<a id="sym-1651245"></a>

## boost::geometry::detail::make::make_infinite_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/make/make.hpp, строка 44 · function

```
model::infinite_line<Type> boost::geometry::detail::make::make_infinite_line(Segment const & segment)
```

AST · строки 44–50

```
46 Возвращает make_infinite_line<Type>(geometry::get<0, 0>(segment), geometry::get<0, 1>(segment), geometry::get<1, 0>(segment), geometry::get<1, 1>(segment))
```

<a id="sym-1651246"></a>

## boost::geometry::detail::make::make_perpendicular_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/make/make.hpp, строка 54 · function

```
model::infinite_line<Type> boost::geometry::detail::make::make_perpendicular_line(PointA const & a,PointB const & b,PointC const & c)
```

AST · строки 54–65

```
57 Объявляет — model::infinite_line<Type> const line = make_infinite_line<Type>(a, b);
58 Объявляет — model::infinite_line<Type> result;
59 Записывает в result.a значение line.b
60 Записывает в result.b значение -line.a
63 Записывает в result.c значение -result.a * geometry::get<0>(c) - result.b * geometry::get<1>(c)
64 Возвращает result
```

<a id="sym-1651247"></a>

## boost::geometry::detail::max_interval_gap::sweep_event::sweep_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 52 · function

```
boost::geometry::detail::max_interval_gap::sweep_event::sweep_event(Interval const & interval,bool start_event=true)
```

AST · строки 52–55

```
53 Инициализирует — : m_interval(std::cref(interval)) , m_start_event(start_event)
55 Пустое тело функции.
```

<a id="sym-1651248"></a>

## boost::geometry::detail::max_interval_gap::sweep_event::is_start_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 57 · function

```
bool boost::geometry::detail::max_interval_gap::sweep_event::is_start_event() const
```

AST · строки 57–60

```
59 Возвращает m_start_event
```

<a id="sym-1651249"></a>

## boost::geometry::detail::max_interval_gap::sweep_event::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 62 · function

```
interval_type const & boost::geometry::detail::max_interval_gap::sweep_event::interval() const
```

Границы Ctags · строки 62–65

```
64 Возвращает m_interval
```

<a id="sym-1651250"></a>

## boost::geometry::detail::max_interval_gap::sweep_event::time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 67 · function

```
time_type boost::geometry::detail::max_interval_gap::sweep_event::time() const
```

AST · строки 67–72

```
69 Возвращает (m_start_event) ? interval().template get<0>() : interval().template get<1>()
```

<a id="sym-1651251"></a>

## boost::geometry::detail::max_interval_gap::sweep_event::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 74 · function

```
bool boost::geometry::detail::max_interval_gap::sweep_event::operator <(sweep_event const & other) const
```

AST · строки 74–82

```
76 Если (! math::equals(time(), other.time()))
78   Возвращает time() < other.time()
81 Возвращает is_start_event() && ! other.is_start_event()
```

<a id="sym-1651252"></a>

## boost::geometry::detail::max_interval_gap::event_greater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 92 · function

```
bool boost::geometry::detail::max_interval_gap::event_greater::operator ()(Event const & event1,Event const & event2) const
```

Результат определяет оператор < для левого операнда event2 и правого операнда event1.

AST · строки 92–95

```
94 Возвращает event2 < event1
```

<a id="sym-1651253"></a>

## boost::geometry::detail::max_interval_gap::initialization_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 102 · function

```
void boost::geometry::detail::max_interval_gap::initialization_visitor::apply(Range const & range,PriorityQueue & queue,EventVisitor &)
```

AST · строки 102–112

```
106 Вызывает BOOST_GEOMETRY_ASSERT(queue.empty())
110 Объявляет — PriorityQueue pq(boost::begin(range), boost::end(range));
111 Вызывает std::swap(pq, queue)
```

<a id="sym-1651254"></a>

## boost::geometry::detail::max_interval_gap::event_visitor::event_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 123 · function

```
boost::geometry::detail::max_interval_gap::event_visitor::event_visitor()
```

AST · строки 123–127

```
124 Инициализирует — : m_overlap_count(0) , m_max_gap_left(0) , m_max_gap_right(0)
127 Пустое тело функции.
```

<a id="sym-1651255"></a>

## boost::geometry::detail::max_interval_gap::event_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 130 · function

```
void boost::geometry::detail::max_interval_gap::event_visitor::apply(Event const & event,PriorityQueue & queue)
```

AST · строки 130–155

```
132 Если (event.is_start_event())
134   Операция — ++m_overlap_count
135   Вызывает queue.push(Event(event.interval(), false))
137 Иначе
139   Операция — --m_overlap_count
140   Если (m_overlap_count == 0 && ! queue.empty())
143     Вызывает BOOST_GEOMETRY_ASSERT(queue.top().is_start_event())
145     Объявляет — event_time_type next_event_time = queue.top().interval().template get<0>();
147     Объявляет — difference_type gap = next_event_time - event.time();
148     Если (gap > max_gap())
150       Записывает в m_max_gap_left значение event.time()
151       Записывает в m_max_gap_right значение next_event_time
```

<a id="sym-1651256"></a>

## boost::geometry::detail::max_interval_gap::event_visitor::max_gap_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 157 · function

```
event_time_type const & boost::geometry::detail::max_interval_gap::event_visitor::max_gap_left() const
```

Границы Ctags · строки 157–160

```
159 Возвращает m_max_gap_left
```

<a id="sym-1651257"></a>

## boost::geometry::detail::max_interval_gap::event_visitor::max_gap_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 162 · function

```
event_time_type const & boost::geometry::detail::max_interval_gap::event_visitor::max_gap_right() const
```

Границы Ctags · строки 162–165

```
164 Возвращает m_max_gap_right
```

<a id="sym-1651258"></a>

## boost::geometry::detail::max_interval_gap::event_visitor::max_gap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 167 · function

```
difference_type boost::geometry::detail::max_interval_gap::event_visitor::max_gap() const
```

AST · строки 167–170

```
169 Возвращает m_max_gap_right - m_max_gap_left
```

<a id="sym-1651259"></a>

## boost::geometry::maximum_gap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 218 · function

```
boost::range_value<RangeOfIntervals>::type::difference_type boost::geometry::maximum_gap(RangeOfIntervals const & range_of_intervals,T & max_gap_left,T & max_gap_right)
```

AST · строки 218–245

```
221 Операция — typedef typename boost::range_value<RangeOfIntervals>::type interval_type;
222 Операция — typedef detail::max_interval_gap::sweep_event<interval_type> event_type;
225 Объявляет — std::priority_queue < event_type, std::vector<event_type>, detail::max_interval_gap::event_greater<event_type> > queue;
233 Объявляет — detail::max_interval_gap::initialization_visitor init_visitor;
234 Объявляет — detail::max_interval_gap::event_visitor<event_type> sweep_visitor;
237 Вызывает geometry::sweep(range_of_intervals, queue, init_visitor, sweep_visitor)
242 Записывает в max_gap_left значение sweep_visitor.max_gap_left()
243 Записывает в max_gap_right значение sweep_visitor.max_gap_right()
244 Возвращает sweep_visitor.max_gap()
```

<a id="sym-1651260"></a>

## boost::geometry::maximum_gap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/max_interval_gap.hpp, строка 249 · function

```
boost::range_value<RangeOfIntervals>::type::difference_type boost::geometry::maximum_gap(RangeOfIntervals const & range_of_intervals)
```

AST · строки 249–256

```
251 Операция — typedef typename boost::range_value<RangeOfIntervals>::type interval_type;
253 Объявляет — typename interval_type::value_type left, right;
255 Возвращает maximum_gap(range_of_intervals, left, right)
```

<a id="sym-1651261"></a>

## boost::geometry::detail::multi_modify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/multi_modify.hpp, строка 39 · function

```
void boost::geometry::detail::multi_modify::apply(MultiGeometry & multi)
```

AST · строки 39–46

```
41 Объявляет — auto const end = boost::end(multi);
42 Цикл — for (auto it = boost::begin(multi); it != end; ++it)
44   Вызывает Policy::apply(*it)
```

<a id="sym-1651262"></a>

## boost::geometry::detail::multi_modify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/multi_modify.hpp, строка 49 · function

```
void boost::geometry::detail::multi_modify::apply(MultiGeometry & multi,Strategy const & strategy)
```

AST · строки 49–56

```
51 Объявляет — auto const end = boost::end(multi);
52 Цикл — for (auto it = boost::begin(multi); it != end; ++it)
54   Вызывает Policy::apply(*it, strategy)
```

<a id="sym-1651263"></a>

## boost::geometry::detail::multi_modify_with_predicate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/multi_modify_with_predicate.hpp, строка 37 · function

```
void boost::geometry::detail::multi_modify_with_predicate::apply(MultiGeometry & multi,Predicate const & predicate)
```

AST · строки 37–43

```
39 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
41   Вызывает Policy::apply(*it, predicate)
```

<a id="sym-1651264"></a>

## boost::geometry::detail::multi_sum::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/multi_sum.hpp, строка 34 · function

```
ReturnType boost::geometry::detail::multi_sum::apply(MultiGeometry const & multi,Strategy const & strategy)
```

AST · строки 34–42

```
36 Объявляет — ReturnType sum = ReturnType();
37 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
39   Обновляет sum операцией += с Policy::apply(*it, strategy)
41 Возвращает sum
```

<a id="sym-1651265"></a>

## boost::geometry::detail::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/normalize.hpp, строка 29 · function

```
void boost::geometry::detail::normalize(GeometryIn const & geometry_in,GeometryOut & geometry_out,Strategy const &)
```

Передаёт управление Strategy::apply с аргументами geometry_in, geometry_out. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Strategy::apply(geometry_in, geometry_out)
```

<a id="sym-1651266"></a>

## boost::geometry::detail::return_normalized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/normalize.hpp, строка 35 · function

```
GeometryOut boost::geometry::detail::return_normalized(GeometryIn const & geometry_in,Strategy const & strategy)
```

AST · строки 35–40

```
37 Объявляет — GeometryOut geometry_out;
38 Вызывает detail::normalize(geometry_in, geometry_out, strategy)
39 Возвращает geometry_out
```

<a id="sym-1651267"></a>

## boost::geometry::detail::not_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/not.hpp, строка 45 · function

```
bool boost::geometry::detail::not_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 45–49

```
48 Возвращает ! Policy::apply(geometry1, geometry2)
```

<a id="sym-1651268"></a>

## boost::geometry::detail::not_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/not.hpp, строка 52 · function

```
bool boost::geometry::detail::not_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 52–57

```
56 Возвращает ! Policy::apply(geometry1, geometry2, strategy)
```

<a id="sym-1651269"></a>

## boost::geometry::detail::num_distinct_consecutive_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/num_distinct_consecutive_points.hpp, строка 52 · function

```
std::size_t boost::geometry::detail::num_distinct_consecutive_points::apply(Range const & range,Strategy const & strategy)
```

AST · строки 52–75

```
54 Объявляет — std::size_t const size = boost::size(range);
56 Если ( size < 2u )
58   Возвращает (size < MaximumNumber) ? size : MaximumNumber
61 Объявляет — auto current = boost::begin(range);
62 Объявляет — auto const end = boost::end(range);
63 Объявляет — std::size_t counter(0);
64 Тело цикла — do
66   Операция — ++counter
67   Объявляет — auto next = std::find_if(current, end, [&](auto const& pt) { return ! equals::equals_point_point(pt, *current, strategy); });
70   Записывает в current значение next
64 Условие продолжения — ( current != end && counter <= MaximumNumber )
74 Возвращает counter
```

<a id="sym-1651270"></a>

## boost::geometry::detail::num_distinct_consecutive_points::apply::__anon8995eafa0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/num_distinct_consecutive_points.hpp, строка 67 · function

```
boost::geometry::detail::num_distinct_consecutive_points::apply::__anon8995eafa0102(auto const& pt)
```

Лямбда AST · строки 67–69

```
67 Захват лямбды — [&]
68 Возвращает ! equals::equals_point_point(pt, *current, strategy)
```

<a id="sym-1651271"></a>

## boost::geometry::detail::num_distinct_consecutive_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/num_distinct_consecutive_points.hpp, строка 83 · function

```
std::size_t boost::geometry::detail::num_distinct_consecutive_points::apply(Range const & range,Strategy const &)
```

AST · строки 83–87

```
85 Объявляет — std::size_t const size = boost::size(range);
86 Возвращает (size < MaximumNumber) ? size : MaximumNumber
```

<a id="sym-1651272"></a>

## boost::geometry::detail::overlaps::box_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/implementation.hpp, строка 57 · function

```
void boost::geometry::detail::overlaps::box_box_loop::apply(Box1 const & b1,Box2 const & b2,bool & overlaps,bool & one_in_two,bool & two_in_one)
```

AST · строки 57–106

```
60 Вызывает assert_dimension_equal<Box1, Box2>()
62 Операция — using coordinate_type1 = coordinate_type_t<Box1>;
63 Операция — using coordinate_type2 = coordinate_type_t<Box2>;
65 Объявляет — coordinate_type1 const& min1 = get<min_corner, Dimension>(b1);
66 Объявляет — coordinate_type1 const& max1 = get<max_corner, Dimension>(b1);
67 Объявляет — coordinate_type2 const& min2 = get<min_corner, Dimension>(b2);
68 Объявляет — coordinate_type2 const& max2 = get<max_corner, Dimension>(b2);
77 Если (max1 <= min2 || min1 >= max2)
79   Записывает в overlaps значение false
80   Завершает вызов без значения
90 Если (min1 < min2 || max1 > max2)
92   Записывает в one_in_two значение false
96 Если (min2 < min1 || max2 > max1)
98   Записывает в two_in_one значение false
101 Вызывает box_box_loop < Dimension + 1, DimensionCount >::apply(b1, b2, overlaps, one_in_two, two_in_one)
```

<a id="sym-1651273"></a>

## boost::geometry::detail::overlaps::box_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/implementation.hpp, строка 116 · function

```
void boost::geometry::detail::overlaps::box_box_loop::apply(Box1 const &,Box2 const &,bool &,bool &,bool &)
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-1651274"></a>

## boost::geometry::detail::overlaps::box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/implementation.hpp, строка 124 · function

```
bool boost::geometry::detail::overlaps::box_box::apply(Box1 const & b1,Box2 const & b2,Strategy const &)
```

AST · строки 124–141

```
126 Объявляет — bool overlaps = true;
127 Объявляет — bool within1 = true;
128 Объявляет — bool within2 = true;
129 Вызывает box_box_loop < 0, dimension<Box1>::type::value >::apply(b1, b2, overlaps, within1, within2)
140 Возвращает overlaps && ! within1 && ! within2
```

<a id="sym-1651275"></a>

## boost::geometry::dispatch::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/implementation.hpp, строка 162 · function

```
bool boost::geometry::dispatch::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 162–191

```
165 Объявляет — int dimension1 = detail::gc_topological_dimension(geometry1);
166 Объявляет — int dimension2 = detail::gc_topological_dimension(geometry2);
168 Если (dimension1 >= 0 && dimension2 >= 0)
170   Если (dimension1 == 1 && dimension2 == 1)
172     Возвращает detail::relate::relate_impl < detail::de9im::static_mask_overlaps_d1_1_d2_1_type, Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
179   Иначе
179     Если (dimension1 == dimension2)
181       Возвращает detail::relate::relate_impl < detail::de9im::static_mask_overlaps_d1_eq_d2_type, Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
190 Возвращает false
```

<a id="sym-1651276"></a>

## boost::geometry::dispatch::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/implementation.hpp, строка 198 · function

```
bool boost::geometry::dispatch::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 198–206

```
201 Операция — using gc1_view_t = detail::geometry_collection_view<Geometry1>;
202 Возвращает overlaps < gc1_view_t, Geometry2 >::apply(gc1_view_t(geometry1), geometry2, strategy)
```

<a id="sym-1651277"></a>

## boost::geometry::dispatch::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/implementation.hpp, строка 213 · function

```
bool boost::geometry::dispatch::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 213–221

```
216 Операция — using gc2_view_t = detail::geometry_collection_view<Geometry2>;
217 Возвращает overlaps < Geometry1, gc2_view_t >::apply(geometry1, gc2_view_t(geometry2), strategy)
```

<a id="sym-1651278"></a>

## boost::geometry::resolve_strategy::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 77 · function

```
bool boost::geometry::resolve_strategy::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 77–85

```
81 Возвращает dispatch::overlaps < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1651279"></a>

## boost::geometry::resolve_strategy::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 92 · function

```
bool boost::geometry::resolve_strategy::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 92–102

```
96 Объявляет — using strategies::relate::services::strategy_converter;
97 Возвращает dispatch::overlaps < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1651280"></a>

## boost::geometry::resolve_strategy::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 109 · function

```
bool boost::geometry::resolve_strategy::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,default_strategy)
```

AST · строки 109–122

```
113 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
118 Возвращает dispatch::overlaps < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy_type())
```

<a id="sym-1651281"></a>

## boost::geometry::resolve_dynamic::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 140 · function

```
bool boost::geometry::resolve_dynamic::overlaps::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 140–148

```
144 Возвращает resolve_strategy::overlaps < Strategy >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1651282"></a>

## boost::geometry::resolve_dynamic::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 156 · function

```
bool boost::geometry::resolve_dynamic::overlaps::apply(DynamicGeometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 156–169

```
160 Объявляет — bool result = false;
161 Вызывает traits::visit<DynamicGeometry1>::apply([&](auto const& g1) { result = resolve_strategy::overlaps < Strategy >::apply(g1, geometry2, strategy); }, geometry1)
168 Возвращает result
```

<a id="sym-1651283"></a>

## boost::geometry::resolve_dynamic::overlaps::apply::__anon5756d5320102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 162 · function

```
boost::geometry::resolve_dynamic::overlaps::apply::__anon5756d5320102(auto const& g1)
```

Лямбда AST · строки 162–167

```
161 Захват лямбды — [&]
163 Записывает в result значение resolve_strategy::overlaps < Strategy >::apply(g1, geometry2, strategy)
```

<a id="sym-1651284"></a>

## boost::geometry::resolve_dynamic::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 177 · function

```
bool boost::geometry::resolve_dynamic::overlaps::apply(Geometry1 const & geometry1,DynamicGeometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 177–190

```
181 Объявляет — bool result = false;
182 Вызывает traits::visit<DynamicGeometry2>::apply([&](auto const& g2) { result = resolve_strategy::overlaps < Strategy >::apply(geometry1, g2, strategy); }, geometry2)
189 Возвращает result
```

<a id="sym-1651285"></a>

## boost::geometry::resolve_dynamic::overlaps::apply::__anon5756d5320202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 183 · function

```
boost::geometry::resolve_dynamic::overlaps::apply::__anon5756d5320202(auto const& g2)
```

Лямбда AST · строки 183–188

```
182 Захват лямбды — [&]
184 Записывает в result значение resolve_strategy::overlaps < Strategy >::apply(geometry1, g2, strategy)
```

<a id="sym-1651286"></a>

## boost::geometry::resolve_dynamic::overlaps::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 198 · function

```
bool boost::geometry::resolve_dynamic::overlaps::apply(DynamicGeometry1 const & geometry1,DynamicGeometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 198–211

```
202 Объявляет — bool result = false;
203 Вызывает traits::visit<DynamicGeometry1, DynamicGeometry2>::apply([&](auto const& g1, auto const& g2) { result = resolve_strategy::overlaps < Strategy >::apply(g1, g2, strategy); }, geometry1, geometry2)
210 Возвращает result
```

<a id="sym-1651287"></a>

## boost::geometry::resolve_dynamic::overlaps::apply::__anon5756d5320302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 204 · function

```
boost::geometry::resolve_dynamic::overlaps::apply::__anon5756d5320302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 204–209

```
203 Захват лямбды — [&]
205 Записывает в result значение resolve_strategy::overlaps < Strategy >::apply(g1, g2, strategy)
```

<a id="sym-1651288"></a>

## boost::geometry::overlaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 233 · function

```
bool boost::geometry::overlaps(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 233–244

```
237 Вызывает concepts::check<Geometry1 const>()
238 Вызывает concepts::check<Geometry2 const>()
240 Возвращает resolve_dynamic::overlaps < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1651289"></a>

## boost::geometry::overlaps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlaps/interface.hpp, строка 263 · function

```
bool boost::geometry::overlaps(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 263–272

```
265 Вызывает concepts::check<Geometry1 const>()
266 Вызывает concepts::check<Geometry2 const>()
268 Возвращает resolve_dynamic::overlaps < Geometry1, Geometry2 >::apply(geometry1, geometry2, default_strategy())
```

<a id="sym-1651290"></a>

## boost::geometry::detail::overlay::convert_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/add_rings.hpp, строка 45 · function

```
void boost::geometry::detail::overlay::convert_and_add(GeometryOut & result,Geometry1 const & geometry1,Geometry2 const & geometry2,RingCollection const & collection,ring_identifier id,bool reversed,bool append)
```

AST · строки 45–73

```
51 Операция — using tag1 = geometry::tag_t<Geometry1>;
52 Операция — using tag2 = geometry::tag_t<Geometry2>;
53 Операция — using tag_out = geometry::tag_t<GeometryOut>;
55 Если (id.source_index == 0)
57   Вызывает convert_ring<tag_out>::apply(result, get_ring<tag1>::apply(id, geometry1), append, reversed)
61 Иначе
61   Если (id.source_index == 1)
63     Вызывает convert_ring<tag_out>::apply(result, get_ring<tag2>::apply(id, geometry2), append, reversed)
67   Иначе
67     Если (id.source_index == 2)
69       Вызывает convert_ring<tag_out>::apply(result, get_ring<void>::apply(id, collection), append, reversed)
```

<a id="sym-1651291"></a>

## boost::geometry::detail::overlay::add_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/add_rings.hpp, строка 92 · function

```
OutputIterator boost::geometry::detail::overlay::add_rings(SelectionMap const & map,Geometry1 const & geometry1,Geometry2 const & geometry2,RingCollection const & collection,OutputIterator out,Strategy const & strategy,add_rings_error_handling error_handling=add_rings_ignore_unordered)
```

AST · строки 92–156

```
99 Объявляет — std::size_t const min_num_points = core_detail::closure::minimum_ring_size < geometry::closure < typename boost::range_value < RingCollection const >::type >::value >::value;
111 Перебор — for (auto const& pair : map)
113   Если (! pair.second.discarded && pair.second.parent.source_index == -1)
116     Объявляет — GeometryOut result;
117     Вызывает convert_and_add(result, geometry1, geometry2, collection, pair.first, pair.second.reversed, false)
121     Перебор — for (auto const& child : pair.second.children)
123       Объявляет — auto mit = map.find(child);
124       Если (mit != map.end() && ! mit->second.discarded)
126         Вызывает convert_and_add(result, geometry1, geometry2, collection, child, mit->second.reversed, true)
134     Если (geometry::num_points(result) >= min_num_points)
136       Операция — using area_type = typename geometry::area_result<GeometryOut, Strategy>::type;
137       Объявляет — area_type const area = geometry::area(result, strategy);
138       Объявляет — area_type const zero = 0;
140       Если (! math::equals(area, zero))
142         Если (error_handling == add_rings_add_unordered || area > zero)
145           Записывает в *out++ значение result
147         Иначе
147           Если (error_handling == add_rings_throw_if_reversed)
149             Вызывает BOOST_THROW_EXCEPTION(invalid_output_exception())
155 Возвращает out
```

<a id="sym-1651292"></a>

## boost::geometry::detail::overlay::add_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/add_rings.hpp, строка 168 · function

```
OutputIterator boost::geometry::detail::overlay::add_rings(SelectionMap const & map,Geometry const & geometry,RingCollection const & collection,OutputIterator out,Strategy const & strategy)
```

AST · строки 168–176

```
174 Объявляет — Geometry empty;
175 Возвращает add_rings<GeometryOut>(map, geometry, empty, collection, out, strategy)
```

<a id="sym-1651293"></a>

## boost::geometry::detail::overlay::append_with_duplicates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_duplicates.hpp, строка 33 · function

```
void boost::geometry::detail::overlay::append_with_duplicates(Range & range,Point const & point)
```

AST · строки 33–41

```
35 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_INTERSECTION
36   Операция — std::cout << "  add: (" << geometry::get<0>(point) << ", " << geometry::get<1>(point) << ")" << std::endl
40 Вызывает geometry::append(range, point)
```

<a id="sym-1651294"></a>

## boost::geometry::detail::overlay::append_no_duplicates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_duplicates.hpp, строка 44 · function

```
void boost::geometry::detail::overlay::append_no_duplicates(Range & range,Point const & point,Strategy const & strategy)
```

AST · строки 44–59

```
47 Если ( boost::empty(range) || ! geometry::detail::equals::equals_point_point(geometry::range::back(range), point, strategy) )
52   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_INTERSECTION
53     Операция — std::cout << "  add: (" << geometry::get<0>(point) << ", " << geometry::get<1>(point) << ")" << std::endl
57   Вызывает geometry::append(range, point)
```

<a id="sym-1651295"></a>

## boost::geometry::detail::overlay::points_equal_or_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_dups_or_spikes.hpp, строка 47 · function

```
bool boost::geometry::detail::overlay::points_equal_or_close(Point1 const & point1,Point2 const & point2,Strategy const & strategy)
```

AST · строки 47–56

```
51 Если (detail::equals::equals_point_point(point1, point2, strategy))
53   Возвращает true
55 Возвращает false
```

<a id="sym-1651296"></a>

## boost::geometry::detail::overlay::append_no_dups_or_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_dups_or_spikes.hpp, строка 60 · function

```
void boost::geometry::detail::overlay::append_no_dups_or_spikes(Range & range,Point const & point,Strategy const & strategy)
```

AST · строки 60–104

```
63 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_INTERSECTION
64   Операция — std::cout << "  add: (" << geometry::get<0>(point) << ", " << geometry::get<1>(point) << ")" << std::endl
71 Если ( boost::size(range) == 1 && points_equal_or_close(*(boost::begin(range)), point, strategy) )
74   Завершает вызов без значения
77 Объявляет — auto append = [](auto& r, auto const& p) { using point_t = typename boost::range_value<Range>::type; point_t rp; geometry::detail::conversion::convert_point_to_point(p, rp); traits::push_back<Range>::apply(r, std::move(rp)); };
85 Вызывает append(range, point)
93 Цикл с условием — while(boost::size(range) >= 3 && point_is_spike_or_equal(point, *(boost::end(range) - 3), *(boost::end(range) - 2), strategy.side() // TODO: Pass strategy? ))
101   Вызывает traits::resize<Range>::apply(range, boost::size(range) - 2)
102   Вызывает append(range, point)
```

<a id="sym-1651297"></a>

## boost::geometry::detail::overlay::append_no_dups_or_spikes::__anon74a664340102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_dups_or_spikes.hpp, строка 78 · function

```
boost::geometry::detail::overlay::append_no_dups_or_spikes::__anon74a664340102(auto& r, auto const& p)
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — []
79 Операция — using point_t = typename boost::range_value<Range>::type;
80 Объявляет — point_t rp;
81 Вызывает geometry::detail::conversion::convert_point_to_point(p, rp)
82 Вызывает traits::push_back<Range>::apply(r, std::move(rp))
```

<a id="sym-1651298"></a>

## boost::geometry::detail::overlay::append_no_collinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_dups_or_spikes.hpp, строка 107 · function

```
void boost::geometry::detail::overlay::append_no_collinear(Range & range,Point const & point,Strategy const & strategy)
```

AST · строки 107–141

```
116 Если ( boost::size(range) == 1 && points_equal_or_close(*(boost::begin(range)), point, strategy) )
120   Завершает вызов без значения
123 Вызывает traits::push_back<Range>::apply(range, point)
130 Цикл с условием — while(boost::size(range) >= 3 && point_is_collinear(point, *(boost::end(range) - 3), *(boost::end(range) - 2), strategy.side() // TODO: Pass strategy? ))
138   Вызывает traits::resize<Range>::apply(range, boost::size(range) - 2)
139   Вызывает traits::push_back<Range>::apply(range, point)
```

<a id="sym-1651299"></a>

## boost::geometry::detail::overlay::remove_spikes_at_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_dups_or_spikes.hpp, строка 145 · function

```
void boost::geometry::detail::overlay::remove_spikes_at_closure(Ring & ring,Strategy const & strategy)
```

AST · строки 145–183

```
148 Объявляет — constexpr std::size_t min_size = core_detail::closure::minimum_ring_size < geometry::closed >::value;
154 Если (boost::size(ring) < min_size)
157   Завершает вызов без значения
160 Объявляет — bool found = false;
161 Тело цикла — do
163   Записывает в found значение false
164   Объявляет — auto const first = boost::begin(ring);
165   Объявляет — auto const second = first + 1;
166   Объявляет — auto const penultimate = boost::end(ring) - 2;
170   Если (point_is_collinear(*second, *penultimate, *first, strategy.side() // TODO: Pass strategy? ))
175     Вызывает range::erase(ring, first)
176     Вызывает range::resize(ring, boost::size(ring) - 1)
178     Вызывает range::push_back(ring, range::front(ring))
180     Записывает в found значение true
161 Условие продолжения — (found && boost::size(ring) >= min_size)
```

<a id="sym-1651300"></a>

## boost::geometry::detail::overlay::fix_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/append_no_dups_or_spikes.hpp, строка 186 · function

```
void boost::geometry::detail::overlay::fix_closure(Ring & ring,Strategy const & strategy)
```

AST с фрагментами · строки 186–200

```
188 Фрагмент с неоднозначным синтаксисом — if BOOST_GEOMETRY_CONSTEXPR (geometry::closure<Ring>::value == geometry::open)
190 Если (! boost::empty(ring) && detail::equals::equals_point_point(range::front(ring), range::back(ring), strategy))
197   Вызывает range::resize(ring, boost::size(ring) - 1)
```

<a id="sym-1651301"></a>

## boost::geometry::detail::overlay::common_approximately_equals_epsilon_multiplier::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/approximately_equals.hpp, строка 30 · function

```
T boost::geometry::detail::overlay::common_approximately_equals_epsilon_multiplier::value()
```

Возвращает результат T с аргументами 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–46

```
45 Возвращает T(100)
```

<a id="sym-1651302"></a>

## boost::geometry::detail::overlay::approximately_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/approximately_equals.hpp, строка 50 · function

```
bool boost::geometry::detail::overlay::approximately_equals(Point1 const & a,Point2 const & b,E const & epsilon_multiplier)
```

AST · строки 50–66

```
53 Операция — using coor_t = typename select_coordinate_type<Point1, Point2>::type;
54 Операция — using calc_t = typename geometry::select_most_precise<coor_t, E>::type;
56 Объявляет — calc_t const& a0 = geometry::get<0>(a);
57 Объявляет — calc_t const& b0 = geometry::get<0>(b);
58 Объявляет — calc_t const& a1 = geometry::get<1>(a);
59 Объявляет — calc_t const& b1 = geometry::get<1>(b);
61 Объявляет — math::detail::equals_factor_policy<calc_t> policy(a0, b0, a1, b1);
62 Вызывает policy.multiply_epsilon(epsilon_multiplier)
64 Возвращает math::detail::equals_by_policy(a0, b0, policy) && math::detail::equals_by_policy(a1, b1, policy)
```

<a id="sym-1651303"></a>

## boost::geometry::detail::overlay::within_selected_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 53 · function

```
bool boost::geometry::detail::overlay::within_selected_input(Item const & item2,InnerGeometry const & inner_geometry,ring_identifier const & outer_id,Geometry1 const & geometry1,Geometry2 const & geometry2,RingCollection const & collection,Strategy const & strategy)
```

AST · строки 53–80

```
60 Операция — using tag1 = geometry::tag_t<Geometry1>;
61 Операция — using tag2 = geometry::tag_t<Geometry2>;
66 Выбор ветви — switch (outer_id.source_index)
69   Ветка 0
70     Возвращает range_in_geometry(item2.point, inner_geometry, get_ring<tag1>::apply(outer_id, geometry1), strategy) >= 0
72   Ветка 1
73     Возвращает range_in_geometry(item2.point, inner_geometry, get_ring<tag2>::apply(outer_id, geometry2), strategy) >= 0
75   Ветка 2
76     Возвращает range_in_geometry(item2.point, inner_geometry, get_ring<void>::apply(outer_id, collection), strategy) >= 0
79 Возвращает false
```

<a id="sym-1651304"></a>

## boost::geometry::detail::overlay::within_selected_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 89 · function

```
bool boost::geometry::detail::overlay::within_selected_input(Item const & item2,ring_identifier const & inner_id,ring_identifier const & outer_id,Geometry1 const & geometry1,Geometry2 const & geometry2,RingCollection const & collection,Strategy const & strategy)
```

AST · строки 89–114

```
95 Операция — using tag1 = geometry::tag_t<Geometry1>;
96 Операция — using tag2 = geometry::tag_t<Geometry2>;
98 Выбор ветви — switch (inner_id.source_index)
100   Ветка 0
101     Возвращает within_selected_input(item2, get_ring<tag1>::apply(inner_id, geometry1), outer_id, geometry1, geometry2, collection, strategy)
104   Ветка 1
105     Возвращает within_selected_input(item2, get_ring<tag2>::apply(inner_id, geometry2), outer_id, geometry1, geometry2, collection, strategy)
108   Ветка 2
109     Возвращает within_selected_input(item2, get_ring<void>::apply(inner_id, collection), outer_id, geometry1, geometry2, collection, strategy)
113 Возвращает false
```

<a id="sym-1651305"></a>

## boost::geometry::detail::overlay::ring_info_helper::ring_info_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 125 · function

```
boost::geometry::detail::overlay::ring_info_helper::ring_info_helper()
```

AST · строки 125–127

```
126 Инициализирует — : real_area(0), abs_area(0)
127 Пустое тело функции.
```

<a id="sym-1651306"></a>

## boost::geometry::detail::overlay::ring_info_helper::ring_info_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 129 · function

```
boost::geometry::detail::overlay::ring_info_helper::ring_info_helper(ring_identifier i,AreaType const & a)
```

AST · строки 129–131

```
130 Инициализирует — : id(i), real_area(a), abs_area(geometry::math::abs(a))
131 Пустое тело функции.
```

<a id="sym-1651307"></a>

## boost::geometry::detail::overlay::ring_info_helper_get_box::ring_info_helper_get_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 138 · function

```
boost::geometry::detail::overlay::ring_info_helper_get_box::ring_info_helper_get_box(Strategy const & strategy)
```

AST · строки 138–140

```
139 Инициализирует — : m_strategy(strategy)
140 Пустое тело функции.
```

<a id="sym-1651308"></a>

## boost::geometry::detail::overlay::ring_info_helper_get_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 143 · function

```
void boost::geometry::detail::overlay::ring_info_helper_get_box::apply(Box & total,InputItem const & item) const
```

AST · строки 143–147

```
145 Вызывает assert_coordinate_type_equal(total, item.envelope)
146 Вызывает geometry::expand(total, item.envelope, m_strategy)
```

<a id="sym-1651309"></a>

## boost::geometry::detail::overlay::ring_info_helper_overlaps_box::ring_info_helper_overlaps_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 155 · function

```
boost::geometry::detail::overlay::ring_info_helper_overlaps_box::ring_info_helper_overlaps_box(Strategy const & strategy)
```

AST · строки 155–157

```
156 Инициализирует — : m_strategy(strategy)
157 Пустое тело функции.
```

<a id="sym-1651310"></a>

## boost::geometry::detail::overlay::ring_info_helper_overlaps_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 160 · function

```
bool boost::geometry::detail::overlay::ring_info_helper_overlaps_box::apply(Box const & box,InputItem const & item) const
```

AST · строки 160–165

```
162 Вызывает assert_coordinate_type_equal(box, item.envelope)
163 Возвращает ! geometry::detail::disjoint::disjoint_box_box( box, item.envelope, m_strategy)
```

<a id="sym-1651311"></a>

## boost::geometry::detail::overlay::assign_visitor::assign_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 190 · function

```
boost::geometry::detail::overlay::assign_visitor::assign_visitor(Geometry1 const & g1,Geometry2 const & g2,Collection const & c,RingMap & map,Strategy const & strategy,bool check)
```

AST · строки 190–198

```
192 Инициализирует — : m_geometry1(g1) , m_geometry2(g2) , m_collection(c) , m_ring_map(map) , m_strategy(strategy) , m_check_for_orientation(check)
198 Пустое тело функции.
```

<a id="sym-1651312"></a>

## boost::geometry::detail::overlay::assign_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 201 · function

```
bool boost::geometry::detail::overlay::assign_visitor::apply(Item const & outer,Item const & inner,bool first=true)
```

AST · строки 201–234

```
203 Если (first && outer.abs_area < inner.abs_area)
206   Вызывает apply(inner, outer, false)
207   Возвращает true
210 Если (m_check_for_orientation || (math::larger(outer.real_area, 0) && math::smaller(inner.real_area, 0)))
214   Объявляет — ring_info_type& inner_in_map = m_ring_map[inner.id];
216   Если (geometry::covered_by(inner_in_map.point, outer.envelope, m_strategy) && within_selected_input(inner_in_map, inner.id, outer.id, m_geometry1, m_geometry2, m_collection, m_strategy) )
224     Если (inner_in_map.parent.source_index == -1 || outer.abs_area < inner_in_map.parent_area)
227       Записывает в inner_in_map.parent значение outer.id
228       Записывает в inner_in_map.parent_area значение outer.abs_area
233 Возвращает true
```

<a id="sym-1651313"></a>

## boost::geometry::detail::overlay::assign_parents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 246 · function

```
void boost::geometry::detail::overlay::assign_parents(Geometry1 const & geometry1,Geometry2 const & geometry2,RingCollection const & collection,RingMap & ring_map,Strategy const & strategy)
```

AST · строки 246–406

```
252 Объявляет — static bool const is_difference = OverlayType == overlay_difference;
253 Объявляет — static bool const is_buffer = OverlayType == overlay_buffer;
254 Объявляет — static bool const is_dissolve = OverlayType == overlay_dissolve;
255 Объявляет — static bool const check_for_orientation = is_buffer || is_dissolve;
257 Операция — using tag1 = geometry::tag_t<Geometry1>;
258 Операция — using tag2 = geometry::tag_t<Geometry2>;
260 Операция — using ring_info_type = typename RingMap::mapped_type;
261 Операция — using point_type = typename ring_info_type::point_type;
262 Операция — using box_type = model::box<point_type>;
263 Операция — using area_result_type = typename geometry::area_result < point_type, Strategy // TODO: point_type is technically incorrect >::type;
269 Объявляет — std::size_t count_total = ring_map.size();
270 Объявляет — std::size_t count_positive = 0;
271 Объявляет — std::size_t index_positive = 0;
275 Операция — using helper = ring_info_helper<point_type, area_result_type>;
276 Объявляет — std::vector<helper> vector(count_total);
278 Перебор — for (auto const& enumerated : util::enumerate(ring_map))
280   Объявляет — auto const& ring_id = enumerated.value.first;
281   Объявляет — auto const& info = enumerated.value.second;
282   Записывает в vector[enumerated.index] значение helper(ring_id, info.get_area())
283   Объявляет — helper& item = vector[enumerated.index];
284   Выбор ветви — switch(ring_id.source_index)
286     Ветка 0
287       Вызывает geometry::envelope(get_ring<tag1>::apply(ring_id, geometry1), item.envelope, strategy)
289       Выходит из ближайшего цикла или switch — break;
290     Ветка 1
291       Вызывает geometry::envelope(get_ring<tag2>::apply(ring_id, geometry2), item.envelope, strategy)
293       Выходит из ближайшего цикла или switch — break;
294     Ветка 2
295       Вызывает geometry::envelope(get_ring<void>::apply(ring_id, collection), item.envelope, strategy)
297       Выходит из ближайшего цикла или switch — break;
301   Вызывает expand_by_epsilon(item.envelope)
303   Если (item.real_area > 0)
305     Операция — count_positive++
306     Записывает в index_positive значение enumerated.index
310 Если (! check_for_orientation)
312   Если (count_positive == count_total)
316     Завершает вызов без значения
319   Если (count_positive == 1 && ! is_difference && ! is_dissolve)
327     Объявляет — ring_identifier id_of_positive = vector[index_positive].id;
328     Объявляет — ring_info_type& outer = ring_map[id_of_positive];
329     Перебор — for (auto const& item : util::enumerate(vector))
331       Если (item.index != index_positive)
333         Объявляет — auto const id = item.value.id;
334         Объявляет — ring_info_type& inner = ring_map[id];
335         Записывает в inner.parent значение id_of_positive
336         Вызывает outer.children.push_back(id)
339     Завершает вызов без значения
343 Объявляет — assign_visitor < Geometry1, Geometry2, RingCollection, RingMap, Strategy > visitor(geometry1, geometry2, collection, ring_map, strategy, check_for_orientation);
350 Вызывает geometry::partition < box_type >::apply(vector, visitor, ring_info_helper_get_box<Strategy>(strategy), ring_info_helper_overlaps_box<Strategy>(strategy))
358 Если (check_for_orientation)
360   Перебор — for (auto& pair : ring_map)
362     Объявляет — ring_info_type& info = pair.second;
363     Если (geometry::math::equals(info.get_area(), 0))
365       Записывает в info.discarded значение true
367     Иначе
367       Если (info.parent.source_index >= 0)
369         Объявляет — ring_info_type const& parent = ring_map[info.parent];
370         Объявляет — bool const pos = math::larger(info.get_area(), 0);
371         Объявляет — bool const parent_pos = math::larger(parent.area, 0);
373         Объявляет — bool const double_neg = is_dissolve && ! pos && ! parent_pos;
375         Если ((pos && parent_pos) || double_neg)
380           Записывает в info.discarded значение true
383         Если (pos || info.discarded)
386           Записывает в info.parent.source_index значение -1
389       Иначе
389         Если (info.parent.source_index < 0 && math::smaller(info.get_area(), 0))
393           Записывает в info.reversed значение true
399 Перебор — for (auto& pair : ring_map)
401   Если (pair.second.parent.source_index >= 0)
403     Вызывает ring_map[pair.second.parent].children.push_back(pair.first)
```

<a id="sym-1651314"></a>

## boost::geometry::detail::overlay::assign_parents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/assign_parents.hpp, строка 418 · function

```
void boost::geometry::detail::overlay::assign_parents(Geometry const & geometry,RingCollection const & collection,RingMap & ring_map,Strategy const & strategy)
```

AST · строки 418–428

```
425 Объявляет — Geometry empty;
426 Вызывает assign_parents<OverlayType>(geometry, empty, collection, ring_map, strategy)
```

<a id="sym-1651315"></a>

## boost::geometry::detail::overlay::clear_visit_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 39 · function

```
void boost::geometry::detail::overlay::clear_visit_info(Turns & turns)
```

AST · строки 39–48

```
41 Перебор — for (auto& turn : turns)
43   Перебор — for (auto& op : turn.operations)
45     Вызывает op.visited.clear()
```

<a id="sym-1651316"></a>

## boost::geometry::detail::overlay::backtrack_state::backtrack_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 54 · function

```
boost::geometry::detail::overlay::backtrack_state::backtrack_state()
```

AST · строки 54–54

```
54 Инициализирует — : m_good(true)
54 Пустое тело функции.
```

<a id="sym-1651317"></a>

## boost::geometry::detail::overlay::backtrack_state::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 55 · function

```
void boost::geometry::detail::overlay::backtrack_state::reset()
```

Выполняет присваивание m_good из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в m_good значение true
```

<a id="sym-1651318"></a>

## boost::geometry::detail::overlay::backtrack_state::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 56 · function

```
bool boost::geometry::detail::overlay::backtrack_state::good() const
```

AST · строки 56–56

```
56 Возвращает m_good
```

<a id="sym-1651319"></a>

## boost::geometry::detail::overlay::traverse_error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 71 · function

```
std::string boost::geometry::detail::overlay::traverse_error_string(traverse_error_type error)
```

AST · строки 71–85

```
73 Выбор ветви — switch (error)
75   Ветка traverse_error_none
75     Возвращает ""
76   Ветка traverse_error_no_next_ip_at_start
76     Возвращает "No next IP at start"
77   Ветка traverse_error_no_next_ip
77     Возвращает "No next IP"
78   Ветка traverse_error_dead_end_at_start
78     Возвращает "Dead end at start"
79   Ветка traverse_error_dead_end
79     Возвращает "Dead end"
80   Ветка traverse_error_visit_again
80     Возвращает "Visit again"
81   Ветка traverse_error_endless_loop
81     Возвращает "Endless loop"
82   Ветка default
82     Возвращает ""
84 Возвращает ""
```

<a id="sym-1651320"></a>

## boost::geometry::detail::overlay::backtrack_check_self_intersections::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 98 · function

```
boost::geometry::detail::overlay::backtrack_check_self_intersections::state::state()
```

AST · строки 98–100

```
99 Инициализирует — : m_checked(true)
100 Пустое тело функции.
```

<a id="sym-1651321"></a>

## boost::geometry::detail::overlay::backtrack_check_self_intersections::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 112 · function

```
void boost::geometry::detail::overlay::backtrack_check_self_intersections::apply(std::size_t size_at_start,Rings & rings,Ring & ring,Turns & turns,typename boost::range_value<Turns>::type const & turn,Operation & operation,traverse_error_type traverse_error,Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy,state_type & state,Visitor & visitor)
```

AST · строки 112–146

```
125 Вызывает visitor.visit_traverse_reject(turns, turn, operation, traverse_error)
127 Записывает в state.m_good значение false
130 Если (! state.m_checked)
132   Записывает в state.m_checked значение true
133   Вызывает has_self_intersections(geometry1, strategy)
134   Вызывает has_self_intersections(geometry2, strategy)
138 Вызывает rings.resize(size_at_start)
139 Вызывает geometry::traits::clear<typename boost::range_value<Rings>::type>::apply(ring)
142 Вызывает operation.visited.set_rejected()
145 Вызывает clear_visit_info(turns)
```

<a id="sym-1651322"></a>

## boost::geometry::detail::overlay::backtrack_debug::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/backtrack_check_si.hpp, строка 161 · function

```
void boost::geometry::detail::overlay::backtrack_debug::apply(std::size_t size_at_start,Rings & rings,typename boost::range_value<Rings>::type & ring,Turns & turns,Operation & operation,std::string const & reason,Geometry1 const & geometry1,Geometry2 const & geometry2,state_type & state)
```

AST · строки 161–196

```
170 Операция — std::cout << " REJECT " << reason << std::endl
172 Записывает в state.m_good значение false
174 Вызывает rings.resize(size_at_start)
175 Вызывает ring.clear()
176 Вызывает operation.visited.set_rejected()
177 Вызывает clear_visit_info(turns)
179 Объявляет — int c = 0;
180 Цикл — for (int i = 0; i < turns.size(); i++)
182   Цикл — for (int j = 0; j < 2; j++)
184     Если (turns[i].operations[j].visited.rejected())
186       Операция — c++
190 Операция — std::cout << "BACKTRACK (" << reason << " )" << " " << c << " of " << turns.size() << " rejected" << std::endl
193 Операция — std::cout << geometry::wkt(geometry1) << std::endl << geometry::wkt(geometry2) << std::endl
```

<a id="sym-1651323"></a>

## boost::geometry::detail::overlay::meta_turn::meta_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/check_enrich.hpp, строка 48 · function

```
boost::geometry::detail::overlay::meta_turn::meta_turn(int i,Turn const & t)
```

AST · строки 48–53

```
49 Инициализирует — : index(i), turn(&t)
51 Записывает в handled[0] значение false
52 Записывает в handled[1] значение false
```

<a id="sym-1651324"></a>

## boost::geometry::detail::overlay::display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/check_enrich.hpp, строка 58 · function

```
void boost::geometry::detail::overlay::display(MetaTurn const & meta_turn,const char * reason="")
```

AST · строки 58–73

```
60 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_ENRICH
61   Операция — std::cout << meta_turn.index << "\tMethods: " << method_char(meta_turn.turn->method) << " operations: " << operation_char(meta_turn.turn->operations[0].operation) << operation_char(meta_turn.turn->operations[1].operation) << " travels to " << meta_turn.turn->operations[0].enriched.travels_to_ip_index << " and " << meta_turn.turn->operations[1].enriched.travels_to_ip_index //<< " -> " << op_index << " " << reason << std::endl
70   Ветка препроцессора — #else
71     Вызывает boost::ignore_unused(meta_turn, reason)
```

<a id="sym-1651325"></a>

## boost::geometry::detail::overlay::check_detailed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/check_enrich.hpp, строка 77 · function

```
void boost::geometry::detail::overlay::check_detailed(MetaTurns & meta_turns,MetaTurn const & meta_turn,int op_index,int cycle,int start,operation_type for_operation,bool & error)
```

AST · строки 77–125

```
81 Вызывает display(meta_turn)
82 Объявляет — int const ip_index = meta_turn.turn->operations[op_index].enriched.travels_to_ip_index;
83 Если (ip_index >= 0)
85   Объявляет — bool found = false;
87   Если (ip_index == start)
89     Вызывает display(meta_turns[ip_index], " FINISH")
90     Завершает вызов без значения
94   Если (! meta_turns[ip_index].handled[op_index] && (meta_turns[ip_index].turn->operations[op_index].operation == operation_continue || meta_turns[ip_index].turn->operations[op_index].operation == for_operation) )
99     Записывает в meta_turns[ip_index].handled[op_index] значение true
100     Вызывает check_detailed(meta_turns, meta_turns[ip_index], op_index, cycle, start, for_operation, error)
101     Записывает в found значение true
104   Если (! found)
106     Объявляет — int const other_index = 1 - op_index;
107     Если (! meta_turns[ip_index].handled[other_index] && meta_turns[ip_index].turn->operations[other_index].operation == for_operation)
110       Записывает в meta_turns[ip_index].handled[other_index] значение true
111       Вызывает check_detailed(meta_turns, meta_turns[ip_index], other_index, cycle, start, for_operation, error)
112       Записывает в found значение true
116   Если (! found)
118     Вызывает display(meta_turns[ip_index], " STOP")
119     Записывает в error значение true
120     Ветка препроцессора — #ifndef BOOST_GEOMETRY_DEBUG_ENRICH
```

<a id="sym-1651326"></a>

## boost::geometry::detail::overlay::check_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/check_enrich.hpp, строка 129 · function

```
bool boost::geometry::detail::overlay::check_graph(TurnPoints const & turn_points,operation_type for_operation)
```

AST · строки 129–164

```
131 Операция — using turn_point_type = typename boost::range_value<TurnPoints>::type;
133 Объявляет — bool error = false;
135 Объявляет — std::vector<meta_turn<turn_point_type> > meta_turns;
136 Перебор — for (auto const& item : util::enumerate(turn_points))
138   Вызывает meta_turns.push_back(meta_turn<turn_point_type>(item.index, item.value))
141 Объявляет — int cycle = 0;
142 Перебор — for (auto& meta_turn : meta_turns)
144   Если (! (meta_turn.turn->blocked() || meta_turn.turn->discarded))
146     Цикл — for (int i = 0 ; i < 2; i++)
148       Если (! meta_turn.handled[i] && meta_turn.turn->operations[i].operation == for_operation)
151         Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_ENRICH
152           Операция — std::cout << "CYCLE " << cycle << std::endl
154         Записывает в meta_turn.handled[i] значение true
155         Вызывает check_detailed(meta_turns, meta_turn, i, cycle++, meta_turn.index, for_operation, error)
156         Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_ENRICH
157           Операция — std::cout <<" END CYCLE " << meta_turn.index << std::endl
163 Возвращает error
```

<a id="sym-1651327"></a>

## boost::geometry::strategy::intersection::liang_barsky::check_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/clip_linestring.hpp, строка 60 · function

```
bool boost::geometry::strategy::intersection::liang_barsky::check_edge(CoordinateType const & p,CoordinateType const & q,CalcType & t1,CalcType & t2) const
```

AST · строки 60–87

```
62 Объявляет — bool visible = true;
64 Если (p < 0)
66   Объявляет — CalcType const r = static_cast<CalcType>(q) / p;
67   Если (r > t2)
68     Записывает в visible значение false
69   Иначе
69     Если (r > t1)
70       Записывает в t1 значение r
72 Иначе
72   Если (p > 0)
74     Объявляет — CalcType const r = static_cast<CalcType>(q) / p;
75     Если (r < t1)
76       Записывает в visible значение false
77     Иначе
77       Если (r < t2)
78         Записывает в t2 значение r
80   Иначе
82     Если (q < 0)
83       Записывает в visible значение false
86 Возвращает visible
```

<a id="sym-1651328"></a>

## boost::geometry::strategy::intersection::liang_barsky::get_equals_point_point_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/clip_linestring.hpp, строка 95 · function

```
equals_point_point_strategy_type boost::geometry::strategy::intersection::liang_barsky::get_equals_point_point_strategy()
```

Возвращает результат equals_point_point_strategy_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает equals_point_point_strategy_type()
```

<a id="sym-1651329"></a>

## boost::geometry::strategy::intersection::liang_barsky::clip_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/clip_linestring.hpp, строка 100 · function

```
bool boost::geometry::strategy::intersection::liang_barsky::clip_segment(Box const & b,segment_type & s,bool & sp1_clipped,bool & sp2_clipped) const
```

AST · строки 100–145

```
102 Операция — using coordinate_type = typename select_coordinate_type<Box, Point>::type;
103 Операция — using calc_type = typename select_most_precise<coordinate_type, double>::type;
105 Объявляет — calc_type t1 = 0;
106 Объявляет — calc_type t2 = 1;
108 Объявляет — coordinate_type const dx = get<1, 0>(s) - get<0, 0>(s);
109 Объявляет — coordinate_type const dy = get<1, 1>(s) - get<0, 1>(s);
111 Объявляет — coordinate_type const p1 = -dx;
112 Объявляет — coordinate_type const p2 = dx;
113 Объявляет — coordinate_type const p3 = -dy;
114 Объявляет — coordinate_type const p4 = dy;
116 Объявляет — coordinate_type const q1 = get<0, 0>(s) - get<min_corner, 0>(b);
117 Объявляет — coordinate_type const q2 = get<max_corner, 0>(b) - get<0, 0>(s);
118 Объявляет — coordinate_type const q3 = get<0, 1>(s) - get<min_corner, 1>(b);
119 Объявляет — coordinate_type const q4 = get<max_corner, 1>(b) - get<0, 1>(s);
121 Если (check_edge(p1, q1, t1, t2) // left && check_edge(p2, q2, t1, t2) // right && check_edge(p3, q3, t1, t2) // bottom && check_edge(p4, q4, t1, t2))
126   Записывает в sp1_clipped значение t1 > 0
127   Записывает в sp2_clipped значение t2 < 1
129   Если (sp2_clipped)
131     Вызывает set<1, 0>(s, get<0, 0>(s) + t2 * dx)
132     Вызывает set<1, 1>(s, get<0, 1>(s) + t2 * dy)
135   Если (sp1_clipped)
137     Вызывает set<0, 0>(s, get<0, 0>(s) + t1 * dx)
138     Вызывает set<0, 1>(s, get<0, 1>(s) + t1 * dy)
141   Возвращает true
144 Возвращает false
```

<a id="sym-1651330"></a>

## boost::geometry::strategy::intersection::liang_barsky::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/clip_linestring.hpp, строка 148 · function

```
void boost::geometry::strategy::intersection::liang_barsky::apply(Linestring & line_out,OutputIterator out) const
```

AST · строки 148–156

```
150 Если (!boost::empty(line_out))
152   Записывает в *out значение line_out
153   Операция — ++out
154   Вызывает geometry::clear(line_out)
```

<a id="sym-1651331"></a>

## boost::geometry::detail::intersection::clip_range_with_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/clip_linestring.hpp, строка 186 · function

```
OutputIterator boost::geometry::detail::intersection::clip_range_with_box(Box const & b,Range const & range,OutputIterator out,Strategy const & strategy)
```

AST · строки 186–255

```
189 Если (boost::begin(range) == boost::end(range))
191   Возвращает out
194 Операция — using point_type = point_type_t<OutputLinestring>;
196 Объявляет — OutputLinestring line_out;
198 Объявляет — auto vertex = boost::begin(range);
199 Цикл — for (auto previous = vertex++; vertex != boost::end(range); ++previous, ++vertex)
203   Объявляет — point_type p1, p2;
204   Вызывает geometry::convert(*previous, p1)
205   Вызывает geometry::convert(*vertex, p2)
219   Объявляет — bool c1 = false;
220   Объявляет — bool c2 = false;
221   Объявляет — model::referring_segment<point_type> s(p1, p2);
223   Если (!strategy.clip_segment(b, s, c1, c2))
225     Вызывает strategy.apply(line_out, out)
227   Иначе
230     Если (c1)
232       Вызывает strategy.apply(line_out, out)
236     Если (boost::empty(line_out))
238       Вызывает detail::overlay::append_with_duplicates(line_out, p1)
240     Вызывает detail::overlay::append_no_duplicates(line_out, p2, strategy.get_equals_point_point_strategy())
244     Если (c2)
246       Вызывает strategy.apply(line_out, out)
253 Вызывает strategy.apply(line_out, out)
254 Возвращает out
```

<a id="sym-1651332"></a>

## boost::geometry::detail::overlay::cluster_colocator::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/colocate_clusters.hpp, строка 35 · function

```
void boost::geometry::detail::overlay::cluster_colocator::apply(TurnIndices const & indices,Turns & turns)
```

AST · строки 35–52

```
46 Объявляет — auto it = indices.begin();
47 Объявляет — auto const& first_point = turns[*it].point;
48 Цикл — for (++it; it != indices.end(); ++it)
50   Записывает в turns[*it].point значение first_point
```

<a id="sym-1651333"></a>

## boost::geometry::detail::overlay::cluster_colocator::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/colocate_clusters.hpp, строка 61 · function

```
void boost::geometry::detail::overlay::cluster_colocator::apply(TurnIndices const & indices,Turns & turns)
```

AST · строки 61–77

```
63 Объявляет — CoordinateType centroid_0 = 0;
64 Объявляет — CoordinateType centroid_1 = 0;
65 Перебор — for (auto const& index : indices)
67   Обновляет centroid_0 операцией += с geometry::get<0>(turns[index].point)
68   Обновляет centroid_1 операцией += с geometry::get<1>(turns[index].point)
70 Обновляет centroid_0 операцией /= с indices.size()
71 Обновляет centroid_1 операцией /= с indices.size()
72 Перебор — for (auto const& index : indices)
74   Вызывает geometry::set<0>(turns[index].point, centroid_0)
75   Вызывает geometry::set<1>(turns[index].point, centroid_1)
```

<a id="sym-1651334"></a>

## boost::geometry::detail::overlay::colocate_clusters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/colocate_clusters.hpp, строка 85 · function

```
void boost::geometry::detail::overlay::colocate_clusters(Clusters const & clusters,Turns & turns)
```

AST · строки 85–98

```
87 Перебор — for (auto const& pair : clusters)
89   Объявляет — auto const& turn_indices = pair.second.turn_indices;
90   Если (turn_indices.size() < 2)
93     Переходит к следующей итерации — continue;
95   Операция — using point_t = decltype(turns[*turn_indices.begin()].point);
96   Вызывает cluster_colocator<point_t>::apply(turn_indices, turns)
```

<a id="sym-1651335"></a>

## boost::geometry::detail::overlay::convert_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/convert_ring.hpp, строка 47 · function

```
void boost::geometry::detail::overlay::convert_ring::apply(Destination & destination,Source const & source,bool append,bool reverse)
```

AST · строки 47–58

```
50 Если (! append)
52   Вызывает geometry::convert(source, destination)
53   Если (reverse)
55     Вызывает boost::reverse(destination)
```

<a id="sym-1651336"></a>

## boost::geometry::detail::overlay::convert_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/convert_ring.hpp, строка 66 · function

```
void boost::geometry::detail::overlay::convert_ring::apply(Destination & destination,Source const & source,bool append,bool reverse)
```

AST · строки 66–99

```
69 Если (! append)
71   Вызывает geometry::convert(source, exterior_ring(destination))
72   Если (reverse)
74     Вызывает boost::reverse(exterior_ring(destination))
77 Иначе
81   Объявляет — std::size_t const min_num_points = core_detail::closure::minimum_ring_size < geometry::closure<Destination>::value >::value;
87   Если (geometry::num_points(source) >= min_num_points)
90     Вызывает interior_rings(destination).resize( interior_rings(destination).size() + 1)
92     Вызывает geometry::convert(source, interior_rings(destination).back())
93     Если (reverse)
95       Вызывает boost::reverse(interior_rings(destination).back())
```

<a id="sym-1651337"></a>

## boost::geometry::detail::copy_segments::circular_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 46 · function

```
signed_size_type boost::geometry::detail::copy_segments::circular_offset(signed_size_type segment_count,signed_size_type index,signed_size_type offset)
```

AST · строки 46–55

```
49 Объявляет — signed_size_type result = (index + offset) % segment_count;
50 Если (result < 0)
52   Обновляет result операцией += с segment_count
54 Возвращает result
```

<a id="sym-1651338"></a>

## boost::geometry::detail::copy_segments::copy_segment_point_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 60 · function

```
bool boost::geometry::detail::copy_segments::copy_segment_point_range::apply(Range const & range,SegmentIdentifier const & seg_id,signed_size_type offset,PointOut & point)
```

AST · строки 60–81

```
64 Операция — using view_type = detail::closed_clockwise_view < Range const, closure<Range>::value, Reverse ? counterclockwise : clockwise >;
71 Объявляет — view_type view(range);
73 Объявляет — std::size_t const segment_count = boost::size(view) - 1;
74 Объявляет — signed_size_type const target = circular_offset(segment_count, seg_id.segment_index, offset);
75 Вызывает BOOST_GEOMETRY_ASSERT(target >= 0 && std::size_t(target) < boost::size(view))
78 Вызывает geometry::convert(range::at(view, target), point)
80 Возвращает true
```

<a id="sym-1651339"></a>

## boost::geometry::detail::copy_segments::copy_segment_point_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 88 · function

```
bool boost::geometry::detail::copy_segments::copy_segment_point_polygon::apply(Polygon const & polygon,SegmentIdentifier const & seg_id,signed_size_type offset,PointOut & point)
```

AST · строки 88–107

```
93 Возвращает copy_segment_point_range < geometry::ring_type_t<Polygon>, Reverse, SegmentIdentifier, PointOut >::apply ( seg_id.ring_index < 0 ? geometry::exterior_ring(polygon) : range::at(geometry::interior_rings(polygon), seg_id.ring_index), seg_id, offset, point )
```

<a id="sym-1651340"></a>

## boost::geometry::detail::copy_segments::copy_segment_point_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 114 · function

```
bool boost::geometry::detail::copy_segments::copy_segment_point_box::apply(Box const & box,SegmentIdentifier const & seg_id,signed_size_type offset,PointOut & point)
```

AST · строки 114–127

```
118 Объявляет — std::array<point_type_t<Box>, 4> bp;
119 Вызывает assign_box_corners_oriented<Reverse>(box, bp)
121 Объявляет — signed_size_type const target = circular_offset(4, seg_id.segment_index, offset);
122 Вызывает BOOST_GEOMETRY_ASSERT(target >= 0 && std::size_t(target) < bp.size())
125 Записывает в point значение bp[target]
126 Возвращает true
```

<a id="sym-1651341"></a>

## boost::geometry::detail::copy_segments::copy_segment_point_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 140 · function

```
bool boost::geometry::detail::copy_segments::copy_segment_point_multi::apply(MultiGeometry const & multi,SegmentIdentifier const & seg_id,signed_size_type offset,PointOut & point)
```

AST · строки 140–149

```
144 Вызывает BOOST_GEOMETRY_ASSERT(seg_id.multi_index >= 0 && std::size_t(seg_id.multi_index) < boost::size(multi))
148 Возвращает Policy::apply(range::at(multi, seg_id.multi_index), seg_id, offset, point)
```

<a id="sym-1651342"></a>

## boost::geometry::copy_segment_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 283 · function

```
bool boost::geometry::copy_segment_point(Geometry const & geometry,SegmentIdentifier const & seg_id,signed_size_type offset,PointOut & point_out)
```

AST · строки 283–297

```
287 Вызывает concepts::check<Geometry const>()
289 Возвращает dispatch::copy_segment_point < tag_t<Geometry>, Geometry, Reverse, SegmentIdentifier, PointOut >::apply(geometry, seg_id, offset, point_out)
```

<a id="sym-1651343"></a>

## boost::geometry::copy_segment_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 312 · function

```
bool boost::geometry::copy_segment_point(Geometry1 const & geometry1,Geometry2 const & geometry2,SegmentIdentifier const & seg_id,signed_size_type offset,PointOut & point_out)
```

AST · строки 312–345

```
316 Вызывает concepts::check<Geometry1 const>()
317 Вызывает concepts::check<Geometry2 const>()
319 Вызывает BOOST_GEOMETRY_ASSERT(seg_id.source_index == 0 || seg_id.source_index == 1)
321 Если (seg_id.source_index == 0)
323   Возвращает dispatch::copy_segment_point < tag_t<Geometry1>, Geometry1, Reverse1, SegmentIdentifier, PointOut >::apply(geometry1, seg_id, offset, point_out)
332 Иначе
332   Если (seg_id.source_index == 1)
334     Возвращает dispatch::copy_segment_point < tag_t<Geometry2>, Geometry2, Reverse2, SegmentIdentifier, PointOut >::apply(geometry2, seg_id, offset, point_out)
344 Возвращает false
```

<a id="sym-1651344"></a>

## boost::geometry::copy_segment_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 360 · function

```
bool boost::geometry::copy_segment_points(Geometry1 const & geometry1,Geometry2 const & geometry2,SegmentIdentifier const & seg_id,PointOut & point1,PointOut & point2)
```

AST · строки 360–369

```
364 Вызывает concepts::check<Geometry1 const>()
365 Вызывает concepts::check<Geometry2 const>()
367 Возвращает copy_segment_point<Reverse1, Reverse2>(geometry1, geometry2, seg_id, 0, point1) && copy_segment_point<Reverse1, Reverse2>(geometry1, geometry2, seg_id, 1, point2)
```

<a id="sym-1651345"></a>

## boost::geometry::copy_segment_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segment_point.hpp, строка 383 · function

```
bool boost::geometry::copy_segment_points(Geometry1 const & geometry1,Geometry2 const & geometry2,SegmentIdentifier const & seg_id,PointOut & point1,PointOut & point2,PointOut & point3)
```

AST · строки 383–393

```
387 Вызывает concepts::check<Geometry1 const>()
388 Вызывает concepts::check<Geometry2 const>()
390 Возвращает copy_segment_point<Reverse1, Reverse2>(geometry1, geometry2, seg_id, 0, point1) && copy_segment_point<Reverse1, Reverse2>(geometry1, geometry2, seg_id, 1, point2) && copy_segment_point<Reverse1, Reverse2>(geometry1, geometry2, seg_id, 2, point3)
```

<a id="sym-1651346"></a>

## boost::geometry::detail::copy_segments::copy_segments_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 68 · function

```
void boost::geometry::detail::copy_segments::copy_segments_ring::apply(Ring const & ring,SegmentIdentifier const & seg_id,signed_size_type to_index,Strategy const & strategy,RangeOut & current_output)
```

AST · строки 68–112

```
74 Операция — using view_type = detail::closed_clockwise_view < Ring const, closure<Ring>::value, Reverse ? counterclockwise : clockwise >;
81 Операция — using iterator = typename boost::range_iterator<view_type const>::type;
82 Операция — using ec_iterator = geometry::ever_circling_iterator<iterator>;
84 Объявляет — view_type view(ring);
92 Объявляет — signed_size_type const from_index = seg_id.segment_index + 1;
95 Вызывает BOOST_GEOMETRY_ASSERT(from_index < static_cast<signed_size_type>(boost::size(view)))
97 Объявляет — ec_iterator it(boost::begin(view), boost::end(view), boost::begin(view) + from_index);
103 Объявляет — signed_size_type const count = from_index <= to_index ? to_index - from_index + 1 : static_cast<signed_size_type>(boost::size(view)) - from_index + to_index + 1;
108 Цикл — for (signed_size_type i = 0; i < count; ++i, ++it)
110   Вызывает detail::overlay::append_no_dups_or_spikes(current_output, *it, strategy)
```

<a id="sym-1651347"></a>

## boost::geometry::detail::copy_segments::copy_segments_linestring::append_to_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 121 · function

```
void boost::geometry::detail::copy_segments::copy_segments_linestring::append_to_output(RangeOut & current_output,Point const & point,Strategy const & strategy,std::true_type const &)
```

Передаёт управление detail::overlay::append_no_dups_or_spikes с аргументами current_output, point, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 121–128

```
126 Вызывает detail::overlay::append_no_dups_or_spikes(current_output, point, strategy)
```

<a id="sym-1651348"></a>

## boost::geometry::detail::copy_segments::copy_segments_linestring::append_to_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 132 · function

```
void boost::geometry::detail::copy_segments::copy_segments_linestring::append_to_output(RangeOut & current_output,Point const & point,Strategy const & strategy,std::false_type const &)
```

Передаёт управление detail::overlay::append_no_duplicates с аргументами current_output, point, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 132–138

```
137 Вызывает detail::overlay::append_no_duplicates(current_output, point, strategy)
```

<a id="sym-1651349"></a>

## boost::geometry::detail::copy_segments::copy_segments_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 148 · function

```
void boost::geometry::detail::copy_segments::copy_segments_linestring::apply(LineString const & ls,SegmentIdentifier const & seg_id,signed_size_type to_index,SideStrategy const & strategy,RangeOut & current_output)
```

AST · строки 148–171

```
154 Объявляет — signed_size_type const from_index = seg_id.segment_index + 1;
157 Если ( from_index > to_index || from_index < 0 || to_index >= static_cast<signed_size_type>(boost::size(ls)) )
161   Завершает вызов без значения
164 Объявляет — signed_size_type const count = to_index - from_index + 1;
165 Объявляет — auto it = boost::begin(ls) + from_index;
166 Цикл — for (signed_size_type i = 0; i < count; ++i, ++it)
168   Вызывает append_to_output(current_output, *it, strategy, std::integral_constant<bool, RemoveSpikes>())
```

<a id="sym-1651350"></a>

## boost::geometry::detail::copy_segments::copy_segments_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 184 · function

```
void boost::geometry::detail::copy_segments::copy_segments_polygon::apply(Polygon const & polygon,SegmentIdentifier const & seg_id,signed_size_type to_index,SideStrategy const & strategy,RangeOut & current_output)
```

AST · строки 184–200

```
191 Вызывает copy_segments_ring<Reverse>::apply ( seg_id.ring_index < 0 ? geometry::exterior_ring(polygon) : range::at(geometry::interior_rings(polygon), seg_id.ring_index), seg_id, to_index, strategy, current_output )
```

<a id="sym-1651351"></a>

## boost::geometry::detail::copy_segments::copy_segments_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 214 · function

```
void boost::geometry::detail::copy_segments::copy_segments_box::apply(Box const & box,SegmentIdentifier const & seg_id,signed_size_type to_index,SideStrategy const & strategy,RangeOut & current_output)
```

AST · строки 214–240

```
220 Объявляет — signed_size_type index = seg_id.segment_index + 1;
221 Вызывает BOOST_GEOMETRY_ASSERT(index < 5)
223 Объявляет — signed_size_type const count = index <= to_index ? to_index - index + 1 : 5 - index + to_index + 1;
228 Объявляет — std::array<point_type_t<Box>, 5> bp;
229 Вызывает assign_box_corners_oriented<Reverse>(box, bp)
230 Записывает в bp[4] значение bp[0]
234 Цикл — for (signed_size_type i = 0; i < count; i++, index++)
236   Вызывает detail::overlay::append_no_dups_or_spikes(current_output, bp[index % 5], strategy)
```

<a id="sym-1651352"></a>

## boost::geometry::detail::copy_segments::copy_segments_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 254 · function

```
void boost::geometry::detail::copy_segments::copy_segments_multi::apply(MultiGeometry const & multi_geometry,SegmentIdentifier const & seg_id,signed_size_type to_index,SideStrategy const & strategy,RangeOut & current_output)
```

AST · строки 254–272

```
261 Вызывает BOOST_GEOMETRY_ASSERT ( seg_id.multi_index >= 0 && static_cast<std::size_t>(seg_id.multi_index) < boost::size(multi_geometry) )
268 Вызывает Policy::apply(range::at(multi_geometry, seg_id.multi_index), seg_id, to_index, strategy, current_output)
```

<a id="sym-1651353"></a>

## boost::geometry::copy_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/copy_segments.hpp, строка 342 · function

```
void boost::geometry::copy_segments(Geometry const & geometry,SegmentIdentifier const & seg_id,signed_size_type to_index,SideStrategy const & strategy,RangeOut & range_out)
```

AST · строки 342–355

```
348 Вызывает concepts::check<Geometry const>()
350 Вызывает dispatch::copy_segments < tag_t<Geometry>, Reverse >::apply(geometry, seg_id, to_index, strategy, range_out)
```

<a id="sym-1651354"></a>

## boost::geometry::detail::overlay::debug_traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/debug_traverse.hpp, строка 37 · function

```
void boost::geometry::detail::overlay::debug_traverse(Turn const & turn,Operation op,std::string const & header,bool condition=true)
```

AST · строки 37–57

```
40 Если (! condition)
42   Завершает вызов без значения
44 Операция — std::cout << " " << header << " at " << op.seg_id << " meth: " << method_char(turn.method) << " op: " << operation_char(op.operation) << " of:  " << operation_char(turn.operations[0].operation) << operation_char(turn.operations[1].operation) << " " << geometry::wkt(turn.point) << std::endl
53 Если (boost::contains(header, "Finished"))
55   Операция — std::cout << std::endl
```

<a id="sym-1651355"></a>

## boost::geometry::method_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/debug_turn_info.hpp, строка 19 · function

```
char boost::geometry::method_char(detail::overlay::method_type const & method)
```

AST · строки 19–35

```
21 Объявляет — using namespace detail::overlay;
22 Выбор ветви — switch(method)
24   Ветка method_none
24     Возвращает '-'
25   Ветка method_disjoint
25     Возвращает 'd'
26   Ветка method_crosses
26     Возвращает 'i'
27   Ветка method_touch
27     Возвращает 't'
28   Ветка method_touch_interior
28     Возвращает 'm'
29   Ветка method_collinear
29     Возвращает 'c'
30   Ветка method_equal
30     Возвращает 'e'
31   Ветка method_start
31     Возвращает 's'
32   Ветка method_error
32     Возвращает '!'
33   Ветка default
33     Возвращает '?'
```

<a id="sym-1651356"></a>

## boost::geometry::operation_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/debug_turn_info.hpp, строка 37 · function

```
char boost::geometry::operation_char(detail::overlay::operation_type const & operation)
```

AST · строки 37–50

```
39 Объявляет — using namespace detail::overlay;
40 Выбор ветви — switch(operation)
42   Ветка operation_none
42     Возвращает '-'
43   Ветка operation_union
43     Возвращает 'u'
44   Ветка operation_intersection
44     Возвращает 'i'
45   Ветка operation_blocked
45     Возвращает 'x'
46   Ветка operation_continue
46     Возвращает 'c'
47   Ветка operation_opposite
47     Возвращает 'o'
48   Ветка default
48     Возвращает '?'
```

<a id="sym-1651357"></a>

## boost::geometry::visited_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/debug_turn_info.hpp, строка 52 · function

```
char boost::geometry::visited_char(detail::overlay::visit_info const & v)
```

AST · строки 52–60

```
54 Если (v.rejected())
54   Возвращает 'R'
55 Если (v.started())
55   Возвращает 's'
56 Если (v.visited())
56   Возвращает 'v'
57 Если (v.none())
57   Возвращает '-'
58 Если (v.finished())
58   Возвращает 'f'
59 Возвращает '?'
```

<a id="sym-1651358"></a>

## boost::geometry::detail::overlay::same_multi_and_ring_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 31 · function

```
bool boost::geometry::detail::overlay::same_multi_and_ring_id(segment_identifier const & first,segment_identifier const & second)
```

AST · строки 31–36

```
34 Возвращает first.ring_index == second.ring_index && first.multi_index == second.multi_index
```

<a id="sym-1651359"></a>

## boost::geometry::detail::overlay::is_consecutive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 39 · function

```
bool boost::geometry::detail::overlay::is_consecutive(segment_identifier const & first,segment_identifier const & second,Geometry0 const & geometry0,Geometry1 const & geometry1)
```

AST · строки 39–56

```
44 Если (first.source_index == second.source_index && first.ring_index == second.ring_index && first.multi_index == second.multi_index)
50   Объявляет — signed_size_type const sd = first.source_index == 0 ? segment_distance(geometry0, first, second) : segment_distance(geometry1, first, second);
53   Возвращает sd <= 1
55 Возвращает false
```

<a id="sym-1651360"></a>

## boost::geometry::detail::overlay::corresponding_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 62 · function

```
bool boost::geometry::detail::overlay::corresponding_turn(Turn const & turn,Turn const & start_turn,Geometry0 const & geometry0,Geometry1 const & geometry1)
```

AST · строки 62–91

```
66 Объявляет — std::size_t count = 0;
67 Цикл — for (std::size_t i = 0; i < 2; i++)
69   Цикл — for (std::size_t j = 0; j < 2; j++)
71     Если (same_multi_and_ring_id(turn.operations[i].seg_id, start_turn.operations[j].seg_id))
75       Если (is_consecutive(turn.operations[i].seg_id, start_turn.operations[j].seg_id, geometry0, geometry1) && is_consecutive(turn.operations[1 - i].seg_id, start_turn.operations[1 - j].seg_id, geometry0, geometry1))
83         Операция — count++
90 Возвращает count == 2
```

<a id="sym-1651361"></a>

## boost::geometry::detail::overlay::discard_duplicate_start_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 96 · function

```
void boost::geometry::detail::overlay::discard_duplicate_start_turns(Turns & turns,TurnBySegmentMap const & start_turns_by_segment,Geometry0 const & geometry0,Geometry1 const & geometry1)
```

AST · строки 96–136

```
101 Операция — using multi_and_ring_id_type = std::pair<signed_size_type, signed_size_type>;
102 Объявляет — auto adapt_id = [](segment_identifier const& seg_id) { return multi_and_ring_id_type{seg_id.multi_index, seg_id.ring_index}; };
107 Перебор — for (auto& turn : turns)
111   Если (turn.method == method_crosses || turn.method == method_start)
113     Переходит к следующей итерации — continue;
115   Объявляет — bool const is_touch = turn.method == method_touch;
116   Перебор — for (auto const& op : turn.operations)
118     Объявляет — auto it = start_turns_by_segment.find(adapt_id(op.seg_id));
119     Если (it == start_turns_by_segment.end())
121       Переходит к следующей итерации — continue;
123     Перебор — for (std::size_t const& i : it->second)
125       Объявляет — auto& start_turn = turns[i];
126       Если (start_turn.cluster_id == turn.cluster_id && corresponding_turn(turn, start_turn, geometry0, geometry1))
131         Записывает в (is_touch ? turn : start_turn).discarded значение true
```

<a id="sym-1651362"></a>

## boost::geometry::detail::overlay::discard_duplicate_start_turns::__anonce762b660102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 103 · function

```
boost::geometry::detail::overlay::discard_duplicate_start_turns::__anonce762b660102(segment_identifier const& seg_id)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает multi_and_ring_id_type{seg_id.multi_index, seg_id.ring_index}
```

<a id="sym-1651363"></a>

## boost::geometry::detail::overlay::discard_touch_touch_interior_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 145 · function

```
void boost::geometry::detail::overlay::discard_touch_touch_interior_turns(Turns & turns,Geometry0 const & geometry0,Geometry1 const & geometry1)
```

AST · строки 145–190

```
149 Перебор — for (auto& current_turn : turns)
151   Если (current_turn.method != method_touch_interior)
154     Переходит к следующей итерации — continue;
156   Перебор — for (auto const& previous_turn : turns)
158     Если (previous_turn.method != method_touch)
160       Переходит к следующей итерации — continue;
167     Объявляет — bool const common0 = current_turn.operations[0].seg_id == previous_turn.operations[0].seg_id;
168     Объявляет — bool const common1 = current_turn.operations[1].seg_id == previous_turn.operations[1].seg_id;
171     Объявляет — bool const has_common_segment = common0 != common1;
173     Если (! has_common_segment)
175       Переходит к следующей итерации — continue;
180     Объявляет — bool const consecutive = common1 ? is_consecutive(previous_turn.operations[0].seg_id, current_turn.operations[0].seg_id, geometry0, geometry1) : is_consecutive(previous_turn.operations[1].seg_id, current_turn.operations[1].seg_id, geometry0, geometry1);
184     Если (consecutive)
186       Записывает в current_turn.discarded значение true
```

<a id="sym-1651364"></a>

## boost::geometry::detail::overlay::discard_duplicate_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 193 · function

```
void boost::geometry::detail::overlay::discard_duplicate_turns(Turns & turns,Geometry0 const & geometry0,Geometry1 const & geometry1)
```

AST · строки 193–247

```
207 Операция — using multi_and_ring_id_type = std::pair<signed_size_type, signed_size_type>;
209 Объявляет — auto add_to_map = [](auto const& turn, auto& map, std::size_t index) { auto adapt_id = [](segment_identifier const& seg_id) { return multi_and_ring_id_type{seg_id.multi_index, seg_id.ring_index}; }; for (auto const& op : turn.operations) { map[adapt_id(op.seg_id)].insert(index); } };
223 Объявляет — std::map<multi_and_ring_id_type, std::set<std::size_t>> start_turns_by_segment;
224 Объявляет — std::size_t touch_count = 0;
225 Объявляет — std::size_t touch_interior_count = 0;
226 Перебор — for (auto const& item : util::enumerate(turns))
228   Объявляет — auto const& turn = item.value;
229   Выбор ветви — switch(turn.method)
231     Ветка method_start
231       Вызывает add_to_map(turn, start_turns_by_segment, item.index)
231       Выходит из ближайшего цикла или switch — break;
232     Ветка method_touch
232       Операция — touch_count++
232       Выходит из ближайшего цикла или switch — break;
233     Ветка method_touch_interior
233       Операция — touch_interior_count++
233       Выходит из ближайшего цикла или switch — break;
234     Ветка default
234       Выходит из ближайшего цикла или switch — break;
238 Если (!start_turns_by_segment.empty())
240   Вызывает discard_duplicate_start_turns(turns, start_turns_by_segment, geometry0, geometry1)
243 Если (touch_count > 0 && touch_interior_count > 0)
245   Вызывает discard_touch_touch_interior_turns(turns, geometry0, geometry1)
```

<a id="sym-1651365"></a>

## boost::geometry::detail::overlay::discard_duplicate_turns::__anonce762b660202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 210 · function

```
boost::geometry::detail::overlay::discard_duplicate_turns::__anonce762b660202(auto const& turn, auto& map, std::size_t index)
```

Лямбда AST · строки 210–219

```
209 Захват лямбды — []
211 Объявляет — auto adapt_id = [](segment_identifier const& seg_id) { return multi_and_ring_id_type{seg_id.multi_index, seg_id.ring_index}; };
215 Перебор — for (auto const& op : turn.operations)
217   Вызывает map[adapt_id(op.seg_id)].insert(index)
```

<a id="sym-1651366"></a>

## boost::geometry::detail::overlay::discard_duplicate_turns::__anonce762b660202::__anonce762b660302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/discard_duplicate_turns.hpp, строка 212 · function

```
boost::geometry::detail::overlay::discard_duplicate_turns::__anonce762b660202::__anonce762b660302(segment_identifier const& seg_id)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — []
213 Возвращает multi_and_ring_id_type{seg_id.multi_index, seg_id.ring_index}
```

<a id="sym-1651367"></a>

## boost::geometry::detail::overlay::discarded_indexed_turn::discarded_indexed_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 60 · function

```
boost::geometry::detail::overlay::discarded_indexed_turn::discarded_indexed_turn(Turns const & turns)
```

AST · строки 60–62

```
61 Инициализирует — : m_turns(turns)
62 Пустое тело функции.
```

<a id="sym-1651368"></a>

## boost::geometry::detail::overlay::discarded_indexed_turn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 65 · function

```
bool boost::geometry::detail::overlay::discarded_indexed_turn::operator ()(IndexedTurn const & indexed) const
```

AST · строки 65–68

```
67 Возвращает m_turns[indexed.turn_index].discarded
```

<a id="sym-1651369"></a>

## boost::geometry::detail::overlay::enrich_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 86 · function

```
void boost::geometry::detail::overlay::enrich_sort(Operations & operations,Turns const & turns,Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 86–102

```
92 Вызывает std::sort(std::begin(operations), std::end(operations), less_by_segment_ratio < Turns, typename boost::range_value<Operations>::type, Geometry1, Geometry2, Strategy, Reverse1, Reverse2 >(turns, geometry1, geometry2, strategy))
```

<a id="sym-1651370"></a>

## boost::geometry::detail::overlay::enrich_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 107 · function

```
void boost::geometry::detail::overlay::enrich_assign(Operations & operations,Turns & turns)
```

AST · строки 107–180

```
109 Перебор — for (auto const& item : util::enumerate(operations))
111   Объявляет — auto const& index = item.index;
112   Объявляет — auto const& indexed = item.value;
113   Объявляет — auto& turn = turns[indexed.turn_index];
114   Объявляет — auto& op = turn.operations[indexed.operation_index];
116   Объявляет — std::size_t next_index = index + 1 < operations.size() ? index + 1 : 0;
117   Объявляет — auto advance = [&operations](auto index) { std::size_t const result = index + 1; return result >= operations.size() ? 0 : result; };
123   Объявляет — auto next_turn = [&operations, &turns, &next_index]() { return turns[operations[next_index].turn_index]; };
127   Объявляет — auto next_operation = [&operations, &turns, &next_index]() { auto const& next_turn = turns[operations[next_index].turn_index]; return next_turn.operations[operations[next_index].operation_index]; };
136   Цикл с условием — while (turn.is_clustered() && turn.cluster_id == next_turn().cluster_id && op.seg_id == next_operation().seg_id && indexed.turn_index != operations[next_index].turn_index)
142     Записывает в next_index значение advance(next_index)
145   Записывает в op.enriched.travels_to_ip_index значение static_cast<signed_size_type>(operations[next_index].turn_index)
147   Записывает в op.enriched.travels_to_vertex_index значение operations[next_index].subject->seg_id.segment_index
150   Объявляет — auto const& next_op = next_operation();
151   Если (op.seg_id.segment_index == next_op.seg_id.segment_index && op.fraction < next_op.fraction)
155     Записывает в op.enriched.next_ip_index значение static_cast<signed_size_type>(operations[next_index].turn_index)
159 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_ENRICH
160   Перебор — for (auto const& indexed_op : operations)
162     Объявляет — auto const& op = turns[indexed_op.turn_index].operations[indexed_op.operation_index];
164     Операция — std::cout << indexed_op.turn_index << " cl=" << turns[indexed_op.turn_index].cluster_id << " meth=" << method_char(turns[indexed_op.turn_index].method) << " seg=" << op.seg_id << " dst=" << op.fraction // needs define << " op=" << operation_char(turns[indexed_op.turn_index].operations[0].operation) << operation_char(turns[indexed_op.turn_index].operations[1].operation) << " (" << operation_char(op.operation) << ")" << " nxt=" << op.enriched.next_ip_index << " / " << op.enriched.travels_to_ip_index << " [vx " << op.enriched.travels_to_vertex_index << "]" << (turns[indexed_op.turn_index].discarded ? " [discarded]" : "") << (op.enriched.startable ? "" : " [not startable]") << std::endl
```

<a id="sym-1651371"></a>

## boost::geometry::detail::overlay::enrich_assign::__anone99132c20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 118 · function

```
boost::geometry::detail::overlay::enrich_assign::__anone99132c20102(auto index)
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [&operations]
119 Объявляет — std::size_t const result = index + 1;
120 Возвращает result >= operations.size() ? 0 : result
```

<a id="sym-1651372"></a>

## boost::geometry::detail::overlay::enrich_assign::__anone99132c20202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 124 · function

```
boost::geometry::detail::overlay::enrich_assign::__anone99132c20202()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&operations, &turns, &next_index]
125 Возвращает turns[operations[next_index].turn_index]
```

<a id="sym-1651373"></a>

## boost::geometry::detail::overlay::enrich_assign::__anone99132c20302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 128 · function

```
boost::geometry::detail::overlay::enrich_assign::__anone99132c20302()
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [&operations, &turns, &next_index]
129 Объявляет — auto const& next_turn = turns[operations[next_index].turn_index];
130 Возвращает next_turn.operations[operations[next_index].operation_index]
```

<a id="sym-1651374"></a>

## boost::geometry::detail::overlay::enrich_adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 183 · function

```
void boost::geometry::detail::overlay::enrich_adapt(Operations & operations,Turns & turns)
```

AST · строки 183–245

```
187 Если (operations.size() < 3)
189   Завершает вызов без значения
192 Объявляет — bool next_phase = false;
193 Объявляет — std::size_t previous_index = operations.size() - 1;
195 Перебор — for (auto const& item : util::enumerate(operations))
197   Объявляет — auto const& index = item.index;
198   Объявляет — auto const& indexed = item.value;
199   Объявляет — auto& turn = turns[indexed.turn_index];
200   Объявляет — auto& op = turn.operations[indexed.operation_index];
202   Объявляет — std::size_t const next_index = index + 1 < operations.size() ? index + 1 : 0;
203   Объявляет — auto const& next_turn = turns[operations[next_index].turn_index];
204   Объявляет — auto const& next_op = next_turn.operations[operations[next_index].operation_index];
206   Если (op.seg_id.segment_index == next_op.seg_id.segment_index)
208     Объявляет — auto const& prev_turn = turns[operations[previous_index].turn_index];
209     Объявляет — auto const& prev_op = prev_turn.operations[operations[previous_index].operation_index];
210     Если (op.seg_id.segment_index == prev_op.seg_id.segment_index)
212       Записывает в op.enriched.startable значение false
213       Записывает в next_phase значение true
216   Записывает в previous_index значение index
219 Если (! next_phase)
221   Завершает вызов без значения
225 Записывает в next_phase значение false
226 Перебор — for (auto& turn : turns)
228   Если (! turn.operations[0].enriched.startable && ! turn.operations[1].enriched.startable)
231     Записывает в turn.discarded значение true
232     Записывает в next_phase значение true
236 Если (! next_phase)
238   Завершает вызов без значения
242 Объявляет — discarded_indexed_turn<Turns> const predicate(turns);
243 Вызывает operations.erase(std::remove_if(std::begin(operations), std::end(operations), predicate), std::end(operations))
```

<a id="sym-1651375"></a>

## boost::geometry::detail::overlay::enriched_map_default_include_policy::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 250 · function

```
bool boost::geometry::detail::overlay::enriched_map_default_include_policy::include(Operation const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–254

```
253 Возвращает true
```

<a id="sym-1651376"></a>

## boost::geometry::detail::overlay::create_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 261 · function

```
auto boost::geometry::detail::overlay::create_map(Turns const & turns,IncludePolicy const & include_policy)
```

AST · строки 261–298

```
263 Операция — using turn_type = typename boost::range_value<Turns>::type;
264 Операция — using indexed_turn_operation = detail::overlay::indexed_turn_operation < typename turn_type::turn_operation_type >;
269 Объявляет — std::map < ring_identifier, std::vector<indexed_turn_operation> > mapped_vector;
275 Перебор — for (auto const& turn_item : util::enumerate(turns))
277   Объявляет — auto const& index = turn_item.index;
278   Объявляет — auto const& turn = turn_item.value;
279   Если (turn.discarded)
281     Переходит к следующей итерации — continue;
284   Перебор — for (auto const& op_item : util::enumerate(turn.operations))
286     Объявляет — auto const& op_index = op_item.index;
287     Объявляет — auto const& op = op_item.value;
288     Если (include_policy.include(op.operation))
290       Вызывает mapped_vector[ring_id_by_seg_id(op.seg_id)].emplace_back ( index, op_index, op, turn.operations[1 - op_index].seg_id )
297 Возвращает mapped_vector
```

<a id="sym-1651377"></a>

## boost::geometry::detail::overlay::distance_measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 301 · function

```
geometry::coordinate_type_t<Point1> boost::geometry::detail::overlay::distance_measure(Point1 const & a,Point2 const & b)
```

AST · строки 301–309

```
305 Операция — using ctype = geometry::coordinate_type_t<Point1>;
306 Объявляет — ctype const dx = get<0>(a) - get<0>(b);
307 Объявляет — ctype const dy = get<1>(a) - get<1>(b);
308 Возвращает dx * dx + dy * dy
```

<a id="sym-1651378"></a>

## boost::geometry::detail::overlay::calculate_remaining_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 312 · function

```
void boost::geometry::detail::overlay::calculate_remaining_distance(Turns & turns)
```

AST · строки 312–337

```
314 Перебор — for (auto& turn : turns)
316   Объявляет — auto& op0 = turn.operations[0];
317   Объявляет — auto& op1 = turn.operations[1];
319   Объявляет — static decltype(op0.remaining_distance) const zero_distance = 0;
321   Если (op0.remaining_distance != zero_distance || op1.remaining_distance != zero_distance)
324     Переходит к следующей итерации — continue;
327   Объявляет — auto const to_index0 = op0.enriched.get_next_turn_index();
328   Объявляет — auto const to_index1 = op1.enriched.get_next_turn_index();
329   Если (to_index0 >= 0 && to_index1 >= 0 && to_index0 != to_index1)
333     Записывает в op0.remaining_distance значение distance_measure(turn.point, turns[to_index0].point)
334     Записывает в op1.remaining_distance значение distance_measure(turn.point, turns[to_index1].point)
```

<a id="sym-1651379"></a>

## boost::geometry::enrich_intersection_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrich_intersection_points.hpp, строка 368 · function

```
void boost::geometry::enrich_intersection_points(Turns & turns,Clusters & clusters,Geometry1 const & geometry1,Geometry2 const & geometry2,IntersectionStrategy const & strategy)
```

AST с фрагментами · строки 368–483

```
373 Объявляет — constexpr detail::overlay::operation_type target_operation = detail::overlay::operation_from_overlay<OverlayType>::value;
375 Объявляет — constexpr detail::overlay::operation_type opposite_operation = target_operation == detail::overlay::operation_union ? detail::overlay::operation_intersection : detail::overlay::operation_union;
379 Объявляет — constexpr bool is_dissolve = OverlayType == overlay_dissolve;
384 Вызывает discard_duplicate_turns(turns, geometry1, geometry2)
386 Объявляет — bool has_cc = false;
389 Перебор — for (auto& turn : turns)
391   Если (turn.both(detail::overlay::operation_none) || turn.both(opposite_operation) || turn.both(detail::overlay::operation_blocked) || (detail::overlay::is_self_turn<OverlayType>(turn) && ! turn.is_clustered() && ! turn.both(target_operation)))
406     Записывает в turn.discarded значение true
407     Записывает в turn.cluster_id значение -1
408     Переходит к следующей итерации — continue;
411   Если (! turn.discarded && turn.both(detail::overlay::operation_continue))
414     Записывает в has_cc значение true
418 Если (! is_dissolve)
420   Вызывает detail::overlay::discard_closed_turns < OverlayType, target_operation >::apply(turns, clusters, geometry1, geometry2, strategy)
426   Вызывает detail::overlay::discard_open_turns < OverlayType, target_operation >::apply(turns, clusters, geometry1, geometry2, strategy)
434 Если (! clusters.empty())
436   Вызывает detail::overlay::cleanup_clusters(turns, clusters)
437   Вызывает detail::overlay::colocate_clusters(clusters, turns)
442 Объявляет — auto mapped_vector = detail::overlay::create_map(turns, detail::overlay::enriched_map_default_include_policy());
445 Перебор — for (auto& pair : mapped_vector)
447   Вызывает detail::overlay::enrich_sort<Reverse1, Reverse2>( pair.second, turns, geometry1, geometry2, strategy)
455 Перебор — for (auto& pair : mapped_vector)
457   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_ENRICH
458     Операция — std::cout << "ENRICH-assign Ring " << pair.first << std::endl
460   Если (is_dissolve)
462     Вызывает detail::overlay::enrich_adapt(pair.second, turns)
465   Вызывает detail::overlay::enrich_assign(pair.second, turns)
468 Если (has_cc)
470   Вызывает detail::overlay::calculate_remaining_distance(turns)
473 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_ENRICH
474   Объявляет — constexpr bool do_check_graph = true;
475   Ветка препроцессора — #else
476     Объявляет — constexpr bool do_check_graph = false;
479 Фрагмент с неоднозначным синтаксисом — if
479 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (do_check_graph)
```

<a id="sym-1651380"></a>

## boost::geometry::detail::overlay::enrichment_info::enrichment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrichment_info.hpp, строка 33 · function

```
boost::geometry::detail::overlay::enrichment_info::enrichment_info()
```

AST · строки 33–45

```
34 Инициализирует — : travels_to_vertex_index(-1) , travels_to_ip_index(-1) , next_ip_index(-1) , startable(true) , prefer_start(true) , count_left(0) , count_right(0) , rank(-1) , zone(-1) , region_id(-1) , isolated(false)
45 Пустое тело функции.
```

<a id="sym-1651381"></a>

## boost::geometry::detail::overlay::enrichment_info::get_next_turn_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/enrichment_info.hpp, строка 47 · function

```
signed_size_type boost::geometry::detail::overlay::enrichment_info::get_next_turn_index() const
```

AST · строки 47–50

```
49 Возвращает next_ip_index == -1 ? travels_to_ip_index : next_ip_index
```

<a id="sym-1651382"></a>

## boost::geometry::detail::overlay::following::is_entering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 51 · function

```
bool boost::geometry::detail::overlay::following::is_entering(Turn const &,Operation const & op)
```

AST · строки 51–59

```
55 Возвращает op.operation == operation_intersection || op.operation == operation_continue || op.operation == operation_blocked
```

<a id="sym-1651383"></a>

## boost::geometry::detail::overlay::following::last_covered_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 69 · function

```
bool boost::geometry::detail::overlay::following::last_covered_by(Turn const &,Operation const & op,LineString const & linestring,Polygon const & polygon,Strategy const & strategy)
```

AST · строки 69–74

```
73 Возвращает geometry::covered_by(range::at(linestring, op.seg_id.segment_index), polygon, strategy)
```

<a id="sym-1651384"></a>

## boost::geometry::detail::overlay::following::is_leaving

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 85 · function

```
bool boost::geometry::detail::overlay::following::is_leaving(Turn const & turn,Operation const & op,bool entered,bool first,LineString const & linestring,Polygon const & polygon,Strategy const & strategy)
```

AST · строки 85–100

```
90 Если (op.operation == operation_union)
92   Возвращает entered || turn.method == method_crosses || (first && op.position != position_front && last_covered_by(turn, op, linestring, polygon, strategy))
99 Возвращает false
```

<a id="sym-1651385"></a>

## boost::geometry::detail::overlay::following::is_staying_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 111 · function

```
bool boost::geometry::detail::overlay::following::is_staying_inside(Turn const & turn,Operation const & op,bool entered,bool first,LineString const & linestring,Polygon const & polygon,Strategy const & strategy)
```

AST · строки 111–129

```
116 Если (turn.method == method_crosses)
120   Возвращает false
123 Если (is_entering(turn, op))
125   Возвращает entered || (first && last_covered_by(turn, op, linestring, polygon, strategy))
128 Возвращает false
```

<a id="sym-1651386"></a>

## boost::geometry::detail::overlay::following::was_entered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 139 · function

```
bool boost::geometry::detail::overlay::following::was_entered(Turn const & turn,Operation const & op,bool first,Linestring const & linestring,Polygon const & polygon,Strategy const & strategy)
```

AST · строки 139–148

```
143 Если (first && (turn.method == method_collinear || turn.method == method_equal))
145   Возвращает last_covered_by(turn, op, linestring, polygon, strategy)
147 Возвращает false
```

<a id="sym-1651387"></a>

## boost::geometry::detail::overlay::following::is_touching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 155 · function

```
bool boost::geometry::detail::overlay::following::is_touching(Turn const & turn,Operation const & op,bool entered)
```

AST · строки 155–162

```
158 Возвращает (op.operation == operation_union || op.operation == operation_blocked) && (turn.method == method_touch || turn.method == method_touch_interior) && !entered && !op.is_collinear
```

<a id="sym-1651388"></a>

## boost::geometry::detail::overlay::following::add_isolated_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 177 · function

```
void boost::geometry::detail::overlay::following::add_isolated_point::apply(Point const & point,OutputIterator & out)
```

AST · строки 177–187

```
179 Объявляет — LineStringOut isolated_point_ls;
180 Вызывает geometry::append(isolated_point_ls, point)
182 Ветка препроцессора — #ifndef BOOST_GEOMETRY_ALLOW_ONE_POINT_LINESTRINGS
183   Вызывает geometry::append(isolated_point_ls, point)
186 Записывает в *out++ значение isolated_point_ls
```

<a id="sym-1651389"></a>

## boost::geometry::detail::overlay::following::add_isolated_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 194 · function

```
void boost::geometry::detail::overlay::following::add_isolated_point::apply(Point const & point,OutputIterator & out)
```

AST · строки 194–201

```
196 Объявляет — PointOut isolated_point;
198 Вызывает geometry::detail::conversion::convert_point_to_point(point, isolated_point)
200 Записывает в *out++ значение isolated_point
```

<a id="sym-1651390"></a>

## boost::geometry::detail::overlay::following::action_selector::enter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 227 · function

```
void boost::geometry::detail::overlay::following::action_selector::enter(LineStringOut & current_piece,LineString const &,segment_identifier & segment_id,signed_size_type,Point const & point,Operation const & operation,Strategy const & strategy,OutputIterator &)
```

AST · строки 227–239

```
237 Вызывает detail::overlay::append_no_duplicates(current_piece, point, strategy)
238 Записывает в segment_id значение operation.seg_id
```

<a id="sym-1651391"></a>

## boost::geometry::detail::overlay::following::action_selector::leave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 250 · function

```
void boost::geometry::detail::overlay::following::action_selector::leave(LineStringOut & current_piece,LineString const & linestring,segment_identifier & segment_id,signed_size_type index,Point const & point,Operation const &,Strategy const & strategy,OutputIterator & out)
```

AST · строки 250–271

```
260 Вызывает detail::copy_segments::copy_segments_linestring < false, RemoveSpikes >::apply(linestring, segment_id, index, strategy, current_piece)
264 Вызывает detail::overlay::append_no_duplicates(current_piece, point, strategy)
265 Если (::boost::size(current_piece) > 1)
267   Записывает в *out++ значение current_piece
270 Вызывает geometry::clear(current_piece)
```

<a id="sym-1651392"></a>

## boost::geometry::detail::overlay::following::action_selector::isolated_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 279 · function

```
void boost::geometry::detail::overlay::following::action_selector::isolated_point(Point const & point,OutputIterator & out)
```

AST · строки 279–283

```
282 Вызывает add_isolated_point<LineStringOrPointOut>::apply(point, out)
```

<a id="sym-1651393"></a>

## boost::geometry::detail::overlay::following::action_selector::is_entered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 285 · function

```
bool boost::geometry::detail::overlay::following::action_selector::is_entered(bool entered)
```

AST · строки 285–288

```
287 Возвращает entered
```

<a id="sym-1651394"></a>

## boost::geometry::detail::overlay::following::action_selector::included

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 290 · function

```
bool boost::geometry::detail::overlay::following::action_selector::included(int inside_value)
```

Результат определяет оператор >= для левого операнда inside_value и правого операнда 0.

AST · строки 290–293

```
292 Возвращает inside_value >= 0
```

<a id="sym-1651395"></a>

## boost::geometry::detail::overlay::following::action_selector::enter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 312 · function

```
void boost::geometry::detail::overlay::following::action_selector::enter(LineStringOut & current_piece,LineString const & linestring,segment_identifier & segment_id,signed_size_type index,Point const & point,Operation const & operation,Strategy const & strategy,OutputIterator & out)
```

Передаёт управление normal_action::leave с аргументами current_piece, linestring, segment_id, index, point, operation, strategy, out. Сам вызов записан как отдельная инструкция.

AST · строки 312–322

```
320 Вызывает normal_action::leave(current_piece, linestring, segment_id, index, point, operation, strategy, out)
```

<a id="sym-1651396"></a>

## boost::geometry::detail::overlay::following::action_selector::leave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 333 · function

```
void boost::geometry::detail::overlay::following::action_selector::leave(LineStringOut & current_piece,LineString const & linestring,segment_identifier & segment_id,signed_size_type index,Point const & point,Operation const & operation,Strategy const & strategy,OutputIterator & out)
```

Передаёт управление normal_action::enter с аргументами current_piece, linestring, segment_id, index, point, operation, strategy, out. Сам вызов записан как отдельная инструкция.

AST · строки 333–343

```
341 Вызывает normal_action::enter(current_piece, linestring, segment_id, index, point, operation, strategy, out)
```

<a id="sym-1651397"></a>

## boost::geometry::detail::overlay::following::action_selector::isolated_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 351 · function

```
void boost::geometry::detail::overlay::following::action_selector::isolated_point(Point const &,OutputIterator const &)
```

AST · строки 351–354

```
353 Пустое тело функции.
```

<a id="sym-1651398"></a>

## boost::geometry::detail::overlay::following::action_selector::is_entered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 356 · function

```
bool boost::geometry::detail::overlay::following::action_selector::is_entered(bool entered)
```

AST · строки 356–359

```
358 Возвращает ! normal_action::is_entered(entered)
```

<a id="sym-1651399"></a>

## boost::geometry::detail::overlay::following::action_selector::included

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 361 · function

```
bool boost::geometry::detail::overlay::following::action_selector::included(int inside_value)
```

AST · строки 361–364

```
363 Возвращает ! normal_action::included(inside_value)
```

<a id="sym-1651400"></a>

## boost::geometry::detail::overlay::follow::included

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 397 · function

```
bool boost::geometry::detail::overlay::follow::included(int inside_value)
```

AST · строки 397–403

```
399 Возвращает following::action_selector < OverlayType, RemoveSpikes >::included(inside_value)
```

<a id="sym-1651401"></a>

## boost::geometry::detail::overlay::follow::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow.hpp, строка 411 · function

```
OutputIterator boost::geometry::detail::overlay::follow::apply(LineString const & linestring,Polygon const & polygon,detail::overlay::operation_type,Turns & turns,OutputIterator out,Strategy const & strategy)
```

AST · строки 411–514

```
417 Операция — using action = following::action_selector<OverlayType, RemoveSpikes>;
424 Операция — using turn_less = relate::turns::less < 0, relate::turns::less_op_linear_areal_single<0>, Strategy >;
428 Вызывает std::sort(boost::begin(turns), boost::end(turns), turn_less())
430 Объявляет — typename linear::type current_piece;
431 Объявляет — geometry::segment_identifier current_segment_id(0, -1, -1, -1);
434 Объявляет — bool entered = false;
435 Объявляет — bool first = true;
436 Перебор — for (auto const& turn : turns)
438   Объявляет — auto const& op = turn.operations[0];
440   Если (following::was_entered(turn, op, first, linestring, polygon, strategy))
442     Вызывает debug_traverse(turn, op, "-> Was entered")
443     Записывает в entered значение true
446   Если (following::is_staying_inside(turn, op, entered, first, linestring, polygon, strategy))
448     Вызывает debug_traverse(turn, op, "-> Staying inside")
450     Записывает в entered значение true
452   Иначе
452     Если (following::is_entering(turn, op))
454       Вызывает debug_traverse(turn, op, "-> Entering")
456       Записывает в entered значение true
457       Вызывает action::enter(current_piece, linestring, current_segment_id, op.seg_id.segment_index, turn.point, op, strategy, linear::get(out))
462     Иначе
462       Если (following::is_leaving(turn, op, entered, first, linestring, polygon, strategy))
464         Вызывает debug_traverse(turn, op, "-> Leaving")
466         Записывает в entered значение false
467         Вызывает action::leave(current_piece, linestring, current_segment_id, op.seg_id.segment_index, turn.point, op, strategy, linear::get(out))
472       Иначе
472         Если (BOOST_GEOMETRY_CONDITION(FollowIsolatedPoints) && following::is_touching(turn, op, entered))
475           Вызывает debug_traverse(turn, op, "-> Isolated point")
477           Вызывает action::template isolated_point < typename pointlike::type >(turn.point, pointlike::get(out))
483   Записывает в first значение false
486 Если (action::is_entered(entered))
488   Вызывает detail::copy_segments::copy_segments_linestring < false, RemoveSpikes >::apply(linestring, current_segment_id, static_cast<signed_size_type>(boost::size(linestring) - 1), strategy, current_piece)
499 Объявляет — std::size_t current_piece_size = ::boost::size(current_piece);
500 Если (current_piece_size > 1)
502   Записывает в *linear::get(out)++ значение current_piece
504 Иначе
504   Если (BOOST_GEOMETRY_CONDITION(FollowIsolatedPoints) && current_piece_size == 1)
507     Вызывает action::template isolated_point < typename pointlike::type >(range::front(current_piece), pointlike::get(out))
513 Возвращает out
```

<a id="sym-1651402"></a>

## boost::geometry::detail::overlay::following::linear::is_entering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 63 · function

```
bool boost::geometry::detail::overlay::following::linear::is_entering(Turn const & turn,Operation const & operation)
```

AST · строки 63–71

```
66 Если ( turn.method != method_touch && turn.method != method_touch_interior )
68   Возвращает false
70 Возвращает operation.operation == operation_intersection
```

<a id="sym-1651403"></a>

## boost::geometry::detail::overlay::following::linear::is_staying_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 76 · function

```
bool boost::geometry::detail::overlay::following::linear::is_staying_inside(Turn const & turn,Operation const & operation,bool entered)
```

AST · строки 76–90

```
80 Если ( !entered )
82   Возвращает false
85 Если ( turn.method != method_equal && turn.method != method_collinear )
87   Возвращает false
89 Возвращает operation.operation == operation_continue
```

<a id="sym-1651404"></a>

## boost::geometry::detail::overlay::following::linear::is_leaving

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 95 · function

```
bool boost::geometry::detail::overlay::following::linear::is_leaving(Turn const & turn,Operation const & operation,bool entered)
```

AST · строки 95–123

```
99 Если ( !entered )
101   Возвращает false
104 Если ( turn.method != method_touch && turn.method != method_touch_interior && turn.method != method_equal && turn.method != method_collinear )
109   Возвращает false
112 Если ( operation.operation == operation_blocked )
114   Возвращает true
117 Если ( operation.operation != operation_union )
119   Возвращает false
122 Возвращает operation.is_collinear
```

<a id="sym-1651405"></a>

## boost::geometry::detail::overlay::following::linear::is_isolated_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 128 · function

```
bool boost::geometry::detail::overlay::following::linear::is_isolated_point(Turn const & turn,Operation const & operation,bool entered)
```

AST · строки 128–164

```
132 Если ( entered )
134   Возвращает false
137 Если ( turn.method == method_none )
139   Вызывает BOOST_GEOMETRY_ASSERT( operation.operation == operation_continue )
140   Возвращает true
143 Если ( turn.method == method_crosses )
145   Возвращает true
148 Если ( turn.method != method_touch && turn.method != method_touch_interior )
150   Возвращает false
153 Если ( operation.operation == operation_blocked )
155   Возвращает true
158 Если ( operation.operation != operation_union )
160   Возвращает false
163 Возвращает !operation.is_collinear
```

<a id="sym-1651406"></a>

## boost::geometry::detail::overlay::following::linear::follow_linestring_linear::process_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 205 · function

```
OutputIterator boost::geometry::detail::overlay::following::linear::follow_linestring_linear::process_turn(TurnIterator it,TurnOperationIterator op_it,bool & entered,std::size_t & enter_count,Linestring const & linestring,LinestringOut & current_piece,SegmentIdentifier & current_segment_id,OutputIterator oit,SideStrategy const & strategy)
```

AST · строки 205–265

```
215 Если ( is_entering(*it, *op_it) )
217   Вызывает detail::turns::debug_turn(*it, *op_it, "-> Entering")
219   Записывает в entered значение true
220   Если ( enter_count == 0 )
222     Вызывает action::enter(current_piece, linestring, current_segment_id, op_it->seg_id.segment_index, it->point, *op_it, strategy, linear::get(oit))
229   Операция — ++enter_count
231 Иначе
231   Если ( is_leaving(*it, *op_it, entered) )
233     Вызывает detail::turns::debug_turn(*it, *op_it, "-> Leaving")
235     Операция — --enter_count
236     Если ( enter_count == 0 )
238       Записывает в entered значение false
239       Вызывает action::leave(current_piece, linestring, current_segment_id, op_it->seg_id.segment_index, it->point, *op_it, strategy, linear::get(oit))
247   Иначе
247     Если ( BOOST_GEOMETRY_CONDITION(FollowIsolatedPoints) && is_isolated_point(*it, *op_it, entered) )
250       Вызывает detail::turns::debug_turn(*it, *op_it, "-> Isolated point")
252       Вызывает action::template isolated_point < typename pointlike::type >(it->point, pointlike::get(oit))
257     Иначе
257       Если ( BOOST_GEOMETRY_CONDITION(FollowContinueTurns) && is_staying_inside(*it, *op_it, entered) )
260         Вызывает detail::turns::debug_turn(*it, *op_it, "-> Staying inside")
262         Записывает в entered значение true
264 Возвращает oit
```

<a id="sym-1651407"></a>

## boost::geometry::detail::overlay::following::linear::follow_linestring_linear::process_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 275 · function

```
OutputIterator boost::geometry::detail::overlay::following::linear::follow_linestring_linear::process_end(bool entered,Linestring const & linestring,SegmentIdentifier const & current_segment_id,LinestringOut & current_piece,OutputIterator oit,SideStrategy const & strategy)
```

AST · строки 275–301

```
282 Если ( action::is_entered(entered) )
284   Вызывает detail::copy_segments::copy_segments_linestring < false, false // do not reverse; do not remove spikes >::apply(linestring, current_segment_id, static_cast<signed_size_type>(boost::size(linestring) - 1), strategy, current_piece)
295 Если (::boost::size(current_piece) > 1)
297   Записывает в *linear::get(oit)++ значение current_piece
300 Возвращает oit
```

<a id="sym-1651408"></a>

## boost::geometry::detail::overlay::following::linear::follow_linestring_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 306 · function

```
OutputIterator boost::geometry::detail::overlay::following::linear::follow_linestring_linear::apply(Linestring const & linestring,Linear const &,TurnIterator first,TurnIterator beyond,OutputIterator oit,SideStrategy const & strategy)
```

AST · строки 306–339

```
314 Объявляет — typename linear::type current_piece;
315 Объявляет — geometry::segment_identifier current_segment_id(0, -1, -1, -1);
317 Объявляет — bool entered = false;
318 Объявляет — std::size_t enter_count = 0;
320 Цикл — for (TurnIterator it = first; it != beyond; ++it)
322   Записывает в oit значение process_turn(it, boost::begin(it->operations), entered, enter_count, linestring, current_piece, current_segment_id, oit, strategy)
330 Если (enter_count != 0)
332   Возвращает oit
335 Возвращает process_end(entered, linestring, current_segment_id, current_piece, oit, strategy)
```

<a id="sym-1651409"></a>

## boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::copy_linestrings_in_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 386 · function

```
OutputIt boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::copy_linestrings_in_range::apply(linestring_iterator,linestring_iterator,OutputIt oit)
```

AST · строки 386–389

```
388 Возвращает oit
```

<a id="sym-1651410"></a>

## boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::copy_linestrings_in_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 396 · function

```
OutputIt boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::copy_linestrings_in_range::apply(linestring_iterator first,linestring_iterator beyond,OutputIt oit)
```

AST · строки 396–406

```
399 Цикл — for (linestring_iterator ls_it = first; ls_it != beyond; ++ls_it)
401   Объявляет — LinestringOut line_out;
402   Вызывает geometry::convert(*ls_it, line_out)
403   Записывает в *oit++ значение line_out
405 Возвращает oit
```

<a id="sym-1651411"></a>

## boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::get_multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 410 · function

```
signed_size_type boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::get_multi_index(TurnIterator it)
```

AST · строки 410–413

```
412 Возвращает boost::begin(it->operations)->seg_id.multi_index
```

<a id="sym-1651412"></a>

## boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::has_other_multi_id::has_other_multi_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 421 · function

```
boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::has_other_multi_id::has_other_multi_id(signed_size_type multi_id)
```

AST · строки 421–422

```
422 Инициализирует — : m_multi_id(multi_id)
422 Пустое тело функции.
```

<a id="sym-1651413"></a>

## boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::has_other_multi_id::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 425 · function

```
bool boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::has_other_multi_id::operator ()(Turn const & turn) const
```

AST · строки 425–429

```
427 Возвращает boost::begin(turn.operations)->seg_id.multi_index != m_multi_id
```

<a id="sym-1651414"></a>

## boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/follow_linear_linear.hpp, строка 435 · function

```
OutputIterator boost::geometry::detail::overlay::following::linear::follow_multilinestring_linear::apply(MultiLinestring const & multilinestring,Linear const & linear,TurnIterator first,TurnIterator beyond,OutputIterator oit,SideStrategy const & strategy)
```

AST · строки 435–486

```
440 Вызывает BOOST_GEOMETRY_ASSERT( first != beyond )
442 Операция — using copy_linestrings = copy_linestrings_in_range < OutputIterator, OverlayType >;
447 Объявляет — linestring_iterator ls_first = boost::begin(multilinestring);
448 Объявляет — linestring_iterator ls_beyond = boost::end(multilinestring);
453 Объявляет — signed_size_type current_multi_id = get_multi_index(first);
455 Записывает в oit значение copy_linestrings::apply(ls_first, ls_first + current_multi_id, oit)
459 Объявляет — TurnIterator per_ls_next = first;
460 Тело цикла — do
461   Объявляет — TurnIterator per_ls_current = per_ls_next;
464   Записывает в per_ls_next значение std::find_if(per_ls_current, beyond, has_other_multi_id(current_multi_id))
467   Записывает в oit значение base_t::apply(*(ls_first + current_multi_id), linear, per_ls_current, per_ls_next, oit, strategy)
470   Объявляет — signed_size_type next_multi_id = -1;
471   Объявляет — linestring_iterator ls_next = ls_beyond;
472   Если ( per_ls_next != beyond )
474     Записывает в next_multi_id значение get_multi_index(per_ls_next)
475     Записывает в ls_next значение ls_first + next_multi_id
477   Записывает в oit значение copy_linestrings::apply(ls_first + current_multi_id + 1, ls_next, oit)
481   Записывает в current_multi_id значение next_multi_id
460 Условие продолжения — ( per_ls_next != beyond )
485 Возвращает oit
```

<a id="sym-1651415"></a>

## boost::geometry::detail::overlay::sweep_equal_policy::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_clusters.hpp, строка 41 · function

```
bool boost::geometry::detail::overlay::sweep_equal_policy::equals(P const & p1,P const & p2)
```

AST · строки 41–47

```
43 Операция — using coor_t = coordinate_type_t<P>;
44 Объявляет — static auto const tolerance = common_approximately_equals_epsilon_multiplier<coor_t>::value();
46 Возвращает approximately_equals(p1, p2, tolerance)
```

<a id="sym-1651416"></a>

## boost::geometry::detail::overlay::sweep_equal_policy::exceeds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_clusters.hpp, строка 50 · function

```
bool boost::geometry::detail::overlay::sweep_equal_policy::exceeds(T value)
```

AST · строки 50–56

```
52 Объявляет — static auto const tolerance = common_approximately_equals_epsilon_multiplier<T>::value();
54 Объявляет — T const limit = T(1) / tolerance;
55 Возвращает value > limit
```

<a id="sym-1651417"></a>

## boost::geometry::detail::overlay::sweep_equal_policy::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_clusters.hpp, строка 63 · function

```
bool boost::geometry::detail::overlay::sweep_equal_policy::equals(P const & p1,P const & p2)
```

AST · строки 63–67

```
65 Возвращает geometry::get<0>(p1) == geometry::get<0>(p2) && geometry::get<1>(p1) == geometry::get<1>(p2)
```

<a id="sym-1651418"></a>

## boost::geometry::detail::overlay::sweep_equal_policy::exceeds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_clusters.hpp, строка 70 · function

```
bool boost::geometry::detail::overlay::sweep_equal_policy::exceeds(T value)
```

Результат определяет оператор > для левого операнда value и правого операнда 0.

AST · строки 70–73

```
72 Возвращает value > 0
```

<a id="sym-1651419"></a>

## boost::geometry::detail::overlay::get_clusters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_clusters.hpp, строка 96 · function

```
void boost::geometry::detail::overlay::get_clusters(Turns & turns,Clusters & clusters)
```

AST · строки 96–176

```
98 Операция — using turn_type = typename boost::range_value<Turns>::type;
99 Операция — using cluster_type = typename Clusters::mapped_type;
100 Операция — using point_type = typename turn_type::point_type;
102 Объявляет — sweep_equal_policy < std::is_integral<coordinate_type_t<point_type>>::value > equal_policy;
107 Объявляет — std::vector<turn_with_point<point_type>> points;
108 Объявляет — std::size_t turn_index = 0;
109 Перебор — for (auto const& turn : turns)
111   Если (! turn.discarded)
113     Вызывает points.push_back({turn_index, turn.point})
115   Операция — turn_index++
119 Вызывает std::sort(points.begin(), points.end(), [](auto const& e1, auto const& e2) { return geometry::get<1>(e1.pnt) > geometry::get<1>(e2.pnt); })
125 Объявляет — std::vector<cluster_with_point<cluster_type, point_type>> clustered_points;
128 Цикл — for (auto it1 = points.begin(); it1 != points.end(); ++it1)
131   Цикл — for (auto it2 = it1 + 1; it2 != points.end(); ++it2)
133     Объявляет — auto const d = geometry::get<1>(it1->pnt) - geometry::get<1>(it2->pnt);
134     Если (equal_policy.exceeds(d))
137       Выходит из ближайшего цикла или switch — break;
139     Если (equal_policy.equals(it1->pnt, it2->pnt))
141       Объявляет — std::size_t cindex = 0;
145       Объявляет — bool found = false;
146       Цикл — for (auto cit = clustered_points.begin(); cit != clustered_points.end(); ++cit)
149         Записывает в found значение equal_policy.equals(cit->pnt, it1->pnt)
150         Если (found)
152           Выходит из ближайшего цикла или switch — break;
154         Операция — cindex++
158       Если (! found)
160         Записывает в cindex значение clustered_points.size()
161         Объявляет — cluster_type newcluster;
162         Вызывает clustered_points.push_back({newcluster, it1->pnt})
164       Вызывает clustered_points[cindex].cluster.turn_indices.insert(it1->turn_index)
165       Вызывает clustered_points[cindex].cluster.turn_indices.insert(it2->turn_index)
171 Объявляет — signed_size_type cluster_id = 1;
172 Перебор — for (auto& trace : clustered_points)
174   Записывает в clusters[cluster_id++] значение trace.cluster
```

<a id="sym-1651420"></a>

## boost::geometry::detail::overlay::get_clusters::__anon1f6c68cb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_clusters.hpp, строка 120 · function

```
boost::geometry::detail::overlay::get_clusters::__anon1f6c68cb0102(auto const& e1, auto const& e2)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает geometry::get<1>(e1.pnt) > geometry::get<1>(e2.pnt)
```

<a id="sym-1651421"></a>

## boost::geometry::detail::distance_measure::distance_measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 38 · function

```
boost::geometry::detail::distance_measure::distance_measure()
```

AST · строки 38–40

```
39 Инициализирует — : measure(T())
40 Пустое тело функции.
```

<a id="sym-1651422"></a>

## boost::geometry::detail::distance_measure::is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 43 · function

```
bool boost::geometry::detail::distance_measure::is_zero() const
```

AST · строки 43–46

```
45 Возвращает ! is_positive() && ! is_negative()
```

<a id="sym-1651423"></a>

## boost::geometry::detail::distance_measure::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 50 · function

```
bool boost::geometry::detail::distance_measure::is_positive() const
```

AST · строки 50–50

```
50 Возвращает measure > T(0)
```

<a id="sym-1651424"></a>

## boost::geometry::detail::distance_measure::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 54 · function

```
bool boost::geometry::detail::distance_measure::is_negative() const
```

AST · строки 54–54

```
54 Возвращает measure < T(0)
```

<a id="sym-1651425"></a>

## boost::geometry::detail_dispatch::get_distance_measure::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 78 · function

```
result_type boost::geometry::detail_dispatch::get_distance_measure::apply(SegmentPoint const &,SegmentPoint const &,Point const &)
```

AST · строки 78–83

```
81 Объявляет — result_type const result;
82 Возвращает result
```

<a id="sym-1651426"></a>

## boost::geometry::detail_dispatch::get_distance_measure::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 97 · function

```
result_type boost::geometry::detail_dispatch::get_distance_measure::apply(SegmentPoint const & p1,SegmentPoint const & p2,Point const & p)
```

AST · строки 97–107

```
103 Объявляет — auto const line = detail::make::make_infinite_line<CalculationType>(p1, p2);
104 Объявляет — result_type result;
105 Записывает в result.measure значение arithmetic::side_value(line, p)
106 Возвращает result
```

<a id="sym-1651427"></a>

## boost::geometry::detail::get_distance_measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 120 · function

```
auto boost::geometry::detail::get_distance_measure(SegmentPoint const & p1,SegmentPoint const & p2,Point const & p,Strategies const &)
```

AST · строки 120–145

```
123 Операция — using calc_t = typename select_coordinate_type<SegmentPoint, Point>::type;
128 Объявляет — auto identical = [](auto const& point1, auto const& point2) { return geometry::get<0>(point1) == geometry::get<0>(point2) && geometry::get<1>(point1) == geometry::get<1>(point2); };
134 Если (identical(p1, p) || identical(p2, p))
136   Объявляет — detail::distance_measure<calc_t> const result;
137   Возвращает result
140 Возвращает detail_dispatch::get_distance_measure < calc_t, typename Strategies::cs_tag >::apply(p1, p2, p)
```

<a id="sym-1651428"></a>

## boost::geometry::detail::get_distance_measure::__anon88a37cb20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_distance_measure.hpp, строка 129 · function

```
boost::geometry::detail::get_distance_measure::__anon88a37cb20102(auto const& point1, auto const& point2)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — []
130 Возвращает geometry::get<0>(point1) == geometry::get<0>(point2) && geometry::get<1>(point1) == geometry::get<1>(point2)
```

<a id="sym-1651429"></a>

## boost::geometry::detail::get_intersection_points::get_turn_without_info::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_intersection_points.hpp, строка 52 · function

```
OutputIterator boost::geometry::detail::get_intersection_points::get_turn_without_info::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const &,Strategy const & strategy,OutputIterator out)
```

AST · строки 52–76

```
58 Операция — using turn_point_type = typename TurnInfo::point_type;
60 Операция — using policy_type = policies::relate::segments_intersection_points < segment_intersection_points<turn_point_type> >;
65 Объявляет — typename policy_type::return_type const result = strategy.relate().apply(range_p, range_q, policy_type());
68 Цикл — for (std::size_t i = 0; i < result.count; i++)
70   Объявляет — TurnInfo tp;
71   Вызывает geometry::convert(result.intersections[i], tp.point)
72   Записывает в *out++ значение tp
75 Возвращает out
```

<a id="sym-1651430"></a>

## boost::geometry::get_intersection_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_intersection_points.hpp, строка 92 · function

```
void boost::geometry::get_intersection_points(Geometry1 const & geometry1,Geometry2 const & geometry2,Turns & turns,Strategy const & strategy)
```

AST с фрагментами · строки 92–131

```
97 Вызывает concepts::check_concepts_and_equal_dimensions<Geometry1 const, Geometry2 const>()
99 Операция — using turn_policy_t = detail::get_intersection_points::get_turn_without_info < point_type_t<Geometry1>, point_type_t<Geometry2>, typename boost::range_value<Turns>::type >;
106 Объявляет — detail::get_turns::no_interrupt_policy interrupt_policy;
108 Операция — std::conditional_t < reverse_dispatch<Geometry1, Geometry2>::type::value, dispatch::get_turns_reversed < tag_t<Geometry1>, tag_t<Geometry2>, Geometry1, Geometry2, false, false, turn_policy_t >, dispatch::get_turns < tag_t<Geometry1>, tag_t<Geometry2>, Geometry1, Geometry2, false, false, turn_policy_t > >::apply(0, geometry1, 1, geometry2, strategy, turns, interrupt_policy)
```

<a id="sym-1651431"></a>

## boost::geometry::detail::overlay::get_relative_order::value_via_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_relative_order.hpp, строка 42 · function

```
int boost::geometry::detail::overlay::get_relative_order::value_via_product(Point const & ti,Point const & tj,Point const & ui,Point const & uj,int factor,SideStrategy const & strategy)
```

AST · строки 42–57

```
46 Объявляет — int const side_ti_u = strategy.apply(ti, tj, ui);
47 Объявляет — int const side_tj_u = strategy.apply(ti, tj, uj);
49 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_RELATIVE_ORDER
50   Операция — std::cout << (factor == 1 ? " r//s " : " s//r ") << side_ti_u << " / " << side_tj_u
54 Возвращает side_ti_u * side_tj_u >= 0 ? factor * (side_ti_u != 0 ? side_ti_u : side_tj_u) : 0
```

<a id="sym-1651432"></a>

## boost::geometry::detail::overlay::get_relative_order::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_relative_order.hpp, строка 61 · function

```
int boost::geometry::detail::overlay::get_relative_order::apply(Point1 const & pi,Point1 const & pj,Point1 const & ri,Point1 const & rj,Point1 const & si,Point1 const & sj,SideStrategy const & strategy)
```

AST · строки 61–92

```
67 Объявляет — int const side_ri_p = strategy.apply(pi, pj, ri);
68 Объявляет — int const side_si_p = strategy.apply(pi, pj, si);
70 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_RELATIVE_ORDER
71   Объявляет — int const side_rj_p = strategy::apply(pi, pj, rj);
72   Объявляет — int const side_sj_p = strategy::apply(pi, pj, sj);
73   Операция — std::cout << "r//p: " << side_ri_p << " / " << side_rj_p
74   Операция — std::cout << " s//p: " << side_si_p << " / " << side_sj_p
77 Объявляет — int value = value_via_product(si, sj, ri, rj, 1, strategy);
78 Если (value == 0)
80   Записывает в value значение value_via_product(ri, rj, si, sj, -1, strategy)
83 Объявляет — int const order = side_ri_p * side_ri_p * side_si_p * value;
85 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_RELATIVE_ORDER
86   Операция — std::cout << " o: " << order << std::endl << std::endl
91 Возвращает order
```

<a id="sym-1651433"></a>

## boost::geometry::detail::overlay::get_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 52 · function

```
boost::range_value<Range>::type const & boost::geometry::detail::overlay::get_ring::apply(ring_identifier const & id,Range const & container)
```

Возвращает результат range::at с аргументами container, id.multi_index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает range::at(container, id.multi_index)
```

<a id="sym-1651434"></a>

## boost::geometry::detail::overlay::get_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 63 · function

```
Ring const & boost::geometry::detail::overlay::get_ring::apply(ring_identifier const &,Ring const & ring)
```

Границы Ctags · строки 63–66

```
65 Возвращает ring
```

<a id="sym-1651435"></a>

## boost::geometry::detail::overlay::get_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 74 · function

```
Box const & boost::geometry::detail::overlay::get_ring::apply(ring_identifier const &,Box const & box)
```

Границы Ctags · строки 74–78

```
77 Возвращает box
```

<a id="sym-1651436"></a>

## boost::geometry::detail::overlay::get_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 86 · function

```
ring_return_type_t<Polygon const> const boost::geometry::detail::overlay::get_ring::apply(ring_identifier const & id,Polygon const & polygon)
```

AST · строки 86–98

```
90 Вызывает BOOST_GEOMETRY_ASSERT ( id.ring_index >= -1 && id.ring_index < int(boost::size(interior_rings(polygon))) )
95 Возвращает id.ring_index < 0 ? exterior_ring(polygon) : range::at(interior_rings(polygon), id.ring_index)
```

<a id="sym-1651437"></a>

## boost::geometry::detail::overlay::get_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 106 · function

```
ring_type_t<MultiPolygon> const & boost::geometry::detail::overlay::get_ring::apply(ring_identifier const & id,MultiPolygon const & multi_polygon)
```

Границы Ctags · строки 106–117

```
110 Вызывает BOOST_GEOMETRY_ASSERT ( id.multi_index >= 0 && id.multi_index < int(boost::size(multi_polygon)) )
115 Возвращает get_ring<polygon_tag>::apply(id, range::at(multi_polygon, id.multi_index))
```

<a id="sym-1651438"></a>

## boost::geometry::detail::overlay::segment_count_on_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 122 · function

```
signed_size_type boost::geometry::detail::overlay::segment_count_on_ring(Geometry const & geometry,ring_identifier const & ring_id)
```

AST · строки 122–130

```
125 Операция — using tag = geometry::tag_t<Geometry>;
129 Возвращает geometry::num_points(detail::overlay::get_ring<tag>::apply(ring_id, geometry), true) - 1
```

<a id="sym-1651439"></a>

## boost::geometry::detail::overlay::segment_count_on_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 134 · function

```
signed_size_type boost::geometry::detail::overlay::segment_count_on_ring(Geometry const & geometry,segment_identifier const & seg_id)
```

AST · строки 134–138

```
137 Возвращает segment_count_on_ring(geometry, ring_identifier(0, seg_id.multi_index, seg_id.ring_index))
```

<a id="sym-1651440"></a>

## boost::geometry::detail::overlay::segment_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_ring.hpp, строка 145 · function

```
signed_size_type boost::geometry::detail::overlay::segment_distance(Geometry const & geometry,segment_identifier const & first,segment_identifier const & second)
```

AST · строки 145–162

```
149 Вызывает BOOST_ASSERT(second.source_index == first.source_index)
150 Вызывает BOOST_ASSERT(second.multi_index == first.multi_index)
151 Вызывает BOOST_ASSERT(second.ring_index == first.ring_index)
153 Объявляет — signed_size_type const result = second.segment_index - first.segment_index;
154 Если (second.segment_index >= first.segment_index)
156   Возвращает result
161 Возвращает segment_count_on_ring(geometry, first) + result
```

<a id="sym-1651441"></a>

## boost::geometry::turn_info_exception::turn_info_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 44 · function

```
boost::geometry::turn_info_exception::turn_info_exception(char const method)
```

AST · строки 44–48

```
46 Записывает в message значение "Boost.Geometry Turn exception: "
47 Обновляет message операцией += с method
```

<a id="sym-1651442"></a>

## boost::geometry::turn_info_exception::What

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 50 · function

```
char const * boost::geometry::turn_info_exception::What() const
```

Возвращает результат message.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает message.c_str()
```

<a id="sym-1651443"></a>

## boost::geometry::detail::overlay::base_turn_handler::opposite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 87 · function

```
bool boost::geometry::detail::overlay::base_turn_handler::opposite(int side1,int side2)
```

AST · строки 87–92

```
91 Возвращает side1 * side2 == -1
```

<a id="sym-1651444"></a>

## boost::geometry::detail::overlay::base_turn_handler::same

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 95 · function

```
bool boost::geometry::detail::overlay::base_turn_handler::same(int side1,int side2)
```

AST · строки 95–98

```
97 Возвращает side1 * side2 == 1
```

<a id="sym-1651445"></a>

## boost::geometry::detail::overlay::base_turn_handler::both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 102 · function

```
void boost::geometry::detail::overlay::base_turn_handler::both(TurnInfo & ti,operation_type const op)
```

AST · строки 102–106

```
104 Записывает в ti.operations[0].operation значение op
105 Записывает в ti.operations[1].operation значение op
```

<a id="sym-1651446"></a>

## boost::geometry::detail::overlay::base_turn_handler::ui_else_iu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 110 · function

```
void boost::geometry::detail::overlay::base_turn_handler::ui_else_iu(bool condition,TurnInfo & ti)
```

AST · строки 110–116

```
112 Записывает в ti.operations[0].operation значение condition ? operation_union : operation_intersection
114 Записывает в ti.operations[1].operation значение condition ? operation_intersection : operation_union
```

<a id="sym-1651447"></a>

## boost::geometry::detail::overlay::base_turn_handler::uu_else_ii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 120 · function

```
void boost::geometry::detail::overlay::base_turn_handler::uu_else_ii(bool condition,TurnInfo & ti)
```

Передаёт управление both с аргументами ti, condition ? operation_union : operation_intersection. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает both(ti, condition ? operation_union : operation_intersection)
```

<a id="sym-1651448"></a>

## boost::geometry::detail::overlay::base_turn_handler::assign_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 126 · function

```
void boost::geometry::detail::overlay::base_turn_handler::assign_point(TurnInfo & ti,method_type method,IntersectionInfo const & info,unsigned int index)
```

AST · строки 126–137

```
130 Записывает в ti.method значение method
132 Вызывает BOOST_GEOMETRY_ASSERT(index < info.count)
134 Вызывает geometry::convert(info.intersections[index], ti.point)
135 Записывает в ti.operations[0].fraction значение info.fractions[index].ra
136 Записывает в ti.operations[1].fraction значение info.fractions[index].rb
```

<a id="sym-1651449"></a>

## boost::geometry::detail::overlay::base_turn_handler::assign_point_and_correct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 140 · function

```
void boost::geometry::detail::overlay::base_turn_handler::assign_point_and_correct(TurnInfo & ti,method_type method,IntersectionInfo const & info,DirInfo const & dir_info)
```

AST · строки 140–171

```
144 Записывает в ti.method значение method
148 Объявляет — static int const index = 0;
150 Вызывает geometry::convert(info.intersections[index], ti.point)
152 Цикл — for (int i = 0; i < 2; i++)
154   Если (dir_info.arrival[i] == 1)
158     Записывает в ti.operations[i].fraction значение {1, 1}
160   Иначе
160     Если (dir_info.arrival[i] == -1)
163       Записывает в ti.operations[i].fraction значение {0, 1}
165     Иначе
167       Записывает в ti.operations[i].fraction значение i == 0 ? info.fractions[index].ra : info.fractions[index].rb
```

<a id="sym-1651450"></a>

## boost::geometry::detail::overlay::base_turn_handler::non_opposite_to_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 174 · function

```
unsigned int boost::geometry::detail::overlay::base_turn_handler::non_opposite_to_index(IntersectionInfo const & info)
```

AST · строки 174–178

```
176 Возвращает info.fractions[0].rb < info.fractions[1].rb ? 1 : 0
```

<a id="sym-1651451"></a>

## boost::geometry::detail::overlay::turn_info_verification_functions::distance_measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 188 · function

```
select_coordinate_type<Point1,Point2>::type boost::geometry::detail::overlay::turn_info_verification_functions::distance_measure(Point1 const & a,Point2 const & b)
```

AST · строки 188–197

```
192 Операция — using coor_t = typename select_coordinate_type<Point1, Point2>::type;
194 Объявляет — coor_t const dx = get<0>(a) - get<0>(b);
195 Объявляет — coor_t const dy = get<1>(a) - get<1>(b);
196 Возвращает dx * dx + dy * dy
```

<a id="sym-1651452"></a>

## boost::geometry::detail::overlay::turn_info_verification_functions::set_both_verified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 208 · function

```
void boost::geometry::detail::overlay::turn_info_verification_functions::set_both_verified(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,UmbrellaStrategy const & umbrella_strategy,std::size_t index_p,std::size_t index_q,TurnInfo & ti)
```

AST · строки 208–265

```
215 Вызывает BOOST_GEOMETRY_ASSERT(IndexP + IndexQ == 1)
216 Вызывает BOOST_GEOMETRY_ASSERT(index_p > 0 && index_p <= 2)
217 Вызывает BOOST_GEOMETRY_ASSERT(index_q > 0 && index_q <= 2)
219 Операция — using distance_measure_result_type = geometry::coordinate_type_t<decltype(ti.point)>;
221 Объявляет — bool const p_in_range = index_p < range_p.size();
222 Объявляет — bool const q_in_range = index_q < range_q.size();
223 Записывает в ti.operations[IndexP].remaining_distance значение p_in_range ? distance_measure(ti.point, range_p.at(index_p)) : distance_measure_result_type{0}
227 Записывает в ti.operations[IndexQ].remaining_distance значение q_in_range ? distance_measure(ti.point, range_q.at(index_q)) : distance_measure_result_type{0}
232 Если (p_in_range && q_in_range)
237   Объявляет — bool const p_closer = ti.operations[IndexP].remaining_distance < ti.operations[IndexQ].remaining_distance;
240   Объявляет — auto const dm = p_closer ? get_distance_measure(range_q.at(index_q - 1), range_q.at(index_q), range_p.at(index_p), umbrella_strategy) : get_distance_measure(range_p.at(index_p - 1), range_p.at(index_p), range_q.at(index_q), umbrella_strategy);
249   Если (! dm.is_zero())
253     Объявляет — bool const p_left = p_closer ? dm.is_positive() : dm.is_negative();
256     Записывает в ti.operations[IndexP].operation значение p_left ? operation_union : operation_intersection
258     Записывает в ti.operations[IndexQ].operation значение p_left ? operation_intersection : operation_union
260     Завершает вызов без значения
264 Вызывает base_turn_handler::both(ti, operation_continue)
```

<a id="sym-1651453"></a>

## boost::geometry::detail::overlay::turn_info_verification_functions::both_collinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 276 · function

```
void boost::geometry::detail::overlay::turn_info_verification_functions::both_collinear(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,UmbrellaStrategy const & umbrella_strategy,std::size_t index_p,std::size_t index_q,TurnInfo & ti)
```

AST с фрагментами · строки 276–292

```
283 Фрагмент с неоднозначным синтаксисом — if
283 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (VerifyPolicy::use_side_verification)
288 Операция — else { base_turn_handler::both(ti, operation_continue); }
```

<a id="sym-1651454"></a>

## boost::geometry::detail::overlay::turn_info_verification_functions::verified_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 300 · function

```
int boost::geometry::detail::overlay::turn_info_verification_functions::verified_side(int side,UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,UmbrellaStrategy const & umbrella_strategy,int index_p,int index_q)
```

AST с фрагментами · строки 300–329

```
306 Фрагмент с неоднозначным синтаксисом — if
306 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (VerifyPolicy::use_side_verification)
328 Возвращает side
```

<a id="sym-1651455"></a>

## boost::geometry::detail::overlay::touch_interior::handle_as_touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 350 · function

```
bool boost::geometry::detail::overlay::touch_interior::handle_as_touch(IntersectionInfo const & info,SideCalculator const & side,UniqueSubRange1 const & non_touching_range,UniqueSubRange2 const & other_range)
```

AST с фрагментами · строки 350–410

```
355 Если (! VerifyPolicy::use_handle_as_touch)
357   Возвращает false
359 Иначе
361   Объявляет — bool const has_k = ! non_touching_range.is_last_segment() && ! other_range.is_last_segment();
363   Если (has_k && (same(side.pj_wrt_q1(), side.qj_wrt_p2()) || same(side.pj_wrt_q2(), side.qj_wrt_p1())))
372     Возвращает false
405   Объявляет — auto const dm = fun::distance_measure(info.intersections[0], non_touching_range.at(1));
406   Объявляет — decltype(dm) const zero = 0;
407   Объявляет — bool const result = math::equals(dm, zero);
408   Возвращает result
```

<a id="sym-1651456"></a>

## boost::geometry::detail::overlay::touch_interior::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 423 · function

```
void boost::geometry::detail::overlay::touch_interior::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo & ti,IntersectionInfo const & intersection_info,DirInfo const & dir_info,SidePolicy const & side,UmbrellaStrategy const & umbrella_strategy)
```

AST · строки 423–548

```
431 Вызывает assign_point_and_correct(ti, method_touch_interior, intersection_info, dir_info)
439 Вызывает BOOST_STATIC_ASSERT(Index <= 1)
440 Объявляет — static unsigned int const index_p = Index;
441 Объявляет — static unsigned int const index_q = 1 - Index;
443 Объявляет — bool const has_pk = ! range_p.is_last_segment();
444 Объявляет — bool const has_qk = ! range_q.is_last_segment();
445 Объявляет — int const side_qi_p = dir_info.sides.template get<index_q, 0>();
446 Объявляет — int const side_qk_p = has_qk ? side.qk_wrt_p1() : 0;
448 Если (side_qi_p == -side_qk_p)
453   Объявляет — unsigned int index = side_qk_p == -1 ? index_p : index_q;
454   Записывает в ti.operations[index].operation значение operation_union
455   Записывает в ti.operations[1 - index].operation значение operation_intersection
456   Завершает вызов без значения
459 Объявляет — int const side_qk_q = has_qk ? side.qk_wrt_q1() : 0;
462 Объявляет — int const side_pj_q2 = has_qk ? side.pj_wrt_q2() : 0;
464 Если (side_qi_p == -1 && side_qk_p == -1 && side_qk_q == 1)
468   Вызывает both(ti, operation_intersection)
469   Записывает в ti.touch_only значение true
471 Иначе
471   Если (side_qi_p == 1 && side_qk_p == 1 && side_qk_q == -1)
473     Если (has_qk && side_pj_q2 == -1)
478       Вызывает both(ti, operation_union)
480     Иначе
485       Записывает в ti.operations[index_p].operation значение operation_union
486       Записывает в ti.operations[index_q].operation значение operation_blocked
488     Записывает в ti.touch_only значение true
490   Иначе
490     Если (side_qi_p == side_qk_p && side_qi_p == side_qk_q)
496       Объявляет — unsigned int index = side_qk_q == 1 ? index_q : index_p;
497       Если (has_qk && side_pj_q2 == 0)
501         Записывает в index значение 1 - index
504       Если (has_pk && has_qk && opposite(side_pj_q2, side_qi_p))
507         Объявляет — int const side_qj_p1 = side.qj_wrt_p1();
508         Объявляет — int const side_qj_p2 = side.qj_wrt_p2();
510         Если (same(side_qj_p1, side_qj_p2))
512           Объявляет — int const side_pj_q1 = side.pj_wrt_q1();
513           Если (opposite(side_pj_q1, side_pj_q2))
515             Записывает в index значение 1 - index
520       Записывает в ti.operations[index].operation значение operation_union
521       Записывает в ti.operations[1 - index].operation значение operation_intersection
522       Записывает в ti.touch_only значение true
524     Иначе
524       Если (side_qk_p == 0)
527         Если (side_qk_q == side_qi_p)
529           Вызывает fun::template both_collinear<index_p, index_q>(range_p, range_q, umbrella_strategy, 1, 2, ti)
532         Иначе
537           Записывает в ti.operations[index_p].operation значение side_qk_q == 1 ? operation_intersection : operation_union
540           Записывает в ti.operations[index_q].operation значение operation_blocked
543       Иначе
546         Записывает в ti.method значение method_error
```

<a id="sym-1651457"></a>

## boost::geometry::detail::overlay::touch::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 561 · function

```
bool boost::geometry::detail::overlay::touch::between(int side1,int side2,int turn)
```

AST · строки 561–564

```
563 Возвращает side1 == side2 && ! opposite(side1, turn)
```

<a id="sym-1651458"></a>

## boost::geometry::detail::overlay::touch::handle_imperfect_touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 572 · function

```
bool boost::geometry::detail::overlay::touch::handle_imperfect_touch(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,int side_pk_q2,UmbrellaStrategy const & umbrella_strategy,TurnInfo & ti)
```

AST с фрагментами · строки 572–647

```
578 Если (! VerifyPolicy::use_handle_imperfect_touch)
580   Возвращает false
582 Иначе
615   Объявляет — auto has_distance = [&](auto const& r1, auto const& r2) -> bool { auto const d1 = get_distance_measure(r1.at(0), r1.at(1), r2.at(1), umbrella_strategy); auto const d2 = get_distance_measure(r2.at(1), r2.at(2), r1.at(0), umbrella_strategy); return d1.measure > 0 && d2.measure > 0; };
622   Если (side_pk_q2 == -1 && has_distance(range_p, range_q))
628     Записывает в ti.operations[0].operation значение operation_blocked
631     Записывает в ti.operations[1].operation значение operation_union
632     Записывает в ti.touch_only значение true
633     Возвращает true
636   Если (side_pk_q2 == 1 && has_distance(range_q, range_p))
640     Записывает в ti.operations[0].operation значение operation_union
641     Записывает в ti.operations[1].operation значение operation_blocked
642     Записывает в ti.touch_only значение true
643     Возвращает true
645   Возвращает false
```

<a id="sym-1651459"></a>

## boost::geometry::detail::overlay::touch::handle_imperfect_touch::__anon3b9acb2a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 616 · function

```
bool boost::geometry::detail::overlay::touch::handle_imperfect_touch::__anon3b9acb2a0102(auto const& r1, auto const& r2)
```

Лямбда AST · строки 616–620

```
615 Захват лямбды — [&]
617 Объявляет — auto const d1 = get_distance_measure(r1.at(0), r1.at(1), r2.at(1), umbrella_strategy);
618 Объявляет — auto const d2 = get_distance_measure(r2.at(1), r2.at(2), r1.at(0), umbrella_strategy);
619 Возвращает d1.measure > 0 && d2.measure > 0
```

<a id="sym-1651460"></a>

## boost::geometry::detail::overlay::touch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 658 · function

```
void boost::geometry::detail::overlay::touch::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo & ti,IntersectionInfo const & intersection_info,DirInfo const & dir_info,SideCalculator const & side,UmbrellaStrategy const & umbrella_strategy)
```

AST · строки 658–840

```
666 Вызывает assign_point_and_correct(ti, method_touch, intersection_info, dir_info)
668 Объявляет — bool const has_pk = ! range_p.is_last_segment();
669 Объявляет — bool const has_qk = ! range_q.is_last_segment();
671 Объявляет — int const side_pk_q1 = has_pk ? side.pk_wrt_q1() : 0;
673 Объявляет — int const side_qi_p1 = fun::verified_side(dir_info.sides.template get<1, 0>(), range_p, range_q, umbrella_strategy, 0, 0);
675 Объявляет — int const side_qk_p1 = has_qk ? fun::verified_side(side.qk_wrt_p1(), range_p, range_q, umbrella_strategy, 0, 2) : 0;
682 Если (! opposite(side_qi_p1, side_qk_p1))
684   Объявляет — int const side_pk_q2 = has_pk && has_qk ? side.pk_wrt_q2() : 0;
685   Объявляет — int const side_pk_p = has_pk ? side.pk_wrt_p1() : 0;
686   Объявляет — int const side_qk_q = has_qk ? side.qk_wrt_q1() : 0;
688   Объявляет — bool const q_turns_left = side_qk_q == 1;
690   Объявляет — bool const block_q = side_qk_p1 == 0 && ! same(side_qi_p1, side_qk_q) ;
697   Если (side_pk_p == side_qi_p1 || side_pk_p == side_qk_p1 || (side_qi_p1 == 0 && side_qk_p1 == 0 && side_pk_p != -1))
701     Если (side_qk_p1 == 0 && side_pk_q1 == 0 && has_pk && has_qk && opposite(side.pi_wrt_q1(), side.qk_wrt_p2()) && handle_imperfect_touch(range_p, range_q, side_pk_q2, umbrella_strategy, ti))
708       Завершает вызов без значения
712     Если (side_pk_q2 == 0 && ! block_q)
714       Вызывает fun::template both_collinear<0, 1>(range_p, range_q, umbrella_strategy, 2, 2, ti)
716       Завершает вызов без значения
721     Если (side_pk_q1 == 0)
723       Записывает в ti.operations[0].operation значение operation_blocked
726       Записывает в ti.operations[1].operation значение block_q ? operation_blocked : q_turns_left ? operation_intersection : operation_union
729       Завершает вызов без значения
734     Если (between(side_pk_q1, side_pk_q2, side_qk_q))
736       Вызывает ui_else_iu(q_turns_left, ti)
737       Если (block_q)
739         Записывает в ti.operations[1].operation значение operation_blocked
741       Завершает вызов без значения
746     Если (side_pk_q2 == -side_qk_q)
748       Вызывает ui_else_iu(! q_turns_left, ti)
749       Записывает в ti.touch_only значение true
750       Завершает вызов без значения
755     Если (side_pk_q1 == -side_qk_q)
757       Вызывает uu_else_ii(! q_turns_left, ti)
758       Если (block_q)
760         Записывает в ti.operations[1].operation значение operation_blocked
762       Иначе
764         Записывает в ti.touch_only значение true
766       Завершает вызов без значения
769   Иначе
772     Записывает в ti.operations[0].operation значение q_turns_left ? operation_intersection : operation_union
775     Записывает в ti.operations[1].operation значение block_q ? operation_blocked : side_qi_p1 == 1 || side_qk_p1 == 1 ? operation_union : operation_intersection
780     Если (! block_q)
782       Записывает в ti.touch_only значение true
785     Завершает вызов без значения
788 Иначе
792   Объявляет — int const side_pk_p = has_pk ? fun::verified_side(side.pk_wrt_p1(), range_p, range_p, umbrella_strategy, 0, 2) : 0;
796   Объявляет — bool const right_to_left = side_qk_p1 == 1;
799   Если (side_pk_p == side_qi_p1)
802     Если (side_pk_q1 == 0)
804       Записывает в ti.operations[0].operation значение operation_blocked
805       Записывает в ti.operations[1].operation значение right_to_left ? operation_union : operation_intersection
807       Завершает вызов без значения
810     Если (side_pk_q1 == side_qk_p1)
812       Вызывает uu_else_ii(right_to_left, ti)
813       Записывает в ti.touch_only значение true
814       Завершает вызов без значения
819   Если (side_pk_p == side_qk_p1)
821     Объявляет — int const side_pk_q2 = has_pk ? side.pk_wrt_q2() : 0;
824     Если (side_pk_q2 == 0)
826       Вызывает both(ti, operation_continue)
827       Завершает вызов без значения
829     Если (side_pk_q2 == side_qk_p1)
831       Вызывает ui_else_iu(right_to_left, ti)
832       Записывает в ti.touch_only значение true
833       Завершает вызов без значения
837   Вызывает ui_else_iu(! right_to_left, ti)
838   Завершает вызов без значения
```

<a id="sym-1651461"></a>

## boost::geometry::detail::overlay::equal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 862 · function

```
void boost::geometry::detail::overlay::equal::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo & ti,IntersectionInfo const & info,DirInfo const &,SideCalculator const & side,UmbrellaStrategy const & umbrella_strategy)
```

AST · строки 862–916

```
871 Вызывает assign_point(ti, method_equal, info, non_opposite_to_index(info))
873 Объявляет — bool const has_pk = ! range_p.is_last_segment();
874 Объявляет — bool const has_qk = ! range_q.is_last_segment();
876 Объявляет — int const side_pk_q2 = has_pk && has_qk ? side.pk_wrt_q2() : 0;
877 Объявляет — int const side_pk_p = has_pk ? side.pk_wrt_p1() : 0;
878 Объявляет — int const side_qk_p = has_qk ? side.qk_wrt_p1() : 0;
880 Если (has_pk && has_qk && side_pk_p == side_qk_p)
884   Объявляет — int const side_qk_p2 = side.qk_wrt_p2();
886   Если (opposite(side_qk_p2, side_pk_q2))
888     Вызывает ui_else_iu(side_pk_q2 == 1, ti)
889     Завершает вызов без значения
897 Если (side_pk_q2 == 0 && side_pk_p == side_qk_p)
899   Вызывает fun::template both_collinear<0, 1>(range_p, range_q, umbrella_strategy, 2, 2, ti)
900   Завершает вызов без значения
905 Если (! opposite(side_pk_p, side_qk_p))
908   Вызывает ui_else_iu(side_pk_q2 != -1, ti)
910 Иначе
914   Вызывает ui_else_iu(side_pk_p != -1, ti)
```

<a id="sym-1651462"></a>

## boost::geometry::detail::overlay::start::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 935 · function

```
bool boost::geometry::detail::overlay::start::apply(UniqueSubRange1 const &,UniqueSubRange2 const &,TurnInfo & ti,IntersectionInfo const & info,DirInfo const & dir_info,SideCalculator const & side,UmbrellaStrategy const &)
```

AST с фрагментами · строки 935–976

```
943 Если (! VerifyPolicy::use_start_turn)
945   Возвращает false
947 Иначе
950   Вызывает BOOST_GEOMETRY_ASSERT(dir_info.how_a != dir_info.how_b)
951   Вызывает BOOST_GEOMETRY_ASSERT(dir_info.how_a == -1 || dir_info.how_b == -1)
952   Вызывает BOOST_GEOMETRY_ASSERT(dir_info.how_a == 0 || dir_info.how_b == 0)
954   Если (dir_info.how_b == -1)
962     Объявляет — int const side_qj_p1 = side.qj_wrt_p1();
963     Вызывает ui_else_iu(side_qj_p1 == -1, ti)
965   Иначе
965     Если (dir_info.how_a == -1)
968       Объявляет — int const side_pj_q1 = side.pj_wrt_q1();
969       Вызывает ui_else_iu(side_pj_q1 == 1, ti)
973   Вызывает assign_point_and_correct(ti, method_start, info, dir_info)
974   Возвращает true
```

<a id="sym-1651463"></a>

## boost::geometry::detail::overlay::equal_opposite::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 994 · function

```
void boost::geometry::detail::overlay::equal_opposite::apply(UniqueSubRange1 const &,UniqueSubRange2 const &,TurnInfo tp,OutputIterator & out,IntersectionInfo const & intersection_info)
```

AST с фрагментами · строки 994–1015

```
1002 Фрагмент с неоднозначным синтаксисом — if
1002 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (AssignPolicy::include_opposite)
```

<a id="sym-1651464"></a>

## boost::geometry::detail::overlay::collinear::handle_as_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1034 · function

```
bool boost::geometry::detail::overlay::collinear::handle_as_equal(IntersectionInfo const & info,UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,DirInfo const & dir_info)
```

AST с фрагментами · строки 1034–1059

```
1039 Если (! VerifyPolicy::use_handle_as_equal)
1041   Возвращает false
1043 Иначе
1045   Объявляет — int const arrival_p = dir_info.arrival[0];
1046   Объявляет — int const arrival_q = dir_info.arrival[1];
1047   Если (arrival_p * arrival_q != -1 || info.count != 2)
1050     Возвращает false
1053   Объявляет — auto const dm = arrival_p == 1 ? fun::distance_measure(info.intersections[1], range_q.at(1)) : fun::distance_measure(info.intersections[1], range_p.at(1));
1056   Объявляет — decltype(dm) const zero = 0;
1057   Возвращает math::equals(dm, zero)
```

<a id="sym-1651465"></a>

## boost::geometry::detail::overlay::collinear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1116 · function

```
void boost::geometry::detail::overlay::collinear::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo & ti,IntersectionInfo const & info,DirInfo const & dir_info,SidePolicy const & side)
```

AST · строки 1116–1164

```
1125 Вызывает assign_point(ti, method_collinear, info, non_opposite_to_index(info))
1127 Объявляет — int const arrival_p = dir_info.arrival[0];
1129 Вызывает BOOST_GEOMETRY_ASSERT(arrival_p != 0)
1131 Объявляет — bool const has_pk = ! range_p.is_last_segment();
1132 Объявляет — bool const has_qk = ! range_q.is_last_segment();
1133 Объявляет — int const side_p = has_pk ? side.pk_wrt_p1() : 0;
1134 Объявляет — int const side_q = has_qk ? side.qk_wrt_q1() : 0;
1137 Объявляет — int const side_p_or_q = arrival_p == 1 ? side_p : side_q ;
1143 Объявляет — int const product = arrival_p * side_p_or_q;
1145 Если (product == 0)
1147   Вызывает both(ti, operation_continue)
1149 Иначе
1151   Вызывает ui_else_iu(product == 1, ti)
1156 Записывает в ti.operations[0].remaining_distance значение side_p == 0 && has_pk ? fun::distance_measure(ti.point, range_p.at(2)) : fun::distance_measure(ti.point, range_p.at(1))
1160 Записывает в ti.operations[1].remaining_distance значение side_q == 0 && has_qk ? fun::distance_measure(ti.point, range_q.at(2)) : fun::distance_measure(ti.point, range_q.at(1))
```

<a id="sym-1651466"></a>

## boost::geometry::detail::overlay::collinear_opposite::set_tp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1200 · function

```
bool boost::geometry::detail::overlay::collinear_opposite::set_tp(int side_rk_r,TurnInfo & tp,IntersectionInfo const & intersection_info)
```

AST с фрагментами · строки 1200–1242

```
1203 Вызывает BOOST_STATIC_ASSERT(Index <= 1)
1205 Объявляет — operation_type blocked = operation_blocked;
1206 Выбор ветви — switch(side_rk_r)
1208   Ветка 1
1210     Записывает в tp.operations[Index].operation значение operation_intersection
1211     Выходит из ближайшего цикла или switch — break;
1212   Ветка -1
1214     Записывает в tp.operations[Index].operation значение operation_union
1215     Выходит из ближайшего цикла или switch — break;
1216   Ветка 0
1222     Если (AssignPolicy::include_opposite)
1224       Записывает в tp.operations[Index].operation значение operation_opposite
1225       Записывает в blocked значение operation_opposite
1227     Иначе
1229       Возвращает false
1231     Выходит из ближайшего цикла или switch — break;
1235 Записывает в tp.operations[1 - Index].operation значение blocked
1240 Вызывает assign_point(tp, method_collinear, intersection_info, 1 - Index)
1241 Возвращает true
```

<a id="sym-1651467"></a>

## boost::geometry::detail::overlay::collinear_opposite::empty_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1245 · function

```
void boost::geometry::detail::overlay::collinear_opposite::empty_transformer(TurnInfo &)
```

AST · строки 1245–1245

```
1245 Пустое тело функции.
```

<a id="sym-1651468"></a>

## boost::geometry::detail::overlay::collinear_opposite::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1255 · function

```
void boost::geometry::detail::overlay::collinear_opposite::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,OutputIterator & out,IntersectionInfo const & intersection_info,SidePolicy const & side)
```

Передаёт управление apply с аргументами range_p, range_q, tp_model, out, intersection_info, side, empty_transformer. Сам вызов записан как отдельная инструкция.

AST · строки 1255–1268

```
1266 Вызывает apply(range_p, range_q, tp_model, out, intersection_info, side, empty_transformer)
```

<a id="sym-1651469"></a>

## boost::geometry::detail::overlay::collinear_opposite::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1279 · function

```
void boost::geometry::detail::overlay::collinear_opposite::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,OutputIterator & out,IntersectionInfo const & info,SidePolicy const & side,TurnTransformer turn_transformer)
```

AST с фрагментами · строки 1279–1334

```
1291 Объявляет — TurnInfo tp = tp_model;
1293 Объявляет — int const arrival_p = info.d_info().arrival[0];
1294 Объявляет — int const arrival_q = info.d_info().arrival[1];
1297 Если ( arrival_p == 1 && ! range_p.is_last_segment() && set_tp<0>(side.pk_wrt_p1(), tp, info.i_info()) )
1301   Вызывает turn_transformer(tp)
1303   Записывает в *out++ значение tp
1307 Если ( arrival_q == 1 && ! range_q.is_last_segment() && set_tp<1>(side.qk_wrt_q1(), tp, info.i_info()) )
1311   Вызывает turn_transformer(tp)
1313   Записывает в *out++ значение tp
1316 Фрагмент с неоднозначным синтаксисом — if
1316 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (AssignPolicy::include_opposite)
```

<a id="sym-1651470"></a>

## boost::geometry::detail::overlay::crosses::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1345 · function

```
void boost::geometry::detail::overlay::crosses::apply(TurnInfo & ti,IntersectionInfo const & intersection_info,DirInfo const & dir_info)
```

AST · строки 1345–1360

```
1349 Вызывает assign_point(ti, method_crosses, intersection_info, 0)
1356 Объявляет — int const side_qi_p1 = dir_info.sides.template get<1, 0>();
1357 Объявляет — unsigned int const index = side_qi_p1 == 1 ? 0 : 1;
1358 Записывает в ti.operations[index].operation значение operation_union
1359 Записывает в ti.operations[1 - index].operation значение operation_intersection
```

<a id="sym-1651471"></a>

## boost::geometry::detail::overlay::only_convert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1366 · function

```
void boost::geometry::detail::overlay::only_convert::apply(TurnInfo & ti,IntersectionInfo const & intersection_info)
```

AST · строки 1366–1371

```
1368 Вызывает assign_point(ti, method_none, intersection_info, 0)
1369 Записывает в ti.operations[0].operation значение operation_continue
1370 Записывает в ti.operations[1].operation значение operation_continue
```

<a id="sym-1651472"></a>

## boost::geometry::detail::overlay::get_turn_info::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info.hpp, строка 1420 · function

```
OutputIterator boost::geometry::detail::overlay::get_turn_info::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,UmbrellaStrategy const & umbrella_strategy,OutputIterator out)
```

AST · строки 1420–1596

```
1427 Операция — using inters_info = intersection_info < UniqueSubRange1, UniqueSubRange2, typename TurnInfo::point_type, UmbrellaStrategy >;
1434 Объявляет — inters_info inters(range_p, range_q, umbrella_strategy);
1436 Объявляет — char const method = inters.d_info().how;
1438 Если (method == 'd')
1441   Возвращает out
1445 Объявляет — TurnInfo tp = tp_model;
1447 Объявляет — bool const handle_as_touch_interior = method == 'm';
1448 Объявляет — bool const handle_as_cross = method == 'i';
1449 Объявляет — bool handle_as_touch = method == 't';
1450 Объявляет — bool handle_as_equal = method == 'e';
1451 Объявляет — bool const handle_as_collinear = method == 'c';
1452 Объявляет — bool const handle_as_degenerate = method == '0';
1453 Объявляет — bool const handle_as_start = method == 's';
1456 Объявляет — bool do_only_convert = method == 'a' || method == 'f';
1458 Если (handle_as_start)
1461   Операция — using handler = start<TurnInfo, verify_policy_aa>;
1462   Если (BOOST_GEOMETRY_CONDITION(AssignPolicy::include_start_turn) && handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy))
1467     Записывает в *out++ значение tp
1469   Иначе
1471     Записывает в do_only_convert значение true
1475 Если (handle_as_touch_interior)
1477   Операция — using handler = touch_interior<TurnInfo, verify_policy_aa>;
1479   Если ( inters.d_info().arrival[1] == 1 )
1482     Если (handler::handle_as_touch(inters.i_info(), inters.sides(), range_p, range_q))
1484       Записывает в handle_as_touch значение true
1486     Иначе
1488       Вызывает handler::template apply<0>(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
1490       Записывает в *out++ значение tp
1493   Иначе
1496     Если (handler::handle_as_touch(inters.i_info(), inters.swapped_sides(), range_q, range_p))
1498       Записывает в handle_as_touch значение true
1500     Иначе
1502       Вызывает handler::template apply<1>(range_q, range_p, tp, inters.i_info(), inters.d_info(), inters.swapped_sides(), umbrella_strategy)
1504       Записывает в *out++ значение tp
1509 Если (handle_as_cross)
1511   Вызывает crosses<TurnInfo>::apply(tp, inters.i_info(), inters.d_info())
1512   Записывает в *out++ значение tp
1515 Если (handle_as_touch)
1518   Операция — using handler = touch<TurnInfo, verify_policy_aa>;
1519   Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
1521   Записывает в *out++ значение tp
1524 Если (handle_as_collinear)
1527   Если ( ! inters.d_info().opposite )
1529     Операция — using handler = collinear<TurnInfo, verify_policy_aa>;
1530     Если (inters.d_info().arrival[0] == 0 || handler::handle_as_equal(inters.i_info(), range_p, range_q, inters.d_info()))
1534       Записывает в handle_as_equal значение true
1536     Иначе
1538       Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides())
1540       Записывает в *out++ значение tp
1543   Иначе
1545     Вызывает collinear_opposite < TurnInfo, AssignPolicy >::apply(range_p, range_q, tp, out, inters, inters.sides())
1554 Если (handle_as_equal)
1556   Если ( ! inters.d_info().opposite )
1560     Операция — using handler = equal<TurnInfo, verify_policy_aa>;
1561     Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
1564     Если (handle_as_collinear)
1568       Записывает в tp.method значение method_collinear
1570     Записывает в *out++ значение tp
1572   Иначе
1574     Вызывает equal_opposite < TurnInfo, AssignPolicy >::apply(range_p, range_q, tp, out, inters)
1583 Если ((handle_as_degenerate && BOOST_GEOMETRY_CONDITION(AssignPolicy::include_degenerate)) || (do_only_convert && BOOST_GEOMETRY_CONDITION(AssignPolicy::include_no_turn)))
1588   Если (inters.i_info().count > 0)
1590     Вызывает only_convert::apply(tp, inters.i_info())
1591     Записывает в *out++ значение tp
1595 Возвращает out
```

<a id="sym-1651473"></a>

## boost::geometry::detail::overlay::linear_intersections::linear_intersections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 118 · function

```
boost::geometry::detail::overlay::linear_intersections::linear_intersections(Point1 const & pi,Point2 const & qi,IntersectionResult const & result,bool is_p_last,bool is_q_last,Strategy const & strategy)
```

AST · строки 118–184

```
124 Объявляет — int arrival_a = result.direction.arrival[0];
125 Объявляет — int arrival_b = result.direction.arrival[1];
126 Объявляет — bool same_dirs = result.direction.dir_a == 0 && result.direction.dir_b == 0;
129 Если ( same_dirs )
131   Если ( result.intersection_points.count == 2 )
133     Если ( ! result.direction.opposite )
135       Записывает в ips[0].p_operation значение operation_intersection
136       Записывает в ips[0].q_operation значение operation_intersection
137       Записывает в ips[1].p_operation значение union_or_blocked_same_dirs(arrival_a, is_p_last)
138       Записывает в ips[1].q_operation значение union_or_blocked_same_dirs(arrival_b, is_q_last)
140       Записывает в ips[0].is_pi значение equals::equals_point_point( pi, result.intersection_points.intersections[0], strategy)
143       Записывает в ips[0].is_qi значение equals::equals_point_point( qi, result.intersection_points.intersections[0], strategy)
146       Записывает в ips[1].is_pj значение arrival_a != -1
147       Записывает в ips[1].is_qj значение arrival_b != -1
149     Иначе
151       Записывает в ips[0].p_operation значение operation_intersection
152       Записывает в ips[0].q_operation значение union_or_blocked_same_dirs(arrival_b, is_q_last)
153       Записывает в ips[1].p_operation значение union_or_blocked_same_dirs(arrival_a, is_p_last)
154       Записывает в ips[1].q_operation значение operation_intersection
156       Записывает в ips[0].is_pi значение arrival_b != 1
157       Записывает в ips[0].is_qj значение arrival_b != -1
158       Записывает в ips[1].is_pj значение arrival_a != -1
159       Записывает в ips[1].is_qi значение arrival_a != 1
162   Иначе
164     Вызывает BOOST_GEOMETRY_ASSERT(result.intersection_points.count == 1)
165     Записывает в ips[0].p_operation значение union_or_blocked_same_dirs(arrival_a, is_p_last)
166     Записывает в ips[0].q_operation значение union_or_blocked_same_dirs(arrival_b, is_q_last)
168     Записывает в ips[0].is_pi значение arrival_a == -1
169     Записывает в ips[0].is_qi значение arrival_b == -1
170     Записывает в ips[0].is_pj значение arrival_a == 0
171     Записывает в ips[0].is_qj значение arrival_b == 0
174 Иначе
176   Записывает в ips[0].p_operation значение union_or_blocked_different_dirs(arrival_a, is_p_last)
177   Записывает в ips[0].q_operation значение union_or_blocked_different_dirs(arrival_b, is_q_last)
179   Записывает в ips[0].is_pi значение arrival_a == -1
180   Записывает в ips[0].is_qi значение arrival_b == -1
181   Записывает в ips[0].is_pj значение arrival_a == 1
182   Записывает в ips[0].is_qj значение arrival_b == 1
```

<a id="sym-1651474"></a>

## boost::geometry::detail::overlay::linear_intersections::ip_info::ip_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 188 · function

```
boost::geometry::detail::overlay::linear_intersections::ip_info::ip_info()
```

AST · строки 188–191

```
189 Инициализирует — : p_operation(operation_none), q_operation(operation_none) , is_pi(false), is_pj(false), is_qi(false), is_qj(false)
191 Пустое тело функции.
```

<a id="sym-1651475"></a>

## boost::geometry::detail::overlay::linear_intersections::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 198 · function

```
ip_info const & boost::geometry::detail::overlay::linear_intersections::get() const
```

Границы Ctags · строки 198–202

```
200 Вызывает BOOST_STATIC_ASSERT(I < 2)
201 Возвращает ips[I]
```

<a id="sym-1651476"></a>

## boost::geometry::detail::overlay::linear_intersections::union_or_blocked_same_dirs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 207 · function

```
operation_type boost::geometry::detail::overlay::linear_intersections::union_or_blocked_same_dirs(int arrival,bool is_last)
```

AST · строки 207–216

```
209 Если ( arrival == 1 )
210   Возвращает operation_blocked
211 Иначе
211   Если ( arrival == -1 )
212     Возвращает operation_union
213   Иначе
214     Возвращает is_last ? operation_blocked : operation_union
```

<a id="sym-1651477"></a>

## boost::geometry::detail::overlay::linear_intersections::union_or_blocked_different_dirs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 219 · function

```
operation_type boost::geometry::detail::overlay::linear_intersections::union_or_blocked_different_dirs(int arrival,bool is_last)
```

AST · строки 219–226

```
221 Если ( arrival == 1 )
223   Возвращает is_last ? operation_blocked : operation_union
224 Иначе
225   Возвращает operation_union
```

<a id="sym-1651478"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 245 · function

```
bool boost::geometry::detail::overlay::get_turn_info_for_endpoint::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,IntersectionInfo const & inters,method_type,OutputIterator out,Strategy const & strategy)
```

AST · строки 245–299

```
253 Объявляет — std::size_t ip_count = inters.i_info().count;
255 Если (ip_count == 0)
257   Возвращает false
260 Если (! range_p.is_first_segment() && ! range_q.is_first_segment() && ! range_p.is_last_segment() && ! range_q.is_last_segment())
266   Возвращает false
269 Объявляет — linear_intersections intersections(range_p.at(0), range_q.at(0), inters.result(), range_p.is_last_segment(), range_q.is_last_segment(), strategy);
276 Объявляет — bool append0_last = analyse_segment_and_assign_ip(range_p, range_q, intersections.template get<0>(), tp_model, inters, 0, out);
282 Объявляет — bool opposite = inters.d_info().opposite;
285 Объявляет — bool result_ignore_ip0 = append0_last && ( ip_count == 1 || !opposite );
287 Если ( intersections.template get<1>().p_operation == operation_none )
288   Возвращает result_ignore_ip0
290 Объявляет — bool append1_last = analyse_segment_and_assign_ip(range_p, range_q, intersections.template get<1>(), tp_model, inters, 1, out);
296 Объявляет — bool result_ignore_ip1 = append1_last && !opposite /*&& ip_count == 2*/;
298 Возвращает result_ignore_ip0 || result_ignore_ip1
```

<a id="sym-1651479"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::analyse_segment_and_assign_ip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 307 · function

```
bool boost::geometry::detail::overlay::get_turn_info_for_endpoint::analyse_segment_and_assign_ip(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,linear_intersections::ip_info const & ip_info,TurnInfo const & tp_model,IntersectionInfo const & inters,unsigned int ip_index,OutputIterator out)
```

AST · строки 307–384

```
316 Объявляет — bool is_p_first_ip = range_p.is_first_segment() && ip_info.is_pi;
317 Объявляет — bool is_p_last_ip = range_p.is_last_segment() && ip_info.is_pj;
318 Объявляет — bool is_q_first_ip = range_q.is_first_segment() && ip_info.is_qi;
319 Объявляет — bool is_q_last_ip = range_q.is_last_segment() && ip_info.is_qj;
320 Объявляет — bool append_first = EnableFirst && (is_p_first_ip || is_q_first_ip);
321 Объявляет — bool append_last = EnableLast && (is_p_last_ip || is_q_last_ip);
323 Объявляет — operation_type p_operation = ip_info.p_operation;
324 Объявляет — operation_type q_operation = ip_info.q_operation;
326 Если ( append_first || append_last )
328   Объявляет — bool handled = handle_internal<0>(range_p, range_q, is_p_first_ip, is_p_last_ip, is_q_first_ip, is_q_last_ip, ip_info.is_qi, ip_info.is_qj, tp_model, inters, ip_index, p_operation, q_operation);
334   Если ( !handled )
337     Вызывает handle_internal<1>(range_q, range_p, is_q_first_ip, is_q_last_ip, is_p_first_ip, is_p_last_ip, ip_info.is_pi, ip_info.is_pj, tp_model, inters, ip_index, q_operation, p_operation)
345   Если ( p_operation != operation_none )
347     Объявляет — method_type method = endpoint_ip_method(ip_info.is_pi, ip_info.is_pj, ip_info.is_qi, ip_info.is_qj);
349     Объявляет — turn_position p_pos = ip_position(is_p_first_ip, is_p_last_ip);
350     Объявляет — turn_position q_pos = ip_position(is_q_first_ip, is_q_last_ip);
355     Если (ip_info.is_pj // this check is redundant (also in is_spike_p) but faster && inters.i_info().count == 2 && inters.is_spike_p() )
359       Вызывает assign(inters.result(), ip_index, method, operation_blocked, q_operation, p_pos, q_pos, is_p_first_ip, is_q_first_ip, true, false, tp_model, out)
361       Вызывает assign(inters.result(), ip_index, method, operation_intersection, q_operation, p_pos, q_pos, is_p_first_ip, is_q_first_ip, true, false, tp_model, out)
365     Иначе
365       Если (ip_info.is_qj // this check is redundant (also in is_spike_q) but faster && inters.i_info().count == 2 && inters.is_spike_q() )
369         Вызывает assign(inters.result(), ip_index, method, p_operation, operation_blocked, p_pos, q_pos, is_p_first_ip, is_q_first_ip, false, true, tp_model, out)
371         Вызывает assign(inters.result(), ip_index, method, p_operation, operation_intersection, p_pos, q_pos, is_p_first_ip, is_q_first_ip, false, true, tp_model, out)
375       Иначе
377         Вызывает assign(inters.result(), ip_index, method, p_operation, q_operation, p_pos, q_pos, is_p_first_ip, is_q_first_ip, false, false, tp_model, out)
383 Возвращает append_last
```

<a id="sym-1651480"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::handle_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 395 · function

```
bool boost::geometry::detail::overlay::get_turn_info_for_endpoint::handle_internal(UniqueRange1 const & range1,UniqueRange2 const & range2,bool first1,bool last1,bool first2,bool last2,bool ip_i2,bool ip_j2,TurnInfo const & tp_model,IntersectionInfo const & inters,unsigned int ip_index,operation_type & op1,operation_type & op2)
```

AST · строки 395–516

```
402 Вызывает boost::ignore_unused(ip_index, tp_model)
404 Объявляет — auto const strategy = inters.strategy();
406 Если ( !first2 && !last2 )
408   Если ( first1 )
410     Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GET_TURNS_LINEAR_LINEAR
412       Объявляет — typename IntersectionResult::point_type const& inters_pt = inters.i_info().intersections[ip_index];
414       Вызывает BOOST_GEOMETRY_ASSERT(ip_i2 == equals::equals_point_point(i2, inters_pt, strategy))
415       Вызывает BOOST_GEOMETRY_ASSERT(ip_j2 == equals::equals_point_point(j2, inters_pt, strategy))
417     Если ( ip_i2 )
420       Записывает в op1 значение operation_none
421       Записывает в op2 значение operation_none
422       Возвращает true
424     Иначе
424       Если ( ip_j2 )
426         Объявляет — auto const sides = strategy.side();
427         Объявляет — int const side_pj_q2 = sides.apply(range2.at(1), range2.at(2), range1.at(1));
428         Объявляет — int const side_pj_q1 = sides.apply(range2.at(0), range2.at(1), range1.at(1));
429         Объявляет — int const side_qk_q1 = sides.apply(range2.at(0), range2.at(1), range2.at(2));
431         Объявляет — operations_pair operations = operations_of_equal(side_pj_q2, side_pj_q1, side_qk_q1);
436         Если ( operations_both(operations, operation_continue) )
438           Если ( op1 != operation_union || op2 != operation_union || ! ( G1Index == 0 ? inters.is_spike_q() : inters.is_spike_p() ) )
443             Объявляет — bool opposite = inters.d_info().opposite;
445             Записывает в op1 значение operation_intersection
446             Записывает в op2 значение opposite ? operation_union : operation_intersection
449         Иначе
451           Вызывает BOOST_GEOMETRY_ASSERT(operations_combination(operations, operation_intersection, operation_union))
456         Возвращает true
460   Иначе
460     Если ( last1 )
462       Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_GET_TURNS_LINEAR_LINEAR
464         Объявляет — typename IntersectionResult::point_type const& inters_pt = inters.i_info().intersections[ip_index];
466         Вызывает BOOST_GEOMETRY_ASSERT(ip_i2 == equals::equals_point_point(i2, inters_pt, strategy))
467         Вызывает BOOST_GEOMETRY_ASSERT(ip_j2 == equals::equals_point_point(j2, inters_pt, strategy))
469       Если ( ip_i2 )
472         Записывает в op1 значение operation_none
473         Записывает в op2 значение operation_none
474         Возвращает true
476       Иначе
476         Если ( ip_j2 )
478           Объявляет — auto const sides = strategy.side();
479           Объявляет — int const side_pi_q2 = sides.apply(range2.at(1), range2.at(2), range1.at(0));
480           Объявляет — int const side_pi_q1 = sides.apply(range2.at(0), range2.at(1), range1.at(0));
481           Объявляет — int const side_qk_q1 = sides.apply(range2.at(0), range2.at(1), range2.at(2));
483           Объявляет — operations_pair operations = operations_of_equal(side_pi_q2, side_pi_q1, side_qk_q1);
488           Если ( operations_both(operations, operation_continue) )
490             Если ( op1 != operation_blocked || op2 != operation_union || ! ( G1Index == 0 ? inters.is_spike_q() : inters.is_spike_p() ) )
495               Объявляет — bool second_going_out = inters.i_info().count > 1;
497               Записывает в op1 значение operation_blocked
498               Записывает в op2 значение second_going_out ? operation_union : operation_intersection
501           Иначе
503             Вызывает BOOST_GEOMETRY_ASSERT(operations_combination(operations, operation_intersection, operation_union))
508           Возвращает true
515 Возвращает false
```

<a id="sym-1651481"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::endpoint_ip_method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 518 · function

```
method_type boost::geometry::detail::overlay::get_turn_info_for_endpoint::endpoint_ip_method(bool ip_pi,bool ip_pj,bool ip_qi,bool ip_qj)
```

AST · строки 518–524

```
520 Если ( (ip_pi || ip_pj) && (ip_qi || ip_qj) )
521   Возвращает method_touch
522 Иначе
523   Возвращает method_touch_interior
```

<a id="sym-1651482"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::ip_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 526 · function

```
turn_position boost::geometry::detail::overlay::get_turn_info_for_endpoint::ip_position(bool is_ip_first_i,bool is_ip_last_j)
```

AST · строки 526–530

```
528 Возвращает is_ip_first_i ? position_front : ( is_ip_last_j ? position_back : position_middle )
```

<a id="sym-1651483"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 535 · function

```
void boost::geometry::detail::overlay::get_turn_info_for_endpoint::assign(IntersectionResult const & result,unsigned int ip_index,method_type method,operation_type op0,operation_type op1,turn_position pos0,turn_position pos1,bool is_p_first_ip,bool is_q_first_ip,bool is_p_spike,bool is_q_spike,TurnInfo const & tp_model,OutputIterator out)
```

AST · строки 535–587

```
545 Объявляет — TurnInfo tp = tp_model;
549 Вызывает base_turn_handler::assign_point(tp, method, result.intersection_points, ip_index)
551 Записывает в tp.operations[0].operation значение op0
552 Записывает в tp.operations[1].operation значение op1
553 Записывает в tp.operations[0].position значение pos0
554 Записывает в tp.operations[1].position значение pos1
556 Если ( result.intersection_points.count > 1 )
562   Если ( ! is_p_first_ip )
564     Записывает в tp.operations[0].is_collinear значение op0 != operation_intersection || is_p_spike
568   Если ( ! is_q_first_ip )
570     Записывает в tp.operations[1].is_collinear значение op1 != operation_intersection || is_q_spike
574 Иначе
576   Если ( op0 == operation_blocked && op1 == operation_intersection )
578     Записывает в tp.operations[0].is_collinear значение true
580   Иначе
580     Если ( op0 == operation_intersection && op1 == operation_blocked )
582       Записывает в tp.operations[1].is_collinear значение true
586 Записывает в *out++ значение tp
```

<a id="sym-1651484"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::operations_of_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 589 · function

```
operations_pair boost::geometry::detail::overlay::get_turn_info_for_endpoint::operations_of_equal(int side_px_q2,int side_px_q1,int side_qk_q1)
```

AST · строки 589–628

```
597 Если (side_px_q2 == 0 && side_px_q1 == side_qk_q1)
599   Возвращает std::make_pair(operation_continue, operation_continue)
603 Если ( ! base_turn_handler::opposite(side_px_q1, side_qk_q1) )
606   Если (side_px_q2 != -1 )
608     Возвращает std::make_pair(operation_union, operation_intersection)
610   Иначе
612     Возвращает std::make_pair(operation_intersection, operation_union)
615 Иначе
619   Если (side_px_q1 != -1 )
621     Возвращает std::make_pair(operation_union, operation_intersection)
623   Иначе
625     Возвращает std::make_pair(operation_intersection, operation_union)
```

<a id="sym-1651485"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::operations_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 630 · function

```
bool boost::geometry::detail::overlay::get_turn_info_for_endpoint::operations_both(operations_pair const & operations,operation_type const op)
```

AST · строки 630–634

```
633 Возвращает operations.first == op && operations.second == op
```

<a id="sym-1651486"></a>

## boost::geometry::detail::overlay::get_turn_info_for_endpoint::operations_combination

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_for_endpoint.hpp, строка 636 · function

```
bool boost::geometry::detail::overlay::get_turn_info_for_endpoint::operations_combination(operations_pair const & operations,operation_type const op1,operation_type const op2)
```

AST · строки 636–642

```
640 Возвращает ( operations.first == op1 && operations.second == op2 ) || ( operations.first == op2 && operations.second == op1 )
```

<a id="sym-1651487"></a>

## boost::geometry::detail::overlay::turn_operation_linear::turn_operation_linear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 34 · function

```
boost::geometry::detail::overlay::turn_operation_linear::turn_operation_linear()
```

AST · строки 34–37

```
35 Инициализирует — : position(position_middle) , is_collinear(false)
37 Пустое тело функции.
```

<a id="sym-1651488"></a>

## boost::geometry::detail::overlay::side_calculator::side_calculator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 53 · function

```
boost::geometry::detail::overlay::side_calculator::side_calculator(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,Strategy const & strategy)
```

AST · строки 53–59

```
56 Инициализирует — : m_side_strategy(strategy.side()) , m_range_p(range_p) , m_range_q(range_q)
59 Пустое тело функции.
```

<a id="sym-1651489"></a>

## boost::geometry::detail::overlay::side_calculator::pi_wrt_q1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 61 · function

```
int boost::geometry::detail::overlay::side_calculator::pi_wrt_q1() const
```

AST · строки 61–61

```
61 Возвращает m_side_strategy.apply(get_qi(), get_qj(), get_pi())
```

<a id="sym-1651490"></a>

## boost::geometry::detail::overlay::side_calculator::pj_wrt_q1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 63 · function

```
int boost::geometry::detail::overlay::side_calculator::pj_wrt_q1() const
```

AST · строки 63–63

```
63 Возвращает m_side_strategy.apply(get_qi(), get_qj(), get_pj())
```

<a id="sym-1651491"></a>

## boost::geometry::detail::overlay::side_calculator::pj_wrt_q2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 64 · function

```
int boost::geometry::detail::overlay::side_calculator::pj_wrt_q2() const
```

AST · строки 64–64

```
64 Возвращает m_side_strategy.apply(get_qj(), get_qk(), get_pj())
```

<a id="sym-1651492"></a>

## boost::geometry::detail::overlay::side_calculator::qj_wrt_p1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 65 · function

```
int boost::geometry::detail::overlay::side_calculator::qj_wrt_p1() const
```

AST · строки 65–65

```
65 Возвращает m_side_strategy.apply(get_pi(), get_pj(), get_qj())
```

<a id="sym-1651493"></a>

## boost::geometry::detail::overlay::side_calculator::qj_wrt_p2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 66 · function

```
int boost::geometry::detail::overlay::side_calculator::qj_wrt_p2() const
```

AST · строки 66–66

```
66 Возвращает m_side_strategy.apply(get_pj(), get_pk(), get_qj())
```

<a id="sym-1651494"></a>

## boost::geometry::detail::overlay::side_calculator::pk_wrt_p1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 68 · function

```
int boost::geometry::detail::overlay::side_calculator::pk_wrt_p1() const
```

AST · строки 68–68

```
68 Возвращает m_side_strategy.apply(get_pi(), get_pj(), get_pk())
```

<a id="sym-1651495"></a>

## boost::geometry::detail::overlay::side_calculator::pk_wrt_q1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 69 · function

```
int boost::geometry::detail::overlay::side_calculator::pk_wrt_q1() const
```

AST · строки 69–69

```
69 Возвращает m_side_strategy.apply(get_qi(), get_qj(), get_pk())
```

<a id="sym-1651496"></a>

## boost::geometry::detail::overlay::side_calculator::qk_wrt_p1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 70 · function

```
int boost::geometry::detail::overlay::side_calculator::qk_wrt_p1() const
```

AST · строки 70–70

```
70 Возвращает m_side_strategy.apply(get_pi(), get_pj(), get_qk())
```

<a id="sym-1651497"></a>

## boost::geometry::detail::overlay::side_calculator::qk_wrt_q1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 71 · function

```
int boost::geometry::detail::overlay::side_calculator::qk_wrt_q1() const
```

AST · строки 71–71

```
71 Возвращает m_side_strategy.apply(get_qi(), get_qj(), get_qk())
```

<a id="sym-1651498"></a>

## boost::geometry::detail::overlay::side_calculator::pk_wrt_q2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 73 · function

```
int boost::geometry::detail::overlay::side_calculator::pk_wrt_q2() const
```

AST · строки 73–73

```
73 Возвращает m_side_strategy.apply(get_qj(), get_qk(), get_pk())
```

<a id="sym-1651499"></a>

## boost::geometry::detail::overlay::side_calculator::qk_wrt_p2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 74 · function

```
int boost::geometry::detail::overlay::side_calculator::qk_wrt_p2() const
```

AST · строки 74–74

```
74 Возвращает m_side_strategy.apply(get_pj(), get_pk(), get_qk())
```

<a id="sym-1651500"></a>

## boost::geometry::detail::overlay::side_calculator::get_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 76 · function

```
auto const & boost::geometry::detail::overlay::side_calculator::get_pi() const
```

Возвращает результат m_range_p.at с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–76

```
76 Возвращает m_range_p.at(0)
```

<a id="sym-1651501"></a>

## boost::geometry::detail::overlay::side_calculator::get_pj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 77 · function

```
auto const & boost::geometry::detail::overlay::side_calculator::get_pj() const
```

Возвращает результат m_range_p.at с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает m_range_p.at(1)
```

<a id="sym-1651502"></a>

## boost::geometry::detail::overlay::side_calculator::get_pk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 78 · function

```
auto const & boost::geometry::detail::overlay::side_calculator::get_pk() const
```

Возвращает результат m_range_p.at с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–78

```
78 Возвращает m_range_p.at(2)
```

<a id="sym-1651503"></a>

## boost::geometry::detail::overlay::side_calculator::get_qi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 80 · function

```
auto const & boost::geometry::detail::overlay::side_calculator::get_qi() const
```

Возвращает результат m_range_q.at с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает m_range_q.at(0)
```

<a id="sym-1651504"></a>

## boost::geometry::detail::overlay::side_calculator::get_qj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 81 · function

```
auto const & boost::geometry::detail::overlay::side_calculator::get_qj() const
```

Возвращает результат m_range_q.at с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает m_range_q.at(1)
```

<a id="sym-1651505"></a>

## boost::geometry::detail::overlay::side_calculator::get_qk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 82 · function

```
auto const & boost::geometry::detail::overlay::side_calculator::get_qk() const
```

Возвращает результат m_range_q.at с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает m_range_q.at(2)
```

<a id="sym-1651506"></a>

## boost::geometry::detail::overlay::intersection_info_base::intersection_info_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 119 · function

```
boost::geometry::detail::overlay::intersection_info_base::intersection_info_base(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,UmbrellaStrategy const & umbrella_strategy)
```

AST · строки 119–128

```
122 Инициализирует — : m_range_p(range_p) , m_range_q(range_q) , m_side_calc(range_p, range_q, umbrella_strategy) , m_swapped_side_calc(range_q, range_p, umbrella_strategy) , m_result(umbrella_strategy.relate() .apply(range_p, range_q, intersection_policy_type()))
128 Пустое тело функции.
```

<a id="sym-1651507"></a>

## boost::geometry::detail::overlay::intersection_info_base::p_is_last_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 130 · function

```
bool boost::geometry::detail::overlay::intersection_info_base::p_is_last_segment() const
```

Возвращает результат m_range_p.is_last_segment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает m_range_p.is_last_segment()
```

<a id="sym-1651508"></a>

## boost::geometry::detail::overlay::intersection_info_base::q_is_last_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 131 · function

```
bool boost::geometry::detail::overlay::intersection_info_base::q_is_last_segment() const
```

Возвращает результат m_range_q.is_last_segment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает m_range_q.is_last_segment()
```

<a id="sym-1651509"></a>

## boost::geometry::detail::overlay::intersection_info_base::rpi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 133 · function

```
auto const & boost::geometry::detail::overlay::intersection_info_base::rpi() const
```

Возвращает результат m_side_calc.get_pi без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–133

```
133 Возвращает m_side_calc.get_pi()
```

<a id="sym-1651510"></a>

## boost::geometry::detail::overlay::intersection_info_base::rpj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 134 · function

```
auto const & boost::geometry::detail::overlay::intersection_info_base::rpj() const
```

Возвращает результат m_side_calc.get_pj без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–134

```
134 Возвращает m_side_calc.get_pj()
```

<a id="sym-1651511"></a>

## boost::geometry::detail::overlay::intersection_info_base::rpk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 135 · function

```
auto const & boost::geometry::detail::overlay::intersection_info_base::rpk() const
```

Возвращает результат m_side_calc.get_pk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 135–135

```
135 Возвращает m_side_calc.get_pk()
```

<a id="sym-1651512"></a>

## boost::geometry::detail::overlay::intersection_info_base::rqi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 137 · function

```
auto const & boost::geometry::detail::overlay::intersection_info_base::rqi() const
```

Возвращает результат m_side_calc.get_qi без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–137

```
137 Возвращает m_side_calc.get_qi()
```

<a id="sym-1651513"></a>

## boost::geometry::detail::overlay::intersection_info_base::rqj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 138 · function

```
auto const & boost::geometry::detail::overlay::intersection_info_base::rqj() const
```

Возвращает результат m_side_calc.get_qj без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–138

```
138 Возвращает m_side_calc.get_qj()
```

<a id="sym-1651514"></a>

## boost::geometry::detail::overlay::intersection_info_base::rqk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 139 · function

```
auto const & boost::geometry::detail::overlay::intersection_info_base::rqk() const
```

Возвращает результат m_side_calc.get_qk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–139

```
139 Возвращает m_side_calc.get_qk()
```

<a id="sym-1651515"></a>

## boost::geometry::detail::overlay::intersection_info_base::sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 141 · function

```
side_calculator_type const & boost::geometry::detail::overlay::intersection_info_base::sides() const
```

Границы Ctags · строки 141–141

```
141 Возвращает m_side_calc
```

<a id="sym-1651516"></a>

## boost::geometry::detail::overlay::intersection_info_base::swapped_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 142 · function

```
swapped_side_calculator_type const & boost::geometry::detail::overlay::intersection_info_base::swapped_sides() const
```

Границы Ctags · строки 142–145

```
144 Возвращает m_swapped_side_calc
```

<a id="sym-1651517"></a>

## boost::geometry::detail::overlay::intersection_info::intersection_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 184 · function

```
boost::geometry::detail::overlay::intersection_info::intersection_info(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,UmbrellaStrategy const & umbrella_strategy)
```

AST · строки 184–189

```
187 Инициализирует — : base(range_p, range_q, umbrella_strategy) , m_umbrella_strategy(umbrella_strategy)
189 Пустое тело функции.
```

<a id="sym-1651518"></a>

## boost::geometry::detail::overlay::intersection_info::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 191 · function

```
result_type const & boost::geometry::detail::overlay::intersection_info::result() const
```

Границы Ctags · строки 191–191

```
191 Возвращает base::m_result
```

<a id="sym-1651519"></a>

## boost::geometry::detail::overlay::intersection_info::i_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 192 · function

```
i_info_type const & boost::geometry::detail::overlay::intersection_info::i_info() const
```

Границы Ctags · строки 192–192

```
192 Возвращает base::m_result.intersection_points
```

<a id="sym-1651520"></a>

## boost::geometry::detail::overlay::intersection_info::d_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 193 · function

```
d_info_type const & boost::geometry::detail::overlay::intersection_info::d_info() const
```

Границы Ctags · строки 193–193

```
193 Возвращает base::m_result.direction
```

<a id="sym-1651521"></a>

## boost::geometry::detail::overlay::intersection_info::is_spike_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 196 · function

```
bool boost::geometry::detail::overlay::intersection_info::is_spike_p() const
```

AST · строки 196–233

```
198 Если (base::p_is_last_segment())
200   Возвращает false
202 Если (base::sides().pk_wrt_p1() == 0)
207   Если (! is_ip_j<0>())
209     Возвращает false
213   Объявляет — bool const has_qk = ! base::q_is_last_segment();
214   Объявляет — int const qk_p1 = has_qk ? base::sides().qk_wrt_p1() : 0;
215   Объявляет — int const qk_p2 = has_qk ? base::sides().qk_wrt_p2() : 0;
217   Если (qk_p1 == -qk_p2)
219     Если (qk_p1 == 0)
223       Возвращает direction_code<cs_tag>(base::rpi(), base::rpj(), base::rpk()) == -1
228     Возвращает true
232 Возвращает false
```

<a id="sym-1651522"></a>

## boost::geometry::detail::overlay::intersection_info::is_spike_q

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 235 · function

```
bool boost::geometry::detail::overlay::intersection_info::is_spike_q() const
```

AST · строки 235–267

```
237 Если (base::q_is_last_segment())
239   Возвращает false
243 Если (base::sides().qk_wrt_q1() == 0)
245   Если (! is_ip_j<1>())
247     Возвращает false
251   Объявляет — bool const has_pk = ! base::p_is_last_segment();
252   Объявляет — int const pk_q1 = has_pk ? base::sides().pk_wrt_q1() : 0;
253   Объявляет — int const pk_q2 = has_pk ? base::sides().pk_wrt_q2() : 0;
255   Если (pk_q1 == -pk_q2)
257     Если (pk_q1 == 0)
259       Возвращает direction_code<cs_tag>(base::rqi(), base::rqj(), base::rqk()) == -1
262     Возвращает true
266 Возвращает false
```

<a id="sym-1651523"></a>

## boost::geometry::detail::overlay::intersection_info::strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 269 · function

```
UmbrellaStrategy const & boost::geometry::detail::overlay::intersection_info::strategy() const
```

Границы Ctags · строки 269–272

```
271 Возвращает m_umbrella_strategy
```

<a id="sym-1651524"></a>

## boost::geometry::detail::overlay::intersection_info::is_ip_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_helpers.hpp, строка 276 · function

```
bool boost::geometry::detail::overlay::intersection_info::is_ip_j() const
```

AST · строки 276–296

```
278 Объявляет — int arrival = d_info().arrival[OpId];
279 Объявляет — bool same_dirs = d_info().dir_a == 0 && d_info().dir_b == 0;
281 Если (same_dirs)
283   Если (i_info().count == 2)
285     Возвращает arrival != -1
287   Иначе
289     Возвращает arrival == 0
292 Иначе
294   Возвращает arrival == 1
```

<a id="sym-1651525"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 50 · function

```
OutputIterator boost::geometry::detail::overlay::get_turn_info_linear_areal::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,UmbrellaStrategy const & umbrella_strategy,OutputIterator out)
```

AST с фрагментами · строки 50–396

```
57 Операция — using inters_info = intersection_info < UniqueSubRange1, UniqueSubRange2, typename TurnInfo::point_type, UmbrellaStrategy >;
64 Объявляет — inters_info inters(range_p, range_q, umbrella_strategy);
66 Объявляет — char const method = inters.d_info().how;
69 Объявляет — TurnInfo tp = tp_model;
72 Выбор ветви — switch(method)
74   Ветка 'a'
75   Ветка 'f'
76   Ветка 's'
77     Вызывает get_turn_info_for_endpoint<true, true>(range_p, range_q, tp_model, inters, method_none, out, umbrella_strategy)
80     Выходит из ближайшего цикла или switch — break;
82   Ветка 'd'
83     Выходит из ближайшего цикла или switch — break;
85   Ветка 'm'
87     Если ( get_turn_info_for_endpoint<false, true>(range_p, range_q, tp_model, inters, method_touch_interior, out, umbrella_strategy) )
93     Иначе
95       Операция — using handler = touch_interior<TurnInfo, verify_policy_la>;
98       Если ( inters.d_info().arrival[1] == 1 )
100         Вызывает handler::template apply<0>(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
104       Иначе
107         Вызывает handler::template apply<1>(range_q, range_p, tp, inters.i_info(), inters.d_info(), inters.swapped_sides(), umbrella_strategy)
112       Если ( tp.operations[1].operation == operation_blocked )
114         Записывает в tp.operations[0].is_collinear значение true
117       Вызывает replace_method_and_operations_tm(tp.method, tp.operations[0].operation, tp.operations[1].operation)
122       Вызывает calculate_spike_operation(tp.operations[0].operation, inters, umbrella_strategy)
126       Записывает в *out++ значение tp
129     Выходит из ближайшего цикла или switch — break;
130   Ветка 'i'
132     Вызывает crosses<TurnInfo>::apply(tp, inters.i_info(), inters.d_info())
134     Вызывает replace_operations_i(tp.operations[0].operation, tp.operations[1].operation)
136     Записывает в *out++ значение tp
138     Выходит из ближайшего цикла или switch — break;
139   Ветка 't'
142     Если ( get_turn_info_for_endpoint<false, true>(range_p, range_q, tp_model, inters, method_touch, out, umbrella_strategy) )
148     Иначе
150       Операция — using handler = touch<TurnInfo, verify_policy_la>;
151       Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
155       Если ( tp.operations[1].operation == operation_blocked )
157         Записывает в tp.operations[0].is_collinear значение true
167       Если ( tp.operations[0].operation == operation_blocked )
170         Если ( inters.is_spike_p() )
172           Если ( inters.sides().qk_wrt_p1() == 0 )
174             Записывает в tp.operations[0].is_collinear значение true
176           Иначе
178             Записывает в tp.operations[0].operation значение operation_union
182       Иначе
182         Если ( tp.operations[0].operation == operation_continue && tp.operations[1].operation == operation_continue )
186           Если ( inters.sides().pk_wrt_q1() == -inters.sides().qk_wrt_q1() && inters.is_spike_p() )
189             Записывает в tp.operations[0].operation значение operation_union
190             Записывает в tp.operations[1].operation значение operation_union
193         Иначе
193           Если ( tp.operations[0].operation == operation_none && tp.operations[1].operation == operation_none )
197             Если ( inters.is_spike_p() )
199               Записывает в tp.operations[0].operation значение operation_intersection
200               Записывает в tp.operations[1].operation значение operation_union
202               Если ( inters.sides().pk_wrt_q2() == 0 )
204                 Записывает в tp.operations[0].operation значение operation_continue
205                 Записывает в tp.operations[0].is_collinear значение true
212       Вызывает replace_method_and_operations_tm(tp.method, tp.operations[0].operation, tp.operations[1].operation)
216       Объявляет — bool const ignore_spike = calculate_spike_operation(tp.operations[0].operation, inters, umbrella_strategy);
220       Если (! handle_spikes)
222         Записывает в *out++ значение tp
224       Иначе
224         Если (ignore_spike // for 'i' or 'c' i??? || ! append_opposite_spikes<append_touches>(tp, inters, out))
228           Записывает в *out++ значение tp
232     Выходит из ближайшего цикла или switch — break;
233   Ветка 'e'
235     Если ( get_turn_info_for_endpoint<true, true>(range_p, range_q, tp_model, inters, method_equal, out, umbrella_strategy) )
241     Иначе
243       Записывает в tp.operations[0].is_collinear значение true
245       Если ( ! inters.d_info().opposite )
249         Операция — using handler = equal<TurnInfo, verify_policy_la>;
250         Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
254         Объявляет — turn_transformer_ec<false> transformer(method_touch);
255         Вызывает transformer(tp)
258         Если (! handle_spikes)
260           Записывает в *out++ значение tp
262         Иначе
262           Если (! append_collinear_spikes(tp, inters, method_touch, append_equal, out))
265             Записывает в *out++ значение tp
268       Иначе
270         Вызывает equal_opposite < TurnInfo, AssignPolicy >::apply(range_p, range_q, tp, out, inters)
279     Выходит из ближайшего цикла или switch — break;
280   Ветка 'c'
283     Если ( get_turn_info_for_endpoint<true, true>( range_p, range_q, tp_model, inters, method_collinear, out, umbrella_strategy) )
290     Иначе
292       Записывает в tp.operations[0].is_collinear значение true
294       Если ( ! inters.d_info().opposite )
296         Объявляет — method_type method_replace = method_touch_interior;
297         Объявляет — append_version_c version = append_collinear;
299         Если ( inters.d_info().arrival[0] == 0 )
302           Операция — using handler = equal<TurnInfo, verify_policy_la>;
303           Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
307           Записывает в method_replace значение method_touch
308           Записывает в version значение append_equal
310         Иначе
312           Операция — using handler = collinear<TurnInfo, verify_policy_la>;
313           Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides())
320         Объявляет — turn_transformer_ec<false> transformer(method_replace);
321         Вызывает transformer(tp)
324         Если (! handle_spikes)
326           Записывает в *out++ значение tp
328         Иначе
328           Если (! append_collinear_spikes(tp, inters, method_replace, version, out))
332             Записывает в *out++ значение tp
335       Иначе
338         Объявляет — turn_transformer_ec<false> transformer(method_touch_interior);
341         Фрагмент с неоднозначным синтаксисом — if
341         Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (handle_spikes)
350         Вызывает collinear_opposite < TurnInfo, AssignPolicy >::apply(range_p, range_q, tp, out, inters, inters.sides(), transformer)
360     Выходит из ближайшего цикла или switch — break;
361   Ветка '0'
364     Фрагмент с неоднозначным синтаксисом — if
364     Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (AssignPolicy::include_degenerate)
385     Выходит из ближайшего цикла или switch — break;
386   Ветка default
388     Ветка препроцессора — #if ! defined(BOOST_GEOMETRY_OVERLAY_NO_THROW)
389       Вызывает BOOST_THROW_EXCEPTION(turn_info_exception(method))
392     Выходит из ближайшего цикла или switch — break;
395 Возвращает out
```

<a id="sym-1651526"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::calculate_spike_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 401 · function

```
bool boost::geometry::detail::overlay::get_turn_info_linear_areal::calculate_spike_operation(Operation & op,IntersectionInfo const & inters,Strategy const & strategy)
```

AST · строки 401–456

```
405 Объявляет — bool is_p_spike = ( op == operation_union || op == operation_intersection ) && inters.is_spike_p();
408 Если ( is_p_spike )
410   Объявляет — int const pk_q1 = inters.sides().pk_wrt_q1();
412   Объявляет — bool going_in = pk_q1 < 0;
413   Объявляет — bool going_out = pk_q1 > 0;
415   Объявляет — int const qk_q1 = inters.sides().qk_wrt_q1();
418   Если ( qk_q1 < 0 )
422     Если ( ! going_out && equals::equals_point_point(inters.rpj(), inters.rqj(), strategy) )
425       Объявляет — int const pk_q2 = inters.sides().pk_wrt_q2();
426       Записывает в going_in значение pk_q1 < 0 && pk_q2 < 0
427       Записывает в going_out значение pk_q1 > 0 || pk_q2 > 0
430   Иначе
430     Если ( qk_q1 > 0 )
434       Если ( ! going_in && equals::equals_point_point(inters.rpj(), inters.rqj(), strategy) )
437         Объявляет — int const pk_q2 = inters.sides().pk_wrt_q2();
438         Записывает в going_in значение pk_q1 < 0 || pk_q2 < 0
439         Записывает в going_out значение pk_q1 > 0 && pk_q2 > 0
443   Если ( going_in )
445     Записывает в op значение operation_intersection
446     Возвращает true
448   Иначе
448     Если ( going_out )
450       Записывает в op значение operation_union
451       Возвращает true
455 Возвращает false
```

<a id="sym-1651527"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::append_collinear_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 463 · function

```
bool boost::geometry::detail::overlay::get_turn_info_linear_areal::append_collinear_spikes(TurnInfo & tp,IntersectionInfo const & inters,method_type method,append_version_c version,OutIt out)
```

AST · строки 463–513

```
471 Объявляет — bool is_p_spike = ( version == append_equal ? ( tp.operations[0].operation == operation_union || tp.operations[0].operation == operation_intersection ) : tp.operations[0].operation == operation_continue ) && inters.is_spike_p();
488 Если ( is_p_spike )
490   Записывает в tp.method значение method
491   Записывает в tp.operations[0].operation значение operation_blocked
492   Записывает в tp.operations[1].operation значение operation_union
493   Записывает в *out++ значение tp
494   Записывает в tp.operations[0].operation значение operation_continue
496   Записывает в *out++ значение tp
498   Возвращает true
512 Возвращает false
```

<a id="sym-1651528"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::append_opposite_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 521 · function

```
bool boost::geometry::detail::overlay::get_turn_info_linear_areal::append_opposite_spikes(TurnInfo & tp,IntersectionInfo const & inters,OutIt out)
```

AST с фрагментами · строки 521–593

```
525 Объявляет — static const bool is_version_touches = (Version == append_touches);
527 Объявляет — bool is_p_spike = ( is_version_touches ? ( tp.operations[0].operation == operation_continue || tp.operations[0].operation == operation_intersection ) : // i ??? true ) && inters.is_spike_p();
546 Если (is_p_spike)
548   Объявляет — bool output_spike = false;
549   Если (is_version_touches)
551     Записывает в tp.operations[0].is_collinear значение true
553     Записывает в tp.method значение method_touch
555     Записывает в output_spike значение true
557   Иначе
557     Если (inters.d_info().arrival[0] == 1)
559       Записывает в tp.operations[0].is_collinear значение true
562       Вызывает BOOST_GEOMETRY_ASSERT(inters.i_info().count > 1)
563       Вызывает base_turn_handler::assign_point(tp, method_touch_interior, inters.i_info(), 1)
565       Записывает в output_spike значение true
568   Если (output_spike)
570     Записывает в tp.operations[0].operation значение operation_blocked
571     Записывает в tp.operations[1].operation значение operation_continue
572     Записывает в *out++ значение tp
573     Записывает в tp.operations[0].operation значение operation_continue
575     Записывает в *out++ значение tp
577     Возвращает true
592 Возвращает false
```

<a id="sym-1651529"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::replace_method_and_operations_tm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 595 · function

```
void boost::geometry::detail::overlay::get_turn_info_linear_areal::replace_method_and_operations_tm(method_type & method,operation_type & op0,operation_type & op1)
```

AST · строки 595–627

```
599 Если ( op0 == operation_blocked && op1 == operation_blocked )
602   Записывает в method значение (method == method_touch ? method_equal : method_collinear)
606 Если ( op0 == operation_blocked )
608   Записывает в op0 значение operation_continue
611 Если ( op1 == operation_blocked )
613   Записывает в op1 значение operation_continue
615 Иначе
615   Если ( op1 == operation_intersection )
617     Записывает в op1 значение operation_union
621 Если ( method == method_error )
623   Записывает в method значение method_touch_interior
624   Записывает в op0 значение operation_union
625   Записывает в op1 значение operation_union
```

<a id="sym-1651530"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::turn_transformer_ec::turn_transformer_ec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 633 · function

```
boost::geometry::detail::overlay::get_turn_info_linear_areal::turn_transformer_ec::turn_transformer_ec(method_type method_t_or_m)
```

AST · строки 633–635

```
634 Инициализирует — : m_method(method_t_or_m)
635 Пустое тело функции.
```

<a id="sym-1651531"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::turn_transformer_ec::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 638 · function

```
void boost::geometry::detail::overlay::get_turn_info_linear_areal::turn_transformer_ec::operator ()(Turn & turn) const
```

AST с фрагментами · строки 638–670

```
640 Объявляет — operation_type & op0 = turn.operations[0].operation;
641 Объявляет — operation_type & op1 = turn.operations[1].operation;
644 Если (IsFront)
646   Записывает в turn.method значение m_method
648 Иначе
648   Если (op0 == operation_intersection || op0 == operation_union || op1 == operation_intersection || op1 == operation_union)
651     Записывает в turn.method значение m_method
654 Записывает в turn.operations[0].is_collinear значение op0 != operation_blocked
657 Если ( op0 == operation_blocked )
659   Записывает в op0 значение operation_continue
662 Если ( op1 == operation_blocked )
664   Записывает в op1 значение operation_continue
666 Иначе
666   Если ( op1 == operation_intersection )
668     Записывает в op1 значение operation_union
```

<a id="sym-1651532"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::replace_operations_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 676 · function

```
void boost::geometry::detail::overlay::get_turn_info_linear_areal::replace_operations_i(operation_type &,operation_type & op1)
```

Выполняет присваивание op1 из operation_union. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 676–680

```
679 Записывает в op1 значение operation_union
```

<a id="sym-1651533"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_areal::get_turn_info_for_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_la.hpp, строка 695 · function

```
bool boost::geometry::detail::overlay::get_turn_info_linear_areal::get_turn_info_for_endpoint(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,IntersectionInfo const & inters,method_type,OutputIterator out,Strategy const & strategy)
```

AST с фрагментами · строки 695–884

```
704 Операция — namespace ov = overlay;
705 Операция — using get_info_e = ov::get_turn_info_for_endpoint<EnableFirst, EnableLast>;
707 Объявляет — std::size_t const ip_count = inters.i_info().count;
709 Если (ip_count == 0)
711   Возвращает false
714 Если (! range_p.is_first_segment() && ! range_p.is_last_segment())
717   Возвращает false
720 Объявляет — linear_intersections intersections(range_p.at(0), range_q.at(0), inters.result(), range_p.is_last_segment(), range_q.is_last_segment(), strategy);
726 Объявляет — linear_intersections::ip_info const& ip0 = intersections.template get<0>();
727 Объявляет — linear_intersections::ip_info const& ip1 = intersections.template get<1>();
729 Объявляет — const bool opposite = inters.d_info().opposite;
734 Объявляет — bool was_first_point_handled = false;
735 Фрагмент с неоднозначным синтаксисом — if
735 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableFirst)
809 Фрагмент с неоднозначным синтаксисом — if
809 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableLast)
883 Возвращает false
```

<a id="sym-1651534"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 45 · function

```
OutputIterator boost::geometry::detail::overlay::get_turn_info_linear_linear::apply(UniqueSubRange1 const & range_p,UniqueSubRange2 const & range_q,TurnInfo const & tp_model,UmbrellaStrategy const & umbrella_strategy,OutputIterator out)
```

AST с фрагментами · строки 45–466

```
52 Операция — using inters_info = intersection_info < UniqueSubRange1, UniqueSubRange2, typename TurnInfo::point_type, UmbrellaStrategy >;
59 Объявляет — inters_info inters(range_p, range_q, umbrella_strategy);
61 Объявляет — char const method = inters.d_info().how;
64 Объявляет — TurnInfo tp = tp_model;
67 Выбор ветви — switch(method)
69   Ветка 'a'
70   Ветка 'f'
71   Ветка 's'
72     Вызывает get_turn_info_for_endpoint<true, true> ::apply(range_p, range_q, tp_model, inters, method_none, out, umbrella_strategy)
76     Выходит из ближайшего цикла или switch — break;
78   Ветка 'd'
79     Выходит из ближайшего цикла или switch — break;
81   Ветка 'm'
83     Операция — using handler = touch_interior<TurnInfo, verify_policy_ll>;
85     Если ( get_turn_info_for_endpoint<false, true> ::apply(range_p, range_q, tp_model, inters, method_touch_interior, out, umbrella_strategy) )
92     Иначе
95       Если ( inters.d_info().arrival[1] == 1)
97         Вызывает handler::template apply<0>(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
102       Иначе
105         Вызывает handler::template apply<1>(range_q, range_p, tp, inters.i_info(), inters.d_info(), inters.swapped_sides(), umbrella_strategy)
111       Если ( tp.operations[0].operation == operation_blocked )
113         Записывает в tp.operations[1].is_collinear значение true
115       Если ( tp.operations[1].operation == operation_blocked )
117         Записывает в tp.operations[0].is_collinear значение true
120       Вызывает replace_method_and_operations_tm(tp.method, tp.operations[0].operation, tp.operations[1].operation)
124       Записывает в *out++ значение tp
127     Выходит из ближайшего цикла или switch — break;
128   Ветка 'i'
130     Вызывает crosses<TurnInfo>::apply(tp, inters.i_info(), inters.d_info())
132     Вызывает replace_operations_i(tp.operations[0].operation, tp.operations[1].operation)
134     Записывает в *out++ значение tp
136     Выходит из ближайшего цикла или switch — break;
137   Ветка 't'
139     Операция — using handler = touch<TurnInfo, verify_policy_ll>;
142     Если ( get_turn_info_for_endpoint<false, true> ::apply(range_p, range_q, tp_model, inters, method_touch, out, umbrella_strategy) )
149     Иначе
151       Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
162       Если ( tp.operations[0].operation == operation_blocked && tp.operations[1].operation == operation_blocked )
166         Если ( inters.is_spike_p() && inters.is_spike_q() )
168           Записывает в tp.operations[0].operation значение operation_union
169           Записывает в tp.operations[1].operation значение operation_union
171         Иначе
173           Записывает в tp.operations[0].is_collinear значение true
174           Записывает в tp.operations[1].is_collinear значение true
177       Иначе
177         Если ( tp.operations[0].operation == operation_blocked )
180           Если ( inters.is_spike_p() )
182             Если ( inters.sides().qk_wrt_p1() == 0 )
184               Записывает в tp.operations[0].is_collinear значение true
186             Иначе
188               Записывает в tp.operations[0].operation значение operation_union
191           Иначе
193             Записывает в tp.operations[1].is_collinear значение true
196         Иначе
196           Если ( tp.operations[1].operation == operation_blocked )
199             Если ( inters.is_spike_q() )
201               Если ( inters.sides().pk_wrt_q1() == 0 )
203                 Записывает в tp.operations[1].is_collinear значение true
205               Иначе
207                 Записывает в tp.operations[1].operation значение operation_union
210             Иначе
212               Записывает в tp.operations[0].is_collinear значение true
215           Иначе
215             Если ( tp.operations[0].operation == operation_continue && tp.operations[1].operation == operation_continue )
219               Если ( inters.sides().pk_wrt_q1() == -inters.sides().qk_wrt_q1() && inters.is_spike_p() )
222                 Записывает в tp.operations[0].operation значение operation_union
223                 Записывает в tp.operations[1].operation значение operation_union
226             Иначе
226               Если ( tp.operations[0].operation == operation_none && tp.operations[1].operation == operation_none )
230                 Объявляет — bool const is_p = inters.is_spike_p();
231                 Объявляет — bool const is_q = inters.is_spike_q();
233                 Если ( is_p || is_q )
235                   Записывает в tp.operations[0].operation значение operation_union
236                   Записывает в tp.operations[1].operation значение operation_union
238                   Если ( inters.sides().pk_wrt_q2() == 0 )
240                     Записывает в tp.operations[0].operation значение operation_continue
241                     Если ( is_p )
243                       Записывает в tp.operations[0].is_collinear значение true
247                   Если ( inters.sides().qk_wrt_p2() == 0 )
249                     Записывает в tp.operations[1].operation значение operation_continue
250                     Если ( is_q )
252                       Записывает в tp.operations[1].is_collinear значение true
260       Вызывает replace_method_and_operations_tm(tp.method, tp.operations[0].operation, tp.operations[1].operation)
264       Если (! handle_spikes)
266         Записывает в *out++ значение tp
268       Иначе
268         Если (! append_opposite_spikes<append_touches>(tp, inters, out))
270           Записывает в *out++ значение tp
274     Выходит из ближайшего цикла или switch — break;
275   Ветка 'e'
277     Операция — using handler = equal<TurnInfo, verify_policy_ll>;
279     Если ( get_turn_info_for_endpoint<true, true> ::apply(range_p, range_q, tp_model, inters, method_equal, out, umbrella_strategy) )
286     Иначе
288       Записывает в tp.operations[0].is_collinear значение true
289       Записывает в tp.operations[1].is_collinear значение true
291       Если ( ! inters.d_info().opposite )
295         Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
299         Объявляет — operation_type spike_op = ( tp.operations[0].operation != operation_continue || tp.operations[1].operation != operation_continue ) ? operation_union : operation_continue;
306         Объявляет — turn_transformer_ec transformer(method_touch);
307         Вызывает transformer(tp)
310         Если (! handle_spikes)
312           Записывает в *out++ значение tp
314         Иначе
314           Если (! append_collinear_spikes(tp, inters, method_touch, spike_op, out))
317             Записывает в *out++ значение tp
320       Иначе
324         Вызывает equal_opposite < TurnInfo, AssignPolicy >::apply(range_p, range_q, tp, out, inters)
332     Выходит из ближайшего цикла или switch — break;
333   Ветка 'c'
336     Если ( get_turn_info_for_endpoint<true, true> ::apply(range_p, range_q, tp_model, inters, method_collinear, out, umbrella_strategy) )
343     Иначе
346       Записывает в tp.operations[0].is_collinear значение true
347       Записывает в tp.operations[1].is_collinear значение true
349       Если ( ! inters.d_info().opposite )
351         Объявляет — method_type method_replace = method_touch_interior;
352         Объявляет — operation_type spike_op = operation_continue;
354         Если ( inters.d_info().arrival[0] == 0 )
357           Операция — using handler = equal<TurnInfo, verify_policy_ll>;
359           Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides(), umbrella_strategy)
363           Записывает в method_replace значение method_touch
364           Если ( tp.operations[0].operation != operation_continue || tp.operations[1].operation != operation_continue )
367             Записывает в spike_op значение operation_union
370         Иначе
372           Операция — using handler = collinear<TurnInfo, verify_policy_ll>;
373           Вызывает handler::apply(range_p, range_q, tp, inters.i_info(), inters.d_info(), inters.sides())
382         Объявляет — turn_transformer_ec transformer(method_replace);
383         Вызывает transformer(tp)
386         Если (! handle_spikes)
388           Записывает в *out++ значение tp
390         Иначе
390           Если (! append_collinear_spikes(tp, inters, method_replace, spike_op, out))
394             Записывает в *out++ значение tp
397       Иначе
400         Объявляет — turn_transformer_ec transformer(method_touch_interior);
403         Фрагмент с неоднозначным синтаксисом — if
403         Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (handle_spikes)
412         Вызывает collinear_opposite < TurnInfo, AssignPolicy >::apply(range_p, range_q, tp, out, inters, inters.sides(), transformer)
422     Выходит из ближайшего цикла или switch — break;
423   Ветка '0'
426     Фрагмент с неоднозначным синтаксисом — if
426     Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (AssignPolicy::include_degenerate)
455     Выходит из ближайшего цикла или switch — break;
456   Ветка default
458     Ветка препроцессора — #if ! defined(BOOST_GEOMETRY_OVERLAY_NO_THROW)
459       Вызывает BOOST_THROW_EXCEPTION(turn_info_exception(method))
462     Выходит из ближайшего цикла или switch — break;
465 Возвращает out
```

<a id="sym-1651535"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::append_collinear_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 471 · function

```
bool boost::geometry::detail::overlay::get_turn_info_linear_linear::append_collinear_spikes(TurnInfo & tp,IntersectionInfo const & inters_info,method_type method,operation_type spike_op,OutIt out)
```

AST · строки 471–530

```
479 Объявляет — bool is_p_spike = tp.operations[0].operation == spike_op && inters_info.is_spike_p();
481 Объявляет — bool is_q_spike = tp.operations[1].operation == spike_op && inters_info.is_spike_q();
484 Если ( is_p_spike && is_q_spike )
486   Если ( tp.method == method_equal && tp.operations[0].operation == operation_continue && tp.operations[1].operation == operation_continue )
491     Возвращает false
494   Записывает в tp.method значение method
495   Записывает в tp.operations[0].operation значение operation_blocked
496   Записывает в tp.operations[1].operation значение operation_blocked
497   Записывает в *out++ значение tp
498   Записывает в tp.operations[0].operation значение operation_intersection
499   Записывает в tp.operations[1].operation значение operation_intersection
500   Записывает в *out++ значение tp
502   Возвращает true
504 Иначе
504   Если ( is_p_spike )
506     Записывает в tp.method значение method
507     Записывает в tp.operations[0].operation значение operation_blocked
508     Записывает в tp.operations[1].operation значение operation_union
509     Записывает в *out++ значение tp
510     Записывает в tp.operations[0].operation значение operation_intersection
512     Записывает в *out++ значение tp
514     Возвращает true
516   Иначе
516     Если ( is_q_spike )
518       Записывает в tp.method значение method
519       Записывает в tp.operations[0].operation значение operation_union
520       Записывает в tp.operations[1].operation значение operation_blocked
521       Записывает в *out++ значение tp
523       Записывает в tp.operations[1].operation значение operation_intersection
524       Записывает в *out++ значение tp
526       Возвращает true
529 Возвращает false
```

<a id="sym-1651536"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::append_opposite_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 538 · function

```
bool boost::geometry::detail::overlay::get_turn_info_linear_linear::append_opposite_spikes(TurnInfo & tp,IntersectionInfo const & inters,OutIt out)
```

AST с фрагментами · строки 538–629

```
542 Объявляет — static const bool is_version_touches = (Version == append_touches);
544 Объявляет — bool is_p_spike = ( is_version_touches ? ( tp.operations[0].operation == operation_continue || tp.operations[0].operation == operation_intersection ) : true ) && inters.is_spike_p();
549 Объявляет — bool is_q_spike = ( is_version_touches ? ( tp.operations[1].operation == operation_continue || tp.operations[1].operation == operation_intersection ) : true ) && inters.is_spike_q();
555 Объявляет — bool res = false;
557 Если (is_p_spike)
559   Объявляет — bool output_spike = false;
560   Фрагмент с неоднозначным синтаксисом — if
560   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (is_version_touches)
568   Объявляет — else if (inters.d_info().arrival[0] == 1) // Version == append_collinear_opposite
570   Записывает в tp.operations[0].is_collinear значение true
571   Записывает в tp.operations[1].is_collinear значение false
573   Вызывает BOOST_GEOMETRY_ASSERT(inters.i_info().count > 1)
574   Вызывает base_turn_handler::assign_point(tp, method_touch_interior, inters.i_info(), 1)
577   Записывает в output_spike значение true
580   Если (output_spike)
582     Записывает в tp.operations[0].operation значение operation_blocked
583     Записывает в tp.operations[1].operation значение operation_intersection
584     Записывает в *out++ значение tp
585     Записывает в tp.operations[0].operation значение operation_intersection
587     Записывает в *out++ значение tp
589     Записывает в res значение true
593 Если (is_q_spike)
595   Объявляет — bool output_spike = false;
596   Фрагмент с неоднозначным синтаксисом — if
596   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (is_version_touches)
604   Объявляет — else if (inters.d_info().arrival[1] == 1) // Version == append_collinear_opposite
606   Записывает в tp.operations[0].is_collinear значение false
607   Записывает в tp.operations[1].is_collinear значение true
609   Вызывает BOOST_GEOMETRY_ASSERT(inters.i_info().count > 0)
610   Вызывает base_turn_handler::assign_point(tp, method_touch_interior, inters.i_info(), 0)
612   Записывает в output_spike значение true
615   Если (output_spike)
617     Записывает в tp.operations[0].operation значение operation_intersection
618     Записывает в tp.operations[1].operation значение operation_blocked
619     Записывает в *out++ значение tp
621     Записывает в tp.operations[1].operation значение operation_intersection
622     Записывает в *out++ значение tp
624     Записывает в res значение true
628 Возвращает res
```

<a id="sym-1651537"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::replace_method_and_operations_tm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 631 · function

```
void boost::geometry::detail::overlay::get_turn_info_linear_linear::replace_method_and_operations_tm(method_type & method,operation_type & op0,operation_type & op1)
```

AST · строки 631–670

```
635 Если ( op0 == operation_blocked && op1 == operation_blocked )
638   Записывает в method значение (method == method_touch ? method_equal : method_collinear)
639   Записывает в op0 значение operation_continue
640   Записывает в op1 значение operation_continue
642 Иначе
644   Если ( op0 == operation_continue || op0 == operation_blocked )
646     Записывает в op0 значение operation_intersection
648   Иначе
648     Если ( op0 == operation_intersection )
650       Записывает в op0 значение operation_union
653   Если ( op1 == operation_continue || op1 == operation_blocked )
655     Записывает в op1 значение operation_intersection
657   Иначе
657     Если ( op1 == operation_intersection )
659       Записывает в op1 значение operation_union
663   Если ( method == method_error )
665     Записывает в method значение method_touch_interior
666     Записывает в op0 значение operation_union
667     Записывает в op1 значение operation_union
```

<a id="sym-1651538"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::turn_transformer_ec::turn_transformer_ec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 675 · function

```
boost::geometry::detail::overlay::get_turn_info_linear_linear::turn_transformer_ec::turn_transformer_ec(method_type method_t_or_m)
```

AST · строки 675–677

```
676 Инициализирует — : m_method(method_t_or_m)
677 Пустое тело функции.
```

<a id="sym-1651539"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::turn_transformer_ec::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 680 · function

```
void boost::geometry::detail::overlay::get_turn_info_linear_linear::turn_transformer_ec::operator ()(Turn & turn) const
```

AST · строки 680–715

```
682 Объявляет — operation_type & op0 = turn.operations[0].operation;
683 Объявляет — operation_type & op1 = turn.operations[1].operation;
685 Вызывает BOOST_GEOMETRY_ASSERT(op0 != operation_blocked || op1 != operation_blocked )
687 Если ( op0 == operation_blocked )
689   Записывает в op0 значение operation_intersection
691 Иначе
691   Если ( op0 == operation_intersection )
693     Записывает в op0 значение operation_union
696 Если ( op1 == operation_blocked )
698   Записывает в op1 значение operation_intersection
700 Иначе
700   Если ( op1 == operation_intersection )
702     Записывает в op1 значение operation_union
705 Если ( op0 == operation_intersection || op0 == operation_union || op1 == operation_intersection || op1 == operation_union )
708   Записывает в turn.method значение m_method
713 Записывает в turn.operations[0].is_collinear значение op0 != operation_intersection
714 Записывает в turn.operations[1].is_collinear значение op1 != operation_intersection
```

<a id="sym-1651540"></a>

## boost::geometry::detail::overlay::get_turn_info_linear_linear::replace_operations_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turn_info_ll.hpp, строка 721 · function

```
void boost::geometry::detail::overlay::get_turn_info_linear_linear::replace_operations_i(operation_type & op0,operation_type & op1)
```

AST · строки 721–732

```
723 Если ( op0 == operation_intersection )
725   Записывает в op0 значение operation_union
728 Если ( op1 == operation_intersection )
730   Записывает в op1 значение operation_union
```

<a id="sym-1651541"></a>

## boost::geometry::detail::get_turns::no_interrupt_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 95 · function

```
bool boost::geometry::detail::get_turns::no_interrupt_policy::apply(Range const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-1651542"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::unique_sub_range_from_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 113 · function

```
boost::geometry::detail::get_turns::unique_sub_range_from_section::unique_sub_range_from_section(Section const & section,signed_size_type index,CircularIterator circular_iterator,Point const & previous,Point const & current,Strategy const & strategy)
```

AST · строки 113–124

```
117 Инициализирует — : m_section(section) , m_index(index) , m_previous_point(previous) , m_current_point(current) , m_circular_iterator(circular_iterator) , m_next_point_retrieved(false) , m_strategy(strategy)
124 Пустое тело функции.
```

<a id="sym-1651543"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::is_first_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 126 · function

```
bool boost::geometry::detail::get_turns::unique_sub_range_from_section::is_first_segment() const
```

AST · строки 126–129

```
128 Возвращает !IsAreal && m_section.is_non_duplicate_first && m_index == m_section.begin_index
```

<a id="sym-1651544"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::is_last_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 130 · function

```
bool boost::geometry::detail::get_turns::unique_sub_range_from_section::is_last_segment() const
```

AST · строки 130–133

```
132 Возвращает size() == 2u
```

<a id="sym-1651545"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 135 · function

```
std::size_t boost::geometry::detail::get_turns::unique_sub_range_from_section::size() const
```

AST · строки 135–139

```
137 Возвращает IsAreal ? 3 : m_section.is_non_duplicate_last && m_index + 1 >= m_section.end_index ? 2 : 3
```

<a id="sym-1651546"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 141 · function

```
Point const & boost::geometry::detail::get_turns::unique_sub_range_from_section::at(std::size_t index) const
```

Границы Ctags · строки 141–151

```
143 Вызывает BOOST_GEOMETRY_ASSERT(index < size())
144 Выбор ветви — switch (index)
146   Ветка 0
146     Возвращает m_previous_point
147   Ветка 1
147     Возвращает m_current_point
148   Ветка 2
148     Возвращает get_next_point()
149   Ветка default
149     Возвращает m_previous_point
```

<a id="sym-1651547"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::get_next_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 154 · function

```
Point const & boost::geometry::detail::get_turns::unique_sub_range_from_section::get_next_point() const
```

Границы Ctags · строки 154–162

```
156 Если (! m_next_point_retrieved)
158   Вызывает advance_to_non_duplicate_next(m_current_point, m_circular_iterator)
159   Записывает в m_next_point_retrieved значение true
161 Возвращает *m_circular_iterator
```

<a id="sym-1651548"></a>

## boost::geometry::detail::get_turns::unique_sub_range_from_section::advance_to_non_duplicate_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 164 · function

```
void boost::geometry::detail::get_turns::unique_sub_range_from_section::advance_to_non_duplicate_next(Point const & current,CircularIterator & circular_iterator) const
```

AST · строки 164–181

```
175 Объявляет — std::size_t check = 0;
176 Цикл с условием — while (! detail::disjoint::disjoint_point_point(current, *circular_iterator, m_strategy) && check++ < m_section.range_count)
179   Операция — circular_iterator++
```

<a id="sym-1651549"></a>

## boost::geometry::detail::get_turns::get_turns_in_sections::adjacent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 221 · function

```
bool boost::geometry::detail::get_turns::get_turns_in_sections::adjacent(Section const & section,signed_size_type index1,signed_size_type index2)
```

AST · строки 221–238

```
230 Объявляет — signed_size_type const n = static_cast<signed_size_type>(section.range_count);
232 Вызывает boost::ignore_unused(n, index1, index2)
234 Возвращает util::is_areal<Geometry>::value && index1 == 0 && index2 >= n - 2
```

<a id="sym-1651550"></a>

## boost::geometry::detail::get_turns::get_turns_in_sections::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 244 · function

```
bool boost::geometry::detail::get_turns::get_turns_in_sections::apply(int source_id1,Geometry1 const & geometry1,Section1 const & sec1,int source_id2,Geometry2 const & geometry2,Section2 const & sec2,bool skip_larger,bool skip_adjacent,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy)
```

AST · строки 244–389

```
252 Вызывает boost::ignore_unused(interrupt_policy)
254 Объявляет — static bool const areal1 = util::is_areal<Geometry1>::value;
255 Объявляет — static bool const areal2 = util::is_areal<Geometry2>::value;
257 Если ((sec1.duplicate && (sec1.count + 1) < sec1.range_count) || (sec2.duplicate && (sec2.count + 1) < sec2.range_count))
264   Возвращает true
267 Объявляет — range1_view const view1(range_by_section(geometry1, sec1));
268 Объявляет — range2_view const view2(range_by_section(geometry2, sec2));
270 Объявляет — range1_iterator begin_range_1 = boost::begin(view1);
271 Объявляет — range1_iterator end_range_1 = boost::end(view1);
273 Объявляет — range2_iterator begin_range_2 = boost::begin(view2);
274 Объявляет — range2_iterator end_range_2 = boost::end(view2);
276 Объявляет — int const dir1 = sec1.directions[0];
277 Объявляет — int const dir2 = sec2.directions[0];
278 Объявляет — signed_size_type index1 = sec1.begin_index;
279 Объявляет — signed_size_type ndi1 = sec1.non_duplicate_index;
281 Объявляет — range1_iterator prev1, it1, end1;
283 Вызывает get_start_point_iterator(sec1, view1, prev1, it1, end1, index1, ndi1, dir1, sec2.bounding_box)
288 Объявляет — circular1_iterator next1(begin_range_1, end_range_1, it1, true);
289 Операция — next1++
294 Цикл — for (prev1 = it1++, next1++; it1 != end1 && ! detail::section::exceeding<0>(dir1, *prev1, sec1.bounding_box, sec2.bounding_box); ++prev1, ++it1, ++index1, ++next1, ++ndi1)
298   Объявляет — unique_sub_range_from_section < areal1, Section1, point1_type, circular1_iterator, Strategy > unique_sub_range1(sec1, index1, circular1_iterator(begin_range_1, end_range_1, next1, true), *prev1, *it1, strategy);
307   Объявляет — signed_size_type index2 = sec2.begin_index;
308   Объявляет — signed_size_type ndi2 = sec2.non_duplicate_index;
310   Объявляет — range2_iterator prev2, it2, end2;
312   Вызывает get_start_point_iterator(sec2, view2, prev2, it2, end2, index2, ndi2, dir2, sec1.bounding_box)
314   Объявляет — circular2_iterator next2(begin_range_2, end_range_2, it2, true);
315   Операция — next2++
317   Цикл — for (prev2 = it2++, next2++; it2 != end2 && ! detail::section::exceeding<0>(dir2, *prev2, sec2.bounding_box, sec1.bounding_box); ++prev2, ++it2, ++index2, ++next2, ++ndi2)
321     Объявляет — bool skip = false;
323     Если (source_id1 == source_id2 && sec1.ring_id.multi_index == sec2.ring_id.multi_index && sec1.ring_id.ring_index == sec2.ring_id.ring_index)
329       Если (skip_larger && index1 >= index2)
332         Записывает в skip значение true
334       Иначе
334         Если (skip_adjacent)
344           Записывает в skip значение ndi2 == ndi1 + 1 || adjacent<Geometry1>(sec1, index1, index2)
349     Если (! skip)
351       Объявляет — unique_sub_range_from_section < areal2, Section2, point2_type, circular2_iterator, Strategy > unique_sub_range2(sec2, index2, circular2_iterator(begin_range_2, end_range_2, next2), *prev2, *it2, strategy);
360       Операция — using turn_info = typename boost::range_value<Turns>::type;
362       Объявляет — turn_info ti;
363       Записывает в ti.operations[0].seg_id значение segment_identifier(source_id1, sec1.ring_id.multi_index, sec1.ring_id.ring_index, index1)
366       Записывает в ti.operations[1].seg_id значение segment_identifier(source_id2, sec2.ring_id.multi_index, sec2.ring_id.ring_index, index2)
370       Объявляет — std::size_t const size_before = boost::size(turns);
372       Вызывает TurnPolicy::apply(unique_sub_range1, unique_sub_range2, ti, strategy, std::back_inserter(turns))
376       Если (InterruptPolicy::enabled)
378         Если (interrupt_policy.apply( std::make_pair(range::pos(turns, size_before), boost::end(turns))))
382           Возвращает false
388 Возвращает true
```

<a id="sym-1651551"></a>

## boost::geometry::detail::get_turns::get_turns_in_sections::get_start_point_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 401 · function

```
void boost::geometry::detail::get_turns::get_turns_in_sections::get_start_point_iterator(Section const & section,Range const & range,typename boost::range_iterator<Range const>::type & it,typename boost::range_iterator<Range const>::type & prev,typename boost::range_iterator<Range const>::type & end,signed_size_type & index,signed_size_type & ndi,int dir,Box const & other_bounding_box)
```

AST · строки 401–420

```
409 Записывает в it значение boost::begin(range) + section.begin_index
410 Записывает в end значение boost::begin(range) + section.end_index + 1
414 Записывает в prev значение it++
415 Цикл — for(; it != end && detail::section::preceding<0>(dir, *it, section.bounding_box, other_bounding_box); prev = it++, index++, ndi++)
419 Записывает в it значение prev
```

<a id="sym-1651552"></a>

## boost::geometry::detail::get_turns::section_visitor::section_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 442 · function

```
boost::geometry::detail::get_turns::section_visitor::section_visitor(int id1,Geometry1 const & g1,int id2,Geometry2 const & g2,Strategy const & strategy,Turns & turns,InterruptPolicy & ip)
```

AST · строки 442–452

```
447 Инициализирует — : m_source_id1(id1), m_geometry1(g1) , m_source_id2(id2), m_geometry2(g2) , m_strategy(strategy) , m_turns(turns) , m_interrupt_policy(ip)
452 Пустое тело функции.
```

<a id="sym-1651553"></a>

## boost::geometry::detail::get_turns::section_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 455 · function

```
bool boost::geometry::detail::get_turns::section_visitor::apply(Section const & sec1,Section const & sec2)
```

AST · строки 455–476

```
457 Если (! detail::disjoint::disjoint_box_box(sec1.bounding_box, sec2.bounding_box, m_strategy) )
462   Возвращает get_turns_in_sections < Geometry1, Geometry2, Reverse1, Reverse2, Section, Section, TurnPolicy >::apply(m_source_id1, m_geometry1, sec1, m_source_id2, m_geometry2, sec2, false, false, m_strategy, m_turns, m_interrupt_policy)
475 Возвращает true
```

<a id="sym-1651554"></a>

## boost::geometry::detail::get_turns::get_turns_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 491 · function

```
void boost::geometry::detail::get_turns::get_turns_generic::apply(int source_id1,Geometry1 const & geometry1,int source_id2,Geometry2 const & geometry2,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy)
```

AST · строки 491–530

```
499 Операция — using ip_type = typename boost::range_value<Turns>::type;
500 Операция — using point_type = typename ip_type::point_type;
502 Операция — using box_type = model::box<point_type>;
503 Операция — using sections_type = geometry::sections<box_type, 2>;
505 Объявляет — sections_type sec1, sec2;
506 Операция — using dimensions = std::integer_sequence<std::size_t, 0, 1>;
508 Вызывает geometry::sectionalize<Reverse1, dimensions>(geometry1, sec1, strategy, 0)
510 Вызывает geometry::sectionalize<Reverse2, dimensions>(geometry2, sec2, strategy, 1)
514 Объявляет — section_visitor < Geometry1, Geometry2, Reverse1, Reverse2, TurnPolicy, Strategy, Turns, InterruptPolicy > visitor(source_id1, geometry1, source_id2, geometry2, strategy, turns, interrupt_policy);
524 Вызывает geometry::partition < box_type >::apply(sec1, sec2, visitor, detail::section::get_section_box<Strategy>(strategy), detail::section::overlaps_section_box<Strategy>(strategy))
```

<a id="sym-1651555"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::unique_sub_range_from_box_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 560 · function

```
boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::unique_sub_range_from_box_policy(box_array const & box)
```

AST · строки 560–563

```
561 Инициализирует — : m_box(box) , m_index(0)
563 Пустое тело функции.
```

<a id="sym-1651556"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::is_first_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 565 · function

```
bool boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::is_first_segment()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 565–565

```
565 Возвращает false
```

<a id="sym-1651557"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::is_last_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 566 · function

```
bool boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::is_last_segment()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 566–566

```
566 Возвращает false
```

<a id="sym-1651558"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 567 · function

```
std::size_t boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::size()
```

AST · строки 567–567

```
567 Возвращает 4
```

<a id="sym-1651559"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 569 · function

```
box_point_type const & boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::at(std::size_t index) const
```

Границы Ctags · строки 569–573

```
571 Вызывает BOOST_GEOMETRY_ASSERT(index < size())
572 Возвращает m_box[(m_index + index) % 4]
```

<a id="sym-1651560"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 575 · function

```
void boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_box_policy::next()
```

AST · строки 575–578

```
577 Операция — m_index++
```

<a id="sym-1651561"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::unique_sub_range_from_view_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 589 · function

```
boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::unique_sub_range_from_view_policy(view_type const & view,point_type const & pi,point_type const & pj,iterator_type it)
```

AST · строки 589–596

```
590 Инициализирует — : m_view(view) , m_pi(pi) , m_pj(pj) , m_circular_iterator(boost::begin(view), boost::end(view), it, true)
595 Операция — ++m_circular_iterator
```

<a id="sym-1651562"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::is_first_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 598 · function

```
bool boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::is_first_segment()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 598–598

```
598 Возвращает false
```

<a id="sym-1651563"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::is_last_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 599 · function

```
bool boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::is_last_segment()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 599–599

```
599 Возвращает false
```

<a id="sym-1651564"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 600 · function

```
std::size_t boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::size()
```

AST · строки 600–600

```
600 Возвращает 3
```

<a id="sym-1651565"></a>

## boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 602 · function

```
point_type const & boost::geometry::detail::get_turns::get_turns_cs::unique_sub_range_from_view_policy::at(std::size_t index) const
```

Границы Ctags · строки 602–612

```
604 Вызывает BOOST_GEOMETRY_ASSERT(index < size())
605 Выбор ветви — switch (index)
607   Ветка 0
607     Возвращает m_pi
608   Ветка 1
608     Возвращает m_pj
609   Ветка 2
609     Возвращает *m_circular_iterator
610   Ветка default
610     Возвращает m_pi
```

<a id="sym-1651566"></a>

## boost::geometry::detail::get_turns::get_turns_cs::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 622 · function

```
void boost::geometry::detail::get_turns::get_turns_cs::apply(int source_id1,Range const & range,int source_id2,Box const & box,IntersectionStrategy const & intersection_strategy,Turns & turns,InterruptPolicy & interrupt_policy,signed_size_type multi_index=-1,signed_size_type ring_index=-1)
```

AST · строки 622–665

```
631 Если ( boost::size(range) <= 1)
633   Завершает вызов без значения
636 Объявляет — box_array box_points;
637 Вызывает assign_box_corners_oriented<ReverseBox>(box, box_points)
639 Объявляет — view_type const view(range);
643 Объявляет — iterator_type it = boost::begin(view);
645 Объявляет — signed_size_type index = 0;
647 Цикл — for (iterator_type prev = it++; it != boost::end(view); prev = it++, index++)
651   Объявляет — segment_identifier seg_id(source_id1, multi_index, ring_index, index);
654   Объявляет — unique_sub_range_from_view_policy view_unique_sub_range(view, *prev, *it, it);
656   Вызывает get_turns_with_box(seg_id, source_id2, view_unique_sub_range, box_points, intersection_strategy, turns, interrupt_policy)
```

<a id="sym-1651567"></a>

## boost::geometry::detail::get_turns::get_turns_cs::get_turns_with_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 675 · function

```
void boost::geometry::detail::get_turns::get_turns_cs::get_turns_with_box(segment_identifier const & seg_id,int source_id2,unique_sub_range_from_view_policy const & range_unique_sub_range,box_array const & box,IntersectionStrategy const & intersection_strategy,Turns & turns,InterruptPolicy & interrupt_policy)
```

AST · строки 675–721

```
683 Вызывает boost::ignore_unused(interrupt_policy)
687 Операция — using turn_info = typename boost::range_value<Turns>::type;
689 Объявляет — turn_info ti;
690 Записывает в ti.operations[0].seg_id значение seg_id
692 Объявляет — unique_sub_range_from_box_policy box_unique_sub_range(box);
693 Записывает в ti.operations[1].seg_id значение segment_identifier(source_id2, -1, -1, 0)
694 Вызывает TurnPolicy::apply(range_unique_sub_range, box_unique_sub_range, ti, intersection_strategy, std::back_inserter(turns))
698 Записывает в ti.operations[1].seg_id значение segment_identifier(source_id2, -1, -1, 1)
699 Вызывает box_unique_sub_range.next()
700 Вызывает TurnPolicy::apply(range_unique_sub_range, box_unique_sub_range, ti, intersection_strategy, std::back_inserter(turns))
704 Записывает в ti.operations[1].seg_id значение segment_identifier(source_id2, -1, -1, 2)
705 Вызывает box_unique_sub_range.next()
706 Вызывает TurnPolicy::apply(range_unique_sub_range, box_unique_sub_range, ti, intersection_strategy, std::back_inserter(turns))
710 Записывает в ti.operations[1].seg_id значение segment_identifier(source_id2, -1, -1, 3)
711 Вызывает box_unique_sub_range.next()
712 Вызывает TurnPolicy::apply(range_unique_sub_range, box_unique_sub_range, ti, intersection_strategy, std::back_inserter(turns))
716 Если (InterruptPolicy::enabled)
718   Вызывает interrupt_policy.apply(turns)
```

<a id="sym-1651568"></a>

## boost::geometry::detail::get_turns::get_turns_polygon_cs::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 735 · function

```
void boost::geometry::detail::get_turns::get_turns_polygon_cs::apply(int source_id1,Polygon const & polygon,int source_id2,Box const & box,IntersectionStrategy const & intersection_strategy,Turns & turns,InterruptPolicy & interrupt_policy,signed_size_type multi_index=-1)
```

AST · строки 735–771

```
743 Операция — using intersector_type = detail::get_turns::get_turns_cs < geometry::ring_type_t<Polygon>, Box, Reverse, ReverseBox, TurnPolicy >;
750 Вызывает intersector_type::apply( source_id1, geometry::exterior_ring(polygon), source_id2, box, intersection_strategy, turns, interrupt_policy, multi_index, -1)
758 Объявляет — signed_size_type i = 0;
760 Объявляет — auto const& rings = interior_rings(polygon);
761 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it, ++i)
763   Вызывает intersector_type::apply( source_id1, *it, source_id2, box, intersection_strategy, turns, interrupt_policy, multi_index, i)
```

<a id="sym-1651569"></a>

## boost::geometry::detail::get_turns::get_turns_multi_polygon_cs::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 784 · function

```
void boost::geometry::detail::get_turns::get_turns_multi_polygon_cs::apply(int source_id1,Multi const & multi,int source_id2,Box const & box,IntersectionStrategy const & intersection_strategy,Turns & turns,InterruptPolicy & interrupt_policy)
```

AST · строки 784–804

```
791 Объявляет — signed_size_type i = 0;
792 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it, ++i)
795   Вызывает get_turns_polygon_cs < typename boost::range_value<Multi>::type, Box, Reverse, ReverseBox, TurnPolicy >::apply(source_id1, *it, source_id2, box, intersection_strategy, turns, interrupt_policy, i)
```

<a id="sym-1651570"></a>

## boost::geometry::dispatch::get_turns_reversed::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 962 · function

```
void boost::geometry::dispatch::get_turns_reversed::apply(int source_id1,Geometry1 const & g1,int source_id2,Geometry2 const & g2,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy)
```

AST · строки 962–977

```
968 Вызывает get_turns < GeometryTag2, GeometryTag1, Geometry2, Geometry1, Reverse2, Reverse1, TurnPolicy >::apply(source_id2, g2, source_id1, g1, strategy, turns, interrupt_policy)
```

<a id="sym-1651571"></a>

## boost::geometry::get_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/get_turns.hpp, строка 1009 · function

```
void boost::geometry::get_turns(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy)
```

AST с фрагментами · строки 1009–1045

```
1015 Вызывает concepts::check_concepts_and_equal_dimensions<Geometry1 const, Geometry2 const>()
1017 Операция — using turn_policy_t = detail::overlay::get_turn_info<AssignPolicy>;
1022 Операция — std::conditional_t < reverse_dispatch<Geometry1, Geometry2>::type::value, dispatch::get_turns_reversed < tag_t<Geometry1>, tag_t<Geometry2>, Geometry1, Geometry2, Reverse1, Reverse2, turn_policy_t >, dispatch::get_turns < tag_t<Geometry1>, tag_t<Geometry2>, Geometry1, Geometry2, Reverse1, Reverse2, turn_policy_t > >::apply(0, geometry1, 1, geometry2, strategy, turns, interrupt_policy)
```

<a id="sym-1651572"></a>

## boost::geometry::detail::overlay::remove_clusters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 58 · function

```
void boost::geometry::detail::overlay::remove_clusters(Turns & turns,Clusters & clusters)
```

AST · строки 58–76

```
60 Объявляет — auto it = clusters.begin();
61 Цикл с условием — while (it != clusters.end())
65   Объявляет — auto current_it = it;
66   Операция — ++it
68   Объявляет — auto const& turn_indices = current_it->second.turn_indices;
69   Если (turn_indices.size() == 1)
71     Объявляет — auto const turn_index = *turn_indices.begin();
72     Записывает в turns[turn_index].cluster_id значение -1
73     Вызывает clusters.erase(current_it)
```

<a id="sym-1651573"></a>

## boost::geometry::detail::overlay::cleanup_clusters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 79 · function

```
void boost::geometry::detail::overlay::cleanup_clusters(Turns & turns,Clusters & clusters)
```

AST · строки 79–100

```
82 Перебор — for (auto& pair : clusters)
84   Объявляет — auto& cinfo = pair.second;
85   Объявляет — auto& indices = cinfo.turn_indices;
86   Цикл — for (auto sit = indices.begin(); sit != indices.end(); /* no increment */)
88     Объявляет — auto current_it = sit;
89     Операция — ++sit
91     Объявляет — auto const turn_index = *current_it;
92     Если (turns[turn_index].discarded)
94       Вызывает indices.erase(current_it)
99 Вызывает remove_clusters(turns, clusters)
```

<a id="sym-1651574"></a>

## boost::geometry::detail::overlay::discard_colocated_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 103 · function

```
void boost::geometry::detail::overlay::discard_colocated_turn(Turn & turn,IndexSet & indices,signed_size_type index)
```

AST · строки 103–110

```
105 Записывает в turn.discarded значение true
107 Записывает в turn.cluster_id значение -1
109 Вызывает indices.insert(index)
```

<a id="sym-1651575"></a>

## boost::geometry::detail::overlay::is_interior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 113 · function

```
bool boost::geometry::detail::overlay::is_interior(segment_identifier const & seg_id)
```

AST · строки 113–116

```
115 Возвращает Reverse ? seg_id.ring_index == -1 : seg_id.ring_index >= 0
```

<a id="sym-1651576"></a>

## boost::geometry::detail::overlay::is_ie_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 119 · function

```
bool boost::geometry::detail::overlay::is_ie_turn(segment_identifier const & ext_seg_0,segment_identifier const & ext_seg_1,segment_identifier const & int_seg_0,segment_identifier const & other_seg_1)
```

AST · строки 119–159

```
124 Если (ext_seg_0.source_index == ext_seg_1.source_index)
127   Возвращает false
144 Объявляет — bool const same_multi0 = ! Reverse0 && ext_seg_0.multi_index == int_seg_0.multi_index;
147 Объявляет — bool const same_multi1 = ! Reverse1 && ext_seg_1.multi_index == other_seg_1.multi_index;
150 Вызывает boost::ignore_unused(same_multi1)
152 Возвращает same_multi0 && same_multi1 && ! is_interior<Reverse0>(ext_seg_0) && is_interior<Reverse0>(int_seg_0) && ext_seg_1.ring_index == other_seg_1.ring_index
```

<a id="sym-1651577"></a>

## boost::geometry::detail::overlay::discard_interior_exterior_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 167 · function

```
void boost::geometry::detail::overlay::discard_interior_exterior_turns(Turns & turns,Clusters & clusters)
```

AST · строки 167–219

```
169 Объявляет — std::set<signed_size_type> indices_to_remove;
171 Перебор — for (auto& pair : clusters)
173   Объявляет — cluster_info& cinfo = pair.second;
175   Вызывает indices_to_remove.clear()
177   Перебор — for (auto index : cinfo.turn_indices)
179     Объявляет — auto& turn = turns[index];
180     Объявляет — segment_identifier const& seg_0 = turn.operations[0].seg_id;
181     Объявляет — segment_identifier const& seg_1 = turn.operations[1].seg_id;
183     Если (! (turn.both(operation_union) || turn.combination(operation_union, operation_blocked)))
187       Переходит к следующей итерации — continue;
190     Перебор — for (auto interior_index : cinfo.turn_indices)
192       Если (index == interior_index)
194         Переходит к следующей итерации — continue;
198       Объявляет — auto& interior_turn = turns[interior_index];
199       Объявляет — segment_identifier const& int_seg_0 = interior_turn.operations[0].seg_id;
200       Объявляет — segment_identifier const& int_seg_1 = interior_turn.operations[1].seg_id;
202       Если (is_ie_turn<Reverse0, Reverse1>(seg_0, seg_1, int_seg_0, int_seg_1))
204         Вызывает discard_colocated_turn(interior_turn, indices_to_remove, interior_index)
206       Если (is_ie_turn<Reverse1, Reverse0>(seg_1, seg_0, int_seg_1, int_seg_0))
208         Вызывает discard_colocated_turn(interior_turn, indices_to_remove, interior_index)
214   Перебор — for (auto index : indices_to_remove)
216     Вызывает cinfo.turn_indices.erase(index)
```

<a id="sym-1651578"></a>

## boost::geometry::detail::overlay::set_colocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 227 · function

```
void boost::geometry::detail::overlay::set_colocation(Turns & turns,Clusters const & clusters)
```

AST · строки 227–253

```
229 Перебор — for (auto const& pair : clusters)
231   Объявляет — cluster_info const& cinfo = pair.second;
233   Объявляет — bool both_target = false;
234   Перебор — for (auto index : cinfo.turn_indices)
236     Объявляет — auto const& turn = turns[index];
237     Если (turn.both(operation_from_overlay<OverlayType>::value))
239       Записывает в both_target значение true
240       Выходит из ближайшего цикла или switch — break;
244   Если (both_target)
246     Перебор — for (auto index : cinfo.turn_indices)
248       Объявляет — auto& turn = turns[index];
249       Записывает в turn.has_colocated_both значение true
```

<a id="sym-1651579"></a>

## boost::geometry::detail::overlay::check_colocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 260 · function

```
void boost::geometry::detail::overlay::check_colocation(bool & has_blocked,signed_size_type cluster_id,Turns const & turns,Clusters const & clusters)
```

AST · строки 260–283

```
263 Операция — using turn_type = typename boost::range_value<Turns>::type;
265 Записывает в has_blocked значение false
267 Объявляет — auto mit = clusters.find(cluster_id);
268 Если (mit == clusters.end())
270   Завершает вызов без значения
273 Объявляет — cluster_info const& cinfo = mit->second;
275 Перебор — for (auto index : cinfo.turn_indices)
277   Объявляет — turn_type const& turn = turns[index];
278   Если (turn.any_blocked())
280     Записывает в has_blocked значение true
```

<a id="sym-1651580"></a>

## boost::geometry::detail::overlay::assign_cluster_ids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 290 · function

```
void boost::geometry::detail::overlay::assign_cluster_ids(Turns & turns,Clusters const & clusters)
```

AST · строки 290–303

```
292 Перебор — for (auto& turn : turns)
294   Записывает в turn.cluster_id значение -1
296 Перебор — for (auto const& kv : clusters)
298   Перебор — for (auto const& index : kv.second.turn_indices)
300     Записывает в turns[index].cluster_id значение kv.first
```

<a id="sym-1651581"></a>

## boost::geometry::detail::overlay::handle_colocations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 321 · function

```
bool boost::geometry::detail::overlay::handle_colocations(Turns & turns,Clusters & clusters)
```

AST с фрагментами · строки 321–365

```
323 Объявляет — static const detail::overlay::operation_type target_operation = detail::overlay::operation_from_overlay<OverlayType>::value;
326 Вызывает get_clusters(turns, clusters)
328 Если (clusters.empty())
330   Возвращает false
333 Вызывает assign_cluster_ids(turns, clusters)
337 Вызывает set_colocation<OverlayType>(turns, clusters)
339 Если (target_operation == operation_intersection)
341   Вызывает discard_interior_exterior_turns < do_reverse<geometry::point_order<Geometry0>::value>::value != Reverse1, do_reverse<geometry::point_order<Geometry1>::value>::value != Reverse2 >(turns, clusters)
351 Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_HANDLE_COLOCATIONS)
352   Операция — std::cout << "*** Colocations " << map.size() << std::endl
353   Перебор — for (auto const& kv : map)
355     Операция — std::cout << kv.first << std::endl
356     Перебор — for (auto const& toi : kv.second)
358       Вызывает detail::debug::debug_print_turn(turns[toi.turn_index])
359       Операция — std::cout << std::endl
364 Возвращает true
```

<a id="sym-1651582"></a>

## boost::geometry::detail::overlay::fill_sbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 375 · function

```
bool boost::geometry::detail::overlay::fill_sbs(Sbs & sbs,Point & turn_point,cluster_info const & cinfo,Turns const & turns,Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 375–400

```
380 Если (cinfo.turn_indices.empty())
382   Возвращает false
385 Объявляет — bool first = true;
386 Перебор — for (auto turn_index : cinfo.turn_indices)
388   Объявляет — auto const& turn = turns[turn_index];
389   Если (first)
391     Записывает в turn_point значение turn.point
393   Цикл — for (int i = 0; i < 2; i++)
395     Вызывает sbs.add(turn, turn.operations[i], turn_index, i, geometry1, geometry2, first)
396     Записывает в first значение false
399 Возвращает true
```

<a id="sym-1651583"></a>

## boost::geometry::detail::overlay::gather_cluster_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_colocations.hpp, строка 412 · function

```
void boost::geometry::detail::overlay::gather_cluster_properties(Clusters & clusters,Turns & turns,operation_type for_operation,Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST с фрагментами · строки 412–512

```
417 Операция — using turn_type = typename boost::range_value<Turns>::type;
418 Операция — using point_type = typename turn_type::point_type;
419 Операция — using turn_operation_type = typename turn_type::turn_operation_type;
422 Операция — using sbs_type = sort_by_side::side_sorter < Reverse1, Reverse2, OverlayType, point_type, Strategy, std::less<int> >;
427 Перебор — for (auto& pair : clusters)
429   Объявляет — cluster_info& cinfo = pair.second;
431   Объявляет — sbs_type sbs(strategy);
432   Объявляет — point_type turn_point;
433   Если (! fill_sbs(sbs, turn_point, cinfo, turns, geometry1, geometry2))
435     Переходит к следующей итерации — continue;
438   Вызывает sbs.apply(turn_point)
440   Вызывает sbs.find_open()
441   Вызывает sbs.assign_zones(for_operation)
443   Записывает в cinfo.open_count значение sbs.open_count(for_operation)
446   Записывает в cinfo.spike_count значение 0
447   Цикл — for (std::size_t i = 0; i + 1 < sbs.m_ranked_points.size(); i++)
449     Объявляет — auto const& current = sbs.m_ranked_points[i];
450     Объявляет — auto const& next = sbs.m_ranked_points[i + 1];
451     Если (current.rank == next.rank && current.direction == detail::overlay::sort_by_side::dir_from && next.direction == detail::overlay::sort_by_side::dir_to)
456       Обновляет cinfo.spike_count операцией += с 1
460   Объявляет — bool const set_startable = OverlayType != overlay_dissolve;
465   Цикл — for (std::size_t i = 0; i < sbs.m_ranked_points.size(); i++)
467     Объявляет — typename sbs_type::rp const& ranked = sbs.m_ranked_points[i];
468     Объявляет — turn_type& turn = turns[ranked.turn_index];
469     Объявляет — turn_operation_type& op = turn.operations[ranked.operation_index];
471     Если (set_startable && for_operation == operation_union && cinfo.open_count == 0)
475       Записывает в op.enriched.startable значение false
478     Если (ranked.direction != sort_by_side::dir_to)
480       Переходит к следующей итерации — continue;
483     Записывает в op.enriched.count_left значение ranked.count_left
484     Записывает в op.enriched.count_right значение ranked.count_right
485     Записывает в op.enriched.rank значение ranked.rank
486     Записывает в op.enriched.zone значение ranked.zone
488     Если (! set_startable)
490       Переходит к следующей итерации — continue;
493     Если (OverlayType == overlay_difference)
495       Если (is_self_turn<OverlayType>(turn))
498         Переходит к следующей итерации — continue;
502     Если ((for_operation == operation_union && ranked.count_left != 0) || (for_operation == operation_intersection && ranked.count_right != 2))
507       Записывает в op.enriched.startable значение false
```

<a id="sym-1651584"></a>

## boost::geometry::detail::overlay::check_within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 44 · function

```
bool boost::geometry::detail::overlay::check_within::apply(Turn const & turn,Geometry0 const & geometry0,Geometry1 const & geometry1,UmbrellaStrategy const & strategy)
```

AST · строки 44–51

```
48 Возвращает turn.operations[0].seg_id.source_index == 0 ? geometry::within(turn.point, geometry1, strategy) : geometry::within(turn.point, geometry0, strategy)
```

<a id="sym-1651585"></a>

## boost::geometry::detail::overlay::check_within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 64 · function

```
bool boost::geometry::detail::overlay::check_within::apply(Turn const & turn,Geometry0 const & geometry0,Geometry1 const & geometry1,UmbrellaStrategy const & strategy)
```

AST · строки 64–72

```
69 Возвращает turn.operations[0].seg_id.source_index == 0 ? ! geometry::covered_by(turn.point, geometry1, strategy) : geometry::within(turn.point, geometry0, strategy)
```

<a id="sym-1651586"></a>

## boost::geometry::detail::overlay::discard_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 84 · function

```
void boost::geometry::detail::overlay::discard_turns::apply(Turns &,Clusters const &,Geometry0 const &,Geometry1 const &,Strategy const &)
```

AST · строки 84–87

```
87 Пустое тело функции.
```

<a id="sym-1651587"></a>

## boost::geometry::detail::overlay::discard_closed_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 105 · function

```
void boost::geometry::detail::overlay::discard_closed_turns::apply(Turns & turns,Clusters const &,Geometry0 const & geometry0,Geometry1 const & geometry1,Strategy const & strategy)
```

AST · строки 105–120

```
109 Перебор — for (auto& turn : turns)
111   Если (! turn.discarded && is_self_turn<overlay_union>(turn) && check_within<overlay_union>::apply(turn, geometry0, geometry1, strategy))
117     Записывает в turn.discarded значение true
```

<a id="sym-1651588"></a>

## boost::geometry::detail::overlay::discard_self_intersection_turns::is_self_cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 130 · function

```
bool boost::geometry::detail::overlay::discard_self_intersection_turns::is_self_cluster(signed_size_type cluster_id,Turns const & turns,Clusters const & clusters)
```

AST · строки 130–149

```
133 Объявляет — auto cit = clusters.find(cluster_id);
134 Если (cit == clusters.end())
136   Возвращает false
139 Объявляет — cluster_info const& cinfo = cit->second;
140 Перебор — for (auto index : cinfo.turn_indices)
142   Если (! is_self_turn<OverlayType>(turns[index]))
144     Возвращает false
148 Возвращает true
```

<a id="sym-1651589"></a>

## boost::geometry::detail::overlay::discard_self_intersection_turns::discard_clusters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 154 · function

```
void boost::geometry::detail::overlay::discard_self_intersection_turns::discard_clusters(Turns & turns,Clusters const & clusters,Geometry0 const & geometry0,Geometry1 const & geometry1,Strategy const & strategy)
```

AST · строки 154–181

```
158 Перебор — for (auto const& pair : clusters)
160   Объявляет — signed_size_type const cluster_id = pair.first;
161   Объявляет — cluster_info const& cinfo = pair.second;
165   Если (! cinfo.turn_indices.empty() && is_self_cluster(cluster_id, turns, clusters))
168     Объявляет — signed_size_type const first_index = *cinfo.turn_indices.begin();
169     Если (! check_within<OverlayType>::apply(turns[first_index], geometry0, geometry1, strategy))
174       Перебор — for (auto index : cinfo.turn_indices)
176         Записывает в turns[index].discarded значение true
```

<a id="sym-1651590"></a>

## boost::geometry::detail::overlay::discard_self_intersection_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/handle_self_turns.hpp, строка 188 · function

```
void boost::geometry::detail::overlay::discard_self_intersection_turns::apply(Turns & turns,Clusters const & clusters,Geometry0 const & geometry0,Geometry1 const & geometry1,Strategy const & strategy)
```

AST · строки 188–209

```
192 Вызывает discard_clusters(turns, clusters, geometry0, geometry1, strategy)
194 Перебор — for (auto& turn : turns)
198   Если (! turn.discarded && is_self_turn<overlay_intersection>(turn) && ! check_within<OverlayType>::apply(turn, geometry0, geometry1, strategy))
205     Записывает в turn.operations[0].enriched.startable значение false
206     Записывает в turn.operations[1].enriched.startable значение false
```

<a id="sym-1651591"></a>

## boost::geometry::inconsistent_turns_exception::inconsistent_turns_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/inconsistent_turns_exception.hpp, строка 23 · function

```
boost::geometry::inconsistent_turns_exception::inconsistent_turns_exception()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1651592"></a>

## boost::geometry::inconsistent_turns_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/inconsistent_turns_exception.hpp, строка 25 · function

```
char const * boost::geometry::inconsistent_turns_exception::what() const
```

AST · строки 25–28

```
27 Возвращает "Boost.Geometry Inconsistent Turns exception"
```

<a id="sym-1651593"></a>

## boost::geometry::detail::intersection::intersection_segment_segment_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 77 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_segment_segment_point::apply(Segment1 const & segment1,Segment2 const & segment2,OutputIterator out,Strategy const & strategy)
```

AST · строки 77–103

```
82 Операция — using point_type = point_type_t<PointOut>;
83 Операция — using intersection_return_type = segment_intersection_points<point_type>;
84 Операция — using policy_type = policies::relate::segments_intersection_points < intersection_return_type >;
90 Объявляет — detail::segment_as_subrange<Segment1> sub_range1(segment1);
91 Объявляет — detail::segment_as_subrange<Segment2> sub_range2(segment2);
93 Объявляет — intersection_return_type is = strategy.relate().apply(sub_range1, sub_range2, policy_type());
96 Цикл — for (std::size_t i = 0; i < is.count; i++)
98   Объявляет — PointOut p;
99   Вызывает geometry::convert(is.intersections[i], p)
100   Записывает в *out++ значение p
102 Возвращает out
```

<a id="sym-1651594"></a>

## boost::geometry::detail::intersection::intersection_linestring_linestring_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 115 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_linestring_linestring_point::apply(Linestring1 const & linestring1,Linestring2 const & linestring2,OutputIterator out,Strategy const & strategy)
```

AST · строки 115–133

```
120 Операция — using turn_info = detail::overlay::turn_info<PointOut>;
121 Объявляет — std::deque<turn_info> turns;
123 Вызывает geometry::get_intersection_points(linestring1, linestring2, turns, strategy)
126 Перебор — for (auto const& turn : turns)
128   Объявляет — PointOut p;
129   Вызывает geometry::convert(turn.point, p)
130   Записывает в *out++ значение p
132 Возвращает out
```

<a id="sym-1651595"></a>

## boost::geometry::detail::intersection::intersection_of_linestring_with_areal::debug_follow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 150 · function

```
void boost::geometry::detail::intersection::intersection_of_linestring_with_areal::debug_follow(Turn const & turn,Operation op,int index)
```

AST · строки 150–162

```
153 Операция — std::cout << index << " at " << op.seg_id << " meth: " << method_char(turn.method) << " op: " << operation_char(op.operation) << " vis: " << visited_char(op.visited) << " of:  " << operation_char(turn.operations[0].operation) << operation_char(turn.operations[1].operation) << " " << geometry::wkt(turn.point) << std::endl
```

<a id="sym-1651596"></a>

## boost::geometry::detail::intersection::intersection_of_linestring_with_areal::debug_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 165 · function

```
void boost::geometry::detail::intersection::intersection_of_linestring_with_areal::debug_turn(Turn const & t,bool non_crossing)
```

AST · строки 165–175

```
167 Операция — std::cout << "checking turn @" << geometry::wkt(t.point) << "; " << method_char(t.method) << ":" << operation_char(t.operations[0].operation) << "/" << operation_char(t.operations[1].operation) << "; non-crossing? " << std::boolalpha << non_crossing << std::noboolalpha << std::endl
```

<a id="sym-1651597"></a>

## boost::geometry::detail::intersection::intersection_of_linestring_with_areal::simple_turns_analysis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 179 · function

```
bool boost::geometry::detail::intersection::intersection_of_linestring_with_areal::simple_turns_analysis(Linestring const & linestring,Areal const & areal,Strategy const & strategy,Turns const & turns,int & inside_value)
```

AST · строки 179–256

```
185 Объявляет — using namespace overlay;
187 Объявляет — bool found_continue = false;
188 Объявляет — bool found_intersection = false;
189 Объявляет — bool found_union = false;
190 Объявляет — bool found_front = false;
192 Перебор — for (auto const& turn : turns)
194   Объявляет — method_type const method = turn.method;
195   Объявляет — operation_type const op = turn.operations[0].operation;
197   Если (method == method_crosses)
199     Возвращает false
201   Иначе
201     Если (op == operation_intersection)
203       Записывает в found_intersection значение true
205     Иначе
205       Если (op == operation_union)
207         Записывает в found_union значение true
209       Иначе
209         Если (op == operation_continue)
211           Записывает в found_continue значение true
214   Если ((found_intersection || found_continue) && found_union)
216     Возвращает false
219   Если (turn.operations[0].position == position_front)
221     Записывает в found_front значение true
225 Если (found_front)
227   Если (found_intersection)
229     Записывает в inside_value значение 1
231   Иначе
231     Если (found_union)
233       Записывает в inside_value значение -1
235     Иначе
237       Записывает в inside_value значение 0
239   Возвращает true
246 Записывает в inside_value значение range_in_geometry(linestring, areal, strategy)
248 Если ( (found_intersection && inside_value == -1) // going in from outside || (found_continue && inside_value == -1) // going on boundary from outside || (found_union && inside_value == 1) )
252   Возвращает false
255 Возвращает true
```

<a id="sym-1651598"></a>

## boost::geometry::detail::intersection::intersection_of_linestring_with_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 263 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_of_linestring_with_areal::apply(LineString const & linestring,Areal const & areal,OutputIterator out,Strategy const & strategy)
```

AST · строки 263–360

```
267 Если (boost::size(linestring) == 0)
269   Возвращает out
272 Операция — using follower = detail::overlay::follow < GeometryOut, LineString, Areal, OverlayType, false, // do not remove spikes for linear geometries FollowIsolatedPoints >;
282 Операция — using linear = typename geometry::detail::output_geometry_access < GeometryOut, linestring_tag, linestring_tag >;
287 Операция — using point_type = point_type_t<typename linear::type>;
289 Операция — using ratio_type = geometry::segment_ratio < coordinate_type_t<point_type> >;
294 Операция — using turn_info = detail::overlay::turn_info < point_type, ratio_type, detail::overlay::turn_operation_linear < point_type, ratio_type > >;
305 Объявляет — std::deque<turn_info> turns;
307 Объявляет — detail::get_turns::no_interrupt_policy policy;
309 Операция — using turn_policy = detail::overlay::get_turn_info_linear_areal < detail::overlay::assign_null_policy >;
314 Вызывает dispatch::get_turns < geometry::tag_t<LineString>, geometry::tag_t<Areal>, LineString, Areal, false, (OverlayType == overlay_intersection ? ReverseAreal : !ReverseAreal), turn_policy >::apply(0, linestring, 1, areal, strategy, turns, policy)
327 Объявляет — int inside_value = 0;
328 Если (simple_turns_analysis(linestring, areal, strategy, turns, inside_value))
336   Если (follower::included(inside_value))
338     Объявляет — typename linear::type copy;
339     Вызывает geometry::convert(linestring, copy)
340     Записывает в *linear::get(out)++ значение copy
343   Возвращает out
346 Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_FOLLOW)
347   Перебор — for (auto const& item : util::enumerate(turns))
349     Объявляет — auto const& turn = item.value;
350     Вызывает debug_follow(turn, turn.operations[0], item.index)
354 Возвращает follower::apply ( linestring, areal, geometry::detail::overlay::operation_intersection, turns, out, strategy )
```

<a id="sym-1651599"></a>

## boost::geometry::detail::intersection::intersection_output_turn_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 365 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_output_turn_points(Turns const & turns,OutputIterator out)
```

AST · строки 365–374

```
368 Перебор — for (auto const& turn : turns)
370   Записывает в *out++ значение turn.point
373 Возвращает out
```

<a id="sym-1651600"></a>

## boost::geometry::detail::intersection::intersection_areal_areal_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 385 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_areal_areal_point::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 385–405

```
390 Операция — using turn_info = detail::overlay::turn_info < PointOut, typename segment_ratio_type<PointOut>::type >;
395 Объявляет — std::vector<turn_info> turns;
397 Объявляет — detail::get_turns::no_interrupt_policy policy;
399 Вызывает geometry::get_turns < false, false, detail::overlay::assign_null_policy >(geometry1, geometry2, strategy, turns, policy)
404 Возвращает intersection_output_turn_points(turns, out)
```

<a id="sym-1651601"></a>

## boost::geometry::detail::intersection::intersection_linear_areal_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 417 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_linear_areal_point::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 417–458

```
422 Операция — using ratio_type = geometry::segment_ratio<geometry::coordinate_type_t<PointOut>>;
424 Операция — using turn_info = detail::overlay::turn_info < PointOut, ratio_type, detail::overlay::turn_operation_linear < PointOut, ratio_type > >;
435 Операция — using turn_policy = detail::overlay::get_turn_info_linear_areal < detail::overlay::assign_null_policy >;
440 Объявляет — std::vector<turn_info> turns;
442 Объявляет — detail::get_turns::no_interrupt_policy interrupt_policy;
444 Вызывает dispatch::get_turns < geometry::tag_t<Geometry1>, geometry::tag_t<Geometry2>, Geometry1, Geometry2, false, false, turn_policy >::apply(0, geometry1, 1, geometry2, strategy, turns, interrupt_policy)
457 Возвращает intersection_output_turn_points(turns, out)
```

<a id="sym-1651602"></a>

## boost::geometry::detail::intersection::intersection_areal_linear_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 470 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_areal_linear_point::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 470–479

```
475 Возвращает intersection_linear_areal_point < PointOut >::apply(geometry2, geometry1, out, strategy)
```

<a id="sym-1651603"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 626 · function

```
OutputIterator boost::geometry::dispatch::intersection_insert::apply(Linestring const & linestring,Box const & box,OutputIterator out,Strategy const &)
```

AST · строки 626–633

```
630 Объявляет — strategy::intersection::liang_barsky<Box, point_type_t<GeometryOut>> lb_strategy;
631 Возвращает detail::intersection::clip_range_with_box <GeometryOut>(box, linestring, out, lb_strategy)
```

<a id="sym-1651604"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 704 · function

```
OutputIterator boost::geometry::dispatch::intersection_insert::apply(Segment const & segment,Box const & box,OutputIterator out,Strategy const &)
```

AST · строки 704–713

```
708 Объявляет — geometry::segment_view<Segment> range(segment);
710 Объявляет — strategy::intersection::liang_barsky<Box, point_type_t<GeometryOut>> lb_strategy;
711 Возвращает detail::intersection::clip_range_with_box <GeometryOut>(box, range, out, lb_strategy)
```

<a id="sym-1651605"></a>

## boost::geometry::dispatch::intersection_insert_reversed::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 794 · function

```
OutputIterator boost::geometry::dispatch::intersection_insert_reversed::apply(Geometry1 const & g1,Geometry2 const & g2,OutputIterator out,Strategy const & strategy)
```

AST · строки 794–805

```
799 Возвращает intersection_insert < Geometry2, Geometry1, GeometryOut, OverlayType, Reverse2, Reverse1 >::apply(g2, g1, out, strategy)
```

<a id="sym-1651606"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 831 · function

```
OutputIterator boost::geometry::dispatch::intersection_insert::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator oit,Strategy const & strategy)
```

AST · строки 831–846

```
836 Объявляет — detail::boundary_view<Geometry1 const> view1(geometry1);
837 Объявляет — detail::boundary_view<Geometry2 const> view2(geometry2);
839 Возвращает detail::overlay::linear_linear_linestring < detail::boundary_view<Geometry1 const>, detail::boundary_view<Geometry2 const>, LinestringOut, overlay_intersection >::apply(view1, view2, oit, strategy)
```

<a id="sym-1651607"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 902 · function

```
OutputIterators boost::geometry::dispatch::intersection_insert::apply(Linear1 const & linear1,Linear2 const & linear2,OutputIterators oit,Strategy const & strategy)
```

AST · строки 902–911

```
907 Возвращает detail::overlay::linear_linear_linestring < Linear1, Linear2, TupledOut, OverlayType >::apply(linear1, linear2, oit, strategy)
```

<a id="sym-1651608"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1015 · function

```
OutputIterators boost::geometry::dispatch::intersection_insert::apply(PointLike1 const & pointlike1,PointLike2 const & pointlike2,OutputIterators oits,Strategy const & strategy)
```

AST · строки 1015–1040

```
1020 Операция — namespace bgt = boost::geometry::tuples;
1022 Объявляет — static const bool out_point_index = bgt::find_index_if < TupledOut, geometry::detail::is_tag_same_as_pred<point_tag>::template pred >::value;
1027 Записывает в bgt::get<out_point_index>(oits) значение intersection_insert < PointLike1, PointLike2, typename bgt::element < out_point_index, TupledOut >::type, OverlayType >::apply(pointlike1, pointlike2, bgt::get<out_point_index>(oits), strategy)
1039 Возвращает oits
```

<a id="sym-1651609"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1104 · function

```
OutputIterator boost::geometry::dispatch::intersection_insert::apply(Linestring const & linestring,MultiPoint const & multipoint,OutputIterator out,Strategy const & strategy)
```

AST · строки 1104–1114

```
1109 Возвращает detail_dispatch::overlay::pointlike_linear_point < MultiPoint, Linestring, PointOut, overlay_intersection, multi_point_tag, linear_tag >::apply(multipoint, linestring, out, strategy)
```

<a id="sym-1651610"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1159 · function

```
OutputIterators boost::geometry::dispatch::intersection_insert::apply(Linestring const & linestring,MultiPoint const & multipoint,OutputIterators out,Strategy const & strategy)
```

AST · строки 1159–1168

```
1164 Возвращает intersection_insert < MultiPoint, Linestring, TupledOut, overlay_intersection >::apply(multipoint, linestring, out, strategy)
```

<a id="sym-1651611"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1230 · function

```
OutputIterator boost::geometry::dispatch::intersection_insert::apply(Areal const & areal,MultiPoint const & multipoint,OutputIterator out,Strategy const & strategy)
```

AST · строки 1230–1240

```
1235 Возвращает detail_dispatch::overlay::pointlike_areal_point < MultiPoint, Areal, PointOut, overlay_intersection, multi_point_tag, ArealTag >::apply(multipoint, areal, out, strategy)
```

<a id="sym-1651612"></a>

## boost::geometry::dispatch::intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1286 · function

```
OutputIterators boost::geometry::dispatch::intersection_insert::apply(Areal const & areal,MultiPoint const & multipoint,OutputIterators out,Strategy const & strategy)
```

AST · строки 1286–1295

```
1291 Возвращает intersection_insert < MultiPoint, Areal, TupledOut, overlay_intersection >::apply(multipoint, areal, out, strategy)
```

<a id="sym-1651613"></a>

## boost::geometry::detail::intersection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1366 · function

```
OutputIterator boost::geometry::detail::intersection::insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 1366–1391

```
1371 Возвращает std::conditional_t < geometry::reverse_dispatch<Geometry1, Geometry2>::type::value, geometry::dispatch::intersection_insert_reversed < Geometry1, Geometry2, GeometryOut, OverlayType, overlay::do_reverse<geometry::point_order<Geometry1>::value>::value, overlay::do_reverse<geometry::point_order<Geometry2>::value, ReverseSecond>::value >, geometry::dispatch::intersection_insert < Geometry1, Geometry2, GeometryOut, OverlayType, geometry::detail::overlay::do_reverse<geometry::point_order<Geometry1>::value>::value, geometry::detail::overlay::do_reverse<geometry::point_order<Geometry2>::value, ReverseSecond>::value > >::apply(geometry1, geometry2, out, strategy)
```

<a id="sym-1651614"></a>

## boost::geometry::detail::intersection::intersection_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1421 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 1421–1433

```
1426 Вызывает concepts::check<Geometry1 const>()
1427 Вызывает concepts::check<Geometry2 const>()
1429 Возвращает detail::intersection::insert < GeometryOut, false, overlay_intersection >(geometry1, geometry2, out, strategy)
```

<a id="sym-1651615"></a>

## boost::geometry::detail::intersection::intersection_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/intersection_insert.hpp, строка 1459 · function

```
OutputIterator boost::geometry::detail::intersection::intersection_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out)
```

AST · строки 1459–1473

```
1463 Вызывает concepts::check<Geometry1 const>()
1464 Вызывает concepts::check<Geometry2 const>()
1466 Операция — using strategy_type = typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type;
1471 Возвращает intersection_insert<GeometryOut>(geometry1, geometry2, out, strategy_type())
```

<a id="sym-1651616"></a>

## boost::geometry::detail::overlay::is_self_turn_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/is_self_turn.hpp, строка 27 · function

```
bool boost::geometry::detail::overlay::is_self_turn_check::apply(Turn const & turn)
```

Возвращает результат turn.is_self без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает turn.is_self()
```

<a id="sym-1651617"></a>

## boost::geometry::detail::overlay::is_self_turn_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/is_self_turn.hpp, строка 37 · function

```
bool boost::geometry::detail::overlay::is_self_turn_check::apply(Turn const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-1651618"></a>

## boost::geometry::detail::overlay::is_self_turn_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/is_self_turn.hpp, строка 47 · function

```
bool boost::geometry::detail::overlay::is_self_turn_check::apply(Turn const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1651619"></a>

## boost::geometry::detail::overlay::is_self_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/is_self_turn.hpp, строка 54 · function

```
bool boost::geometry::detail::overlay::is_self_turn(Turn const & turn)
```

AST · строки 54–57

```
56 Возвращает is_self_turn_check<OverlayType>::apply(turn)
```

<a id="sym-1651620"></a>

## boost::geometry::detail::overlay::indexed_turn_operation::indexed_turn_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/less_by_segment_ratio.hpp, строка 50 · function

```
boost::geometry::detail::overlay::indexed_turn_operation::indexed_turn_operation(std::size_t ti,std::size_t oi,TurnOperation const & sub,segment_identifier const & oid)
```

AST · строки 50–57

```
53 Инициализирует — : turn_index(ti) , operation_index(oi) , other_seg_id(&oid) , subject(boost::addressof(sub))
57 Пустое тело функции.
```

<a id="sym-1651621"></a>

## boost::geometry::detail::overlay::less_by_segment_ratio::less_by_segment_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/less_by_segment_ratio.hpp, строка 71 · function

```
boost::geometry::detail::overlay::less_by_segment_ratio::less_by_segment_ratio(Turns const & turns,Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 71–80

```
75 Инициализирует — : m_turns(turns) , m_geometry1(geometry1) , m_geometry2(geometry2) , m_strategy(strategy)
79 Пустое тело функции.
```

<a id="sym-1651622"></a>

## boost::geometry::detail::overlay::less_by_segment_ratio::default_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/less_by_segment_ratio.hpp, строка 91 · function

```
bool boost::geometry::detail::overlay::less_by_segment_ratio::default_order(Indexed const & left,Indexed const & right) const
```

Результат определяет оператор < для левого операнда left.turn_index и правого операнда right.turn_index.

AST · строки 91–95

```
94 Возвращает left.turn_index < right.turn_index
```

<a id="sym-1651623"></a>

## boost::geometry::detail::overlay::less_by_segment_ratio::consider_relative_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/less_by_segment_ratio.hpp, строка 97 · function

```
bool boost::geometry::detail::overlay::less_by_segment_ratio::consider_relative_order(Indexed const & left,Indexed const & right) const
```

AST · строки 97–133

```
100 Объявляет — point_type pi, pj, ri, rj, si, sj;
102 Вызывает geometry::copy_segment_points<Reverse1, Reverse2>(m_geometry1, m_geometry2, left.subject->seg_id, pi, pj)
105 Вызывает geometry::copy_segment_points<Reverse1, Reverse2>(m_geometry1, m_geometry2, *left.other_seg_id, ri, rj)
108 Вызывает geometry::copy_segment_points<Reverse1, Reverse2>(m_geometry1, m_geometry2, *right.other_seg_id, si, sj)
112 Объявляет — auto side_strategy = m_strategy.side();
113 Объявляет — int const side_rj_p = side_strategy.apply(pi, pj, rj);
114 Объявляет — int const side_sj_p = side_strategy.apply(pi, pj, sj);
117 Если (side_rj_p != side_sj_p)
119   Возвращает side_rj_p < side_sj_p
122 Объявляет — int const side_sj_r = side_strategy.apply(ri, rj, sj);
123 Объявляет — int const side_rj_s = side_strategy.apply(si, sj, rj);
127 Если (side_rj_s != side_sj_r)
129   Возвращает side_rj_s < side_sj_r
132 Возвращает default_order(left, right)
```

<a id="sym-1651624"></a>

## boost::geometry::detail::overlay::less_by_segment_ratio::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/less_by_segment_ratio.hpp, строка 140 · function

```
bool boost::geometry::detail::overlay::less_by_segment_ratio::operator ()(Indexed const & left,Indexed const & right) const
```

AST · строки 140–188

```
142 Если (! (left.subject->seg_id == right.subject->seg_id))
144   Возвращает left.subject->seg_id < right.subject->seg_id
149 Если (! (left.subject->fraction == right.subject->fraction))
151   Возвращает left.subject->fraction < right.subject->fraction
154 Объявляет — auto const& left_turn = m_turns[left.turn_index];
155 Объявляет — auto const& right_turn = m_turns[right.turn_index];
159 Если (left_turn.method == method_crosses && right_turn.method == method_crosses)
162   Возвращает consider_relative_order(left, right)
165 Объявляет — bool const left_both_xx = left_turn.both(operation_blocked);
166 Объявляет — bool const right_both_xx = right_turn.both(operation_blocked);
167 Если (left_both_xx && ! right_both_xx)
169   Возвращает true
171 Если (! left_both_xx && right_both_xx)
173   Возвращает false
176 Объявляет — bool const left_both_uu = left_turn.both(operation_union);
177 Объявляет — bool const right_both_uu = right_turn.both(operation_union);
178 Если (left_both_uu && ! right_both_uu)
180   Возвращает true
182 Если (! left_both_uu && right_both_uu)
184   Возвращает false
187 Возвращает default_order(left, right)
```

<a id="sym-1651625"></a>

## boost::geometry::detail::overlay::linear_linear_no_intersections::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 62 · function

```
OutputIterator boost::geometry::detail::overlay::linear_linear_no_intersections::apply(LineString const & linestring,OutputIterator oit)
```

AST · строки 62–69

```
65 Объявляет — LineStringOut ls_out;
66 Вызывает geometry::convert(linestring, ls_out)
67 Записывает в *oit++ значение ls_out
68 Возвращает oit
```

<a id="sym-1651626"></a>

## boost::geometry::detail::overlay::linear_linear_no_intersections::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 83 · function

```
OutputIterator boost::geometry::detail::overlay::linear_linear_no_intersections::apply(MultiLineString const & multilinestring,OutputIterator oit)
```

AST · строки 83–93

```
86 Цикл — for (auto it = boost::begin(multilinestring); it != boost::end(multilinestring); ++it)
88   Объявляет — LineStringOut ls_out;
89   Вызывает geometry::convert(*it, ls_out)
90   Записывает в *oit++ значение ls_out
92 Возвращает oit
```

<a id="sym-1651627"></a>

## boost::geometry::detail::overlay::linear_linear_no_intersections::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 104 · function

```
OutputIterator boost::geometry::detail::overlay::linear_linear_no_intersections::apply(Geometry const &,OutputIterator oit)
```

AST · строки 104–108

```
107 Возвращает oit
```

<a id="sym-1651628"></a>

## boost::geometry::detail::overlay::linear_linear_linestring::compute_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 151 · function

```
void boost::geometry::detail::overlay::linear_linear_linestring::compute_turns(Turns & turns,LinearGeometry1 const & linear1,LinearGeometry2 const & linear2,Strategy const & strategy)
```

AST · строки 151–171

```
156 Вызывает turns.clear()
158 Объявляет — detail::get_turns::no_interrupt_policy interrupt_policy;
160 Вызывает geometry::detail::relate::turns::get_turns < LinearGeometry1, LinearGeometry2, detail::get_turns::get_turn_info_type < LinearGeometry1, LinearGeometry2, assign_policy > >::apply(turns, linear1, linear2, interrupt_policy, strategy)
```

<a id="sym-1651629"></a>

## boost::geometry::detail::overlay::linear_linear_linestring::sort_and_follow_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 185 · function

```
OutputIterator boost::geometry::detail::overlay::linear_linear_linestring::sort_and_follow_turns(Turns & turns,LinearGeometry1 const & linear1,LinearGeometry2 const & linear2,OutputIterator oit,Strategy const & strategy)
```

AST · строки 185–218

```
192 Вызывает turns::filter_continue_turns < Turns, EnableFilterContinueTurns && OverlayType != overlay_intersection >::apply(turns)
199 Вызывает std::sort(boost::begin(turns), boost::end(turns), detail::turns::less_seg_fraction_other_op<>())
203 Вызывает turns::remove_duplicate_turns < Turns, EnableRemoveDuplicateTurns >::apply(turns, strategy)
208 Возвращает detail::overlay::following::linear::follow < LinestringOut, LinearGeometry1, LinearGeometry2, OverlayTypeForFollow, FollowIsolatedPoints, !EnableFilterContinueTurns || OverlayType == overlay_intersection >::apply(linear1, linear2, boost::begin(turns), boost::end(turns), oit, strategy)
```

<a id="sym-1651630"></a>

## boost::geometry::detail::overlay::linear_linear_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 225 · function

```
OutputIterator boost::geometry::detail::overlay::linear_linear_linestring::apply(Linear1 const & linear1,Linear2 const & linear2,OutputIterator oit,Strategy const & strategy)
```

AST · строки 225–265

```
230 Операция — using turn_info = typename detail::relate::turns::get_turns < Linear1, Linear2, detail::get_turns::get_turn_info_type < Linear1, Linear2, assign_policy > >::template turn_info_type<Strategy>::type;
242 Операция — using turns_container = std::vector<turn_info>;
244 Объявляет — turns_container turns;
245 Вызывает compute_turns(turns, linear1, linear2, strategy)
247 Если ( turns.empty() )
250   Возвращает linear_linear_no_intersections < LinestringOut, OverlayType, Linear1, tag_t<Linear1> >::apply(linear1, oit)
259 Возвращает sort_and_follow_turns < OverlayType, EnableFollowIsolatedPoints && OverlayType == overlay_intersection >(turns, linear1, linear2, oit, strategy)
```

<a id="sym-1651631"></a>

## boost::geometry::detail::overlay::linear_linear_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/linear_linear.hpp, строка 292 · function

```
OutputIterator boost::geometry::detail::overlay::linear_linear_linestring::apply(Linear1 const & linear1,Linear2 const & linear2,OutputIterator oit,Strategy const & strategy)
```

AST · строки 292–311

```
297 Записывает в oit значение linear_linear_no_intersections < LinestringOut, overlay_difference, Linear1, tag_t<Linear1> >::apply(linear1, oit)
305 Возвращает linear_linear_linestring < Linear2, Linear1, LinestringOut, overlay_difference, EnableFilterContinueTurns, EnableRemoveDuplicateTurns, EnableDegenerateTurns, EnableFollowIsolatedPoints >::apply(linear2, linear1, oit, strategy)
```

<a id="sym-1651632"></a>

## boost::geometry::detail::overlay::needs_self_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/needs_self_turns.hpp, строка 43 · function

```
bool boost::geometry::detail::overlay::needs_self_turns::apply(Geometry const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-1651633"></a>

## boost::geometry::detail::overlay::needs_self_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/needs_self_turns.hpp, строка 52 · function

```
bool boost::geometry::detail::overlay::needs_self_turns::apply(Geometry const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1651634"></a>

## boost::geometry::detail::overlay::needs_self_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/needs_self_turns.hpp, строка 61 · function

```
bool boost::geometry::detail::overlay::needs_self_turns::apply(Geometry const & polygon)
```

AST · строки 61–64

```
63 Возвращает geometry::num_interior_rings(polygon) > 0
```

<a id="sym-1651635"></a>

## boost::geometry::detail::overlay::needs_self_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/needs_self_turns.hpp, строка 70 · function

```
bool boost::geometry::detail::overlay::needs_self_turns::apply(Geometry const & multi)
```

AST · строки 70–77

```
72 Операция — using polygon_type = typename boost::range_value<Geometry>::type;
73 Объявляет — std::size_t const n = boost::size(multi);
74 Возвращает n > 1 || (n == 1 && needs_self_turns<polygon_type> ::apply(*boost::begin(multi)))
```

<a id="sym-1651636"></a>

## boost::geometry::detail::overlay::overlay_null_visitor::visit_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 64 · function

```
void boost::geometry::detail::overlay::overlay_null_visitor::visit_turns(int,Turns const &)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1651637"></a>

## boost::geometry::detail::overlay::overlay_null_visitor::visit_clusters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 67 · function

```
void boost::geometry::detail::overlay::overlay_null_visitor::visit_clusters(Clusters const &,Turns const &)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1651638"></a>

## boost::geometry::detail::overlay::overlay_null_visitor::visit_traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 70 · function

```
void boost::geometry::detail::overlay::overlay_null_visitor::visit_traverse(Turns const &,Turn const &,Operation const &,char const *)
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-1651639"></a>

## boost::geometry::detail::overlay::overlay_null_visitor::visit_traverse_reject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 74 · function

```
void boost::geometry::detail::overlay::overlay_null_visitor::visit_traverse_reject(Turns const &,Turn const &,Operation const &,traverse_error_type)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-1651640"></a>

## boost::geometry::detail::overlay::overlay_null_visitor::visit_generated_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 78 · function

```
void boost::geometry::detail::overlay::overlay_null_visitor::visit_generated_rings(Rings const &)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1651641"></a>

## boost::geometry::detail::overlay::get_ring_turn_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 89 · function

```
void boost::geometry::detail::overlay::get_ring_turn_info(TurnInfoMap & turn_info_map,Turns const & turns,Clusters const & clusters)
```

AST · строки 89–165

```
91 Объявляет — static const operation_type target_operation = operation_from_overlay<OverlayType>::value;
93 Объявляет — static const operation_type opposite_operation = target_operation == operation_union ? operation_intersection : operation_union;
97 Объявляет — static const bool is_union = target_operation == operation_union;
99 Перебор — for (auto const& turn : turns)
101   Объявляет — bool cluster_checked = false;
102   Объявляет — bool has_blocked = false;
104   Если (turn.discarded && (turn.method == method_start || is_self_turn<OverlayType>(turn)))
107     Переходит к следующей итерации — continue;
110   Цикл — for (int i = 0; i < 2; i++)
112     Объявляет — auto const& op = turn.operations[i];
113     Объявляет — auto const& other_op = turn.operations[1 - i];
114     Объявляет — ring_identifier const ring_id = ring_id_by_seg_id(op.seg_id);
122     Объявляет — bool const can_block = is_union || ! (op.visited.finalized() || other_op.visited.finalized());
126     Если (! is_self_turn<OverlayType>(turn) && can_block)
128       Записывает в turn_info_map[ring_id].has_blocked_turn значение true
129       Переходит к следующей итерации — continue;
132     Если (is_union && turn.any_blocked())
134       Записывает в turn_info_map[ring_id].has_blocked_turn значение true
136     Если (turn_info_map[ring_id].has_traversed_turn || turn_info_map[ring_id].has_blocked_turn)
139       Переходит к следующей итерации — continue;
143     Если (! cluster_checked && turn.is_clustered())
145       Вызывает check_colocation(has_blocked, turn.cluster_id, turns, clusters)
146       Записывает в cluster_checked значение true
154     Если (has_blocked || (op.operation == opposite_operation && can_block && ! turn.has_colocated_both && ! (turn.both(opposite_operation) && is_self_turn<OverlayType>(turn))))
161       Записывает в turn_info_map[ring_id].has_blocked_turn значение true
```

<a id="sym-1651642"></a>

## boost::geometry::detail::overlay::return_if_one_input_is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 173 · function

```
OutputIterator boost::geometry::detail::overlay::return_if_one_input_is_empty(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 173–213

```
177 Операция — using ring_type = geometry::ring_type_t<GeometryOut>;
178 Операция — using ring_container_type = std::deque<ring_type>;
180 Операция — using properties = ring_properties < geometry::point_type_t<ring_type>, typename geometry::area_result<ring_type, Strategy>::type >;
187 Ветка препроцессора — #if defined(_MSC_VER)
188   Операция — #pragma warning(push)
189   Операция — #pragma warning(disable : 4127)
195 Если (OverlayType == overlay_intersection || (OverlayType == overlay_difference && geometry::is_empty(geometry1)))
198   Возвращает out
201 Ветка препроцессора — #if defined(_MSC_VER)
202   Операция — #pragma warning(pop)
206 Объявляет — std::map<ring_identifier, ring_turn_info> empty;
207 Объявляет — std::map<ring_identifier, properties> all_of_one_of_them;
209 Вызывает select_rings<OverlayType>(geometry1, geometry2, empty, all_of_one_of_them, strategy)
210 Объявляет — ring_container_type rings;
211 Вызывает assign_parents<OverlayType>(geometry1, geometry2, rings, all_of_one_of_them, strategy)
212 Возвращает add_rings<GeometryOut>(all_of_one_of_them, geometry1, geometry2, rings, out, strategy)
```

<a id="sym-1651643"></a>

## boost::geometry::detail::overlay::overlay::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 226 · function

```
OutputIterator boost::geometry::detail::overlay::overlay::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy,Visitor & visitor)
```

AST с фрагментами · строки 226–385

```
232 Объявляет — bool const is_empty1 = geometry::is_empty(geometry1);
233 Объявляет — bool const is_empty2 = geometry::is_empty(geometry2);
235 Если (is_empty1 && is_empty2)
237   Возвращает out
240 Если (is_empty1 || is_empty2)
242   Возвращает return_if_one_input_is_empty < GeometryOut, OverlayType, ReverseOut >(geometry1, geometry2, out, strategy)
248 Операция — using point_type = geometry::point_type_t<GeometryOut>;
249 Операция — using turn_info = detail::overlay::traversal_turn_info < point_type, typename segment_ratio_type<point_type>::type >;
254 Операция — using turn_container_type = std::deque<turn_info>;
256 Операция — using ring_type = geometry::ring_type_t<GeometryOut>;
257 Операция — using ring_container_type = std::deque<ring_type>;
260 Операция — using cluster_type = std::map < signed_size_type, cluster_info >;
266 Объявляет — constexpr operation_type target_operation = operation_from_overlay<OverlayType>::value;
268 Объявляет — turn_container_type turns;
270 Объявляет — detail::get_turns::no_interrupt_policy policy;
271 Вызывает geometry::get_turns < Reverse1, Reverse2, assign_policy_only_start_turns >(geometry1, geometry2, strategy, turns, policy)
277 Вызывает visitor.visit_turns(1, turns)
279 Ветка препроцессора — #if ! defined(BOOST_GEOMETRY_NO_SELF_TURNS)
280   Если (! turns.empty() || OverlayType == overlay_dissolve)
284     Если (needs_self_turns<Geometry1>::apply(geometry1))
286       Вызывает self_get_turn_points::self_turns<Reverse1, assign_policy_only_start_turns>(geometry1, strategy, turns, policy, 0)
289     Если (needs_self_turns<Geometry2>::apply(geometry2))
291       Вызывает self_get_turn_points::self_turns<Reverse2, assign_policy_only_start_turns>(geometry2, strategy, turns, policy, 1)
297 Объявляет — cluster_type clusters;
298 Объявляет — std::map<ring_identifier, ring_turn_info> turn_info_per_ring;
301 Вызывает detail::overlay::handle_colocations < Reverse1, Reverse2, OverlayType, Geometry1, Geometry2 >(turns, clusters)
308 Вызывает detail::overlay::gather_cluster_properties < Reverse1, Reverse2, OverlayType >(clusters, turns, target_operation, geometry1, geometry2, strategy)
315 Вызывает geometry::enrich_intersection_points<Reverse1, Reverse2, OverlayType>( turns, clusters, geometry1, geometry2, strategy)
318 Вызывает visitor.visit_turns(2, turns)
320 Вызывает visitor.visit_clusters(clusters, turns)
325 Объявляет — ring_container_type rings;
326 Вызывает traverse<Reverse1, Reverse2, Geometry1, Geometry2, OverlayType>::apply ( geometry1, geometry2, strategy, turns, rings, turn_info_per_ring, clusters, visitor )
335 Вызывает visitor.visit_turns(3, turns)
337 Вызывает get_ring_turn_info<OverlayType>(turn_info_per_ring, turns, clusters)
339 Операция — using properties = ring_properties < point_type, typename geometry::area_result<ring_type, Strategy>::type >;
346 Объявляет — std::map<ring_identifier, properties> selected_ring_properties;
347 Вызывает select_rings<OverlayType>(geometry1, geometry2, turn_info_per_ring, selected_ring_properties, strategy)
352 Объявляет — ring_identifier id(2, 0, -1);
353 Перебор — for (auto const& ring : rings)
355   Записывает в selected_ring_properties[id] значение properties(ring, strategy)
356   Записывает в selected_ring_properties[id].reversed значение ReverseOut
357   Операция — id.multi_index++
361 Вызывает assign_parents<OverlayType>(geometry1, geometry2, rings, selected_ring_properties, strategy)
371 Возвращает add_rings<GeometryOut>(selected_ring_properties, geometry1, geometry2, rings, out, strategy, #if defined(BOOST_GEOMETRY_UNION_THROW_INVALID_OUTPUT_EXCEPTION)
374 Операция — OverlayType == overlay_union ? add_rings_throw_if_reversed : add_rings_ignore_unordered #elif defined(BOOST_GEOMETRY_UNION_RETURN_INVALID) OverlayType == overlay_union ? add_rings_add_unordered : add_rings_ignore_unordered
```

<a id="sym-1651644"></a>

## boost::geometry::detail::overlay::overlay::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/overlay.hpp, строка 388 · function

```
OutputIterator boost::geometry::detail::overlay::overlay::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 388–395

```
393 Объявляет — overlay_null_visitor visitor;
394 Возвращает apply(geometry1, geometry2, out, strategy, visitor)
```

<a id="sym-1651645"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_point::expand_box_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 69 · function

```
boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_point::expand_box_point(Strategy const & strategy)
```

AST · строки 69–71

```
70 Инициализирует — : m_strategy(strategy)
71 Пустое тело функции.
```

<a id="sym-1651646"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 74 · function

```
void boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_point::apply(Box & total,Point const & point) const
```

Передаёт управление geometry::expand с аргументами total, point, m_strategy. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает geometry::expand(total, point, m_strategy)
```

<a id="sym-1651647"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_boxpair::expand_box_boxpair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 85 · function

```
boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_boxpair::expand_box_boxpair(Strategy const & strategy)
```

AST · строки 85–87

```
86 Инициализирует — : m_strategy(strategy)
87 Пустое тело функции.
```

<a id="sym-1651648"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_boxpair::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 90 · function

```
void boost::geometry::detail::overlay::multipoint_multipolygon_point::expand_box_boxpair::apply(Box1 & total,std::pair<Box2,SizeT> const & box_pair) const
```

Передаёт управление geometry::expand с аргументами total, box_pair.first, m_strategy. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает geometry::expand(total, box_pair.first, m_strategy)
```

<a id="sym-1651649"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_point::overlaps_box_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 101 · function

```
boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_point::overlaps_box_point(Strategy const & strategy)
```

AST · строки 101–103

```
102 Инициализирует — : m_strategy(strategy)
103 Пустое тело функции.
```

<a id="sym-1651650"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 106 · function

```
bool boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_point::apply(Box const & box,Point const & point) const
```

AST · строки 106–109

```
108 Возвращает ! geometry::disjoint(point, box, m_strategy)
```

<a id="sym-1651651"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_boxpair::overlaps_box_boxpair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 117 · function

```
boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_boxpair::overlaps_box_boxpair(Strategy const & strategy)
```

AST · строки 117–119

```
118 Инициализирует — : m_strategy(strategy)
119 Пустое тело функции.
```

<a id="sym-1651652"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_boxpair::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 122 · function

```
bool boost::geometry::detail::overlay::multipoint_multipolygon_point::overlaps_box_boxpair::apply(Box1 const & box,std::pair<Box2,SizeT> const & box_pair) const
```

AST · строки 122–125

```
124 Возвращает ! geometry::disjoint(box, box_pair.first, m_strategy)
```

<a id="sym-1651653"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::item_visitor_type::item_visitor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 134 · function

```
boost::geometry::detail::overlay::multipoint_multipolygon_point::item_visitor_type::item_visitor_type(MultiPolygon const & multipolygon,OutputIterator & oit,Strategy const & strategy)
```

AST · строки 134–140

```
137 Инициализирует — : m_multipolygon(multipolygon) , m_oit(oit) , m_strategy(strategy)
140 Пустое тело функции.
```

<a id="sym-1651654"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::item_visitor_type::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 143 · function

```
bool boost::geometry::detail::overlay::multipoint_multipolygon_point::item_visitor_type::apply(Point const & item1,std::pair<Box,SizeT> const & item2)
```

AST · строки 143–156

```
145 Вызывает action_selector_pl < PointOut, overlay_intersection >::apply(item1, Policy::apply(item1, range::at(m_multipolygon, item2.second), m_strategy), m_oit)
155 Возвращает true
```

<a id="sym-1651655"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::fill_box_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 165 · function

```
void boost::geometry::detail::overlay::multipoint_multipolygon_point::fill_box_pairs(Iterator first,Iterator last,std::vector<std::pair<Box,SizeT>> & box_pairs,Strategy const & strategy)
```

AST · строки 165–176

```
169 Объявляет — SizeT index = 0;
170 Цикл — for (; first != last; ++first, ++index)
172   Вызывает box_pairs.push_back( std::make_pair(geometry::return_envelope<Box>(*first, strategy), index))
```

<a id="sym-1651656"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::get_common_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 179 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_multipolygon_point::get_common_points(MultiPoint const & multipoint,MultiPolygon const & multipolygon,OutputIterator oit,Strategy const & strategy)
```

AST · строки 179–211

```
184 Объявляет — item_visitor_type<OutputIterator, Strategy> item_visitor(multipolygon, oit, strategy);
186 Операция — using point_type = geometry::model::point < geometry::coordinate_type_t<MultiPoint>, geometry::dimension<MultiPoint>::value, geometry::coordinate_system_t<MultiPoint> >;
192 Операция — using box_type = geometry::model::box<point_type>;
193 Операция — using box_pair = std::pair<box_type, std::size_t>;
194 Объявляет — std::vector<box_pair> box_pairs;
195 Вызывает box_pairs.reserve(boost::size(multipolygon))
197 Вызывает fill_box_pairs(boost::begin(multipolygon), boost::end(multipolygon), box_pairs, strategy)
201 Вызывает geometry::partition < box_type >::apply(multipoint, box_pairs, item_visitor, expand_box_point<Strategy>(strategy), overlaps_box_point<Strategy>(strategy), expand_box_boxpair<Strategy>(strategy), overlaps_box_boxpair<Strategy>(strategy))
210 Возвращает oit
```

<a id="sym-1651657"></a>

## boost::geometry::detail::overlay::multipoint_multipolygon_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_areal.hpp, строка 215 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_multipolygon_point::apply(MultiPoint const & multipoint,MultiPolygon const & multipolygon,OutputIterator oit,Strategy const & strategy)
```

AST · строки 215–236

```
220 Операция — using point_vector_type = std::vector < typename boost::range_value<MultiPoint>::type >;
225 Объявляет — point_vector_type common_points;
228 Вызывает get_common_points(multipoint, multipolygon, std::back_inserter(common_points), strategy)
232 Возвращает multipoint_multipoint_point < MultiPoint, point_vector_type, PointOut, OverlayType >::apply(multipoint, common_points, oit, strategy)
```

<a id="sym-1651658"></a>

## boost::geometry::detail::overlay::point_single_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 69 · function

```
OutputIterator boost::geometry::detail::overlay::point_single_point::apply(Point const & point,Geometry const & geometry,OutputIterator oit,Strategy const & strategy)
```

AST · строки 69–79

```
74 Вызывает action_selector_pl < PointOut, OverlayType >::apply(point, Policy::apply(point, geometry, strategy), oit)
78 Возвращает oit
```

<a id="sym-1651659"></a>

## boost::geometry::detail::overlay::multipoint_single_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 94 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_single_point::apply(MultiPoint const & multipoint,Geometry const & geometry,OutputIterator oit,Strategy const & strategy)
```

AST · строки 94–108

```
99 Цикл — for (auto it = boost::begin(multipoint); it != boost::end(multipoint); ++it)
101   Вызывает action_selector_pl < PointOut, OverlayType >::apply(*it, Policy::apply(*it, geometry, strategy), oit)
107 Возвращает oit
```

<a id="sym-1651660"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::expand_box_point::expand_box_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 128 · function

```
boost::geometry::detail::overlay::multipoint_linear_point::expand_box_point::expand_box_point(Strategy const & strategy)
```

AST · строки 128–130

```
129 Инициализирует — : m_strategy(strategy)
130 Пустое тело функции.
```

<a id="sym-1651661"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::expand_box_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 133 · function

```
void boost::geometry::detail::overlay::multipoint_linear_point::expand_box_point::apply(Box & total,Point const & point) const
```

Передаёт управление geometry::expand с аргументами total, point, m_strategy. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает geometry::expand(total, point, m_strategy)
```

<a id="sym-1651662"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::expand_box_segment::expand_box_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 144 · function

```
boost::geometry::detail::overlay::multipoint_linear_point::expand_box_segment::expand_box_segment(Strategy const & strategy)
```

AST · строки 144–146

```
145 Инициализирует — : m_strategy(strategy)
146 Пустое тело функции.
```

<a id="sym-1651663"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::expand_box_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 149 · function

```
void boost::geometry::detail::overlay::multipoint_linear_point::expand_box_segment::apply(Box & total,Segment const & segment) const
```

AST · строки 149–154

```
151 Вызывает geometry::expand(total, geometry::return_envelope<Box>(segment, m_strategy), m_strategy)
```

<a id="sym-1651664"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_point::overlaps_box_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 162 · function

```
boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_point::overlaps_box_point(Strategy const & strategy)
```

AST · строки 162–164

```
163 Инициализирует — : m_strategy(strategy)
164 Пустое тело функции.
```

<a id="sym-1651665"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 167 · function

```
bool boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_point::apply(Box const & box,Point const & point) const
```

AST · строки 167–170

```
169 Возвращает ! geometry::disjoint(point, box, m_strategy)
```

<a id="sym-1651666"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_segment::overlaps_box_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 178 · function

```
boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_segment::overlaps_box_segment(Strategy const & strategy)
```

AST · строки 178–180

```
179 Инициализирует — : m_strategy(strategy)
180 Пустое тело функции.
```

<a id="sym-1651667"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 183 · function

```
bool boost::geometry::detail::overlay::multipoint_linear_point::overlaps_box_segment::apply(Box const & box,Segment const & segment) const
```

AST · строки 183–186

```
185 Возвращает ! geometry::disjoint(segment, box, m_strategy)
```

<a id="sym-1651668"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::item_visitor_type::item_visitor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 195 · function

```
boost::geometry::detail::overlay::multipoint_linear_point::item_visitor_type::item_visitor_type(OutputIterator & oit,Strategy const & strategy)
```

AST · строки 195–198

```
196 Инициализирует — : m_oit(oit) , m_strategy(strategy)
198 Пустое тело функции.
```

<a id="sym-1651669"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::item_visitor_type::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 201 · function

```
bool boost::geometry::detail::overlay::multipoint_linear_point::item_visitor_type::apply(Item1 const & item1,Item2 const & item2)
```

AST · строки 201–209

```
203 Вызывает action_selector_pl < PointOut, overlay_intersection >::apply(item1, Policy::apply(item1, item2, m_strategy), m_oit)
208 Возвращает true
```

<a id="sym-1651670"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::segment_range::segment_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 223 · function

```
boost::geometry::detail::overlay::multipoint_linear_point::segment_range::segment_range(Linear const & linear)
```

AST · строки 223–225

```
224 Инициализирует — : m_linear(linear)
225 Пустое тело функции.
```

<a id="sym-1651671"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::segment_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 227 · function

```
const_iterator boost::geometry::detail::overlay::multipoint_linear_point::segment_range::begin() const
```

Возвращает результат geometry::segments_begin с аргументами m_linear. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает geometry::segments_begin(m_linear)
```

<a id="sym-1651672"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::segment_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 232 · function

```
const_iterator boost::geometry::detail::overlay::multipoint_linear_point::segment_range::end() const
```

Возвращает результат geometry::segments_end с аргументами m_linear. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает geometry::segments_end(m_linear)
```

<a id="sym-1651673"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::get_common_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 242 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_linear_point::get_common_points(MultiPoint const & multipoint,Linear const & linear,OutputIterator oit,Strategy const & strategy)
```

AST · строки 242–267

```
247 Объявляет — item_visitor_type<OutputIterator, Strategy> item_visitor(oit, strategy);
254 Вызывает geometry::partition < geometry::model::box < typename boost::range_value<MultiPoint>::type > >::apply(multipoint, segment_range(linear), item_visitor, expand_box_point<Strategy>(strategy), overlaps_box_point<Strategy>(strategy), expand_box_segment<Strategy>(strategy), overlaps_box_segment<Strategy>(strategy))
266 Возвращает oit
```

<a id="sym-1651674"></a>

## boost::geometry::detail::overlay::multipoint_linear_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_linear.hpp, строка 271 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_linear_point::apply(MultiPoint const & multipoint,Linear const & linear,OutputIterator oit,Strategy const & strategy)
```

AST · строки 271–292

```
276 Операция — using point_vector_type = std::vector < typename boost::range_value<MultiPoint>::type >;
281 Объявляет — point_vector_type common_points;
284 Вызывает get_common_points(multipoint, linear, std::back_inserter(common_points), strategy)
288 Возвращает multipoint_multipoint_point < MultiPoint, point_vector_type, PointOut, OverlayType >::apply(multipoint, common_points, oit, strategy)
```

<a id="sym-1651675"></a>

## boost::geometry::detail::overlay::copy_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 66 · function

```
void boost::geometry::detail::overlay::copy_points::apply(PointIn const & point_in,OutputIterator & oit)
```

AST · строки 66–72

```
69 Объявляет — PointOut point_out;
70 Вызывает geometry::convert(point_in, point_out)
71 Записывает в *oit++ значение point_out
```

<a id="sym-1651676"></a>

## boost::geometry::detail::overlay::copy_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 80 · function

```
void boost::geometry::detail::overlay::copy_points::apply(MultiPointIn const & multi_point_in,OutputIterator & oit)
```

AST · строки 80–89

```
83 Цикл — for (auto it = boost::begin(multi_point_in); it != boost::end(multi_point_in); ++it)
85   Объявляет — PointOut point_out;
86   Вызывает geometry::convert(*it, point_out)
87   Записывает в *oit++ значение point_out
```

<a id="sym-1651677"></a>

## boost::geometry::detail::overlay::action_selector_pl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 107 · function

```
void boost::geometry::detail::overlay::action_selector_pl::apply(Point const & point,bool is_common,OutputIterator & oit)
```

AST · строки 107–115

```
111 Если ( is_common )
113   Вызывает copy_points<PointOut, Point>::apply(point, oit)
```

<a id="sym-1651678"></a>

## boost::geometry::detail::overlay::action_selector_pl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 128 · function

```
void boost::geometry::detail::overlay::action_selector_pl::apply(Point const & point,bool is_common,OutputIterator & oit)
```

AST · строки 128–136

```
132 Если ( !is_common )
134   Вызывает copy_points<PointOut, Point>::apply(point, oit)
```

<a id="sym-1651679"></a>

## boost::geometry::detail::overlay::point_point_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 153 · function

```
OutputIterator boost::geometry::detail::overlay::point_point_point::apply(Point1 const & point1,Point2 const & point2,OutputIterator oit,Strategy const & strategy)
```

AST · строки 153–166

```
158 Вызывает action_selector_pl < PointOut, OverlayType >::apply(point1, detail::equals::equals_point_point(point1, point2, strategy), oit)
165 Возвращает oit
```

<a id="sym-1651680"></a>

## boost::geometry::detail::overlay::multipoint_point_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 186 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_point_point::apply(MultiPoint const & multipoint,Point const & point,OutputIterator oit,Strategy const & strategy)
```

AST · строки 186–204

```
191 Вызывает BOOST_GEOMETRY_ASSERT( OverlayType == overlay_difference )
193 Цикл — for (auto it = boost::begin(multipoint); it != boost::end(multipoint); ++it)
195   Вызывает action_selector_pl < PointOut, OverlayType >::apply(*it, detail::equals::equals_point_point(*it, point, strategy), oit)
203 Возвращает oit
```

<a id="sym-1651681"></a>

## boost::geometry::detail::overlay::point_multipoint_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 219 · function

```
OutputIterator boost::geometry::detail::overlay::point_multipoint_point::apply(Point const & point,MultiPoint const & multipoint,OutputIterator oit,Strategy const & strategy)
```

AST · строки 219–237

```
224 Операция — using action = action_selector_pl<PointOut, OverlayType>;
226 Цикл — for (auto it = boost::begin(multipoint); it != boost::end(multipoint); ++it)
228   Если ( detail::equals::equals_point_point(*it, point, strategy) )
230     Вызывает action::apply(point, true, oit)
231     Возвращает oit
235 Вызывает action::apply(point, false, oit)
236 Возвращает oit
```

<a id="sym-1651682"></a>

## boost::geometry::detail::overlay::multipoint_multipoint_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 253 · function

```
OutputIterator boost::geometry::detail::overlay::multipoint_multipoint_point::apply(MultiPoint1 const & multipoint1,MultiPoint2 const & multipoint2,OutputIterator oit,Strategy const & strategy)
```

AST с фрагментами · строки 253–290

```
258 Операция — using less_type = geometry::less<void, -1, Strategy>;
260 Если (OverlayType != overlay_difference)
262   Если (boost::size(multipoint1) > boost::size(multipoint2))
264     Возвращает multipoint_multipoint_point < MultiPoint2, MultiPoint1, PointOut, OverlayType >::apply(multipoint2, multipoint1, oit, strategy)
271 Операция — using point2_type = typename boost::range_value<MultiPoint2>::type;
273 Объявляет — std::vector<point2_type> points2(boost::begin(multipoint2), boost::end(multipoint2));
276 Объявляет — less_type const less = less_type();
277 Вызывает std::sort(points2.begin(), points2.end(), less)
279 Цикл — for (auto it1 = boost::begin(multipoint1); it1 != boost::end(multipoint1); ++it1)
281   Объявляет — bool found = std::binary_search(points2.begin(), points2.end(), *it1, less);
284   Вызывает action_selector_pl < PointOut, OverlayType >::apply(*it1, found, oit)
289 Возвращает oit
```

<a id="sym-1651683"></a>

## boost::geometry::detail::overlay::union_pointlike_pointlike_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/pointlike_pointlike.hpp, строка 414 · function

```
OutputIterator boost::geometry::detail::overlay::union_pointlike_pointlike_point::apply(PointLike1 const & pointlike1,PointLike2 const & pointlike2,OutputIterator oit,Strategy const & strategy)
```

AST · строки 414–427

```
419 Вызывает copy_points<PointOut, PointLike1>::apply(pointlike1, oit)
421 Возвращает detail_dispatch::overlay::pointlike_pointlike_point < PointLike2, PointLike1, PointOut, overlay_difference, tag_t<PointLike2>, tag_t<PointLike1> >::apply(pointlike2, pointlike1, oit, strategy)
```

<a id="sym-1651684"></a>

## boost::geometry::detail::overlay::points_range::points_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 38 · function

```
boost::geometry::detail::overlay::points_range::points_range(Geometry const & geometry)
```

AST · строки 38–40

```
39 Инициализирует — : m_geometry(geometry)
40 Пустое тело функции.
```

<a id="sym-1651685"></a>

## boost::geometry::detail::overlay::points_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 42 · function

```
iterator_type boost::geometry::detail::overlay::points_range::begin() const
```

Возвращает результат geometry::points_begin с аргументами m_geometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает geometry::points_begin(m_geometry)
```

<a id="sym-1651686"></a>

## boost::geometry::detail::overlay::points_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 47 · function

```
iterator_type boost::geometry::detail::overlay::points_range::end() const
```

Возвращает результат geometry::points_end с аргументами m_geometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает geometry::points_end(m_geometry)
```

<a id="sym-1651687"></a>

## boost::geometry::detail::overlay::points_range::points_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 61 · function

```
boost::geometry::detail::overlay::points_range::points_range(Box const & box)
```

Передаёт управление detail::assign_box_corners с аргументами box, m_corners[0], m_corners[1], m_corners[2], m_corners[3]. Сам вызов записан как отдельная инструкция.

AST · строки 61–65

```
63 Вызывает detail::assign_box_corners(box, m_corners[0], m_corners[1], m_corners[2], m_corners[3])
```

<a id="sym-1651688"></a>

## boost::geometry::detail::overlay::points_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 67 · function

```
iterator_type boost::geometry::detail::overlay::points_range::begin() const
```

AST · строки 67–70

```
69 Возвращает m_corners
```

<a id="sym-1651689"></a>

## boost::geometry::detail::overlay::points_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 72 · function

```
iterator_type boost::geometry::detail::overlay::points_range::end() const
```

AST · строки 72–75

```
74 Возвращает m_corners + 4
```

<a id="sym-1651690"></a>

## boost::geometry::detail::overlay::point_in_geometry_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 88 · function

```
int boost::geometry::detail::overlay::point_in_geometry_helper::apply(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

Возвращает результат detail::within::point_in_geometry с аргументами point, geometry, strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–92

```
91 Возвращает detail::within::point_in_geometry(point, geometry, strategy)
```

<a id="sym-1651691"></a>

## boost::geometry::detail::overlay::point_in_geometry_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 99 · function

```
int boost::geometry::detail::overlay::point_in_geometry_helper::apply(Point const & point,Box const & box,Strategy const & strategy)
```

AST · строки 99–103

```
102 Возвращает geometry::covered_by(point, box, strategy) ? 1 : -1
```

<a id="sym-1651692"></a>

## boost::geometry::detail::overlay::range_in_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 109 · function

```
int boost::geometry::detail::overlay::range_in_geometry(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy,bool skip_first=false)
```

AST · строки 109–138

```
114 Объявляет — int result = 0;
115 Объявляет — points_range<Geometry1> points(geometry1);
116 Операция — using iterator_type = typename points_range<Geometry1>::iterator_type;
117 Объявляет — iterator_type const end = points.end();
118 Объявляет — iterator_type it = points.begin();
119 Если (it == end)
121   Возвращает result
123 Иначе
123   Если (skip_first)
125     Операция — ++it
128 Цикл — for ( ; it != end; ++it)
130   Записывает в result значение point_in_geometry_helper<Geometry2>::apply(*it, geometry2, strategy)
131   Если (result != 0)
133     Возвращает result
137 Возвращает result
```

<a id="sym-1651693"></a>

## boost::geometry::detail::overlay::range_in_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/range_in_geometry.hpp, строка 143 · function

```
int boost::geometry::detail::overlay::range_in_geometry(Point1 const & first_point1,Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 143–158

```
149 Объявляет — int result = point_in_geometry_helper<Geometry2>::apply(first_point1, geometry2, strategy);
150 Если (result == 0)
155   Записывает в result значение range_in_geometry(geometry1, geometry2, strategy, true)
157 Возвращает result
```

<a id="sym-1651694"></a>

## boost::geometry::detail::overlay::ring_properties::ring_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/ring_properties.hpp, строка 51 · function

```
boost::geometry::detail::overlay::ring_properties::ring_properties()
```

AST · строки 51–57

```
52 Инициализирует — : valid(false) , area(area_type()) , reversed(false) , discarded(false) , parent_area(-1)
57 Пустое тело функции.
```

<a id="sym-1651695"></a>

## boost::geometry::detail::overlay::ring_properties::ring_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/ring_properties.hpp, строка 60 · function

```
boost::geometry::detail::overlay::ring_properties::ring_properties(RingOrBox const & ring_or_box,Strategy const & strategy)
```

AST · строки 60–67

```
61 Инициализирует — : reversed(false) , discarded(false) , parent_area(-1)
65 Записывает в this->area значение geometry::area(ring_or_box, strategy)
66 Записывает в valid значение geometry::point_on_border(this->point, ring_or_box)
```

<a id="sym-1651696"></a>

## boost::geometry::detail::overlay::ring_properties::get_area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/ring_properties.hpp, строка 69 · function

```
area_type boost::geometry::detail::overlay::ring_properties::get_area() const
```

AST · строки 69–72

```
71 Возвращает reversed ? -area : area
```

<a id="sym-1651697"></a>

## boost::geometry::detail::segment_as_subrange::segment_as_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_as_subrange.hpp, строка 28 · function

```
boost::geometry::detail::segment_as_subrange::segment_as_subrange(Segment const & s)
```

AST · строки 28–35

```
29 Инициализирует — : m_segment(s)
31 Вызывает geometry::set<0>(m_p1, geometry::get<0, 0>(m_segment))
32 Вызывает geometry::set<1>(m_p1, geometry::get<0, 1>(m_segment))
33 Вызывает geometry::set<0>(m_p2, geometry::get<1, 0>(m_segment))
34 Вызывает geometry::set<1>(m_p2, geometry::get<1, 1>(m_segment))
```

<a id="sym-1651698"></a>

## boost::geometry::detail::segment_as_subrange::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_as_subrange.hpp, строка 39 · function

```
point_type const & boost::geometry::detail::segment_as_subrange::at(std::size_t index) const
```

Границы Ctags · строки 39–42

```
41 Возвращает index == 0 ? m_p1 : m_p2
```

<a id="sym-1651699"></a>

## boost::geometry::detail::segment_as_subrange::is_last_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_as_subrange.hpp, строка 44 · function

```
bool boost::geometry::detail::segment_as_subrange::is_last_segment()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-1651700"></a>

## boost::geometry::segment_identifier::segment_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_identifier.hpp, строка 37 · function

```
boost::geometry::segment_identifier::segment_identifier()
```

AST · строки 37–43

```
38 Инициализирует — : source_index(-1) , multi_index(-1) , ring_index(-1) , segment_index(-1) , piece_index(-1)
43 Пустое тело функции.
```

<a id="sym-1651701"></a>

## boost::geometry::segment_identifier::segment_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_identifier.hpp, строка 45 · function

```
boost::geometry::segment_identifier::segment_identifier(signed_size_type src,signed_size_type mul,signed_size_type rin,signed_size_type seg)
```

AST · строки 45–54

```
49 Инициализирует — : source_index(src) , multi_index(mul) , ring_index(rin) , segment_index(seg) , piece_index(-1)
54 Пустое тело функции.
```

<a id="sym-1651702"></a>

## boost::geometry::segment_identifier::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_identifier.hpp, строка 56 · function

```
bool boost::geometry::segment_identifier::operator <(segment_identifier const & other) const
```

AST · строки 56–64

```
58 Возвращает source_index != other.source_index ? source_index < other.source_index : multi_index !=other.multi_index ? multi_index < other.multi_index : ring_index != other.ring_index ? ring_index < other.ring_index : piece_index != other.piece_index ? piece_index < other.piece_index : segment_index < other.segment_index
```

<a id="sym-1651703"></a>

## boost::geometry::segment_identifier::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_identifier.hpp, строка 66 · function

```
bool boost::geometry::segment_identifier::operator ==(segment_identifier const & other) const
```

AST · строки 66–74

```
68 Возвращает source_index == other.source_index && segment_index == other.segment_index && ring_index == other.ring_index && piece_index == other.piece_index && multi_index == other.multi_index
```

<a id="sym-1651704"></a>

## boost::geometry::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_identifier.hpp, строка 77 · function

```
std::ostream & boost::geometry::operator <<(std::ostream & os,segment_identifier const & seg_id)
```

Границы Ctags · строки 77–87

```
79 Операция — os << "s:" << seg_id.source_index << ", v:" << seg_id.segment_index
83 Если (seg_id.ring_index >= 0)
83   Операция — os << ", r:" << seg_id.ring_index
84 Если (seg_id.multi_index >= 0)
84   Операция — os << ", m:" << seg_id.multi_index
85 Если (seg_id.piece_index >= 0)
85   Операция — os << ", p:" << seg_id.piece_index
86 Возвращает os
```

<a id="sym-1651705"></a>

## boost::geometry::detail::overlay::ring_id_by_seg_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/segment_identifier.hpp, строка 104 · function

```
ring_identifier boost::geometry::detail::overlay::ring_id_by_seg_id(segment_identifier const & seg_id)
```

Возвращает результат ring_identifier с аргументами seg_id.source_index, seg_id.multi_index, seg_id.ring_index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает ring_identifier(seg_id.source_index, seg_id.multi_index, seg_id.ring_index)
```

<a id="sym-1651706"></a>

## boost::geometry::detail::overlay::ring_turn_info::ring_turn_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 47 · function

```
boost::geometry::detail::overlay::ring_turn_info::ring_turn_info()
```

AST · строки 47–51

```
48 Инициализирует — : has_traversed_turn(false) , has_blocked_turn(false) , within_other(false)
51 Пустое тело функции.
```

<a id="sym-1651707"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 65 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Box const & box,Geometry const &,ring_identifier const & id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST с фрагментами · строки 65–70

```
69 Обновляет ring_properties[id] операцией = typename с RingPropertyMap::mapped_type(box, strategy)
```

<a id="sym-1651708"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 73 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Box const & box,ring_identifier const & id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST с фрагментами · строки 73–78

```
77 Обновляет ring_properties[id] операцией = typename с RingPropertyMap::mapped_type(box, strategy)
```

<a id="sym-1651709"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 85 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Ring const & ring,Geometry const &,ring_identifier const & id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST с фрагментами · строки 85–93

```
89 Если (boost::size(ring) > 0)
91   Обновляет ring_properties[id] операцией = typename с RingPropertyMap::mapped_type(ring, strategy)
```

<a id="sym-1651710"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 96 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Ring const & ring,ring_identifier const & id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST с фрагментами · строки 96–104

```
100 Если (boost::size(ring) > 0)
102   Обновляет ring_properties[id] операцией = typename с RingPropertyMap::mapped_type(ring, strategy)
```

<a id="sym-1651711"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 112 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Polygon const & polygon,Geometry const & geometry,ring_identifier id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST · строки 112–126

```
116 Операция — using per_ring = select_rings<ring_tag, geometry::ring_type_t<Polygon>>;
118 Вызывает per_ring::apply(exterior_ring(polygon), geometry, id, ring_properties, strategy)
120 Объявляет — auto const& rings = interior_rings(polygon);
121 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it)
123   Операция — id.ring_index++
124   Вызывает per_ring::apply(*it, geometry, id, ring_properties, strategy)
```

<a id="sym-1651712"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 129 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Polygon const & polygon,ring_identifier id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST · строки 129–143

```
133 Операция — using per_ring = select_rings<ring_tag, geometry::ring_type_t<Polygon>>;
135 Вызывает per_ring::apply(exterior_ring(polygon), id, ring_properties, strategy)
137 Объявляет — auto const& rings = interior_rings(polygon);
138 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it)
140   Операция — id.ring_index++
141   Вызывает per_ring::apply(*it, id, ring_properties, strategy)
```

<a id="sym-1651713"></a>

## boost::geometry::detail::overlay::dispatch::select_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 150 · function

```
void boost::geometry::detail::overlay::dispatch::select_rings::apply(Multi const & multi,Geometry const & geometry,ring_identifier id,RingPropertyMap & ring_properties,Strategy const & strategy)
```

AST · строки 150–163

```
154 Операция — using per_polygon = select_rings<polygon_tag, typename boost::range_value<Multi>::type>;
156 Записывает в id.multi_index значение 0
157 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
159   Записывает в id.ring_index значение -1
160   Вызывает per_polygon::apply(*it, geometry, id, ring_properties, strategy)
161   Операция — id.multi_index++
```

<a id="sym-1651714"></a>

## boost::geometry::detail::overlay::decide::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 173 · function

```
bool boost::geometry::detail::overlay::decide::include(ring_identifier const &,ring_turn_info const & info)
```

Возвращает результат применения оператора ! к info.within_other.

AST · строки 173–176

```
175 Возвращает ! info.within_other
```

<a id="sym-1651715"></a>

## boost::geometry::detail::overlay::decide::reversed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 178 · function

```
bool boost::geometry::detail::overlay::decide::reversed(ring_identifier const &,ring_turn_info const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–181

```
180 Возвращает false
```

<a id="sym-1651716"></a>

## boost::geometry::detail::overlay::decide::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 188 · function

```
bool boost::geometry::detail::overlay::decide::include(ring_identifier const & id,ring_turn_info const & info)
```

AST · строки 188–202

```
199 Возвращает id.source_index == 0 ? ! info.within_other : info.within_other
```

<a id="sym-1651717"></a>

## boost::geometry::detail::overlay::decide::reversed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 204 · function

```
bool boost::geometry::detail::overlay::decide::reversed(ring_identifier const & id,ring_turn_info const & info)
```

AST · строки 204–210

```
209 Возвращает id.source_index == 1 && include(id, info)
```

<a id="sym-1651718"></a>

## boost::geometry::detail::overlay::decide::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 216 · function

```
bool boost::geometry::detail::overlay::decide::include(ring_identifier const &,ring_turn_info const & info)
```

AST · строки 216–219

```
218 Возвращает info.within_other
```

<a id="sym-1651719"></a>

## boost::geometry::detail::overlay::decide::reversed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 221 · function

```
bool boost::geometry::detail::overlay::decide::reversed(ring_identifier const &,ring_turn_info const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 221–224

```
223 Возвращает false
```

<a id="sym-1651720"></a>

## boost::geometry::detail::overlay::update_ring_selection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 236 · function

```
void boost::geometry::detail::overlay::update_ring_selection(Geometry1 const & geometry1,Geometry2 const & geometry2,TurnInfoMap const & turn_info_map,RingPropertyMap const & all_ring_properties,RingPropertyMap & selected_ring_properties,Strategy const & strategy)
```

AST · строки 236–288

```
243 Вызывает selected_ring_properties.clear()
245 Перебор — for (auto const& pair : all_ring_properties)
247   Объявляет — ring_identifier const& id = pair.first;
249   Объявляет — ring_turn_info info;
251   Объявляет — auto tcit = turn_info_map.find(id);
252   Если (tcit != turn_info_map.end())
254     Записывает в info значение tcit->second
257   Если (info.has_traversed_turn || info.has_blocked_turn)
261     Переходит к следующей итерации — continue;
266   Выбор ветви — switch(id.source_index)
269     Ветка 0
270       Записывает в info.within_other значение range_in_geometry(pair.second.point, geometry1, geometry2, strategy) > 0
273       Выходит из ближайшего цикла или switch — break;
274     Ветка 1
275       Записывает в info.within_other значение range_in_geometry(pair.second.point, geometry2, geometry1, strategy) > 0
278       Выходит из ближайшего цикла или switch — break;
281   Если (decide<OverlayType>::include(id, info))
283     Объявляет — auto properties = pair.second;
284     Записывает в properties.reversed значение decide<OverlayType>::reversed(id, info)
285     Записывает в selected_ring_properties[id] значение properties
```

<a id="sym-1651721"></a>

## boost::geometry::detail::overlay::select_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 303 · function

```
void boost::geometry::detail::overlay::select_rings(Geometry1 const & geometry1,Geometry2 const & geometry2,RingTurnInfoMap const & turn_info_per_ring,RingPropertyMap & selected_ring_properties,Strategy const & strategy)
```

AST · строки 303–322

```
308 Операция — using tag1 = geometry::tag_t<Geometry1>;
309 Операция — using tag2 = geometry::tag_t<Geometry2>;
311 Объявляет — RingPropertyMap all_ring_properties;
312 Вызывает dispatch::select_rings<tag1, Geometry1>::apply(geometry1, geometry2, ring_identifier(0, -1, -1), all_ring_properties, strategy)
315 Вызывает dispatch::select_rings<tag2, Geometry2>::apply(geometry2, geometry1, ring_identifier(1, -1, -1), all_ring_properties, strategy)
319 Вызывает update_ring_selection<OverlayType>(geometry1, geometry2, turn_info_per_ring, all_ring_properties, selected_ring_properties, strategy)
```

<a id="sym-1651722"></a>

## boost::geometry::detail::overlay::select_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/select_rings.hpp, строка 332 · function

```
void boost::geometry::detail::overlay::select_rings(Geometry const & geometry,RingTurnInfoMap const & turn_info_per_ring,RingPropertyMap & selected_ring_properties,Strategy const & strategy)
```

AST · строки 332–345

```
337 Объявляет — RingPropertyMap all_ring_properties;
338 Вызывает dispatch::select_rings<geometry::tag_t<Geometry>, Geometry>::apply(geometry, ring_identifier(0, -1, -1), all_ring_properties, strategy)
342 Вызывает update_ring_selection<OverlayType>(geometry, geometry, turn_info_per_ring, all_ring_properties, selected_ring_properties, strategy)
```

<a id="sym-1651723"></a>

## boost::geometry::detail::self_get_turn_points::no_interrupt_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 54 · function

```
bool boost::geometry::detail::self_get_turn_points::no_interrupt_policy::apply(Range const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1651724"></a>

## boost::geometry::detail::self_get_turn_points::self_section_visitor::self_section_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 79 · function

```
boost::geometry::detail::self_get_turn_points::self_section_visitor::self_section_visitor(Geometry const & g,Strategy const & s,Turns & turns,InterruptPolicy & ip,int source_index,bool skip_adjacent)
```

AST · строки 79–91

```
85 Инициализирует — : m_geometry(g) , m_strategy(s) , m_turns(turns) , m_interrupt_policy(ip) , m_source_index(source_index) , m_skip_adjacent(skip_adjacent)
91 Пустое тело функции.
```

<a id="sym-1651725"></a>

## boost::geometry::detail::self_get_turn_points::self_section_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 94 · function

```
bool boost::geometry::detail::self_get_turn_points::self_section_visitor::apply(Section const & sec1,Section const & sec2)
```

AST · строки 94–117

```
96 Если (! detail::disjoint::disjoint_box_box(sec1.bounding_box, sec2.bounding_box, m_strategy) && ! sec1.duplicate && ! sec2.duplicate)
103   Возвращает detail::get_turns::get_turns_in_sections < Geometry, Geometry, Reverse, Reverse, Section, Section, TurnPolicy >::apply(m_source_index, m_geometry, sec1, m_source_index, m_geometry, sec2, false, m_skip_adjacent, m_strategy, m_turns, m_interrupt_policy)
116 Возвращает true
```

<a id="sym-1651726"></a>

## boost::geometry::detail::self_get_turn_points::get_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 127 · function

```
bool boost::geometry::detail::self_get_turn_points::get_turns::apply(Geometry const & geometry,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy,int source_index,bool skip_adjacent)
```

AST · строки 127–162

```
134 Операция — using box_type = model::box<geometry::point_type_t<Geometry>>;
138 Операция — using sections_type = geometry::sections<box_type, 2>;
140 Операция — using dimensions = std::integer_sequence<std::size_t, 0, 1>;
142 Объявляет — sections_type sec;
143 Вызывает geometry::sectionalize<Reverse, dimensions>(geometry, sec, strategy)
146 Объявляет — self_section_visitor < Reverse, Geometry, Turns, TurnPolicy, Strategy, InterruptPolicy > visitor(geometry, strategy, turns, interrupt_policy, source_index, skip_adjacent);
154 Вызывает geometry::partition < box_type >::apply(sec, visitor, detail::section::get_section_box<Strategy>(strategy), detail::section::overlaps_section_box<Strategy>(strategy))
161 Возвращает ! interrupt_policy.has_intersections
```

<a id="sym-1651727"></a>

## boost::geometry::dispatch::self_get_turn_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 214 · function

```
bool boost::geometry::dispatch::self_get_turn_points::apply(Box const &,Strategy const &,Turns &,InterruptPolicy &,int,bool)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–223

```
222 Возвращает true
```

<a id="sym-1651728"></a>

## boost::geometry::resolve_strategy::self_get_turn_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 279 · function

```
void boost::geometry::resolve_strategy::self_get_turn_points::apply(Geometry const & geometry,Strategies const & strategies,Turns & turns,InterruptPolicy & interrupt_policy,int source_index,bool skip_adjacent)
```

AST · строки 279–296

```
286 Операция — using turn_policy = detail::overlay::get_turn_info<AssignPolicy>;
288 Вызывает dispatch::self_get_turn_points < Reverse, tag_t<Geometry>, Geometry, turn_policy >::apply(geometry, strategies, turns, interrupt_policy, source_index, skip_adjacent)
```

<a id="sym-1651729"></a>

## boost::geometry::resolve_strategy::self_get_turn_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 308 · function

```
void boost::geometry::resolve_strategy::self_get_turn_points::apply(Geometry const & geometry,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy,int source_index,bool skip_adjacent)
```

AST · строки 308–328

```
315 Объявляет — using strategies::relate::services::strategy_converter;
317 Вызывает self_get_turn_points < Reverse, AssignPolicy, decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry, strategy_converter<Strategy>::get(strategy), turns, interrupt_policy, source_index, skip_adjacent)
```

<a id="sym-1651730"></a>

## boost::geometry::detail::self_get_turn_points::self_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 350 · function

```
void boost::geometry::detail::self_get_turn_points::self_turns(Geometry const & geometry,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy,int source_index=0,bool skip_adjacent=false)
```

AST · строки 350–364

```
357 Вызывает concepts::check<Geometry const>()
359 Вызывает resolve_strategy::self_get_turn_points < Reverse, AssignPolicy, Strategy >::apply(geometry, strategy, turns, interrupt_policy, source_index, skip_adjacent)
```

<a id="sym-1651731"></a>

## boost::geometry::self_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/self_turn_points.hpp, строка 391 · function

```
void boost::geometry::self_turns(Geometry const & geometry,Strategy const & strategy,Turns & turns,InterruptPolicy & interrupt_policy,int source_index=0,bool skip_adjacent=false)
```

AST · строки 391–410

```
398 Вызывает concepts::check<Geometry const>()
400 Объявляет — static bool const reverse = detail::overlay::do_reverse < geometry::point_order<Geometry>::value >::value;
405 Вызывает resolve_strategy::self_get_turn_points < reverse, AssignPolicy, Strategy >::apply(geometry, strategy, turns, interrupt_policy, source_index, skip_adjacent)
```

<a id="sym-1651732"></a>

## boost::geometry::detail::overlay::sort_by_side::ranked_point::ranked_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 52 · function

```
boost::geometry::detail::overlay::sort_by_side::ranked_point::ranked_point(Point const & p,signed_size_type ti,int oi,direction_type d,operation_type op,segment_identifier const & si)
```

AST · строки 52–60

```
54 Инициализирует — : point(p) , turn_index(ti) , operation_index(oi) , direction(d) , operation(op) , seg_id(si)
60 Пустое тело функции.
```

<a id="sym-1651733"></a>

## boost::geometry::detail::overlay::sort_by_side::less_by_turn_index::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 84 · function

```
bool boost::geometry::detail::overlay::sort_by_side::less_by_turn_index::operator ()(T const & first,T const & second) const
```

AST · строки 84–88

```
86 Возвращает std::tie(first.turn_index, first.index) < std::tie(second.turn_index, second.index)
```

<a id="sym-1651734"></a>

## boost::geometry::detail::overlay::sort_by_side::less_by_index::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 94 · function

```
bool boost::geometry::detail::overlay::sort_by_side::less_by_index::operator ()(T const & first,T const & second) const
```

AST · строки 94–103

```
101 Возвращает std::tie(first.direction, first.turn_index, first.seg_id) < std::tie(second.direction, second.turn_index, second.seg_id)
```

<a id="sym-1651735"></a>

## boost::geometry::detail::overlay::sort_by_side::less_false::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 109 · function

```
bool boost::geometry::detail::overlay::sort_by_side::less_false::operator ()(T const &,T const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-1651736"></a>

## boost::geometry::detail::overlay::sort_by_side::less_by_side::less_by_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 118 · function

```
boost::geometry::detail::overlay::sort_by_side::less_by_side::less_by_side(PointOrigin const & p1,PointTurn const & p2,Strategy const & strategy)
```

AST · строки 118–122

```
119 Инициализирует — : m_origin(p1) , m_turn_point(p2) , m_strategy(strategy)
122 Пустое тело функции.
```

<a id="sym-1651737"></a>

## boost::geometry::detail::overlay::sort_by_side::less_by_side::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 125 · function

```
bool boost::geometry::detail::overlay::sort_by_side::less_by_side::operator ()(T const & first,T const & second) const
```

AST · строки 125–195

```
127 Операция — using cs_tag = typename Strategy::cs_tag;
129 Объявляет — LessOnSame on_same;
130 Объявляет — Compare compare;
132 Объявляет — auto const side_strategy = m_strategy.side();
133 Объявляет — int const side_first = side_strategy.apply(m_origin, m_turn_point, first.point);
134 Объявляет — int const side_second = side_strategy.apply(m_origin, m_turn_point, second.point);
136 Если (side_first == 0 && side_second == 0)
141   Объявляет — int const first_code = direction_code<cs_tag>(m_origin, m_turn_point, first.point);
142   Объявляет — int const second_code = direction_code<cs_tag>(m_origin, m_turn_point, second.point);
145   Возвращает first_code != second_code ? first_code < second_code : on_same(first, second)
150 Иначе
150   Если (side_first == 0 && direction_code<cs_tag>(m_origin, m_turn_point, first.point) == -1)
155     Возвращает true
157   Иначе
157     Если (side_second == 0 && direction_code<cs_tag>(m_origin, m_turn_point, second.point) == -1)
162       Возвращает false
167 Если (side_first != side_second)
169   Возвращает compare(side_first, side_second)
174 Объявляет — int const side_second_wrt_first = side_strategy.apply(m_turn_point, first.point, second.point);
176 Если (side_second_wrt_first == 0)
178   Возвращает on_same(first, second)
181 Объявляет — int const side_first_wrt_second = side_strategy.apply(m_turn_point, second.point, first.point);
182 Если (side_second_wrt_first != -side_first_wrt_second)
187   Возвращает on_same(first, second)
194 Возвращает compare(side_first_wrt_second, side_second_wrt_first)
```

<a id="sym-1651738"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::include_union::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 226 · function

```
bool boost::geometry::detail::overlay::sort_by_side::side_sorter::include_union::operator ()(rp const & ranked_point) const
```

AST · строки 226–232

```
230 Возвращает ranked_point.count_left == 0 && ranked_point.count_right > 0
```

<a id="sym-1651739"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::include_intersection::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 237 · function

```
bool boost::geometry::detail::overlay::sort_by_side::side_sorter::include_intersection::operator ()(rp const & ranked_point) const
```

AST · строки 237–243

```
241 Возвращает ranked_point.count_left < 2 && ranked_point.count_right >= 2
```

<a id="sym-1651740"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::side_sorter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 247 · function

```
boost::geometry::detail::overlay::sort_by_side::side_sorter::side_sorter(Strategy const & strategy)
```

AST · строки 247–251

```
248 Инициализирует — : m_origin_count(0) , m_origin_segment_distance(0) , m_strategy(strategy)
251 Пустое тело функции.
```

<a id="sym-1651741"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::add_segment_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 254 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::add_segment_from(signed_size_type turn_index,int op_index,Point const & point_from,Operation const & op,bool is_origin)
```

AST · строки 254–266

```
259 Вызывает m_ranked_points.push_back(rp(point_from, turn_index, op_index, dir_from, op.operation, op.seg_id))
261 Если (is_origin)
263   Записывает в m_origin значение point_from
264   Операция — m_origin_count++
```

<a id="sym-1651742"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::add_segment_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 269 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::add_segment_to(signed_size_type turn_index,int op_index,Point const & point_to,Operation const & op)
```

AST · строки 269–275

```
273 Вызывает m_ranked_points.push_back(rp(point_to, turn_index, op_index, dir_to, op.operation, op.seg_id))
```

<a id="sym-1651743"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 278 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::add_segment(signed_size_type turn_index,int op_index,Point const & point_from,Point const & point_to,Operation const & op,bool is_origin)
```

AST · строки 278–295

```
293 Вызывает add_segment_from(turn_index, op_index, point_from, op, is_origin)
294 Вызывает add_segment_to(turn_index, op_index, point_to, op)
```

<a id="sym-1651744"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::walk_over_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 298 · function

```
Point boost::geometry::detail::overlay::sort_by_side::side_sorter::walk_over_ring(Operation const & op,int offset,Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 298–305

```
302 Объявляет — Point point;
303 Вызывает geometry::copy_segment_point<Reverse1, Reverse2>(geometry1, geometry2, op.seg_id, offset, point)
304 Возвращает point
```

<a id="sym-1651745"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 308 · function

```
Point boost::geometry::detail::overlay::sort_by_side::side_sorter::add(Turn const & turn,Operation const & op,signed_size_type turn_index,int op_index,Geometry1 const & geometry1,Geometry2 const & geometry2,bool is_origin)
```

AST · строки 308–350

```
313 Объявляет — Point point_from, point2, point3;
314 Вызывает geometry::copy_segment_points<Reverse1, Reverse2>(geometry1, geometry2, op.seg_id, point_from, point2, point3)
316 Объявляет — Point point_to = op.fraction.is_one() ? point3 : point2;
323 Операция — using ct_type = typename geometry::select_most_precise < geometry::coordinate_type_t<Point>, double >::type;
329 Объявляет — static auto const tolerance = common_approximately_equals_epsilon_multiplier<ct_type>::value();
332 Объявляет — int offset = 0;
333 Цикл с условием — while (approximately_equals(point_from, turn.point, tolerance) && offset > -10)
336   Записывает в point_from значение walk_over_ring(op, --offset, geometry1, geometry2)
340 Записывает в offset значение 0
341 Цикл с условием — while (approximately_equals(point_to, turn.point, tolerance) && offset < 10)
344   Записывает в point_to значение walk_over_ring(op, ++offset, geometry1, geometry2)
347 Вызывает add_segment(turn_index, op_index, point_from, point_to, op, is_origin)
349 Возвращает point_from
```

<a id="sym-1651746"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 353 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::add(Turn const & turn,Operation const & op,signed_size_type turn_index,int op_index,segment_identifier const & departure_seg_id,Geometry1 const & geometry1,Geometry2 const & geometry2,bool is_departure)
```

AST · строки 353–384

```
360 Объявляет — auto const potential_origin = add(turn, op, turn_index, op_index, geometry1, geometry2, false);
362 Если (is_departure)
364   Объявляет — bool const is_origin = op.seg_id.source_index == departure_seg_id.source_index && op.seg_id.ring_index == departure_seg_id.ring_index && op.seg_id.multi_index == departure_seg_id.multi_index;
369   Если (is_origin)
371     Объявляет — signed_size_type const sd = departure_seg_id.source_index == 0 ? segment_distance(geometry1, departure_seg_id, op.seg_id) : segment_distance(geometry2, departure_seg_id, op.seg_id);
376     Если (m_origin_count == 0 || sd < m_origin_segment_distance)
378       Записывает в m_origin значение potential_origin
379       Записывает в m_origin_segment_distance значение sd
381     Операция — m_origin_count++
```

<a id="sym-1651747"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 387 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::apply(PointTurn const & turn_point)
```

AST · строки 387–413

```
396 Объявляет — less_by_side<Point, PointTurn, Strategy, less_by_index, Compare> less_unique(m_origin, turn_point, m_strategy);
397 Объявляет — less_by_side<Point, PointTurn, Strategy, less_false, Compare> less_non_unique(m_origin, turn_point, m_strategy);
399 Вызывает std::sort(m_ranked_points.begin(), m_ranked_points.end(), less_unique)
401 Объявляет — std::size_t colinear_rank = 0;
402 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
404   Если (i > 0 && less_non_unique(m_ranked_points[i - 1], m_ranked_points[i]))
408     Операция — colinear_rank++
411   Записывает в m_ranked_points[i].rank значение colinear_rank
```

<a id="sym-1651748"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::find_open_by_piece_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 415 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::find_open_by_piece_index()
```

AST · строки 415–436

```
418 Объявляет — std::set<signed_size_type> handled;
420 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
422   Объявляет — rp const& ranked = m_ranked_points[i];
423   Если (ranked.direction != dir_from)
425     Переходит к следующей итерации — continue;
428   Объявляет — signed_size_type const& index = ranked.seg_id.piece_index;
429   Если (handled.count(index) > 0)
431     Переходит к следующей итерации — continue;
433   Вызывает find_polygons_for_source<&segment_identifier::piece_index>(index, i)
434   Вызывает handled.insert(index)
```

<a id="sym-1651749"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::find_open_by_source_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 438 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::find_open_by_source_index()
```

AST · строки 438–458

```
441 Объявляет — bool handled[2] = {false, false};
442 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
444   Объявляет — rp const& ranked = m_ranked_points[i];
445   Если (ranked.direction != dir_from)
447     Переходит к следующей итерации — continue;
450   Объявляет — signed_size_type const& index = ranked.seg_id.source_index;
451   Если (index < 0 || index > 1 || handled[index])
453     Переходит к следующей итерации — continue;
455   Вызывает find_polygons_for_source<&segment_identifier::source_index>(index, i)
456   Записывает в handled[index] значение true
```

<a id="sym-1651750"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::find_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 460 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::find_open()
```

AST с фрагментами · строки 460–470

```
462 Если (OverlayType == overlay_buffer)
464   Вызывает find_open_by_piece_index()
466 Иначе
468   Вызывает find_open_by_source_index()
```

<a id="sym-1651751"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 472 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::reverse()
```

AST · строки 472–507

```
474 Если (m_ranked_points.empty())
476   Завершает вызов без значения
479 Объявляет — std::size_t const last = 1 + m_ranked_points.back().rank;
482 Объявляет — bool has_first = false;
483 Объявляет — auto it = m_ranked_points.begin() + 1;
484 Цикл — for (; it != m_ranked_points.end() && it->rank == 0; ++it)
486   Записывает в has_first значение true
489 Если (has_first)
493   Вызывает std::reverse(m_ranked_points.begin() + 1, it)
494   Цикл — for (auto fit = m_ranked_points.begin(); fit != it; ++fit)
496     Вызывает BOOST_ASSERT(fit->rank == 0)
501 Вызывает std::reverse(it, m_ranked_points.end())
502 Цикл — for (; it != m_ranked_points.end(); ++it)
504   Вызывает BOOST_ASSERT(it->rank > 0)
505   Записывает в it->rank значение last - it->rank
```

<a id="sym-1651752"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::has_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 509 · function

```
bool boost::geometry::detail::overlay::sort_by_side::side_sorter::has_origin() const
```

Результат определяет оператор > для левого операнда m_origin_count и правого операнда 0.

AST · строки 509–512

```
511 Возвращает m_origin_count > 0
```

<a id="sym-1651753"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::open_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 529 · function

```
std::size_t boost::geometry::detail::overlay::sort_by_side::side_sorter::open_count(Include const & include_functor) const
```

AST · строки 529–546

```
531 Объявляет — std::size_t result = 0;
532 Объявляет — rank_type last_rank = 0;
533 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
535   Объявляет — rp const& ranked_point = m_ranked_points[i];
537   Если (ranked_point.rank > last_rank && ranked_point.direction == sort_by_side::dir_to && include_functor(ranked_point))
541     Операция — result++
542     Записывает в last_rank значение ranked_point.rank
545 Возвращает result
```

<a id="sym-1651754"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 548 · function

```
std::size_t boost::geometry::detail::overlay::sort_by_side::side_sorter::move(std::size_t index) const
```

AST · строки 548–552

```
550 Объявляет — std::size_t const result = index + 1;
551 Возвращает result >= m_ranked_points.size() ? 0 : result
```

<a id="sym-1651755"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 556 · function

```
std::size_t boost::geometry::detail::overlay::sort_by_side::side_sorter::move(signed_size_type member_index,std::size_t index) const
```

AST · строки 556–564

```
558 Объявляет — std::size_t result = move(index);
559 Цикл с условием — while (m_ranked_points[result].seg_id.*Member != member_index)
561   Записывает в result значение move(result)
563 Возвращает result
```

<a id="sym-1651756"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::assign_ranks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 566 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::assign_ranks(rank_type min_rank,rank_type max_rank,int side_index)
```

AST · строки 566–591

```
568 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
570   Объявляет — rp& ranked = m_ranked_points[i];
573   Объявляет — bool const in_range = max_rank >= min_rank ? ranked.rank >= min_rank && ranked.rank <= max_rank : ranked.rank >= min_rank || ranked.rank <= max_rank ;
579   Если (in_range)
581     Если (side_index == 1)
583       Операция — ranked.count_left++
585     Иначе
585       Если (side_index == 2)
587         Операция — ranked.count_right++
```

<a id="sym-1651757"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::find_polygons_for_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 594 · function

```
void boost::geometry::detail::overlay::sort_by_side::side_sorter::find_polygons_for_source(signed_size_type the_index,std::size_t start_index)
```

AST · строки 594–631

```
597 Объявляет — bool in_polygon = true;
598 Объявляет — rp const& start_rp = m_ranked_points[start_index];
599 Объявляет — rank_type last_from_rank = start_rp.rank;
600 Объявляет — rank_type previous_rank = start_rp.rank;
602 Цикл — for (std::size_t index = move<Member>(the_index, start_index); ; index = move<Member>(the_index, index))
606   Объявляет — rp& ranked = m_ranked_points[index];
608   Если (ranked.rank != previous_rank && ! in_polygon)
610     Вызывает assign_ranks(last_from_rank, previous_rank - 1, 1)
611     Вызывает assign_ranks(last_from_rank + 1, previous_rank, 2)
614   Если (index == start_index)
616     Завершает вызов без значения
619   Если (ranked.direction == dir_from)
621     Записывает в last_from_rank значение ranked.rank
622     Записывает в in_polygon значение true
624   Иначе
624     Если (ranked.direction == dir_to)
626       Записывает в in_polygon значение false
629   Записывает в previous_rank значение ranked.rank
```

<a id="sym-1651758"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::assign_zones

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 635 · function

```
std::size_t boost::geometry::detail::overlay::sort_by_side::side_sorter::assign_zones(Include const & include_functor)
```

AST · строки 635–701

```
639 Объявляет — rank_type start_rank = m_ranked_points.size() + 1;
640 Объявляет — std::size_t start_index = 0;
641 Объявляет — rank_type max_rank = 0;
642 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
644   Объявляет — rp const& ranked_point = m_ranked_points[i];
645   Если (ranked_point.rank > max_rank)
647     Записывает в max_rank значение ranked_point.rank
649   Если (ranked_point.direction == sort_by_side::dir_to && include_functor(ranked_point))
652     Записывает в start_rank значение ranked_point.rank + 1
654   Если (ranked_point.rank == start_rank && start_index == 0)
656     Записывает в start_index значение i
661 Объявляет — rank_type const undefined_rank = max_rank + 1;
662 Объявляет — std::size_t zone_id = 0;
663 Объявляет — rank_type last_rank = 0;
664 Объявляет — rank_type rank_at_next_zone = undefined_rank;
665 Объявляет — std::size_t index = start_index;
666 Цикл — for (std::size_t i = 0; i < m_ranked_points.size(); i++)
668   Объявляет — rp& ranked_point = m_ranked_points[index];
671   Операция — index++
672   Если (index == m_ranked_points.size())
674     Записывает в index значение 0
677   Если (ranked_point.rank != last_rank)
679     Если (ranked_point.rank == rank_at_next_zone)
681       Операция — zone_id++
682       Записывает в rank_at_next_zone значение undefined_rank
685     Если (ranked_point.direction == sort_by_side::dir_to && include_functor(ranked_point))
688       Записывает в rank_at_next_zone значение ranked_point.rank + 1
689       Если (rank_at_next_zone > max_rank)
691         Записывает в rank_at_next_zone значение 0
695     Записывает в last_rank значение ranked_point.rank
698   Записывает в ranked_point.zone значение zone_id
700 Возвращает zone_id
```

<a id="sym-1651759"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::open_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 704 · function

```
std::size_t boost::geometry::detail::overlay::sort_by_side::side_sorter::open_count(operation_type for_operation) const
```

AST · строки 704–710

```
706 Возвращает for_operation == operation_union ? open_count(include_union()) : open_count(include_intersection())
```

<a id="sym-1651760"></a>

## boost::geometry::detail::overlay::sort_by_side::side_sorter::assign_zones

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/sort_by_side.hpp, строка 712 · function

```
std::size_t boost::geometry::detail::overlay::sort_by_side::side_sorter::assign_zones(operation_type for_operation)
```

AST · строки 712–718

```
714 Возвращает for_operation == operation_union ? assign_zones(include_union()) : assign_zones(include_intersection())
```

<a id="sym-1651761"></a>

## boost::geometry::detail::overlay::dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/stream_info.hpp, строка 31 · function

```
std::string boost::geometry::detail::overlay::dir(int d)
```

AST · строки 31–34

```
33 Возвращает d == 0 ? "-" : (d == 1 ? "L" : d == -1 ? "R" : "#")
```

<a id="sym-1651762"></a>

## boost::geometry::detail::overlay::how_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/stream_info.hpp, строка 35 · function

```
std::string boost::geometry::detail::overlay::how_str(int h)
```

AST · строки 35–38

```
37 Возвращает h == 0 ? "-" : (h == 1 ? "A" : "D")
```

<a id="sym-1651763"></a>

## boost::geometry::detail::overlay::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/stream_info.hpp, строка 41 · function

```
std::ostream & boost::geometry::detail::overlay::operator <<(std::ostream & os,turn_info<P,SR,O,C> const & info)
```

Границы Ctags · строки 41–68

```
43 Операция — os << "\t" << " src " << info.seg_id.source_index << " seg " << info.seg_id.segment_index << " (// " << info.other_id.source_index << "." << info.other_id.segment_index << ")" << " how " << info.how << "[" << how_str(info.arrival) << " " << dir(info.direction) << (info.opposite ? " o" : "") << "]" << " sd " << dir(info.sides.template get<0,0>()) << dir(info.sides.template get<0,1>()) << dir(info.sides.template get<1,0>()) << dir(info.sides.template get<1,1>()) << " nxt seg " << info.travels_to_vertex_index << " , ip " << info.travels_to_ip_index << " , or " << info.next_ip_index << " frac " << info.fraction << info.visit_state
63 Если (info.flagged)
65   Операция — os << " FLAGGED"
67 Возвращает os
```

<a id="sym-1651764"></a>

## boost::geometry::detail::overlay::traversal::traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 78 · function

```
boost::geometry::detail::overlay::traversal::traversal(Geometry1 const & geometry1,Geometry2 const & geometry2,Turns & turns,Clusters const & clusters,Strategy const & strategy,Visitor & visitor)
```

AST · строки 78–89

```
82 Инициализирует — : m_geometry1(geometry1) , m_geometry2(geometry2) , m_turns(turns) , m_clusters(clusters) , m_strategy(strategy) , m_visitor(visitor)
88 Пустое тело функции.
```

<a id="sym-1651765"></a>

## boost::geometry::detail::overlay::traversal::finalize_visit_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 92 · function

```
void boost::geometry::detail::overlay::traversal::finalize_visit_info(TurnInfoMap & turn_info_map)
```

AST · строки 92–119

```
94 Перебор — for (auto& turn : m_turns)
96   Цикл — for (int i = 0; i < 2; i++)
98     Объявляет — turn_operation_type& op = turn.operations[i];
99     Если (op.visited.visited() || op.visited.started() || op.visited.finished() )
103       Объявляет — ring_identifier const ring_id = ring_id_by_seg_id(op.seg_id);
104       Записывает в turn_info_map[ring_id].has_traversed_turn значение true
106       Если (op.operation == operation_continue)
110         Объявляет — turn_operation_type& other_op = turn.operations[1 - i];
111         Объявляет — ring_identifier const other_ring_id = ring_id_by_seg_id(other_op.seg_id);
113         Записывает в turn_info_map[other_ring_id].has_traversed_turn значение true
116     Вызывает op.visited.finalize()
```

<a id="sym-1651766"></a>

## boost::geometry::detail::overlay::traversal::set_visited_in_cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 122 · function

```
void boost::geometry::detail::overlay::traversal::set_visited_in_cluster(signed_size_type cluster_id,signed_size_type rank)
```

AST · строки 122–142

```
125 Объявляет — auto mit = m_clusters.find(cluster_id);
126 Вызывает BOOST_ASSERT(mit != m_clusters.end())
128 Объявляет — cluster_info const& cinfo = mit->second;
130 Перебор — for (auto turn_index : cinfo.turn_indices)
132   Объявляет — turn_type& turn = m_turns[turn_index];
134   Перебор — for (auto& op : turn.operations)
136     Если (op.visited.none() && op.enriched.rank == rank)
138       Вызывает op.visited.set_visited()
```

<a id="sym-1651767"></a>

## boost::geometry::detail::overlay::traversal::set_visited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 143 · function

```
void boost::geometry::detail::overlay::traversal::set_visited(turn_type & turn,turn_operation_type & op)
```

AST · строки 143–165

```
145 Если (op.operation == detail::overlay::operation_continue)
148   Цикл — for (int i = 0; i < 2; i++)
150     Объявляет — turn_operation_type& turn_op = turn.operations[i];
151     Если (turn_op.visited.none())
153       Вызывает turn_op.visited.set_visited()
157 Иначе
159   Вызывает op.visited.set_visited()
161 Если (turn.is_clustered())
163   Вызывает set_visited_in_cluster(turn.cluster_id, op.enriched.rank)
```

<a id="sym-1651768"></a>

## boost::geometry::detail::overlay::traversal::is_visited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 167 · function

```
bool boost::geometry::detail::overlay::traversal::is_visited(turn_type const &,turn_operation_type const & op,signed_size_type,int) const
```

Возвращает результат op.visited.visited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–171

```
170 Возвращает op.visited.visited()
```

<a id="sym-1651769"></a>

## boost::geometry::detail::overlay::traversal::select_source_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 174 · function

```
bool boost::geometry::detail::overlay::traversal::select_source_generic(turn_type const & turn,segment_identifier const & current,segment_identifier const & previous) const
```

AST · строки 174–197

```
178 Объявляет — turn_operation_type const& op0 = turn.operations[0];
179 Объявляет — turn_operation_type const& op1 = turn.operations[1];
181 Объявляет — bool const switch_source = op0.enriched.region_id != -1 && op0.enriched.region_id == op1.enriched.region_id;
184 Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_TRAVERSAL_SWITCH_DETECTOR)
185   Если (switch_source)
187     Операция — std::cout << "Switch source at " << &turn << std::endl
189   Иначе
191     Операция — std::cout << "DON'T SWITCH SOURCES at " << &turn << std::endl
194 Возвращает switch_source ? current.*Member != previous.*Member : current.*Member == previous.*Member
```

<a id="sym-1651770"></a>

## boost::geometry::detail::overlay::traversal::select_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 199 · function

```
bool boost::geometry::detail::overlay::traversal::select_source(turn_type const & turn,segment_identifier const & candidate_seg_id,segment_identifier const & previous_seg_id) const
```

AST · строки 199–210

```
205 Возвращает OverlayType == overlay_buffer || is_self_turn<OverlayType>(turn) ? select_source_generic<&segment_identifier::multi_index>( turn, candidate_seg_id, previous_seg_id) : select_source_generic<&segment_identifier::source_index>( turn, candidate_seg_id, previous_seg_id)
```

<a id="sym-1651771"></a>

## boost::geometry::detail::overlay::traversal::traverse_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 212 · function

```
bool boost::geometry::detail::overlay::traversal::traverse_possible(signed_size_type turn_index) const
```

AST · строки 212–226

```
214 Если (turn_index == -1)
216   Возвращает false
219 Объявляет — turn_type const& turn = m_turns[turn_index];
223 Возвращает turn.is_clustered() || turn.has(target_operation) || turn.has(operation_continue)
```

<a id="sym-1651772"></a>

## boost::geometry::detail::overlay::traversal::get_shortcut_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 228 · function

```
std::size_t boost::geometry::detail::overlay::traversal::get_shortcut_level(turn_operation_type const & op,signed_size_type start_turn_index,signed_size_type origin_turn_index,std::size_t level=1) const
```

AST · строки 228–271

```
233 Объявляет — signed_size_type next_turn_index = op.enriched.get_next_turn_index();
234 Если (next_turn_index == -1)
236   Возвращает 0
238 Если (next_turn_index == start_turn_index)
241   Возвращает 0
243 Если (next_turn_index == origin_turn_index)
246   Возвращает level
248 Если (level > 10)
251   Возвращает 0
254 Объявляет — turn_type const& next_turn = m_turns[next_turn_index];
255 Цикл — for (int i = 0; i < 2; i++)
257   Объявляет — turn_operation_type const& next_op = next_turn.operations[i];
258   Если (next_op.operation == target_operation && ! next_op.visited.finished() && ! next_op.visited.visited())
263     Если (get_shortcut_level(next_op, start_turn_index, origin_turn_index, level + 1))
266       Возвращает level + 1
270 Возвращает 0
```

<a id="sym-1651773"></a>

## boost::geometry::detail::overlay::traversal::select_cc_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 274 · function

```
bool boost::geometry::detail::overlay::traversal::select_cc_operation(turn_type const & turn,signed_size_type start_turn_index,int & selected_op_index) const
```

AST с фрагментами · строки 274–357

```
283 Объявляет — signed_size_type next[2] = {0};
284 Объявляет — bool possible[2] = {0};
285 Объявляет — bool close[2] = {0};
287 Цикл — for (int i = 0; i < 2; i++)
289   Записывает в next[i] значение turn.operations[i].enriched.get_next_turn_index()
290   Записывает в possible[i] значение traverse_possible(next[i])
291   Записывает в close[i] значение possible[i] && next[i] == start_turn_index
294 Если (close[0] != close[1])
297   Записывает в selected_op_index значение close[0] ? 0 : 1
298   Вызывает debug_traverse(turn, turn.operations[selected_op_index], "Candidate cc closing")
299   Возвращает true
302 Если (OverlayType == overlay_buffer)
304   Если (possible[0] && possible[1])
309     Объявляет — bool is_target[2] = {0};
310     Цикл — for (int i = 0; i < 2; i++)
312       Объявляет — turn_operation_type const& next_op = m_turns[next[i]].operations[i];
313       Записывает в is_target[i] значение next_op.operation == target_operation
316     Если (is_target[0] != is_target[1])
319       Записывает в selected_op_index значение is_target[0] ? 0 : 1
320       Вызывает debug_traverse(turn, turn.operations[selected_op_index], "Candidate cc target")
321       Возвращает true
326 Объявляет — static bool const is_union = target_operation == operation_union;
328 Объявляет — typename turn_operation_type::comparable_distance_type best_remaining_distance = 0;
331 Объявляет — bool result = false;
333 Цикл — for (int i = 0; i < 2; i++)
335   Если (!possible[i])
337     Переходит к следующей итерации — continue;
340   Объявляет — turn_operation_type const& op = turn.operations[i];
342   Если (! result || (is_union && op.remaining_distance > best_remaining_distance) || (!is_union && op.remaining_distance < best_remaining_distance))
346     Вызывает debug_traverse(turn, op, "First candidate cc", ! result)
347     Вызывает debug_traverse(turn, op, "Candidate cc override (remaining)", result && op.remaining_distance < best_remaining_distance)
350     Записывает в selected_op_index значение i
351     Записывает в best_remaining_distance значение op.remaining_distance
352     Записывает в result значение true
356 Возвращает result
```

<a id="sym-1651774"></a>

## boost::geometry::detail::overlay::traversal::select_noncc_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 360 · function

```
bool boost::geometry::detail::overlay::traversal::select_noncc_operation(turn_type const & turn,segment_identifier const & previous_seg_id,int & selected_op_index) const
```

AST · строки 360–382

```
364 Объявляет — bool result = false;
366 Цикл — for (int i = 0; i < 2; i++)
368   Объявляет — turn_operation_type const& op = turn.operations[i];
370   Если (op.operation == target_operation && ! op.visited.finished() && ! op.visited.visited() && (! result || select_source(turn, op.seg_id, previous_seg_id)))
375     Записывает в selected_op_index значение i
376     Вызывает debug_traverse(turn, op, "Candidate")
377     Записывает в result значение true
381 Возвращает result
```

<a id="sym-1651775"></a>

## boost::geometry::detail::overlay::traversal::select_preferred_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 385 · function

```
bool boost::geometry::detail::overlay::traversal::select_preferred_operation(turn_type const & turn,signed_size_type turn_index,signed_size_type start_turn_index,int & selected_op_index) const
```

AST · строки 385–463

```
390 Объявляет — bool option[2] = {0};
391 Объявляет — bool finishing[2] = {0};
392 Объявляет — bool preferred[2] = {0};
393 Объявляет — std::size_t shortcut_level[2] = {0};
394 Цикл — for (int i = 0; i < 2; i++)
396   Объявляет — turn_operation_type const& op = turn.operations[i];
398   Если (op.operation == target_operation && ! op.visited.finished() && ! op.visited.visited())
402     Записывает в option[i] значение true
403     Если (op.enriched.get_next_turn_index() == start_turn_index)
405       Записывает в finishing[i] значение true
407     Иначе
409       Записывает в shortcut_level[i] значение get_shortcut_level(op, start_turn_index, turn_index)
413     Если (op.enriched.prefer_start)
415       Записывает в preferred[i] значение true
420 Если (option[0] != option[1])
423   Записывает в selected_op_index значение option[0] ? 0 : 1
424   Возвращает true
427 Если (option[0] && option[1])
430   Если (finishing[0] != finishing[1])
433     Записывает в selected_op_index значение finishing[0] ? 0 : 1
434     Возвращает true
437   Если (shortcut_level[0] != shortcut_level[1])
441     Записывает в selected_op_index значение shortcut_level[0] < shortcut_level[1] ? 0 : 1
442     Возвращает true
445   Если (preferred[0] != preferred[1])
448     Записывает в selected_op_index значение preferred[0] ? 0 : 1
449     Возвращает true
453 Цикл — for (int i = 0; i < 2; i++)
455   Если (option[i])
457     Записывает в selected_op_index значение 0
458     Возвращает true
462 Возвращает false
```

<a id="sym-1651776"></a>

## boost::geometry::detail::overlay::traversal::select_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 466 · function

```
bool boost::geometry::detail::overlay::traversal::select_operation(turn_type const & turn,signed_size_type turn_index,signed_size_type start_turn_index,segment_identifier const & previous_seg_id,int & selected_op_index) const
```

AST с фрагментами · строки 466–495

```
472 Объявляет — bool result = false;
473 Записывает в selected_op_index значение -1
474 Если (turn.both(operation_continue))
476   Записывает в result значение select_cc_operation(turn, start_turn_index, selected_op_index)
479 Иначе
479   Если (OverlayType == overlay_dissolve)
481     Записывает в result значение select_preferred_operation(turn, turn_index, start_turn_index, selected_op_index)
484   Иначе
486     Записывает в result значение select_noncc_operation(turn, previous_seg_id, selected_op_index)
489 Если (result)
491   Вызывает debug_traverse(turn, turn.operations[selected_op_index], "Accepted")
494 Возвращает result
```

<a id="sym-1651777"></a>

## boost::geometry::detail::overlay::traversal::starting_operation_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 497 · function

```
int boost::geometry::detail::overlay::traversal::starting_operation_index(turn_type const & turn) const
```

AST · строки 497–507

```
499 Цикл — for (int i = 0; i < 2; i++)
501   Если (turn.operations[i].visited.started())
503     Возвращает i
506 Возвращает -1
```

<a id="sym-1651778"></a>

## boost::geometry::detail::overlay::traversal::both_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 509 · function

```
bool boost::geometry::detail::overlay::traversal::both_finished(turn_type const & turn) const
```

AST · строки 509–519

```
511 Цикл — for (int i = 0; i < 2; i++)
513   Если (! turn.operations[i].visited.finished())
515     Возвращает false
518 Возвращает true
```

<a id="sym-1651779"></a>

## boost::geometry::detail::overlay::traversal::priority_of_turn_in_cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 528 · function

```
int boost::geometry::detail::overlay::traversal::priority_of_turn_in_cluster(sort_by_side::rank_type selected_rank,typename sbs_type::rp const & ranked_point,cluster_info const & cinfo,signed_size_type start_turn_index,int start_op_index) const
```

AST с фрагментами · строки 528–573

```
533 Если (ranked_point.rank != selected_rank || ranked_point.direction != sort_by_side::dir_to)
536   Возвращает 0
539 Объявляет — auto const& turn = m_turns[ranked_point.turn_index];
540 Объявляет — auto const& op = turn.operations[ranked_point.operation_index];
543 Если (op.visited.finalized())
545   Возвращает 0
548 Если (OverlayType != overlay_dissolve)
550   Если ((op.enriched.count_left != 0 || op.enriched.count_right == 0) && cinfo.spike_count > 0)
557     Возвращает 1
561 Объявляет — bool const to_start = ranked_point.turn_index == start_turn_index;
562 Объявляет — bool const to_start_index = ranked_point.operation_index == start_op_index;
564 Объявляет — bool const next_in_same_cluster = cinfo.turn_indices.count(op.enriched.get_next_turn_index()) > 0;
568 Возвращает to_start && to_start_index ? 5 : to_start ? 4 : next_in_same_cluster ? 2 : 3
```

<a id="sym-1651780"></a>

## boost::geometry::detail::overlay::traversal::operation_from_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 576 · function

```
turn_operation_type const & boost::geometry::detail::overlay::traversal::operation_from_rank(RankedPoint const & rp) const
```

Границы Ctags · строки 576–579

```
578 Возвращает m_turns[rp.turn_index].operations[rp.operation_index]
```

<a id="sym-1651781"></a>

## boost::geometry::detail::overlay::traversal::select_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 581 · function

```
sort_by_side::rank_type boost::geometry::detail::overlay::traversal::select_rank(sbs_type const & sbs) const
```

AST · строки 581–614

```
583 Объявляет — static bool const is_intersection = target_operation == operation_intersection;
588 Объявляет — auto const& in_op = operation_from_rank(sbs.m_ranked_points.front());
590 Цикл — for (std::size_t i = 0; i < sbs.m_ranked_points.size(); i++)
592   Объявляет — auto const& rp = sbs.m_ranked_points[i];
593   Если (rp.rank == 0 || rp.direction == sort_by_side::dir_from)
595     Переходит к следующей итерации — continue;
597   Объявляет — auto const& out_op = operation_from_rank(rp);
599   Если (out_op.operation != target_operation && out_op.operation != operation_continue)
602     Переходит к следующей итерации — continue;
605   Если (in_op.enriched.region_id == out_op.enriched.region_id || (is_intersection && ! out_op.enriched.isolated))
610     Возвращает rp.rank
613 Возвращает -1
```

<a id="sym-1651782"></a>

## boost::geometry::detail::overlay::traversal::select_from_cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 616 · function

```
bool boost::geometry::detail::overlay::traversal::select_from_cluster(signed_size_type & turn_index,int & op_index,cluster_info const & cinfo,sbs_type const & sbs,signed_size_type start_turn_index,int start_op_index) const
```

AST · строки 616–643

```
620 Объявляет — sort_by_side::rank_type const selected_rank = select_rank(sbs);
622 Объявляет — int current_priority = 0;
623 Цикл — for (std::size_t i = 1; i < sbs.m_ranked_points.size(); i++)
625   Объявляет — auto const& ranked_point = sbs.m_ranked_points[i];
627   Если (ranked_point.rank > selected_rank)
629     Выходит из ближайшего цикла или switch — break;
632   Объявляет — int const priority = priority_of_turn_in_cluster(selected_rank, ranked_point, cinfo, start_turn_index, start_op_index);
635   Если (priority > current_priority)
637     Записывает в current_priority значение priority
638     Записывает в turn_index значение ranked_point.turn_index
639     Записывает в op_index значение ranked_point.operation_index
642 Возвращает current_priority > 0
```

<a id="sym-1651783"></a>

## boost::geometry::detail::overlay::traversal::analyze_ii_cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 647 · function

```
bool boost::geometry::detail::overlay::traversal::analyze_ii_cluster(signed_size_type & turn_index,int & op_index,sbs_type const & sbs) const
```

AST · строки 647–703

```
651 Объявляет — sort_by_side::rank_type const selected_rank = select_rank(sbs);
653 Если (selected_rank <= 0)
655   Возвращает false
660 Объявляет — typename turn_operation_type::comparable_distance_type min_remaining_distance = 0;
663 Объявляет — std::size_t selected_index = sbs.m_ranked_points.size();
664 Цикл — for (std::size_t i = 0; i < sbs.m_ranked_points.size(); i++)
666   Объявляет — auto const& ranked_point = sbs.m_ranked_points[i];
668   Если (ranked_point.rank > selected_rank)
670     Выходит из ближайшего цикла или switch — break;
672   Иначе
672     Если (ranked_point.rank == selected_rank)
674       Объявляет — auto const& op = operation_from_rank(ranked_point);
676       Если (op.visited.finalized())
680         Переходит к следующей итерации — continue;
683       Если (selected_index == sbs.m_ranked_points.size() || op.remaining_distance < min_remaining_distance)
687         Записывает в selected_index значение i
688         Записывает в min_remaining_distance значение op.remaining_distance
693 Если (selected_index == sbs.m_ranked_points.size())
696   Возвращает false
699 Объявляет — auto const& ranked_point = sbs.m_ranked_points[selected_index];
700 Записывает в turn_index значение ranked_point.turn_index
701 Записывает в op_index значение ranked_point.operation_index
702 Возвращает true
```

<a id="sym-1651784"></a>

## boost::geometry::detail::overlay::traversal::fill_sbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 705 · function

```
bool boost::geometry::detail::overlay::traversal::fill_sbs(sbs_type & sbs,signed_size_type turn_index,std::set<signed_size_type> const & cluster_indices,segment_identifier const & previous_seg_id) const
```

AST · строки 705–737

```
711 Перебор — for (auto cluster_turn_index : cluster_indices)
713   Объявляет — turn_type const& cluster_turn = m_turns[cluster_turn_index];
714   Если (cluster_turn.discarded)
717     Переходит к следующей итерации — continue;
720   Цикл — for (int i = 0; i < 2; i++)
722     Вызывает sbs.add(cluster_turn, cluster_turn.operations[i], cluster_turn_index, i, previous_seg_id, m_geometry1, m_geometry2, cluster_turn_index == turn_index)
730 Если (! sbs.has_origin())
732   Возвращает false
734 Объявляет — turn_type const& turn = m_turns[turn_index];
735 Вызывает sbs.apply(turn.point)
736 Возвращает true
```

<a id="sym-1651785"></a>

## boost::geometry::detail::overlay::traversal::select_turn_from_cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 740 · function

```
bool boost::geometry::detail::overlay::traversal::select_turn_from_cluster(signed_size_type & turn_index,int & op_index,signed_size_type start_turn_index,int start_op_index,segment_identifier const & previous_seg_id) const
```

AST с фрагментами · строки 740–784

```
745 Объявляет — bool const is_union = target_operation == operation_union;
747 Объявляет — turn_type const& turn = m_turns[turn_index];
748 Вызывает BOOST_ASSERT(turn.is_clustered())
750 Объявляет — auto mit = m_clusters.find(turn.cluster_id);
751 Вызывает BOOST_ASSERT(mit != m_clusters.end())
753 Объявляет — cluster_info const& cinfo = mit->second;
755 Объявляет — sbs_type sbs(m_strategy);
757 Если (! fill_sbs(sbs, turn_index, cinfo.turn_indices, previous_seg_id))
759   Возвращает false
762 Фрагмент с неоднозначным синтаксисом — if
762 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (is_union)
783 Возвращает select_from_cluster(turn_index, op_index, cinfo, sbs, start_turn_index, start_op_index)
```

<a id="sym-1651786"></a>

## boost::geometry::detail::overlay::traversal::analyze_ii_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 790 · function

```
bool boost::geometry::detail::overlay::traversal::analyze_ii_intersection(signed_size_type & turn_index,int & op_index,turn_type const & current_turn,segment_identifier const & previous_seg_id)
```

AST · строки 790–814

```
794 Объявляет — sbs_type sbs(m_strategy);
797 Цикл — for (int i = 0; i < 2; i++)
799   Вызывает sbs.add(current_turn, current_turn.operations[i], turn_index, i, previous_seg_id, m_geometry1, m_geometry2, true)
806 Если (! sbs.has_origin())
808   Возвращает false
811 Вызывает sbs.apply(current_turn.point)
813 Возвращает analyze_ii_cluster(turn_index, op_index, sbs)
```

<a id="sym-1651787"></a>

## boost::geometry::detail::overlay::traversal::change_index_for_self_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 816 · function

```
void boost::geometry::detail::overlay::traversal::change_index_for_self_turn(signed_size_type & to_vertex_index,turn_type const & start_turn,turn_operation_type const & start_op,int start_op_index) const
```

AST с фрагментами · строки 816–874

```
821 Если (OverlayType != overlay_buffer && OverlayType != overlay_dissolve)
824   Завершает вызов без значения
826 Иначе
828   Объявляет — const bool allow_uu = OverlayType != overlay_buffer;
848   Объявляет — turn_operation_type const& other_op = start_turn.operations[1 - start_op_index];
851   Объявляет — bool const correct = (allow_uu || ! start_turn.both(operation_union)) && start_op.seg_id.source_index == other_op.seg_id.source_index && start_op.seg_id.multi_index == other_op.seg_id.multi_index && start_op.seg_id.ring_index == other_op.seg_id.ring_index && start_op.seg_id.segment_index == to_vertex_index;
858   Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_TRAVERSE)
859     Операция — std::cout << " WARNING: self-buffer " << " correct=" << correct << " turn=" << operation_char(start_turn.operations[0].operation) << operation_char(start_turn.operations[1].operation) << " start=" << start_op.seg_id.segment_index << " from=" << to_vertex_index << " to=" << other_op.enriched.travels_to_vertex_index << std::endl
869   Если (correct)
871     Записывает в to_vertex_index значение other_op.enriched.travels_to_vertex_index
```

<a id="sym-1651788"></a>

## boost::geometry::detail::overlay::traversal::select_turn_from_enriched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 876 · function

```
bool boost::geometry::detail::overlay::traversal::select_turn_from_enriched(signed_size_type & turn_index,segment_identifier & previous_seg_id,signed_size_type & to_vertex_index,signed_size_type start_turn_index,int start_op_index,turn_type const & previous_turn,turn_operation_type const & previous_op,bool is_start) const
```

AST · строки 876–915

```
885 Записывает в to_vertex_index значение -1
887 Если (previous_op.enriched.next_ip_index < 0)
890   Если (previous_op.enriched.travels_to_vertex_index < 0 || previous_op.enriched.travels_to_ip_index < 0)
893     Возвращает false
896   Записывает в to_vertex_index значение previous_op.enriched.travels_to_vertex_index
898   Если (is_start && previous_op.enriched.travels_to_ip_index == start_turn_index)
901     Вызывает change_index_for_self_turn(to_vertex_index, previous_turn, previous_op, start_op_index)
905   Записывает в turn_index значение previous_op.enriched.travels_to_ip_index
906   Записывает в previous_seg_id значение previous_op.seg_id
908 Иначе
911   Записывает в turn_index значение previous_op.enriched.next_ip_index
912   Записывает в previous_seg_id значение previous_op.seg_id
914 Возвращает true
```

<a id="sym-1651789"></a>

## boost::geometry::detail::overlay::traversal::select_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal.hpp, строка 917 · function

```
bool boost::geometry::detail::overlay::traversal::select_turn(signed_size_type start_turn_index,int start_op_index,signed_size_type & turn_index,int & op_index,int previous_op_index,signed_size_type previous_turn_index,segment_identifier const & previous_seg_id,bool is_start,bool has_points)
```

AST с фрагментами · строки 917–1000

```
925 Объявляет — turn_type const& current_turn = m_turns[turn_index];
927 Объявляет — bool const back_at_start_cluster = has_points && current_turn.is_clustered() && m_turns[start_turn_index].cluster_id == current_turn.cluster_id;
931 Если (target_operation == operation_intersection)
935   Если (has_points && (turn_index == start_turn_index || back_at_start_cluster))
938     Записывает в turn_index значение start_turn_index
939     Записывает в op_index значение start_op_index
940     Возвращает true
943   Если (! current_turn.is_clustered() && current_turn.both(operation_intersection) && analyze_ii_intersection(turn_index, op_index, current_turn, previous_seg_id))
948     Возвращает true
951 Иначе
951   Если (turn_index == start_turn_index || back_at_start_cluster)
955     Объявляет — auto const& current_op = current_turn.operations[op_index];
956     Объявляет — signed_size_type const next_turn_index = current_op.enriched.get_next_turn_index();
957     Объявляет — bool const to_other_turn = next_turn_index >= 0 && m_turns[next_turn_index].cluster_id != current_turn.cluster_id;
958     Если (! to_other_turn)
961       Записывает в turn_index значение start_turn_index
962       Записывает в op_index значение start_op_index
963       Возвращает true
967 Если (current_turn.is_clustered())
969   Если (! select_turn_from_cluster(turn_index, op_index, start_turn_index, start_op_index, previous_seg_id))
972     Возвращает false
975   Если (is_start && turn_index == previous_turn_index)
977     Записывает в op_index значение previous_op_index
980 Иначе
982   Записывает в op_index значение starting_operation_index(current_turn)
983   Если (op_index == -1)
985     Если (both_finished(current_turn))
987       Возвращает false
990     Если (! select_operation(current_turn, turn_index, start_turn_index, previous_seg_id, op_index))
995       Возвращает false
999 Возвращает true
```

<a id="sym-1651790"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::traversal_ring_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 68 · function

```
boost::geometry::detail::overlay::traversal_ring_creator::traversal_ring_creator(Geometry1 const & geometry1,Geometry2 const & geometry2,Turns & turns,TurnInfoMap & turn_info_map,Clusters const & clusters,Strategy const & strategy,Visitor & visitor)
```

AST · строки 68–83

```
73 Инициализирует — : m_trav(geometry1, geometry2, turns, clusters, strategy, visitor) , m_geometry1(geometry1) , m_geometry2(geometry2) , m_turns(turns) , m_turn_info_map(turn_info_map) , m_clusters(clusters) , m_strategy(strategy) , m_visitor(visitor)
82 Пустое тело функции.
```

<a id="sym-1651791"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::travel_to_next_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 86 · function

```
traverse_error_type boost::geometry::detail::overlay::traversal_ring_creator::travel_to_next_turn(signed_size_type start_turn_index,int start_op_index,signed_size_type & turn_index,int & op_index,Ring & current_ring,bool is_start)
```

AST · строки 86–170

```
93 Объявляет — int const previous_op_index = op_index;
94 Объявляет — signed_size_type const previous_turn_index = turn_index;
95 Объявляет — turn_type& previous_turn = m_turns[turn_index];
96 Объявляет — turn_operation_type& previous_op = previous_turn.operations[op_index];
97 Объявляет — segment_identifier previous_seg_id;
99 Объявляет — signed_size_type to_vertex_index = -1;
100 Если (! m_trav.select_turn_from_enriched(turn_index, previous_seg_id, to_vertex_index, start_turn_index, start_op_index, previous_turn, previous_op, is_start))
104   Возвращает is_start ? traverse_error_no_next_ip_at_start : traverse_error_no_next_ip
108 Если (to_vertex_index >= 0)
110   Если (previous_op.seg_id.source_index == 0)
112     Вызывает geometry::copy_segments<Reverse1>(m_geometry1, previous_op.seg_id, to_vertex_index, m_strategy, current_ring)
116   Иначе
118     Вызывает geometry::copy_segments<Reverse2>(m_geometry2, previous_op.seg_id, to_vertex_index, m_strategy, current_ring)
124 Если (m_turns[turn_index].discarded)
126   Возвращает is_start ? traverse_error_dead_end_at_start : traverse_error_dead_end
131 Если (is_start)
134   Вызывает previous_op.visited.set_started()
135   Вызывает m_visitor.visit_traverse(m_turns, previous_turn, previous_op, "Start")
138 Если (! m_trav.select_turn(start_turn_index, start_op_index, turn_index, op_index, previous_op_index, previous_turn_index, previous_seg_id, is_start, boost::size(current_ring) > 1))
143   Возвращает is_start ? traverse_error_no_next_ip_at_start : traverse_error_no_next_ip
150 Объявляет — turn_type const& current_turn = m_turns[turn_index];
151 Объявляет — turn_operation_type const& op = current_turn.operations[op_index];
152 Если (op.visited.finalized() || m_trav.is_visited(current_turn, op, turn_index, op_index))
155   Возвращает traverse_error_visit_again
160 Объявляет — turn_type& current_turn = m_turns[turn_index];
161 Объявляет — turn_operation_type& op = current_turn.operations[op_index];
162 Вызывает detail::overlay::append_no_collinear(current_ring, current_turn.point, m_strategy)
166 Вызывает m_trav.set_visited(current_turn, op)
167 Вызывает m_visitor.visit_traverse(m_turns, current_turn, op, "Visit")
169 Возвращает traverse_error_none
```

<a id="sym-1651792"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 173 · function

```
traverse_error_type boost::geometry::detail::overlay::traversal_ring_creator::traverse(Ring & ring,signed_size_type start_turn_index,int start_op_index)
```

AST · строки 173–249

```
176 Объявляет — turn_type const& start_turn = m_turns[start_turn_index];
177 Объявляет — turn_operation_type& start_op = m_turns[start_turn_index].operations[start_op_index];
179 Вызывает detail::overlay::append_no_collinear(ring, start_turn.point, m_strategy)
182 Объявляет — signed_size_type current_turn_index = start_turn_index;
183 Объявляет — int current_op_index = start_op_index;
185 Объявляет — traverse_error_type error = travel_to_next_turn(start_turn_index, start_op_index, current_turn_index, current_op_index, ring, true);
190 Если (error != traverse_error_none)
194   Возвращает error
197 Если (current_turn_index == start_turn_index)
199   Вызывает start_op.visited.set_finished()
200   Вызывает m_visitor.visit_traverse(m_turns, m_turns[current_turn_index], start_op, "Early finish")
201   Возвращает traverse_error_none
204 Если (start_turn.is_clustered())
206   Объявляет — turn_type& turn = m_turns[current_turn_index];
207   Объявляет — turn_operation_type& op = turn.operations[current_op_index];
208   Если (turn.cluster_id == start_turn.cluster_id && op.enriched.get_next_turn_index() == start_turn_index)
211     Вызывает op.visited.set_finished()
212     Вызывает m_visitor.visit_traverse(m_turns, m_turns[current_turn_index], start_op, "Early finish (cluster)")
213     Возвращает traverse_error_none
217 Объявляет — std::size_t const max_iterations = 2 + 2 * m_turns.size();
218 Цикл — for (std::size_t i = 0; i <= max_iterations; i++)
230   Записывает в error значение travel_to_next_turn(start_turn_index, start_op_index, current_turn_index, current_op_index, ring, false)
234   Если (error != traverse_error_none)
236     Возвращает error
239   Если (current_turn_index == start_turn_index && current_op_index == start_op_index)
242     Вызывает start_op.visited.set_finished()
243     Вызывает m_visitor.visit_traverse(m_turns, start_turn, start_op, "Finish")
244     Возвращает traverse_error_none
248 Возвращает traverse_error_endless_loop
```

<a id="sym-1651793"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::traverse_with_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 252 · function

```
void boost::geometry::detail::overlay::traversal_ring_creator::traverse_with_operation(turn_type const & start_turn,std::size_t turn_index,int op_index,Rings & rings,std::size_t & finalized_ring_size,typename Backtrack::state_type & state)
```

AST · строки 252–302

```
257 Операция — using ring_type = typename boost::range_value<Rings>::type;
259 Объявляет — turn_operation_type const& start_op = start_turn.operations[op_index];
261 Если (! start_op.visited.none() || ! start_op.enriched.startable || start_op.visited.rejected() || ! (start_op.operation == target_operation || start_op.operation == detail::overlay::operation_continue))
267   Завершает вызов без значения
270 Объявляет — ring_type ring;
271 Объявляет — traverse_error_type traverse_error = traverse(ring, turn_index, op_index);
273 Если (traverse_error == traverse_error_none)
275   Вызывает remove_spikes_at_closure(ring, m_strategy)
276   Вызывает fix_closure(ring, m_strategy)
278   Объявляет — std::size_t const min_num_points = core_detail::closure::minimum_ring_size < geometry::closure<ring_type>::value >::value;
284   Если (geometry::num_points(ring) >= min_num_points)
286     Вызывает rings.push_back(ring)
288     Вызывает m_trav.finalize_visit_info(m_turn_info_map)
289     Операция — finalized_ring_size++
292 Иначе
294   Вызывает Backtrack::apply(finalized_ring_size, rings, ring, m_turns, start_turn, m_turns[turn_index].operations[op_index], traverse_error, m_geometry1, m_geometry2, m_strategy, state, m_visitor)
```

<a id="sym-1651794"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::get_operation_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 304 · function

```
int boost::geometry::detail::overlay::traversal_ring_creator::get_operation_index(turn_type const & turn) const
```

AST · строки 304–319

```
311 Объявляет — static const bool is_union = operation_from_overlay<OverlayType>::value == operation_union;
314 Объявляет — turn_operation_type const& op0 = turn.operations[0];
315 Объявляет — turn_operation_type const& op1 = turn.operations[1];
316 Возвращает op0.remaining_distance <= op1.remaining_distance ? (is_union ? 1 : 0) : (is_union ? 0 : 1)
```

<a id="sym-1651795"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::iterate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 322 · function

```
void boost::geometry::detail::overlay::traversal_ring_creator::iterate(Rings & rings,std::size_t & finalized_ring_size,typename Backtrack::state_type & state)
```

AST · строки 322–359

```
325 Объявляет — auto do_iterate = [&](int phase) { for (std::size_t turn_index = 0; turn_index < m_turns.size(); ++turn_index) { turn_type const& turn = m_turns[turn_index]; if (turn.discarded || turn.blocked() || (phase == 0 && turn.is_clustered())) { // Skip discarded and blocked turns continue; } if (turn.both(operation_continue)) { traverse_with_operation(turn, turn_index, get_operation_index(turn), rings, finalized_ring_size, state); } else { for (int op_index = 0; op_index < 2; op_index++) { traverse_with_operation(turn, turn_index, op_index, rings, finalized_ring_size, state); } } } };
355 Вызывает do_iterate(0)
358 Вызывает do_iterate(1)
```

<a id="sym-1651796"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::iterate::__anonb37f0b090102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 326 · function

```
boost::geometry::detail::overlay::traversal_ring_creator::iterate::__anonb37f0b090102(int phase)
```

Лямбда AST · строки 326–352

```
325 Захват лямбды — [&]
327 Цикл — for (std::size_t turn_index = 0; turn_index < m_turns.size(); ++turn_index)
329   Объявляет — turn_type const& turn = m_turns[turn_index];
331   Если (turn.discarded || turn.blocked() || (phase == 0 && turn.is_clustered()))
334     Переходит к следующей итерации — continue;
337   Если (turn.both(operation_continue))
339     Вызывает traverse_with_operation(turn, turn_index, get_operation_index(turn), rings, finalized_ring_size, state)
343   Иначе
345     Цикл — for (int op_index = 0; op_index < 2; op_index++)
347       Вызывает traverse_with_operation(turn, turn_index, op_index, rings, finalized_ring_size, state)
```

<a id="sym-1651797"></a>

## boost::geometry::detail::overlay::traversal_ring_creator::iterate_with_preference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_ring_creator.hpp, строка 362 · function

```
void boost::geometry::detail::overlay::traversal_ring_creator::iterate_with_preference(std::size_t phase,Rings & rings,std::size_t & finalized_ring_size,typename Backtrack::state_type & state)
```

AST · строки 362–408

```
366 Цикл — for (std::size_t turn_index = 0; turn_index < m_turns.size(); ++turn_index)
368   Объявляет — turn_type const& turn = m_turns[turn_index];
370   Если (turn.discarded || turn.blocked())
373     Переходит к следующей итерации — continue;
376   Объявляет — turn_operation_type const& op0 = turn.operations[0];
377   Объявляет — turn_operation_type const& op1 = turn.operations[1];
379   Если (phase == 0)
381     Если (! op0.enriched.prefer_start && ! op1.enriched.prefer_start)
384       Переходит к следующей итерации — continue;
388   Если (turn.both(operation_continue))
390     Вызывает traverse_with_operation(turn, turn_index, get_operation_index(turn), rings, finalized_ring_size, state)
394   Иначе
396     Объявляет — bool const forward = op0.enriched.prefer_start;
398     Объявляет — int op_index = forward ? 0 : 1;
399     Объявляет — int const increment = forward ? 1 : -1;
401     Цикл — for (int i = 0; i < 2; i++, op_index += increment)
403       Вызывает traverse_with_operation(turn, turn_index, op_index, rings, finalized_ring_size, state)
```

<a id="sym-1651798"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::traversal_switch_detector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 138 · function

```
boost::geometry::detail::overlay::traversal_switch_detector::traversal_switch_detector(Geometry1 const & geometry1,Geometry2 const & geometry2,Turns & turns,Clusters const & clusters,Visitor & visitor)
```

AST · строки 138–148

```
142 Инициализирует — : m_geometry1(geometry1) , m_geometry2(geometry2) , m_turns(turns) , m_clusters(clusters) , m_visitor(visitor)
147 Пустое тело функции.
```

<a id="sym-1651799"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::one_connection_to_another_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 150 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::one_connection_to_another_region(region_properties const & region) const
```

AST · строки 150–167

```
161 Если (region.connected_region_counts.size() == 1)
163   Объявляет — auto const& cprop = region.connected_region_counts.begin()->second;
164   Возвращает cprop.count <= 1
166 Возвращает region.connected_region_counts.empty()
```

<a id="sym-1651800"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::multiple_connections_to_one_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 170 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::multiple_connections_to_one_region(region_properties const & region) const
```

AST · строки 170–190

```
184 Если (region.connected_region_counts.size() == 1)
186   Объявляет — auto const& cprop = region.connected_region_counts.begin()->second;
187   Возвращает cprop.count > 1
189 Возвращает false
```

<a id="sym-1651801"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::one_connection_to_multiple_regions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 192 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::one_connection_to_multiple_regions(region_properties const & region) const
```

AST · строки 192–225

```
203 Объявляет — bool first = true;
204 Объявляет — signed_size_type first_turn_id = 0;
205 Перебор — for (auto const& key_val : region.connected_region_counts)
207   Объявляет — auto const& cprop = key_val.second;
209   Если (cprop.count != 1)
211     Возвращает false
213   Объявляет — auto const unique_turn_id = *cprop.unique_turn_ids.begin();
214   Если (first)
216     Записывает в first_turn_id значение unique_turn_id
217     Записывает в first значение false
219   Иначе
219     Если (first_turn_id != unique_turn_id)
221       Возвращает false
224 Возвращает true
```

<a id="sym-1651802"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::ii_turn_connects_two_regions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 227 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::ii_turn_connects_two_regions(region_properties const & region,region_properties const & connected_region,signed_size_type turn_index) const
```

AST · строки 227–242

```
231 Объявляет — turn_type const& turn = m_turns[turn_index];
232 Если (! turn.both(operation_intersection))
234   Возвращает false
237 Объявляет — signed_size_type const id0 = turn.operations[0].enriched.region_id;
238 Объявляет — signed_size_type const id1 = turn.operations[1].enriched.region_id;
240 Возвращает (id0 == region.region_id && id1 == connected_region.region_id) || (id1 == region.region_id && id0 == connected_region.region_id)
```

<a id="sym-1651803"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::isolated_multiple_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 245 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::isolated_multiple_connection(region_properties const & region,region_properties const & connected_region) const
```

AST · строки 245–294

```
248 Если (connected_region.isolated != isolation_multiple)
250   Возвращает false
254 Объявляет — set_type turn_ids = region.unique_turn_ids;
255 Перебор — for (auto turn_id : connected_region.unique_turn_ids)
257   Вызывает turn_ids.erase(turn_id)
261 Если (turn_ids.size() != 1)
263   Возвращает false
266 Перебор — for (auto id_or_index : connected_region.unique_turn_ids)
268   Если (id_or_index >= 0)
270     Если (! ii_turn_connects_two_regions(region, connected_region, id_or_index))
272       Возвращает false
275   Иначе
277     Объявляет — signed_size_type const cluster_id = -id_or_index;
278     Объявляет — auto it = m_clusters.find(cluster_id);
279     Если (it != m_clusters.end())
281       Объявляет — cluster_info const& cinfo = it->second;
282       Перебор — for (auto turn_index : cinfo.turn_indices)
284         Если (! ii_turn_connects_two_regions(region, connected_region, turn_index))
286           Возвращает false
293 Возвращает true
```

<a id="sym-1651804"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::has_only_isolated_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 296 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::has_only_isolated_children(region_properties const & region) const
```

AST · строки 296–343

```
298 Объявляет — bool first_with_turn = true;
299 Объявляет — signed_size_type first_turn_id = 0;
301 Перебор — for (auto const& key_val : region.connected_region_counts)
303   Объявляет — signed_size_type const region_id = key_val.first;
304   Объявляет — connection_properties const& cprop = key_val.second;
306   Объявляет — auto mit = m_connected_regions.find(region_id);
307   Если (mit == m_connected_regions.end())
310     Возвращает false
313   Объявляет — region_properties const& connected_region = mit->second;
315   Если (cprop.count != 1)
318     Если (! isolated_multiple_connection(region, connected_region))
320       Возвращает false
324   Если (connected_region.isolated != isolation_yes && connected_region.isolated != isolation_multiple)
327     Объявляет — signed_size_type const unique_turn_id = *cprop.unique_turn_ids.begin();
328     Если (first_with_turn)
330       Записывает в first_turn_id значение unique_turn_id
331       Записывает в first_with_turn значение false
333     Иначе
333       Если (first_turn_id != unique_turn_id)
335         Возвращает false
342 Возвращает true
```

<a id="sym-1651805"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::get_isolated_regions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 345 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::get_isolated_regions()
```

AST · строки 345–387

```
351 Перебор — for (auto& key_val : m_connected_regions)
353   Объявляет — region_properties& properties = key_val.second;
354   Если (one_connection_to_another_region(properties))
356     Записывает в properties.isolated значение isolation_yes
358   Иначе
358     Если (multiple_connections_to_one_region(properties))
360       Записывает в properties.isolated значение isolation_multiple
362     Иначе
362       Если (one_connection_to_multiple_regions(properties))
364         Записывает в properties.isolated значение isolation_yes
370 Объявляет — std::size_t defensive_check = 0;
371 Объявляет — bool changed = true;
372 Цикл с условием — while (changed && defensive_check++ < m_connected_regions.size())
374   Записывает в changed значение false
375   Перебор — for (auto& key_val : m_connected_regions)
377     Объявляет — region_properties& properties = key_val.second;
379     Если (properties.isolated == isolation_no && has_only_isolated_children(properties))
382       Записывает в properties.isolated значение isolation_yes
383       Записывает в changed значение true
```

<a id="sym-1651806"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::assign_isolation_to_enriched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 389 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::assign_isolation_to_enriched()
```

AST · строки 389–434

```
391 Перебор — for (turn_type& turn : m_turns)
393   Объявляет — constexpr auto order1 = geometry::point_order<Geometry1>::value;
394   Объявляет — constexpr bool reverse1 = (order1 == boost::geometry::counterclockwise) ? ! Reverse1 : Reverse1;
397   Объявляет — constexpr auto order2 = geometry::point_order<Geometry2>::value;
398   Объявляет — constexpr bool reverse2 = (order2 == boost::geometry::counterclockwise) ? ! Reverse2 : Reverse2;
404   Объявляет — bool const reverseMeaningInTurn = (reverse1 || reverse2) && ! turn.is_self() && ! turn.is_clustered() && uu_or_ii(turn) && turn.operations[0].enriched.region_id != turn.operations[1].enriched.region_id;
412   Перебор — for (auto& op : turn.operations)
414     Объявляет — auto mit = m_connected_regions.find(op.enriched.region_id);
415     Если (mit != m_connected_regions.end())
417       Объявляет — bool const reverseMeaningInOp = reverseMeaningInTurn && ((op.seg_id.source_index == 0 && reverse1) || (op.seg_id.source_index == 1 && reverse2));
426       Объявляет — region_properties const& prop = mit->second;
427       Записывает в op.enriched.isolated значение reverseMeaningInOp ? false : prop.isolated == isolation_yes
```

<a id="sym-1651807"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::assign_region_ids_to_enriched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 436 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::assign_region_ids_to_enriched()
```

AST · строки 436–462

```
438 Перебор — for (auto const& key_val : m_turns_per_ring)
440   Объявляет — ring_identifier const& ring_id = key_val.first;
441   Объявляет — merged_ring_properties const& properties = key_val.second;
443   Перебор — for (auto turn_index : properties.turn_indices)
445     Объявляет — turn_type& turn = m_turns[turn_index];
447     Если (! acceptable(turn))
450       Переходит к следующей итерации — continue;
453     Перебор — for (auto& op : turn.operations)
455       Если (ring_id_by_seg_id(op.seg_id) == ring_id)
457         Записывает в op.enriched.region_id значение properties.region_id
```

<a id="sym-1651808"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::assign_connected_regions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 464 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::assign_connected_regions()
```

AST · строки 464–507

```
466 Цикл — for (std::size_t turn_index = 0; turn_index < m_turns.size(); ++turn_index)
468   Объявляет — turn_type const& turn = m_turns[turn_index];
470   Объявляет — signed_size_type const unique_turn_id = turn.is_clustered() ? -turn.cluster_id : turn_index;
473   Объявляет — signed_size_type const& id0 = turn.operations[0].enriched.region_id;
474   Объявляет — signed_size_type const& id1 = turn.operations[1].enriched.region_id;
477   Если (id0 != -1)
479     Записывает в m_connected_regions[id0].region_id значение id0
480     Вызывает m_connected_regions[id0].unique_turn_ids.insert(unique_turn_id)
482   Если (id1 != -1 && id0 != id1)
484     Записывает в m_connected_regions[id1].region_id значение id1
485     Вызывает m_connected_regions[id1].unique_turn_ids.insert(unique_turn_id)
488   Если (id0 != id1 && id0 != -1 && id1 != -1)
491     Объявляет — connection_properties& prop0 = m_connected_regions[id0].connected_region_counts[id1];
492     Объявляет — connection_properties& prop1 = m_connected_regions[id1].connected_region_counts[id0];
495     Если (prop0.unique_turn_ids.count(unique_turn_id) == 0)
497       Операция — prop0.count++
498       Вызывает prop0.unique_turn_ids.insert(unique_turn_id)
500     Если (prop1.unique_turn_ids.count(unique_turn_id) == 0)
502       Операция — prop1.count++
503       Вызывает prop1.unique_turn_ids.insert(unique_turn_id)
```

<a id="sym-1651809"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::acceptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 509 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::acceptable(turn_type const & turn) const
```

AST · строки 509–515

```
514 Возвращает ! turn.discarded && ! turn.both(operation_blocked)
```

<a id="sym-1651810"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::uu_or_ii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 517 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::uu_or_ii(turn_type const & turn) const
```

AST · строки 517–520

```
519 Возвращает turn.both(operation_union) || turn.both(operation_intersection)
```

<a id="sym-1651811"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::connects_same_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 522 · function

```
bool boost::geometry::detail::overlay::traversal_switch_detector::connects_same_region(turn_type const & turn) const
```

AST с фрагментами · строки 522–550

```
524 Если (! acceptable(turn))
526   Возвращает false
529 Если (! turn.is_clustered())
532   Возвращает ! uu_or_ii(turn)
535 Если (target_operation == operation_union)
539   Возвращает turn.operations[0].enriched.zone == turn.operations[1].enriched.zone
542 Иначе
547   Возвращает ! (turn.both(operation_intersection) || turn.combination(operation_intersection, operation_union))
```

<a id="sym-1651812"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::create_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 552 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::create_region(signed_size_type & new_region_id,ring_identifier const & ring_id,merged_ring_properties & properties,signed_size_type region_id=-1)
```

AST · строки 552–595

```
555 Если (properties.region_id > 0)
558   Завершает вызов без значения
562 Если (region_id == -1)
564   Записывает в region_id значение new_region_id++
568 Записывает в properties.region_id значение region_id
570 Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_TRAVERSAL_SWITCH_DETECTOR)
571   Операция — std::cout << " ADD " << ring_id << " TO REGION " << region_id << std::endl
575 Перебор — for (auto turn_index : properties.turn_indices)
577   Объявляет — turn_type const& turn = m_turns[turn_index];
578   Если (! connects_same_region(turn))
581     Переходит к следующей итерации — continue;
586   Перебор — for (auto const& op : turn.operations)
588     Объявляет — ring_identifier connected_ring_id = ring_id_by_seg_id(op.seg_id);
589     Если (connected_ring_id != ring_id)
591       Вызывает propagate_region(new_region_id, connected_ring_id, region_id)
```

<a id="sym-1651813"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::propagate_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 597 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::propagate_region(signed_size_type & new_region_id,ring_identifier const & ring_id,signed_size_type region_id)
```

AST · строки 597–605

```
600 Объявляет — auto it = m_turns_per_ring.find(ring_id);
601 Если (it != m_turns_per_ring.end())
603   Вызывает create_region(new_region_id, ring_id, it->second, region_id)
```

<a id="sym-1651814"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::debug_show_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 608 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::debug_show_results()
```

AST · строки 608–674

```
610 Объявляет — auto isolation_to_string = [](isolation_type const& iso) -> std::string { switch(iso) { case isolation_no : return "no"; case isolation_yes : return "yes"; case isolation_multiple : return "multiple"; } return "error"; };
620 Объявляет — auto set_to_string = [](auto const& s) -> std::string { std::ostringstream result; for (auto item : s) { result << " " << item; } return result.str(); };
627 Перебор — for (auto const& kv : m_connected_regions)
629   Объявляет — auto const& prop = kv.second;
631   Объявляет — std::ostringstream sub;
632   Операция — sub << "[turns" << set_to_string(prop.unique_turn_ids) << "] regions"
634   Перебор — for (auto const& kvs : prop.connected_region_counts)
636     Операция — sub << " { " << kvs.first << " : via [" << set_to_string(kvs.second.unique_turn_ids) << " ] }"
641   Операция — std::cout << "REGION " << prop.region_id << " " << isolation_to_string(prop.isolated) << " " << sub.str() << std::endl
647 Цикл — for (std::size_t turn_index = 0; turn_index < m_turns.size(); ++turn_index)
649   Объявляет — turn_type const& turn = m_turns[turn_index];
651   Если (uu_or_ii(turn) && ! turn.is_clustered())
653     Операция — std::cout << (turn.both(operation_union) ? "UU" : "II") << " " << turn_index << " (" << geometry::get<0>(turn.point) << ", " << geometry::get<1>(turn.point) << ")" << " -> " << std::boolalpha << " [" << turn.operations[0].seg_id.source_index << "/" << turn.operations[1].seg_id.source_index << "] " << "(" << turn.operations[0].enriched.region_id << " " << turn.operations[0].enriched.isolated << ") / (" << turn.operations[1].enriched.region_id << " " << turn.operations[1].enriched.isolated << ")" << std::endl
668 Перебор — for (auto const& key_val : m_clusters)
670   Объявляет — cluster_info const& cinfo = key_val.second;
671   Операция — std::cout << "CL RESULT " << key_val.first << " -> " << cinfo.open_count << std::endl
```

<a id="sym-1651815"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::debug_show_results::__anon61891a550102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 611 · function

```
std::string boost::geometry::detail::overlay::traversal_switch_detector::debug_show_results::__anon61891a550102(isolation_type const& iso)
```

Лямбда AST · строки 611–619

```
610 Захват лямбды — []
612 Выбор ветви — switch(iso)
614   Ветка isolation_no
614     Возвращает "no"
615   Ветка isolation_yes
615     Возвращает "yes"
616   Ветка isolation_multiple
616     Возвращает "multiple"
618 Возвращает "error"
```

<a id="sym-1651816"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::debug_show_results::__anon61891a550202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 621 · function

```
std::string boost::geometry::detail::overlay::traversal_switch_detector::debug_show_results::__anon61891a550202(auto const& s)
```

Лямбда AST · строки 621–625

```
620 Захват лямбды — []
622 Объявляет — std::ostringstream result;
623 Перебор — for (auto item : s)
623   Операция — result << " " << item
624 Возвращает result.str()
```

<a id="sym-1651817"></a>

## boost::geometry::detail::overlay::traversal_switch_detector::iterate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traversal_switch_detector.hpp, строка 677 · function

```
void boost::geometry::detail::overlay::traversal_switch_detector::iterate()
```

AST с фрагментами · строки 677–728

```
679 Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_TRAVERSAL_SWITCH_DETECTOR)
680   Операция — std::cout << "BEGIN SWITCH DETECTOR (region_ids and isolation)" << (Reverse1 ? " REVERSE_1" : "") << (Reverse2 ? " REVERSE_2" : "") << std::endl
687 Вызывает m_turns_per_ring.clear()
688 Вызывает m_connected_regions.clear()
690 Цикл — for (std::size_t turn_index = 0; turn_index < m_turns.size(); ++turn_index)
692   Объявляет — turn_type const& turn = m_turns[turn_index];
694   Если (target_operation == operation_intersection)
696     Если (turn.discarded)
699       Переходит к следующей итерации — continue;
703   Перебор — for (auto const& op : turn.operations)
705     Вызывает m_turns_per_ring[ring_id_by_seg_id(op.seg_id)].turn_indices.insert(turn_index)
711 Объявляет — signed_size_type new_region_id = 1;
712 Перебор — for (auto& key_val : m_turns_per_ring)
714   Вызывает create_region(new_region_id, key_val.first, key_val.second)
717 Вызывает assign_region_ids_to_enriched()
718 Вызывает assign_connected_regions()
719 Вызывает get_isolated_regions()
720 Вызывает assign_isolation_to_enriched()
723 Ветка препроцессора — #if defined(BOOST_GEOMETRY_DEBUG_TRAVERSAL_SWITCH_DETECTOR)
724   Операция — std::cout << "END SWITCH DETECTOR" << std::endl
725   Вызывает debug_show_results()
```

<a id="sym-1651818"></a>

## boost::geometry::detail::overlay::traverse::reset_visits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traverse.hpp, строка 49 · function

```
void boost::geometry::detail::overlay::traverse::reset_visits(Turns & turns)
```

AST · строки 49–58

```
51 Перебор — for (auto& turn : turns)
53   Перебор — for (auto& op : turn.operations)
55     Вызывает op.visited.reset()
```

<a id="sym-1651819"></a>

## boost::geometry::detail::overlay::traverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/traverse.hpp, строка 71 · function

```
void boost::geometry::detail::overlay::traverse::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,IntersectionStrategy const & intersection_strategy,Turns & turns,Rings & rings,TurnInfoMap & turn_info_map,Clusters & clusters,Visitor & visitor)
```

AST · строки 71–107

```
79 Объявляет — traversal_switch_detector < Reverse1, Reverse2, OverlayType, Geometry1, Geometry2, Turns, Clusters, Visitor > switch_detector(geometry1, geometry2, turns, clusters, visitor);
88 Вызывает switch_detector.iterate()
89 Вызывает reset_visits(turns)
91 Объявляет — traversal_ring_creator < Reverse1, Reverse2, OverlayType, Geometry1, Geometry2, Turns, TurnInfoMap, Clusters, IntersectionStrategy, Visitor, Backtrack > trav(geometry1, geometry2, turns, turn_info_map, clusters, intersection_strategy, visitor);
102 Объявляет — std::size_t finalized_ring_size = boost::size(rings);
104 Объявляет — typename Backtrack::state_type state;
106 Вызывает trav.iterate(rings, finalized_ring_size, state)
```

<a id="sym-1651820"></a>

## boost::geometry::detail::overlay::turn_operation::turn_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 63 · function

```
boost::geometry::detail::overlay::turn_operation::turn_operation()
```

AST · строки 63–66

```
64 Инициализирует — : operation(operation_none) , remaining_distance(0)
66 Пустое тело функции.
```

<a id="sym-1651821"></a>

## boost::geometry::detail::overlay::turn_info::turn_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 102 · function

```
boost::geometry::detail::overlay::turn_info::turn_info()
```

AST · строки 102–108

```
103 Инициализирует — : method(method_none) , touch_only(false) , cluster_id(-1) , discarded(false) , has_colocated_both(false)
108 Пустое тело функции.
```

<a id="sym-1651822"></a>

## boost::geometry::detail::overlay::turn_info::both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 110 · function

```
bool boost::geometry::detail::overlay::turn_info::both(operation_type type) const
```

Возвращает результат has12 с аргументами type, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает has12(type, type)
```

<a id="sym-1651823"></a>

## boost::geometry::detail::overlay::turn_info::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 115 · function

```
bool boost::geometry::detail::overlay::turn_info::has(operation_type type) const
```

AST · строки 115–119

```
117 Возвращает this->operations[0].operation == type || this->operations[1].operation == type
```

<a id="sym-1651824"></a>

## boost::geometry::detail::overlay::turn_info::combination

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 121 · function

```
bool boost::geometry::detail::overlay::turn_info::combination(operation_type type1,operation_type type2) const
```

AST · строки 121–124

```
123 Возвращает has12(type1, type2) || has12(type2, type1)
```

<a id="sym-1651825"></a>

## boost::geometry::detail::overlay::turn_info::blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 126 · function

```
bool boost::geometry::detail::overlay::turn_info::blocked() const
```

Возвращает результат both с аргументами operation_blocked. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает both(operation_blocked)
```

<a id="sym-1651826"></a>

## boost::geometry::detail::overlay::turn_info::opposite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 130 · function

```
bool boost::geometry::detail::overlay::turn_info::opposite() const
```

Возвращает результат both с аргументами operation_opposite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает both(operation_opposite)
```

<a id="sym-1651827"></a>

## boost::geometry::detail::overlay::turn_info::any_blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 134 · function

```
bool boost::geometry::detail::overlay::turn_info::any_blocked() const
```

Возвращает результат has с аргументами operation_blocked. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает has(operation_blocked)
```

<a id="sym-1651828"></a>

## boost::geometry::detail::overlay::turn_info::is_clustered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 138 · function

```
bool boost::geometry::detail::overlay::turn_info::is_clustered() const
```

Результат определяет оператор > для левого операнда cluster_id и правого операнда 0.

AST · строки 138–141

```
140 Возвращает cluster_id > 0
```

<a id="sym-1651829"></a>

## boost::geometry::detail::overlay::turn_info::is_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 142 · function

```
bool boost::geometry::detail::overlay::turn_info::is_self() const
```

AST · строки 142–146

```
144 Возвращает operations[0].seg_id.source_index == operations[1].seg_id.source_index
```

<a id="sym-1651830"></a>

## boost::geometry::detail::overlay::turn_info::has12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/turn_info.hpp, строка 149 · function

```
bool boost::geometry::detail::overlay::turn_info::has12(operation_type type1,operation_type type2) const
```

AST · строки 149–154

```
151 Возвращает this->operations[0].operation == type1 && this->operations[1].operation == type2
```

<a id="sym-1651831"></a>

## boost::geometry::detail::overlay::visit_info::visit_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 34 · function

```
boost::geometry::detail::overlay::visit_info::visit_info()
```

AST · строки 34–38

```
35 Инициализирует — : m_visit_code(0) , m_rejected(false) , m_final(false)
38 Пустое тело функции.
```

<a id="sym-1651832"></a>

## boost::geometry::detail::overlay::visit_info::set_visited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 40 · function

```
void boost::geometry::detail::overlay::visit_info::set_visited()
```

Выполняет присваивание m_visit_code из VISITED. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в m_visit_code значение VISITED
```

<a id="sym-1651833"></a>

## boost::geometry::detail::overlay::visit_info::set_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 41 · function

```
void boost::geometry::detail::overlay::visit_info::set_started()
```

Выполняет присваивание m_visit_code из STARTED. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в m_visit_code значение STARTED
```

<a id="sym-1651834"></a>

## boost::geometry::detail::overlay::visit_info::set_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 42 · function

```
void boost::geometry::detail::overlay::visit_info::set_finished()
```

Выполняет присваивание m_visit_code из FINISHED. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в m_visit_code значение FINISHED
```

<a id="sym-1651835"></a>

## boost::geometry::detail::overlay::visit_info::set_rejected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 43 · function

```
void boost::geometry::detail::overlay::visit_info::set_rejected()
```

AST · строки 43–47

```
45 Записывает в m_visit_code значение REJECTED
46 Записывает в m_rejected значение true
```

<a id="sym-1651836"></a>

## boost::geometry::detail::overlay::visit_info::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 49 · function

```
bool boost::geometry::detail::overlay::visit_info::none() const
```

Результат определяет оператор == для левого операнда m_visit_code и правого операнда NONE.

AST · строки 49–49

```
49 Возвращает m_visit_code == NONE
```

<a id="sym-1651837"></a>

## boost::geometry::detail::overlay::visit_info::visited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 50 · function

```
bool boost::geometry::detail::overlay::visit_info::visited() const
```

Результат определяет оператор == для левого операнда m_visit_code и правого операнда VISITED.

AST · строки 50–50

```
50 Возвращает m_visit_code == VISITED
```

<a id="sym-1651838"></a>

## boost::geometry::detail::overlay::visit_info::started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 51 · function

```
bool boost::geometry::detail::overlay::visit_info::started() const
```

Результат определяет оператор == для левого операнда m_visit_code и правого операнда STARTED.

AST · строки 51–51

```
51 Возвращает m_visit_code == STARTED
```

<a id="sym-1651839"></a>

## boost::geometry::detail::overlay::visit_info::finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 52 · function

```
bool boost::geometry::detail::overlay::visit_info::finished() const
```

Результат определяет оператор == для левого операнда m_visit_code и правого операнда FINISHED.

AST · строки 52–52

```
52 Возвращает m_visit_code == FINISHED
```

<a id="sym-1651840"></a>

## boost::geometry::detail::overlay::visit_info::rejected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 53 · function

```
bool boost::geometry::detail::overlay::visit_info::rejected() const
```

AST · строки 53–53

```
53 Возвращает m_rejected
```

<a id="sym-1651841"></a>

## boost::geometry::detail::overlay::visit_info::finalized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 54 · function

```
bool boost::geometry::detail::overlay::visit_info::finalized() const
```

AST · строки 54–54

```
54 Возвращает m_final
```

<a id="sym-1651842"></a>

## boost::geometry::detail::overlay::visit_info::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 56 · function

```
void boost::geometry::detail::overlay::visit_info::clear()
```

AST · строки 56–62

```
58 Если (! m_rejected && ! m_final)
60   Записывает в m_visit_code значение NONE
```

<a id="sym-1651843"></a>

## boost::geometry::detail::overlay::visit_info::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 64 · function

```
void boost::geometry::detail::overlay::visit_info::reset()
```

AST · строки 64–67

```
66 Записывает в *this значение visit_info()
```

<a id="sym-1651844"></a>

## boost::geometry::detail::overlay::visit_info::finalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 69 · function

```
void boost::geometry::detail::overlay::visit_info::finalize()
```

AST · строки 69–75

```
71 Если (visited() || started() || finished() )
73   Записывает в m_final значение true
```

<a id="sym-1651845"></a>

## boost::geometry::detail::overlay::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/overlay/visit_info.hpp, строка 78 · function

```
std::ostream & boost::geometry::detail::overlay::operator <<(std::ostream & os,visit_info const & v)
```

Границы Ctags · строки 78–85

```
80 Если (v.m_visit_code != 0)
82   Операция — os << " VIS: " << int(v.m_visit_code)
84 Возвращает os
```

<a id="sym-1651846"></a>

## boost::geometry::detail::partition::divide_interval::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 43 · function

```
T boost::geometry::detail::partition::divide_interval::apply(T const & mi,T const & ma)
```

AST · строки 43–47

```
45 Объявляет — static T const two = 2;
46 Возвращает (mi + ma) / two
```

<a id="sym-1651847"></a>

## boost::geometry::detail::partition::divide_interval::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 53 · function

```
T boost::geometry::detail::partition::divide_interval::apply(T const & mi,T const & ma)
```

AST · строки 53–57

```
56 Возвращает mi / 2 + ma / 2 + (mi % 2 + ma % 2) / 2
```

<a id="sym-1651848"></a>

## boost::geometry::detail::partition::visit_no_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 63 · function

```
void boost::geometry::detail::partition::visit_no_policy::apply(Box const &,std::size_t)
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1651849"></a>

## boost::geometry::detail::partition::include_all_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 70 · function

```
bool boost::geometry::detail::partition::include_all_policy::apply(Item const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-1651850"></a>

## boost::geometry::detail::partition::divide_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 78 · function

```
void boost::geometry::detail::partition::divide_box(Box const & box,Box & lower_box,Box & upper_box)
```

AST · строки 78–93

```
80 Операция — using coor_t = coordinate_type_t<Box>;
85 Объявляет — coor_t const mid = divide_interval<coor_t>::apply(geometry::get<min_corner, Dimension>(box), geometry::get<max_corner, Dimension>(box));
89 Записывает в lower_box значение box
90 Записывает в upper_box значение box
91 Вызывает geometry::set<max_corner, Dimension>(lower_box, mid)
92 Вызывает geometry::set<min_corner, Dimension>(upper_box, mid)
```

<a id="sym-1651851"></a>

## boost::geometry::detail::partition::divide_into_subsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 99 · function

```
void boost::geometry::detail::partition::divide_into_subsets(Box const & lower_box,Box const & upper_box,IteratorVector const & input,IteratorVector & lower,IteratorVector & upper,IteratorVector & exceeding,OverlapsPolicy const & overlaps_policy)
```

AST · строки 99–130

```
107 Цикл — for (auto it = boost::begin(input); it != boost::end(input); ++it)
109   Объявляет — bool const lower_overlapping = overlaps_policy.apply(lower_box, **it);
110   Объявляет — bool const upper_overlapping = overlaps_policy.apply(upper_box, **it);
112   Если (lower_overlapping && upper_overlapping)
114     Вызывает exceeding.push_back(*it)
116   Иначе
116     Если (lower_overlapping)
118       Вызывает lower.push_back(*it)
120     Иначе
120       Если (upper_overlapping)
122         Вызывает upper.push_back(*it)
124       Иначе
```

<a id="sym-1651852"></a>

## boost::geometry::detail::partition::expand_with_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 138 · function

```
void boost::geometry::detail::partition::expand_with_elements(Box & total,IteratorVector const & input,ExpandPolicy const & expand_policy)
```

AST · строки 138–145

```
141 Перебор — for (auto const& it : input)
143   Вызывает expand_policy.apply(total, *it)
```

<a id="sym-1651853"></a>

## boost::geometry::detail::partition::handle_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 150 · function

```
bool boost::geometry::detail::partition::handle_one(IteratorVector const & input,VisitPolicy & visitor)
```

AST · строки 150–171

```
152 Если (boost::empty(input))
154   Возвращает true
158 Цикл — for (auto it1 = boost::begin(input); it1 != boost::end(input); ++it1)
160   Объявляет — auto it2 = it1;
161   Цикл — for (++it2; it2 != boost::end(input); ++it2)
163     Если (! visitor.apply(**it1, **it2))
165       Возвращает false
170 Возвращает true
```

<a id="sym-1651854"></a>

## boost::geometry::detail::partition::handle_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 180 · function

```
bool boost::geometry::detail::partition::handle_two(IteratorVector1 const & input1,IteratorVector2 const & input2,VisitPolicy & visitor)
```

AST · строки 180–202

```
185 Если (boost::empty(input1) || boost::empty(input2))
187   Возвращает true
190 Перебор — for (auto const& it1 : input1)
192   Перебор — for (auto const& it2 : input2)
194     Если (! visitor.apply(*it1, *it2))
196       Возвращает false
201 Возвращает true
```

<a id="sym-1651855"></a>

## boost::geometry::detail::partition::recurse_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 205 · function

```
bool boost::geometry::detail::partition::recurse_ok(IteratorVector const & input,std::size_t min_elements,std::size_t level)
```

AST · строки 205–210

```
208 Возвращает boost::size(input) >= min_elements && level < 100
```

<a id="sym-1651856"></a>

## boost::geometry::detail::partition::recurse_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 213 · function

```
bool boost::geometry::detail::partition::recurse_ok(IteratorVector1 const & input1,IteratorVector2 const & input2,std::size_t min_elements,std::size_t level)
```

AST · строки 213–219

```
217 Возвращает boost::size(input1) >= min_elements && recurse_ok(input2, min_elements, level)
```

<a id="sym-1651857"></a>

## boost::geometry::detail::partition::recurse_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 227 · function

```
bool boost::geometry::detail::partition::recurse_ok(IteratorVector1 const & input1,IteratorVector2 const & input2,IteratorVector3 const & input3,std::size_t min_elements,std::size_t level)
```

AST · строки 227–234

```
232 Возвращает boost::size(input1) >= min_elements && recurse_ok(input2, input3, min_elements, level)
```

<a id="sym-1651858"></a>

## boost::geometry::detail::partition::partition_one_range::get_new_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 245 · function

```
Box boost::geometry::detail::partition::partition_one_range::get_new_box(IteratorVector const & input,ExpandPolicy const & expand_policy)
```

AST · строки 245–252

```
248 Объявляет — Box box;
249 Вызывает geometry::assign_inverse(box)
250 Вызывает expand_with_elements(box, input, expand_policy)
251 Возвращает box
```

<a id="sym-1651859"></a>

## boost::geometry::detail::partition::partition_one_range::next_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 262 · function

```
bool boost::geometry::detail::partition::partition_one_range::next_level(Box const & box,IteratorVector const & input,std::size_t level,std::size_t min_elements,VisitPolicy & visitor,ExpandPolicy const & expand_policy,OverlapsPolicy const & overlaps_policy,VisitBoxPolicy & box_policy)
```

AST · строки 262–283

```
270 Если (recurse_ok(input, min_elements, level))
272   Возвращает partition_one_range < 1 - Dimension, Box >::apply(box, input, level + 1, min_elements, visitor, expand_policy, overlaps_policy, box_policy)
279 Иначе
281   Возвращает handle_one(input, visitor)
```

<a id="sym-1651860"></a>

## boost::geometry::detail::partition::partition_one_range::next_level2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 295 · function

```
bool boost::geometry::detail::partition::partition_one_range::next_level2(Box const & box,IteratorVector const & input1,IteratorVector const & input2,std::size_t level,std::size_t min_elements,VisitPolicy & visitor,ExpandPolicy const & expand_policy,OverlapsPolicy const & overlaps_policy,VisitBoxPolicy & box_policy)
```

AST · строки 295–317

```
304 Если (recurse_ok(input1, input2, min_elements, level))
306   Возвращает partition_two_ranges < 1 - Dimension, Box >::apply(box, input1, input2, level + 1, min_elements, visitor, expand_policy, overlaps_policy, expand_policy, overlaps_policy, box_policy)
313 Иначе
315   Возвращает handle_two(input1, input2, visitor)
```

<a id="sym-1651861"></a>

## boost::geometry::detail::partition::partition_one_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 328 · function

```
bool boost::geometry::detail::partition::partition_one_range::apply(Box const & box,IteratorVector const & input,std::size_t level,std::size_t min_elements,VisitPolicy & visitor,ExpandPolicy const & expand_policy,OverlapsPolicy const & overlaps_policy,VisitBoxPolicy & box_policy)
```

AST · строки 328–372

```
337 Вызывает box_policy.apply(box, level)
339 Объявляет — Box lower_box, upper_box;
340 Вызывает divide_box<Dimension>(box, lower_box, upper_box)
342 Объявляет — IteratorVector lower, upper, exceeding;
343 Вызывает divide_into_subsets(lower_box, upper_box, input, lower, upper, exceeding, overlaps_policy)
347 Если (! boost::empty(exceeding))
350   Объявляет — Box const exceeding_box = get_new_box(exceeding, expand_policy);
354   Если (! (next_level(exceeding_box, exceeding, level, min_elements, visitor, expand_policy, overlaps_policy, box_policy) // Switch to two forward ranges, combine exceeding with // lower resp upper, but not lower/lower, upper/upper && next_level2(exceeding_box, exceeding, lower, level, min_elements, visitor, expand_policy, overlaps_policy, box_policy) && next_level2(exceeding_box, exceeding, upper, level, min_elements, visitor, expand_policy, overlaps_policy, box_policy)) )
363     Возвращает false
368 Возвращает next_level(lower_box, lower, level, min_elements, visitor, expand_policy, overlaps_policy, box_policy) && next_level(upper_box, upper, level, min_elements, visitor, expand_policy, overlaps_policy, box_policy)
```

<a id="sym-1651862"></a>

## boost::geometry::detail::partition::partition_two_ranges::next_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 393 · function

```
bool boost::geometry::detail::partition::partition_two_ranges::next_level(Box const & box,IteratorVector1 const & input1,IteratorVector2 const & input2,std::size_t level,std::size_t min_elements,VisitPolicy & visitor,ExpandPolicy1 const & expand_policy1,OverlapsPolicy1 const & overlaps_policy1,ExpandPolicy2 const & expand_policy2,OverlapsPolicy2 const & overlaps_policy2,VisitBoxPolicy & box_policy)
```

AST · строки 393–410

```
404 Возвращает partition_two_ranges < 1 - Dimension, Box >::apply(box, input1, input2, level + 1, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy)
```

<a id="sym-1651863"></a>

## boost::geometry::detail::partition::partition_two_ranges::get_new_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 413 · function

```
Box boost::geometry::detail::partition::partition_two_ranges::get_new_box(IteratorVector const & input,ExpandPolicy const & expand_policy)
```

AST · строки 413–420

```
416 Объявляет — Box box;
417 Вызывает geometry::assign_inverse(box)
418 Вызывает expand_with_elements(box, input, expand_policy)
419 Возвращает box
```

<a id="sym-1651864"></a>

## boost::geometry::detail::partition::partition_two_ranges::get_new_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 427 · function

```
Box boost::geometry::detail::partition::partition_two_ranges::get_new_box(IteratorVector1 const & input1,IteratorVector2 const & input2,ExpandPolicy1 const & expand_policy1,ExpandPolicy2 const & expand_policy2)
```

AST · строки 427–435

```
432 Объявляет — Box box = get_new_box(input1, expand_policy1);
433 Вызывает expand_with_elements(box, input2, expand_policy2)
434 Возвращает box
```

<a id="sym-1651865"></a>

## boost::geometry::detail::partition::partition_two_ranges::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 449 · function

```
bool boost::geometry::detail::partition::partition_two_ranges::apply(Box const & box,IteratorVector1 const & input1,IteratorVector2 const & input2,std::size_t level,std::size_t min_elements,VisitPolicy & visitor,ExpandPolicy1 const & expand_policy1,OverlapsPolicy1 const & overlaps_policy1,ExpandPolicy2 const & expand_policy2,OverlapsPolicy2 const & overlaps_policy2,VisitBoxPolicy & box_policy)
```

AST · строки 449–586

```
461 Вызывает box_policy.apply(box, level)
463 Объявляет — Box lower_box, upper_box;
464 Вызывает divide_box<Dimension>(box, lower_box, upper_box)
466 Объявляет — IteratorVector1 lower1, upper1, exceeding1;
467 Объявляет — IteratorVector2 lower2, upper2, exceeding2;
468 Вызывает divide_into_subsets(lower_box, upper_box, input1, lower1, upper1, exceeding1, overlaps_policy1)
471 Вызывает divide_into_subsets(lower_box, upper_box, input2, lower2, upper2, exceeding2, overlaps_policy2)
475 Если (! boost::empty(exceeding1))
479   Если (recurse_ok(exceeding1, exceeding2, min_elements, level))
481     Объявляет — Box const exceeding_box = get_new_box(exceeding1, exceeding2, expand_policy1, expand_policy2);
483     Если (! next_level(exceeding_box, exceeding1, exceeding2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy))
487       Возвращает false
490   Иначе
492     Если (! handle_two(exceeding1, exceeding2, visitor))
494       Возвращает false
502   Если (recurse_ok(lower2, upper2, exceeding1, min_elements, level))
504     Объявляет — Box const exceeding_box = get_new_box(exceeding1, expand_policy1);
505     Если (! (next_level(exceeding_box, exceeding1, lower2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy) && next_level(exceeding_box, exceeding1, upper2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy)) )
512       Возвращает false
515   Иначе
517     Если (! (handle_two(exceeding1, lower2, visitor) && handle_two(exceeding1, upper2, visitor)) )
520       Возвращает false
525 Если (! boost::empty(exceeding2))
528   Если (recurse_ok(lower1, upper1, exceeding2, min_elements, level))
530     Объявляет — Box const exceeding_box = get_new_box(exceeding2, expand_policy2);
531     Если (! (next_level(exceeding_box, lower1, exceeding2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy) && next_level(exceeding_box, upper1, exceeding2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy)) )
538       Возвращает false
541   Иначе
543     Если (! (handle_two(lower1, exceeding2, visitor) && handle_two(upper1, exceeding2, visitor)) )
546       Возвращает false
551 Если (recurse_ok(lower1, lower2, min_elements, level))
553   Если (! next_level(lower_box, lower1, lower2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy) )
557     Возвращает false
560 Иначе
562   Если (! handle_two(lower1, lower2, visitor))
564     Возвращает false
568 Если (recurse_ok(upper1, upper2, min_elements, level))
570   Если (! next_level(upper_box, upper1, upper2, level, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_policy) )
574     Возвращает false
577 Иначе
579   Если (! handle_two(upper1, upper2, visitor))
581     Возвращает false
585 Возвращает true
```

<a id="sym-1651866"></a>

## boost::geometry::partition::expand_to_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 609 · function

```
void boost::geometry::partition::expand_to_range(ForwardRange const & forward_range,Box & total,IteratorVector & iterator_vector,ExpandPolicy const & expand_policy)
```

AST · строки 609–622

```
614 Цикл — for (auto it = boost::begin(forward_range); it != boost::end(forward_range); ++it)
616   Если (IncludePolicy::apply(*it))
618     Вызывает expand_policy.apply(total, *it)
619     Вызывает iterator_vector.push_back(it)
```

<a id="sym-1651867"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 632 · function

```
bool boost::geometry::partition::apply(ForwardRange const & forward_range,VisitPolicy & visitor,ExpandPolicy const & expand_policy,OverlapsPolicy const & overlaps_policy)
```

AST · строки 632–639

```
637 Возвращает apply(forward_range, visitor, expand_policy, overlaps_policy, default_min_elements, detail::partition::visit_no_policy())
```

<a id="sym-1651868"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 648 · function

```
bool boost::geometry::partition::apply(ForwardRange const & forward_range,VisitPolicy & visitor,ExpandPolicy const & expand_policy,OverlapsPolicy const & overlaps_policy,std::size_t min_elements)
```

AST · строки 648–656

```
654 Возвращает apply(forward_range, visitor, expand_policy, overlaps_policy, min_elements, detail::partition::visit_no_policy())
```

<a id="sym-1651869"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 666 · function

```
bool boost::geometry::partition::apply(ForwardRange const & forward_range,VisitPolicy & visitor,ExpandPolicy const & expand_policy,OverlapsPolicy const & overlaps_policy,std::size_t min_elements,VisitBoxPolicy box_visitor)
```

AST · строки 666–710

```
673 Операция — using iterator_t = typename boost::range_iterator < ForwardRange const >::type;
678 Если (std::size_t(boost::size(forward_range)) > min_elements)
680   Объявляет — std::vector<iterator_t> iterator_vector;
681   Объявляет — Box total;
682   Вызывает assign_inverse(total)
683   Вызывает expand_to_range<IncludePolicy1>(forward_range, total, iterator_vector, expand_policy)
686   Возвращает detail::partition::partition_one_range < 0, Box >::apply(total, iterator_vector, 0, min_elements, visitor, expand_policy, overlaps_policy, box_visitor)
692 Иначе
694   Цикл — for (auto it1 = boost::begin(forward_range); it1 != boost::end(forward_range); ++it1)
698     Объявляет — auto it2 = it1;
699     Цикл — for (++it2; it2 != boost::end(forward_range); ++it2)
701       Если (! visitor.apply(*it1, *it2))
703         Возвращает false
709 Возвращает true
```

<a id="sym-1651870"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 720 · function

```
bool boost::geometry::partition::apply(ForwardRange1 const & forward_range1,ForwardRange2 const & forward_range2,VisitPolicy & visitor,ExpandPolicy1 const & expand_policy1,OverlapsPolicy1 const & overlaps_policy1)
```

AST · строки 720–729

```
726 Возвращает apply(forward_range1, forward_range2, visitor, expand_policy1, overlaps_policy1, expand_policy1, overlaps_policy1, default_min_elements, detail::partition::visit_no_policy())
```

<a id="sym-1651871"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 741 · function

```
bool boost::geometry::partition::apply(ForwardRange1 const & forward_range1,ForwardRange2 const & forward_range2,VisitPolicy & visitor,ExpandPolicy1 const & expand_policy1,OverlapsPolicy1 const & overlaps_policy1,ExpandPolicy2 const & expand_policy2,OverlapsPolicy2 const & overlaps_policy2)
```

AST · строки 741–752

```
749 Возвращает apply(forward_range1, forward_range2, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, default_min_elements, detail::partition::visit_no_policy())
```

<a id="sym-1651872"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 764 · function

```
bool boost::geometry::partition::apply(ForwardRange1 const & forward_range1,ForwardRange2 const & forward_range2,VisitPolicy & visitor,ExpandPolicy1 const & expand_policy1,OverlapsPolicy1 const & overlaps_policy1,ExpandPolicy2 const & expand_policy2,OverlapsPolicy2 const & overlaps_policy2,std::size_t min_elements)
```

AST · строки 764–776

```
773 Возвращает apply(forward_range1, forward_range2, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, min_elements, detail::partition::visit_no_policy())
```

<a id="sym-1651873"></a>

## boost::geometry::partition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/partition.hpp, строка 789 · function

```
bool boost::geometry::partition::apply(ForwardRange1 const & forward_range1,ForwardRange2 const & forward_range2,VisitPolicy & visitor,ExpandPolicy1 const & expand_policy1,OverlapsPolicy1 const & overlaps_policy1,ExpandPolicy2 const & expand_policy2,OverlapsPolicy2 const & overlaps_policy2,std::size_t min_elements,VisitBoxPolicy box_visitor)
```

AST · строки 789–848

```
799 Операция — using iterator1_t = typename boost::range_iterator < ForwardRange1 const >::type;
804 Операция — using iterator2_t = typename boost::range_iterator < ForwardRange2 const >::type;
809 Если (std::size_t(boost::size(forward_range1)) > min_elements && std::size_t(boost::size(forward_range2)) > min_elements)
812   Объявляет — std::vector<iterator1_t> iterator_vector1;
813   Объявляет — std::vector<iterator2_t> iterator_vector2;
814   Объявляет — Box total;
815   Вызывает assign_inverse(total)
816   Вызывает expand_to_range<IncludePolicy1>(forward_range1, total, iterator_vector1, expand_policy1)
818   Вызывает expand_to_range<IncludePolicy2>(forward_range2, total, iterator_vector2, expand_policy2)
821   Возвращает detail::partition::partition_two_ranges < 0, Box >::apply(total, iterator_vector1, iterator_vector2, 0, min_elements, visitor, expand_policy1, overlaps_policy1, expand_policy2, overlaps_policy2, box_visitor)
829 Иначе
831   Цикл — for (auto it1 = boost::begin(forward_range1); it1 != boost::end(forward_range1); ++it1)
835     Цикл — for (auto it2 = boost::begin(forward_range2); it2 != boost::end(forward_range2); ++it2)
839       Если (! visitor.apply(*it1, *it2))
841         Возвращает false
847 Возвращает true
```

<a id="sym-1651874"></a>

## boost::geometry::detail::point_is_spike_or_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_is_spike_or_equal.hpp, строка 51 · function

```
bool boost::geometry::detail::point_is_spike_or_equal(Point1 const & last_point,Point2 const & segment_a,Point3 const & segment_b,SideStrategy const & strategy)
```

AST · строки 51–65

```
56 Операция — using cs_tag = typename SideStrategy::cs_tag;
58 Объявляет — int const side = strategy.apply(segment_a, segment_b, last_point);
59 Если (side == 0)
62   Возвращает direction_code<cs_tag>(segment_a, segment_b, last_point) < 1
64 Возвращает false
```

<a id="sym-1651875"></a>

## boost::geometry::detail::point_is_collinear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_is_spike_or_equal.hpp, строка 74 · function

```
bool boost::geometry::detail::point_is_collinear(Point1 const & last_point,Point2 const & segment_a,Point3 const & segment_b,SideStrategy const & strategy)
```

AST · строки 74–85

```
79 Объявляет — int const side = strategy.apply(segment_a, segment_b, last_point);
80 Если (side == 0)
82   Возвращает true
84 Возвращает false
```

<a id="sym-1651876"></a>

## boost::geometry::detail::is_spike_or_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_is_spike_or_equal.hpp, строка 98 · function

```
bool boost::geometry::detail::is_spike_or_equal(Point1 const & a,Point2 const & b,Point3 const & c,SideStrategy const & strategy)
```

Возвращает результат point_is_spike_or_equal с аргументами c, a, b, strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–104

```
103 Возвращает point_is_spike_or_equal(c, a, b, strategy)
```

<a id="sym-1651877"></a>

## boost::geometry::detail::point_on_border::get_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 51 · function

```
bool boost::geometry::detail::point_on_border::get_point::apply(Destination & destination,Source const & source)
```

AST · строки 51–55

```
53 Вызывает detail::conversion::convert_point_to_point(source, destination)
54 Возвращает true
```

<a id="sym-1651878"></a>

## boost::geometry::detail::point_on_border::point_on_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 63 · function

```
bool boost::geometry::detail::point_on_border::point_on_range::apply(Point & point,Iterator begin,Iterator end)
```

AST · строки 63–72

```
65 Если (begin == end)
67   Возвращает false
70 Вызывает detail::conversion::convert_point_to_point(*begin, point)
71 Возвращает true
```

<a id="sym-1651879"></a>

## boost::geometry::detail::point_on_border::point_on_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 76 · function

```
bool boost::geometry::detail::point_on_border::point_on_range::apply(Point & point,Range const & range)
```

AST · строки 76–79

```
78 Возвращает apply(point, boost::begin(range), boost::end(range))
```

<a id="sym-1651880"></a>

## boost::geometry::detail::point_on_border::point_on_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 86 · function

```
bool boost::geometry::detail::point_on_border::point_on_polygon::apply(Point & point,Polygon const & polygon)
```

AST · строки 86–89

```
88 Возвращает point_on_range::apply(point, exterior_ring(polygon))
```

<a id="sym-1651881"></a>

## boost::geometry::detail::point_on_border::point_on_segment_or_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 96 · function

```
bool boost::geometry::detail::point_on_border::point_on_segment_or_box::apply(Point & point,SegmentOrBox const & segment_or_box)
```

AST · строки 96–101

```
98 Объявляет — detail::indexed_point_view<SegmentOrBox const, 0> view(segment_or_box);
99 Вызывает detail::conversion::convert_point_to_point(view, point)
100 Возвращает true
```

<a id="sym-1651882"></a>

## boost::geometry::detail::point_on_border::point_on_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 109 · function

```
bool boost::geometry::detail::point_on_border::point_on_multi::apply(Point & point,MultiGeometry const & multi)
```

AST · строки 109–121

```
113 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
115   Если (Policy::apply(point, *it))
117     Возвращает true
120 Возвращает false
```

<a id="sym-1651883"></a>

## boost::geometry::point_on_border

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/point_on_border.hpp, строка 210 · function

```
bool boost::geometry::point_on_border(Point & point,Geometry const & geometry)
```

AST · строки 210–219

```
212 Вызывает concepts::check<Point>()
213 Вызывает concepts::check<Geometry const>()
215 Возвращает dispatch::point_on_border < tag_t<Geometry> >::apply(point, geometry)
```

<a id="sym-1651884"></a>

## boost::geometry::detail::relate::no_turns_aa_pred::no_turns_aa_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 57 · function

```
boost::geometry::detail::relate::no_turns_aa_pred::no_turns_aa_pred(OtherAreal const & other_areal,Result & res,PointInArealStrategy const & point_in_areal_strategy)
```

AST · строки 57–79

```
60 Инициализирует — : m_result(res) , m_point_in_areal_strategy(point_in_areal_strategy) , m_other_areal(other_areal) , m_flags(0)
67 Если ( ! may_update<interior, interior, '2', TransposeResult>(m_result) && ! may_update<boundary, interior, '1', TransposeResult>(m_result) && ! may_update<exterior, interior, '2', TransposeResult>(m_result) )
71   Обновляет m_flags операцией |= с 1
74 Если ( ! may_update<interior, exterior, '2', TransposeResult>(m_result) && ! may_update<boundary, exterior, '1', TransposeResult>(m_result) )
77   Обновляет m_flags операцией |= с 2
```

<a id="sym-1651885"></a>

## boost::geometry::detail::relate::no_turns_aa_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 82 · function

```
bool boost::geometry::detail::relate::no_turns_aa_pred::operator ()(Areal const & areal)
```

AST · строки 82–194

```
84 Объявляет — using detail::within::point_in_geometry;
87 Если ( m_flags == 3 )
89   Возвращает false
92 Операция — using point_type = geometry::point_type_t<Areal>;
93 Объявляет — typename helper_geometry<point_type>::type pt;
94 Объявляет — bool const ok = geometry::point_on_border(pt, areal);
97 Если ( !ok )
99   Возвращает true
105 Объявляет — int const pig = point_in_geometry(pt, m_other_areal, m_point_in_areal_strategy);
111 Если ( pig > 0 )
113   Вызывает update<interior, interior, '2', TransposeResult>(m_result)
114   Вызывает update<boundary, interior, '1', TransposeResult>(m_result)
115   Вызывает update<exterior, interior, '2', TransposeResult>(m_result)
116   Обновляет m_flags операцией |= с 1
123   Объявляет — ring_identifier ring_id(0, -1, 0);
124   Объявляет — std::size_t const irings_count = geometry::num_interior_rings(areal);
125   Цикл — for ( ; static_cast<std::size_t>(ring_id.ring_index) < irings_count ; ++ring_id.ring_index )
128     Объявляет — typename detail::sub_range_return_type<Areal const>::type range_ref = detail::sub_range(areal, ring_id);
131     Если ( boost::empty(range_ref) )
134       Переходит к следующей итерации — continue;
139     Объявляет — int const hpig = point_in_geometry(range::front(range_ref), m_other_areal, m_point_in_areal_strategy);
144     Если ( hpig < 0 )
146       Вызывает update<interior, exterior, '2', TransposeResult>(m_result)
147       Вызывает update<boundary, exterior, '1', TransposeResult>(m_result)
148       Обновляет m_flags операцией |= с 2
149       Выходит из ближайшего цикла или switch — break;
154 Иначе
156   Вызывает update<interior, exterior, '2', TransposeResult>(m_result)
157   Вызывает update<boundary, exterior, '1', TransposeResult>(m_result)
158   Обновляет m_flags операцией |= с 2
161   Объявляет — ring_identifier ring_id(0, -1, 0);
162   Объявляет — std::size_t const irings_count = geometry::num_interior_rings(areal);
163   Цикл — for ( ; static_cast<std::size_t>(ring_id.ring_index) < irings_count ; ++ring_id.ring_index )
166     Объявляет — typename detail::sub_range_return_type<Areal const>::type range_ref = detail::sub_range(areal, ring_id);
169     Если ( boost::empty(range_ref) )
172       Переходит к следующей итерации — continue;
177     Объявляет — int const hpig = point_in_geometry(range::front(range_ref), m_other_areal, m_point_in_areal_strategy);
182     Если ( hpig > 0 )
184       Вызывает update<interior, interior, '2', TransposeResult>(m_result)
185       Вызывает update<boundary, interior, '1', TransposeResult>(m_result)
186       Вызывает update<exterior, interior, '2', TransposeResult>(m_result)
187       Обновляет m_flags операцией |= с 1
188       Выходит из ближайшего цикла или switch — break;
193 Возвращает m_flags != 3 && !m_result.interrupt
```

<a id="sym-1651886"></a>

## boost::geometry::detail::relate::areal_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 214 · function

```
void boost::geometry::detail::relate::areal_areal::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

AST · строки 214–332

```
220 Вызывает update<exterior, exterior, result_dimension<Geometry2>::value>(result)
222 Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
223   Завершает вызов без значения
226 Операция — using turn_type = typename turns::get_turns < Geometry1, Geometry2 >::template turn_info_type<Strategy>::type;
230 Объявляет — std::vector<turn_type> turns;
232 Объявляет — interrupt_policy_areal_areal<Result> interrupt_policy(geometry1, geometry2, result);
234 Вызывает turns::get_turns<Geometry1, Geometry2>::apply(turns, geometry1, geometry2, interrupt_policy, strategy)
235 Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
236   Завершает вызов без значения
238 Объявляет — no_turns_aa_pred<Geometry2, Result, Strategy, false> pred1(geometry2, result, strategy);
240 Вызывает for_each_disjoint_geometry_if<0, Geometry1>::apply(turns.begin(), turns.end(), geometry1, pred1)
241 Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
242   Завершает вызов без значения
244 Объявляет — no_turns_aa_pred<Geometry1, Result, Strategy, true> pred2(geometry1, result, strategy);
246 Вызывает for_each_disjoint_geometry_if<1, Geometry2>::apply(turns.begin(), turns.end(), geometry2, pred2)
247 Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
248   Завершает вызов без значения
250 Если ( turns.empty() )
251   Завершает вызов без значения
253 Если ( may_update<interior, interior, '2'>(result) || may_update<interior, exterior, '2'>(result) || may_update<boundary, interior, '1'>(result) || may_update<boundary, exterior, '1'>(result) || may_update<exterior, interior, '2'>(result) )
260   Операция — using less_t = turns::less<0, turns::less_op_areal_areal<0>, Strategy>;
261   Вызывает std::sort(turns.begin(), turns.end(), less_t())
269   Объявляет — turns_analyser<turn_type, 0> analyser;
270   Вызывает analyse_each_turn(result, analyser, turns.begin(), turns.end(), strategy)
272   Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
273     Завершает вызов без значения
276   Если ( may_update<interior, interior, '2'>(result) || may_update<interior, exterior, '2'>(result) || may_update<boundary, interior, '1'>(result) || may_update<boundary, exterior, '1'>(result) || may_update<exterior, interior, '2'>(result) )
284     Объявляет — uncertain_rings_analyser<0, Result, Geometry1, Geometry2, Strategy> rings_analyser(result, geometry1, geometry2, strategy);
286     Вызывает analyse_uncertain_rings<0>::apply(rings_analyser, turns.begin(), turns.end())
288     Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
289       Завершает вызов без значения
293 Если ( may_update<interior, interior, '2', true>(result) || may_update<interior, exterior, '2', true>(result) || may_update<boundary, interior, '1', true>(result) || may_update<boundary, exterior, '1', true>(result) || may_update<exterior, interior, '2', true>(result) )
300   Операция — using less_t = turns::less<1, turns::less_op_areal_areal<1>, Strategy>;
301   Вызывает std::sort(turns.begin(), turns.end(), less_t())
309   Объявляет — turns_analyser<turn_type, 1> analyser;
310   Вызывает analyse_each_turn(result, analyser, turns.begin(), turns.end(), strategy)
312   Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
313     Завершает вызов без значения
316   Если ( may_update<interior, interior, '2', true>(result) || may_update<interior, exterior, '2', true>(result) || may_update<boundary, interior, '1', true>(result) || may_update<boundary, exterior, '1', true>(result) || may_update<exterior, interior, '2', true>(result) )
324     Объявляет — uncertain_rings_analyser<1, Result, Geometry2, Geometry1, Strategy> rings_analyser(result, geometry2, geometry1, strategy);
326     Вызывает analyse_uncertain_rings<1>::apply(rings_analyser, turns.begin(), turns.end())
```

<a id="sym-1651887"></a>

## boost::geometry::detail::relate::areal_areal::interrupt_policy_areal_areal::interrupt_policy_areal_areal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 342 · function

```
boost::geometry::detail::relate::areal_areal::interrupt_policy_areal_areal::interrupt_policy_areal_areal(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result)
```

AST · строки 342–348

```
345 Инициализирует — : m_result(result) , m_geometry1(geometry1) , m_geometry2(geometry2)
348 Пустое тело функции.
```

<a id="sym-1651888"></a>

## boost::geometry::detail::relate::areal_areal::interrupt_policy_areal_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 351 · function

```
bool boost::geometry::detail::relate::areal_areal::interrupt_policy_areal_areal::apply(Range const & turns)
```

AST · строки 351–360

```
353 Цикл — for (auto it = boost::begin(turns) ; it != boost::end(turns) ; ++it)
355   Вызывает per_turn<0>(*it)
356   Вызывает per_turn<1>(*it)
359 Возвращает m_result.interrupt
```

<a id="sym-1651889"></a>

## boost::geometry::detail::relate::areal_areal::interrupt_policy_areal_areal::per_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 364 · function

```
void boost::geometry::detail::relate::areal_areal::interrupt_policy_areal_areal::per_turn(Turn const & turn)
```

AST · строки 364–406

```
367 Объявляет — static const bool transpose_result = OpId != 0;
369 Объявляет — overlay::operation_type const op = turn.operations[OpId].operation;
371 Если ( op == overlay::operation_union )
380   Вызывает update<boundary, boundary, '0', transpose_result>(m_result)
382 Иначе
382   Если ( op == overlay::operation_intersection )
394     Вызывает update<boundary, boundary, '0', transpose_result>(m_result)
396   Иначе
396     Если ( op == overlay::operation_continue )
398       Вызывает update<boundary, boundary, '1', transpose_result>(m_result)
399       Вызывает update<interior, interior, '2', transpose_result>(m_result)
401     Иначе
401       Если ( op == overlay::operation_blocked )
403         Вызывает update<boundary, boundary, '1', transpose_result>(m_result)
404         Вызывает update<interior, exterior, '2', transpose_result>(m_result)
```

<a id="sym-1651890"></a>

## boost::geometry::detail::relate::areal_areal::turns_analyser::turns_analyser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 425 · function

```
boost::geometry::detail::relate::areal_areal::turns_analyser::turns_analyser()
```

AST · строки 425–430

```
426 Инициализирует — : m_previous_turn_ptr(0) , m_previous_operation(overlay::operation_none) , m_enter_detected(false) , m_exit_detected(false)
430 Пустое тело функции.
```

<a id="sym-1651891"></a>

## boost::geometry::detail::relate::areal_areal::turns_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 433 · function

```
void boost::geometry::detail::relate::areal_areal::turns_analyser::apply(Result & result,TurnIt it,EqPPStrategy const & strategy)
```

AST · строки 433–525

```
437 Объявляет — overlay::operation_type const op = it->operations[op_id].operation;
439 Если ( op != overlay::operation_union && op != overlay::operation_intersection && op != overlay::operation_blocked && op != overlay::operation_continue )
444   Завершает вызов без значения
447 Объявляет — segment_identifier const& seg_id = it->operations[op_id].seg_id;
450 Объявляет — const bool first_in_range = m_seg_watcher.update(seg_id);
452 Если ( m_previous_turn_ptr )
454   Если ( m_exit_detected /*m_previous_operation == overlay::operation_union*/ )
457     Если ( first_in_range || ! turn_on_the_same_ip<op_id>(*m_previous_turn_ptr, *it, strategy) )
460       Вызывает update_exit(result)
461       Записывает в m_exit_detected значение false
464     Иначе
464       Если ( op != overlay::operation_union )
466         Записывает в m_exit_detected значение false
470   Если ( m_enter_detected /*m_previous_operation == overlay::operation_intersection*/ )
473     Если ( first_in_range || ! turn_on_the_same_ip<op_id>(*m_previous_turn_ptr, *it, strategy) )
476       Вызывает update_enter(result)
477       Записывает в m_enter_detected значение false
480     Иначе
480       Если ( op != overlay::operation_intersection )
482         Записывает в m_enter_detected значение false
487 Если ( op == overlay::operation_union )
495   Записывает в m_exit_detected значение true
498 Иначе
498   Если ( op == overlay::operation_intersection )
501     Если ( it->operations[other_op_id].operation != overlay::operation_intersection )
509       Записывает в m_enter_detected значение true
512   Иначе
512     Если ( op == overlay::operation_blocked )
516     Иначе
522 Записывает в m_previous_turn_ptr значение boost::addressof(*it)
524 Записывает в m_previous_operation значение op
```

<a id="sym-1651892"></a>

## boost::geometry::detail::relate::areal_areal::turns_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 529 · function

```
void boost::geometry::detail::relate::areal_areal::turns_analyser::apply(Result & result)
```

AST · строки 529–544

```
533 Если ( m_exit_detected /*m_previous_operation == overlay::operation_union*/ )
535   Вызывает update_exit(result)
536   Записывает в m_exit_detected значение false
539 Если ( m_enter_detected /*m_previous_operation == overlay::operation_intersection*/ )
541   Вызывает update_enter(result)
542   Записывает в m_enter_detected значение false
```

<a id="sym-1651893"></a>

## boost::geometry::detail::relate::areal_areal::turns_analyser::update_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 547 · function

```
void boost::geometry::detail::relate::areal_areal::turns_analyser::update_exit(Result & result)
```

AST · строки 547–551

```
549 Вызывает update<interior, exterior, '2', transpose_result>(result)
550 Вызывает update<boundary, exterior, '1', transpose_result>(result)
```

<a id="sym-1651894"></a>

## boost::geometry::detail::relate::areal_areal::turns_analyser::update_enter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 554 · function

```
void boost::geometry::detail::relate::areal_areal::turns_analyser::update_enter(Result & result)
```

AST · строки 554–559

```
556 Вызывает update<interior, interior, '2', transpose_result>(result)
557 Вызывает update<boundary, interior, '1', transpose_result>(result)
558 Вызывает update<exterior, interior, '2', transpose_result>(result)
```

<a id="sym-1651895"></a>

## boost::geometry::detail::relate::areal_areal::analyse_each_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 578 · function

```
void boost::geometry::detail::relate::areal_areal::analyse_each_turn(Result & res,Analyser & analyser,TurnIt first,TurnIt last,EqPPStrategy const & strategy)
```

AST · строки 578–595

```
583 Если ( first == last )
584   Завершает вызов без значения
586 Цикл — for ( TurnIt it = first ; it != last ; ++it )
588   Вызывает analyser.apply(res, it, strategy)
590   Если ( BOOST_GEOMETRY_CONDITION(res.interrupt) )
591     Завершает вызов без значения
594 Вызывает analyser.apply(res)
```

<a id="sym-1651896"></a>

## boost::geometry::detail::relate::areal_areal::uncertain_rings_analyser::uncertain_rings_analyser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 611 · function

```
boost::geometry::detail::relate::areal_areal::uncertain_rings_analyser::uncertain_rings_analyser(Result & result,Geometry const & geom,OtherGeometry const & other_geom,PointInArealStrategy const & point_in_areal_strategy)
```

AST · строки 611–641

```
615 Инициализирует — : geometry(geom) , other_geometry(other_geom) , interrupt(result.interrupt) // just in case, could be false as well , m_result(result) , m_point_in_areal_strategy(point_in_areal_strategy) , m_flags(0)
625 Если ( ! may_update<interior, interior, '2', transpose_result>(m_result) )
627   Обновляет m_flags операцией |= с 1
630 Если ( ! may_update<interior, exterior, '2', transpose_result>(m_result) && ! may_update<boundary, exterior, '1', transpose_result>(m_result) )
633   Обновляет m_flags операцией |= с 2
636 Если ( ! may_update<boundary, interior, '1', transpose_result>(m_result) && ! may_update<exterior, interior, '2', transpose_result>(m_result) )
639   Обновляет m_flags операцией |= с 4
```

<a id="sym-1651897"></a>

## boost::geometry::detail::relate::areal_areal::uncertain_rings_analyser::no_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 643 · function

```
void boost::geometry::detail::relate::areal_areal::uncertain_rings_analyser::no_turns(segment_identifier const & seg_id)
```

AST · строки 643–695

```
646 Если ( m_flags == 7 )
648   Завершает вызов без значения
651 Объявляет — auto const& sub_range = detail::sub_range(geometry, seg_id);
653 Если ( boost::empty(sub_range) )
656   Завершает вызов без значения
665 Объявляет — using detail::within::point_in_geometry;
666 Объявляет — int const pig = point_in_geometry(range::front(sub_range), other_geometry, m_point_in_areal_strategy);
671 Если ( pig > 0 )
673   Вызывает update<interior, interior, '2', transpose_result>(m_result)
674   Обновляет m_flags операцией |= с 1
676   Вызывает update<boundary, interior, '1', transpose_result>(m_result)
677   Вызывает update<exterior, interior, '2', transpose_result>(m_result)
678   Обновляет m_flags операцией |= с 4
680 Иначе
682   Вызывает update<boundary, exterior, '1', transpose_result>(m_result)
683   Вызывает update<interior, exterior, '2', transpose_result>(m_result)
684   Обновляет m_flags операцией |= с 2
694 Записывает в interrupt значение m_flags == 7 || m_result.interrupt
```

<a id="sym-1651898"></a>

## boost::geometry::detail::relate::areal_areal::uncertain_rings_analyser::turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 698 · function

```
void boost::geometry::detail::relate::areal_areal::uncertain_rings_analyser::turns(TurnIt first,TurnIt last)
```

AST · строки 698–749

```
701 Если ( (m_flags & 6) == 6 )
703   Завершает вызов без значения
706 Объявляет — bool found_ii = false;
707 Объявляет — bool found_uu = false;
709 Цикл — for ( TurnIt it = first ; it != last ; ++it )
711   Если ( it->operations[0].operation == overlay::operation_intersection && it->operations[1].operation == overlay::operation_intersection )
714     Записывает в found_ii значение true
716   Иначе
716     Если ( it->operations[0].operation == overlay::operation_union && it->operations[1].operation == overlay::operation_union )
719       Записывает в found_uu значение true
721     Иначе
723       Завершает вызов без значения
728 Если ( found_ii )
730   Вызывает update<interior, interior, '2', transpose_result>(m_result)
731   Обновляет m_flags операцией |= с 1
735   Вызывает update<boundary, interior, '1', transpose_result>(m_result)
736   Вызывает update<exterior, interior, '2', transpose_result>(m_result)
737   Обновляет m_flags операцией |= с 4
741 Если ( found_uu )
743   Вызывает update<boundary, exterior, '1', transpose_result>(m_result)
744   Вызывает update<interior, exterior, '2', transpose_result>(m_result)
745   Обновляет m_flags операцией |= с 2
748 Записывает в interrupt значение m_flags == 7 || m_result.interrupt
```

<a id="sym-1651899"></a>

## boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 766 · function

```
void boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::apply(Analyser & analyser,TurnIt first,TurnIt last)
```

AST · строки 766–824

```
768 Если ( first == last )
769   Завершает вызов без значения
771 Вызывает for_preceding_rings(analyser, *first)
774 Объявляет — TurnIt prev = first;
775 Цикл — for ( ++first ; first != last ; ++first, ++prev )
778   Если ( prev->operations[OpId].seg_id.multi_index == first->operations[OpId].seg_id.multi_index )
782     Если ( prev->operations[OpId].seg_id.ring_index == first->operations[OpId].seg_id.ring_index )
788     Иначе
791       Вызывает analyser.turns(prev, first)
796       Вызывает for_no_turns_rings(analyser, *first, prev->operations[OpId].seg_id.ring_index + 1, first->operations[OpId].seg_id.ring_index)
806   Иначе
809     Вызывает analyser.turns(prev, first)
810     Вызывает for_following_rings(analyser, *prev)
811     Вызывает for_preceding_rings(analyser, *first)
815   Если ( analyser.interrupt )
817     Завершает вызов без значения
822 Вызывает analyser.turns(prev, first)
823 Вызывает for_following_rings(analyser, *prev)
```

<a id="sym-1651900"></a>

## boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::for_preceding_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 828 · function

```
void boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::for_preceding_rings(Analyser & analyser,Turn const & turn)
```

AST · строки 828–833

```
830 Объявляет — segment_identifier const& seg_id = turn.operations[OpId].seg_id;
832 Вызывает for_no_turns_rings(analyser, turn, -1, seg_id.ring_index)
```

<a id="sym-1651901"></a>

## boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::for_following_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 836 · function

```
void boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::for_following_rings(Analyser & analyser,Turn const & turn)
```

AST · строки 836–846

```
838 Объявляет — segment_identifier const& seg_id = turn.operations[OpId].seg_id;
840 Объявляет — signed_size_type count = util::numeric_cast<signed_size_type>( geometry::num_interior_rings( detail::single_geometry(analyser.geometry, seg_id)));
845 Вызывает for_no_turns_rings(analyser, turn, seg_id.ring_index + 1, count)
```

<a id="sym-1651902"></a>

## boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::for_no_turns_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/areal_areal.hpp, строка 849 · function

```
void boost::geometry::detail::relate::areal_areal::analyse_uncertain_rings::for_no_turns_rings(Analyser & analyser,Turn const & turn,signed_size_type first,signed_size_type last)
```

AST · строки 849–860

```
854 Объявляет — segment_identifier seg_id = turn.operations[OpId].seg_id;
856 Цикл — for ( seg_id.ring_index = first ; seg_id.ring_index < last ; ++seg_id.ring_index )
858   Вызывает analyser.no_turns(seg_id)
```

<a id="sym-1651903"></a>

## boost::geometry::detail::relate::boundary_checker::boundary_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 53 · function

```
boost::geometry::detail::relate::boundary_checker::boundary_checker(Geometry const & g,Strategy const & s)
```

AST · строки 53–61

```
54 Инициализирует — : m_has_boundary( boost::size(g) >= 2 && ! detail::equals::equals_point_point(range::front(g), range::back(g), s)) #ifdef BOOST_GEOMETRY_DEBUG_RELATE_BOUNDARY_CHECKER , m_geometry(g) #endif , m_strategy(s)
61 Пустое тело функции.
```

<a id="sym-1651904"></a>

## boost::geometry::detail::relate::boundary_checker::is_endpoint_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 64 · function

```
bool boost::geometry::detail::relate::boundary_checker::is_endpoint_boundary(Point const & pt) const
```

AST · строки 64–74

```
66 Вызывает boost::ignore_unused(pt)
67 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_RELATE_BOUNDARY_CHECKER
69   Вызывает BOOST_GEOMETRY_ASSERT( detail::equals::equals_point_point(pt, range::front(m_geometry), m_strategy) || detail::equals::equals_point_point(pt, range::back(m_geometry), m_strategy))
73 Возвращает m_has_boundary
```

<a id="sym-1651905"></a>

## boost::geometry::detail::relate::boundary_checker::strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 76 · function

```
Strategy const & boost::geometry::detail::relate::boundary_checker::strategy() const
```

Границы Ctags · строки 76–79

```
78 Возвращает m_strategy
```

<a id="sym-1651906"></a>

## boost::geometry::detail::relate::copy_boundary_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 91 · function

```
void boost::geometry::detail::relate::copy_boundary_points(Point const & front_pt,Point const & back_pt,Strategy const & strategy,Out & boundary_points)
```

AST · строки 91–114

```
94 Операция — using mutable_point_type = typename Out::value_type;
96 Если (! equals::equals_point_point(front_pt, back_pt, strategy))
101   Если (! geometry::has_nan_coordinate(front_pt))
103     Объявляет — mutable_point_type pt;
104     Вызывает geometry::convert(front_pt, pt)
105     Вызывает boundary_points.push_back(pt)
107   Если (! geometry::has_nan_coordinate(back_pt))
109     Объявляет — mutable_point_type pt;
110     Вызывает geometry::convert(back_pt, pt)
111     Вызывает boundary_points.push_back(pt)
```

<a id="sym-1651907"></a>

## boost::geometry::detail::relate::copy_boundary_points_of_seg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 117 · function

```
void boost::geometry::detail::relate::copy_boundary_points_of_seg(Segment const & seg,Strategy const & strategy,Out & boundary_points)
```

AST · строки 117–124

```
120 Объявляет — typename Out::value_type front_pt, back_pt;
121 Вызывает assign_point_from_index<0>(seg, front_pt)
122 Вызывает assign_point_from_index<1>(seg, back_pt)
123 Вызывает copy_boundary_points(front_pt, back_pt, strategy, boundary_points)
```

<a id="sym-1651908"></a>

## boost::geometry::detail::relate::copy_boundary_points_of_ls

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 127 · function

```
void boost::geometry::detail::relate::copy_boundary_points_of_ls(Linestring const & ls,Strategy const & strategy,Out & boundary_points)
```

AST · строки 127–137

```
131 Если (boost::size(ls) >= 2)
133   Объявляет — auto const& front_pt = range::front(ls);
134   Объявляет — auto const& back_pt = range::back(ls);
135   Вызывает copy_boundary_points(front_pt, back_pt, strategy, boundary_points)
```

<a id="sym-1651909"></a>

## boost::geometry::detail::relate::copy_boundary_points_of_mls

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 140 · function

```
void boost::geometry::detail::relate::copy_boundary_points_of_mls(MultiLinestring const & mls,Strategy const & strategy,Out & boundary_points)
```

AST · строки 140–147

```
143 Цикл — for (auto it = boost::begin(mls); it != boost::end(mls); ++it)
145   Вызывает copy_boundary_points_of_ls(*it, strategy, boundary_points)
```

<a id="sym-1651910"></a>

## boost::geometry::detail::relate::boundary_checker::boundary_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 157 · function

```
boost::geometry::detail::relate::boundary_checker::boundary_checker(Geometry const & g,Strategy const & s)
```

AST · строки 157–159

```
158 Инициализирует — : m_is_filled(false), m_geometry(g), m_strategy(s)
159 Пустое тело функции.
```

<a id="sym-1651911"></a>

## boost::geometry::detail::relate::boundary_checker::is_endpoint_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 164 · function

```
bool boost::geometry::detail::relate::boundary_checker::is_endpoint_boundary(Point const & pt) const
```

AST · строки 164–196

```
166 Операция — using less_type = geometry::less<mutable_point_type, -1, Strategy>;
168 Объявляет — auto const multi_count = boost::size(m_geometry);
170 Если (multi_count < 1)
172   Возвращает false
175 Если (! m_is_filled)
178   Вызывает m_boundary_points.reserve(multi_count * 2)
180   Вызывает copy_boundary_points_of_mls(m_geometry, m_strategy, m_boundary_points)
182   Вызывает std::sort(m_boundary_points.begin(), m_boundary_points.end(), less_type())
184   Записывает в m_is_filled значение true
187 Объявляет — mutable_point_type mpt;
188 Вызывает geometry::convert(pt, mpt)
189 Объявляет — auto const equal_range = std::equal_range(m_boundary_points.begin(), m_boundary_points.end(), mpt, less_type());
194 Объявляет — std::size_t const equal_points_count = boost::size(equal_range);
195 Возвращает equal_points_count % 2 != 0
```

<a id="sym-1651912"></a>

## boost::geometry::detail::relate::boundary_checker::strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/boundary_checker.hpp, строка 198 · function

```
Strategy const & boost::geometry::detail::relate::boundary_checker::strategy() const
```

Границы Ctags · строки 198–201

```
200 Возвращает m_strategy
```

<a id="sym-1651913"></a>

## boost::geometry::detail::relate::box_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/box_areal.hpp, строка 30 · function

```
void boost::geometry::detail::relate::box_areal::apply(Box const & box,Areal const & areal,Result & result,Strategy const & strategy)
```

AST · строки 30–40

```
34 Операция — using is_cartesian = std::is_same < typename Strategy::cs_tag, cartesian_tag >;
39 Вызывает apply(box, areal, result, strategy, is_cartesian())
```

<a id="sym-1651914"></a>

## boost::geometry::detail::relate::box_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/box_areal.hpp, строка 43 · function

```
void boost::geometry::detail::relate::box_areal::apply(Box const & box,Areal const & areal,Result & result,Strategy const & strategy,std::true_type)
```

AST · строки 43–51

```
48 Операция — using box_view = boost::geometry::box_view<Box>;
49 Объявляет — box_view view(box);
50 Вызывает areal_areal<box_view, Areal>::apply(view, areal, result, strategy)
```

<a id="sym-1651915"></a>

## boost::geometry::detail::relate::box_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/box_areal.hpp, строка 54 · function

```
void boost::geometry::detail::relate::box_areal::apply(Box const &,Areal const &,Result &,Strategy const &,std::false_type)
```

AST с фрагментами · строки 54–62

```
59 Вызывает BOOST_GEOMETRY_STATIC_ASSERT_FALSE( "Not implemented for this coordinate system.", typename Strategy::cs_tag())
```

<a id="sym-1651916"></a>

## boost::geometry::de9im::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 50 · prototype

```
boost::geometry::de9im::matrix::matrix()
```

Комментарий исходника

```
!
\brief Initializes all of the matrix elements to F
```

<a id="sym-1651917"></a>

## boost::geometry::de9im::matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 56 · prototype

```
char boost::geometry::de9im::matrix::operator [](std::size_t index) const
```

Комментарий исходника

```
!
\brief Subscript operator
\param index The index of the element
\return The element
```

<a id="sym-1651918"></a>

## boost::geometry::de9im::matrix::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 61 · prototype

```
const_iterator boost::geometry::de9im::matrix::begin() const
```

Комментарий исходника

```
!
\brief Returns the iterator to the first element
\return const RandomAccessIterator
```

<a id="sym-1651919"></a>

## boost::geometry::de9im::matrix::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 66 · prototype

```
const_iterator boost::geometry::de9im::matrix::end() const
```

Комментарий исходника

```
!
\brief Returns the iterator past the last element
\return const RandomAccessIterator
```

<a id="sym-1651920"></a>

## boost::geometry::de9im::matrix::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 71 · prototype

```
std::size_t boost::geometry::de9im::matrix::size()
```

Комментарий исходника

```
!
\brief Returns the number of elements
\return 9
```

<a id="sym-1651921"></a>

## boost::geometry::de9im::matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 76 · prototype

```
const char * boost::geometry::de9im::matrix::data() const
```

Комментарий исходника

```
!
\brief Returns raw pointer to elements
\return const pointer to array of elements
```

<a id="sym-1651922"></a>

## boost::geometry::de9im::matrix::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 81 · prototype

```
std::string boost::geometry::de9im::matrix::str() const
```

Комментарий исходника

```
!
\brief Returns std::string containing elements
\return string containing elements
```

<a id="sym-1651923"></a>

## boost::geometry::de9im::mask::mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 104 · function

```
boost::geometry::de9im::mask::mask(const char * code)
```

AST · строки 104–106

```
105 Инициализирует — : base_type(code)
106 Пустое тело функции.
```

<a id="sym-1651924"></a>

## boost::geometry::de9im::mask::mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 112 · function

```
boost::geometry::de9im::mask::mask(std::string const & code)
```

AST · строки 112–114

```
113 Инициализирует — : base_type(code.c_str(), code.size())
114 Пустое тело функции.
```

<a id="sym-1651925"></a>

## boost::geometry::de9im::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 157 · function

```
std::tuple<mask,mask> boost::geometry::de9im::operator ||(mask const & m1,mask const & m2)
```

AST · строки 157–160

```
159 Возвращает std::tuple<mask, mask>(m1, m2)
```

<a id="sym-1651926"></a>

## boost::geometry::de9im::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 165 · function

```
std::tuple<Masks...,mask> boost::geometry::de9im::operator ||(std::tuple<Masks...> const & t,mask const & m)
```

AST · строки 165–172

```
167 Возвращает geometry::tuples::push_back < std::tuple<Masks...>, mask >::apply(t, m)
```

<a id="sym-1651927"></a>

## boost::geometry::de9im::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 189 · function

```
boost::geometry::de9im::operator ||(static_mask<II1,IB1,IE1,BI1,BB1,BE1,EI1,EB1,EE1> const &,static_mask<II2,IB2,IE2,BI2,BB2,BE2,EI2,EB2,EE2> const &)
```

AST · строки 189–197

```
192 Возвращает util::type_sequence < static_mask<II1, IB1, IE1, BI1, BB1, BE1, EI1, EB1, EE1>, static_mask<II2, IB2, IE2, BI2, BB2, BE2, EI2, EB2, EE2> >()
```

<a id="sym-1651928"></a>

## boost::geometry::de9im::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/de9im.hpp, строка 212 · function

```
util::type_sequence<StaticMasks...,static_mask<II,IB,IE,BI,BB,BE,EI,EB,EE>> boost::geometry::de9im::operator ||(util::type_sequence<StaticMasks...> const &,static_mask<II,IB,IE,BI,BB,BE,EI,EB,EE> const &)
```

AST · строки 212–220

```
215 Возвращает util::type_sequence < StaticMasks..., static_mask<II, IB, IE, BI, BB, BE, EI, EB, EE> >()
```

<a id="sym-1651929"></a>

## boost::geometry::detail::relate::for_each_disjoint_geometry_if::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 61 · function

```
void boost::geometry::detail::relate::for_each_disjoint_geometry_if::apply(TurnIt first,TurnIt last,Geometry const & geometry,Pred & pred)
```

AST · строки 61–67

```
63 Если (first == last)
65   Вызывает pred(geometry)
```

<a id="sym-1651930"></a>

## boost::geometry::detail::relate::for_each_disjoint_geometry_if::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 74 · function

```
void boost::geometry::detail::relate::for_each_disjoint_geometry_if::apply(TurnIt first,TurnIt last,Geometry const & geometry,Pred & pred)
```

AST · строки 74–84

```
76 Если (first == last)
78   Вызывает for_empty(geometry, pred)
80 Иначе
82   Вызывает for_turns(first, last, geometry, pred)
```

<a id="sym-1651931"></a>

## boost::geometry::detail::relate::for_each_disjoint_geometry_if::for_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 87 · function

```
void boost::geometry::detail::relate::for_each_disjoint_geometry_if::for_empty(Geometry const & geometry,Pred & pred)
```

AST · строки 87–98

```
91 Цикл — for (auto it = boost::begin(geometry); it != boost::end(geometry) ; ++it)
93   Если (! pred(*it))
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1651932"></a>

## boost::geometry::detail::relate::for_each_disjoint_geometry_if::for_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 101 · function

```
void boost::geometry::detail::relate::for_each_disjoint_geometry_if::for_turns(TurnIt first,TurnIt last,Geometry const & geometry,Pred & pred)
```

AST · строки 101–132

```
103 Вызывает BOOST_GEOMETRY_ASSERT(first != last)
105 Объявляет — std::size_t const count = boost::size(geometry);
109 Объявляет — std::vector<bool> detected_intersections(count, false);
110 Цикл — for (TurnIt it = first; it != last; ++it)
112   Объявляет — signed_size_type multi_index = it->operations[OpId].seg_id.multi_index;
113   Вызывает BOOST_GEOMETRY_ASSERT(multi_index >= 0)
114   Объявляет — std::size_t const index = static_cast<std::size_t>(multi_index);
115   Вызывает BOOST_GEOMETRY_ASSERT(index < count)
116   Записывает в detected_intersections[index] значение true
121 Цикл — for (std::size_t index = 0; index < detected_intersections.size(); ++index)
124   Если (detected_intersections[index] == false)
126     Если (! pred(range::at(geometry, index)))
128       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1651933"></a>

## boost::geometry::detail::relate::point_info::point_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 142 · function

```
boost::geometry::detail::relate::point_info::point_info()
```

AST · строки 142–142

```
142 Инициализирует — : sid_ptr(NULL), pt_ptr(NULL)
142 Пустое тело функции.
```

<a id="sym-1651934"></a>

## boost::geometry::detail::relate::point_info::point_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 143 · function

```
boost::geometry::detail::relate::point_info::point_info(Point const & pt,segment_identifier const & sid)
```

AST · строки 143–146

```
144 Инициализирует — : sid_ptr(boost::addressof(sid)) , pt_ptr(boost::addressof(pt))
146 Пустое тело функции.
```

<a id="sym-1651935"></a>

## boost::geometry::detail::relate::point_info::seg_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 147 · function

```
segment_identifier const & boost::geometry::detail::relate::point_info::seg_id() const
```

Границы Ctags · строки 147–151

```
149 Вызывает BOOST_GEOMETRY_ASSERT(sid_ptr)
150 Возвращает *sid_ptr
```

<a id="sym-1651936"></a>

## boost::geometry::detail::relate::point_info::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 152 · function

```
Point const & boost::geometry::detail::relate::point_info::point() const
```

Границы Ctags · строки 152–156

```
154 Вызывает BOOST_GEOMETRY_ASSERT(pt_ptr)
155 Возвращает *pt_ptr
```

<a id="sym-1651937"></a>

## boost::geometry::detail::relate::same_single::same_single

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 174 · function

```
boost::geometry::detail::relate::same_single::same_single(segment_identifier const & sid)
```

AST · строки 174–176

```
175 Инициализирует — : sid_ptr(boost::addressof(sid))
176 Пустое тело функции.
```

<a id="sym-1651938"></a>

## boost::geometry::detail::relate::same_single::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 178 · function

```
bool boost::geometry::detail::relate::same_single::operator ()(segment_identifier const & sid) const
```

Результат определяет оператор == для левого операнда sid.multi_index и правого операнда sid_ptr->multi_index.

AST · строки 178–181

```
180 Возвращает sid.multi_index == sid_ptr->multi_index
```

<a id="sym-1651939"></a>

## boost::geometry::detail::relate::same_single::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 184 · function

```
bool boost::geometry::detail::relate::same_single::operator ()(point_info<Point> const & pid) const
```

AST · строки 184–187

```
186 Возвращает operator()(pid.seg_id())
```

<a id="sym-1651940"></a>

## boost::geometry::detail::relate::same_ring::same_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 196 · function

```
boost::geometry::detail::relate::same_ring::same_ring(segment_identifier const & sid)
```

AST · строки 196–198

```
197 Инициализирует — : sid_ptr(boost::addressof(sid))
198 Пустое тело функции.
```

<a id="sym-1651941"></a>

## boost::geometry::detail::relate::same_ring::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 200 · function

```
bool boost::geometry::detail::relate::same_ring::operator ()(segment_identifier const & sid) const
```

AST · строки 200–204

```
202 Возвращает sid.multi_index == sid_ptr->multi_index && sid.ring_index == sid_ptr->ring_index
```

<a id="sym-1651942"></a>

## boost::geometry::detail::relate::segment_watcher::segment_watcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 216 · function

```
boost::geometry::detail::relate::segment_watcher::segment_watcher()
```

AST · строки 216–218

```
217 Инициализирует — : m_seg_id_ptr(NULL)
218 Пустое тело функции.
```

<a id="sym-1651943"></a>

## boost::geometry::detail::relate::segment_watcher::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 220 · function

```
bool boost::geometry::detail::relate::segment_watcher::update(segment_identifier const & seg_id)
```

AST · строки 220–225

```
222 Объявляет — bool result = m_seg_id_ptr == 0 || !SameRange(*m_seg_id_ptr)(seg_id);
223 Записывает в m_seg_id_ptr значение boost::addressof(seg_id)
224 Возвращает result
```

<a id="sym-1651944"></a>

## boost::geometry::detail::relate::exit_watcher::exit_watcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 243 · function

```
boost::geometry::detail::relate::exit_watcher::exit_watcher()
```

AST · строки 243–246

```
244 Инициализирует — : m_exit_operation(overlay::operation_none) , m_exit_turn_ptr(NULL)
246 Пустое тело функции.
```

<a id="sym-1651945"></a>

## boost::geometry::detail::relate::exit_watcher::enter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 248 · function

```
void boost::geometry::detail::relate::exit_watcher::enter(TurnInfo const & turn)
```

AST · строки 248–252

```
250 Вызывает m_other_entry_points.push_back( point_info(turn.point, turn.operations[other_op_id].seg_id) )
```

<a id="sym-1651946"></a>

## boost::geometry::detail::relate::exit_watcher::exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 257 · function

```
void boost::geometry::detail::relate::exit_watcher::exit(TurnInfo const & turn,bool exit_per_geometry=true)
```

AST · строки 257–282

```
260 Объявляет — segment_identifier const& other_id = turn.operations[other_op_id].seg_id;
261 Объявляет — overlay::operation_type exit_op = turn.operations[op_id].operation;
264 Объявляет — auto entry_it = std::find_if(m_other_entry_points.begin(), m_other_entry_points.end(), same_single(other_id));
269 Если ( entry_it != m_other_entry_points.end() )
272   Вызывает m_other_entry_points.erase(entry_it)
274   Если ( exit_per_geometry || m_other_entry_points.empty() )
278     Записывает в m_exit_operation значение exit_op
279     Записывает в m_exit_turn_ptr значение boost::addressof(turn)
```

<a id="sym-1651947"></a>

## boost::geometry::detail::relate::exit_watcher::is_outside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 284 · function

```
bool boost::geometry::detail::relate::exit_watcher::is_outside() const
```

Возвращает результат m_other_entry_points.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–288

```
287 Возвращает m_other_entry_points.empty()
```

<a id="sym-1651948"></a>

## boost::geometry::detail::relate::exit_watcher::is_outside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 290 · function

```
bool boost::geometry::detail::relate::exit_watcher::is_outside(TurnInfo const & turn) const
```

AST · строки 290–297

```
292 Возвращает m_other_entry_points.empty() || std::none_of(m_other_entry_points.begin(), m_other_entry_points.end(), same_single( turn.operations[other_op_id].seg_id))
```

<a id="sym-1651949"></a>

## boost::geometry::detail::relate::exit_watcher::get_exit_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 299 · function

```
overlay::operation_type boost::geometry::detail::relate::exit_watcher::get_exit_operation() const
```

AST · строки 299–302

```
301 Возвращает m_exit_operation
```

<a id="sym-1651950"></a>

## boost::geometry::detail::relate::exit_watcher::get_exit_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 304 · function

```
point_type const & boost::geometry::detail::relate::exit_watcher::get_exit_point() const
```

Границы Ctags · строки 304–309

```
306 Вызывает BOOST_GEOMETRY_ASSERT(m_exit_operation != overlay::operation_none)
307 Вызывает BOOST_GEOMETRY_ASSERT(m_exit_turn_ptr)
308 Возвращает m_exit_turn_ptr->point
```

<a id="sym-1651951"></a>

## boost::geometry::detail::relate::exit_watcher::get_exit_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 311 · function

```
TurnInfo const & boost::geometry::detail::relate::exit_watcher::get_exit_turn() const
```

Границы Ctags · строки 311–316

```
313 Вызывает BOOST_GEOMETRY_ASSERT(m_exit_operation != overlay::operation_none)
314 Вызывает BOOST_GEOMETRY_ASSERT(m_exit_turn_ptr)
315 Возвращает *m_exit_turn_ptr
```

<a id="sym-1651952"></a>

## boost::geometry::detail::relate::exit_watcher::reset_detected_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 318 · function

```
void boost::geometry::detail::relate::exit_watcher::reset_detected_exit()
```

Выполняет присваивание m_exit_operation из overlay::operation_none. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–321

```
320 Записывает в m_exit_operation значение overlay::operation_none
```

<a id="sym-1651953"></a>

## boost::geometry::detail::relate::exit_watcher::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 323 · function

```
void boost::geometry::detail::relate::exit_watcher::reset()
```

AST · строки 323–327

```
325 Записывает в m_exit_operation значение overlay::operation_none
326 Вызывает m_other_entry_points.clear()
```

<a id="sym-1651954"></a>

## boost::geometry::detail::relate::turn_on_the_same_ip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 336 · function

```
bool boost::geometry::detail::relate::turn_on_the_same_ip(Turn const & prev_turn,Turn const & curr_turn,Strategy const & strategy)
```

AST · строки 336–358

```
339 Объявляет — segment_identifier const& prev_seg_id = prev_turn.operations[OpId].seg_id;
340 Объявляет — segment_identifier const& curr_seg_id = curr_turn.operations[OpId].seg_id;
342 Если ( prev_seg_id.multi_index != curr_seg_id.multi_index || prev_seg_id.ring_index != curr_seg_id.ring_index )
345   Возвращает false
350 Если ( prev_seg_id.segment_index != curr_seg_id.segment_index && ( ! curr_turn.operations[OpId].fraction.is_zero() || prev_seg_id.segment_index + 1 != curr_seg_id.segment_index ) )
354   Возвращает false
357 Возвращает detail::equals::equals_point_point(prev_turn.point, curr_turn.point, strategy)
```

<a id="sym-1651955"></a>

## boost::geometry::detail::relate::is_ip_on_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/follow_helpers.hpp, строка 361 · function

```
bool boost::geometry::detail::relate::is_ip_on_boundary(IntersectionPoint const & ip,OperationInfo const & operation_info,BoundaryChecker const & boundary_checker)
```

AST · строки 361–371

```
366 Возвращает (operation_info.position == overlay::position_back || operation_info.position == overlay::position_front) // check if this point is a boundary ? boundary_checker.is_endpoint_boundary(ip) : false
```

<a id="sym-1651956"></a>

## boost::geometry::detail::relate::aa_handler_wrapper::aa_handler_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 50 · function

```
boost::geometry::detail::relate::aa_handler_wrapper::aa_handler_wrapper(Handler & handler)
```

AST · строки 50–55

```
51 Инициализирует — : m_handler(handler) , m_overwrite_ii(! handler.template may_update<interior, interior, '2'>()) , m_overwrite_ie(! handler.template may_update<interior, exterior, '2'>()) , m_overwrite_ei(! handler.template may_update<exterior, interior, '2'>())
55 Пустое тело функции.
```

<a id="sym-1651957"></a>

## boost::geometry::detail::relate::aa_handler_wrapper::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 58 · function

```
bool boost::geometry::detail::relate::aa_handler_wrapper::may_update() const
```

AST · строки 58–71

```
60 Если ((BOOST_GEOMETRY_CONDITION(F1 == interior && F2 == interior) && m_overwrite_ii) || (BOOST_GEOMETRY_CONDITION(F1 == interior && F2 == exterior) && m_overwrite_ie) || (BOOST_GEOMETRY_CONDITION(F1 == exterior && F2 == interior) && m_overwrite_ei))
64   Объявляет — char const c = m_handler.template get<F1, F2>();
65   Возвращает D > c || c > '9'
67 Иначе
69   Возвращает m_handler.template may_update<F1, F2, D>()
```

<a id="sym-1651958"></a>

## boost::geometry::detail::relate::aa_handler_wrapper::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 74 · function

```
void boost::geometry::detail::relate::aa_handler_wrapper::update()
```

AST · строки 74–95

```
76 Если ((BOOST_GEOMETRY_CONDITION(F1 == interior && F2 == interior) && m_overwrite_ii) || (BOOST_GEOMETRY_CONDITION(F1 == interior && F2 == exterior) && m_overwrite_ie) || (BOOST_GEOMETRY_CONDITION(F1 == exterior && F2 == interior) && m_overwrite_ei))
82   Объявляет — char const c = m_handler.template get<F1, F2>();
84   Если (V > c || c > '9')
87     Вызывает m_handler.template set<F1, F2, V>()
90 Иначе
92   Вызывает m_handler.template update<F1, F2, V>()
94 Записывает в interrupt значение interrupt || m_handler.interrupt
```

<a id="sym-1651959"></a>

## boost::geometry::detail::relate::gc_gc::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 191 · function

```
void boost::geometry::detail::relate::gc_gc::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

AST · строки 191–544

```
195 Операция — using gc1_view_t = random_access_view<Geometry1 const>;
196 Операция — using gc2_view_t = random_access_view<Geometry2 const>;
197 Объявляет — gc1_view_t const gc1_view(geometry1);
198 Объявляет — gc2_view_t const gc2_view(geometry2);
200 Объявляет — bool inters_found[2][3] = {{false, false, false}, {false, false, false}};
201 Объявляет — bool disjoint_found[2][3] = {{false, false, false}, {false, false, false}};
202 Объявляет — bool disjoint_linear_boundary_found[2] = {false, false};
203 Объявляет — bool has_disjoint = false;
205 Вызывает gc_group_elements(gc1_view, gc2_view, strategy, [&](auto const& inters_group) { tuple1_t tuple1; tuple2_t tuple2; // Create MPts, MLss and MPos containing all gc elements from this group // They may potentially intersect each other for (auto const& id : inters_group) { BOOST_GEOMETRY_ASSERT(id.source_id == 0 || id.source_id == 1); if (id.source_id == 0) { traits::iter_visit<gc1_view_t>::apply([&](auto const& g1) { merge_geometry(tuple1, g1, strategy); }, boost::begin(gc1_view) + id.gc_id); } else { traits::iter_visit<gc2_view_t>::apply([&](auto const& g2) { merge_geometry(tuple2, g2, strategy); }, boost::begin(gc2_view) + id.gc_id); } } // Subtract higher topo-dim elements from elements of lower topo-dim // MPts do not intersect other geometries, MLss and MPos may touch subtract_elements(tuple1, strategy); subtract_elements(tuple2, strategy); // Helpers auto const& mpt1 = boost::get<0>(tuple1); auto const& mls1 = boost::get<1>(tuple1); auto const& mpo1 = boost::get<2>(tuple1); auto const& mpt2 = boost::get<0>(tuple2); auto const& mls2 = boost::get<1>(tuple2); auto const& mpo2 = boost::get<2>(tuple2); // A/A if (! geometry::is_empty(mpo1) && ! geometry::is_empty(mpo2)) { inters_found[0][2] = true; inters_found[1][2] = true; aa_handler_wrapper<Result> wrapper(result); call_relate(mpo1, mpo2, wrapper, strategy); } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } bool is_aa_ii = result.template get<interior, interior>() != 'F'; bool is_aa_ie = result.template get<interior, exterior>() != 'F'; bool is_aa_ei = result.template get<exterior, interior>() != 'F'; // is_aa_ii implies is_aa_checked and non-empty Areal geometries bool are_aa_equal = is_aa_ii && ! is_aa_ie && ! is_aa_ei; // Boundary checkers are internally initialized lazily later if a point has to be checked boundary_checker<mls1_t, Strategy> mls1_boundary(mls1, strategy); boundary_checker<mls2_t, Strategy> mls2_boundary(mls2, strategy); // If needed divide MLss into two parts: // - inside Areal of other GC // - outside of other GC Areal to check WRT Linear of other GC mls2_t mls2_diff_mpo1, mls2_inters_mpo1; bool is_mls2_divided = false; mls1_t mls1_diff_mpo2, mls1_inters_mpo2; bool is_mls1_divided = false; // If Areal are equal then Linear are outside of both so there is no need to divide if (! are_aa_equal && ! geometry::is_empty(mls1) && ! geometry::is_empty(mls2)) { // LA/L if (! geometry::is_empty(mpo1)) { geometry::difference(mls2, mpo1, mls2_diff_mpo1); geometry::intersection(mls2, mpo1, mls2_inters_mpo1); is_mls2_divided = true; } // L/LA if (! geometry::is_empty(mpo2)) { geometry::difference(mls1, mpo2, mls1_diff_mpo2); geometry::intersection(mls1, mpo2, mls1_inters_mpo2); is_mls1_divided = true; } } // A/L if (! geometry::is_empty(mpo1) && ! geometry::is_empty(mls2)) { inters_found[0][2] = true; inters_found[1][1] = true; if (is_aa_ii && ! is_aa_ie && ! is_aa_ei && ! geometry::is_empty(mls1)) { // Equal Areal and both Linear non-empty, calculate only L/L below } else if (is_aa_ii && ! is_aa_ie && geometry::is_empty(mls1)) { // An alternative would be to calculate L/L with one empty below mpo1_t empty; call_relate_al(empty, mls2, mls2_boundary, result, strategy); } else { if (is_mls2_divided) { if (! geometry::is_empty(mls2_inters_mpo1)) { call_relate_al(mpo1, mls2_inters_mpo1, mls2_boundary, result, strategy); } } else { call_relate_al(mpo1, mls2, mls2_boundary, result, strategy); } } } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // L/A if (! geometry::is_empty(mls1) && ! geometry::is_empty(mpo2)) { inters_found[0][1] = true; inters_found[1][2] = true; if (is_aa_ii && ! is_aa_ei && ! is_aa_ie && ! geometry::is_empty(mls2)) { // Equal Areal and both Linear non-empty, calculate only L/L below } else if (is_aa_ii && ! is_aa_ei && geometry::is_empty(mls2)) { // An alternative would be to calculate L/L with one empty below mpo2_t empty; call_relate_la(mls1, empty, mls1_boundary, result, strategy); } else { if (is_mls1_divided) { if (! geometry::is_empty(mls1_inters_mpo2)) { call_relate_la(mls1_inters_mpo2, mpo2, mls1_boundary, result, strategy); } } else { call_relate_la(mls1, mpo2, mls1_boundary, result, strategy); } } } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // L/L if (! geometry::is_empty(mls1) && ! geometry::is_empty(mls2)) { inters_found[0][1] = true; inters_found[1][1] = true; if (is_mls1_divided && is_mls2_divided) { if (! geometry::is_empty(mls1_diff_mpo2) && ! geometry::is_empty(mls2_diff_mpo1)) { call_relate_ll(mls1_diff_mpo2, mls2_diff_mpo1, mls1_boundary, mls2_boundary, result, strategy); } } else if (is_mls1_divided) { if (! geometry::is_empty(mls1_diff_mpo2)) { call_relate_ll(mls1_diff_mpo2, mls2, mls1_boundary, mls2_boundary, result, strategy); } } else if (is_mls2_divided) { if (! geometry::is_empty(mls2_diff_mpo1)) { call_relate_ll(mls1, mls2_diff_mpo1, mls1_boundary, mls2_boundary, result, strategy); } } else { call_relate_ll(mls1, mls2, mls1_boundary, mls2_boundary, result, strategy); } } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // A/P if (! geometry::is_empty(mpo1) && ! geometry::is_empty(mpt2)) { inters_found[0][2] = true; inters_found[1][0] = true; call_relate(mpo1, mpt2, result, strategy); } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // P/A if (! geometry::is_empty(mpt1) && ! geometry::is_empty(mpo2)) { inters_found[0][0] = true; inters_found[1][2] = true; call_relate(mpt1, mpo2, result, strategy); } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // L/P if (! geometry::is_empty(mls1) && ! geometry::is_empty(mpt2)) { inters_found[0][1] = true; inters_found[1][0] = true; call_relate(mls1, mpt2, result, strategy); } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // P/L if (! geometry::is_empty(mpt1) && ! geometry::is_empty(mls2)) { inters_found[0][0] = true; inters_found[1][1] = true; call_relate(mpt1, mls2, result, strategy); } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } // P/P if (! geometry::is_empty(mpt1) && ! geometry::is_empty(mpt2)) { inters_found[0][0] = true; inters_found[1][0] = true; call_relate(mpt1, mpt2, result, strategy); } if (BOOST_GEOMETRY_CONDITION(result.interrupt)) { return false; } return true; }, [&](auto const& disjoint_group) { for (auto const& id : disjoint_group) { BOOST_GEOMETRY_ASSERT(id.source_id == 0 || id.source_id == 1); if (id.source_id == 0) { traits::iter_visit<gc1_view_t>::apply([&](auto const& g1) { if (! geometry::is_empty(g1)) { static const std::size_t index = kind_id<util::remove_cref_t<decltype(g1)>>::value; disjoint_found[0][index] = true; disjoint_linear_boundary_found[0] = has_linear_boundary(g1, strategy); has_disjoint = true; } }, boost::begin(gc1_view) + id.gc_id); } else { traits::iter_visit<gc2_view_t>::apply([&](auto const& g2) { if (! geometry::is_empty(g2)) { static const std::size_t index = kind_id<util::remove_cref_t<decltype(g2)>>::value; disjoint_found[1][index] = true; disjoint_linear_boundary_found[1] = has_linear_boundary(g2, strategy); has_disjoint = true; } }, boost::begin(gc2_view) + id.gc_id); } } }, true)
506 Если (has_disjoint)
508   Если (disjoint_found[0][2] == true)
510     Вызывает update<interior, exterior, '2'>(result)
511     Вызывает update<boundary, exterior, '1'>(result)
513   Иначе
513     Если (disjoint_found[0][1] == true)
515       Вызывает update<interior, exterior, '1'>(result)
516       Если (disjoint_linear_boundary_found[0])
518         Вызывает update<boundary, exterior, '0'>(result)
521     Иначе
521       Если (disjoint_found[0][0] == true)
523         Вызывает update<interior, exterior, '0'>(result)
526   Если (disjoint_found[1][2] == true)
528     Вызывает update<exterior, interior, '2'>(result)
529     Вызывает update<exterior, boundary, '1'>(result)
531   Иначе
531     Если (disjoint_found[1][1] == true)
533       Вызывает update<exterior, interior, '1'>(result)
534       Если (disjoint_linear_boundary_found[1])
536         Вызывает update<exterior, boundary, '0'>(result)
539     Иначе
539       Если (disjoint_found[1][0] == true)
541         Вызывает update<exterior, interior, '0'>(result)
```

<a id="sym-1651960"></a>

## boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 207 · function

```
boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10102(auto const& inters_group)
```

Лямбда AST · строки 207–470

```
206 Захват лямбды — [&]
208 Объявляет — tuple1_t tuple1;
209 Объявляет — tuple2_t tuple2;
213 Перебор — for (auto const& id : inters_group)
215   Вызывает BOOST_GEOMETRY_ASSERT(id.source_id == 0 || id.source_id == 1)
216   Если (id.source_id == 0)
218     Вызывает traits::iter_visit<gc1_view_t>::apply([&](auto const& g1) { merge_geometry(tuple1, g1, strategy); }, boost::begin(gc1_view) + id.gc_id)
223   Иначе
225     Вызывает traits::iter_visit<gc2_view_t>::apply([&](auto const& g2) { merge_geometry(tuple2, g2, strategy); }, boost::begin(gc2_view) + id.gc_id)
234 Вызывает subtract_elements(tuple1, strategy)
235 Вызывает subtract_elements(tuple2, strategy)
238 Объявляет — auto const& mpt1 = boost::get<0>(tuple1);
239 Объявляет — auto const& mls1 = boost::get<1>(tuple1);
240 Объявляет — auto const& mpo1 = boost::get<2>(tuple1);
241 Объявляет — auto const& mpt2 = boost::get<0>(tuple2);
242 Объявляет — auto const& mls2 = boost::get<1>(tuple2);
243 Объявляет — auto const& mpo2 = boost::get<2>(tuple2);
246 Если (! geometry::is_empty(mpo1) && ! geometry::is_empty(mpo2))
248   Записывает в inters_found[0][2] значение true
249   Записывает в inters_found[1][2] значение true
250   Объявляет — aa_handler_wrapper<Result> wrapper(result);
251   Вызывает call_relate(mpo1, mpo2, wrapper, strategy)
254 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
256   Возвращает false
259 Объявляет — bool is_aa_ii = result.template get<interior, interior>() != 'F';
260 Объявляет — bool is_aa_ie = result.template get<interior, exterior>() != 'F';
261 Объявляет — bool is_aa_ei = result.template get<exterior, interior>() != 'F';
263 Объявляет — bool are_aa_equal = is_aa_ii && ! is_aa_ie && ! is_aa_ei;
266 Объявляет — boundary_checker<mls1_t, Strategy> mls1_boundary(mls1, strategy);
267 Объявляет — boundary_checker<mls2_t, Strategy> mls2_boundary(mls2, strategy);
272 Объявляет — mls2_t mls2_diff_mpo1, mls2_inters_mpo1;
273 Объявляет — bool is_mls2_divided = false;
274 Объявляет — mls1_t mls1_diff_mpo2, mls1_inters_mpo2;
275 Объявляет — bool is_mls1_divided = false;
277 Если (! are_aa_equal && ! geometry::is_empty(mls1) && ! geometry::is_empty(mls2))
280   Если (! geometry::is_empty(mpo1))
282     Вызывает geometry::difference(mls2, mpo1, mls2_diff_mpo1)
283     Вызывает geometry::intersection(mls2, mpo1, mls2_inters_mpo1)
284     Записывает в is_mls2_divided значение true
287   Если (! geometry::is_empty(mpo2))
289     Вызывает geometry::difference(mls1, mpo2, mls1_diff_mpo2)
290     Вызывает geometry::intersection(mls1, mpo2, mls1_inters_mpo2)
291     Записывает в is_mls1_divided значение true
296 Если (! geometry::is_empty(mpo1) && ! geometry::is_empty(mls2))
298   Записывает в inters_found[0][2] значение true
299   Записывает в inters_found[1][1] значение true
300   Если (is_aa_ii && ! is_aa_ie && ! is_aa_ei && ! geometry::is_empty(mls1))
304   Иначе
304     Если (is_aa_ii && ! is_aa_ie && geometry::is_empty(mls1))
307       Объявляет — mpo1_t empty;
308       Вызывает call_relate_al(empty, mls2, mls2_boundary, result, strategy)
310     Иначе
312       Если (is_mls2_divided)
314         Если (! geometry::is_empty(mls2_inters_mpo1))
316           Вызывает call_relate_al(mpo1, mls2_inters_mpo1, mls2_boundary, result, strategy)
319       Иначе
321         Вызывает call_relate_al(mpo1, mls2, mls2_boundary, result, strategy)
326 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
328   Возвращает false
332 Если (! geometry::is_empty(mls1) && ! geometry::is_empty(mpo2))
334   Записывает в inters_found[0][1] значение true
335   Записывает в inters_found[1][2] значение true
336   Если (is_aa_ii && ! is_aa_ei && ! is_aa_ie && ! geometry::is_empty(mls2))
340   Иначе
340     Если (is_aa_ii && ! is_aa_ei && geometry::is_empty(mls2))
343       Объявляет — mpo2_t empty;
344       Вызывает call_relate_la(mls1, empty, mls1_boundary, result, strategy)
346     Иначе
348       Если (is_mls1_divided)
350         Если (! geometry::is_empty(mls1_inters_mpo2))
352           Вызывает call_relate_la(mls1_inters_mpo2, mpo2, mls1_boundary, result, strategy)
355       Иначе
357         Вызывает call_relate_la(mls1, mpo2, mls1_boundary, result, strategy)
362 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
364   Возвращает false
368 Если (! geometry::is_empty(mls1) && ! geometry::is_empty(mls2))
370   Записывает в inters_found[0][1] значение true
371   Записывает в inters_found[1][1] значение true
372   Если (is_mls1_divided && is_mls2_divided)
374     Если (! geometry::is_empty(mls1_diff_mpo2) && ! geometry::is_empty(mls2_diff_mpo1))
376       Вызывает call_relate_ll(mls1_diff_mpo2, mls2_diff_mpo1, mls1_boundary, mls2_boundary, result, strategy)
379   Иначе
379     Если (is_mls1_divided)
381       Если (! geometry::is_empty(mls1_diff_mpo2))
383         Вызывает call_relate_ll(mls1_diff_mpo2, mls2, mls1_boundary, mls2_boundary, result, strategy)
386     Иначе
386       Если (is_mls2_divided)
388         Если (! geometry::is_empty(mls2_diff_mpo1))
390           Вызывает call_relate_ll(mls1, mls2_diff_mpo1, mls1_boundary, mls2_boundary, result, strategy)
393       Иначе
395         Вызывает call_relate_ll(mls1, mls2, mls1_boundary, mls2_boundary, result, strategy)
399 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
401   Возвращает false
405 Если (! geometry::is_empty(mpo1) && ! geometry::is_empty(mpt2))
407   Записывает в inters_found[0][2] значение true
408   Записывает в inters_found[1][0] значение true
409   Вызывает call_relate(mpo1, mpt2, result, strategy)
412 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
414   Возвращает false
418 Если (! geometry::is_empty(mpt1) && ! geometry::is_empty(mpo2))
420   Записывает в inters_found[0][0] значение true
421   Записывает в inters_found[1][2] значение true
422   Вызывает call_relate(mpt1, mpo2, result, strategy)
425 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
427   Возвращает false
431 Если (! geometry::is_empty(mls1) && ! geometry::is_empty(mpt2))
433   Записывает в inters_found[0][1] значение true
434   Записывает в inters_found[1][0] значение true
435   Вызывает call_relate(mls1, mpt2, result, strategy)
438 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
440   Возвращает false
444 Если (! geometry::is_empty(mpt1) && ! geometry::is_empty(mls2))
446   Записывает в inters_found[0][0] значение true
447   Записывает в inters_found[1][1] значение true
448   Вызывает call_relate(mpt1, mls2, result, strategy)
451 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
453   Возвращает false
457 Если (! geometry::is_empty(mpt1) && ! geometry::is_empty(mpt2))
459   Записывает в inters_found[0][0] значение true
460   Записывает в inters_found[1][0] значение true
461   Вызывает call_relate(mpt1, mpt2, result, strategy)
464 Если (BOOST_GEOMETRY_CONDITION(result.interrupt))
466   Возвращает false
469 Возвращает true
```

<a id="sym-1651961"></a>

## boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10102::__anonda7af1c10202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 219 · function

```
boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10102::__anonda7af1c10202(auto const& g1)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [&]
220 Вызывает merge_geometry(tuple1, g1, strategy)
```

<a id="sym-1651962"></a>

## boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10102::__anonda7af1c10302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 226 · function

```
boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10102::__anonda7af1c10302(auto const& g2)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&]
227 Вызывает merge_geometry(tuple2, g2, strategy)
```

<a id="sym-1651963"></a>

## boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 472 · function

```
boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10402(auto const& disjoint_group)
```

Лямбда AST · строки 472–503

```
471 Захват лямбды — [&]
473 Перебор — for (auto const& id : disjoint_group)
475   Вызывает BOOST_GEOMETRY_ASSERT(id.source_id == 0 || id.source_id == 1)
476   Если (id.source_id == 0)
478     Вызывает traits::iter_visit<gc1_view_t>::apply([&](auto const& g1) { if (! geometry::is_empty(g1)) { static const std::size_t index = kind_id<util::remove_cref_t<decltype(g1)>>::value; disjoint_found[0][index] = true; disjoint_linear_boundary_found[0] = has_linear_boundary(g1, strategy); has_disjoint = true; } }, boost::begin(gc1_view) + id.gc_id)
489   Иначе
491     Вызывает traits::iter_visit<gc2_view_t>::apply([&](auto const& g2) { if (! geometry::is_empty(g2)) { static const std::size_t index = kind_id<util::remove_cref_t<decltype(g2)>>::value; disjoint_found[1][index] = true; disjoint_linear_boundary_found[1] = has_linear_boundary(g2, strategy); has_disjoint = true; } }, boost::begin(gc2_view) + id.gc_id)
```

<a id="sym-1651964"></a>

## boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10402::__anonda7af1c10502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 479 · function

```
boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10402::__anonda7af1c10502(auto const& g1)
```

Лямбда AST · строки 479–487

```
478 Захват лямбды — [&]
480 Если (! geometry::is_empty(g1))
482   Объявляет — static const std::size_t index = kind_id<util::remove_cref_t<decltype(g1)>>::value;
483   Записывает в disjoint_found[0][index] значение true
484   Записывает в disjoint_linear_boundary_found[0] значение has_linear_boundary(g1, strategy)
485   Записывает в has_disjoint значение true
```

<a id="sym-1651965"></a>

## boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10402::__anonda7af1c10602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 492 · function

```
boost::geometry::detail::relate::gc_gc::apply::__anonda7af1c10402::__anonda7af1c10602(auto const& g2)
```

Лямбда AST · строки 492–500

```
491 Захват лямбды — [&]
493 Если (! geometry::is_empty(g2))
495   Объявляет — static const std::size_t index = kind_id<util::remove_cref_t<decltype(g2)>>::value;
496   Записывает в disjoint_found[1][index] значение true
497   Записывает в disjoint_linear_boundary_found[1] значение has_linear_boundary(g2, strategy)
498   Записывает в has_disjoint значение true
```

<a id="sym-1651966"></a>

## boost::geometry::detail::relate::gc_gc::merge_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 548 · function

```
void boost::geometry::detail::relate::gc_gc::merge_geometry(Tuple & tuple,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 548–554

```
550 Объявляет — static const std::size_t index = kind_id<Geometry>::value;
551 Объявляет — typename boost::tuples::element<index, Tuple>::type temp_out;
552 Вызывает geometry::union_(boost::get<index>(tuple), geometry, temp_out, strategy)
553 Записывает в boost::get<index>(tuple) значение std::move(temp_out)
```

<a id="sym-1651967"></a>

## boost::geometry::detail::relate::gc_gc::subtract_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 557 · function

```
void boost::geometry::detail::relate::gc_gc::subtract_elements(Tuple & tuple,Strategy const & strategy)
```

AST · строки 557–583

```
559 Если (! geometry::is_empty(boost::get<1>(tuple)))
561   Если (! geometry::is_empty(boost::get<2>(tuple)))
563     Объявляет — typename boost::tuples::element<1, Tuple>::type mls;
564     Вызывает geometry::difference(boost::get<1>(tuple), boost::get<2>(tuple), mls, strategy)
565     Записывает в boost::get<1>(tuple) значение std::move(mls)
568 Если (! geometry::is_empty(boost::get<0>(tuple)))
570   Если (! geometry::is_empty(boost::get<2>(tuple)))
572     Объявляет — typename boost::tuples::element<0, Tuple>::type mpt;
573     Вызывает geometry::difference(boost::get<0>(tuple), boost::get<2>(tuple), mpt, strategy)
574     Записывает в boost::get<0>(tuple) значение std::move(mpt)
576   Если (! geometry::is_empty(boost::get<1>(tuple)))
578     Объявляет — typename boost::tuples::element<0, Tuple>::type mpt;
579     Вызывает geometry::difference(boost::get<0>(tuple), boost::get<1>(tuple), mpt, strategy)
580     Записывает в boost::get<0>(tuple) значение std::move(mpt)
```

<a id="sym-1651968"></a>

## boost::geometry::detail::relate::gc_gc::has_linear_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 590 · function

```
bool boost::geometry::detail::relate::gc_gc::has_linear_boundary(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 590–594

```
592 Объявляет — topology_check<Geometry, Strategy> tc(geometry, strategy);
593 Возвращает tc.has_boundary()
```

<a id="sym-1651969"></a>

## boost::geometry::detail::relate::gc_gc::has_linear_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 601 · function

```
bool boost::geometry::detail::relate::gc_gc::has_linear_boundary(Geometry const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 601–604

```
603 Возвращает false
```

<a id="sym-1651970"></a>

## boost::geometry::detail::relate::gc_gc::call_relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 608 · function

```
void boost::geometry::detail::relate::gc_gc::call_relate(Multi1 const & multi1,Multi2 const & multi2,Result & result,Strategy const & strategy)
```

AST · строки 608–615

```
611 Вызывает dispatch::relate < Multi1, Multi2 >::apply(multi1, multi2, result, strategy)
```

<a id="sym-1651971"></a>

## boost::geometry::detail::relate::gc_gc::call_relate_la

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 618 · function

```
void boost::geometry::detail::relate::gc_gc::call_relate_la(MLs const & mls,MPo const & mpo,MLsBoundary const & mls_boundary,Result & result,Strategy const & strategy)
```

AST · строки 618–623

```
622 Вызывает linear_areal<MLs, MPo>::apply(mls, mpo, mls_boundary, result, strategy)
```

<a id="sym-1651972"></a>

## boost::geometry::detail::relate::gc_gc::call_relate_al

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 626 · function

```
void boost::geometry::detail::relate::gc_gc::call_relate_al(MPo const & mls,MLs const & mpo,MLsBoundary const & mls_boundary,Result & result,Strategy const & strategy)
```

AST · строки 626–631

```
630 Вызывает areal_linear<MPo, MLs>::apply(mls, mpo, mls_boundary, result, strategy)
```

<a id="sym-1651973"></a>

## boost::geometry::detail::relate::gc_gc::call_relate_ll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 634 · function

```
void boost::geometry::detail::relate::gc_gc::call_relate_ll(MLs1 const & mls1,MLs2 const & mls2,MLs1Boundary const & mls1_boundary,MLs2Boundary const & mls2_boundary,Result & result,Strategy const & strategy)
```

AST · строки 634–641

```
639 Вызывает linear_linear<MLs1, MLs2>::apply(mls1, mls2, mls1_boundary, mls2_boundary, result, strategy)
```

<a id="sym-1651974"></a>

## boost::geometry::dispatch::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 666 · function

```
void boost::geometry::dispatch::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

AST · строки 666–672

```
670 Операция — using gc1_view_t = detail::geometry_collection_view<Geometry1>;
671 Вызывает relate<gc1_view_t, Geometry2>::apply(gc1_view_t(geometry1), geometry2, result, strategy)
```

<a id="sym-1651975"></a>

## boost::geometry::dispatch::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/implementation_gc.hpp, строка 681 · function

```
void boost::geometry::dispatch::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

AST · строки 681–687

```
685 Операция — using gc2_view_t = detail::geometry_collection_view<Geometry2>;
686 Вызывает relate<Geometry1, gc2_view_t>::apply(geometry1, gc2_view_t(geometry2), result, strategy)
```

<a id="sym-1651976"></a>

## boost::geometry::resolve_strategy::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 171 · function

```
void boost::geometry::resolve_strategy::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,ResultHandler & handler,Strategy const & strategy)
```

AST · строки 171–181

```
176 Вызывает dispatch::relate < Geometry1, Geometry2 >::apply(geometry1, geometry2, handler, strategy)
```

<a id="sym-1651977"></a>

## boost::geometry::resolve_strategy::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 188 · function

```
void boost::geometry::resolve_strategy::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,ResultHandler & handler,Strategy const & strategy)
```

AST · строки 188–200

```
193 Объявляет — using strategies::relate::services::strategy_converter;
194 Вызывает dispatch::relate < Geometry1, Geometry2 >::apply(geometry1, geometry2, handler, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1651978"></a>

## boost::geometry::resolve_strategy::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 207 · function

```
void boost::geometry::resolve_strategy::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,ResultHandler & handler,default_strategy)
```

AST · строки 207–223

```
212 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
218 Вызывает dispatch::relate < Geometry1, Geometry2 >::apply(geometry1, geometry2, handler, strategy_type())
```

<a id="sym-1651979"></a>

## boost::geometry::resolve_dynamic::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 240 · function

```
bool boost::geometry::resolve_dynamic::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Mask const & mask,Strategy const & strategy)
```

AST · строки 240–259

```
245 Вызывает concepts::check<Geometry1 const>()
246 Вызывает concepts::check<Geometry2 const>()
247 Вызывает assert_dimension_equal<Geometry1, Geometry2>()
249 Объявляет — typename detail::relate::result_handler_type < Geometry1, Geometry2, Mask >::type handler(mask);
256 Вызывает resolve_strategy::relate<Strategy>::apply(geometry1, geometry2, handler, strategy)
258 Возвращает handler.result()
```

<a id="sym-1651980"></a>

## boost::geometry::resolve_dynamic::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 266 · function

```
bool boost::geometry::resolve_dynamic::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Mask const & mask,Strategy const & strategy)
```

AST · строки 266–281

```
271 Объявляет — bool result = false;
272 Вызывает traits::visit<Geometry1>::apply([&](auto const& g1) { result = relate < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, mask, strategy); }, geometry1)
280 Возвращает result
```

<a id="sym-1651981"></a>

## boost::geometry::resolve_dynamic::relate::apply::__anon5c1e1e830102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 273 · function

```
boost::geometry::resolve_dynamic::relate::apply::__anon5c1e1e830102(auto const& g1)
```

Лямбда AST · строки 273–279

```
272 Захват лямбды — [&]
274 Записывает в result значение relate < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, mask, strategy)
```

<a id="sym-1651982"></a>

## boost::geometry::resolve_dynamic::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 288 · function

```
bool boost::geometry::resolve_dynamic::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Mask const & mask,Strategy const & strategy)
```

AST · строки 288–303

```
293 Объявляет — bool result = false;
294 Вызывает traits::visit<Geometry2>::apply([&](auto const& g2) { result = relate < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, mask, strategy); }, geometry2)
302 Возвращает result
```

<a id="sym-1651983"></a>

## boost::geometry::resolve_dynamic::relate::apply::__anon5c1e1e830202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 295 · function

```
boost::geometry::resolve_dynamic::relate::apply::__anon5c1e1e830202(auto const& g2)
```

Лямбда AST · строки 295–301

```
294 Захват лямбды — [&]
296 Записывает в result значение relate < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, mask, strategy)
```

<a id="sym-1651984"></a>

## boost::geometry::resolve_dynamic::relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 310 · function

```
bool boost::geometry::resolve_dynamic::relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Mask const & mask,Strategy const & strategy)
```

AST · строки 310–325

```
315 Объявляет — bool result = false;
316 Вызывает traits::visit<Geometry1, Geometry2>::apply([&](auto const& g1, auto const& g2) { result = relate < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, mask, strategy); }, geometry1, geometry2)
324 Возвращает result
```

<a id="sym-1651985"></a>

## boost::geometry::resolve_dynamic::relate::apply::__anon5c1e1e830302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 317 · function

```
boost::geometry::resolve_dynamic::relate::apply::__anon5c1e1e830302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 317–323

```
316 Захват лямбды — [&]
318 Записывает в result значение relate < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, mask, strategy)
```

<a id="sym-1651986"></a>

## boost::geometry::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 347 · function

```
bool boost::geometry::relate(Geometry1 const & geometry1,Geometry2 const & geometry2,Mask const & mask,Strategy const & strategy)
```

AST · строки 347–357

```
352 Возвращает resolve_dynamic::relate < Geometry1, Geometry2 >::apply(geometry1, geometry2, mask, strategy)
```

<a id="sym-1651987"></a>

## boost::geometry::relate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/interface.hpp, строка 373 · function

```
bool boost::geometry::relate(Geometry1 const & geometry1,Geometry2 const & geometry2,Mask const & mask)
```

AST · строки 373–382

```
377 Возвращает resolve_dynamic::relate < Geometry1, Geometry2 >::apply(geometry1, geometry2, mask, default_strategy())
```

<a id="sym-1651988"></a>

## boost::geometry::detail::relate::no_turns_la_linestring_pred::no_turns_la_linestring_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 58 · function

```
boost::geometry::detail::relate::no_turns_la_linestring_pred::no_turns_la_linestring_pred(Geometry2 const & geometry2,Result & res,Strategy const & strategy,BoundaryChecker const & boundary_checker)
```

AST · строки 58–87

```
62 Инициализирует — : m_geometry2(geometry2) , m_result(res) , m_strategy(strategy) , m_boundary_checker(boundary_checker) , m_interrupt_flags(0)
68 Если ( ! may_update<interior, interior, '1', TransposeResult>(m_result) )
70   Обновляет m_interrupt_flags операцией |= с 1
73 Если ( ! may_update<interior, exterior, '1', TransposeResult>(m_result) )
75   Обновляет m_interrupt_flags операцией |= с 2
78 Если ( ! may_update<boundary, interior, '0', TransposeResult>(m_result) )
80   Обновляет m_interrupt_flags операцией |= с 4
83 Если ( ! may_update<boundary, exterior, '0', TransposeResult>(m_result) )
85   Обновляет m_interrupt_flags операцией |= с 8
```

<a id="sym-1651989"></a>

## boost::geometry::detail::relate::no_turns_la_linestring_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 90 · function

```
bool boost::geometry::detail::relate::no_turns_la_linestring_pred::operator ()(Linestring const & linestring)
```

AST · строки 90–143

```
92 Объявляет — std::size_t const count = boost::size(linestring);
95 Если ( count < 2 )
99   Возвращает true
103 Если ( m_interrupt_flags == 0xF )
105   Возвращает false
108 Объявляет — int const pig = detail::within::point_in_geometry(range::front(linestring), m_geometry2, m_strategy);
113 Если ( pig > 0 )
115   Вызывает update<interior, interior, '1', TransposeResult>(m_result)
116   Обновляет m_interrupt_flags операцией |= с 1
118 Иначе
120   Вызывает update<interior, exterior, '1', TransposeResult>(m_result)
121   Обновляет m_interrupt_flags операцией |= с 2
125 Если ((m_interrupt_flags & 0xC) != 0xC // if wasn't already set && (m_boundary_checker.is_endpoint_boundary(range::front(linestring)) || m_boundary_checker.is_endpoint_boundary(range::back(linestring))))
129   Если ( pig > 0 )
131     Вызывает update<boundary, interior, '0', TransposeResult>(m_result)
132     Обновляет m_interrupt_flags операцией |= с 4
134   Иначе
136     Вызывает update<boundary, exterior, '0', TransposeResult>(m_result)
137     Обновляет m_interrupt_flags операцией |= с 8
141 Возвращает m_interrupt_flags != 0xF && ! m_result.interrupt
```

<a id="sym-1651990"></a>

## boost::geometry::detail::relate::no_turns_la_areal_pred::no_turns_la_areal_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 158 · function

```
boost::geometry::detail::relate::no_turns_la_areal_pred::no_turns_la_areal_pred(Result & res)
```

AST · строки 158–162

```
159 Инициализирует — : m_result(res) , interrupt(! may_update<interior, exterior, '2', TransposeResult>(m_result) && ! may_update<boundary, exterior, '1', TransposeResult>(m_result) )
162 Пустое тело функции.
```

<a id="sym-1651991"></a>

## boost::geometry::detail::relate::no_turns_la_areal_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 165 · function

```
bool boost::geometry::detail::relate::no_turns_la_areal_pred::operator ()(Areal const & areal)
```

AST · строки 165–189

```
167 Если ( interrupt )
169   Возвращает false
175 Операция — using point_type = geometry::point_type_t<Areal>;
176 Объявляет — typename helper_geometry<point_type>::type pt;
177 Объявляет — bool const ok = geometry::point_on_border(pt, areal);
180 Если ( !ok )
182   Возвращает true
185 Вызывает update<interior, exterior, '2', TransposeResult>(m_result)
186 Вызывает update<boundary, exterior, '1', TransposeResult>(m_result)
188 Возвращает false
```

<a id="sym-1651992"></a>

## boost::geometry::detail::relate::find_next_non_duplicated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 198 · function

```
It boost::geometry::detail::relate::find_next_non_duplicated(It first,It current,It last,Strategy const & strategy)
```

AST · строки 198–221

```
200 Вызывает BOOST_GEOMETRY_ASSERT(current != last)
202 Объявляет — It it = current;
203 Цикл — for (++it ; it != last ; ++it)
205   Если (! equals::equals_point_point(*current, *it, strategy))
207     Возвращает it
212 Цикл — for (it = first ; it != current ; ++it)
214   Если (! equals::equals_point_point(*current, *it, strategy))
216     Возвращает it
220 Возвращает current
```

<a id="sym-1651993"></a>

## boost::geometry::detail::relate::calculate_from_inside_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 231 · function

```
bool boost::geometry::detail::relate::calculate_from_inside_sides(Pi const & pi,Pj const & pj,Pk const & pk,Qi const &,Qj const & qj,Qk const & qk,Strategy const & strategy)
```

AST · строки 231–249

```
235 Объявляет — auto const side_strategy = strategy.side();
237 Объявляет — int const side_pk_p = side_strategy.apply(pi, pj, pk);
238 Объявляет — int const side_qk_p = side_strategy.apply(pi, pj, qk);
240 Если (! overlay::base_turn_handler::opposite(side_pk_p, side_qk_p))
242   Объявляет — int const side_pk_q2 = side_strategy.apply(qj, qk, pk);
243   Возвращает side_pk_q2 == -1
245 Иначе
247   Возвращает side_pk_p == -1
```

<a id="sym-1651994"></a>

## boost::geometry::detail::relate::calculate_from_inside

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 259 · function

```
bool boost::geometry::detail::relate::calculate_from_inside(Geometry1 const & geometry1,Geometry2 const & geometry2,Turn const & turn,Strategy const & strategy)
```

AST · строки 259–316

```
264 Объявляет — static const std::size_t op_id = OpId;
265 Объявляет — static const std::size_t other_op_id = (OpId + 1) % 2;
267 Если (turn.operations[op_id].position == overlay::position_front)
269   Возвращает false
272 Объявляет — auto const& range1 = sub_range(geometry1, turn.operations[op_id].seg_id);
274 Операция — using range2_view = detail::closed_clockwise_view<ring_type_t<Geometry2> const>;
275 Объявляет — range2_view const range2(sub_range(geometry2, turn.operations[other_op_id].seg_id));
277 Вызывает BOOST_GEOMETRY_ASSERT(boost::size(range1))
278 Объявляет — std::size_t const s2 = boost::size(range2);
279 Вызывает BOOST_GEOMETRY_ASSERT(s2 > 2)
280 Объявляет — std::size_t const seg_count2 = s2 - 1;
282 Объявляет — std::size_t const p_seg_ij = static_cast<std::size_t>(turn.operations[op_id].seg_id.segment_index);
283 Объявляет — std::size_t const q_seg_ij = static_cast<std::size_t>(turn.operations[other_op_id].seg_id.segment_index);
285 Вызывает BOOST_GEOMETRY_ASSERT(p_seg_ij + 1 < boost::size(range1))
286 Вызывает BOOST_GEOMETRY_ASSERT(q_seg_ij + 1 < s2)
288 Объявляет — auto const& pi = range::at(range1, p_seg_ij);
289 Объявляет — auto const& qi = range::at(range2, q_seg_ij);
290 Объявляет — auto const& qj = range::at(range2, q_seg_ij + 1);
292 Объявляет — bool const is_ip_qj = equals::equals_point_point(turn.point, qj, strategy);
297 Если (is_ip_qj)
299   Объявляет — std::size_t const q_seg_jk = (q_seg_ij + 1) % seg_count2;
302   Объявляет — auto qk_it = find_next_non_duplicated(boost::begin(range2), range::pos(range2, q_seg_jk), boost::end(range2), strategy);
309   Возвращает calculate_from_inside_sides(qi, turn.point, pi, qi, qj, *qk_it, strategy)
311 Иначе
314   Возвращает calculate_from_inside_sides(qi, turn.point, pi, qi, turn.point, qj, strategy)
```

<a id="sym-1651995"></a>

## boost::geometry::detail::relate::linear_areal::multi_turn_info::multi_turn_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 333 · function

```
boost::geometry::detail::relate::linear_areal::multi_turn_info::multi_turn_info()
```

AST · строки 333–333

```
333 Инициализирует — : priority(0)
333 Пустое тело функции.
```

<a id="sym-1651996"></a>

## boost::geometry::detail::relate::linear_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 348 · function

```
void boost::geometry::detail::relate::linear_areal::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

AST · строки 348–354

```
352 Объявляет — boundary_checker<Geometry1, Strategy> boundary_checker1(geometry1, strategy);
353 Вызывает apply(geometry1, geometry2, boundary_checker1, result, strategy)
```

<a id="sym-1651997"></a>

## boost::geometry::detail::relate::linear_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 357 · function

```
void boost::geometry::detail::relate::linear_areal::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,BoundaryChecker1 const & boundary_checker1,Result & result,Strategy const & strategy)
```

AST · строки 357–557

```
364 Вызывает update<exterior, exterior, result_dimension<Geometry2>::value, TransposeResult>(result)
366 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
368   Завершает вызов без значения
372 Операция — using turn_type = typename turn_info_type<Geometry1, Geometry2, Strategy>::type;
373 Объявляет — std::vector<turn_type> turns;
375 Объявляет — interrupt_policy_linear_areal<Geometry2, Result> interrupt_policy(geometry2, result);
377 Вызывает turns::get_turns<Geometry1, Geometry2>::apply(turns, geometry1, geometry2, interrupt_policy, strategy)
378 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
380   Завершает вызов без значения
383 Объявляет — no_turns_la_linestring_pred < Geometry2, Result, Strategy, BoundaryChecker1, TransposeResult > pred1(geometry2, result, strategy, boundary_checker1);
394 Вызывает for_each_disjoint_geometry_if<0, Geometry1>::apply(turns.begin(), turns.end(), geometry1, pred1)
395 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
397   Завершает вызов без значения
400 Объявляет — no_turns_la_areal_pred<Result, !TransposeResult> pred2(result);
401 Вызывает for_each_disjoint_geometry_if<1, Geometry2>::apply(turns.begin(), turns.end(), geometry2, pred2)
402 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
404   Завершает вызов без значения
407 Если ( turns.empty() )
409   Завершает вызов без значения
414 Вызывает update<exterior, interior, '2', TransposeResult>(result)
415 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
417   Завершает вызов без значения
421 Вызывает sort_dispatch(turns.begin(), turns.end(), strategy, util::is_multi<Geometry2>())
423 Объявляет — turns_analyser<turn_type> analyser;
424 Вызывает analyse_each_turn(result, analyser, turns.begin(), turns.end(), geometry1, geometry2, boundary_checker1, strategy)
430 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
432   Завершает вызов без значения
437 Если ( !interrupt_policy.is_boundary_found )
439   Вызывает update<exterior, boundary, '1', TransposeResult>(result)
442 Иначе
442   Если ( may_update<exterior, boundary, '1', TransposeResult>(result) )
453     Вызывает std::sort(turns.begin(), turns.end(), less_ring())
455     Объявляет — segment_identifier * prev_seg_id_ptr = NULL;
457     Цикл — for (auto it = turns.begin() ; it != turns.end() ; )
460       Если ( prev_seg_id_ptr == NULL || prev_seg_id_ptr->multi_index != it->operations[1].seg_id.multi_index )
464         Если ( it->operations[1].seg_id.ring_index > -1 )
467           Вызывает update<exterior, boundary, '1', TransposeResult>(result)
468           Выходит из ближайшего цикла или switch — break;
471         Если ( prev_seg_id_ptr != NULL )
473           Объявляет — signed_size_type const next_ring_index = prev_seg_id_ptr->ring_index + 1;
474           Вызывает BOOST_GEOMETRY_ASSERT(next_ring_index >= 0)
477           Если ( static_cast<std::size_t>(next_ring_index) < geometry::num_interior_rings( single_geometry(geometry2, *prev_seg_id_ptr)) )
482             Вызывает update<exterior, boundary, '1', TransposeResult>(result)
483             Выходит из ближайшего цикла или switch — break;
488       Иначе
491         Если ( prev_seg_id_ptr != NULL // just in case && prev_seg_id_ptr->ring_index + 1 < it->operations[1].seg_id.ring_index )
495           Вызывает update<exterior, boundary, '1', TransposeResult>(result)
496           Выходит из ближайшего цикла или switch — break;
500       Записывает в prev_seg_id_ptr значение boost::addressof(it->operations[1].seg_id)
503       Объявляет — has_boundary_intersection has_boundary_inters;
504       Объявляет — auto next = find_next_ring(it, turns.end(), has_boundary_inters);
507       Если ( !has_boundary_inters.result )
510         Вызывает update<exterior, boundary, '1', TransposeResult>(result)
511         Выходит из ближайшего цикла или switch — break;
514       Иначе
517         Операция — using less_t = turns::less<1, turns::less_op_areal_linear<1>, Strategy>;
518         Вызывает std::sort(it, next, less_t())
521         Объявляет — areal_boundary_analyser<turn_type> analyser;
522         Цикл — for (auto rit = it ; rit != next ; ++rit)
525           Если ( !analyser.apply(it, rit, next, strategy) )
526             Выходит из ближайшего цикла или switch — break;
530         Если ( analyser.is_union_detected )
533           Вызывает update<exterior, boundary, '1', TransposeResult>(result)
534           Выходит из ближайшего цикла или switch — break;
538       Записывает в it значение next
542     Если ( prev_seg_id_ptr != NULL )
544       Объявляет — signed_size_type const next_ring_index = prev_seg_id_ptr->ring_index + 1;
545       Вызывает BOOST_GEOMETRY_ASSERT(next_ring_index >= 0)
548       Если ( static_cast<std::size_t>(next_ring_index) < geometry::num_interior_rings( single_geometry(geometry2, *prev_seg_id_ptr)) )
553         Вызывает update<exterior, boundary, '1', TransposeResult>(result)
```

<a id="sym-1651998"></a>

## boost::geometry::detail::relate::linear_areal::for_each_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 560 · function

```
void boost::geometry::detail::relate::linear_areal::for_each_equal_range(It first,It last,Pred pred,Comp comp)
```

AST · строки 560–582

```
562 Если ( first == last )
564   Завершает вызов без значения
567 Объявляет — It first_equal = first;
568 Объявляет — It prev = first;
569 Цикл — for ( ++first ; ; ++first, ++prev )
571   Если ( first == last || !comp(*prev, *first) )
573     Вызывает pred(first_equal, first)
574     Записывает в first_equal значение first
577   Если ( first == last )
579     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1651999"></a>

## boost::geometry::detail::relate::linear_areal::same_ip::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 587 · function

```
bool boost::geometry::detail::relate::linear_areal::same_ip::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 587–591

```
589 Возвращает left.operations[0].seg_id == right.operations[0].seg_id && left.operations[0].fraction == right.operations[0].fraction
```

<a id="sym-1652000"></a>

## boost::geometry::detail::relate::linear_areal::same_ip_and_multi_index::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 597 · function

```
bool boost::geometry::detail::relate::linear_areal::same_ip_and_multi_index::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 597–601

```
599 Возвращает same_ip()(left, right) && left.operations[1].seg_id.multi_index == right.operations[1].seg_id.multi_index
```

