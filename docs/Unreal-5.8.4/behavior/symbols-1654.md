# Записи 1653001–1654000

[По модулям](README.md) · [Предыдущий том](symbols-1653.md) · [Следующий том](symbols-1655.md)

<a id="sym-1653001"></a>

## boost::geometry::adapt::bp::detail::modify::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 65 · function

```
void boost::geometry::adapt::bp::detail::modify::push_back(Ring &,Point const &)
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1653002"></a>

## boost::geometry::adapt::bp::ring_proxy::ring_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 93 · function

```
boost::geometry::adapt::bp::ring_proxy::ring_proxy(Polygon & p)
```

AST · строки 93–96

```
94 Инициализирует — : m_polygon_pointer(&p) , m_do_hole(false)
96 Пустое тело функции.
```

<a id="sym-1653003"></a>

## boost::geometry::adapt::bp::ring_proxy::ring_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 99 · function

```
boost::geometry::adapt::bp::ring_proxy::ring_proxy(Polygon & p,hole_iterator_type hole_it)
```

AST · строки 99–103

```
100 Инициализирует — : m_polygon_pointer(&p) , m_do_hole(true) , m_hole_it(hole_it)
103 Пустое тело функции.
```

<a id="sym-1653004"></a>

## boost::geometry::adapt::bp::ring_proxy::ring_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 106 · function

```
boost::geometry::adapt::bp::ring_proxy::ring_proxy()
```

AST · строки 106–109

```
107 Инициализирует — : m_polygon_pointer(&m_polygon_for_default_constructor) , m_do_hole(false)
109 Пустое тело функции.
```

<a id="sym-1653005"></a>

## boost::geometry::adapt::bp::ring_proxy::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 112 · function

```
iterator_type boost::geometry::adapt::bp::ring_proxy::begin() const
```

AST · строки 112–118

```
114 Возвращает m_do_hole ? boost::polygon::begin_points(*m_hole_it) : boost::polygon::begin_points(*m_polygon_pointer)
```

<a id="sym-1653006"></a>

## boost::geometry::adapt::bp::ring_proxy::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 120 · function

```
iterator_type boost::geometry::adapt::bp::ring_proxy::begin()
```

AST · строки 120–126

```
122 Возвращает m_do_hole ? boost::polygon::begin_points(*m_hole_it) : boost::polygon::begin_points(*m_polygon_pointer)
```

<a id="sym-1653007"></a>

## boost::geometry::adapt::bp::ring_proxy::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 128 · function

```
iterator_type boost::geometry::adapt::bp::ring_proxy::end() const
```

AST · строки 128–134

```
130 Возвращает m_do_hole ? boost::polygon::end_points(*m_hole_it) : boost::polygon::end_points(*m_polygon_pointer)
```

<a id="sym-1653008"></a>

## boost::geometry::adapt::bp::ring_proxy::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 136 · function

```
iterator_type boost::geometry::adapt::bp::ring_proxy::end()
```

AST · строки 136–142

```
138 Возвращает m_do_hole ? boost::polygon::end_points(*m_hole_it) : boost::polygon::end_points(*m_polygon_pointer)
```

<a id="sym-1653009"></a>

## boost::geometry::adapt::bp::ring_proxy::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 145 · function

```
void boost::geometry::adapt::bp::ring_proxy::clear()
```

AST · строки 145–158

```
147 Объявляет — Polygon p;
148 Если (m_do_hole)
152 Иначе
154   Вызывает boost::polygon::set_points(*m_polygon_pointer, boost::polygon::begin_points(p), boost::polygon::end_points(p))
```

<a id="sym-1653010"></a>

## boost::geometry::adapt::bp::ring_proxy::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 160 · function

```
void boost::geometry::adapt::bp::ring_proxy::resize(std::size_t)
```

AST · строки 160–170

```
162 Если (m_do_hole)
166 Иначе
```

<a id="sym-1653011"></a>

## boost::geometry::adapt::bp::ring_proxy::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 175 · function

```
void boost::geometry::adapt::bp::ring_proxy::push_back(Point const & point)
```

AST · строки 175–192

```
177 Если (m_do_hole)
188 Иначе
190   Вызывает detail::modify<is_mutable>::push_back(*m_polygon_pointer, point)
```

<a id="sym-1653012"></a>

## boost::geometry::adapt::bp::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 208 · function

```
boost::geometry::adapt::bp::ring_proxy<Polygon>::iterator_type boost::geometry::adapt::bp::range_begin(boost::geometry::adapt::bp::ring_proxy<Polygon> & proxy)
```

Возвращает результат proxy.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает proxy.begin()
```

<a id="sym-1653013"></a>

## boost::geometry::adapt::bp::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 215 · function

```
boost::geometry::adapt::bp::ring_proxy<Polygon const>::iterator_type boost::geometry::adapt::bp::range_begin(boost::geometry::adapt::bp::ring_proxy<Polygon const> const & proxy)
```

Возвращает результат proxy.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает proxy.begin()
```

<a id="sym-1653014"></a>

## boost::geometry::adapt::bp::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 222 · function

```
boost::geometry::adapt::bp::ring_proxy<Polygon>::iterator_type boost::geometry::adapt::bp::range_end(boost::geometry::adapt::bp::ring_proxy<Polygon> & proxy)
```

Возвращает результат proxy.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает proxy.end()
```

<a id="sym-1653015"></a>

## boost::geometry::adapt::bp::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 229 · function

```
boost::geometry::adapt::bp::ring_proxy<Polygon const>::iterator_type boost::geometry::adapt::bp::range_end(boost::geometry::adapt::bp::ring_proxy<Polygon const> const & proxy)
```

Возвращает результат proxy.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает proxy.end()
```

<a id="sym-1653016"></a>

## boost::geometry::traits::clear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 259 · function

```
void boost::geometry::traits::clear::apply(adapt::bp::ring_proxy<Polygon> proxy)
```

Передаёт управление proxy.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает proxy.clear()
```

<a id="sym-1653017"></a>

## boost::geometry::traits::resize::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 269 · function

```
void boost::geometry::traits::resize::apply(adapt::bp::ring_proxy<Polygon> proxy,std::size_t new_size)
```

Передаёт управление proxy.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает proxy.resize(new_size)
```

<a id="sym-1653018"></a>

## boost::geometry::traits::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 278 · function

```
void boost::geometry::traits::push_back::apply(adapt::bp::ring_proxy<Polygon> proxy,typename boost::polygon::polygon_traits<Polygon>::point_type const & point)
```

Передаёт управление proxy.push_back с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 278–282

```
281 Вызывает proxy.push_back(point)
```

<a id="sym-1653019"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_tuple.hpp, строка 83 · function

```
T1 boost::geometry::traits::access::get(boost::tuple<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10> const & point)
```

AST · строки 83–87

```
86 Возвращает point.template get<Dimension>()
```

<a id="sym-1653020"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_tuple.hpp, строка 89 · function

```
void boost::geometry::traits::access::set(boost::tuple<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10> & point,T1 const & value)
```

AST · строки 89–94

```
93 Записывает в point.template get<Dimension>() значение value
```

<a id="sym-1653021"></a>

## boost::geometry::traits::visit::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant.hpp, строка 95 · function

```
boost::geometry::traits::visit::visitor::visitor(Function function)
```

AST · строки 95–97

```
96 Инициализирует — : m_function(function)
97 Пустое тело функции.
```

<a id="sym-1653022"></a>

## boost::geometry::traits::visit::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant.hpp, строка 100 · function

```
void boost::geometry::traits::visit::visitor::operator ()(Geometry && geometry)
```

AST · строки 100–103

```
102 Вызывает m_function(std::forward<Geometry>(geometry))
```

<a id="sym-1653023"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant.hpp, строка 109 · function

```
void boost::geometry::traits::visit::apply(Function function,Variant && variant)
```

AST · строки 109–113

```
111 Объявляет — visitor<Function> visitor(function);
112 Вызывает boost::apply_visitor(visitor, std::forward<Variant>(variant))
```

<a id="sym-1653024"></a>

## boost::geometry::traits::visit::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant.hpp, строка 123 · function

```
boost::geometry::traits::visit::visitor::visitor(Function function)
```

AST · строки 123–125

```
124 Инициализирует — : m_function(function)
125 Пустое тело функции.
```

<a id="sym-1653025"></a>

## boost::geometry::traits::visit::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant.hpp, строка 128 · function

```
void boost::geometry::traits::visit::visitor::operator ()(Geometry1 && geometry1,Geometry2 && geometry2)
```

AST · строки 128–132

```
130 Вызывает m_function(std::forward<Geometry1>(geometry1), std::forward<Geometry2>(geometry2))
```

<a id="sym-1653026"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant.hpp, строка 138 · function

```
void boost::geometry::traits::visit::apply(Function function,Variant1 && variant1,Variant2 && variant2)
```

AST · строки 138–144

```
140 Объявляет — visitor<Function> visitor(function);
141 Вызывает boost::apply_visitor(visitor, std::forward<Variant1>(variant1), std::forward<Variant2>(variant2))
```

<a id="sym-1653027"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant2.hpp, строка 41 · function

```
void boost::geometry::traits::visit::apply(Function && function,Variant && variant)
```

AST · строки 41–45

```
43 Вызывает boost::variant2::visit(std::forward<Function>(function), std::forward<Variant>(variant))
```

<a id="sym-1653028"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_variant2.hpp, строка 52 · function

```
void boost::geometry::traits::visit::apply(Function && function,Variant1 && variant1,Variant2 && variant2)
```

AST · строки 52–57

```
54 Вызывает boost::variant2::visit(std::forward<Function>(function), std::forward<Variant1>(variant1), std::forward<Variant2>(variant2))
```

<a id="sym-1653029"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/c_array.hpp, строка 86 · function

```
CoordinateType boost::geometry::traits::access::get(CoordinateType const p[DimensionCount])
```

Возвращает результат индексирования p значением Dimension. Проверка допустимости индекса внутри оператора [] зависит от типа p.

AST · строки 86–89

```
88 Возвращает p[Dimension]
```

<a id="sym-1653030"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/c_array.hpp, строка 91 · function

```
void boost::geometry::traits::access::set(CoordinateType p[DimensionCount],CoordinateType const & value)
```

AST · строки 91–95

```
94 Записывает в p[Dimension] значение value
```

<a id="sym-1653031"></a>

## boost::geometry::detail::visit_any::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/detail/any.hpp, строка 37 · function

```
bool boost::geometry::detail::visit_any::apply(Function && function,Any && any)
```

AST · строки 37–43

```
39 Возвращает visit_any<CastPolicy, TypeSequence, M>::template apply<Offset>( std::forward<Function>(function), std::forward<Any>(any)) || visit_any<CastPolicy, TypeSequence, N - M>::template apply<Offset + M>( std::forward<Function>(function), std::forward<Any>(any))
```

<a id="sym-1653032"></a>

## boost::geometry::detail::visit_any::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/detail/any.hpp, строка 50 · function

```
bool boost::geometry::detail::visit_any::apply(Function && function,Any && any)
```

AST · строки 50–69

```
52 Операция — using elem_t = typename util::sequence_element<Offset, TypeSequence>::type;
53 Операция — using geom_t = util::transcribe_const_t<std::remove_reference_t<Any>, elem_t>;
54 Объявляет — geom_t * g = CastPolicy::template apply<geom_t>(&any);
55 Если (g != nullptr)
57   Операция — using geom_ref_t = std::conditional_t < std::is_rvalue_reference<decltype(any)>::value, geom_t&&, geom_t& >;
62   Вызывает function(static_cast<geom_ref_t>(*g))
63   Возвращает true
65 Иначе
67   Возвращает false
```

<a id="sym-1653033"></a>

## boost::geometry::detail::visit_any::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/detail/any.hpp, строка 76 · function

```
bool boost::geometry::detail::visit_any::apply(Function &&,Any &&)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–79

```
78 Возвращает false
```

<a id="sym-1653034"></a>

## boost::geometry::detail::std_any_cast_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_any.hpp, строка 40 · function

```
T * boost::geometry::detail::std_any_cast_policy::apply(Any * any_ptr)
```

AST · строки 40–43

```
42 Возвращает std::any_cast<T>(any_ptr)
```

<a id="sym-1653035"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_any.hpp, строка 62 · function

```
void boost::geometry::traits::visit::apply(Function && function,Any && any)
```

AST · строки 62–69

```
64 Операция — using types_t = typename geometry_types<util::remove_cref_t<Any>>::type;
65 Вызывает geometry::detail::visit_any < geometry::detail::std_any_cast_policy, types_t >::template apply<0>(std::forward<Function>(function), std::forward<Any>(any))
```

<a id="sym-1653036"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_array.hpp, строка 91 · function

```
CoordinateType boost::geometry::traits::access::get(std::array<CoordinateType,DimensionCount> const & a)
```

Возвращает результат индексирования a значением Dimension. Проверка допустимости индекса внутри оператора [] зависит от типа a.

AST · строки 91–94

```
93 Возвращает a[Dimension]
```

<a id="sym-1653037"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_array.hpp, строка 96 · function

```
void boost::geometry::traits::access::set(std::array<CoordinateType,DimensionCount> & a,CoordinateType const & value)
```

AST · строки 96–100

```
99 Записывает в a[Dimension] значение value
```

<a id="sym-1653038"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_pair_as_segment.hpp, строка 62 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(std::pair<Point,Point> const & s)
```

AST · строки 62–65

```
64 Возвращает geometry::get<Dimension>(s.first)
```

<a id="sym-1653039"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_pair_as_segment.hpp, строка 67 · function

```
void boost::geometry::traits::indexed_access::set(std::pair<Point,Point> & s,coordinate_type const & value)
```

AST · строки 67–70

```
69 Вызывает geometry::set<Dimension>(s.first, value)
```

<a id="sym-1653040"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_pair_as_segment.hpp, строка 79 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(std::pair<Point,Point> const & s)
```

AST · строки 79–82

```
81 Возвращает geometry::get<Dimension>(s.second)
```

<a id="sym-1653041"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_pair_as_segment.hpp, строка 84 · function

```
void boost::geometry::traits::indexed_access::set(std::pair<Point,Point> & s,coordinate_type const & value)
```

AST · строки 84–87

```
86 Вызывает geometry::set<Dimension>(s.second, value)
```

<a id="sym-1653042"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_variant.hpp, строка 45 · function

```
void boost::geometry::traits::visit::apply(Function && function,Variant && variant)
```

AST · строки 45–49

```
47 Вызывает std::visit(std::forward<Function>(function), std::forward<Variant>(variant))
```

<a id="sym-1653043"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/std_variant.hpp, строка 56 · function

```
void boost::geometry::traits::visit::apply(Function && function,Variant1 && variant1,Variant2 && variant2)
```

AST · строки 56–61

```
58 Вызывает std::visit(std::forward<Function>(function), std::forward<Variant1>(variant1), std::forward<Variant2>(variant2))
```

<a id="sym-1653044"></a>

## boost::geometry::model::box::box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 77 · prototype

```
boost::geometry::model::box::box()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653045"></a>

## boost::geometry::model::box::box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 101 · function

```
boost::geometry::model::box::box(Point const & min_corner,Point const & max_corner)
```

AST · строки 101–109

```
103 Вызывает geometry::convert(min_corner, m_min_corner)
104 Вызывает geometry::convert(max_corner, m_max_corner)
106 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
107   Записывает в m_created значение 1
```

<a id="sym-1653046"></a>

## boost::geometry::model::box::box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 126 · function

```
boost::geometry::model::box::box(Point const & min_corner,Point const & max_corner)
```

AST · строки 126–133

```
127 Инициализирует — : m_min_corner(min_corner) , m_max_corner(max_corner)
130 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
131   Записывает в m_created значение 1
```

<a id="sym-1653047"></a>

## boost::geometry::model::box::min_corner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 138 · function

```
Point const & boost::geometry::model::box::min_corner() const
```

Границы Ctags · строки 138–144

```
140 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
141   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
143 Возвращает m_min_corner
```

<a id="sym-1653048"></a>

## boost::geometry::model::box::max_corner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 149 · function

```
Point const & boost::geometry::model::box::max_corner() const
```

Границы Ctags · строки 149–155

```
151 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
152   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
154 Возвращает m_max_corner
```

<a id="sym-1653049"></a>

## boost::geometry::model::box::min_corner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 157 · function

```
Point & boost::geometry::model::box::min_corner()
```

Границы Ctags · строки 157–163

```
159 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
160   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
162 Возвращает m_min_corner
```

<a id="sym-1653050"></a>

## boost::geometry::model::box::max_corner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 165 · function

```
Point & boost::geometry::model::box::max_corner()
```

Границы Ctags · строки 165–171

```
167 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
168   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
170 Возвращает m_max_corner
```

<a id="sym-1653051"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 209 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(model::box<Point> const & b)
```

AST · строки 209–212

```
211 Возвращает geometry::get<Dimension>(b.min_corner())
```

<a id="sym-1653052"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 214 · function

```
void boost::geometry::traits::indexed_access::set(model::box<Point> & b,coordinate_type const & value)
```

AST · строки 214–217

```
216 Вызывает geometry::set<Dimension>(b.min_corner(), value)
```

<a id="sym-1653053"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 225 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(model::box<Point> const & b)
```

AST · строки 225–228

```
227 Возвращает geometry::get<Dimension>(b.max_corner())
```

<a id="sym-1653054"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 230 · function

```
void boost::geometry::traits::indexed_access::set(model::box<Point> & b,coordinate_type const & value)
```

AST · строки 230–233

```
232 Вызывает geometry::set<Dimension>(b.max_corner(), value)
```

<a id="sym-1653055"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/box.hpp, строка 243 · function

```
box_type boost::geometry::traits::make::apply(Point const & min_corner,Point const & max_corner)
```

Возвращает результат box_type с аргументами min_corner, max_corner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает box_type(min_corner, max_corner)
```

<a id="sym-1653056"></a>

## boost::geometry::concepts::Box::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/box_concept.hpp, строка 47 · function

```
void boost::geometry::concepts::Box::dimension_checker::apply()
```

AST · строки 47–52

```
49 Объявляет — Geometry* b = 0;
50 Вызывает geometry::set<Index, Dimension>(*b, geometry::get<Index, Dimension>(*b))
51 Вызывает dimension_checker<Index, Dimension + 1, DimensionCount>::apply()
```

<a id="sym-1653057"></a>

## boost::geometry::concepts::Box::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/box_concept.hpp, строка 58 · function

```
void boost::geometry::concepts::Box::dimension_checker::apply()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1653058"></a>

## boost::geometry::concepts::Box::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/box_concept.hpp, строка 62 · function

```
boost::geometry::concepts::Box::BOOST_CONCEPT_USAGE(Box)
```

AST · строки 62–67

```
64 Объявляет — static const std::size_t n = dimension<Geometry>::type::value;
65 Вызывает dimension_checker<min_corner, 0, n>::apply()
66 Вызывает dimension_checker<max_corner, 0, n>::apply()
```

<a id="sym-1653059"></a>

## boost::geometry::concepts::ConstBox::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/box_concept.hpp, строка 93 · function

```
void boost::geometry::concepts::ConstBox::dimension_checker::apply()
```

AST · строки 93–99

```
95 Объявляет — const Geometry* b = 0;
96 Объявляет — coordinate_type coord(geometry::get<Index, Dimension>(*b));
97 Вызывает boost::ignore_unused(coord)
98 Вызывает dimension_checker<Index, Dimension + 1, DimensionCount>::apply()
```

<a id="sym-1653060"></a>

## boost::geometry::concepts::ConstBox::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/box_concept.hpp, строка 105 · function

```
void boost::geometry::concepts::ConstBox::dimension_checker::apply()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1653061"></a>

## boost::geometry::concepts::ConstBox::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/box_concept.hpp, строка 109 · function

```
boost::geometry::concepts::ConstBox::BOOST_CONCEPT_USAGE(ConstBox)
```

AST · строки 109–114

```
111 Объявляет — static const std::size_t n = dimension<Geometry>::type::value;
112 Вызывает dimension_checker<min_corner, 0, n>::apply()
113 Вызывает dimension_checker<max_corner, 0, n>::apply()
```

<a id="sym-1653062"></a>

## boost::geometry::concepts::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/check.hpp, строка 53 · function

```
void boost::geometry::concepts::check()
```

AST с фрагментами · строки 53–56

```
55 Вызывает BOOST_CONCEPT_ASSERT((typename concept_type<Geometry>::type))
```

<a id="sym-1653063"></a>

## boost::geometry::concepts::check_concepts_and_equal_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/check.hpp, строка 69 · function

```
void boost::geometry::concepts::check_concepts_and_equal_dimensions()
```

AST · строки 69–78

```
71 Вызывает check<Geometry1>()
72 Вызывает check<Geometry2>()
73 Вызывает assert_dimension_equal < typename geometry::detail::first_geometry_type<Geometry1>::type, typename geometry::detail::first_geometry_type<Geometry2>::type >()
```

<a id="sym-1653064"></a>

## boost::geometry::concepts::detail::GeometryType::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/dynamic_geometry_concept.hpp, строка 46 · function

```
boost::geometry::concepts::detail::GeometryType::BOOST_CONCEPT_USAGE(GeometryType)
```

AST · строки 46–51

```
48 Объявляет — Geometry* dg = nullptr;
49 Объявляет — SubGeometry* sg = nullptr;
50 Записывает в *dg значение std::move(*sg)
```

<a id="sym-1653065"></a>

## boost::geometry::concepts::DynamicGeometry::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/dynamic_geometry_concept.hpp, строка 71 · function

```
boost::geometry::concepts::DynamicGeometry::BOOST_CONCEPT_USAGE(DynamicGeometry)
```

AST · строки 71–75

```
73 Объявляет — Geometry* dg = nullptr;
74 Вызывает traits::visit<Geometry>::apply([](auto &&) {}, *dg)
```

<a id="sym-1653066"></a>

## boost::geometry::concepts::DynamicGeometry::BOOST_CONCEPT_USAGE::__anon3b2712e70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/dynamic_geometry_concept.hpp, строка 74 · function

```
boost::geometry::concepts::DynamicGeometry::BOOST_CONCEPT_USAGE::__anon3b2712e70102(auto &&)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Пустое тело функции.
```

<a id="sym-1653067"></a>

## boost::geometry::concepts::ConstDynamicGeometry::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/dynamic_geometry_concept.hpp, строка 87 · function

```
boost::geometry::concepts::ConstDynamicGeometry::BOOST_CONCEPT_USAGE(ConstDynamicGeometry)
```

AST · строки 87–91

```
89 Объявляет — Geometry const* dg = nullptr;
90 Вызывает traits::visit<Geometry>::apply([](auto &&) {}, *dg)
```

<a id="sym-1653068"></a>

## boost::geometry::concepts::ConstDynamicGeometry::BOOST_CONCEPT_USAGE::__anon3b2712e70202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/dynamic_geometry_concept.hpp, строка 90 · function

```
boost::geometry::concepts::ConstDynamicGeometry::BOOST_CONCEPT_USAGE::__anon3b2712e70202(auto &&)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Пустое тело функции.
```

<a id="sym-1653069"></a>

## boost::geometry::concepts::detail::GeometryType::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/geometry_collection_concept.hpp, строка 69 · function

```
boost::geometry::concepts::detail::GeometryType::BOOST_CONCEPT_USAGE(GeometryType)
```

AST · строки 69–74

```
71 Объявляет — Geometry* gc = nullptr;
72 Объявляет — SubGeometry* sg = nullptr;
73 Вызывает traits::emplace_back<Geometry>::apply(*gc, std::move(*sg))
```

<a id="sym-1653070"></a>

## boost::geometry::concepts::GeometryCollection::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/geometry_collection_concept.hpp, строка 114 · function

```
boost::geometry::concepts::GeometryCollection::BOOST_CONCEPT_USAGE(GeometryCollection)
```

AST · строки 114–119

```
116 Объявляет — Geometry* gc = nullptr;
117 Вызывает traits::clear<Geometry>::apply(*gc)
118 Вызывает traits::iter_visit<Geometry>::apply([](auto &&) {}, boost::begin(*gc))
```

<a id="sym-1653071"></a>

## boost::geometry::concepts::GeometryCollection::BOOST_CONCEPT_USAGE::__anone53d154e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/geometry_collection_concept.hpp, строка 118 · function

```
boost::geometry::concepts::GeometryCollection::BOOST_CONCEPT_USAGE::__anone53d154e0102(auto &&)
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — []
118 Пустое тело функции.
```

<a id="sym-1653072"></a>

## boost::geometry::concepts::ConstGeometryCollection::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/geometry_collection_concept.hpp, строка 132 · function

```
boost::geometry::concepts::ConstGeometryCollection::BOOST_CONCEPT_USAGE(ConstGeometryCollection)
```

AST · строки 132–136

```
134 Объявляет — Geometry const* gc = nullptr;
135 Вызывает traits::iter_visit<Geometry>::apply([](auto &&) {}, boost::begin(*gc))
```

<a id="sym-1653073"></a>

## boost::geometry::concepts::ConstGeometryCollection::BOOST_CONCEPT_USAGE::__anone53d154e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/geometry_collection_concept.hpp, строка 135 · function

```
boost::geometry::concepts::ConstGeometryCollection::BOOST_CONCEPT_USAGE::__anone53d154e0202(auto &&)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — []
135 Пустое тело функции.
```

<a id="sym-1653074"></a>

## boost::geometry::concepts::Linestring::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/linestring_concept.hpp, строка 49 · function

```
boost::geometry::concepts::Linestring::BOOST_CONCEPT_USAGE(Linestring)
```

AST · строки 49–56

```
51 Объявляет — Geometry* ls = 0;
52 Вызывает traits::clear<Geometry>::apply(*ls)
53 Вызывает traits::resize<Geometry>::apply(*ls, 0)
54 Объявляет — point_type* point = 0;
55 Вызывает traits::push_back<Geometry>::apply(*ls, *point)
```

<a id="sym-1653075"></a>

## boost::geometry::concepts::ConstLinestring::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/linestring_concept.hpp, строка 81 · function

```
boost::geometry::concepts::ConstLinestring::BOOST_CONCEPT_USAGE(ConstLinestring)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1653076"></a>

## boost::geometry::concepts::MultiLinestring::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/multi_linestring_concept.hpp, строка 46 · function

```
boost::geometry::concepts::MultiLinestring::BOOST_CONCEPT_USAGE(MultiLinestring)
```

AST · строки 46–53

```
48 Объявляет — Geometry* mls = 0;
49 Вызывает traits::clear<Geometry>::apply(*mls)
50 Вызывает traits::resize<Geometry>::apply(*mls, 0)
51 Объявляет — linestring_type* ls = 0;
52 Вызывает traits::push_back<Geometry>::apply(*mls, std::move(*ls))
```

<a id="sym-1653077"></a>

## boost::geometry::concepts::ConstMultiLinestring::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/multi_linestring_concept.hpp, строка 74 · function

```
boost::geometry::concepts::ConstMultiLinestring::BOOST_CONCEPT_USAGE(ConstMultiLinestring)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1653078"></a>

## boost::geometry::concepts::MultiPoint::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/multi_point_concept.hpp, строка 48 · function

```
boost::geometry::concepts::MultiPoint::BOOST_CONCEPT_USAGE(MultiPoint)
```

AST · строки 48–55

```
50 Объявляет — Geometry* mp = 0;
51 Вызывает traits::clear<Geometry>::apply(*mp)
52 Вызывает traits::resize<Geometry>::apply(*mp, 0)
53 Объявляет — point_type* point = 0;
54 Вызывает traits::push_back<Geometry>::apply(*mp, *point)
```

<a id="sym-1653079"></a>

## boost::geometry::concepts::ConstMultiPoint::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/multi_point_concept.hpp, строка 76 · function

```
boost::geometry::concepts::ConstMultiPoint::BOOST_CONCEPT_USAGE(ConstMultiPoint)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1653080"></a>

## boost::geometry::concepts::MultiPolygon::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/multi_polygon_concept.hpp, строка 46 · function

```
boost::geometry::concepts::MultiPolygon::BOOST_CONCEPT_USAGE(MultiPolygon)
```

AST · строки 46–54

```
48 Объявляет — Geometry* mp = 0;
49 Вызывает traits::clear<Geometry>::apply(*mp)
50 Вызывает traits::resize<Geometry>::apply(*mp, 0)
52 Объявляет — polygon_type* poly = 0;
53 Вызывает traits::push_back<Geometry>::apply(*mp, std::move(*poly))
```

<a id="sym-1653081"></a>

## boost::geometry::concepts::ConstMultiPolygon::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/multi_polygon_concept.hpp, строка 75 · function

```
boost::geometry::concepts::ConstMultiPolygon::BOOST_CONCEPT_USAGE(ConstMultiPolygon)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1653082"></a>

## boost::geometry::concepts::Point::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/point_concept.hpp, строка 56 · function

```
void boost::geometry::concepts::Point::dimension_checker::apply()
```

AST · строки 56–61

```
58 Объявляет — P* p = 0;
59 Вызывает geometry::set<Dimension>(*p, geometry::get<Dimension>(*p))
60 Вызывает dimension_checker<P, Dimension+1, DimensionCount>::apply()
```

<a id="sym-1653083"></a>

## boost::geometry::concepts::Point::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/point_concept.hpp, строка 68 · function

```
void boost::geometry::concepts::Point::dimension_checker::apply()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1653084"></a>

## boost::geometry::concepts::Point::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/point_concept.hpp, строка 74 · function

```
boost::geometry::concepts::Point::BOOST_CONCEPT_USAGE(Point)
```

AST · строки 74–77

```
76 Вызывает dimension_checker<Geometry, 0, ccount>::apply()
```

<a id="sym-1653085"></a>

## boost::geometry::concepts::ConstPoint::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/point_concept.hpp, строка 109 · function

```
void boost::geometry::concepts::ConstPoint::dimension_checker::apply()
```

AST · строки 109–115

```
111 Объявляет — const P* p = 0;
112 Объявляет — ctype coord(geometry::get<Dimension>(*p));
113 Вызывает boost::ignore_unused(p, coord)
114 Вызывает dimension_checker<P, Dimension+1, DimensionCount>::apply()
```

<a id="sym-1653086"></a>

## boost::geometry::concepts::ConstPoint::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/point_concept.hpp, строка 122 · function

```
void boost::geometry::concepts::ConstPoint::dimension_checker::apply()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1653087"></a>

## boost::geometry::concepts::ConstPoint::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/point_concept.hpp, строка 128 · function

```
boost::geometry::concepts::ConstPoint::BOOST_CONCEPT_USAGE(ConstPoint)
```

AST · строки 128–131

```
130 Вызывает dimension_checker<Geometry, 0, ccount>::apply()
```

<a id="sym-1653088"></a>

## boost::geometry::concepts::Polygon::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/polygon_concept.hpp, строка 66 · function

```
void boost::geometry::concepts::Polygon::checker::apply()
```

AST · строки 66–78

```
68 Объявляет — polygon_type* poly = 0;
69 Объявляет — polygon_type const* cpoly = poly;
71 Объявляет — ring_mutable_type e = traits::exterior_ring<PolygonType>::get(*poly);
72 Объявляет — interior_mutable_type i = traits::interior_rings<PolygonType>::get(*poly);
73 Объявляет — ring_const_type ce = traits::exterior_ring<PolygonType>::get(*cpoly);
74 Объявляет — interior_const_type ci = traits::interior_rings<PolygonType>::get(*cpoly);
76 Вызывает boost::ignore_unused(poly, cpoly)
77 Вызывает boost::ignore_unused(e, i, ce, ci)
```

<a id="sym-1653089"></a>

## boost::geometry::concepts::Polygon::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/polygon_concept.hpp, строка 83 · function

```
boost::geometry::concepts::Polygon::BOOST_CONCEPT_USAGE(Polygon)
```

Передаёт управление checker::apply без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает checker::apply()
```

<a id="sym-1653090"></a>

## boost::geometry::concepts::ConstPolygon::checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/polygon_concept.hpp, строка 115 · function

```
void boost::geometry::concepts::ConstPolygon::checker::apply()
```

AST · строки 115–123

```
117 Объявляет — const_polygon_type const* cpoly = 0;
119 Объявляет — ring_const_type ce = traits::exterior_ring<const_polygon_type>::get(*cpoly);
120 Объявляет — interior_const_type ci = traits::interior_rings<const_polygon_type>::get(*cpoly);
122 Вызывает boost::ignore_unused(ce, ci, cpoly)
```

<a id="sym-1653091"></a>

## boost::geometry::concepts::ConstPolygon::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/polygon_concept.hpp, строка 128 · function

```
boost::geometry::concepts::ConstPolygon::BOOST_CONCEPT_USAGE(ConstPolygon)
```

Передаёт управление checker::apply без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает checker::apply()
```

<a id="sym-1653092"></a>

## boost::geometry::concepts::Ring::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/ring_concept.hpp, строка 48 · function

```
boost::geometry::concepts::Ring::BOOST_CONCEPT_USAGE(Ring)
```

AST · строки 48–55

```
50 Объявляет — Geometry* ring = 0;
51 Вызывает traits::clear<Geometry>::apply(*ring)
52 Вызывает traits::resize<Geometry>::apply(*ring, 0)
53 Объявляет — point_type* point = 0;
54 Вызывает traits::push_back<Geometry>::apply(*ring, *point)
```

<a id="sym-1653093"></a>

## boost::geometry::concepts::ConstRing::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/ring_concept.hpp, строка 78 · function

```
boost::geometry::concepts::ConstRing::BOOST_CONCEPT_USAGE(ConstRing)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1653094"></a>

## boost::geometry::concepts::Segment::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/segment_concept.hpp, строка 47 · function

```
void boost::geometry::concepts::Segment::dimension_checker::apply()
```

AST · строки 47–52

```
49 Объявляет — Geometry* s = 0;
50 Вызывает geometry::set<Index, Dimension>(*s, geometry::get<Index, Dimension>(*s))
51 Вызывает dimension_checker<Index, Dimension + 1, DimensionCount>::apply()
```

<a id="sym-1653095"></a>

## boost::geometry::concepts::Segment::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/segment_concept.hpp, строка 58 · function

```
void boost::geometry::concepts::Segment::dimension_checker::apply()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1653096"></a>

## boost::geometry::concepts::Segment::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/segment_concept.hpp, строка 63 · function

```
boost::geometry::concepts::Segment::BOOST_CONCEPT_USAGE(Segment)
```

AST · строки 63–68

```
65 Объявляет — static const size_t n = dimension<point_type>::type::value;
66 Вызывает dimension_checker<0, 0, n>::apply()
67 Вызывает dimension_checker<1, 0, n>::apply()
```

<a id="sym-1653097"></a>

## boost::geometry::concepts::ConstSegment::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/segment_concept.hpp, строка 92 · function

```
void boost::geometry::concepts::ConstSegment::dimension_checker::apply()
```

AST · строки 92–98

```
94 Объявляет — const Geometry* s = 0;
95 Объявляет — coordinate_type coord(geometry::get<Index, Dimension>(*s));
96 Вызывает boost::ignore_unused(coord)
97 Вызывает dimension_checker<Index, Dimension + 1, DimensionCount>::apply()
```

<a id="sym-1653098"></a>

## boost::geometry::concepts::ConstSegment::dimension_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/segment_concept.hpp, строка 104 · function

```
void boost::geometry::concepts::ConstSegment::dimension_checker::apply()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1653099"></a>

## boost::geometry::concepts::ConstSegment::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/concepts/segment_concept.hpp, строка 109 · function

```
boost::geometry::concepts::ConstSegment::BOOST_CONCEPT_USAGE(ConstSegment)
```

AST · строки 109–114

```
111 Объявляет — static const size_t n = dimension<point_type>::type::value;
112 Вызывает dimension_checker<0, 0, n>::apply()
113 Вызывает dimension_checker<1, 0, n>::apply()
```

<a id="sym-1653100"></a>

## boost::geometry::model::geometry_collection::geometry_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/geometry_collection.hpp, строка 43 · prototype

```
boost::geometry::model::geometry_collection::geometry_collection()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653101"></a>

## boost::geometry::model::geometry_collection::geometry_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/geometry_collection.hpp, строка 45 · function

```
boost::geometry::model::geometry_collection::geometry_collection(std::initializer_list<DynamicGeometry> l)
```

AST · строки 45–47

```
46 Инициализирует — : base_type(l.begin(), l.end())
47 Пустое тело функции.
```

<a id="sym-1653102"></a>

## boost::geometry::model::infinite_line::infinite_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/infinite_line.hpp, строка 29 · function

```
boost::geometry::model::infinite_line::infinite_line()
```

AST · строки 29–34

```
30 Инициализирует — : a(0) , b(0) , c(0) , normalized(false)
34 Пустое тело функции.
```

<a id="sym-1653103"></a>

## boost::geometry::model::linestring::linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/linestring.hpp, строка 68 · function

```
boost::geometry::model::linestring::linestring()
```

AST · строки 68–70

```
69 Инициализирует — : base_type()
70 Пустое тело функции.
```

<a id="sym-1653104"></a>

## boost::geometry::model::linestring::linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/linestring.hpp, строка 74 · function

```
boost::geometry::model::linestring::linestring(Iterator begin,Iterator end)
```

AST · строки 74–76

```
75 Инициализирует — : base_type(begin, end)
76 Пустое тело функции.
```

<a id="sym-1653105"></a>

## boost::geometry::model::linestring::linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/linestring.hpp, строка 79 · function

```
boost::geometry::model::linestring::linestring(std::initializer_list<Point> l)
```

AST · строки 79–81

```
80 Инициализирует — : base_type(l.begin(), l.end())
81 Пустое тело функции.
```

<a id="sym-1653106"></a>

## boost::geometry::model::multi_linestring::multi_linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_linestring.hpp, строка 66 · function

```
boost::geometry::model::multi_linestring::multi_linestring()
```

AST · строки 66–68

```
67 Инициализирует — : base_type()
68 Пустое тело функции.
```

<a id="sym-1653107"></a>

## boost::geometry::model::multi_linestring::multi_linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_linestring.hpp, строка 71 · function

```
boost::geometry::model::multi_linestring::multi_linestring(std::initializer_list<LineString> l)
```

AST · строки 71–73

```
72 Инициализирует — : base_type(l.begin(), l.end())
73 Пустое тело функции.
```

<a id="sym-1653108"></a>

## boost::geometry::model::multi_point::multi_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_point.hpp, строка 66 · function

```
boost::geometry::model::multi_point::multi_point()
```

AST · строки 66–68

```
67 Инициализирует — : base_type()
68 Пустое тело функции.
```

<a id="sym-1653109"></a>

## boost::geometry::model::multi_point::multi_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_point.hpp, строка 72 · function

```
boost::geometry::model::multi_point::multi_point(Iterator begin,Iterator end)
```

AST · строки 72–74

```
73 Инициализирует — : base_type(begin, end)
74 Пустое тело функции.
```

<a id="sym-1653110"></a>

## boost::geometry::model::multi_point::multi_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_point.hpp, строка 77 · function

```
boost::geometry::model::multi_point::multi_point(std::initializer_list<Point> l)
```

AST · строки 77–79

```
78 Инициализирует — : base_type(l.begin(), l.end())
79 Пустое тело функции.
```

<a id="sym-1653111"></a>

## boost::geometry::model::multi_polygon::multi_polygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_polygon.hpp, строка 66 · function

```
boost::geometry::model::multi_polygon::multi_polygon()
```

AST · строки 66–68

```
67 Инициализирует — : base_type()
68 Пустое тело функции.
```

<a id="sym-1653112"></a>

## boost::geometry::model::multi_polygon::multi_polygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/multi_polygon.hpp, строка 71 · function

```
boost::geometry::model::multi_polygon::multi_polygon(std::initializer_list<Polygon> l)
```

AST · строки 71–73

```
72 Инициализирует — : base_type(l.begin(), l.end())
73 Пустое тело функции.
```

<a id="sym-1653113"></a>

## boost::geometry::model::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 113 · function

```
boost::geometry::model::point::point()
```

Границы Ctags · строки 113–116

```
116 Пустое тело функции.
```

<a id="sym-1653114"></a>

## boost::geometry::model::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 142 · function

```
boost::geometry::model::point::point(CoordinateType const & v0)
```

AST · строки 142–149

```
143 Инициализирует — : m_values{v0}
145 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
146   Записывает в m_created значение 1
147   Вызывает std::fill_n(m_values_initialized, DimensionCount, 1)
```

<a id="sym-1653115"></a>

## boost::geometry::model::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 160 · function

```
boost::geometry::model::point::point(CoordinateType const & v0,CoordinateType const & v1)
```

AST · строки 160–167

```
161 Инициализирует — : m_values{ v0, v1 }
163 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
164   Записывает в m_created значение 1
165   Вызывает std::fill_n(m_values_initialized, DimensionCount, 1)
```

<a id="sym-1653116"></a>

## boost::geometry::model::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 178 · function

```
boost::geometry::model::point::point(CoordinateType const & v0,CoordinateType const & v1,CoordinateType const & v2)
```

AST · строки 178–185

```
179 Инициализирует — : m_values{ v0, v1, v2 }
181 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
182   Записывает в m_created значение 1
183   Вызывает std::fill_n(m_values_initialized, DimensionCount, 1)
```

<a id="sym-1653117"></a>

## boost::geometry::model::point::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 194 · function

```
CoordinateType const & boost::geometry::model::point::get() const
```

Границы Ctags · строки 194–202

```
196 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
197   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
198   Вызывает BOOST_GEOMETRY_ASSERT(m_values_initialized[K] == 1)
200 Вызывает BOOST_STATIC_ASSERT(K < DimensionCount)
201 Возвращает m_values[K]
```

<a id="sym-1653118"></a>

## boost::geometry::model::point::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 208 · function

```
void boost::geometry::model::point::set(CoordinateType const & value)
```

AST · строки 208–216

```
210 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
211   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
212   Записывает в m_values_initialized[K] значение 1
214 Вызывает BOOST_STATIC_ASSERT(K < DimensionCount)
215 Записывает в m_values[K] значение value
```

<a id="sym-1653119"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 287 · function

```
CoordinateType boost::geometry::traits::access::get(model::point<CoordinateType,DimensionCount,CoordinateSystem> const & p)
```

AST · строки 287–291

```
290 Возвращает p.template get<Dimension>()
```

<a id="sym-1653120"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 293 · function

```
void boost::geometry::traits::access::set(model::point<CoordinateType,DimensionCount,CoordinateSystem> & p,CoordinateType const & value)
```

AST · строки 293–298

```
297 Вызывает p.template set<Dimension>(value)
```

<a id="sym-1653121"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 318 · function

```
point_type boost::geometry::traits::make::apply(CoordinateType const & v0)
```

Возвращает результат point_type с аргументами v0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает point_type(v0)
```

<a id="sym-1653122"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 328 · function

```
point_type boost::geometry::traits::make::apply(CoordinateType const & v0,CoordinateType const & v1)
```

Возвращает результат point_type с аргументами v0, v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–332

```
331 Возвращает point_type(v0, v1)
```

<a id="sym-1653123"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point.hpp, строка 339 · function

```
point_type boost::geometry::traits::make::apply(CoordinateType const & v0,CoordinateType const & v1,CoordinateType const & v2)
```

Возвращает результат point_type с аргументами v0, v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–344

```
343 Возвращает point_type(v0, v1, v2)
```

<a id="sym-1653124"></a>

## boost::geometry::model::d2::point_xy::point_xy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 52 · prototype

```
boost::geometry::model::d2::point_xy::point_xy()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653125"></a>

## boost::geometry::model::d2::point_xy::point_xy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 55 · function

```
boost::geometry::model::d2::point_xy::point_xy(CoordinateType const & x,CoordinateType const & y)
```

AST · строки 55–57

```
56 Инициализирует — : model::point<CoordinateType, 2, CoordinateSystem>(x, y)
57 Пустое тело функции.
```

<a id="sym-1653126"></a>

## boost::geometry::model::d2::point_xy::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 60 · function

```
CoordinateType const & boost::geometry::model::d2::point_xy::x() const
```

Границы Ctags · строки 60–61

```
61 Возвращает this->template get<0>()
```

<a id="sym-1653127"></a>

## boost::geometry::model::d2::point_xy::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 64 · function

```
CoordinateType const & boost::geometry::model::d2::point_xy::y() const
```

Границы Ctags · строки 64–65

```
65 Возвращает this->template get<1>()
```

<a id="sym-1653128"></a>

## boost::geometry::model::d2::point_xy::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 68 · function

```
void boost::geometry::model::d2::point_xy::x(CoordinateType const & v)
```

AST · строки 68–69

```
69 Вызывает this->template set<0>(v)
```

<a id="sym-1653129"></a>

## boost::geometry::model::d2::point_xy::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 72 · function

```
void boost::geometry::model::d2::point_xy::y(CoordinateType const & v)
```

AST · строки 72–73

```
73 Вызывает this->template set<1>(v)
```

<a id="sym-1653130"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 111 · function

```
CoordinateType boost::geometry::traits::access::get(model::d2::point_xy<CoordinateType,CoordinateSystem> const & p)
```

AST · строки 111–115

```
114 Возвращает p.template get<Dimension>()
```

<a id="sym-1653131"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 117 · function

```
void boost::geometry::traits::access::set(model::d2::point_xy<CoordinateType,CoordinateSystem> & p,CoordinateType const & value)
```

AST · строки 117–121

```
120 Вызывает p.template set<Dimension>(value)
```

<a id="sym-1653132"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xy.hpp, строка 131 · function

```
point_type boost::geometry::traits::make::apply(CoordinateType const & x,CoordinateType const & y)
```

Возвращает результат point_type с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–135

```
134 Возвращает point_type(x, y)
```

<a id="sym-1653133"></a>

## boost::geometry::model::d3::point_xyz::point_xyz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 47 · prototype

```
boost::geometry::model::d3::point_xyz::point_xyz()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653134"></a>

## boost::geometry::model::d3::point_xyz::point_xyz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 50 · function

```
boost::geometry::model::d3::point_xyz::point_xyz(CoordinateType const & x,CoordinateType const & y,CoordinateType const & z)
```

AST · строки 50–52

```
51 Инициализирует — : model::point<CoordinateType, 3, CoordinateSystem>(x, y, z)
52 Пустое тело функции.
```

<a id="sym-1653135"></a>

## boost::geometry::model::d3::point_xyz::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 55 · function

```
CoordinateType const & boost::geometry::model::d3::point_xyz::x() const
```

Границы Ctags · строки 55–56

```
56 Возвращает this->template get<0>()
```

<a id="sym-1653136"></a>

## boost::geometry::model::d3::point_xyz::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 59 · function

```
CoordinateType const & boost::geometry::model::d3::point_xyz::y() const
```

Границы Ctags · строки 59–60

```
60 Возвращает this->template get<1>()
```

<a id="sym-1653137"></a>

## boost::geometry::model::d3::point_xyz::z

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 63 · function

```
CoordinateType const & boost::geometry::model::d3::point_xyz::z() const
```

Границы Ctags · строки 63–64

```
64 Возвращает this->template get<2>()
```

<a id="sym-1653138"></a>

## boost::geometry::model::d3::point_xyz::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 67 · function

```
void boost::geometry::model::d3::point_xyz::x(CoordinateType const & v)
```

AST · строки 67–68

```
68 Вызывает this->template set<0>(v)
```

<a id="sym-1653139"></a>

## boost::geometry::model::d3::point_xyz::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 71 · function

```
void boost::geometry::model::d3::point_xyz::y(CoordinateType const & v)
```

AST · строки 71–72

```
72 Вызывает this->template set<1>(v)
```

<a id="sym-1653140"></a>

## boost::geometry::model::d3::point_xyz::z

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 75 · function

```
void boost::geometry::model::d3::point_xyz::z(CoordinateType const & v)
```

AST · строки 75–76

```
76 Вызывает this->template set<2>(v)
```

<a id="sym-1653141"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 114 · function

```
CoordinateType boost::geometry::traits::access::get(model::d3::point_xyz<CoordinateType,CoordinateSystem> const & p)
```

AST · строки 114–118

```
117 Возвращает p.template get<Dimension>()
```

<a id="sym-1653142"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 120 · function

```
void boost::geometry::traits::access::set(model::d3::point_xyz<CoordinateType,CoordinateSystem> & p,CoordinateType const & value)
```

AST · строки 120–124

```
123 Вызывает p.template set<Dimension>(value)
```

<a id="sym-1653143"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/point_xyz.hpp, строка 134 · function

```
point_type boost::geometry::traits::make::apply(CoordinateType const & x,CoordinateType const & y,CoordinateType const & z)
```

Возвращает результат point_type с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–139

```
138 Возвращает point_type(x, y, z)
```

<a id="sym-1653144"></a>

## boost::geometry::model::pointing_segment::pointing_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/pointing_segment.hpp, строка 58 · function

```
boost::geometry::model::pointing_segment::pointing_segment()
```

AST · строки 58–61

```
59 Инициализирует — : first(NULL) , second(NULL)
61 Пустое тело функции.
```

<a id="sym-1653145"></a>

## boost::geometry::model::pointing_segment::pointing_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/pointing_segment.hpp, строка 63 · function

```
boost::geometry::model::pointing_segment::pointing_segment(point_type const & p1,point_type const & p2)
```

AST · строки 63–66

```
64 Инициализирует — : first(boost::addressof(p1)) , second(boost::addressof(p2))
66 Пустое тело функции.
```

<a id="sym-1653146"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/pointing_segment.hpp, строка 96 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(segment_type const & s)
```

AST · строки 96–100

```
98 Вызывает BOOST_GEOMETRY_ASSERT( s.first != NULL )
99 Возвращает geometry::get<Dimension>(*s.first)
```

<a id="sym-1653147"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/pointing_segment.hpp, строка 102 · function

```
void boost::geometry::traits::indexed_access::set(segment_type & s,coordinate_type const & value)
```

AST · строки 102–106

```
104 Вызывает BOOST_GEOMETRY_ASSERT( s.first != NULL )
105 Вызывает geometry::set<Dimension>(*s.first, value)
```

<a id="sym-1653148"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/pointing_segment.hpp, строка 116 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(segment_type const & s)
```

AST · строки 116–120

```
118 Вызывает BOOST_GEOMETRY_ASSERT( s.second != NULL )
119 Возвращает geometry::get<Dimension>(*s.second)
```

<a id="sym-1653149"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/pointing_segment.hpp, строка 122 · function

```
void boost::geometry::traits::indexed_access::set(segment_type & s,coordinate_type const & value)
```

AST · строки 122–126

```
124 Вызывает BOOST_GEOMETRY_ASSERT( s.second != NULL )
125 Вызывает geometry::set<Dimension>(*s.second, value)
```

<a id="sym-1653150"></a>

## boost::geometry::model::polygon::outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 87 · function

```
ring_type const & boost::geometry::model::polygon::outer() const
```

Границы Ctags · строки 87–87

```
87 Возвращает m_outer
```

<a id="sym-1653151"></a>

## boost::geometry::model::polygon::inners

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 88 · function

```
inner_container_type const & boost::geometry::model::polygon::inners() const
```

Границы Ctags · строки 88–88

```
88 Возвращает m_inners
```

<a id="sym-1653152"></a>

## boost::geometry::model::polygon::outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 90 · function

```
ring_type & boost::geometry::model::polygon::outer()
```

Границы Ctags · строки 90–90

```
90 Возвращает m_outer
```

<a id="sym-1653153"></a>

## boost::geometry::model::polygon::inners

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 91 · function

```
inner_container_type & boost::geometry::model::polygon::inners()
```

Границы Ctags · строки 91–91

```
91 Возвращает m_inners
```

<a id="sym-1653154"></a>

## boost::geometry::model::polygon::polygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 97 · function

```
boost::geometry::model::polygon::polygon()
```

AST · строки 97–100

```
98 Инициализирует — : m_outer() , m_inners()
100 Пустое тело функции.
```

<a id="sym-1653155"></a>

## boost::geometry::model::polygon::polygon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 103 · function

```
boost::geometry::model::polygon::polygon(std::initializer_list<ring_type> l)
```

AST · строки 103–106

```
104 Инициализирует — : m_outer(l.size() > 0 ? *l.begin() : ring_type()) , m_inners(l.size() > 0 ? l.begin() + 1 : l.begin(), l.end())
106 Пустое тело функции.
```

<a id="sym-1653156"></a>

## boost::geometry::model::polygon::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 131 · function

```
void boost::geometry::model::polygon::clear()
```

AST · строки 131–135

```
133 Вызывает m_outer.clear()
134 Вызывает m_inners.clear()
```

<a id="sym-1653157"></a>

## boost::geometry::traits::exterior_ring::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 306 · function

```
polygon_type::ring_type & boost::geometry::traits::exterior_ring::get(polygon_type & p)
```

Возвращает результат p.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 306–309

```
308 Возвращает p.outer()
```

<a id="sym-1653158"></a>

## boost::geometry::traits::exterior_ring::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 311 · function

```
polygon_type::ring_type const & boost::geometry::traits::exterior_ring::get(polygon_type const & p)
```

Возвращает результат p.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 311–315

```
314 Возвращает p.outer()
```

<a id="sym-1653159"></a>

## boost::geometry::traits::interior_rings::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 343 · function

```
polygon_type::inner_container_type & boost::geometry::traits::interior_rings::get(polygon_type & p)
```

Возвращает результат p.inners без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 343–347

```
346 Возвращает p.inners()
```

<a id="sym-1653160"></a>

## boost::geometry::traits::interior_rings::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/polygon.hpp, строка 349 · function

```
polygon_type::inner_container_type const & boost::geometry::traits::interior_rings::get(polygon_type const & p)
```

Возвращает результат p.inners без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 349–353

```
352 Возвращает p.inners()
```

<a id="sym-1653161"></a>

## boost::geometry::model::ring::ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/ring.hpp, строка 71 · function

```
boost::geometry::model::ring::ring()
```

AST · строки 71–73

```
72 Инициализирует — : base_type()
73 Пустое тело функции.
```

<a id="sym-1653162"></a>

## boost::geometry::model::ring::ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/ring.hpp, строка 77 · function

```
boost::geometry::model::ring::ring(Iterator begin,Iterator end)
```

AST · строки 77–79

```
78 Инициализирует — : base_type(begin, end)
79 Пустое тело функции.
```

<a id="sym-1653163"></a>

## boost::geometry::model::ring::ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/ring.hpp, строка 82 · function

```
boost::geometry::model::ring::ring(std::initializer_list<Point> l)
```

AST · строки 82–84

```
83 Инициализирует — : base_type(l.begin(), l.end())
84 Пустое тело функции.
```

<a id="sym-1653164"></a>

## boost::geometry::model::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 63 · prototype

```
boost::geometry::model::segment::segment()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653165"></a>

## boost::geometry::model::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 68 · function

```
boost::geometry::model::segment::segment(Point const & p1,Point const & p2)
```

AST · строки 68–70

```
69 Инициализирует — : std::pair<Point, Point>(p1, p2)
70 Пустое тело функции.
```

<a id="sym-1653166"></a>

## boost::geometry::model::referring_segment::referring_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 109 · function

```
boost::geometry::model::referring_segment::referring_segment(point_type & p1,point_type & p2)
```

AST · строки 109–112

```
110 Инициализирует — : first(p1) , second(p2)
112 Пустое тело функции.
```

<a id="sym-1653167"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 142 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(segment_type const & s)
```

AST · строки 142–145

```
144 Возвращает geometry::get<Dimension>(s.first)
```

<a id="sym-1653168"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 147 · function

```
void boost::geometry::traits::indexed_access::set(segment_type & s,coordinate_type const & value)
```

AST · строки 147–150

```
149 Вызывает geometry::set<Dimension>(s.first, value)
```

<a id="sym-1653169"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 160 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(segment_type const & s)
```

AST · строки 160–163

```
162 Возвращает geometry::get<Dimension>(s.second)
```

<a id="sym-1653170"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 165 · function

```
void boost::geometry::traits::indexed_access::set(segment_type & s,coordinate_type const & value)
```

AST · строки 165–168

```
167 Вызывает geometry::set<Dimension>(s.second, value)
```

<a id="sym-1653171"></a>

## boost::geometry::traits::make::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 179 · function

```
segment_type boost::geometry::traits::make::apply(Point const & p1,Point const & p2)
```

Возвращает результат segment_type с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает segment_type(p1, p2)
```

<a id="sym-1653172"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 205 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(segment_type const & s)
```

AST · строки 205–208

```
207 Возвращает geometry::get<Dimension>(s.first)
```

<a id="sym-1653173"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 210 · function

```
void boost::geometry::traits::indexed_access::set(segment_type & s,coordinate_type const & value)
```

AST · строки 210–213

```
212 Вызывает geometry::set<Dimension>(s.first, value)
```

<a id="sym-1653174"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 223 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(segment_type const & s)
```

AST · строки 223–226

```
225 Возвращает geometry::get<Dimension>(s.second)
```

<a id="sym-1653175"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/segment.hpp, строка 228 · function

```
void boost::geometry::traits::indexed_access::set(segment_type & s,coordinate_type const & value)
```

AST · строки 228–231

```
230 Вызывает geometry::set<Dimension>(s.second, value)
```

<a id="sym-1653176"></a>

## boost::geometry::index::adaptors::detail::query_range::query_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 41 · function

```
boost::geometry::index::adaptors::detail::query_range::query_range(Index const &,Predicates const &)
```

AST · строки 41–44

```
44 Пустое тело функции.
```

<a id="sym-1653177"></a>

## boost::geometry::index::adaptors::detail::query_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 46 · function

```
iterator boost::geometry::index::adaptors::detail::query_range::begin()
```

AST · строки 46–46

```
46 Возвращает 0
```

<a id="sym-1653178"></a>

## boost::geometry::index::adaptors::detail::query_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 47 · function

```
iterator boost::geometry::index::adaptors::detail::query_range::end()
```

AST · строки 47–47

```
47 Возвращает 0
```

<a id="sym-1653179"></a>

## boost::geometry::index::adaptors::detail::query_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 48 · function

```
const_iterator boost::geometry::index::adaptors::detail::query_range::begin() const
```

AST · строки 48–48

```
48 Возвращает 0
```

<a id="sym-1653180"></a>

## boost::geometry::index::adaptors::detail::query_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 49 · function

```
const_iterator boost::geometry::index::adaptors::detail::query_range::end() const
```

AST · строки 49–49

```
49 Возвращает 0
```

<a id="sym-1653181"></a>

## boost::geometry::index::adaptors::detail::query::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 57 · function

```
boost::geometry::index::adaptors::detail::query::query(Predicates const & pred)
```

AST · строки 57–59

```
58 Инициализирует — : predicates(pred)
59 Пустое тело функции.
```

<a id="sym-1653182"></a>

## boost::geometry::index::adaptors::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 66 · function

```
index::adaptors::detail::query_range<Index> boost::geometry::index::adaptors::detail::operator |(Index const & si,index::adaptors::detail::query<Predicates> const & f)
```

AST · строки 66–71

```
70 Возвращает index::adaptors::detail::query_range<Index>(si, f.predicates)
```

<a id="sym-1653183"></a>

## boost::geometry::index::adaptors::queried

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/adaptors/query.hpp, строка 84 · function

```
detail::query<Predicates> boost::geometry::index::adaptors::queried(Predicates const & pred)
```

AST · строки 84–87

```
86 Возвращает detail::query<Predicates>(pred)
```

<a id="sym-1653184"></a>

## boost::geometry::index::detail::dispatch::bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 41 · function

```
void boost::geometry::index::detail::dispatch::bounds::apply(Geometry const & g,Bounds & b,Strategy const &)
```

Передаёт управление geometry::convert с аргументами g, b. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает geometry::convert(g, b)
```

<a id="sym-1653185"></a>

## boost::geometry::index::detail::dispatch::bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 51 · function

```
void boost::geometry::index::detail::dispatch::bounds::apply(Geometry const & g,Bounds & b,Strategy const & s)
```

AST · строки 51–55

```
53 Объявляет — index::detail::bounded_view<Geometry, Bounds, Strategy> v(g, s);
54 Вызывает geometry::convert(v, b)
```

<a id="sym-1653186"></a>

## boost::geometry::index::detail::bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 63 · function

```
void boost::geometry::index::detail::bounds(Geometry const & g,Bounds & b,Strategy const & s)
```

AST · строки 63–67

```
65 Вызывает concepts::check_concepts_and_equal_dimensions<Geometry const, Bounds>()
66 Вызывает dispatch::bounds<Geometry, Bounds>::apply(g, b, s)
```

<a id="sym-1653187"></a>

## boost::geometry::index::detail::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 88 · function

```
void boost::geometry::index::detail::dispatch::expand::apply(Bounds & b,Geometry const & g)
```

Передаёт управление geometry::expand с аргументами b, g. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает geometry::expand(b, g)
```

<a id="sym-1653188"></a>

## boost::geometry::index::detail::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 94 · function

```
void boost::geometry::index::detail::dispatch::expand::apply(Bounds & b,Geometry const & g,Strategy const & s)
```

Передаёт управление geometry::expand с аргументами b, g, s. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает geometry::expand(b, g, s)
```

<a id="sym-1653189"></a>

## boost::geometry::index::detail::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 103 · function

```
void boost::geometry::index::detail::dispatch::expand::apply(Bounds & b,Geometry const & g)
```

Передаёт управление geometry::expand с аргументами b, g. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает geometry::expand(b, g)
```

<a id="sym-1653190"></a>

## boost::geometry::index::detail::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 109 · function

```
void boost::geometry::index::detail::dispatch::expand::apply(Bounds & b,Geometry const & g,Strategy const & s)
```

Передаёт управление geometry::expand с аргументами b, g, s. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает geometry::expand(b, g, s)
```

<a id="sym-1653191"></a>

## boost::geometry::index::detail::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 118 · function

```
void boost::geometry::index::detail::dispatch::expand::apply(Bounds & b,Geometry const & g)
```

Передаёт управление geometry::expand с аргументами b, g. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает geometry::expand(b, g)
```

<a id="sym-1653192"></a>

## boost::geometry::index::detail::dispatch::expand::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 124 · function

```
void boost::geometry::index::detail::dispatch::expand::apply(Bounds & b,Geometry const & g,Strategy const & s)
```

AST · строки 124–129

```
126 Вызывает geometry::expand(b, geometry::return_envelope<Bounds>(g, s), s)
```

<a id="sym-1653193"></a>

## boost::geometry::index::detail::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 137 · function

```
void boost::geometry::index::detail::expand(Bounds & b,Geometry const & g,Strategy const & s)
```

AST · строки 137–140

```
139 Вызывает dispatch::expand<Bounds, Geometry>::apply(b, g, s)
```

<a id="sym-1653194"></a>

## boost::geometry::index::detail::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 143 · function

```
void boost::geometry::index::detail::expand(Bounds & b,Geometry const & g,default_strategy const &)
```

AST · строки 143–146

```
145 Вызывает dispatch::expand<Bounds, Geometry>::apply(b, g)
```

<a id="sym-1653195"></a>

## boost::geometry::index::detail::dispatch::covered_by_bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 166 · function

```
bool boost::geometry::index::detail::dispatch::covered_by_bounds::apply(Geometry const & g,Bounds & b)
```

Возвращает результат geometry::covered_by с аргументами g, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает geometry::covered_by(g, b)
```

<a id="sym-1653196"></a>

## boost::geometry::index::detail::dispatch::covered_by_bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 172 · function

```
bool boost::geometry::index::detail::dispatch::covered_by_bounds::apply(Geometry const & g,Bounds & b,Strategy const & s)
```

Возвращает результат geometry::covered_by с аргументами g, b, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает geometry::covered_by(g, b, s)
```

<a id="sym-1653197"></a>

## boost::geometry::index::detail::dispatch::covered_by_bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 181 · function

```
bool boost::geometry::index::detail::dispatch::covered_by_bounds::apply(Geometry const & g,Bounds & b)
```

Возвращает результат geometry::covered_by с аргументами g, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает geometry::covered_by(g, b)
```

<a id="sym-1653198"></a>

## boost::geometry::index::detail::dispatch::covered_by_bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 187 · function

```
bool boost::geometry::index::detail::dispatch::covered_by_bounds::apply(Geometry const & g,Bounds & b,Strategy const & s)
```

Возвращает результат geometry::covered_by с аргументами g, b, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает geometry::covered_by(g, b, s)
```

<a id="sym-1653199"></a>

## boost::geometry::index::detail::dispatch::covered_by_bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 196 · function

```
bool boost::geometry::index::detail::dispatch::covered_by_bounds::apply(Geometry const & g,Bounds & b)
```

AST · строки 196–203

```
198 Операция — using point_type = point_type_t<Geometry>;
199 Операция — using bounds_type = geometry::model::box<point_type>;
200 Операция — using view_type = index::detail::bounded_view<Geometry, bounds_type, default_strategy>;
202 Возвращает geometry::covered_by(view_type(g, default_strategy()), b)
```

<a id="sym-1653200"></a>

## boost::geometry::index::detail::dispatch::covered_by_bounds::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 206 · function

```
bool boost::geometry::index::detail::dispatch::covered_by_bounds::apply(Geometry const & g,Bounds & b,Strategy const & strategy)
```

AST · строки 206–213

```
208 Операция — using point_type = point_type_t<Geometry>;
209 Операция — using bounds_type = geometry::model::box<point_type>;
210 Операция — using view_type = index::detail::bounded_view<Geometry, bounds_type, Strategy>;
212 Возвращает geometry::covered_by(view_type(g, strategy), b, strategy)
```

<a id="sym-1653201"></a>

## boost::geometry::index::detail::covered_by_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 221 · function

```
bool boost::geometry::index::detail::covered_by_bounds(Geometry const & g,Bounds & b,Strategy const & s)
```

AST · строки 221–224

```
223 Возвращает dispatch::covered_by_bounds<Geometry, Bounds>::apply(g, b, s)
```

<a id="sym-1653202"></a>

## boost::geometry::index::detail::covered_by_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/bounds.hpp, строка 227 · function

```
bool boost::geometry::index::detail::covered_by_bounds(Geometry const & g,Bounds & b,default_strategy const &)
```

AST · строки 227–230

```
229 Возвращает dispatch::covered_by_bounds<Geometry, Bounds>::apply(g, b)
```

<a id="sym-1653203"></a>

## boost::geometry::index::detail::sum_for_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_centroid.hpp, строка 36 · function

```
result_type boost::geometry::index::detail::sum_for_indexable::apply(Point const & pt,PointIndexable const & i)
```

Возвращает результат geometry::comparable_distance с аргументами pt, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает geometry::comparable_distance(pt, i)
```

<a id="sym-1653204"></a>

## boost::geometry::index::detail::sum_for_indexable_dimension::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_centroid.hpp, строка 50 · function

```
result_type boost::geometry::index::detail::sum_for_indexable_dimension::apply(Point const & pt,BoxIndexable const & i)
```

AST · строки 50–65

```
52 Операция — using point_coord_t = coordinate_type_t<Point>;
53 Операция — using indexable_coord_t = coordinate_type_t<BoxIndexable>;
55 Объявляет — point_coord_t pt_c = geometry::get<DimensionIndex>(pt);
56 Объявляет — indexable_coord_t ind_c_min = geometry::get<geometry::min_corner, DimensionIndex>(i);
57 Объявляет — indexable_coord_t ind_c_max = geometry::get<geometry::max_corner, DimensionIndex>(i);
59 Объявляет — indexable_coord_t ind_c_avg = ind_c_min + (ind_c_max - ind_c_min) / 2;
62 Объявляет — result_type diff = detail::diff_abs(ind_c_avg, pt_c);
64 Возвращает diff * diff
```

<a id="sym-1653205"></a>

## boost::geometry::index::detail::comparable_distance_centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_centroid.hpp, строка 70 · function

```
geometry::default_comparable_distance_result<Point,Indexable>::type boost::geometry::index::detail::comparable_distance_centroid(Point const & pt,Indexable const & i)
```

AST · строки 70–80

```
72 Возвращает detail::sum_for_indexable < Point, Indexable, tag_t<Indexable>, detail::comparable_distance_centroid_tag, dimension<Indexable>::value >::apply(pt, i)
```

<a id="sym-1653206"></a>

## boost::geometry::index::detail::sum_for_indexable_dimension::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_far.hpp, строка 38 · function

```
result_type boost::geometry::index::detail::sum_for_indexable_dimension::apply(Point const & pt,BoxIndexable const & i)
```

AST · строки 38–55

```
40 Операция — using point_coord_t = coordinate_type_t<Point>;
41 Операция — using indexable_coord_t = coordinate_type<BoxIndexable>;
43 Объявляет — point_coord_t pt_c = geometry::get<DimensionIndex>(pt);
44 Объявляет — indexable_coord_t ind_c_min = geometry::get<geometry::min_corner, DimensionIndex>(i);
45 Объявляет — indexable_coord_t ind_c_max = geometry::get<geometry::max_corner, DimensionIndex>(i);
47 Объявляет — result_type further_diff = 0;
49 Если ( (ind_c_min + ind_c_max) / 2 <= pt_c )
50   Записывает в further_diff значение pt_c - ind_c_min
51 Иначе
52   Записывает в further_diff значение detail::diff_abs(pt_c, ind_c_max)
54 Возвращает further_diff * further_diff
```

<a id="sym-1653207"></a>

## boost::geometry::index::detail::comparable_distance_far

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_far.hpp, строка 60 · function

```
geometry::default_comparable_distance_result<Point,Indexable>::type boost::geometry::index::detail::comparable_distance_far(Point const & pt,Indexable const & i)
```

AST · строки 60–70

```
62 Возвращает detail::sum_for_indexable < Point, Indexable, tag_t<Indexable>, detail::comparable_distance_far_tag, dimension<Indexable>::value >::apply(pt, i)
```

<a id="sym-1653208"></a>

## boost::geometry::index::detail::sum_for_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_near.hpp, строка 35 · function

```
result_type boost::geometry::index::detail::sum_for_indexable::apply(Point const & pt,PointIndexable const & i)
```

Возвращает результат geometry::comparable_distance с аргументами pt, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает geometry::comparable_distance(pt, i)
```

<a id="sym-1653209"></a>

## boost::geometry::index::detail::sum_for_indexable_dimension::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_near.hpp, строка 49 · function

```
result_type boost::geometry::index::detail::sum_for_indexable_dimension::apply(Point const & pt,BoxIndexable const & i)
```

AST · строки 49–66

```
51 Операция — using point_coord_t = coordinate_type_t<Point>;
52 Операция — using indexable_coord_t = coordinate_type_t<BoxIndexable>;
54 Объявляет — point_coord_t pt_c = geometry::get<DimensionIndex>(pt);
55 Объявляет — indexable_coord_t ind_c_min = geometry::get<geometry::min_corner, DimensionIndex>(i);
56 Объявляет — indexable_coord_t ind_c_max = geometry::get<geometry::max_corner, DimensionIndex>(i);
58 Объявляет — result_type diff = 0;
60 Если ( pt_c < ind_c_min )
61   Записывает в diff значение ind_c_min - pt_c
62 Иначе
62   Если ( ind_c_max < pt_c )
63     Записывает в diff значение pt_c - ind_c_max
65 Возвращает diff * diff
```

<a id="sym-1653210"></a>

## boost::geometry::index::detail::comparable_distance_near

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/comparable_distance_near.hpp, строка 71 · function

```
geometry::default_comparable_distance_result<Point,Indexable>::type boost::geometry::index::detail::comparable_distance_near(Point const & pt,Indexable const & i)
```

AST · строки 71–81

```
73 Возвращает detail::sum_for_indexable < Point, Indexable, tag_t<Indexable>, detail::comparable_distance_near_tag, dimension<Indexable>::value >::apply(pt, i)
```

<a id="sym-1653211"></a>

## boost::geometry::index::detail::dispatch::content_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/content.hpp, строка 47 · function

```
detail::default_content_result<Box>::type boost::geometry::index::detail::dispatch::content_box::apply(Box const & b)
```

AST · строки 47–51

```
49 Возвращает content_box<Box, CurrentDimension - 1>::apply(b) * ( get<max_corner, CurrentDimension - 1>(b) - get<min_corner, CurrentDimension - 1>(b) )
```

<a id="sym-1653212"></a>

## boost::geometry::index::detail::dispatch::content_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/content.hpp, строка 57 · function

```
detail::default_content_result<Box>::type boost::geometry::index::detail::dispatch::content_box::apply(Box const & b)
```

AST · строки 57–60

```
59 Возвращает get<max_corner, 0>(b) - get<min_corner, 0>(b)
```

<a id="sym-1653213"></a>

## boost::geometry::index::detail::dispatch::content::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/content.hpp, строка 74 · function

```
detail::default_content_result<Indexable>::type boost::geometry::index::detail::dispatch::content::apply(Indexable const &)
```

AST · строки 74–77

```
76 Возвращает 0
```

<a id="sym-1653214"></a>

## boost::geometry::index::detail::dispatch::content::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/content.hpp, строка 83 · function

```
default_content_result<Indexable>::type boost::geometry::index::detail::dispatch::content::apply(Indexable const & b)
```

AST · строки 83–86

```
85 Возвращает dispatch::content_box<Indexable>::apply(b)
```

<a id="sym-1653215"></a>

## boost::geometry::index::detail::content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/content.hpp, строка 92 · function

```
default_content_result<Indexable>::type boost::geometry::index::detail::content(Indexable const & b)
```

AST · строки 92–99

```
94 Возвращает dispatch::content < Indexable, tag_t<Indexable> >::apply(b)
```

<a id="sym-1653216"></a>

## boost::geometry::index::detail::diff_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/diff_abs.hpp, строка 30 · function

```
T boost::geometry::index::detail::diff_abs(T const & v1,T const & v2)
```

AST · строки 30–33

```
32 Возвращает v1 < v2 ? v2 - v1 : v1 - v2
```

<a id="sym-1653217"></a>

## boost::geometry::index::detail::diff_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/diff_abs.hpp, строка 40 · function

```
T boost::geometry::index::detail::diff_abs(T const & v1,T const & v2)
```

AST · строки 40–43

```
42 Возвращает ::fabs(v1 - v2)
```

<a id="sym-1653218"></a>

## boost::geometry::index::detail::disjoint_box_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/intersection_content.hpp, строка 31 · function

```
bool boost::geometry::index::detail::disjoint_box_box(Box const & box1,Box const & box2,Strategy const & s)
```

Возвращает результат geometry::detail::disjoint::disjoint_box_box с аргументами box1, box2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает geometry::detail::disjoint::disjoint_box_box(box1, box2, s)
```

<a id="sym-1653219"></a>

## boost::geometry::index::detail::disjoint_box_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/intersection_content.hpp, строка 37 · function

```
bool boost::geometry::index::detail::disjoint_box_box(Box const & box1,Box const & box2,default_strategy const &)
```

AST · строки 37–41

```
39 Операция — typedef typename strategy::disjoint::services::default_strategy<Box, Box>::type strategy_type;
40 Возвращает geometry::detail::disjoint::disjoint_box_box(box1, box2, strategy_type())
```

<a id="sym-1653220"></a>

## boost::geometry::index::detail::intersection_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/intersection_content.hpp, строка 47 · function

```
default_content_result<Box>::type boost::geometry::index::detail::intersection_content(Box const & box1,Box const & box2,Strategy const & strategy)
```

AST · строки 47–68

```
49 Объявляет — bool const intersects = ! index::detail::disjoint_box_box(box1, box2, strategy);
55 Если ( intersects )
57   Объявляет — Box box_intersection;
58   Объявляет — bool const ok = geometry::detail::intersection::intersection_box_box < 0, geometry::dimension<Box>::value >::apply(box1, box2, box_intersection, 0);
62   Если ( ok )
64     Возвращает index::detail::content(box_intersection)
67 Возвращает 0
```

<a id="sym-1653221"></a>

## boost::geometry::index::detail::intersection_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/intersection_content.hpp, строка 71 · function

```
default_content_result<Box>::type boost::geometry::index::detail::intersection_content(Box const & box1,Box const & box2)
```

AST · строки 71–74

```
73 Возвращает intersection_content(box1, box2, default_strategy())
```

<a id="sym-1653222"></a>

## boost::geometry::index::detail::dispatch::is_valid_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/is_valid.hpp, строка 32 · function

```
bool boost::geometry::index::detail::dispatch::is_valid_box::apply(Box const & b)
```

AST · строки 32–36

```
34 Возвращает is_valid_box<Box, Dimension - 1>::apply(b) && ( get<min_corner, Dimension - 1>(b) <= get<max_corner, Dimension - 1>(b) )
```

<a id="sym-1653223"></a>

## boost::geometry::index::detail::dispatch::is_valid_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/is_valid.hpp, строка 42 · function

```
bool boost::geometry::index::detail::dispatch::is_valid_box::apply(Box const & b)
```

AST · строки 42–45

```
44 Возвращает get<min_corner, 0>(b) <= get<max_corner, 0>(b)
```

<a id="sym-1653224"></a>

## boost::geometry::index::detail::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/is_valid.hpp, строка 59 · function

```
bool boost::geometry::index::detail::dispatch::is_valid::apply(Indexable const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-1653225"></a>

## boost::geometry::index::detail::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/is_valid.hpp, строка 68 · function

```
bool boost::geometry::index::detail::dispatch::is_valid::apply(Indexable const & b)
```

AST · строки 68–71

```
70 Возвращает dispatch::is_valid_box<Indexable>::apply(b)
```

<a id="sym-1653226"></a>

## boost::geometry::index::detail::dispatch::is_valid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/is_valid.hpp, строка 77 · function

```
bool boost::geometry::index::detail::dispatch::is_valid::apply(Indexable const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-1653227"></a>

## boost::geometry::index::detail::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/is_valid.hpp, строка 86 · function

```
bool boost::geometry::index::detail::is_valid(Indexable const & b)
```

AST · строки 86–92

```
91 Возвращает dispatch::is_valid<Indexable>::apply(b)
```

<a id="sym-1653228"></a>

## boost::geometry::index::detail::simple_margin_for_each_dimension::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/margin.hpp, строка 120 · function

```
default_margin_result<Box>::type boost::geometry::index::detail::simple_margin_for_each_dimension::apply(Box const & b)
```

AST · строки 120–124

```
122 Возвращает simple_margin_for_each_dimension<Box, CurrentDimension - 1>::apply(b) + geometry::get<max_corner, CurrentDimension - 1>(b) - geometry::get<min_corner, CurrentDimension - 1>(b)
```

<a id="sym-1653229"></a>

## boost::geometry::index::detail::simple_margin_for_each_dimension::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/margin.hpp, строка 130 · function

```
default_margin_result<Box>::type boost::geometry::index::detail::simple_margin_for_each_dimension::apply(Box const & b)
```

AST · строки 130–133

```
132 Возвращает geometry::get<max_corner, 0>(b) - geometry::get<min_corner, 0>(b)
```

<a id="sym-1653230"></a>

## boost::geometry::index::detail::dispatch::comparable_margin::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/margin.hpp, строка 151 · function

```
result_type boost::geometry::index::detail::dispatch::comparable_margin::apply(Geometry const &)
```

AST · строки 151–151

```
151 Возвращает 0
```

<a id="sym-1653231"></a>

## boost::geometry::index::detail::dispatch::comparable_margin::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/margin.hpp, строка 159 · function

```
result_type boost::geometry::index::detail::dispatch::comparable_margin::apply(Box const & g)
```

AST · строки 159–163

```
162 Возвращает detail::simple_margin_for_each_dimension<Box>::apply(g)
```

<a id="sym-1653232"></a>

## boost::geometry::index::detail::comparable_margin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/margin.hpp, строка 169 · function

```
default_margin_result<Geometry>::type boost::geometry::index::detail::comparable_margin(Geometry const & g)
```

AST · строки 169–176

```
171 Возвращает dispatch::comparable_margin < Geometry, tag_t<Geometry> >::apply(g)
```

<a id="sym-1653233"></a>

## boost::geometry::index::detail::smallest_for_indexable_dimension::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/minmaxdist.hpp, строка 39 · function

```
result_type boost::geometry::index::detail::smallest_for_indexable_dimension::apply(Point const & pt,BoxIndexable const & i,result_type const & maxd)
```

AST · строки 39–67

```
41 Операция — using point_coord_t = coordinate_type_t<Point>;
42 Операция — using indexable_coord_t = coordinate_type_t<BoxIndexable>;
44 Объявляет — point_coord_t pt_c = geometry::get<DimensionIndex>(pt);
45 Объявляет — indexable_coord_t ind_c_min = geometry::get<geometry::min_corner, DimensionIndex>(i);
46 Объявляет — indexable_coord_t ind_c_max = geometry::get<geometry::max_corner, DimensionIndex>(i);
48 Объявляет — indexable_coord_t ind_c_avg = ind_c_min + (ind_c_max - ind_c_min) / 2;
54 Объявляет — result_type closer_comp = 0;
55 Если ( pt_c <= ind_c_avg )
56   Записывает в closer_comp значение detail::diff_abs(pt_c, ind_c_min)
57 Иначе
58   Записывает в closer_comp значение ind_c_max - pt_c
60 Объявляет — result_type further_comp = 0;
61 Если ( ind_c_avg <= pt_c )
62   Записывает в further_comp значение pt_c - ind_c_min
63 Иначе
64   Записывает в further_comp значение detail::diff_abs(pt_c, ind_c_max)
66 Возвращает (maxd + closer_comp * closer_comp) - further_comp * further_comp
```

<a id="sym-1653234"></a>

## boost::geometry::index::detail::minmaxdist_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/minmaxdist.hpp, строка 83 · function

```
result_type boost::geometry::index::detail::minmaxdist_impl::apply(Point const & pt,Indexable const & i)
```

Возвращает результат geometry::comparable_distance с аргументами pt, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает geometry::comparable_distance(pt, i)
```

<a id="sym-1653235"></a>

## boost::geometry::index::detail::minmaxdist_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/minmaxdist.hpp, строка 94 · function

```
result_type boost::geometry::index::detail::minmaxdist_impl::apply(Point const & pt,Indexable const & i)
```

AST · строки 94–105

```
96 Объявляет — result_type maxd = geometry::comparable_distance(pt, i);
98 Возвращает smallest_for_indexable< Point, Indexable, box_tag, minmaxdist_tag, dimension<Indexable>::value >::apply(pt, i, maxd)
```

<a id="sym-1653236"></a>

## boost::geometry::index::detail::minmaxdist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/minmaxdist.hpp, строка 113 · function

```
geometry::default_comparable_distance_result<Point,Indexable>::type boost::geometry::index::detail::minmaxdist(Point const & pt,Indexable const & i)
```

AST · строки 113–121

```
115 Возвращает detail::minmaxdist_impl < Point, Indexable, tag_t<Indexable> >::apply(pt, i)
```

<a id="sym-1653237"></a>

## boost::geometry::index::detail::nth_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/nth_element.hpp, строка 33 · function

```
void boost::geometry::index::detail::nth_element(RandomIt first,RandomIt,RandomIt last)
```

Передаёт управление std::sort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает std::sort(first, last)
```

<a id="sym-1653238"></a>

## boost::geometry::index::detail::nth_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/nth_element.hpp, строка 39 · function

```
void boost::geometry::index::detail::nth_element(RandomIt first,RandomIt,RandomIt last,Compare comp)
```

Передаёт управление std::sort с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает std::sort(first, last, comp)
```

<a id="sym-1653239"></a>

## boost::geometry::index::detail::dispatch::path_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/path_intersection.hpp, строка 57 · function

```
bool boost::geometry::index::detail::dispatch::path_intersection::apply(Indexable const & b,Segment const & segment,comparable_distance_type & comparable_distance)
```

AST · строки 57–63

```
59 Объявляет — point_type_t<Segment> p1, p2;
60 Вызывает geometry::detail::assign_point_from_index<0>(segment, p1)
61 Вызывает geometry::detail::assign_point_from_index<1>(segment, p2)
62 Возвращает index::detail::segment_intersection(b, p1, p2, comparable_distance)
```

<a id="sym-1653240"></a>

## boost::geometry::index::detail::dispatch::path_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/path_intersection.hpp, строка 71 · function

```
bool boost::geometry::index::detail::dispatch::path_intersection::apply(Indexable const & b,Linestring const & path,comparable_distance_type & comparable_distance)
```

AST · строки 71–108

```
73 Операция — typedef typename ::boost::range_value<Linestring>::type point_type;
74 Операция — typedef typename ::boost::range_const_iterator<Linestring>::type const_iterator;
75 Операция — typedef typename ::boost::range_size<Linestring>::type size_type;
77 Объявляет — const size_type count = ::boost::size(path);
79 Если ( count == 2 )
81   Возвращает index::detail::segment_intersection(b, *::boost::begin(path), *(::boost::begin(path)+1), comparable_distance)
83 Иначе
83   Если ( 2 < count )
85     Объявляет — const_iterator it0 = ::boost::begin(path);
86     Объявляет — const_iterator it1 = ::boost::begin(path) + 1;
87     Объявляет — const_iterator last = ::boost::end(path);
89     Записывает в comparable_distance значение 0
91     Цикл — for ( ; it1 != last ; ++it0, ++it1 )
93       Объявляет — typename default_distance_result<point_type, point_type>::type dist = geometry::distance(*it0, *it1);
96       Объявляет — comparable_distance_type rel_dist;
97       Если ( index::detail::segment_intersection(b, *it0, *it1, rel_dist) )
99         Обновляет comparable_distance операцией += с dist * rel_dist
100         Возвращает true
102       Иначе
103         Обновляет comparable_distance операцией += с dist
107 Возвращает false
```

<a id="sym-1653241"></a>

## boost::geometry::index::detail::path_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/path_intersection.hpp, строка 125 · function

```
bool boost::geometry::index::detail::path_intersection(Indexable const & b,SegmentOrLinestring const & path,typename default_path_intersection_distance_type<Indexable,SegmentOrLinestring>::type & comparable_distance)
```

AST · строки 125–137

```
131 Возвращает dispatch::path_intersection < Indexable, SegmentOrLinestring, tag_t<Indexable>, tag_t<SegmentOrLinestring> >::apply(b, path, comparable_distance)
```

<a id="sym-1653242"></a>

## boost::geometry::index::detail::dispatch::box_segment_intersection_dim::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/segment_intersection.hpp, строка 59 · function

```
bool boost::geometry::index::detail::dispatch::box_segment_intersection_dim::apply(Box const & b,Point const & p0,Point const & p1,RelativeDistance & t_near,RelativeDistance & t_far)
```

AST · строки 59–74

```
62 Объявляет — RelativeDistance ray_d = geometry::get<I>(p1) - geometry::get<I>(p0);
63 Объявляет — RelativeDistance tn = ( geometry::get<min_corner, I>(b) - geometry::get<I>(p0) ) / ray_d;
64 Объявляет — RelativeDistance tf = ( geometry::get<max_corner, I>(b) - geometry::get<I>(p0) ) / ray_d;
65 Если ( tf < tn )
66   Вызывает ::std::swap(tn, tf)
68 Если ( t_near < tn )
69   Записывает в t_near значение tn
70 Если ( tf < t_far )
71   Записывает в t_far значение tf
73 Возвращает 0 <= t_far && t_near <= t_far
```

<a id="sym-1653243"></a>

## boost::geometry::index::detail::dispatch::box_segment_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/segment_intersection.hpp, строка 85 · function

```
bool boost::geometry::index::detail::dispatch::box_segment_intersection::apply(Box const & b,Point const & p0,Point const & p1,RelativeDistance & t_near,RelativeDistance & t_far)
```

AST · строки 85–90

```
88 Возвращает box_segment_intersection<Box, Point, CurrentDimension - 1>::apply(b, p0, p1, t_near, t_far) && for_dim::apply(b, p0, p1, t_near, t_far)
```

<a id="sym-1653244"></a>

## boost::geometry::index::detail::dispatch::box_segment_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/segment_intersection.hpp, строка 99 · function

```
bool boost::geometry::index::detail::dispatch::box_segment_intersection::apply(Box const & b,Point const & p0,Point const & p1,RelativeDistance & t_near,RelativeDistance & t_far)
```

Возвращает результат for_dim::apply с аргументами b, p0, p1, t_near, t_far. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–103

```
102 Возвращает for_dim::apply(b, p0, p1, t_near, t_far)
```

<a id="sym-1653245"></a>

## boost::geometry::index::detail::dispatch::segment_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/segment_intersection.hpp, строка 128 · function

```
bool boost::geometry::index::detail::dispatch::segment_intersection::apply(Indexable const & b,Point const & p0,Point const & p1,RelativeDistance & relative_distance)
```

AST с фрагментами · строки 128–144

```
133 Объявляет — static const bool check = !std::is_integral<RelativeDistance>::value;
134 Вызывает BOOST_GEOMETRY_STATIC_ASSERT(check, "RelativeDistance must be a floating point type.", RelativeDistance)
138 Объявляет — RelativeDistance t_near = -(::std::numeric_limits<RelativeDistance>::max)();
139 Объявляет — RelativeDistance t_far = (::std::numeric_limits<RelativeDistance>::max)();
141 Возвращает impl::apply(b, p0, p1, t_near, t_far) && (t_near <= 1) && ( relative_distance = 0 < t_near ? t_near : 0, true )
```

<a id="sym-1653246"></a>

## boost::geometry::index::detail::segment_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/segment_intersection.hpp, строка 150 · function

```
bool boost::geometry::index::detail::segment_intersection(Indexable const & b,Point const & p0,Point const & p1,RelativeDistance & relative_distance)
```

AST · строки 150–162

```
157 Возвращает dispatch::segment_intersection < Indexable, Point, tag_t<Indexable> >::apply(b, p0, p1, relative_distance)
```

<a id="sym-1653247"></a>

## boost::geometry::index::detail::smallest_for_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/smallest_for_indexable.hpp, строка 48 · function

```
result_type boost::geometry::index::detail::smallest_for_indexable::apply(Geometry const & g,Indexable const & i,Data const & data)
```

AST · строки 48–59

```
50 Объявляет — result_type r1 = smallest_for_indexable< Geometry, Indexable, IndexableTag, AlgoTag, N - 1 >::apply(g, i, data);
54 Объявляет — result_type r2 = smallest_for_indexable_dimension< Geometry, Indexable, IndexableTag, AlgoTag, N - 1 >::apply(g, i, data);
58 Возвращает r1 < r2 ? r1 : r2
```

<a id="sym-1653248"></a>

## boost::geometry::index::detail::smallest_for_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/smallest_for_indexable.hpp, строка 74 · function

```
result_type boost::geometry::index::detail::smallest_for_indexable::apply(Geometry const & g,Indexable const & i,Data const & data)
```

AST · строки 74–80

```
76 Возвращает smallest_for_indexable_dimension< Geometry, Indexable, IndexableTag, AlgoTag, 0 >::apply(g, i, data)
```

<a id="sym-1653249"></a>

## boost::geometry::index::detail::sum_for_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/sum_for_indexable.hpp, строка 47 · function

```
result_type boost::geometry::index::detail::sum_for_indexable::apply(Geometry const & g,Indexable const & i)
```

AST · строки 47–56

```
49 Возвращает sum_for_indexable< Geometry, Indexable, IndexableTag, AlgoTag, N - 1 >::apply(g, i) + sum_for_indexable_dimension< Geometry, Indexable, IndexableTag, AlgoTag, N - 1 >::apply(g, i)
```

<a id="sym-1653250"></a>

## boost::geometry::index::detail::sum_for_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/sum_for_indexable.hpp, строка 70 · function

```
result_type boost::geometry::index::detail::sum_for_indexable::apply(Geometry const & g,Indexable const & i)
```

AST · строки 70–76

```
72 Возвращает sum_for_indexable_dimension< Geometry, Indexable, IndexableTag, AlgoTag, 0 >::apply(g, i)
```

<a id="sym-1653251"></a>

## boost::geometry::index::detail::union_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/algorithms/union_content.hpp, строка 24 · function

```
default_content_result<Box>::type boost::geometry::index::detail::union_content(Box const & b,Geometry const & g)
```

AST · строки 24–29

```
26 Объявляет — Box expanded_box(b);
27 Вызывает geometry::expand(expanded_box, g)
28 Возвращает detail::content(expanded_box)
```

<a id="sym-1653252"></a>

## boost::geometry::index::detail::bounded_view_base::bounded_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 71 · function

```
boost::geometry::index::detail::bounded_view_base::bounded_view_base(Segment const & segment,Strategy const &)
```

AST · строки 71–73

```
72 Инициализирует — : m_segment(segment)
73 Пустое тело функции.
```

<a id="sym-1653253"></a>

## boost::geometry::index::detail::bounded_view_base::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 76 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_min() const
```

AST · строки 76–81

```
78 Возвращает boost::numeric_cast<coordinate_type>( (std::min)( geometry::get<0, Dimension>(m_segment), geometry::get<1, Dimension>(m_segment) ) )
```

<a id="sym-1653254"></a>

## boost::geometry::index::detail::bounded_view_base::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 84 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_max() const
```

AST · строки 84–89

```
86 Возвращает boost::numeric_cast<coordinate_type>( (std::max)( geometry::get<0, Dimension>(m_segment), geometry::get<1, Dimension>(m_segment) ) )
```

<a id="sym-1653255"></a>

## boost::geometry::index::detail::bounded_view_base::bounded_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 100 · function

```
boost::geometry::index::detail::bounded_view_base::bounded_view_base(Segment const & segment,Strategy const & strategy)
```

Передаёт управление geometry::envelope с аргументами segment, m_box, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает geometry::envelope(segment, m_box, strategy)
```

<a id="sym-1653256"></a>

## boost::geometry::index::detail::bounded_view_base::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 106 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_min() const
```

AST · строки 106–109

```
108 Возвращает geometry::get<min_corner, Dimension>(m_box)
```

<a id="sym-1653257"></a>

## boost::geometry::index::detail::bounded_view_base::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 112 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_max() const
```

AST · строки 112–115

```
114 Возвращает geometry::get<max_corner, Dimension>(m_box)
```

<a id="sym-1653258"></a>

## boost::geometry::index::detail::bounded_view_base::bounded_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 129 · function

```
boost::geometry::index::detail::bounded_view_base::bounded_view_base(BoxIn const & box,Strategy const &)
```

AST · строки 129–131

```
130 Инициализирует — : m_box(box)
131 Пустое тело функции.
```

<a id="sym-1653259"></a>

## boost::geometry::index::detail::bounded_view_base::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 134 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_min() const
```

AST · строки 134–138

```
136 Возвращает boost::numeric_cast<coordinate_type>( geometry::get<min_corner, Dimension>(m_box) )
```

<a id="sym-1653260"></a>

## boost::geometry::index::detail::bounded_view_base::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 141 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_max() const
```

AST · строки 141–145

```
143 Возвращает boost::numeric_cast<coordinate_type>( geometry::get<max_corner, Dimension>(m_box) )
```

<a id="sym-1653261"></a>

## boost::geometry::index::detail::bounded_view_base::bounded_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 159 · function

```
boost::geometry::index::detail::bounded_view_base::bounded_view_base(Point const & point,Strategy const &)
```

AST · строки 159–161

```
160 Инициализирует — : m_point(point)
161 Пустое тело функции.
```

<a id="sym-1653262"></a>

## boost::geometry::index::detail::bounded_view_base::get_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 164 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_min() const
```

AST · строки 164–168

```
166 Возвращает boost::numeric_cast<coordinate_type>( geometry::get<Dimension>(m_point) )
```

<a id="sym-1653263"></a>

## boost::geometry::index::detail::bounded_view_base::get_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 171 · function

```
coordinate_type boost::geometry::index::detail::bounded_view_base::get_max() const
```

AST · строки 171–175

```
173 Возвращает boost::numeric_cast<coordinate_type>( geometry::get<Dimension>(m_point) )
```

<a id="sym-1653264"></a>

## boost::geometry::index::detail::bounded_view::bounded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 192 · function

```
boost::geometry::index::detail::bounded_view::bounded_view(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 192–194

```
193 Инициализирует — : base_type(geometry, strategy)
194 Пустое тело функции.
```

<a id="sym-1653265"></a>

## boost::geometry::index::detail::bounded_view::bounded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 221 · function

```
boost::geometry::index::detail::bounded_view::bounded_view(Geometry const & geometry,default_strategy const &)
```

AST · строки 221–223

```
222 Инициализирует — : base_type(geometry, strategy_type())
223 Пустое тело функции.
```

<a id="sym-1653266"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 254 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(box_type const & b)
```

AST · строки 254–257

```
256 Возвращает b.template get_min<Dimension>()
```

<a id="sym-1653267"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/bounded_view.hpp, строка 272 · function

```
coordinate_type boost::geometry::traits::indexed_access::get(box_type const & b)
```

AST · строки 272–275

```
274 Возвращает b.template get_max<Dimension>()
```

<a id="sym-1653268"></a>

## boost::geometry::index::detail::to_nearest::to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 45 · function

```
boost::geometry::index::detail::to_nearest::to_nearest(T const & v)
```

AST · строки 45–45

```
45 Инициализирует — : value(v)
45 Пустое тело функции.
```

<a id="sym-1653269"></a>

## boost::geometry::index::detail::to_centroid::to_centroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 52 · function

```
boost::geometry::index::detail::to_centroid::to_centroid(T const & v)
```

AST · строки 52–52

```
52 Инициализирует — : value(v)
52 Пустое тело функции.
```

<a id="sym-1653270"></a>

## boost::geometry::index::detail::to_furthest::to_furthest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 59 · function

```
boost::geometry::index::detail::to_furthest::to_furthest(T const & v)
```

AST · строки 59–59

```
59 Инициализирует — : value(v)
59 Пустое тело функции.
```

<a id="sym-1653271"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 78 · function

```
T const & boost::geometry::index::detail::relation::value(T const & v)
```

Границы Ctags · строки 78–78

```
78 Возвращает v
```

<a id="sym-1653272"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 79 · function

```
T & boost::geometry::index::detail::relation::value(T & v)
```

Границы Ctags · строки 79–79

```
79 Возвращает v
```

<a id="sym-1653273"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 87 · function

```
T const & boost::geometry::index::detail::relation::value(to_nearest<T> const & r)
```

Границы Ctags · строки 87–87

```
87 Возвращает r.value
```

<a id="sym-1653274"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 88 · function

```
T & boost::geometry::index::detail::relation::value(to_nearest<T> & r)
```

Границы Ctags · строки 88–88

```
88 Возвращает r.value
```

<a id="sym-1653275"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 96 · function

```
T const & boost::geometry::index::detail::relation::value(to_centroid<T> const & r)
```

Границы Ctags · строки 96–96

```
96 Возвращает r.value
```

<a id="sym-1653276"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 97 · function

```
T & boost::geometry::index::detail::relation::value(to_centroid<T> & r)
```

Границы Ctags · строки 97–97

```
97 Возвращает r.value
```

<a id="sym-1653277"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 105 · function

```
T const & boost::geometry::index::detail::relation::value(to_furthest<T> const & r)
```

Границы Ctags · строки 105–105

```
105 Возвращает r.value
```

<a id="sym-1653278"></a>

## boost::geometry::index::detail::relation::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 106 · function

```
T & boost::geometry::index::detail::relation::value(to_furthest<T> & r)
```

Границы Ctags · строки 106–106

```
106 Возвращает r.value
```

<a id="sym-1653279"></a>

## boost::geometry::index::detail::comparable_distance_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 122 · function

```
result_type boost::geometry::index::detail::comparable_distance_call::apply(G1 const & g1,G2 const & g2,Strategy const & s)
```

Возвращает результат geometry::comparable_distance с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает geometry::comparable_distance(g1, g2, s)
```

<a id="sym-1653280"></a>

## boost::geometry::index::detail::comparable_distance_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 139 · function

```
result_type boost::geometry::index::detail::comparable_distance_call::apply(G1 const & g1,G2 const & g2,default_strategy const &)
```

Возвращает результат geometry::comparable_distance с аргументами g1, g2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает geometry::comparable_distance(g1, g2)
```

<a id="sym-1653281"></a>

## boost::geometry::index::detail::calculate_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 170 · function

```
bool boost::geometry::index::detail::calculate_distance::apply(predicates::nearest<PointRelation> const & p,Indexable const & i,Strategy const & s,result_type & result)
```

AST · строки 170–175

```
173 Записывает в result значение call_type::apply(relation::value(p.point_or_relation), i, s)
174 Возвращает true
```

<a id="sym-1653282"></a>

## boost::geometry::index::detail::calculate_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 187 · function

```
bool boost::geometry::index::detail::calculate_distance::apply(predicates::nearest<to_centroid<Point>> const & p,Indexable const & i,Strategy const &,result_type & result)
```

AST · строки 187–192

```
190 Записывает в result значение index::detail::comparable_distance_centroid(p.point_or_relation.value, i)
191 Возвращает true
```

<a id="sym-1653283"></a>

## boost::geometry::index::detail::calculate_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 204 · function

```
bool boost::geometry::index::detail::calculate_distance::apply(predicates::nearest<to_furthest<Point>> const & p,Indexable const & i,Strategy const &,result_type & result)
```

AST · строки 204–209

```
207 Записывает в result значение index::detail::comparable_distance_far(p.point_or_relation.value, i)
208 Возвращает true
```

<a id="sym-1653284"></a>

## boost::geometry::index::detail::calculate_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/distance_predicates.hpp, строка 219 · function

```
bool boost::geometry::index::detail::calculate_distance::apply(predicates::path<SegmentOrLinestring> const & p,Indexable const & i,Strategy const &,result_type & result)
```

Возвращает результат index::detail::path_intersection с аргументами i, p.geometry, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–223

```
222 Возвращает index::detail::path_intersection(i, p.geometry, result)
```

<a id="sym-1653285"></a>

## boost::geometry::index::detail::throw_runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/exception.hpp, строка 26 · function

```
void boost::geometry::index::detail::throw_runtime_error(const char * str)
```

AST · строки 26–29

```
28 Вызывает BOOST_THROW_EXCEPTION(std::runtime_error(str))
```

<a id="sym-1653286"></a>

## boost::geometry::index::detail::throw_logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/exception.hpp, строка 31 · function

```
void boost::geometry::index::detail::throw_logic_error(const char * str)
```

AST · строки 31–34

```
33 Вызывает BOOST_THROW_EXCEPTION(std::logic_error(str))
```

<a id="sym-1653287"></a>

## boost::geometry::index::detail::throw_invalid_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/exception.hpp, строка 36 · function

```
void boost::geometry::index::detail::throw_invalid_argument(const char * str)
```

AST · строки 36–39

```
38 Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument(str))
```

<a id="sym-1653288"></a>

## boost::geometry::index::detail::throw_length_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/exception.hpp, строка 41 · function

```
void boost::geometry::index::detail::throw_length_error(const char * str)
```

AST · строки 41–44

```
43 Вызывает BOOST_THROW_EXCEPTION(std::length_error(str))
```

<a id="sym-1653289"></a>

## boost::geometry::index::detail::throw_out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/exception.hpp, строка 46 · function

```
void boost::geometry::index::detail::throw_out_of_range(const char * str)
```

AST · строки 46–49

```
48 Вызывает BOOST_THROW_EXCEPTION(std::out_of_range(str))
```

<a id="sym-1653290"></a>

## boost::geometry::index::detail::push_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 18 · function

```
void boost::geometry::index::detail::push_maxmin_heap(It first,It last,Compare comp)
```

AST · строки 18–22

```
20 Объявляет — using namespace minmax_heap_detail;
21 Вызывает minmax_heap_detail::push_heap<max_call, min_call>(first, last, comp)
```

<a id="sym-1653291"></a>

## boost::geometry::index::detail::push_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 25 · function

```
void boost::geometry::index::detail::push_maxmin_heap(It first,It last)
```

AST · строки 25–29

```
27 Объявляет — using namespace minmax_heap_detail;
28 Вызывает minmax_heap_detail::push_heap<max_call, min_call>(first, last, std::less<>())
```

<a id="sym-1653292"></a>

## boost::geometry::index::detail::pop_top_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 32 · function

```
void boost::geometry::index::detail::pop_top_maxmin_heap(It first,It last,Compare comp)
```

AST · строки 32–36

```
34 Объявляет — using namespace minmax_heap_detail;
35 Вызывает pop_heap<max_call, min_call>(first, first, last, comp)
```

<a id="sym-1653293"></a>

## boost::geometry::index::detail::pop_top_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 39 · function

```
void boost::geometry::index::detail::pop_top_maxmin_heap(It first,It last)
```

AST · строки 39–43

```
41 Объявляет — using namespace minmax_heap_detail;
42 Вызывает pop_heap<max_call, min_call>(first, first, last, std::less<>())
```

<a id="sym-1653294"></a>

## boost::geometry::index::detail::pop_bottom_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 46 · function

```
void boost::geometry::index::detail::pop_bottom_maxmin_heap(It first,It last,Compare comp)
```

AST · строки 46–51

```
48 Объявляет — using namespace minmax_heap_detail;
49 Объявляет — It bottom = minmax_heap_detail::bottom_heap<max_call>(first, last, comp);
50 Вызывает pop_heap<max_call, min_call>(first, bottom, last, comp)
```

<a id="sym-1653295"></a>

## boost::geometry::index::detail::pop_bottom_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 54 · function

```
void boost::geometry::index::detail::pop_bottom_maxmin_heap(It first,It last)
```

AST · строки 54–60

```
56 Объявляет — using namespace minmax_heap_detail;
57 Объявляет — auto&& comp = std::less<>();
58 Объявляет — It bottom = minmax_heap_detail::bottom_heap<max_call>(first, last, comp);
59 Вызывает pop_heap<max_call, min_call>(first, bottom, last, comp)
```

<a id="sym-1653296"></a>

## boost::geometry::index::detail::make_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 63 · function

```
void boost::geometry::index::detail::make_maxmin_heap(It first,It last,Compare comp)
```

AST · строки 63–67

```
65 Объявляет — using namespace minmax_heap_detail;
66 Возвращает minmax_heap_detail::make_heap<max_call, min_call>(first, last, comp)
```

<a id="sym-1653297"></a>

## boost::geometry::index::detail::make_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 70 · function

```
void boost::geometry::index::detail::make_maxmin_heap(It first,It last)
```

AST · строки 70–74

```
72 Объявляет — using namespace minmax_heap_detail;
73 Возвращает minmax_heap_detail::make_heap<max_call, min_call>(first, last, std::less<>())
```

<a id="sym-1653298"></a>

## boost::geometry::index::detail::is_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 77 · function

```
bool boost::geometry::index::detail::is_maxmin_heap(It first,It last,Compare comp)
```

AST · строки 77–81

```
79 Объявляет — using namespace minmax_heap_detail;
80 Возвращает minmax_heap_detail::is_heap<max_call>(first, last, comp)
```

<a id="sym-1653299"></a>

## boost::geometry::index::detail::is_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 84 · function

```
bool boost::geometry::index::detail::is_maxmin_heap(It first,It last)
```

AST · строки 84–88

```
86 Объявляет — using namespace minmax_heap_detail;
87 Возвращает minmax_heap_detail::is_heap<max_call>(first, last, std::less<>())
```

<a id="sym-1653300"></a>

## boost::geometry::index::detail::bottom_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 91 · function

```
decltype(auto) boost::geometry::index::detail::bottom_maxmin_heap(It first,It last,Compare comp)
```

AST · строки 91–95

```
93 Объявляет — using namespace minmax_heap_detail;
94 Возвращает *minmax_heap_detail::bottom_heap<max_call>(first, last, comp)
```

<a id="sym-1653301"></a>

## boost::geometry::index::detail::bottom_maxmin_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/maxmin_heap.hpp, строка 98 · function

```
decltype(auto) boost::geometry::index::detail::bottom_maxmin_heap(It first,It last)
```

AST · строки 98–102

```
100 Объявляет — using namespace minmax_heap_detail;
101 Возвращает *minmax_heap_detail::bottom_heap<max_call>(first, last, std::less<>())
```

<a id="sym-1653302"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 46 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 46–52

```
48 Операция — ++i
49 Объявляет — int r = 0;
50 Цикл с условием — while (i >>= 1)
50   Операция — ++r
51 Возвращает r
```

<a id="sym-1653303"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 64 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 64–69

```
66 Объявляет — unsigned long r = 0;
67 Вызывает _BitScanReverse(&r, (unsigned long)(i + 1))
68 Возвращает int(r)
```

<a id="sym-1653304"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 72 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 72–82

```
74 Объявляет — unsigned long r = 0;
75 Ветка препроцессора — #ifdef _WIN64
76   Вызывает _BitScanReverse64(&r, (unsigned long long)(i + 1))
77   Ветка препроцессора — #else
78     Если (_BitScanReverse(&r, (unsigned long)((i + 1) >> 32)))
78       Обновляет r операцией += с 32
79     Иначе
79       Вызывает _BitScanReverse(&r, (unsigned long)(i + 1))
81 Возвращает int(r)
```

<a id="sym-1653305"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 89 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 89–92

```
91 Возвращает 31 - __builtin_clzl((unsigned long)(i + 1))
```

<a id="sym-1653306"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 95 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 95–98

```
97 Возвращает 63 - __builtin_clzll((unsigned long long)(i + 1))
```

<a id="sym-1653307"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 103 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 103–113

```
105 Операция — ++i
106 Объявляет — int r = 0;
107 Если (i >= 65536)
107   Обновляет r операцией += с 16
107   Обновляет i операцией >>= с 16
108 Если (i >= 256)
108   Обновляет r операцией += с 8
108   Обновляет i операцией >>= с 8
109 Если (i >= 16)
109   Обновляет r операцией += с 4
109   Обновляет i операцией >>= с 4
110 Если (i >= 4)
110   Обновляет r операцией += с 2
110   Обновляет i операцией >>= с 2
111 Если (i >= 2)
111   Обновляет r операцией += с 1
111   Обновляет i операцией >>= с 1
112 Возвращает r
```

<a id="sym-1653308"></a>

## boost::geometry::index::detail::minmax_heap_detail::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 116 · function

```
int boost::geometry::index::detail::minmax_heap_detail::level(T i)
```

AST · строки 116–127

```
118 Операция — ++i
119 Объявляет — int r = 0;
120 Если (i >= 4294967296ll)
120   Обновляет r операцией += с 32
120   Обновляет i операцией >>= с 32
121 Если (i >= 65536ll)
121   Обновляет r операцией += с 16
121   Обновляет i операцией >>= с 16
122 Если (i >= 256ll)
122   Обновляет r операцией += с 8
122   Обновляет i операцией >>= с 8
123 Если (i >= 16ll)
123   Обновляет r операцией += с 4
123   Обновляет i операцией >>= с 4
124 Если (i >= 4ll)
124   Обновляет r операцией += с 2
124   Обновляет i операцией >>= с 2
125 Если (i >= 2ll)
125   Обновляет r операцией += с 1
125   Обновляет i операцией >>= с 1
126 Возвращает r
```

<a id="sym-1653309"></a>

## boost::geometry::index::detail::minmax_heap_detail::min_call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 136 · function

```
bool boost::geometry::index::detail::minmax_heap_detail::min_call::operator ()(Compare && comp,T1 const & v1,T2 const & v2) const
```

Возвращает результат comp с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает comp(v1, v2)
```

<a id="sym-1653310"></a>

## boost::geometry::index::detail::minmax_heap_detail::max_call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 145 · function

```
bool boost::geometry::index::detail::minmax_heap_detail::max_call::operator ()(Compare && comp,T1 const & v1,T2 const & v2) const
```

Возвращает результат comp с аргументами v2, v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает comp(v2, v1)
```

<a id="sym-1653311"></a>

## boost::geometry::index::detail::minmax_heap_detail::push_heap2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 153 · function

```
void boost::geometry::index::detail::minmax_heap_detail::push_heap2(It first,diff_t<It> c,val_t<It> val,Compare comp)
```

AST · строки 153–167

```
155 Цикл с условием — while (c > 2)
157   Объявляет — diff_t<It> const g = (c - 3) >> 2;
158   Если (! Call()(comp, val, *(first + g)))
160     Выходит из ближайшего цикла или switch — break;
162   Записывает в *(first + c) значение std::move(*(first + g))
163   Записывает в c значение g
166 Записывает в *(first + c) значение std::move(val)
```

<a id="sym-1653312"></a>

## boost::geometry::index::detail::minmax_heap_detail::push_heap1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 170 · function

```
void boost::geometry::index::detail::minmax_heap_detail::push_heap1(It first,diff_t<It> c,val_t<It> val,Compare comp)
```

AST · строки 170–182

```
172 Объявляет — diff_t<It> const p = (c - 1) >> 1;
173 Если (MinCall()(comp, *(first + p), val))
175   Записывает в *(first + c) значение std::move(*(first + p))
176   Возвращает push_heap2<MaxCall>(first, p, std::move(val), comp)
178 Иначе
180   Возвращает push_heap2<MinCall>(first, c, std::move(val), comp)
```

<a id="sym-1653313"></a>

## boost::geometry::index::detail::minmax_heap_detail::push_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 185 · function

```
void boost::geometry::index::detail::minmax_heap_detail::push_heap(It first,It last,Compare comp)
```

AST · строки 185–203

```
187 Объявляет — diff_t<It> const size = last - first;
188 Если (size < 2)
190   Завершает вызов без значения
193 Объявляет — diff_t<It> c = size - 1;
194 Объявляет — val_t<It> val = std::move(*(first + c));
195 Если (level(c) % 2 == 0)
197   Вызывает push_heap1<MinCall, MaxCall>(first, c, std::move(val), comp)
199 Иначе
201   Вызывает push_heap1<MaxCall, MinCall>(first, c, std::move(val), comp)
```

<a id="sym-1653314"></a>

## boost::geometry::index::detail::minmax_heap_detail::pick_grandchild4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 207 · function

```
diff_t<It> boost::geometry::index::detail::minmax_heap_detail::pick_grandchild4(It first,diff_t<It> f,Compare comp)
```

AST · строки 207–213

```
209 Объявляет — It it = first + f;
210 Объявляет — diff_t<It> m1 = Call()(comp, *(it), *(it + 1)) ? f : f + 1;
211 Объявляет — diff_t<It> m2 = Call()(comp, *(it + 2), *(it + 3)) ? f + 2 : f + 3;
212 Возвращает Call()(comp, *(first + m1), *(first + m2)) ? m1 : m2
```

<a id="sym-1653315"></a>

## boost::geometry::index::detail::minmax_heap_detail::pop_heap1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 230 · function

```
void boost::geometry::index::detail::minmax_heap_detail::pop_heap1(It first,diff_t<It> p,diff_t<It> size,val_t<It> val,Compare comp)
```

AST · строки 230–305

```
232 Если (size >= 7)
234   Объявляет — diff_t<It> const last_g = (size - 3) >> 2;
235   Цикл с условием — while (p < last_g) // p is grandparent of 4 grandchildren
237     Объявляет — diff_t<It> const ll = 4 * p + 3;
238     Объявляет — diff_t<It> const m = pick_grandchild4<Call>(first, ll, comp);
240     Если (! Call()(comp, *(first + m), val))
242       Выходит из ближайшего цикла или switch — break;
245     Записывает в *(first + p) значение std::move(*(first + m))
247     Объявляет — diff_t<It> par = (m - 1) >> 1;
248     Если (Call()(comp, *(first + par), val))
250       Объявляет — using std::swap;
251       Вызывает swap(*(first + par), val)
254     Записывает в p значение m
258 Если (size >= 2 && p <= ((size - 2) >> 1))
260   Объявляет — diff_t<It> const l = 2 * p + 1;
261   Объявляет — diff_t<It> m = l;
262   Если (size >= 3 && p <= ((size - 3) >> 1))
265     Объявляет — diff_t<It> m2 = l + 1;
266     Если (size >= 4 && p <= ((size - 4) >> 2))
268       Объявляет — diff_t<It> const ll = 2 * l + 1;
269       Записывает в m значение ll
271       Если (size >= 5 && p <= ((size - 5) >> 2))
273         Записывает в m значение Call()(comp, *(first + ll), *(first + ll + 1)) ? ll : (ll + 1)
275         Если (size >= 6 && p <= ((size - 6) >> 2))
278           Записывает в m2 значение ll + 2
283     Записывает в m значение Call()(comp, *(first + m), *(first + m2)) ? m : m2
286   Если (Call()(comp, *(first + m), val))
288     Записывает в *(first + p) значение std::move(*(first + m))
290     Если (m >= 3 && p <= ((m - 3) >> 2))
292       Объявляет — diff_t<It> par = (m - 1) >> 1;
293       Если (Call()(comp, *(first + par), val))
295         Объявляет — using std::swap;
296         Вызывает swap(*(first + par), val)
300     Записывает в p значение m
304 Записывает в *(first + p) значение std::move(val)
```

<a id="sym-1653316"></a>

## boost::geometry::index::detail::minmax_heap_detail::pop_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 308 · function

```
void boost::geometry::index::detail::minmax_heap_detail::pop_heap(It first,It el,It last,Compare comp)
```

AST · строки 308–332

```
310 Объявляет — diff_t<It> size = last - first;
311 Если (size < 2)
313   Завершает вызов без значения
316 Операция — --last
317 Объявляет — val_t<It> val = std::move(*last);
318 Записывает в *last значение std::move(*el)
321 Операция — --size
323 Объявляет — diff_t<It> p = el - first;
324 Если (level(p) % 2 == 0)
326   Вызывает pop_heap1<MinCall>(first, p, size, std::move(val), comp)
328 Иначе
330   Вызывает pop_heap1<MaxCall>(first, p, size, std::move(val), comp)
```

<a id="sym-1653317"></a>

## boost::geometry::index::detail::minmax_heap_detail::make_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 335 · function

```
void boost::geometry::index::detail::minmax_heap_detail::make_heap(It first,It last,Compare comp)
```

AST · строки 335–365

```
337 Объявляет — diff_t<It> size = last - first;
338 Объявляет — diff_t<It> p = size / 2;
339 Если (p <= 0)
341   Завершает вызов без значения
344 Объявляет — int level_p = level(p - 1);
345 Объявляет — diff_t<It> level_f = (diff_t<It>(1) << level_p) - 1;
346 Цикл с условием — while (p > 0)
348   Операция — --p
349   Объявляет — val_t<It> val = std::move(*(first + p));
350   Если (level_p % 2 == 0)
352     Вызывает pop_heap1<MinCall>(first, p, size, std::move(val), comp)
354   Иначе
356     Вызывает pop_heap1<MaxCall>(first, p, size, std::move(val), comp)
359   Если (p == level_f)
361     Операция — --level_p
362     Обновляет level_f операцией >>= с 1
```

<a id="sym-1653318"></a>

## boost::geometry::index::detail::minmax_heap_detail::is_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 368 · function

```
bool boost::geometry::index::detail::minmax_heap_detail::is_heap(It first,It last,Compare comp)
```

AST · строки 368–417

```
370 Объявляет — diff_t<It> const size = last - first;
371 Объявляет — diff_t<It> pow2 = 4;
372 Объявляет — bool is_min_level = false;
373 Цикл — for (diff_t<It> i = 1; i < size; ++i)
375   Если (i == pow2 - 1)
377     Обновляет pow2 операцией *= с 2
378     Записывает в is_min_level значение ! is_min_level
381   Объявляет — diff_t<It> const p = (i - 1) >> 1;
382   Если (is_min_level)
384     Если (Call()(comp, *(first + p), *(first + i)))
386       Возвращает false
389   Иначе
391     Если (Call()(comp, *(first + i), *(first + p)))
393       Возвращает false
397   Если (i >= 3)
399     Объявляет — diff_t<It> const g = (p - 1) >> 1;
400     Если (is_min_level)
402       Если (Call()(comp, *(first + i), *(first + g)))
404         Возвращает false
407     Иначе
409       Если (Call()(comp, *(first + g), *(first + i)))
411         Возвращает false
416 Возвращает true
```

<a id="sym-1653319"></a>

## boost::geometry::index::detail::minmax_heap_detail::bottom_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 420 · function

```
It boost::geometry::index::detail::minmax_heap_detail::bottom_heap(It first,It last,Compare comp)
```

AST · строки 420–426

```
422 Объявляет — diff_t<It> const size = last - first;
423 Возвращает size <= 1 ? first : size == 2 ? (first + 1) : Call()(comp, *(first + 1), *(first + 2)) ? (first + 2) : (first + 1)
```

<a id="sym-1653320"></a>

## boost::geometry::index::detail::push_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 432 · function

```
void boost::geometry::index::detail::push_minmax_heap(It first,It last,Compare comp)
```

AST · строки 432–436

```
434 Объявляет — using namespace minmax_heap_detail;
435 Вызывает minmax_heap_detail::push_heap<min_call, max_call>(first, last, comp)
```

<a id="sym-1653321"></a>

## boost::geometry::index::detail::push_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 439 · function

```
void boost::geometry::index::detail::push_minmax_heap(It first,It last)
```

AST · строки 439–443

```
441 Объявляет — using namespace minmax_heap_detail;
442 Вызывает minmax_heap_detail::push_heap<min_call, max_call>(first, last, std::less<>())
```

<a id="sym-1653322"></a>

## boost::geometry::index::detail::pop_top_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 446 · function

```
void boost::geometry::index::detail::pop_top_minmax_heap(It first,It last,Compare comp)
```

AST · строки 446–450

```
448 Объявляет — using namespace minmax_heap_detail;
449 Вызывает pop_heap<min_call, max_call>(first, first, last, comp)
```

<a id="sym-1653323"></a>

## boost::geometry::index::detail::pop_top_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 453 · function

```
void boost::geometry::index::detail::pop_top_minmax_heap(It first,It last)
```

AST · строки 453–457

```
455 Объявляет — using namespace minmax_heap_detail;
456 Вызывает pop_heap<min_call, max_call>(first, first, last, std::less<>())
```

<a id="sym-1653324"></a>

## boost::geometry::index::detail::pop_bottom_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 460 · function

```
void boost::geometry::index::detail::pop_bottom_minmax_heap(It first,It last,Compare comp)
```

AST · строки 460–465

```
462 Объявляет — using namespace minmax_heap_detail;
463 Объявляет — It bottom = minmax_heap_detail::bottom_heap<min_call>(first, last, comp);
464 Вызывает pop_heap<min_call, max_call>(first, bottom, last, comp)
```

<a id="sym-1653325"></a>

## boost::geometry::index::detail::pop_bottom_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 468 · function

```
void boost::geometry::index::detail::pop_bottom_minmax_heap(It first,It last)
```

AST · строки 468–474

```
470 Объявляет — using namespace minmax_heap_detail;
471 Объявляет — auto&& comp = std::less<>();
472 Объявляет — It bottom = minmax_heap_detail::bottom_heap<min_call>(first, last, comp);
473 Вызывает pop_heap<min_call, max_call>(first, bottom, last, comp)
```

<a id="sym-1653326"></a>

## boost::geometry::index::detail::make_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 477 · function

```
void boost::geometry::index::detail::make_minmax_heap(It first,It last,Compare comp)
```

AST · строки 477–481

```
479 Объявляет — using namespace minmax_heap_detail;
480 Возвращает minmax_heap_detail::make_heap<min_call, max_call>(first, last, comp)
```

<a id="sym-1653327"></a>

## boost::geometry::index::detail::make_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 484 · function

```
void boost::geometry::index::detail::make_minmax_heap(It first,It last)
```

AST · строки 484–488

```
486 Объявляет — using namespace minmax_heap_detail;
487 Возвращает minmax_heap_detail::make_heap<min_call, max_call>(first, last, std::less<>())
```

<a id="sym-1653328"></a>

## boost::geometry::index::detail::is_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 491 · function

```
bool boost::geometry::index::detail::is_minmax_heap(It first,It last,Compare comp)
```

AST · строки 491–495

```
493 Объявляет — using namespace minmax_heap_detail;
494 Возвращает minmax_heap_detail::is_heap<min_call>(first, last, comp)
```

<a id="sym-1653329"></a>

## boost::geometry::index::detail::is_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 498 · function

```
bool boost::geometry::index::detail::is_minmax_heap(It first,It last)
```

AST · строки 498–502

```
500 Объявляет — using namespace minmax_heap_detail;
501 Возвращает minmax_heap_detail::is_heap<min_call>(first, last, std::less<>())
```

<a id="sym-1653330"></a>

## boost::geometry::index::detail::bottom_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 505 · function

```
decltype(auto) boost::geometry::index::detail::bottom_minmax_heap(It first,It last,Compare comp)
```

AST · строки 505–509

```
507 Объявляет — using namespace minmax_heap_detail;
508 Возвращает *minmax_heap_detail::bottom_heap<min_call>(first, last, comp)
```

<a id="sym-1653331"></a>

## boost::geometry::index::detail::bottom_minmax_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/minmax_heap.hpp, строка 512 · function

```
decltype(auto) boost::geometry::index::detail::bottom_minmax_heap(It first,It last)
```

AST · строки 512–516

```
514 Объявляет — using namespace minmax_heap_detail;
515 Возвращает *minmax_heap_detail::bottom_heap<min_call>(first, last, std::less<>())
```

<a id="sym-1653332"></a>

## boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 49 · function

```
boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl()
```

AST · строки 49–49

```
49 Инициализирует — : fun(nullptr)
49 Пустое тело функции.
```

<a id="sym-1653333"></a>

## boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 50 · function

```
boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl(Fun f)
```

AST · строки 50–50

```
50 Инициализирует — : fun(f)
50 Пустое тело функции.
```

<a id="sym-1653334"></a>

## boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 57 · prototype

```
boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl()
```

[Разбор связанной реализации](symbols-1654.md#sym-1653332)

<a id="sym-1653335"></a>

## boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 58 · function

```
boost::geometry::index::detail::predicates::satisfies_impl::satisfies_impl(Fun const & f)
```

AST · строки 58–58

```
58 Инициализирует — : fun(f)
58 Пустое тело функции.
```

<a id="sym-1653336"></a>

## boost::geometry::index::detail::predicates::satisfies::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 67 · prototype

```
boost::geometry::index::detail::predicates::satisfies::satisfies()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653337"></a>

## boost::geometry::index::detail::predicates::satisfies::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 68 · function

```
boost::geometry::index::detail::predicates::satisfies::satisfies(Fun const & f)
```

AST · строки 68–68

```
68 Инициализирует — : base_t(f)
68 Пустое тело функции.
```

<a id="sym-1653338"></a>

## boost::geometry::index::detail::predicates::satisfies::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 69 · function

```
boost::geometry::index::detail::predicates::satisfies::satisfies(base_t const & b)
```

AST · строки 69–69

```
69 Инициализирует — : base_t(b)
69 Пустое тело функции.
```

<a id="sym-1653339"></a>

## boost::geometry::index::detail::predicates::spatial_predicate::spatial_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 86 · function

```
boost::geometry::index::detail::predicates::spatial_predicate::spatial_predicate()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1653340"></a>

## boost::geometry::index::detail::predicates::spatial_predicate::spatial_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 87 · function

```
boost::geometry::index::detail::predicates::spatial_predicate::spatial_predicate(Geometry const & g)
```

AST · строки 87–87

```
87 Инициализирует — : geometry(g)
87 Пустое тело функции.
```

<a id="sym-1653341"></a>

## boost::geometry::index::detail::predicates::nearest::nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 102 · function

```
boost::geometry::index::detail::predicates::nearest::nearest()
```

AST · строки 102–104

```
104 Пустое тело функции.
```

<a id="sym-1653342"></a>

## boost::geometry::index::detail::predicates::nearest::nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 105 · function

```
boost::geometry::index::detail::predicates::nearest::nearest(PointOrRelation const & por,std::size_t k)
```

AST · строки 105–108

```
106 Инициализирует — : point_or_relation(por) , count(k)
108 Пустое тело функции.
```

<a id="sym-1653343"></a>

## boost::geometry::index::detail::predicates::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 116 · function

```
boost::geometry::index::detail::predicates::path::path()
```

AST · строки 116–118

```
118 Пустое тело функции.
```

<a id="sym-1653344"></a>

## boost::geometry::index::detail::predicates::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 119 · function

```
boost::geometry::index::detail::predicates::path::path(SegmentOrLinestring const & g,std::size_t k)
```

AST · строки 119–122

```
120 Инициализирует — : geometry(g) , count(k)
122 Пустое тело функции.
```

<a id="sym-1653345"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 147 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::satisfies<Fun,false> const & p,Value const & v,Indexable const &,Strategy const &)
```

Возвращает результат p.fun с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает p.fun(v)
```

<a id="sym-1653346"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 157 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::satisfies<Fun,true> const & p,Value const & v,Indexable const &,Strategy const &)
```

AST · строки 157–160

```
159 Возвращает !p.fun(v)
```

<a id="sym-1653347"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 177 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::within с аргументами g2, g1, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает geometry::within(g2, g1, s)
```

<a id="sym-1653348"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 187 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::covered_by с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает geometry::covered_by(g1, g2, s)
```

<a id="sym-1653349"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 197 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::covered_by с аргументами g2, g1, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает geometry::covered_by(g2, g1, s)
```

<a id="sym-1653350"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 207 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::disjoint с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает geometry::disjoint(g1, g2, s)
```

<a id="sym-1653351"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 217 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::intersects с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает geometry::intersects(g1, g2, s)
```

<a id="sym-1653352"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 227 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::overlaps с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает geometry::overlaps(g1, g2, s)
```

<a id="sym-1653353"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 237 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::touches с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает geometry::touches(g1, g2, s)
```

<a id="sym-1653354"></a>

## boost::geometry::index::detail::spatial_predicate_call::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 247 · function

```
bool boost::geometry::index::detail::spatial_predicate_call::apply(G1 const & g1,G2 const & g2,S const & s)
```

Возвращает результат geometry::within с аргументами g1, g2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает geometry::within(g1, g2, s)
```

<a id="sym-1653355"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 262 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 262–265

```
264 Возвращает spatial_predicate_call<Tag>::apply(i, p.geometry, s)
```

<a id="sym-1653356"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 275 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 275–278

```
277 Возвращает !spatial_predicate_call<Tag>::apply(i, p.geometry, s)
```

<a id="sym-1653357"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 287 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::nearest<DistancePredicates> const &,Value const &,Box const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 287–290

```
289 Возвращает true
```

<a id="sym-1653358"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 297 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::path<Linestring> const &,Value const &,Box const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–300

```
299 Возвращает true
```

<a id="sym-1653359"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 311 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::satisfies<Fun,Negated> const &,Value const &,Box const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 311–314

```
313 Возвращает true
```

<a id="sym-1653360"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 338 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 338–341

```
340 Возвращает spatial_predicate_call<predicates::intersects_tag>::apply(i, p.geometry, s)
```

<a id="sym-1653361"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 351 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 351–354

```
353 Возвращает spatial_predicate_call<predicates::covers_tag>::apply(i, p.geometry, s)
```

<a id="sym-1653362"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 364 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 364–367

```
366 Возвращает spatial_predicate_call<predicates::covers_tag>::apply(i, p.geometry, s)
```

<a id="sym-1653363"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 377 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 377–380

```
379 Возвращает !spatial_predicate_call<predicates::covered_by_tag>::apply(i, p.geometry, s)
```

<a id="sym-1653364"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 402 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 402–405

```
404 Возвращает !spatial_predicate_call<Tag>::apply(i, p.geometry, s)
```

<a id="sym-1653365"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 415 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const &,Value const &,Indexable const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 415–418

```
417 Возвращает true
```

<a id="sym-1653366"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 428 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const &,Value const &,Indexable const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 428–431

```
430 Возвращает true
```

<a id="sym-1653367"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 441 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const & s)
```

AST · строки 441–444

```
443 Возвращает !spatial_predicate_call<predicates::covered_by_tag>::apply(i, p.geometry, s)
```

<a id="sym-1653368"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 454 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const &,Value const &,Indexable const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 454–457

```
456 Возвращает true
```

<a id="sym-1653369"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 467 · function

```
bool boost::geometry::index::detail::predicate_check::apply(Pred const & p,Value const &,Indexable const & i,Strategy const &)
```

AST · строки 467–470

```
469 Возвращает !spatial_predicate_call<predicates::intersects_tag>::apply(i, p.geometry)
```

<a id="sym-1653370"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 479 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::nearest<DistancePredicates> const &,Value const &,Box const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 479–482

```
481 Возвращает true
```

<a id="sym-1653371"></a>

## boost::geometry::index::detail::predicate_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 489 · function

```
bool boost::geometry::index::detail::predicate_check::apply(predicates::path<Linestring> const &,Value const &,Box const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 489–492

```
491 Возвращает true
```

<a id="sym-1653372"></a>

## boost::geometry::index::detail::predicates_element::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 523 · function

```
type const & boost::geometry::index::detail::predicates_element::get(T const & p)
```

Границы Ctags · строки 523–523

```
523 Возвращает p
```

<a id="sym-1653373"></a>

## boost::geometry::index::detail::predicates_element::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 532 · function

```
type const & boost::geometry::index::detail::predicates_element::get(predicate_type const & p)
```

Границы Ctags · строки 532–532

```
532 Возвращает std::get<I>(p)
```

<a id="sym-1653374"></a>

## boost::geometry::index::detail::predicates_check_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 543 · function

```
bool boost::geometry::index::detail::predicates_check_tuple::apply(TuplePredicates const & p,Value const & v,Indexable const & i,Strategy const & s)
```

AST · строки 543–551

```
545 Возвращает predicate_check < typename std::tuple_element<First, TuplePredicates>::type, Tag >::apply(std::get<First>(p), v, i, s) && predicates_check_tuple<TuplePredicates, Tag, First+1, Last>::apply(p, v, i, s)
```

<a id="sym-1653375"></a>

## boost::geometry::index::detail::predicates_check_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 558 · function

```
bool boost::geometry::index::detail::predicates_check_tuple::apply(TuplePredicates const &,Value const &,Indexable const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 558–561

```
560 Возвращает true
```

<a id="sym-1653376"></a>

## boost::geometry::index::detail::predicates_check_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 573 · function

```
bool boost::geometry::index::detail::predicates_check_impl::apply(Predicate const & p,Value const & v,Indexable const & i,Strategy const & s)
```

AST · строки 573–576

```
575 Возвращает predicate_check<Predicate, Tag>::apply(p, v, i, s)
```

<a id="sym-1653377"></a>

## boost::geometry::index::detail::predicates_check_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 591 · function

```
bool boost::geometry::index::detail::predicates_check_impl::apply(predicates_type const & p,Value const & v,Indexable const & i,Strategy const & s)
```

AST · строки 591–598

```
593 Возвращает predicates_check_tuple < predicates_type, Tag, First, Last >::apply(p, v, i, s)
```

<a id="sym-1653378"></a>

## boost::geometry::index::detail::predicates_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/predicates.hpp, строка 602 · function

```
bool boost::geometry::index::detail::predicates_check(Predicates const & p,Value const & v,Indexable const & i,Strategy const & s)
```

AST · строки 602–608

```
604 Возвращает detail::predicates_check_impl < Predicates, Tag, 0, predicates_length<Predicates>::value >::apply(p, v, i, s)
```

<a id="sym-1653379"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 35 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue()
```

AST · строки 35–37

```
36 Инициализирует — : c(), comp()
37 Пустое тело функции.
```

<a id="sym-1653380"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 39 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(Compare const & compare)
```

AST · строки 39–41

```
40 Инициализирует — : c(), comp(compare)
41 Пустое тело функции.
```

<a id="sym-1653381"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 43 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(Compare const & compare,Container const & cont)
```

AST · строки 43–47

```
44 Инициализирует — : c(cont), comp(compare)
46 Вызывает make_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653382"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 49 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(Compare const & compare,Container && cont)
```

AST · строки 49–53

```
50 Инициализирует — : c(std::move(cont)), comp(compare)
52 Вызывает make_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653383"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 56 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(It first,It last)
```

AST · строки 56–60

```
57 Инициализирует — : c(first, last), comp()
59 Вызывает make_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653384"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 63 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(It first,It last,Compare const & compare)
```

AST · строки 63–67

```
64 Инициализирует — : c(first, last), comp(compare)
66 Вызывает make_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653385"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 70 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(It first,It last,Compare const & compare,Container const & cont)
```

AST · строки 70–75

```
71 Инициализирует — : c(cont), comp(compare)
73 Вызывает c.insert(first, last)
74 Вызывает make_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653386"></a>

## boost::geometry::index::detail::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 78 · function

```
boost::geometry::index::detail::priority_dequeue::priority_dequeue(It first,It last,Compare const & compare,Container && cont)
```

AST · строки 78–83

```
79 Инициализирует — : c(std::move(cont)), comp(compare)
81 Вызывает c.insert(first, last)
82 Вызывает make_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653387"></a>

## boost::geometry::index::detail::priority_dequeue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 85 · function

```
const_reference boost::geometry::index::detail::priority_dequeue::top() const
```

AST · строки 85–88

```
87 Возвращает *c.begin()
```

<a id="sym-1653388"></a>

## boost::geometry::index::detail::priority_dequeue::bottom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 90 · function

```
const_reference boost::geometry::index::detail::priority_dequeue::bottom() const
```

AST · строки 90–93

```
92 Возвращает bottom_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653389"></a>

## boost::geometry::index::detail::priority_dequeue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 95 · function

```
void boost::geometry::index::detail::priority_dequeue::push(const value_type & value)
```

AST · строки 95–99

```
97 Вызывает c.push_back(value)
98 Вызывает push_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653390"></a>

## boost::geometry::index::detail::priority_dequeue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 101 · function

```
void boost::geometry::index::detail::priority_dequeue::push(value_type && value)
```

AST · строки 101–105

```
103 Вызывает c.push_back(std::move(value))
104 Вызывает push_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653391"></a>

## boost::geometry::index::detail::priority_dequeue::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 108 · function

```
void boost::geometry::index::detail::priority_dequeue::emplace(Args &&...args)
```

AST · строки 108–112

```
110 Вызывает c.emplace_back(std::forward<Args>(args)...)
111 Вызывает push_maxmin_heap(c.begin(), c.end(), comp)
```

<a id="sym-1653392"></a>

## boost::geometry::index::detail::priority_dequeue::pop_top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 114 · function

```
void boost::geometry::index::detail::priority_dequeue::pop_top()
```

AST · строки 114–118

```
116 Вызывает pop_top_maxmin_heap(c.begin(), c.end(), comp)
117 Вызывает c.pop_back()
```

<a id="sym-1653393"></a>

## boost::geometry::index::detail::priority_dequeue::pop_bottom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 120 · function

```
void boost::geometry::index::detail::priority_dequeue::pop_bottom()
```

AST · строки 120–124

```
122 Вызывает pop_bottom_maxmin_heap(c.begin(), c.end(), comp)
123 Вызывает c.pop_back()
```

<a id="sym-1653394"></a>

## boost::geometry::index::detail::priority_dequeue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 126 · function

```
bool boost::geometry::index::detail::priority_dequeue::empty() const
```

Возвращает результат c.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает c.empty()
```

<a id="sym-1653395"></a>

## boost::geometry::index::detail::priority_dequeue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 131 · function

```
size_t boost::geometry::index::detail::priority_dequeue::size() const
```

Возвращает результат c.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает c.size()
```

<a id="sym-1653396"></a>

## boost::geometry::index::detail::priority_dequeue::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/priority_dequeue.hpp, строка 136 · function

```
void boost::geometry::index::detail::priority_dequeue::swap(priority_dequeue & other)
```

AST · строки 136–141

```
138 Объявляет — using std::swap;
139 Вызывает std::swap(c, other.c)
140 Вызывает std::swap(comp, other.comp)
```

<a id="sym-1653397"></a>

## boost::geometry::index::adaptors::detail::query_range::query_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/adaptors.hpp, строка 39 · function

```
boost::geometry::index::adaptors::detail::query_range::query_range(index::rtree<Value,Options,IndexableGetter,EqualTo,Allocator> const & rtree,Predicates const & pred)
```

AST · строки 39–43

```
42 Вызывает rtree.query(pred, std::back_inserter(m_result))
```

<a id="sym-1653398"></a>

## boost::geometry::index::adaptors::detail::query_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/adaptors.hpp, строка 45 · function

```
iterator boost::geometry::index::adaptors::detail::query_range::begin()
```

Возвращает результат m_result.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает m_result.begin()
```

<a id="sym-1653399"></a>

## boost::geometry::index::adaptors::detail::query_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/adaptors.hpp, строка 46 · function

```
iterator boost::geometry::index::adaptors::detail::query_range::end()
```

Возвращает результат m_result.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает m_result.end()
```

<a id="sym-1653400"></a>

## boost::geometry::index::adaptors::detail::query_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/adaptors.hpp, строка 47 · function

```
const_iterator boost::geometry::index::adaptors::detail::query_range::begin() const
```

Возвращает результат m_result.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает m_result.begin()
```

<a id="sym-1653401"></a>

## boost::geometry::index::adaptors::detail::query_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/adaptors.hpp, строка 48 · function

```
const_iterator boost::geometry::index::adaptors::detail::query_range::end() const
```

Возвращает результат m_result.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает m_result.end()
```

<a id="sym-1653402"></a>

## boost::geometry::index::detail::rtree::iterators::end_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 33 · function

```
reference boost::geometry::index::detail::rtree::iterators::end_iterator::operator *() const
```

AST · строки 33–38

```
35 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not dereferencable")
36 Объявляет — pointer p(0);
37 Возвращает *p
```

<a id="sym-1653403"></a>

## boost::geometry::index::detail::rtree::iterators::end_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 40 · function

```
const value_type * boost::geometry::index::detail::rtree::iterators::end_iterator::operator ->() const
```

AST · строки 40–45

```
42 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not dereferencable")
43 Объявляет — const value_type * p = 0;
44 Возвращает p
```

<a id="sym-1653404"></a>

## boost::geometry::index::detail::rtree::iterators::end_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 47 · function

```
end_iterator & boost::geometry::index::detail::rtree::iterators::end_iterator::operator ++()
```

Границы Ctags · строки 47–51

```
49 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not incrementable")
50 Возвращает *this
```

<a id="sym-1653405"></a>

## boost::geometry::index::detail::rtree::iterators::end_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 53 · function

```
end_iterator boost::geometry::index::detail::rtree::iterators::end_iterator::operator ++(int)
```

AST · строки 53–57

```
55 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not incrementable")
56 Возвращает *this
```

<a id="sym-1653406"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 59 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(end_iterator const &,end_iterator const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-1653407"></a>

## boost::geometry::index::detail::rtree::iterators::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 78 · function

```
boost::geometry::index::detail::rtree::iterators::iterator::iterator()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1653408"></a>

## boost::geometry::index::detail::rtree::iterators::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 81 · function

```
boost::geometry::index::detail::rtree::iterators::iterator::iterator(node_pointer root)
```

Передаёт управление m_visitor.initialize с аргументами root. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает m_visitor.initialize(root)
```

<a id="sym-1653409"></a>

## boost::geometry::index::detail::rtree::iterators::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 86 · function

```
reference boost::geometry::index::detail::rtree::iterators::iterator::operator *() const
```

Возвращает результат m_visitor.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает m_visitor.dereference()
```

<a id="sym-1653410"></a>

## boost::geometry::index::detail::rtree::iterators::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 91 · function

```
const value_type * boost::geometry::index::detail::rtree::iterators::iterator::operator ->() const
```

AST · строки 91–94

```
93 Возвращает boost::addressof(m_visitor.dereference())
```

<a id="sym-1653411"></a>

## boost::geometry::index::detail::rtree::iterators::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 96 · function

```
iterator & boost::geometry::index::detail::rtree::iterators::iterator::operator ++()
```

Границы Ctags · строки 96–100

```
98 Вызывает m_visitor.increment()
99 Возвращает *this
```

<a id="sym-1653412"></a>

## boost::geometry::index::detail::rtree::iterators::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 102 · function

```
iterator boost::geometry::index::detail::rtree::iterators::iterator::operator ++(int)
```

AST с фрагментами · строки 102–107

```
104 Объявляет — iterator temp = *this;
105 Вызывает this->operator++()
106 Возвращает temp
```

<a id="sym-1653413"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 109 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(iterator const & l,iterator const & r)
```

Результат определяет оператор == для левого операнда l.m_visitor и правого операнда r.m_visitor.

AST · строки 109–112

```
111 Возвращает l.m_visitor == r.m_visitor
```

<a id="sym-1653414"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 114 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(iterator const & l,end_iterator<Value,Allocators> const &)
```

Возвращает результат l.m_visitor.is_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает l.m_visitor.is_end()
```

<a id="sym-1653415"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/iterators.hpp, строка 119 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(end_iterator<Value,Allocators> const &,iterator const & r)
```

Возвращает результат r.m_visitor.is_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает r.m_visitor.is_end()
```

<a id="sym-1653416"></a>

## boost::geometry::index::detail::rtree::split::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/kmeans/split.hpp, строка 89 · function

```
void boost::geometry::index::detail::rtree::split::apply(nodes_container_type & additional_nodes,Node & n,box_type & n_box,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST · строки 89–97

```
95 Пустое тело функции.
```

<a id="sym-1653417"></a>

## boost::geometry::index::detail::rtree::linear::difference_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 40 · function

```
R boost::geometry::index::detail::rtree::linear::difference_dispatch(T const & from,T const & to,std::false_type)
```

AST · строки 40–43

```
42 Возвращает to - from
```

<a id="sym-1653418"></a>

## boost::geometry::index::detail::rtree::linear::difference_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 46 · function

```
R boost::geometry::index::detail::rtree::linear::difference_dispatch(T const & from,T const & to,std::true_type)
```

AST · строки 46–49

```
48 Возвращает from <= to ? R(to - from) : -R(from - to)
```

<a id="sym-1653419"></a>

## boost::geometry::index::detail::rtree::linear::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 52 · function

```
R boost::geometry::index::detail::rtree::linear::difference(T const & from,T const & to)
```

AST · строки 52–59

```
54 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((! std::is_unsigned<R>::value), "Result can not be an unsigned type.", R)
58 Возвращает difference_dispatch<R>(from, to, std::is_unsigned<T>())
```

<a id="sym-1653420"></a>

## boost::geometry::index::detail::rtree::linear::find_greatest_normalized_separation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 106 · function

```
void boost::geometry::index::detail::rtree::linear::find_greatest_normalized_separation::apply(Elements const & elements,Parameters const & parameters,Translator const & translator,separation_type & separation,size_t & seed1,size_t & seed2)
```

AST · строки 106–183

```
113 Объявляет — const size_t elements_count = parameters.get_max_elements() + 1;
114 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements.size() == elements_count, "unexpected number of elements")
115 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(2 <= elements_count, "unexpected number of elements")
117 Объявляет — auto const& strategy = index::detail::get_strategy(parameters);
120 Объявляет — indexable_type const& indexable_0 = rtree::element_indexable(elements[0], translator);
121 Объявляет — bounded_view_type const bounded_indexable_0(indexable_0, strategy);
122 Объявляет — coordinate_type lowest_low = geometry::get<min_corner, DimensionIndex>(bounded_indexable_0);
123 Объявляет — coordinate_type highest_high = geometry::get<max_corner, DimensionIndex>(bounded_indexable_0);
126 Объявляет — coordinate_type lowest_high = highest_high;
127 Объявляет — size_t lowest_high_index = 0;
128 Цикл — for (size_t i = 1 ; i < elements_count ; ++i)
130   Объявляет — indexable_type const& indexable_i = rtree::element_indexable(elements[i], translator);
131   Объявляет — bounded_view_type const bounded_indexable(indexable_i, strategy);
132   Объявляет — coordinate_type min_coord = geometry::get<min_corner, DimensionIndex>(bounded_indexable);
133   Объявляет — coordinate_type max_coord = geometry::get<max_corner, DimensionIndex>(bounded_indexable);
135   Если (max_coord < lowest_high)
137     Записывает в lowest_high значение max_coord
138     Записывает в lowest_high_index значение i
141   Если (min_coord < lowest_low)
143     Записывает в lowest_low значение min_coord
146   Если (highest_high < max_coord)
148     Записывает в highest_high значение max_coord
153 Объявляет — size_t highest_low_index = lowest_high_index == 0 ? 1 : 0;
154 Объявляет — indexable_type const& indexable_hl = rtree::element_indexable(elements[highest_low_index], translator);
155 Объявляет — bounded_view_type const bounded_indexable_hl(indexable_hl, strategy);
156 Объявляет — coordinate_type highest_low = geometry::get<min_corner, DimensionIndex>(bounded_indexable_hl);
157 Цикл — for (size_t i = highest_low_index ; i < elements_count ; ++i)
159   Объявляет — indexable_type const& indexable = rtree::element_indexable(elements[i], translator);
160   Объявляет — bounded_view_type const bounded_indexable(indexable, strategy);
161   Объявляет — coordinate_type min_coord = geometry::get<min_corner, DimensionIndex>(bounded_indexable);
162   Если (highest_low < min_coord && i != lowest_high_index)
164     Записывает в highest_low значение min_coord
165     Записывает в highest_low_index значение i
169 Объявляет — coordinate_type const width = highest_high - lowest_low;
172 Записывает в separation значение difference<separation_type>(lowest_high, highest_low)
174 Если (std::numeric_limits<coordinate_type>::epsilon() < width)
176   Обновляет separation операцией /= с width
179 Записывает в seed1 значение highest_low_index
180 Записывает в seed2 значение lowest_high_index
182 Вызывает ::boost::ignore_unused(parameters)
```

<a id="sym-1653421"></a>

## boost::geometry::index::detail::rtree::linear::find_greatest_normalized_separation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 197 · function

```
void boost::geometry::index::detail::rtree::linear::find_greatest_normalized_separation::apply(Elements const & elements,Parameters const & parameters,Translator const & translator,separation_type & separation,size_t & seed1,size_t & seed2)
```

AST · строки 197–238

```
204 Объявляет — const size_t elements_count = parameters.get_max_elements() + 1;
205 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements.size() == elements_count, "unexpected number of elements")
206 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(2 <= elements_count, "unexpected number of elements")
209 Объявляет — coordinate_type lowest = geometry::get<DimensionIndex>(rtree::element_indexable(elements[0], translator));
210 Объявляет — coordinate_type highest = geometry::get<DimensionIndex>(rtree::element_indexable(elements[0], translator));
211 Объявляет — size_t lowest_index = 0;
212 Объявляет — size_t highest_index = 0;
213 Цикл — for ( size_t i = 1 ; i < elements_count ; ++i )
215   Объявляет — coordinate_type coord = geometry::get<DimensionIndex>(rtree::element_indexable(elements[i], translator));
217   Если ( coord < lowest )
219     Записывает в lowest значение coord
220     Записывает в lowest_index значение i
223   Если ( highest < coord )
225     Записывает в highest значение coord
226     Записывает в highest_index значение i
230 Записывает в separation значение highest - lowest
231 Записывает в seed1 значение lowest_index
232 Записывает в seed2 значение highest_index
234 Если ( lowest_index == highest_index )
235   Записывает в seed2 значение (lowest_index + 1) % elements_count
237 Вызывает ::boost::ignore_unused(parameters)
```

<a id="sym-1653422"></a>

## boost::geometry::index::detail::rtree::linear::pick_seeds_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 257 · function

```
void boost::geometry::index::detail::rtree::linear::pick_seeds_impl::apply(Elements const & elements,Parameters const & parameters,Translator const & tr,separation_type & separation,size_t & seed1,size_t & seed2)
```

AST · строки 257–277

```
264 Вызывает pick_seeds_impl<Elements, Parameters, Translator, Dimension - 1>::apply(elements, parameters, tr, separation, seed1, seed2)
266 Объявляет — separation_type current_separation;
267 Объявляет — size_t s1, s2;
268 Вызывает find_norm_sep::apply(elements, parameters, tr, current_separation, s1, s2)
271 Если ( separation < current_separation )
273   Записывает в separation значение current_separation
274   Записывает в seed1 значение s1
275   Записывает в seed2 значение s2
```

<a id="sym-1653423"></a>

## boost::geometry::index::detail::rtree::linear::pick_seeds_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 295 · function

```
void boost::geometry::index::detail::rtree::linear::pick_seeds_impl::apply(Elements const & elements,Parameters const & parameters,Translator const & tr,separation_type & separation,size_t & seed1,size_t & seed2)
```

Передаёт управление find_norm_sep::apply с аргументами elements, parameters, tr, separation, seed1, seed2. Сам вызов записан как отдельная инструкция.

AST · строки 295–303

```
302 Вызывает find_norm_sep::apply(elements, parameters, tr, separation, seed1, seed2)
```

<a id="sym-1653424"></a>

## boost::geometry::index::detail::rtree::linear::pick_seeds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 309 · function

```
void boost::geometry::index::detail::rtree::linear::pick_seeds(Elements const & elements,Parameters const & parameters,Translator const & tr,size_t & seed1,size_t & seed2)
```

AST · строки 309–327

```
315 Операция — typedef typename Elements::value_type element_type;
316 Операция — typedef typename rtree::element_indexable_type<element_type, Translator>::type indexable_type;
318 Операция — typedef pick_seeds_impl < Elements, Parameters, Translator, geometry::dimension<indexable_type>::value > impl;
323 Операция — typedef typename impl::separation_type separation_type;
325 Объявляет — separation_type separation = 0;
326 Вызывает impl::apply(elements, parameters, tr, separation, seed1, seed2)
```

<a id="sym-1653425"></a>

## boost::geometry::index::detail::rtree::redistribute_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/linear/redistribute_elements.hpp, строка 346 · function

```
void boost::geometry::index::detail::rtree::redistribute_elements::apply(Node & n,Node & second_node,box_type & box1,box_type & box2,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST с фрагментами · строки 346–472

```
354 Операция — typedef typename rtree::elements_type<Node>::type elements_type;
355 Операция — typedef typename elements_type::value_type element_type;
356 Операция — typedef typename rtree::element_indexable_type<element_type, translator_type>::type indexable_type;
357 Операция — typedef typename index::detail::default_content_result<box_type>::type content_type;
359 Объявляет — typename index::detail::strategy_type<parameters_type>::type const& strategy = index::detail::get_strategy(parameters);
362 Объявляет — elements_type & elements1 = rtree::elements(n);
363 Объявляет — elements_type & elements2 = rtree::elements(second_node);
364 Объявляет — const size_t elements1_count = parameters.get_max_elements() + 1;
366 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements1.size() == elements1_count, "unexpected number of elements")
370 Операция — typedef typename rtree::container_from_elements_type<elements_type, element_type>::type container_type;
372 Объявляет — container_type elements_copy(elements1.begin(), elements1.end());
375 Объявляет — size_t seed1 = 0;
376 Объявляет — size_t seed2 = 0;
377 Вызывает linear::pick_seeds(elements_copy, parameters, translator, seed1, seed2)
380 Вызывает elements1.clear()
381 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements2.empty(), "unexpected container state")
383 Операция — BOOST_TRY { // add seeds elements1.push_back(elements_copy[seed1])
387 Вызывает elements2.push_back(elements_copy[seed2])
390 Вызывает detail::bounds(rtree::element_indexable(elements_copy[seed1], translator), box1, strategy)
392 Вызывает detail::bounds(rtree::element_indexable(elements_copy[seed2], translator), box2, strategy)
396 Объявляет — content_type content1 = index::detail::content(box1);
397 Объявляет — content_type content2 = index::detail::content(box2);
399 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(2 <= elements1_count, "unexpected elements number")
400 Объявляет — size_t remaining = elements1_count - 2;
403 Цикл — for ( size_t i = 0 ; i < elements1_count ; ++i )
405   Если (i != seed1 && i != seed2)
407     Объявляет — element_type const& elem = elements_copy[i];
408     Объявляет — indexable_type const& indexable = rtree::element_indexable(elem, translator);
412     Если ( elements1.size() + remaining <= parameters.get_min_elements() )
414       Вызывает elements1.push_back(elem)
415       Вызывает index::detail::expand(box1, indexable, strategy)
416       Записывает в content1 значение index::detail::content(box1)
418     Иначе
418       Если ( elements2.size() + remaining <= parameters.get_min_elements() )
420         Вызывает elements2.push_back(elem)
421         Вызывает index::detail::expand(box2, indexable, strategy)
422         Записывает в content2 значение index::detail::content(box2)
425       Иначе
428         Объявляет — box_type enlarged_box1(box1);
429         Объявляет — box_type enlarged_box2(box2);
430         Вызывает index::detail::expand(enlarged_box1, indexable, strategy)
431         Вызывает index::detail::expand(enlarged_box2, indexable, strategy)
432         Объявляет — content_type enlarged_content1 = index::detail::content(enlarged_box1);
433         Объявляет — content_type enlarged_content2 = index::detail::content(enlarged_box2);
435         Объявляет — content_type content_increase1 = enlarged_content1 - content1;
436         Объявляет — content_type content_increase2 = enlarged_content2 - content2;
439         Если ( content_increase1 < content_increase2 || ( content_increase1 == content_increase2 && ( content1 < content2 || ( content1 == content2 && elements1.size() <= elements2.size() ) ) ) )
444           Вызывает elements1.push_back(elem)
445           Записывает в box1 значение enlarged_box1
446           Записывает в content1 значение enlarged_content1
448         Иначе
450           Вызывает elements2.push_back(elem)
451           Записывает в box2 значение enlarged_box2
452           Записывает в content2 значение enlarged_content2
456     Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < remaining, "unexpected value")
457     Операция — --remaining
```

<a id="sym-1653426"></a>

## boost::geometry::index::detail::rtree::elements_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 56 · function

```
Box boost::geometry::index::detail::rtree::elements_box(FwdIter first,FwdIter last,Translator const & tr,Strategy const & strategy)
```

AST · строки 56–78

```
59 Объявляет — Box result;
63 Вызывает geometry::assign_inverse(result)
68 Если ( first == last )
69   Возвращает result
71 Вызывает detail::bounds(element_indexable(*first, tr), result, strategy)
72 Операция — ++first
74 Цикл — for ( ; first != last ; ++first )
75   Вызывает detail::expand(result, element_indexable(*first, tr), strategy)
77 Возвращает result
```

<a id="sym-1653427"></a>

## boost::geometry::index::detail::rtree::values_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 86 · function

```
Box boost::geometry::index::detail::rtree::values_box(FwdIter first,FwdIter last,Translator const & tr,Strategy const & strategy)
```

AST с фрагментами · строки 86–107

```
89 Операция — typedef typename std::iterator_traits<FwdIter>::value_type element_type;
90 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((is_leaf_element<element_type>::value), "This function should be called only for elements of leaf nodes.", element_type)
94 Объявляет — Box result = elements_box<Box>(first, last, tr, strategy);
96 Ветка препроцессора — #ifdef BOOST_GEOMETRY_INDEX_EXPERIMENTAL_ENLARGE_BY_EPSILON
97   Если (! index::detail::is_bounding_geometry < typename indexable_type<Translator>::type >::value)
102     Вызывает geometry::detail::expand_by_epsilon(result)
106 Возвращает result
```

<a id="sym-1653428"></a>

## boost::geometry::index::detail::rtree::destroy_element::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 119 · function

```
void boost::geometry::index::detail::rtree::destroy_element::apply(typename internal_node::elements_type::value_type & element,allocators_type & allocators)
```

AST · строки 119–125

```
122 Вызывает detail::rtree::visitors::destroy<MembersHolder>::apply(element.second, allocators)
124 Записывает в element.second значение 0
```

<a id="sym-1653429"></a>

## boost::geometry::index::detail::rtree::destroy_element::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 127 · function

```
void boost::geometry::index::detail::rtree::destroy_element::apply(typename leaf::elements_type::value_type &,allocators_type &)
```

AST · строки 127–129

```
129 Пустое тело функции.
```

<a id="sym-1653430"></a>

## boost::geometry::index::detail::rtree::destroy_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 140 · function

```
void boost::geometry::index::detail::rtree::destroy_elements::apply(Range & elements,allocators_type & allocators)
```

AST · строки 140–143

```
142 Вызывает apply(boost::begin(elements), boost::end(elements), allocators)
```

<a id="sym-1653431"></a>

## boost::geometry::index::detail::rtree::destroy_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 146 · function

```
void boost::geometry::index::detail::rtree::destroy_elements::apply(It first,It last,allocators_type & allocators)
```

AST · строки 146–154

```
148 Операция — typedef std::is_same < value_type, typename std::iterator_traits<It>::value_type > is_range_of_values;
153 Вызывает apply_dispatch(first, last, allocators, is_range_of_values())
```

<a id="sym-1653432"></a>

## boost::geometry::index::detail::rtree::destroy_elements::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 158 · function

```
void boost::geometry::index::detail::rtree::destroy_elements::apply_dispatch(It first,It last,allocators_type & allocators,std::false_type)
```

AST · строки 158–167

```
161 Цикл — for ( ; first != last ; ++first )
163   Вызывает detail::rtree::visitors::destroy<MembersHolder>::apply(first->second, allocators)
165   Записывает в first->second значение 0
```

<a id="sym-1653433"></a>

## boost::geometry::index::detail::rtree::destroy_elements::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 170 · function

```
void boost::geometry::index::detail::rtree::destroy_elements::apply_dispatch(It,It,allocators_type &,std::true_type)
```

AST · строки 170–172

```
172 Пустое тело функции.
```

<a id="sym-1653434"></a>

## boost::geometry::index::detail::rtree::move_from_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node.hpp, строка 215 · function

```
void boost::geometry::index::detail::rtree::move_from_back(Container & container,Iterator it)
```

AST · строки 215–224

```
217 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(!container.empty(), "cannot copy from empty container")
218 Объявляет — Iterator back_it = container.end();
219 Операция — --back_it
220 Если ( it != back_it )
222   Записывает в *it значение std::move(*back_it)
```

<a id="sym-1653435"></a>

## boost::geometry::index::detail::rtree::element_indexable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node_elements.hpp, строка 63 · function

```
result_type<Translator>::type boost::geometry::index::detail::rtree::element_indexable(Element const & el,Translator const & tr)
```

Возвращает результат tr с аргументами el. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает tr(el)
```

<a id="sym-1653436"></a>

## boost::geometry::index::detail::rtree::element_indexable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node_elements.hpp, строка 70 · function

```
First const & boost::geometry::index::detail::rtree::element_indexable(rtree::ptr_pair<First,Pointer> const & el,Translator const &)
```

AST · строки 70–73

```
72 Возвращает el.first
```

<a id="sym-1653437"></a>

## boost::geometry::index::detail::rtree::elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node_elements.hpp, строка 85 · function

```
elements_type<Node>::type & boost::geometry::index::detail::rtree::elements(Node & n)
```

AST · строки 85–88

```
87 Возвращает n.elements
```

<a id="sym-1653438"></a>

## boost::geometry::index::detail::rtree::elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/node_elements.hpp, строка 92 · function

```
elements_type<Node>::type const & boost::geometry::index::detail::rtree::elements(Node const & n)
```

AST · строки 92–95

```
94 Возвращает n.elements
```

<a id="sym-1653439"></a>

## boost::geometry::index::detail::rtree::ptr_pair::ptr_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/pairs.hpp, строка 24 · function

```
boost::geometry::index::detail::rtree::ptr_pair::ptr_pair(First const & f,Pointer s)
```

AST · строки 24–24

```
24 Инициализирует — : first(f), second(s)
24 Пустое тело функции.
```

<a id="sym-1653440"></a>

## boost::geometry::index::detail::rtree::make_ptr_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/pairs.hpp, строка 31 · function

```
ptr_pair<First,Pointer> boost::geometry::index::detail::rtree::make_ptr_pair(First const & f,Pointer s)
```

AST · строки 31–34

```
33 Возвращает ptr_pair<First, Pointer>(f, s)
```

<a id="sym-1653441"></a>

## boost::geometry::index::detail::rtree::scoped_deallocator::scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/scoped_deallocator.hpp, строка 29 · prototype

```
boost::geometry::index::detail::rtree::scoped_deallocator::scoped_deallocator(scoped_deallocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653442"></a>

## boost::geometry::index::detail::rtree::scoped_deallocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/scoped_deallocator.hpp, строка 30 · prototype

```
scoped_deallocator & boost::geometry::index::detail::rtree::scoped_deallocator::operator =(scoped_deallocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653443"></a>

## boost::geometry::index::detail::rtree::scoped_deallocator::scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/scoped_deallocator.hpp, строка 34 · function

```
boost::geometry::index::detail::rtree::scoped_deallocator::scoped_deallocator(pointer p,Alloc & a)
```

AST · строки 34–36

```
35 Инициализирует — : m_ptr(p), m_alloc(a)
36 Пустое тело функции.
```

<a id="sym-1653444"></a>

## boost::geometry::index::detail::rtree::scoped_deallocator::~scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/scoped_deallocator.hpp, строка 37 · function

```
boost::geometry::index::detail::rtree::scoped_deallocator::~scoped_deallocator()
```

AST · строки 37–43

```
39 Если ( m_ptr )
41   Вызывает alloc_traits::deallocate(m_alloc, m_ptr, 1)
```

<a id="sym-1653445"></a>

## boost::geometry::index::detail::rtree::scoped_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/scoped_deallocator.hpp, строка 44 · function

```
void boost::geometry::index::detail::rtree::scoped_deallocator::release()
```

Выполняет присваивание m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в m_ptr значение 0
```

<a id="sym-1653446"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::subtree_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 32 · prototype

```
boost::geometry::index::detail::rtree::subtree_destroyer::subtree_destroyer(subtree_destroyer const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653447"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 33 · prototype

```
subtree_destroyer & boost::geometry::index::detail::rtree::subtree_destroyer::operator =(subtree_destroyer const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653448"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::subtree_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 36 · function

```
boost::geometry::index::detail::rtree::subtree_destroyer::subtree_destroyer(pointer ptr,allocators_type & allocators)
```

AST · строки 36–39

```
37 Инициализирует — : m_ptr(ptr) , m_allocators(allocators)
39 Пустое тело функции.
```

<a id="sym-1653449"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::~subtree_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 41 · function

```
boost::geometry::index::detail::rtree::subtree_destroyer::~subtree_destroyer()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает reset()
```

<a id="sym-1653450"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 46 · function

```
void boost::geometry::index::detail::rtree::subtree_destroyer::reset(pointer ptr=0)
```

AST · строки 46–53

```
48 Если ( m_ptr && m_ptr != ptr )
50   Вызывает detail::rtree::visitors::destroy<MembersHolder>::apply(m_ptr, m_allocators)
52 Записывает в m_ptr значение ptr
```

<a id="sym-1653451"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 55 · function

```
void boost::geometry::index::detail::rtree::subtree_destroyer::release()
```

Выполняет присваивание m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в m_ptr значение 0
```

<a id="sym-1653452"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 60 · function

```
pointer boost::geometry::index::detail::rtree::subtree_destroyer::get() const
```

AST · строки 60–63

```
62 Возвращает m_ptr
```

<a id="sym-1653453"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 65 · function

```
node & boost::geometry::index::detail::rtree::subtree_destroyer::operator *() const
```

Границы Ctags · строки 65–68

```
67 Возвращает *m_ptr
```

<a id="sym-1653454"></a>

## boost::geometry::index::detail::rtree::subtree_destroyer::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/subtree_destroyer.hpp, строка 70 · function

```
pointer boost::geometry::index::detail::rtree::subtree_destroyer::operator ->() const
```

AST · строки 70–73

```
72 Возвращает m_ptr
```

<a id="sym-1653455"></a>

## boost::geometry::index::detail::rtree::variant_internal_node::variant_internal_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 50 · function

```
boost::geometry::index::detail::rtree::variant_internal_node::variant_internal_node(Al const & al)
```

AST · строки 50–52

```
51 Инициализирует — : elements(allocator_type(al))
52 Пустое тело функции.
```

<a id="sym-1653456"></a>

## boost::geometry::index::detail::rtree::variant_leaf::variant_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 68 · function

```
boost::geometry::index::detail::rtree::variant_leaf::variant_leaf(Al const & al)
```

AST · строки 68–70

```
69 Инициализирует — : elements(allocator_type(al))
70 Пустое тело функции.
```

<a id="sym-1653457"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 162 · function

```
boost::geometry::index::detail::rtree::allocators::allocators()
```

AST · строки 162–164

```
163 Инициализирует — : node_allocator_type()
164 Пустое тело функции.
```

<a id="sym-1653458"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 167 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(Alloc const & alloc)
```

AST · строки 167–169

```
168 Инициализирует — : node_allocator_type(alloc)
169 Пустое тело функции.
```

<a id="sym-1653459"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 171 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(allocators && a)
```

AST · строки 171–173

```
172 Инициализирует — : node_allocator_type(std::move(a.node_allocator()))
173 Пустое тело функции.
```

<a id="sym-1653460"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 175 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators && a)
```

Границы Ctags · строки 175–179

```
177 Записывает в node_allocator() значение std::move(a.node_allocator())
178 Возвращает *this
```

<a id="sym-1653461"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 181 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators const & a)
```

Границы Ctags · строки 181–185

```
183 Записывает в node_allocator() значение a.node_allocator()
184 Возвращает *this
```

<a id="sym-1653462"></a>

## boost::geometry::index::detail::rtree::allocators::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 187 · function

```
void boost::geometry::index::detail::rtree::allocators::swap(allocators & a)
```

AST · строки 187–190

```
189 Вызывает boost::core::invoke_swap(node_allocator(), a.node_allocator())
```

<a id="sym-1653463"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 192 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(allocators const & a) const
```

AST · строки 192–192

```
192 Возвращает node_allocator() == a.node_allocator()
```

<a id="sym-1653464"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 194 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(Alloc const & a) const
```

AST · строки 194–194

```
194 Возвращает node_allocator() == node_allocator_type(a)
```

<a id="sym-1653465"></a>

## boost::geometry::index::detail::rtree::allocators::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 196 · function

```
Allocator boost::geometry::index::detail::rtree::allocators::allocator() const
```

AST · строки 196–196

```
196 Возвращает Allocator(node_allocator())
```

<a id="sym-1653466"></a>

## boost::geometry::index::detail::rtree::allocators::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 198 · function

```
node_allocator_type & boost::geometry::index::detail::rtree::allocators::node_allocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 198–198

```
198 Возвращает *this
```

<a id="sym-1653467"></a>

## boost::geometry::index::detail::rtree::allocators::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 199 · function

```
node_allocator_type const & boost::geometry::index::detail::rtree::allocators::node_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 199–199

```
199 Возвращает *this
```

<a id="sym-1653468"></a>

## boost::geometry::index::detail::rtree::create_variant_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 208 · function

```
VariantPtr boost::geometry::index::detail::rtree::create_variant_node::apply(AllocNode & alloc_node)
```

AST · строки 208–224

```
210 Операция — typedef boost::container::allocator_traits<AllocNode> Al;
211 Операция — typedef typename Al::pointer P;
213 Объявляет — P p = Al::allocate(alloc_node, 1);
215 Если ( 0 == p )
216   Вызывает throw_runtime_error("boost::geometry::index::rtree node creation failed")
218 Объявляет — scoped_deallocator<AllocNode> deallocator(p, alloc_node);
220 Вызывает Al::construct(alloc_node, boost::to_address(p), Node(alloc_node))
222 Вызывает deallocator.release()
223 Возвращает p
```

<a id="sym-1653469"></a>

## boost::geometry::index::detail::rtree::destroy_variant_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 233 · function

```
void boost::geometry::index::detail::rtree::destroy_variant_node::apply(AllocNode & alloc_node,VariantPtr n)
```

AST · строки 233–239

```
235 Операция — typedef boost::container::allocator_traits<AllocNode> Al;
237 Вызывает Al::destroy(alloc_node, boost::addressof(*n))
238 Вызывает Al::deallocate(alloc_node, n, 1)
```

<a id="sym-1653470"></a>

## boost::geometry::index::detail::rtree::create_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 251 · function

```
Allocators::node_pointer boost::geometry::index::detail::rtree::create_node::apply(Allocators & allocators)
```

AST · строки 251–257

```
253 Возвращает create_variant_node< typename Allocators::node_pointer, variant_internal_node<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.node_allocator())
```

<a id="sym-1653471"></a>

## boost::geometry::index::detail::rtree::create_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 267 · function

```
Allocators::node_pointer boost::geometry::index::detail::rtree::create_node::apply(Allocators & allocators)
```

AST · строки 267–273

```
269 Возвращает create_variant_node< typename Allocators::node_pointer, variant_leaf<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.node_allocator())
```

<a id="sym-1653472"></a>

## boost::geometry::index::detail::rtree::destroy_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 284 · function

```
void boost::geometry::index::detail::rtree::destroy_node::apply(Allocators & allocators,typename Allocators::node_pointer n)
```

AST · строки 284–289

```
286 Вызывает destroy_variant_node< variant_internal_node<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.node_allocator(), n)
```

<a id="sym-1653473"></a>

## boost::geometry::index::detail::rtree::destroy_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_dynamic.hpp, строка 298 · function

```
void boost::geometry::index::detail::rtree::destroy_node::apply(Allocators & allocators,typename Allocators::node_pointer n)
```

AST · строки 298–303

```
300 Вызывает destroy_variant_node< variant_leaf<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.node_allocator(), n)
```

<a id="sym-1653474"></a>

## boost::geometry::index::detail::rtree::variant_internal_node::variant_internal_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 42 · function

```
boost::geometry::index::detail::rtree::variant_internal_node::variant_internal_node(Alloc const &)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1653475"></a>

## boost::geometry::index::detail::rtree::variant_leaf::variant_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 56 · function

```
boost::geometry::index::detail::rtree::variant_leaf::variant_leaf(Alloc const &)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1653476"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 128 · function

```
boost::geometry::index::detail::rtree::allocators::allocators()
```

AST · строки 128–130

```
129 Инициализирует — : node_allocator_type()
130 Пустое тело функции.
```

<a id="sym-1653477"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 133 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(Alloc const & alloc)
```

AST · строки 133–135

```
134 Инициализирует — : node_allocator_type(alloc)
135 Пустое тело функции.
```

<a id="sym-1653478"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 137 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(allocators && a)
```

AST · строки 137–139

```
138 Инициализирует — : node_allocator_type(std::move(a.node_allocator()))
139 Пустое тело функции.
```

<a id="sym-1653479"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 141 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators && a)
```

Границы Ctags · строки 141–145

```
143 Записывает в node_allocator() значение std::move(a.node_allocator())
144 Возвращает *this
```

<a id="sym-1653480"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 147 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators const & a)
```

Границы Ctags · строки 147–151

```
149 Записывает в node_allocator() значение a.node_allocator()
150 Возвращает *this
```

<a id="sym-1653481"></a>

## boost::geometry::index::detail::rtree::allocators::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 153 · function

```
void boost::geometry::index::detail::rtree::allocators::swap(allocators & a)
```

AST · строки 153–156

```
155 Вызывает boost::core::invoke_swap(node_allocator(), a.node_allocator())
```

<a id="sym-1653482"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 158 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(allocators const & a) const
```

AST · строки 158–158

```
158 Возвращает node_allocator() == a.node_allocator()
```

<a id="sym-1653483"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 160 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(Alloc const & a) const
```

AST · строки 160–160

```
160 Возвращает node_allocator() == node_allocator_type(a)
```

<a id="sym-1653484"></a>

## boost::geometry::index::detail::rtree::allocators::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 162 · function

```
Allocator boost::geometry::index::detail::rtree::allocators::allocator() const
```

AST · строки 162–162

```
162 Возвращает Allocator(node_allocator())
```

<a id="sym-1653485"></a>

## boost::geometry::index::detail::rtree::allocators::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 164 · function

```
node_allocator_type & boost::geometry::index::detail::rtree::allocators::node_allocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 164–164

```
164 Возвращает *this
```

<a id="sym-1653486"></a>

## boost::geometry::index::detail::rtree::allocators::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_static.hpp, строка 165 · function

```
node_allocator_type const & boost::geometry::index::detail::rtree::allocators::node_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 165–165

```
165 Возвращает *this
```

<a id="sym-1653487"></a>

## boost::geometry::index::detail::rtree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_visitor.hpp, строка 33 · function

```
V & boost::geometry::index::detail::rtree::get(boost::variant<variant_leaf<Value,Parameters,Box,Allocators,Tag>,variant_internal_node<Value,Parameters,Box,Allocators,Tag>> & v)
```

Границы Ctags · строки 33–40

```
39 Возвращает boost::get<V>(v)
```

<a id="sym-1653488"></a>

## boost::geometry::index::detail::rtree::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_visitor.hpp, строка 45 · function

```
void boost::geometry::index::detail::rtree::apply_visitor(Visitor & v,boost::variant<variant_leaf<Value,Parameters,Box,Allocators,Tag>,variant_internal_node<Value,Parameters,Box,Allocators,Tag>> & n)
```

Передаёт управление boost::apply_visitor с аргументами v, n. Сам вызов записан как отдельная инструкция.

AST · строки 45–52

```
51 Вызывает boost::apply_visitor(v, n)
```

<a id="sym-1653489"></a>

## boost::geometry::index::detail::rtree::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/variant_visitor.hpp, строка 55 · function

```
void boost::geometry::index::detail::rtree::apply_visitor(Visitor & v,boost::variant<variant_leaf<Value,Parameters,Box,Allocators,Tag>,variant_internal_node<Value,Parameters,Box,Allocators,Tag>> const & n)
```

Передаёт управление boost::apply_visitor с аргументами v, n. Сам вызов записан как отдельная инструкция.

AST · строки 55–62

```
61 Вызывает boost::apply_visitor(v, n)
```

<a id="sym-1653490"></a>

## boost::geometry::index::detail::rtree::weak_internal_node::weak_internal_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 52 · function

```
boost::geometry::index::detail::rtree::weak_internal_node::weak_internal_node(Al const & al)
```

AST · строки 52–54

```
53 Инициализирует — : elements(allocator_type(al))
54 Пустое тело функции.
```

<a id="sym-1653491"></a>

## boost::geometry::index::detail::rtree::weak_leaf::weak_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 71 · function

```
boost::geometry::index::detail::rtree::weak_leaf::weak_leaf(Al const & al)
```

AST · строки 71–73

```
72 Инициализирует — : elements(allocator_type(al))
73 Пустое тело функции.
```

<a id="sym-1653492"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 199 · function

```
boost::geometry::index::detail::rtree::allocators::allocators()
```

AST · строки 199–202

```
200 Инициализирует — : internal_node_allocator_type() , leaf_allocator_type()
202 Пустое тело функции.
```

<a id="sym-1653493"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 205 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(Alloc const & alloc)
```

AST · строки 205–208

```
206 Инициализирует — : internal_node_allocator_type(alloc) , leaf_allocator_type(alloc)
208 Пустое тело функции.
```

<a id="sym-1653494"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 210 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(allocators && a)
```

AST · строки 210–213

```
211 Инициализирует — : internal_node_allocator_type(std::move(a.internal_node_allocator())) , leaf_allocator_type(std::move(a.leaf_allocator()))
213 Пустое тело функции.
```

<a id="sym-1653495"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 215 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators && a)
```

Границы Ctags · строки 215–220

```
217 Записывает в internal_node_allocator() значение std::move(a.internal_node_allocator())
218 Записывает в leaf_allocator() значение std::move(a.leaf_allocator())
219 Возвращает *this
```

<a id="sym-1653496"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 222 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators const & a)
```

Границы Ctags · строки 222–227

```
224 Записывает в internal_node_allocator() значение a.internal_node_allocator()
225 Записывает в leaf_allocator() значение a.leaf_allocator()
226 Возвращает *this
```

<a id="sym-1653497"></a>

## boost::geometry::index::detail::rtree::allocators::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 229 · function

```
void boost::geometry::index::detail::rtree::allocators::swap(allocators & a)
```

AST · строки 229–233

```
231 Вызывает boost::core::invoke_swap(internal_node_allocator(), a.internal_node_allocator())
232 Вызывает boost::core::invoke_swap(leaf_allocator(), a.leaf_allocator())
```

<a id="sym-1653498"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 235 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(allocators const & a) const
```

AST · строки 235–235

```
235 Возвращает leaf_allocator() == a.leaf_allocator()
```

<a id="sym-1653499"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 237 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(Alloc const & a) const
```

AST · строки 237–237

```
237 Возвращает leaf_allocator() == leaf_allocator_type(a)
```

<a id="sym-1653500"></a>

## boost::geometry::index::detail::rtree::allocators::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 239 · function

```
Allocator boost::geometry::index::detail::rtree::allocators::allocator() const
```

AST · строки 239–239

```
239 Возвращает Allocator(leaf_allocator())
```

<a id="sym-1653501"></a>

## boost::geometry::index::detail::rtree::allocators::internal_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 241 · function

```
internal_node_allocator_type & boost::geometry::index::detail::rtree::allocators::internal_node_allocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 241–241

```
241 Возвращает *this
```

<a id="sym-1653502"></a>

## boost::geometry::index::detail::rtree::allocators::internal_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 242 · function

```
internal_node_allocator_type const & boost::geometry::index::detail::rtree::allocators::internal_node_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 242–242

```
242 Возвращает *this
```

<a id="sym-1653503"></a>

## boost::geometry::index::detail::rtree::allocators::leaf_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 243 · function

```
leaf_allocator_type & boost::geometry::index::detail::rtree::allocators::leaf_allocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 243–243

```
243 Возвращает *this
```

<a id="sym-1653504"></a>

## boost::geometry::index::detail::rtree::allocators::leaf_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 244 · function

```
leaf_allocator_type const & boost::geometry::index::detail::rtree::allocators::leaf_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 244–244

```
244 Возвращает *this
```

<a id="sym-1653505"></a>

## boost::geometry::index::detail::rtree::create_weak_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 253 · function

```
BaseNodePtr boost::geometry::index::detail::rtree::create_weak_node::apply(AllocNode & alloc_node)
```

AST · строки 253–269

```
255 Операция — typedef boost::container::allocator_traits<AllocNode> Al;
256 Операция — typedef typename Al::pointer P;
258 Объявляет — P p = Al::allocate(alloc_node, 1);
260 Если ( 0 == p )
261   Вызывает throw_runtime_error("boost::geometry::index::rtree node creation failed")
263 Объявляет — scoped_deallocator<AllocNode> deallocator(p, alloc_node);
265 Вызывает Al::construct(alloc_node, boost::to_address(p), alloc_node)
267 Вызывает deallocator.release()
268 Возвращает p
```

<a id="sym-1653506"></a>

## boost::geometry::index::detail::rtree::destroy_weak_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 278 · function

```
void boost::geometry::index::detail::rtree::destroy_weak_node::apply(AllocNode & alloc_node,BaseNodePtr n)
```

AST · строки 278–286

```
280 Операция — typedef boost::container::allocator_traits<AllocNode> Al;
281 Операция — typedef typename Al::pointer P;
283 Объявляет — P p(&static_cast<Node&>(rtree::get<Node>(*n)));
284 Вызывает Al::destroy(alloc_node, boost::addressof(*p))
285 Вызывает Al::deallocate(alloc_node, p, 1)
```

<a id="sym-1653507"></a>

## boost::geometry::index::detail::rtree::create_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 298 · function

```
Allocators::node_pointer boost::geometry::index::detail::rtree::create_node::apply(Allocators & allocators)
```

AST · строки 298–304

```
300 Возвращает create_weak_node< typename Allocators::node_pointer, weak_internal_node<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.internal_node_allocator())
```

<a id="sym-1653508"></a>

## boost::geometry::index::detail::rtree::create_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 314 · function

```
Allocators::node_pointer boost::geometry::index::detail::rtree::create_node::apply(Allocators & allocators)
```

AST · строки 314–320

```
316 Возвращает create_weak_node< typename Allocators::node_pointer, weak_leaf<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.leaf_allocator())
```

<a id="sym-1653509"></a>

## boost::geometry::index::detail::rtree::destroy_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 331 · function

```
void boost::geometry::index::detail::rtree::destroy_node::apply(Allocators & allocators,typename Allocators::node_pointer n)
```

AST · строки 331–336

```
333 Вызывает destroy_weak_node< weak_internal_node<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.internal_node_allocator(), n)
```

<a id="sym-1653510"></a>

## boost::geometry::index::detail::rtree::destroy_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_dynamic.hpp, строка 345 · function

```
void boost::geometry::index::detail::rtree::destroy_node::apply(Allocators & allocators,typename Allocators::node_pointer n)
```

AST · строки 345–350

```
347 Вызывает destroy_weak_node< weak_leaf<Value, Parameters, Box, Allocators, Tag> >::apply(allocators.leaf_allocator(), n)
```

<a id="sym-1653511"></a>

## boost::geometry::index::detail::rtree::weak_internal_node::weak_internal_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 39 · function

```
boost::geometry::index::detail::rtree::weak_internal_node::weak_internal_node(Alloc const &)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1653512"></a>

## boost::geometry::index::detail::rtree::weak_leaf::weak_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 54 · function

```
boost::geometry::index::detail::rtree::weak_leaf::weak_leaf(Alloc const &)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1653513"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 130 · function

```
boost::geometry::index::detail::rtree::allocators::allocators()
```

AST · строки 130–133

```
131 Инициализирует — : internal_node_allocator_type() , leaf_allocator_type()
133 Пустое тело функции.
```

<a id="sym-1653514"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 136 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(Alloc const & alloc)
```

AST · строки 136–139

```
137 Инициализирует — : internal_node_allocator_type(alloc) , leaf_allocator_type(alloc)
139 Пустое тело функции.
```

<a id="sym-1653515"></a>

## boost::geometry::index::detail::rtree::allocators::allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 141 · function

```
boost::geometry::index::detail::rtree::allocators::allocators(allocators && a)
```

AST · строки 141–144

```
142 Инициализирует — : internal_node_allocator_type(std::move(a.internal_node_allocator())) , leaf_allocator_type(std::move(a.leaf_allocator()))
144 Пустое тело функции.
```

<a id="sym-1653516"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 146 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators && a)
```

Границы Ctags · строки 146–151

```
148 Записывает в internal_node_allocator() значение std::move(a.internal_node_allocator())
149 Записывает в leaf_allocator() значение std::move(a.leaf_allocator())
150 Возвращает *this
```

<a id="sym-1653517"></a>

## boost::geometry::index::detail::rtree::allocators::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 153 · function

```
allocators & boost::geometry::index::detail::rtree::allocators::operator =(allocators const & a)
```

Границы Ctags · строки 153–158

```
155 Записывает в internal_node_allocator() значение a.internal_node_allocator()
156 Записывает в leaf_allocator() значение a.leaf_allocator()
157 Возвращает *this
```

<a id="sym-1653518"></a>

## boost::geometry::index::detail::rtree::allocators::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 160 · function

```
void boost::geometry::index::detail::rtree::allocators::swap(allocators & a)
```

AST · строки 160–164

```
162 Вызывает boost::core::invoke_swap(internal_node_allocator(), a.internal_node_allocator())
163 Вызывает boost::core::invoke_swap(leaf_allocator(), a.leaf_allocator())
```

<a id="sym-1653519"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 166 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(allocators const & a) const
```

AST · строки 166–166

```
166 Возвращает leaf_allocator() == a.leaf_allocator()
```

<a id="sym-1653520"></a>

## boost::geometry::index::detail::rtree::allocators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 168 · function

```
bool boost::geometry::index::detail::rtree::allocators::operator ==(Alloc const & a) const
```

AST · строки 168–168

```
168 Возвращает leaf_allocator() == leaf_allocator_type(a)
```

<a id="sym-1653521"></a>

## boost::geometry::index::detail::rtree::allocators::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 170 · function

```
Allocator boost::geometry::index::detail::rtree::allocators::allocator() const
```

AST · строки 170–170

```
170 Возвращает Allocator(leaf_allocator())
```

<a id="sym-1653522"></a>

## boost::geometry::index::detail::rtree::allocators::internal_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 172 · function

```
internal_node_allocator_type & boost::geometry::index::detail::rtree::allocators::internal_node_allocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 172–172

```
172 Возвращает *this
```

<a id="sym-1653523"></a>

## boost::geometry::index::detail::rtree::allocators::internal_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 173 · function

```
internal_node_allocator_type const & boost::geometry::index::detail::rtree::allocators::internal_node_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 173–173

```
173 Возвращает *this
```

<a id="sym-1653524"></a>

## boost::geometry::index::detail::rtree::allocators::leaf_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 174 · function

```
leaf_allocator_type & boost::geometry::index::detail::rtree::allocators::leaf_allocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 174–174

```
174 Возвращает *this
```

<a id="sym-1653525"></a>

## boost::geometry::index::detail::rtree::allocators::leaf_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_static.hpp, строка 175 · function

```
leaf_allocator_type const & boost::geometry::index::detail::rtree::allocators::leaf_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 175–175

```
175 Возвращает *this
```

<a id="sym-1653526"></a>

## boost::geometry::index::detail::rtree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_visitor.hpp, строка 44 · function

```
Derived & boost::geometry::index::detail::rtree::get(weak_node<Value,Parameters,Box,Allocators,Tag> & n)
```

Границы Ctags · строки 44–47

```
46 Возвращает static_cast<Derived&>(n)
```

<a id="sym-1653527"></a>

## boost::geometry::index::detail::rtree::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/node/weak_visitor.hpp, строка 52 · function

```
void boost::geometry::index::detail::rtree::apply_visitor(Visitor & v,weak_node<Value,Parameters,Box,Allocators,Tag> & n,bool is_internal_node)
```

AST · строки 52–67

```
56 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n, "null ptr")
57 Если ( is_internal_node )
59   Операция — typedef weak_internal_node<Value, Parameters, Box, Allocators, Tag> internal_node;
60   Вызывает v(get<internal_node>(n))
62 Иначе
64   Операция — typedef weak_leaf<Value, Parameters, Box, Allocators, Tag> leaf;
65   Вызывает v(get<leaf>(n))
```

<a id="sym-1653528"></a>

## boost::geometry::index::detail::rtree::pack_utils::biggest_edge::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 45 · function

```
void boost::geometry::index::detail::rtree::pack_utils::biggest_edge::apply(Box const & box,coordinate_type_t<Box> & length,std::size_t & dim_index)
```

AST · строки 45–55

```
47 Вызывает biggest_edge<Dimension-1>::apply(box, length, dim_index)
48 Объявляет — coordinate_type_t<Box> curr = geometry::get<max_corner, Dimension-1>(box) - geometry::get<min_corner, Dimension-1>(box);
50 Если ( length < curr )
52   Записывает в dim_index значение Dimension - 1
53   Записывает в length значение curr
```

<a id="sym-1653529"></a>

## boost::geometry::index::detail::rtree::pack_utils::biggest_edge::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 62 · function

```
void boost::geometry::index::detail::rtree::pack_utils::biggest_edge::apply(Box const & box,coordinate_type_t<Box> & length,std::size_t & dim_index)
```

AST · строки 62–66

```
64 Записывает в dim_index значение 0
65 Записывает в length значение geometry::get<max_corner, 0>(box) - geometry::get<min_corner, 0>(box)
```

<a id="sym-1653530"></a>

## boost::geometry::index::detail::rtree::pack_utils::point_entries_comparer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 73 · function

```
bool boost::geometry::index::detail::rtree::pack_utils::point_entries_comparer::operator ()(PointEntry const & e1,PointEntry const & e2) const
```

AST · строки 73–76

```
75 Возвращает geometry::get<I>(e1.first) < geometry::get<I>(e2.first)
```

<a id="sym-1653531"></a>

## boost::geometry::index::detail::rtree::pack_utils::nth_element_and_half_boxes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 83 · function

```
void boost::geometry::index::detail::rtree::pack_utils::nth_element_and_half_boxes::apply(EIt first,EIt median,EIt last,Box const & box,Box & left,Box & right,std::size_t dim_index)
```

AST · строки 83–105

```
86 Если (I == dim_index)
88   Вызывает index::detail::nth_element(first, median, last, point_entries_comparer<I>())
90   Вызывает geometry::convert(box, left)
91   Вызывает geometry::convert(box, right)
92   Объявляет — auto const mi = geometry::get<min_corner, I>(box);
93   Объявляет — auto const ma = geometry::get<max_corner, I>(box);
94   Объявляет — auto const center = mi + (ma - mi) / 2;
95   Вызывает geometry::set<max_corner, I>(left, center)
96   Вызывает geometry::set<min_corner, I>(right, center)
98 Иначе
100   Вызывает nth_element_and_half_boxes < I + 1, Dimension >::apply(first, median, last, box, left, right, dim_index)
```

<a id="sym-1653532"></a>

## boost::geometry::index::detail::rtree::pack_utils::nth_element_and_half_boxes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 112 · function

```
void boost::geometry::index::detail::rtree::pack_utils::nth_element_and_half_boxes::apply(EIt,EIt,EIt,Box const &,Box &,Box &,std::size_t)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1653533"></a>

## boost::geometry::index::detail::rtree::pack::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 177 · function

```
node_pointer boost::geometry::index::detail::rtree::pack::apply(InIt first,InIt last,size_type & values_count,size_type & leafs_level,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST · строки 177–186

```
184 Возвращает apply(first, last, values_count, leafs_level, parameters, translator, allocators, boost::container::new_allocator<void>())
```

<a id="sym-1653534"></a>

## boost::geometry::index::detail::rtree::pack::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 189 · function

```
node_pointer boost::geometry::index::detail::rtree::pack::apply(InIt first,InIt last,size_type & values_count,size_type & leafs_level,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,TmpAlloc const & temp_allocator)
```

AST · строки 189–241

```
197 Операция — typedef typename std::iterator_traits<InIt>::difference_type diff_type;
199 Объявляет — diff_type diff = std::distance(first, last);
200 Если ( diff <= 0 )
201   Возвращает node_pointer(0)
203 Операция — typedef std::pair<point_type, InIt> entry_type;
204 Операция — typedef typename boost::container::allocator_traits<TmpAlloc>:: template rebind_alloc<entry_type> temp_entry_allocator_type;
207 Объявляет — temp_entry_allocator_type temp_entry_allocator(temp_allocator);
208 Объявляет — boost::container::vector<entry_type, temp_entry_allocator_type> entries(temp_entry_allocator);
210 Записывает в values_count значение static_cast<size_type>(diff)
211 Вызывает entries.reserve(values_count)
213 Объявляет — auto const& strategy = index::detail::get_strategy(parameters);
215 Объявляет — expandable_box<box_type, strategy_type> hint_box(strategy);
216 Цикл — for ( ; first != last ; ++first )
222   Объявляет — typename std::iterator_traits<InIt>::reference in_ref = *first;
223   Объявляет — typename translator_type::result_type indexable = translator(in_ref);
227   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(detail::is_valid(indexable), "Indexable is invalid")
229   Вызывает hint_box.expand(indexable)
231   Объявляет — point_type pt;
232   Вызывает geometry::centroid(indexable, pt, strategy)
233   Вызывает entries.push_back(std::make_pair(pt, first))
236 Объявляет — subtree_elements_counts subtree_counts = calculate_subtree_elements_counts(values_count, parameters, leafs_level);
237 Объявляет — internal_element el = per_level(entries.begin(), entries.end(), hint_box.get(), values_count, subtree_counts, parameters, translator, allocators);
240 Возвращает el.second
```

<a id="sym-1653535"></a>

## boost::geometry::index::detail::rtree::pack::expandable_box::expandable_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 248 · function

```
boost::geometry::index::detail::rtree::pack::expandable_box::expandable_box(Strategy const & strategy)
```

AST · строки 248–250

```
249 Инициализирует — : m_strategy(strategy), m_initialized(false)
250 Пустое тело функции.
```

<a id="sym-1653536"></a>

## boost::geometry::index::detail::rtree::pack::expandable_box::expandable_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 253 · function

```
boost::geometry::index::detail::rtree::pack::expandable_box::expandable_box(Indexable const & indexable,Strategy const & strategy)
```

AST · строки 253–257

```
254 Инициализирует — : m_strategy(strategy), m_initialized(true)
256 Вызывает detail::bounds(indexable, m_box, m_strategy)
```

<a id="sym-1653537"></a>

## boost::geometry::index::detail::rtree::pack::expandable_box::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 260 · function

```
void boost::geometry::index::detail::rtree::pack::expandable_box::expand(Indexable const & indexable)
```

AST · строки 260–274

```
262 Если ( !m_initialized )
267   Вызывает detail::bounds(indexable, m_box, m_strategy)
268   Записывает в m_initialized значение true
270 Иначе
272   Вызывает detail::expand(m_box, indexable, m_strategy)
```

<a id="sym-1653538"></a>

## boost::geometry::index::detail::rtree::pack::expandable_box::expand_by_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 276 · function

```
void boost::geometry::index::detail::rtree::pack::expandable_box::expand_by_epsilon()
```

Передаёт управление geometry::detail::expand_by_epsilon с аргументами m_box. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает geometry::detail::expand_by_epsilon(m_box)
```

<a id="sym-1653539"></a>

## boost::geometry::index::detail::rtree::pack::expandable_box::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 281 · function

```
BoxType const & boost::geometry::index::detail::rtree::pack::expandable_box::get() const
```

Границы Ctags · строки 281–285

```
283 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_initialized, "uninitialized envelope accessed")
284 Возвращает m_box
```

<a id="sym-1653540"></a>

## boost::geometry::index::detail::rtree::pack::subtree_elements_counts::subtree_elements_counts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 295 · function

```
boost::geometry::index::detail::rtree::pack::subtree_elements_counts::subtree_elements_counts(size_type ma,size_type mi)
```

AST · строки 295–295

```
295 Инициализирует — : maxc(ma), minc(mi)
295 Пустое тело функции.
```

<a id="sym-1653541"></a>

## boost::geometry::index::detail::rtree::pack::per_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 301 · function

```
internal_element boost::geometry::index::detail::rtree::pack::per_level(EIt first,EIt last,box_type const & hint_box,size_type values_count,subtree_elements_counts const & subtree_counts,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST с фрагментами · строки 301–383

```
309 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < std::distance(first, last) && static_cast<size_type>(std::distance(first, last)) == values_count, "unexpected parameters")
312 Если ( subtree_counts.maxc <= 1 )
315   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(values_count <= parameters.get_max_elements(), "too big number of elements")
320   Объявляет — node_pointer n = rtree::create_node<allocators_type, leaf>::apply(allocators);
321   Объявляет — subtree_destroyer auto_remover(n, allocators);
322   Объявляет — leaf & l = rtree::get<leaf>(*n);
325   Вызывает rtree::elements(l).reserve(values_count)
329   Объявляет — expandable_box<box_type, strategy_type> elements_box(translator(*(first->second)), detail::get_strategy(parameters));
331   Вызывает rtree::elements(l).push_back(*(first->second))
332   Цикл — for ( ++first ; first != last ; ++first )
337     Вызывает elements_box.expand(translator(*(first->second)))
338     Вызывает rtree::elements(l).push_back(*(first->second))
341   Ветка препроцессора — #ifdef BOOST_GEOMETRY_INDEX_EXPERIMENTAL_ENLARGE_BY_EPSILON
348     Если (! index::detail::is_bounding_geometry < typename indexable_type<translator_type>::type >::value)
353       Вызывает elements_box.expand_by_epsilon()
357   Вызывает auto_remover.release()
358   Возвращает internal_element(elements_box.get(), n)
362 Объявляет — subtree_elements_counts next_subtree_counts = subtree_counts;
363 Обновляет next_subtree_counts.maxc операцией /= с parameters.get_max_elements()
364 Обновляет next_subtree_counts.minc операцией /= с parameters.get_max_elements()
367 Объявляет — node_pointer n = rtree::create_node<allocators_type, internal_node>::apply(allocators);
368 Объявляет — subtree_destroyer auto_remover(n, allocators);
369 Объявляет — internal_node & in = rtree::get<internal_node>(*n);
372 Объявляет — size_type nodes_count = calculate_nodes_count(values_count, subtree_counts);
373 Вызывает rtree::elements(in).reserve(nodes_count)
375 Объявляет — expandable_box<box_type, strategy_type> elements_box(detail::get_strategy(parameters));
377 Вызывает per_level_packets(first, last, hint_box, values_count, subtree_counts, next_subtree_counts, rtree::elements(in), elements_box, parameters, translator, allocators)
381 Вызывает auto_remover.release()
382 Возвращает internal_element(elements_box.get(), n)
```

<a id="sym-1653542"></a>

## boost::geometry::index::detail::rtree::pack::per_level_packets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 386 · function

```
void boost::geometry::index::detail::rtree::pack::per_level_packets(EIt first,EIt last,box_type const & hint_box,size_type values_count,subtree_elements_counts const & subtree_counts,subtree_elements_counts const & next_subtree_counts,internal_elements & elements,ExpandableBox & elements_box,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST · строки 386–440

```
397 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < std::distance(first, last) && static_cast<size_type>(std::distance(first, last)) == values_count, "unexpected parameters")
400 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(subtree_counts.minc <= values_count, "too small number of elements")
404 Если ( values_count <= subtree_counts.maxc )
407   Объявляет — internal_element el = per_level(first, last, hint_box, values_count, next_subtree_counts, parameters, translator, allocators);
413   Объявляет — subtree_destroyer auto_remover(el.second, allocators);
415   Вызывает elements.push_back(el)
416   Вызывает auto_remover.release()
418   Вызывает elements_box.expand(el.first)
419   Завершает вызов без значения
422 Объявляет — size_type median_count = calculate_median_count(values_count, subtree_counts);
423 Объявляет — EIt median = first + median_count;
425 Объявляет — coordinate_type greatest_length;
426 Объявляет — std::size_t greatest_dim_index = 0;
427 Вызывает pack_utils::biggest_edge<dimension>::apply(hint_box, greatest_length, greatest_dim_index)
428 Объявляет — box_type left, right;
429 Вызывает pack_utils::nth_element_and_half_boxes<0, dimension> ::apply(first, median, last, hint_box, left, right, greatest_dim_index)
432 Вызывает per_level_packets(first, median, left, median_count, subtree_counts, next_subtree_counts, elements, elements_box, parameters, translator, allocators)
436 Вызывает per_level_packets(median, last, right, values_count - median_count, subtree_counts, next_subtree_counts, elements, elements_box, parameters, translator, allocators)
```

<a id="sym-1653543"></a>

## boost::geometry::index::detail::rtree::pack::calculate_subtree_elements_counts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 443 · function

```
subtree_elements_counts boost::geometry::index::detail::rtree::pack::calculate_subtree_elements_counts(size_type elements_count,parameters_type const & parameters,size_type & leafs_level)
```

AST · строки 443–457

```
445 Вызывает boost::ignore_unused(parameters)
447 Объявляет — subtree_elements_counts res(1, 1);
448 Записывает в leafs_level значение 0
450 Объявляет — size_type smax = parameters.get_max_elements();
451 Цикл — for ( ; smax < elements_count ; smax *= parameters.get_max_elements(), ++leafs_level )
452   Записывает в res.maxc значение smax
454 Записывает в res.minc значение parameters.get_min_elements() * (res.maxc / parameters.get_max_elements())
456 Возвращает res
```

<a id="sym-1653544"></a>

## boost::geometry::index::detail::rtree::pack::calculate_nodes_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 460 · function

```
size_type boost::geometry::index::detail::rtree::pack::calculate_nodes_count(size_type count,subtree_elements_counts const & subtree_counts)
```

AST · строки 460–478

```
463 Объявляет — size_type n = count / subtree_counts.maxc;
464 Объявляет — size_type r = count % subtree_counts.maxc;
466 Если ( 0 < r && r < subtree_counts.minc )
468   Объявляет — size_type count_minus_min = count - subtree_counts.minc;
469   Записывает в n значение count_minus_min / subtree_counts.maxc
470   Записывает в r значение count_minus_min % subtree_counts.maxc
471   Операция — ++n
474 Если ( 0 < r )
475   Операция — ++n
477 Возвращает n
```

<a id="sym-1653545"></a>

## boost::geometry::index::detail::rtree::pack::calculate_median_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/pack_create.hpp, строка 481 · function

```
size_type boost::geometry::index::detail::rtree::pack::calculate_median_count(size_type count,subtree_elements_counts const & subtree_counts)
```

AST · строки 481–519

```
486 Объявляет — size_type n = count / subtree_counts.maxc;
487 Объявляет — size_type r = count % subtree_counts.maxc;
488 Объявляет — size_type median_count = (n / 2) * subtree_counts.maxc;
490 Если ( 0 != r )
492   Если ( subtree_counts.minc <= r )
495     Записывает в median_count значение ((n+1)/2) * subtree_counts.maxc
497   Иначе
499     Объявляет — size_type count_minus_min = count - subtree_counts.minc;
500     Записывает в n значение count_minus_min / subtree_counts.maxc
501     Записывает в r значение count_minus_min % subtree_counts.maxc
502     Если ( r == 0 )
506       Записывает в median_count значение ((n+1)/2) * subtree_counts.maxc
508     Иначе
510       Если ( n == 0 )
511         Записывает в median_count значение r
512       Иначе
513         Записывает в median_count значение ((n+2)/2) * subtree_counts.maxc
518 Возвращает median_count
```

<a id="sym-1653546"></a>

## boost::geometry::index::detail::rtree::quadratic::pick_seeds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/quadratic/redistribute_elements.hpp, строка 38 · function

```
void boost::geometry::index::detail::rtree::quadratic::pick_seeds(Elements const & elements,Parameters const & parameters,Translator const & tr,size_t & seed1,size_t & seed2)
```

AST · строки 38–91

```
44 Операция — typedef typename Elements::value_type element_type;
45 Операция — typedef typename rtree::element_indexable_type<element_type, Translator>::type indexable_type;
46 Операция — typedef Box box_type;
47 Операция — typedef typename index::detail::default_content_result<box_type>::type content_type;
48 Операция — typedef typename index::detail::strategy_type<Parameters>::type strategy_type;
49 Операция — typedef index::detail::bounded_view < indexable_type, box_type, strategy_type > bounded_indexable_view;
54 Объявляет — const size_t elements_count = parameters.get_max_elements() + 1;
55 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements.size() == elements_count, "wrong number of elements")
56 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(2 <= elements_count, "unexpected number of elements")
58 Объявляет — strategy_type const& strategy = index::detail::get_strategy(parameters);
60 Объявляет — content_type greatest_free_content = 0;
61 Записывает в seed1 значение 0
62 Записывает в seed2 значение 1
64 Цикл — for ( size_t i = 0 ; i < elements_count - 1 ; ++i )
66   Цикл — for ( size_t j = i + 1 ; j < elements_count ; ++j )
68     Объявляет — indexable_type const& ind1 = rtree::element_indexable(elements[i], tr);
69     Объявляет — indexable_type const& ind2 = rtree::element_indexable(elements[j], tr);
71     Объявляет — box_type enlarged_box;
72     Вызывает index::detail::bounds(ind1, enlarged_box, strategy)
73     Вызывает index::detail::expand(enlarged_box, ind2, strategy)
75     Объявляет — bounded_indexable_view bounded_ind1(ind1, strategy);
76     Объявляет — bounded_indexable_view bounded_ind2(ind2, strategy);
77     Объявляет — content_type free_content = ( index::detail::content(enlarged_box) - index::detail::content(bounded_ind1) ) - index::detail::content(bounded_ind2);
81     Если ( greatest_free_content < free_content )
83       Записывает в greatest_free_content значение free_content
84       Записывает в seed1 значение i
85       Записывает в seed2 значение j
90 Вызывает ::boost::ignore_unused(parameters)
```

<a id="sym-1653547"></a>

## boost::geometry::index::detail::rtree::redistribute_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/quadratic/redistribute_elements.hpp, строка 110 · function

```
void boost::geometry::index::detail::rtree::redistribute_elements::apply(Node & n,Node & second_node,box_type & box1,box_type & box2,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST с фрагментами · строки 110–261

```
118 Операция — typedef typename rtree::elements_type<Node>::type elements_type;
119 Операция — typedef typename elements_type::value_type element_type;
120 Операция — typedef typename rtree::element_indexable_type<element_type, translator_type>::type indexable_type;
122 Объявляет — elements_type & elements1 = rtree::elements(n);
123 Объявляет — elements_type & elements2 = rtree::elements(second_node);
125 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements1.size() == parameters.get_max_elements() + 1, "unexpected elements number")
129 Операция — typedef typename rtree::container_from_elements_type<elements_type, element_type>::type container_type;
131 Объявляет — container_type elements_copy(elements1.begin(), elements1.end());
132 Объявляет — container_type elements_backup(elements1.begin(), elements1.end());
135 Объявляет — size_t seed1 = 0;
136 Объявляет — size_t seed2 = 0;
137 Вызывает quadratic::pick_seeds<box_type>(elements_copy, parameters, translator, seed1, seed2)
140 Вызывает elements1.clear()
141 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements2.empty(), "second node's elements container should be empty")
143 Операция — BOOST_TRY { typename index::detail::strategy_type<parameters_type>::type const& strategy = index::detail::get_strategy(parameters)
149 Вызывает elements1.push_back(elements_copy[seed1])
150 Вызывает elements2.push_back(elements_copy[seed2])
153 Вызывает detail::bounds(rtree::element_indexable(elements_copy[seed1], translator), box1, strategy)
155 Вызывает detail::bounds(rtree::element_indexable(elements_copy[seed2], translator), box2, strategy)
159 Если (seed1 < seed2)
161   Вызывает rtree::move_from_back(elements_copy, elements_copy.begin() + seed2)
162   Вызывает elements_copy.pop_back()
163   Вызывает rtree::move_from_back(elements_copy, elements_copy.begin() + seed1)
164   Вызывает elements_copy.pop_back()
166 Иначе
168   Вызывает rtree::move_from_back(elements_copy, elements_copy.begin() + seed1)
169   Вызывает elements_copy.pop_back()
170   Вызывает rtree::move_from_back(elements_copy, elements_copy.begin() + seed2)
171   Вызывает elements_copy.pop_back()
175 Объявляет — content_type content1 = index::detail::content(box1);
176 Объявляет — content_type content2 = index::detail::content(box2);
178 Объявляет — size_t remaining = elements_copy.size();
181 Цикл с условием — while ( !elements_copy.empty() )
183   Объявляет — typename container_type::reverse_iterator el_it = elements_copy.rbegin();
184   Объявляет — bool insert_into_group1 = false;
186   Объявляет — size_t elements1_count = elements1.size();
187   Объявляет — size_t elements2_count = elements2.size();
191   Если ( elements1_count + remaining <= parameters.get_min_elements() )
193     Записывает в insert_into_group1 значение true
195   Иначе
195     Если ( elements2_count + remaining <= parameters.get_min_elements() )
197       Записывает в insert_into_group1 значение false
200     Иначе
203       Объявляет — content_type content_increase1 = 0;
204       Объявляет — content_type content_increase2 = 0;
205       Записывает в el_it значение pick_next(elements_copy.rbegin(), elements_copy.rend(), box1, box2, content1, content2, translator, strategy, content_increase1, content_increase2)
210       Если ( content_increase1 < content_increase2 || ( content_increase1 == content_increase2 && ( content1 < content2 || ( content1 == content2 && elements1_count <= elements2_count ) ) ) )
215         Записывает в insert_into_group1 значение true
217       Иначе
219         Записывает в insert_into_group1 значение false
224   Объявляет — element_type const& elem = *el_it;
225   Объявляет — indexable_type const& indexable = rtree::element_indexable(elem, translator);
227   Если ( insert_into_group1 )
229     Вызывает elements1.push_back(elem)
230     Вызывает index::detail::expand(box1, indexable, strategy)
231     Записывает в content1 значение index::detail::content(box1)
233   Иначе
235     Вызывает elements2.push_back(elem)
236     Вызывает index::detail::expand(box2, indexable, strategy)
237     Записывает в content2 значение index::detail::content(box2)
240   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(!elements_copy.empty(), "expected more elements")
241   Объявляет — typename container_type::iterator el_it_base = el_it.base();
242   Вызывает rtree::move_from_back(elements_copy, --el_it_base)
243   Вызывает elements_copy.pop_back()
245   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < remaining, "expected more remaining elements")
246   Операция — --remaining
```

<a id="sym-1653548"></a>

## boost::geometry::index::detail::rtree::redistribute_elements::pick_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/quadratic/redistribute_elements.hpp, строка 266 · function

```
It boost::geometry::index::detail::rtree::redistribute_elements::pick_next(It first,It last,box_type const & box1,box_type const & box2,content_type const & content1,content_type const & content2,translator_type const & translator,typename index::detail::strategy_type<parameters_type>::type const & strategy,content_type & out_content_increase1,content_type & out_content_increase2)
```

AST · строки 266–310

```
273 Операция — typedef typename boost::iterator_value<It>::type element_type;
274 Операция — typedef typename rtree::element_indexable_type<element_type, translator_type>::type indexable_type;
276 Объявляет — content_type greatest_content_incrase_diff = 0;
277 Объявляет — It out_it = first;
278 Записывает в out_content_increase1 значение 0
279 Записывает в out_content_increase2 значение 0
282 Цикл — for ( It el_it = first ; el_it != last ; ++el_it )
284   Объявляет — indexable_type const& indexable = rtree::element_indexable(*el_it, translator);
287   Объявляет — box_type enlarged_box1(box1);
288   Объявляет — box_type enlarged_box2(box2);
289   Вызывает index::detail::expand(enlarged_box1, indexable, strategy)
290   Вызывает index::detail::expand(enlarged_box2, indexable, strategy)
291   Объявляет — content_type enlarged_content1 = index::detail::content(enlarged_box1);
292   Объявляет — content_type enlarged_content2 = index::detail::content(enlarged_box2);
294   Объявляет — content_type content_incrase1 = (enlarged_content1 - content1);
295   Объявляет — content_type content_incrase2 = (enlarged_content2 - content2);
297   Объявляет — content_type content_incrase_diff = content_incrase1 < content_incrase2 ? content_incrase2 - content_incrase1 : content_incrase1 - content_incrase2;
300   Если ( greatest_content_incrase_diff < content_incrase_diff )
302     Записывает в greatest_content_incrase_diff значение content_incrase_diff
303     Записывает в out_it значение el_it
304     Записывает в out_content_increase1 значение content_incrase1
305     Записывает в out_content_increase2 значение content_incrase2
309 Возвращает out_it
```

<a id="sym-1653549"></a>

## boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 35 · function

```
reference boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator *() const
```

AST · строки 35–40

```
37 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not dereferencable")
38 Объявляет — pointer p(0);
39 Возвращает *p
```

<a id="sym-1653550"></a>

## boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 42 · function

```
const value_type * boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator ->() const
```

AST · строки 42–47

```
44 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not dereferencable")
45 Объявляет — const value_type * p = 0;
46 Возвращает p
```

<a id="sym-1653551"></a>

## boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 49 · function

```
end_query_iterator & boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator ++()
```

Границы Ctags · строки 49–53

```
51 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not incrementable")
52 Возвращает *this
```

<a id="sym-1653552"></a>

## boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 55 · function

```
end_query_iterator boost::geometry::index::detail::rtree::iterators::end_query_iterator::operator ++(int)
```

AST · строки 55–59

```
57 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "iterator not incrementable")
58 Возвращает *this
```

<a id="sym-1653553"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 61 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(end_query_iterator const &,end_query_iterator const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-1653554"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::spatial_query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 79 · prototype

```
boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::spatial_query_iterator()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653555"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::spatial_query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 81 · function

```
boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::spatial_query_iterator(Predicates const & pred)
```

AST · строки 81–83

```
82 Инициализирует — : m_impl(pred)
83 Пустое тело функции.
```

<a id="sym-1653556"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::spatial_query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 85 · function

```
boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::spatial_query_iterator(MembersHolder const & members,Predicates const & pred)
```

AST · строки 85–89

```
86 Инициализирует — : m_impl(members, pred)
88 Вызывает m_impl.initialize(members)
```

<a id="sym-1653557"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 91 · function

```
reference boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator *() const
```

Возвращает результат m_impl.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает m_impl.dereference()
```

<a id="sym-1653558"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 96 · function

```
const value_type * boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator ->() const
```

AST · строки 96–99

```
98 Возвращает boost::addressof(m_impl.dereference())
```

<a id="sym-1653559"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 101 · function

```
spatial_query_iterator & boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator ++()
```

Границы Ctags · строки 101–105

```
103 Вызывает m_impl.increment()
104 Возвращает *this
```

<a id="sym-1653560"></a>

## boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 107 · function

```
spatial_query_iterator boost::geometry::index::detail::rtree::iterators::spatial_query_iterator::operator ++(int)
```

AST с фрагментами · строки 107–112

```
109 Объявляет — spatial_query_iterator temp = *this;
110 Вызывает this->operator++()
111 Возвращает temp
```

<a id="sym-1653561"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 114 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(spatial_query_iterator const & l,spatial_query_iterator const & r)
```

Результат определяет оператор == для левого операнда l.m_impl и правого операнда r.m_impl.

AST · строки 114–117

```
116 Возвращает l.m_impl == r.m_impl
```

<a id="sym-1653562"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 119 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(spatial_query_iterator const & l,end_query_iterator<value_type,allocators_type> const &)
```

Возвращает результат l.m_impl.is_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает l.m_impl.is_end()
```

<a id="sym-1653563"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 124 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(end_query_iterator<value_type,allocators_type> const &,spatial_query_iterator const & r)
```

Возвращает результат r.m_impl.is_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает r.m_impl.is_end()
```

<a id="sym-1653564"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::distance_query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 145 · prototype

```
boost::geometry::index::detail::rtree::iterators::distance_query_iterator::distance_query_iterator()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653565"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::distance_query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 147 · function

```
boost::geometry::index::detail::rtree::iterators::distance_query_iterator::distance_query_iterator(Predicates const & pred)
```

AST · строки 147–149

```
148 Инициализирует — : m_impl(pred)
149 Пустое тело функции.
```

<a id="sym-1653566"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::distance_query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 151 · function

```
boost::geometry::index::detail::rtree::iterators::distance_query_iterator::distance_query_iterator(MembersHolder const & members,Predicates const & pred)
```

AST · строки 151–155

```
152 Инициализирует — : m_impl(members, pred)
154 Вызывает m_impl.initialize(members)
```

<a id="sym-1653567"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 157 · function

```
reference boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator *() const
```

Возвращает результат m_impl.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает m_impl.dereference()
```

<a id="sym-1653568"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 162 · function

```
const value_type * boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator ->() const
```

AST · строки 162–165

```
164 Возвращает boost::addressof(m_impl.dereference())
```

<a id="sym-1653569"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 167 · function

```
distance_query_iterator & boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator ++()
```

Границы Ctags · строки 167–171

```
169 Вызывает m_impl.increment()
170 Возвращает *this
```

<a id="sym-1653570"></a>

## boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 173 · function

```
distance_query_iterator boost::geometry::index::detail::rtree::iterators::distance_query_iterator::operator ++(int)
```

AST с фрагментами · строки 173–178

```
175 Объявляет — distance_query_iterator temp = *this;
176 Вызывает this->operator++()
177 Возвращает temp
```

<a id="sym-1653571"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 180 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(distance_query_iterator const & l,distance_query_iterator const & r)
```

Результат определяет оператор == для левого операнда l.m_impl и правого операнда r.m_impl.

AST · строки 180–183

```
182 Возвращает l.m_impl == r.m_impl
```

<a id="sym-1653572"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 185 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(distance_query_iterator const & l,end_query_iterator<value_type,allocators_type> const &)
```

Возвращает результат l.m_impl.is_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает l.m_impl.is_end()
```

<a id="sym-1653573"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 190 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(end_query_iterator<value_type,allocators_type> const &,distance_query_iterator const & r)
```

Возвращает результат r.m_impl.is_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает r.m_impl.is_end()
```

<a id="sym-1653574"></a>

## boost::geometry::index::detail::rtree::iterators::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 201 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator !=(L const & l,R const & r)
```

AST · строки 201–204

```
203 Возвращает !(l == r)
```

<a id="sym-1653575"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_base::~query_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 217 · function

```
boost::geometry::index::detail::rtree::iterators::query_iterator_base::~query_iterator_base()
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1653576"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 219 · prototype

```
query_iterator_base * boost::geometry::index::detail::rtree::iterators::query_iterator_base::clone() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1653577"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_base::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 221 · prototype

```
bool boost::geometry::index::detail::rtree::iterators::query_iterator_base::is_end() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1653578"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_base::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 222 · prototype

```
reference boost::geometry::index::detail::rtree::iterators::query_iterator_base::dereference() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1653579"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_base::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 223 · prototype

```
void boost::geometry::index::detail::rtree::iterators::query_iterator_base::increment()
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1653580"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_base::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 224 · prototype

```
bool boost::geometry::index::detail::rtree::iterators::query_iterator_base::equals(query_iterator_base const &) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1653581"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::query_iterator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 240 · function

```
boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::query_iterator_wrapper()
```

AST · строки 240–240

```
240 Инициализирует — : m_iterator()
240 Пустое тело функции.
```

<a id="sym-1653582"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::query_iterator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 241 · function

```
boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::query_iterator_wrapper(Iterator const & it)
```

AST · строки 241–241

```
241 Инициализирует — : m_iterator(it)
241 Пустое тело функции.
```

<a id="sym-1653583"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 243 · function

```
base_t * boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::clone() const
```

AST · строки 243–243

```
243 Возвращает new query_iterator_wrapper(m_iterator)
```

<a id="sym-1653584"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 245 · function

```
bool boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::is_end() const
```

AST · строки 245–245

```
245 Возвращает m_iterator == end_query_iterator<Value, Allocators>()
```

<a id="sym-1653585"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 246 · function

```
reference boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::dereference() const
```

AST · строки 246–246

```
246 Возвращает *m_iterator
```

<a id="sym-1653586"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 247 · function

```
void boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::increment()
```

AST · строки 247–247

```
247 Операция — ++m_iterator
```

<a id="sym-1653587"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 248 · function

```
bool boost::geometry::index::detail::rtree::iterators::query_iterator_wrapper::equals(base_t const & r) const
```

AST · строки 248–253

```
250 Объявляет — const query_iterator_wrapper * p = dynamic_cast<const query_iterator_wrapper *>(boost::addressof(r));
251 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(p, "iterators can't be compared")
252 Возвращает m_iterator == p->m_iterator
```

<a id="sym-1653588"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 273 · prototype

```
boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653589"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 276 · function

```
boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator(It const & it)
```

AST · строки 276–279

```
277 Инициализирует — : m_ptr(static_cast<iterator_base*>( new query_iterator_wrapper<Value, Allocators, It>(it) ))
279 Пустое тело функции.
```

<a id="sym-1653590"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 281 · function

```
boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator(end_query_iterator<Value,Allocators> const &)
```

AST · строки 281–282

```
282 Пустое тело функции.
```

<a id="sym-1653591"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 284 · function

```
boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator(query_iterator const & o)
```

AST · строки 284–286

```
285 Инициализирует — : m_ptr(o.m_ptr.get() ? o.m_ptr->clone() : 0)
286 Пустое тело функции.
```

<a id="sym-1653592"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 288 · prototype

```
boost::geometry::index::detail::rtree::iterators::query_iterator::query_iterator(query_iterator &&)
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653593"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 290 · function

```
query_iterator & boost::geometry::index::detail::rtree::iterators::query_iterator::operator =(query_iterator const & o)
```

Границы Ctags · строки 290–297

```
292 Если ( this != boost::addressof(o) )
294   Вызывает m_ptr.reset(o.m_ptr.get() ? o.m_ptr->clone() : 0)
296 Возвращает *this
```

<a id="sym-1653594"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 299 · prototype

```
query_iterator & boost::geometry::index::detail::rtree::iterators::query_iterator::operator =(query_iterator &&)
```

Явное объявление · строки 299–299

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1653595"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 301 · function

```
reference boost::geometry::index::detail::rtree::iterators::query_iterator::operator *() const
```

Возвращает результат m_ptr->dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает m_ptr->dereference()
```

<a id="sym-1653596"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 306 · function

```
const value_type * boost::geometry::index::detail::rtree::iterators::query_iterator::operator ->() const
```

AST · строки 306–309

```
308 Возвращает boost::addressof(m_ptr->dereference())
```

<a id="sym-1653597"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 311 · function

```
query_iterator & boost::geometry::index::detail::rtree::iterators::query_iterator::operator ++()
```

Границы Ctags · строки 311–315

```
313 Вызывает m_ptr->increment()
314 Возвращает *this
```

<a id="sym-1653598"></a>

## boost::geometry::index::detail::rtree::iterators::query_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 317 · function

```
query_iterator boost::geometry::index::detail::rtree::iterators::query_iterator::operator ++(int)
```

AST с фрагментами · строки 317–322

```
319 Объявляет — query_iterator temp = *this;
320 Вызывает this->operator++()
321 Возвращает temp
```

<a id="sym-1653599"></a>

## boost::geometry::index::detail::rtree::iterators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/query_iterators.hpp, строка 324 · function

```
bool boost::geometry::index::detail::rtree::iterators::operator ==(query_iterator const & l,query_iterator const & r)
```

AST · строки 324–340

```
326 Если ( l.m_ptr.get() )
328   Если ( r.m_ptr.get() )
329     Возвращает l.m_ptr->equals(*r.m_ptr)
330   Иначе
331     Возвращает l.m_ptr->is_end()
333 Иначе
335   Если ( r.m_ptr.get() )
336     Возвращает r.m_ptr->is_end()
337   Иначе
338     Возвращает true
```

<a id="sym-1653600"></a>

## boost::geometry::index::detail::rtree::choose_next_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/choose_next_node.hpp, строка 55 · function

```
size_t boost::geometry::index::detail::rtree::choose_next_node::apply(internal_node & n,Indexable const & indexable,parameters_type const & parameters,size_t node_relative_level)
```

AST · строки 55–77

```
60 Вызывает ::boost::ignore_unused(parameters)
62 Объявляет — children_type & children = rtree::elements(n);
65 Если ( node_relative_level <= 1 )
67   Возвращает choose_by_minimum_overlap_cost(children, indexable, parameters.get_overlap_cost_threshold(), index::detail::get_strategy(parameters))
72 Иначе
74   Возвращает choose_by_minimum_content_cost(children, indexable, index::detail::get_strategy(parameters))
```

<a id="sym-1653601"></a>

## boost::geometry::index::detail::rtree::choose_next_node::child_contents::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/choose_next_node.hpp, строка 86 · function

```
void boost::geometry::index::detail::rtree::choose_next_node::child_contents::set(size_t i_,content_type const & content_,content_type const & content_diff_)
```

AST · строки 86–91

```
88 Записывает в i значение i_
89 Записывает в content значение content_
90 Записывает в content_diff значение content_diff_
```

<a id="sym-1653602"></a>

## boost::geometry::index::detail::rtree::choose_next_node::choose_by_minimum_overlap_cost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/choose_next_node.hpp, строка 95 · function

```
size_t boost::geometry::index::detail::rtree::choose_next_node::choose_by_minimum_overlap_cost(children_type const & children,Indexable const & indexable,size_t overlap_cost_threshold,Strategy const & strategy)
```

AST · строки 95–155

```
100 Объявляет — const size_t children_count = children.size();
102 Объявляет — content_type min_content_diff = (std::numeric_limits<content_type>::max)();
103 Объявляет — content_type min_content = (std::numeric_limits<content_type>::max)();
104 Объявляет — size_t choosen_index = 0;
107 Объявляет — typename rtree::container_from_elements_type<children_type, child_contents>::type children_contents(children_count);
110 Цикл — for ( size_t i = 0 ; i < children_count ; ++i )
112   Объявляет — child_type const& ch_i = children[i];
115   Объявляет — box_type box_exp(ch_i.first);
116   Вызывает index::detail::expand(box_exp, indexable, strategy)
119   Объявляет — content_type content = index::detail::content(box_exp);
120   Объявляет — content_type content_diff = content - index::detail::content(ch_i.first);
122   Вызывает children_contents[i].set(i, content, content_diff)
124   Если ( content_diff < min_content_diff || (content_diff == min_content_diff && content < min_content) )
127     Записывает в min_content_diff значение content_diff
128     Записывает в min_content значение content
129     Записывает в choosen_index значение i
135 Если ( min_content_diff < -std::numeric_limits<double>::epsilon() || std::numeric_limits<double>::epsilon() < min_content_diff )
137   Объявляет — size_t first_n_children_count = children_count;
138   Если ( 0 < overlap_cost_threshold && overlap_cost_threshold < children.size() )
140     Записывает в first_n_children_count значение overlap_cost_threshold
143     Вызывает index::detail::nth_element(children_contents.begin(), children_contents.begin() + first_n_children_count, children_contents.end(), content_diff_less)
147   Записывает в choosen_index значение choose_by_minimum_overlap_cost_first_n(children, indexable, first_n_children_count, children_count, children_contents, strategy)
154 Возвращает choosen_index
```

<a id="sym-1653603"></a>

## boost::geometry::index::detail::rtree::choose_next_node::content_diff_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/choose_next_node.hpp, строка 157 · function

```
bool boost::geometry::index::detail::rtree::choose_next_node::content_diff_less(child_contents const & p1,child_contents const & p2)
```

AST · строки 157–161

```
159 Возвращает p1.content_diff < p2.content_diff || (p1.content_diff == p2.content_diff && (p1.content) < (p2.content))
```

<a id="sym-1653604"></a>

## boost::geometry::index::detail::rtree::choose_next_node::choose_by_minimum_overlap_cost_first_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/choose_next_node.hpp, строка 164 · function

```
size_t boost::geometry::index::detail::rtree::choose_next_node::choose_by_minimum_overlap_cost_first_n(children_type const & children,Indexable const & indexable,size_t const first_n_children_count,size_t const children_count,ChildrenContents const & children_contents,Strategy const & strategy)
```

AST · строки 164–224

```
171 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(first_n_children_count <= children_count, "unexpected value")
172 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(children_contents.size() == children_count, "unexpected number of elements")
175 Объявляет — size_t choosen_index = 0;
176 Объявляет — content_type smallest_overlap_diff = (std::numeric_limits<content_type>::max)();
177 Объявляет — content_type smallest_content_diff = (std::numeric_limits<content_type>::max)();
178 Объявляет — content_type smallest_content = (std::numeric_limits<content_type>::max)();
181 Цикл — for (size_t first_i = 0 ; first_i < first_n_children_count ; ++first_i)
183   Объявляет — size_t i = children_contents[first_i].i;
184   Объявляет — content_type const& content = children_contents[first_i].content;
185   Объявляет — content_type const& content_diff = children_contents[first_i].content_diff;
187   Объявляет — child_type const& ch_i = children[i];
189   Объявляет — box_type box_exp(ch_i.first);
191   Вызывает index::detail::expand(box_exp, indexable, strategy)
193   Объявляет — content_type overlap_diff = 0;
196   Цикл — for ( size_t j = 0 ; j < children_count ; ++j )
198     Если ( i != j )
200       Объявляет — child_type const& ch_j = children[j];
202       Объявляет — content_type overlap_exp = index::detail::intersection_content(box_exp, ch_j.first, strategy);
203       Если ( overlap_exp < -std::numeric_limits<content_type>::epsilon() || std::numeric_limits<content_type>::epsilon() < overlap_exp )
205         Обновляет overlap_diff операцией += с overlap_exp - index::detail::intersection_content(ch_i.first, ch_j.first, strategy)
211   Если ( overlap_diff < smallest_overlap_diff || ( overlap_diff == smallest_overlap_diff && ( content_diff < smallest_content_diff || ( content_diff == smallest_content_diff && content < smallest_content ) ) ) )
216     Записывает в smallest_overlap_diff значение overlap_diff
217     Записывает в smallest_content_diff значение content_diff
218     Записывает в smallest_content значение content
219     Записывает в choosen_index значение i
223 Возвращает choosen_index
```

<a id="sym-1653605"></a>

## boost::geometry::index::detail::rtree::choose_next_node::choose_by_minimum_content_cost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/choose_next_node.hpp, строка 227 · function

```
size_t boost::geometry::index::detail::rtree::choose_next_node::choose_by_minimum_content_cost(children_type const & children,Indexable const & indexable,Strategy const & strategy)
```

AST · строки 227–262

```
231 Объявляет — size_t children_count = children.size();
234 Объявляет — size_t choosen_index = 0;
235 Объявляет — content_type smallest_content_diff = (std::numeric_limits<content_type>::max)();
236 Объявляет — content_type smallest_content = (std::numeric_limits<content_type>::max)();
239 Цикл — for ( size_t i = 0 ; i < children_count ; ++i )
241   Объявляет — child_type const& ch_i = children[i];
244   Объявляет — box_type box_exp(ch_i.first);
245   Вызывает index::detail::expand(box_exp, indexable, strategy)
248   Объявляет — content_type content = index::detail::content(box_exp);
249   Объявляет — content_type content_diff = content - index::detail::content(ch_i.first);
252   Если ( content_diff < smallest_content_diff || ( content_diff == smallest_content_diff && content < smallest_content ) )
255     Записывает в smallest_content_diff значение content_diff
256     Записывает в smallest_content значение content
257     Записывает в choosen_index значение i
261 Возвращает choosen_index
```

<a id="sym-1653606"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::comparable_distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 46 · function

```
result_type boost::geometry::index::detail::rtree::visitors::rstar::comparable_distance::call(Point1 const & p1,Point2 const & p2,Strategy const & s)
```

Возвращает результат geometry::comparable_distance с аргументами p1, p2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает geometry::comparable_distance(p1, p2, s)
```

<a id="sym-1653607"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::comparable_distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 60 · function

```
result_type boost::geometry::index::detail::rtree::visitors::rstar::comparable_distance::call(Point1 const & p1,Point2 const & p2,default_strategy const &)
```

Возвращает результат geometry::comparable_distance с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает geometry::comparable_distance(p1, p2)
```

<a id="sym-1653608"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::remove_elements_to_reinsert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 83 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::remove_elements_to_reinsert::apply(ResultElements & result_elements,Node & n,internal_node_pointer parent,size_t current_child_index,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST с фрагментами · строки 83–181

```
91 Операция — typedef typename rtree::elements_type<Node>::type elements_type;
92 Операция — typedef typename elements_type::value_type element_type;
93 Операция — typedef typename geometry::point_type<box_type>::type point_type;
94 Операция — typedef typename index::detail::strategy_type<parameters_type>::type strategy_type;
96 Операция — typedef rstar::comparable_distance < point_type, point_type, strategy_type > comparable_distance_pp;
100 Операция — typedef typename comparable_distance_pp::result_type comparable_distance_type;
102 Объявляет — elements_type & elements = rtree::elements(n);
104 Объявляет — const size_t elements_count = parameters.get_max_elements() + 1;
105 Объявляет — const size_t reinserted_elements_count = (::std::min)(parameters.get_reinserted_elements(), elements_count - parameters.get_min_elements());
107 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(parent, "node shouldn't be the root node")
108 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements.size() == elements_count, "unexpected elements number")
109 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < reinserted_elements_count, "wrong value of elements to reinsert")
111 Объявляет — auto const& strategy = index::detail::get_strategy(parameters);
114 Объявляет — point_type node_center;
115 Вызывает geometry::centroid(rtree::elements(*parent)[current_child_index].first, node_center, strategy)
119 Операция — typedef typename index::detail::rtree::container_from_elements_type< elements_type, std::pair<comparable_distance_type, element_type> >::type sorted_elements_type;
124 Объявляет — sorted_elements_type sorted_elements;
126 Вызывает sorted_elements.reserve(elements_count)
128 Цикл — for ( typename elements_type::const_iterator it = elements.begin() ; it != elements.end() ; ++it )
131   Объявляет — point_type element_center;
132   Вызывает geometry::centroid(rtree::element_indexable(*it, translator), element_center, strategy)
134   Вызывает sorted_elements.push_back(std::make_pair( comparable_distance_pp::call(node_center, element_center, strategy), *it))
140 Вызывает std::partial_sort( sorted_elements.begin(), sorted_elements.begin() + reinserted_elements_count, sorted_elements.end(), distances_dsc<comparable_distance_type, element_type>)
147 Вызывает result_elements.clear()
148 Вызывает result_elements.reserve(reinserted_elements_count)
149 Цикл — for ( typename sorted_elements_type::const_iterator it = sorted_elements.begin() ; it != sorted_elements.begin() + reinserted_elements_count ; ++it )
152   Вызывает result_elements.push_back(it->second)
155 Операция — BOOST_TRY { // copy remaining elements to the current node elements.clear()
159 Вызывает elements.reserve(elements_count - reinserted_elements_count)
160 Цикл — for ( typename sorted_elements_type::const_iterator it = sorted_elements.begin() + reinserted_elements_count; it != sorted_elements.end() ; ++it )
163   Вызывает elements.push_back(it->second)
```

<a id="sym-1653609"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::remove_elements_to_reinsert::distances_asc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 185 · function

```
bool boost::geometry::index::detail::rtree::visitors::rstar::remove_elements_to_reinsert::distances_asc(std::pair<Distance,El> const & d1,std::pair<Distance,El> const & d2)
```

Результат определяет оператор < для левого операнда d1.first и правого операнда d2.first.

AST · строки 185–190

```
189 Возвращает d1.first < d2.first
```

<a id="sym-1653610"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::remove_elements_to_reinsert::distances_dsc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 193 · function

```
bool boost::geometry::index::detail::rtree::visitors::rstar::remove_elements_to_reinsert::distances_dsc(std::pair<Distance,El> const & d1,std::pair<Distance,El> const & d2)
```

Результат определяет оператор > для левого операнда d1.first и правого операнда d2.first.

AST · строки 193–198

```
197 Возвращает d1.first > d2.first
```

<a id="sym-1653611"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::level_insert_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 258 · function

```
boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::level_insert_base(node_pointer & root,size_type & leafs_level,Element const & element,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level)
```

AST · строки 258–267

```
265 Инициализирует — : base(root, leafs_level, element, parameters, translator, allocators, relative_level) , result_relative_level(0)
267 Пустое тело функции.
```

<a id="sym-1653612"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::handle_possible_reinsert_or_split_of_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 270 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::handle_possible_reinsert_or_split_of_root(Node & n)
```

AST · строки 270–296

```
272 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(result_elements.empty(), "reinsert should be handled only once for level")
274 Записывает в result_relative_level значение base::m_leafs_level - base::m_traverse_data.current_level
277 Если ( base::m_parameters.get_max_elements() < rtree::elements(n).size() )
280   Если ( !base::m_traverse_data.current_is_root() )
284     Вызывает rstar::remove_elements_to_reinsert<MembersHolder>::apply( result_elements, n, base::m_traverse_data.parent, base::m_traverse_data.current_child_index, base::m_parameters, base::m_translator, base::m_allocators)
290   Иначе
292     Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n == &rtree::get<Node>(*base::m_root_node), "node should be the root node")
293     Вызывает base::split(n)
```

<a id="sym-1653613"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::handle_possible_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 299 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::handle_possible_split(Node & n) const
```

AST · строки 299–306

```
302 Если ( base::m_parameters.get_max_elements() < rtree::elements(n).size() )
304   Вызывает base::split(n)
```

<a id="sym-1653614"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::recalculate_aabb_if_necessary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 309 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::recalculate_aabb_if_necessary(Node const & n) const
```

AST · строки 309–316

```
311 Если ( !result_elements.empty() && !base::m_traverse_data.current_is_root() )
314   Вызывает recalculate_aabb(n)
```

<a id="sym-1653615"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::recalculate_aabb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 319 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::recalculate_aabb(Node const & n) const
```

AST · строки 319–325

```
321 Записывает в base::m_traverse_data.current_element().first значение elements_box<box_type>(rtree::elements(n).begin(), rtree::elements(n).end(), base::m_translator, index::detail::get_strategy(base::m_parameters))
```

<a id="sym-1653616"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::recalculate_aabb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 327 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert_base::recalculate_aabb(leaf const & n) const
```

AST · строки 327–333

```
329 Записывает в base::m_traverse_data.current_element().first значение values_box<box_type>(rtree::elements(n).begin(), rtree::elements(n).end(), base::m_translator, index::detail::get_strategy(base::m_parameters))
```

<a id="sym-1653617"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::level_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 361 · function

```
boost::geometry::index::detail::rtree::visitors::rstar::level_insert::level_insert(node_pointer & root,size_type & leafs_level,Element const & element,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level)
```

AST · строки 361–369

```
368 Инициализирует — : base(root, leafs_level, element, parameters, translator, allocators, relative_level)
369 Пустое тело функции.
```

<a id="sym-1653618"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 371 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()(internal_node & n)
```

AST с фрагментами · строки 371–424

```
373 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_leafs_level, "unexpected level")
375 Если ( base::m_traverse_data.current_level < base::m_level )
378   Вызывает base::traverse(*this, n)
381   Если ( 0 < InsertIndex )
383     Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < base::m_level, "illegal level value, level shouldn't be the root level for 0 < InsertIndex")
385     Если ( base::m_traverse_data.current_level == base::m_level - 1 )
387       Вызывает base::handle_possible_reinsert_or_split_of_root(n)
391 Иначе
393   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_level == base::m_traverse_data.current_level, "unexpected level")
395   Операция — BOOST_TRY { // push new child node rtree::elements(n).push_back(base::m_element)
400 Вложенное определение — BOOST_CATCH(...)
409 Объявляет — BOOST_CATCH_END // first insert if ( 0 == InsertIndex )
414 Вызывает base::handle_possible_reinsert_or_split_of_root(n)
417 Операция — else { base::handle_possible_split(n); // MAY THROW (E: alloc, N: alloc) }
```

<a id="sym-1653619"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 426 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()(leaf &)
```

Передаёт управление BOOST_GEOMETRY_INDEX_ASSERT с аргументами false, "this visitor can't be used for a leaf". Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "this visitor can't be used for a leaf")
```

<a id="sym-1653620"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::level_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 449 · function

```
boost::geometry::index::detail::rtree::visitors::rstar::level_insert::level_insert(node_pointer & root,size_type & leafs_level,value_type const & v,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level)
```

AST · строки 449–457

```
456 Инициализирует — : base(root, leafs_level, v, parameters, translator, allocators, relative_level)
457 Пустое тело функции.
```

<a id="sym-1653621"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 459 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()(internal_node & n)
```

AST · строки 459–475

```
461 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_leafs_level, "unexpected level")
462 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_level, "unexpected level")
465 Вызывает base::traverse(*this, n)
467 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < base::m_level, "illegal level value, level shouldn't be the root level for 0 < InsertIndex")
469 Если ( base::m_traverse_data.current_level == base::m_level - 1 )
471   Вызывает base::handle_possible_reinsert_or_split_of_root(n)
474 Вызывает base::recalculate_aabb_if_necessary(n)
```

<a id="sym-1653622"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 477 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()(leaf & n)
```

AST · строки 477–488

```
479 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level == base::m_leafs_level, "unexpected level")
481 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_level == base::m_traverse_data.current_level || base::m_level == (std::numeric_limits<size_t>::max)(), "unexpected level")
485 Вызывает rtree::elements(n).push_back(base::m_element)
487 Вызывает base::handle_possible_split(n)
```

<a id="sym-1653623"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::level_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 508 · function

```
boost::geometry::index::detail::rtree::visitors::rstar::level_insert::level_insert(node_pointer & root,size_type & leafs_level,value_type const & v,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level)
```

AST · строки 508–516

```
515 Инициализирует — : base(root, leafs_level, v, parameters, translator, allocators, relative_level)
516 Пустое тело функции.
```

<a id="sym-1653624"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 518 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()(internal_node & n)
```

AST · строки 518–529

```
520 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_leafs_level, "unexpected level")
522 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_level, "unexpected level")
526 Вызывает base::traverse(*this, n)
528 Вызывает base::recalculate_aabb_if_necessary(n)
```

<a id="sym-1653625"></a>

## boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 531 · function

```
void boost::geometry::index::detail::rtree::visitors::rstar::level_insert::operator ()(leaf & n)
```

AST · строки 531–544

```
533 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level == base::m_leafs_level, "unexpected level")
535 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_level == base::m_traverse_data.current_level || base::m_level == (std::numeric_limits<size_t>::max)(), "unexpected level")
539 Вызывает rtree::elements(n).push_back(base::m_element)
541 Вызывает base::handle_possible_reinsert_or_split_of_root(n)
543 Вызывает base::recalculate_aabb_if_necessary(n)
```

<a id="sym-1653626"></a>

## boost::geometry::index::detail::rtree::visitors::insert::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 569 · function

```
boost::geometry::index::detail::rtree::visitors::insert::insert(node_pointer & root,size_type & leafs_level,Element const & element,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level=0)
```

AST · строки 569–579

```
576 Инициализирует — : m_root(root), m_leafs_level(leafs_level), m_element(element) , m_parameters(parameters), m_translator(translator) , m_relative_level(relative_level), m_allocators(allocators)
579 Пустое тело функции.
```

<a id="sym-1653627"></a>

## boost::geometry::index::detail::rtree::visitors::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 581 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::operator ()(internal_node & n)
```

AST · строки 581–606

```
583 Вызывает boost::ignore_unused(n)
584 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n == &rtree::get<internal_node>(*m_root), "current node should be the root")
587 Если ( m_parameters.get_reinserted_elements() > 0 )
589   Объявляет — rstar::level_insert<0, Element, MembersHolder> lins_v( m_root, m_leafs_level, m_element, m_parameters, m_translator, m_allocators, m_relative_level);
592   Вызывает rtree::apply_visitor(lins_v, *m_root)
594   Если ( !lins_v.result_elements.empty() )
596     Вызывает recursive_reinsert(lins_v.result_elements, lins_v.result_relative_level)
599 Иначе
601   Объявляет — visitors::insert<Element, MembersHolder, insert_default_tag> ins_v( m_root, m_leafs_level, m_element, m_parameters, m_translator, m_allocators, m_relative_level);
604   Вызывает rtree::apply_visitor(ins_v, *m_root)
```

<a id="sym-1653628"></a>

## boost::geometry::index::detail::rtree::visitors::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 608 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::operator ()(leaf & n)
```

AST · строки 608–631

```
610 Вызывает boost::ignore_unused(n)
611 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n == &rtree::get<leaf>(*m_root), "current node should be the root")
614 Если ( m_parameters.get_reinserted_elements() > 0 )
616   Объявляет — rstar::level_insert<0, Element, MembersHolder> lins_v( m_root, m_leafs_level, m_element, m_parameters, m_translator, m_allocators, m_relative_level);
619   Вызывает rtree::apply_visitor(lins_v, *m_root)
622   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(lins_v.result_elements.empty(), "unexpected state")
624 Иначе
626   Объявляет — visitors::insert<Element, MembersHolder, insert_default_tag> ins_v( m_root, m_leafs_level, m_element, m_parameters, m_translator, m_allocators, m_relative_level);
629   Вызывает rtree::apply_visitor(ins_v, *m_root)
```

<a id="sym-1653629"></a>

## boost::geometry::index::detail::rtree::visitors::insert::recursive_reinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/insert.hpp, строка 635 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::recursive_reinsert(Elements & elements,size_t relative_level)
```

AST с фрагментами · строки 635–667

```
637 Операция — typedef typename Elements::value_type element_type;
640 Объявляет — typename Elements::reverse_iterator it = elements.rbegin();
641 Цикл — for ( ; it != elements.rend() ; ++it)
643   Объявляет — rstar::level_insert<1, element_type, MembersHolder> lins_v( m_root, m_leafs_level, *it, m_parameters, m_translator, m_allocators, relative_level);
646   Операция — BOOST_TRY { rtree::apply_visitor(lins_v, *m_root)
650 Вложенное определение — BOOST_CATCH(...)
657 Объявляет — BOOST_CATCH_END BOOST_GEOMETRY_INDEX_ASSERT(relative_level + 1 == lins_v.result_relative_level, "unexpected level");
662 Если ( lins_v.result_relative_level < m_leafs_level && !lins_v.result_elements.empty())
664   Вызывает recursive_reinsert(lins_v.result_elements, lins_v.result_relative_level)
```

<a id="sym-1653630"></a>

## boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::element_axis_corner_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 52 · function

```
boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::element_axis_corner_less(Translator const & tr,strategy_type const & strategy)
```

AST · строки 52–54

```
53 Инициализирует — : m_tr(tr), m_strategy(strategy)
54 Пустое тело функции.
```

<a id="sym-1653631"></a>

## boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 56 · function

```
bool boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::operator ()(Element const & e1,Element const & e2) const
```

AST · строки 56–62

```
58 Объявляет — indexable_type const& ind1 = rtree::element_indexable(e1, m_tr);
59 Объявляет — indexable_type const& ind2 = rtree::element_indexable(e2, m_tr);
60 Возвращает geometry::get<Corner, AxisIndex>(bounded_view_type(ind1, m_strategy)) < geometry::get<Corner, AxisIndex>(bounded_view_type(ind2, m_strategy))
```

<a id="sym-1653632"></a>

## boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::element_axis_corner_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 75 · function

```
boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::element_axis_corner_less(Translator const & tr,strategy_type const &)
```

AST · строки 75–77

```
76 Инициализирует — : m_tr(tr)
77 Пустое тело функции.
```

<a id="sym-1653633"></a>

## boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 79 · function

```
bool boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::operator ()(Element const & e1,Element const & e2) const
```

AST · строки 79–83

```
81 Возвращает geometry::get<Corner, AxisIndex>(rtree::element_indexable(e1, m_tr)) < geometry::get<Corner, AxisIndex>(rtree::element_indexable(e2, m_tr))
```

<a id="sym-1653634"></a>

## boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::element_axis_corner_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 95 · function

```
boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::element_axis_corner_less(Translator const & tr,strategy_type const &)
```

AST · строки 95–97

```
96 Инициализирует — : m_tr(tr)
97 Пустое тело функции.
```

<a id="sym-1653635"></a>

## boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 99 · function

```
bool boost::geometry::index::detail::rtree::rstar::element_axis_corner_less::operator ()(Element const & e1,Element const & e2) const
```

AST · строки 99–103

```
101 Возвращает geometry::get<AxisIndex>(rtree::element_indexable(e1, m_tr)) < geometry::get<AxisIndex>(rtree::element_indexable(e2, m_tr))
```

<a id="sym-1653636"></a>

## boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index_for_corner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 116 · function

```
void boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index_for_corner::apply(Elements const & elements,size_t & choosen_index,margin_type & sum_of_margins,content_type & smallest_overlap,content_type & smallest_content,Parameters const & parameters,Translator const & translator)
```

AST · строки 116–186

```
124 Операция — using element_type = typename Elements::value_type;
125 Операция — using indexable_type = typename rtree::element_indexable_type<element_type, Translator>::type;
126 Операция — using indexable_tag = tag_t<indexable_type>;
128 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(elements.size() == parameters.get_max_elements() + 1, "wrong number of elements")
130 Объявляет — typename index::detail::strategy_type<Parameters>::type const& strategy = index::detail::get_strategy(parameters);
134 Объявляет — Elements elements_copy(elements);
136 Объявляет — size_t const index_first = parameters.get_min_elements();
137 Объявляет — size_t const index_last = parameters.get_max_elements() - parameters.get_min_elements() + 2;
140 Объявляет — element_axis_corner_less < element_type, Parameters, Translator, indexable_tag, Corner, AxisIndex > elements_less(translator, strategy);
144 Вызывает std::sort(elements_copy.begin(), elements_copy.end(), elements_less)
155 Записывает в choosen_index значение index_first
156 Записывает в sum_of_margins значение 0
157 Записывает в smallest_overlap значение (std::numeric_limits<content_type>::max)()
158 Записывает в smallest_content значение (std::numeric_limits<content_type>::max)()
161 Цикл — for ( size_t i = index_first ; i < index_last ; ++i )
166   Объявляет — Box box1 = rtree::elements_box<Box>(elements_copy.begin(), elements_copy.begin() + i, translator, strategy);
168   Объявляет — Box box2 = rtree::elements_box<Box>(elements_copy.begin() + i, elements_copy.end(), translator, strategy);
171   Обновляет sum_of_margins операцией += с index::detail::comparable_margin(box1) + index::detail::comparable_margin(box2)
173   Объявляет — content_type ovl = index::detail::intersection_content(box1, box2, strategy);
174   Объявляет — content_type con = index::detail::content(box1) + index::detail::content(box2);
177   Если ( ovl < smallest_overlap || (ovl == smallest_overlap && con <= smallest_content) )
179     Записывает в choosen_index значение i
180     Записывает в smallest_overlap значение ovl
181     Записывает в smallest_content значение con
185 Вызывает ::boost::ignore_unused(parameters)
```

<a id="sym-1653637"></a>

## boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index_for_axis::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 202 · function

```
void boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index_for_axis::apply(Elements const & elements,size_t & choosen_corner,size_t & choosen_index,margin_type & sum_of_margins,content_type & smallest_overlap,content_type & smallest_content,Parameters const & parameters,Translator const & translator)
```

AST · строки 202–247

```
211 Объявляет — size_t index1 = 0;
212 Объявляет — margin_type som1 = 0;
213 Объявляет — content_type ovl1 = (std::numeric_limits<content_type>::max)();
214 Объявляет — content_type con1 = (std::numeric_limits<content_type>::max)();
216 Вызывает choose_split_axis_and_index_for_corner<Box, min_corner, AxisIndex> ::apply(elements, index1, som1, ovl1, con1, parameters, translator)
221 Объявляет — size_t index2 = 0;
222 Объявляет — margin_type som2 = 0;
223 Объявляет — content_type ovl2 = (std::numeric_limits<content_type>::max)();
224 Объявляет — content_type con2 = (std::numeric_limits<content_type>::max)();
226 Вызывает choose_split_axis_and_index_for_corner<Box, max_corner, AxisIndex> ::apply(elements, index2, som2, ovl2, con2, parameters, translator)
231 Записывает в sum_of_margins значение som1 + som2
233 Если ( ovl1 < ovl2 || (ovl1 == ovl2 && con1 <= con2) )
235   Записывает в choosen_corner значение min_corner
236   Записывает в choosen_index значение index1
237   Записывает в smallest_overlap значение ovl1
238   Записывает в smallest_content значение con1
240 Иначе
242   Записывает в choosen_corner значение max_corner
243   Записывает в choosen_index значение index2
244   Записывает в smallest_overlap значение ovl2
245   Записывает в smallest_content значение con2
```

<a id="sym-1653638"></a>

## boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index_for_axis::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 257 · function

```
void boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index_for_axis::apply(Elements const & elements,size_t & choosen_corner,size_t & choosen_index,margin_type & sum_of_margins,content_type & smallest_overlap,content_type & smallest_content,Parameters const & parameters,Translator const & translator)
```

AST · строки 257–272

```
266 Вызывает choose_split_axis_and_index_for_corner<Box, min_corner, AxisIndex> ::apply(elements, choosen_index, sum_of_margins, smallest_overlap, smallest_content, parameters, translator)
271 Записывает в choosen_corner значение min_corner
```

<a id="sym-1653639"></a>

## boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 284 · function

```
void boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index::apply(Elements const & elements,size_t & choosen_axis,size_t & choosen_corner,size_t & choosen_index,margin_type & smallest_sum_of_margins,content_type & smallest_overlap,content_type & smallest_content,Parameters const & parameters,Translator const & translator)
```

AST · строки 284–326

```
294 Операция — typedef typename rtree::element_indexable_type<typename Elements::value_type, Translator>::type element_indexable_type;
296 Вызывает choose_split_axis_and_index<Box, Dimension - 1> ::apply(elements, choosen_axis, choosen_corner, choosen_index, smallest_sum_of_margins, smallest_overlap, smallest_content, parameters, translator)
301 Объявляет — margin_type sum_of_margins = 0;
303 Объявляет — size_t corner = min_corner;
304 Объявляет — size_t index = 0;
306 Объявляет — content_type overlap_val = (std::numeric_limits<content_type>::max)();
307 Объявляет — content_type content_val = (std::numeric_limits<content_type>::max)();
309 Вызывает choose_split_axis_and_index_for_axis < Box, Dimension - 1, tag_t<element_indexable_type> >::apply(elements, corner, index, sum_of_margins, overlap_val, content_val, parameters, translator)
317 Если (sum_of_margins < smallest_sum_of_margins)
319   Записывает в choosen_axis значение Dimension - 1
320   Записывает в choosen_corner значение corner
321   Записывает в choosen_index значение index
322   Записывает в smallest_sum_of_margins значение sum_of_margins
323   Записывает в smallest_overlap значение overlap_val
324   Записывает в smallest_content значение content_val
```

<a id="sym-1653640"></a>

## boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 336 · function

```
void boost::geometry::index::detail::rtree::rstar::choose_split_axis_and_index::apply(Elements const & elements,size_t & choosen_axis,size_t & choosen_corner,size_t & choosen_index,margin_type & smallest_sum_of_margins,content_type & smallest_overlap,content_type & smallest_content,Parameters const & parameters,Translator const & translator)
```

AST · строки 336–357

```
346 Операция — using element_indexable_type = typename rtree::element_indexable_type<typename Elements::value_type, Translator>::type;
348 Записывает в choosen_axis значение 0
350 Вызывает choose_split_axis_and_index_for_axis < Box, 0, tag_t<element_indexable_type> >::apply(elements, choosen_corner, choosen_index, smallest_sum_of_margins, smallest_overlap, smallest_content, parameters, translator)
```

<a id="sym-1653641"></a>

## boost::geometry::index::detail::rtree::rstar::nth_element::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 367 · function

```
void boost::geometry::index::detail::rtree::rstar::nth_element::apply(Elements & elements,Parameters const & parameters,const size_t axis,const size_t index,Translator const & tr)
```

AST · строки 367–391

```
372 Если ( axis != I )
374   Вызывает nth_element<Corner, Dimension, I + 1>::apply(elements, parameters, axis, index, tr)
376 Иначе
378   Операция — using element_type = typename Elements::value_type;
379   Операция — using indexable_type = typename rtree::element_indexable_type<element_type, Translator>::type;
380   Операция — using indexable_tag = tag_t<indexable_type>;
382   Объявляет — typename index::detail::strategy_type<Parameters>::type strategy = index::detail::get_strategy(parameters);
385   Объявляет — element_axis_corner_less < element_type, Parameters, Translator, indexable_tag, Corner, I > less(tr, strategy);
389   Вызывает index::detail::nth_element(elements.begin(), elements.begin() + index, elements.end(), less)
```

<a id="sym-1653642"></a>

## boost::geometry::index::detail::rtree::rstar::nth_element::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 398 · function

```
void boost::geometry::index::detail::rtree::rstar::nth_element::apply(Elements &,Parameters const &,const size_t,const size_t,Translator const &)
```

AST · строки 398–400

```
400 Пустое тело функции.
```

<a id="sym-1653643"></a>

## boost::geometry::index::detail::rtree::redistribute_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/rstar/redistribute_elements.hpp, строка 423 · function

```
void boost::geometry::index::detail::rtree::redistribute_elements::apply(Node & n,Node & second_node,box_type & box1,box_type & box2,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST с фрагментами · строки 423–507

```
432 Операция — typedef typename rtree::elements_type<Node>::type elements_type;
433 Операция — typedef typename elements_type::value_type element_type;
435 Объявляет — elements_type & elements1 = rtree::elements(n);
436 Объявляет — elements_type & elements2 = rtree::elements(second_node);
440 Операция — typedef typename rtree::container_from_elements_type<elements_type, element_type>::type container_type;
442 Объявляет — container_type elements_copy(elements1.begin(), elements1.end());
443 Объявляет — container_type elements_backup(elements1.begin(), elements1.end());
445 Объявляет — size_t split_axis = 0;
446 Объявляет — size_t split_corner = 0;
447 Объявляет — size_t split_index = parameters.get_min_elements();
448 Объявляет — margin_type smallest_sum_of_margins = (std::numeric_limits<margin_type>::max)();
449 Объявляет — content_type smallest_overlap = (std::numeric_limits<content_type>::max)();
450 Объявляет — content_type smallest_content = (std::numeric_limits<content_type>::max)();
457 Вызывает rstar::choose_split_axis_and_index<box_type, dimension> ::apply(elements_copy, split_axis, split_corner, split_index, smallest_sum_of_margins, smallest_overlap, smallest_content, parameters, translator)
464 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(split_axis < dimension, "unexpected value")
465 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(split_corner == static_cast<size_t>(min_corner) || split_corner == static_cast<size_t>(max_corner), "unexpected value")
466 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(parameters.get_min_elements() <= split_index && split_index <= parameters.get_max_elements() - parameters.get_min_elements() + 1, "unexpected value")
469 Если ( split_corner == static_cast<size_t>(min_corner) )
471   Вызывает rstar::nth_element<min_corner, dimension> ::apply(elements_copy, parameters, split_axis, split_index, translator)
474 Иначе
476   Вызывает rstar::nth_element<max_corner, dimension> ::apply(elements_copy, parameters, split_axis, split_index, translator)
480 Операция — BOOST_TRY { typename index::detail::strategy_type<parameters_type>::type const& strategy = index::detail::get_strategy(parameters)
486 Вызывает elements1.assign(elements_copy.begin(), elements_copy.begin() + split_index)
487 Вызывает elements2.assign(elements_copy.begin() + split_index, elements_copy.end())
490 Записывает в box1 значение rtree::elements_box<box_type>(elements1.begin(), elements1.end(), translator, strategy)
492 Записывает в box2 значение rtree::elements_box<box_type>(elements2.begin(), elements2.end(), translator, strategy)
```

<a id="sym-1653644"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_boxes_ok::are_boxes_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_boxes_ok.hpp, строка 37 · function

```
boost::geometry::index::detail::rtree::utilities::visitors::are_boxes_ok::are_boxes_ok(parameters_type const & parameters,translator_type const & tr,bool exact_match)
```

AST · строки 37–39

```
38 Инициализирует — : result(false), m_parameters(parameters), m_tr(tr), m_is_root(true), m_exact_match(exact_match)
39 Пустое тело функции.
```

<a id="sym-1653645"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_boxes_ok::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_boxes_ok.hpp, строка 41 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::are_boxes_ok::operator ()(internal_node const & n)
```

AST · строки 41–78

```
43 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
44 Объявляет — elements_type const& elements = rtree::elements(n);
46 Если (elements.empty())
48   Записывает в result значение false
49   Завершает вызов без значения
52 Объявляет — box_type box_bckup = m_box;
53 Объявляет — bool is_root_bckup = m_is_root;
55 Записывает в m_is_root значение false
57 Цикл — for ( typename elements_type::const_iterator it = elements.begin(); it != elements.end() ; ++it)
60   Записывает в m_box значение it->first
62   Вызывает rtree::apply_visitor(*this, *it->second)
64   Если ( result == false )
65     Завершает вызов без значения
68 Записывает в m_box значение box_bckup
69 Записывает в m_is_root значение is_root_bckup
71 Объявляет — box_type box_exp = rtree::elements_box<box_type>(elements.begin(), elements.end(), m_tr, index::detail::get_strategy(m_parameters));
74 Если ( m_exact_match )
75   Записывает в result значение m_is_root || geometry::equals(box_exp, m_box)
76 Иначе
77   Записывает в result значение m_is_root || geometry::covered_by(box_exp, m_box)
```

<a id="sym-1653646"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_boxes_ok::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_boxes_ok.hpp, строка 80 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::are_boxes_ok::operator ()(leaf const & n)
```

AST · строки 80–104

```
82 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
83 Объявляет — elements_type const& elements = rtree::elements(n);
86 Если (!m_is_root)
88   Если ( elements.empty() )
90     Записывает в result значение false
91     Завершает вызов без значения
94   Объявляет — box_type box_exp = rtree::values_box<box_type>(elements.begin(), elements.end(), m_tr, index::detail::get_strategy(m_parameters));
97   Если ( m_exact_match )
98     Записывает в result значение geometry::equals(box_exp, m_box)
99   Иначе
100     Записывает в result значение geometry::covered_by(box_exp, m_box)
102 Иначе
103   Записывает в result значение true
```

<a id="sym-1653647"></a>

## boost::geometry::index::detail::rtree::utilities::are_boxes_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_boxes_ok.hpp, строка 119 · function

```
bool boost::geometry::index::detail::rtree::utilities::are_boxes_ok(Rtree const & tree,bool exact_match=true)
```

AST · строки 119–131

```
121 Операция — typedef utilities::view<Rtree> RTV;
122 Объявляет — RTV rtv(tree);
124 Объявляет — visitors::are_boxes_ok< typename RTV::members_holder > v(tree.parameters(), rtv.translator(), exact_match);
128 Вызывает rtv.apply_visitor(v)
130 Возвращает v.result
```

<a id="sym-1653648"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::are_counts_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_counts_ok.hpp, строка 36 · function

```
boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::are_counts_ok(parameters_type const & parameters,bool check_min=true)
```

AST · строки 36–41

```
37 Инициализирует — : result(true) , m_current_level(0) , m_parameters(parameters) , m_check_min(check_min)
41 Пустое тело функции.
```

<a id="sym-1653649"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_counts_ok.hpp, строка 43 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::operator ()(internal_node const & n)
```

AST · строки 43–67

```
45 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
46 Объявляет — elements_type const& elements = rtree::elements(n);
49 Если ( (elements.empty() && m_check_min) || !check_count(elements) )
52   Записывает в result значение false
53   Завершает вызов без значения
56 Объявляет — size_t current_level_backup = m_current_level;
57 Операция — ++m_current_level
59 Цикл — for ( typename elements_type::const_iterator it = elements.begin(); it != elements.end() && result == true ; ++it)
63   Вызывает rtree::apply_visitor(*this, *it->second)
66 Записывает в m_current_level значение current_level_backup
```

<a id="sym-1653650"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_counts_ok.hpp, строка 69 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::operator ()(leaf const & n)
```

AST · строки 69–80

```
71 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
72 Объявляет — elements_type const& elements = rtree::elements(n);
75 Если ( (m_current_level > 0 && elements.empty() && m_check_min) || !check_count(elements) )
78   Записывает в result значение false
```

<a id="sym-1653651"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::check_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_counts_ok.hpp, строка 86 · function

```
bool boost::geometry::index::detail::rtree::utilities::visitors::are_counts_ok::check_count(Elements const & elements)
```

AST · строки 86–92

```
89 Возвращает elements.size() <= m_parameters.get_max_elements() && ( elements.size() >= m_parameters.get_min_elements() || m_current_level == 0 || !m_check_min )
```

<a id="sym-1653652"></a>

## boost::geometry::index::detail::rtree::utilities::are_counts_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_counts_ok.hpp, строка 102 · function

```
bool boost::geometry::index::detail::rtree::utilities::are_counts_ok(Rtree const & tree,bool check_min=true)
```

AST · строки 102–114

```
104 Операция — typedef utilities::view<Rtree> RTV;
105 Объявляет — RTV rtv(tree);
107 Объявляет — visitors::are_counts_ok< typename RTV::members_holder > v(tree.parameters(), check_min);
111 Вызывает rtv.apply_visitor(v)
113 Возвращает v.result
```

<a id="sym-1653653"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_levels_ok::are_levels_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_levels_ok.hpp, строка 34 · function

```
boost::geometry::index::detail::rtree::utilities::visitors::are_levels_ok::are_levels_ok()
```

AST · строки 34–36

```
35 Инициализирует — : result(true), m_leafs_level((std::numeric_limits<size_t>::max)()), m_current_level(0)
36 Пустое тело функции.
```

<a id="sym-1653654"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_levels_ok::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_levels_ok.hpp, строка 38 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::are_levels_ok::operator ()(internal_node const & n)
```

AST · строки 38–62

```
40 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
41 Объявляет — elements_type const& elements = rtree::elements(n);
43 Если (elements.empty())
45   Записывает в result значение false
46   Завершает вызов без значения
49 Объявляет — size_t current_level_backup = m_current_level;
50 Операция — ++m_current_level
52 Цикл — for ( typename elements_type::const_iterator it = elements.begin(); it != elements.end() ; ++it)
55   Вызывает rtree::apply_visitor(*this, *it->second)
57   Если ( result == false )
58     Завершает вызов без значения
61 Записывает в m_current_level значение current_level_backup
```

<a id="sym-1653655"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::are_levels_ok::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_levels_ok.hpp, строка 64 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::are_levels_ok::operator ()(leaf const & n)
```

AST · строки 64–84

```
66 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
67 Объявляет — elements_type const& elements = rtree::elements(n);
70 Если (0 < m_current_level && elements.empty())
72   Записывает в result значение false
73   Завершает вызов без значения
76 Если ( m_leafs_level == (std::numeric_limits<size_t>::max)() )
78   Записывает в m_leafs_level значение m_current_level
80 Иначе
80   Если ( m_leafs_level != m_current_level )
82     Записывает в result значение false
```

<a id="sym-1653656"></a>

## boost::geometry::index::detail::rtree::utilities::are_levels_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/are_levels_ok.hpp, строка 96 · function

```
bool boost::geometry::index::detail::rtree::utilities::are_levels_ok(Rtree const & tree)
```

AST · строки 96–108

```
98 Операция — typedef utilities::view<Rtree> RTV;
99 Объявляет — RTV rtv(tree);
101 Объявляет — visitors::are_levels_ok< typename RTV::members_holder > v;
105 Вызывает rtv.apply_visitor(v)
107 Возвращает v.result
```

<a id="sym-1653657"></a>

## boost::geometry::index::detail::utilities::dispatch::gl_draw_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 42 · function

```
void boost::geometry::index::detail::utilities::dispatch::gl_draw_point::apply(Point const & p,coordinate_type_t<Point> z)
```

AST · строки 42–55

```
44 Объявляет — coordinate_type_t<Point> const& x = geometry::get<0>(p);
45 Объявляет — coordinate_type_t<Point> const& y = geometry::get<1>(p);
49 Вызывает glBegin(GL_QUADS)
50 Вызывает glVertex3f(x+1, y, z)
51 Вызывает glVertex3f(x, y+1, z)
52 Вызывает glVertex3f(x-1, y, z)
53 Вызывает glVertex3f(x, y-1, z)
54 Вызывает glEnd()
```

<a id="sym-1653658"></a>

## boost::geometry::index::detail::utilities::dispatch::gl_draw_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 65 · function

```
void boost::geometry::index::detail::utilities::dispatch::gl_draw_box::apply(Box const & b,coordinate_type_t<Box> z)
```

AST · строки 65–73

```
67 Вызывает glBegin(GL_LINE_LOOP)
68 Вызывает glVertex3f(geometry::get<min_corner, 0>(b), geometry::get<min_corner, 1>(b), z)
69 Вызывает glVertex3f(geometry::get<max_corner, 0>(b), geometry::get<min_corner, 1>(b), z)
70 Вызывает glVertex3f(geometry::get<max_corner, 0>(b), geometry::get<max_corner, 1>(b), z)
71 Вызывает glVertex3f(geometry::get<min_corner, 0>(b), geometry::get<max_corner, 1>(b), z)
72 Вызывает glEnd()
```

<a id="sym-1653659"></a>

## boost::geometry::index::detail::utilities::dispatch::gl_draw_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 83 · function

```
void boost::geometry::index::detail::utilities::dispatch::gl_draw_segment::apply(Segment const & s,coordinate_type_t<Segment> z)
```

AST · строки 83–89

```
85 Вызывает glBegin(GL_LINES)
86 Вызывает glVertex3f(geometry::get<0, 0>(s), geometry::get<0, 1>(s), z)
87 Вызывает glVertex3f(geometry::get<1, 0>(s), geometry::get<1, 1>(s), z)
88 Вызывает glEnd()
```

<a id="sym-1653660"></a>

## boost::geometry::index::detail::utilities::gl_draw_indexable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 118 · function

```
void boost::geometry::index::detail::utilities::gl_draw_indexable(Indexable const & i,coordinate_type_t<Indexable> z)
```

AST · строки 118–125

```
120 Вызывает dispatch::gl_draw_indexable < Indexable, tag_t<Indexable> >::apply(i, z)
```

<a id="sym-1653661"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::gl_draw::gl_draw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 143 · function

```
boost::geometry::index::detail::rtree::utilities::visitors::gl_draw::gl_draw(translator_type const & t,size_t level_first=0,size_t level_last=(std::numeric_limits<size_t>::max)(),coordinate_type_t<box_type> z_coord_level_multiplier=1)
```

AST · строки 143–153

```
148 Инициализирует — : tr(t) , level_f(level_first) , level_l(level_last) , z_mul(z_coord_level_multiplier) , level(0)
153 Пустое тело функции.
```

<a id="sym-1653662"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::gl_draw::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 155 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::gl_draw::operator ()(internal_node const & n)
```

AST · строки 155–199

```
157 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
158 Объявляет — elements_type const& elements = rtree::elements(n);
160 Если ( level_f <= level )
162   Объявляет — size_t level_rel = level - level_f;
164   Если ( level_rel == 0 )
165     Вызывает glColor3f(0.75f, 0.0f, 0.0f)
166   Иначе
166     Если ( level_rel == 1 )
167       Вызывает glColor3f(0.0f, 0.75f, 0.0f)
168     Иначе
168       Если ( level_rel == 2 )
169         Вызывает glColor3f(0.0f, 0.0f, 0.75f)
170       Иначе
170         Если ( level_rel == 3 )
171           Вызывает glColor3f(0.75f, 0.75f, 0.0f)
172         Иначе
172           Если ( level_rel == 4 )
173             Вызывает glColor3f(0.75f, 0.0f, 0.75f)
174           Иначе
174             Если ( level_rel == 5 )
175               Вызывает glColor3f(0.0f, 0.75f, 0.75f)
176             Иначе
177               Вызывает glColor3f(0.5f, 0.5f, 0.5f)
179   Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
182     Вызывает detail::utilities::gl_draw_indexable(it->first, level_rel * z_mul)
186 Объявляет — size_t level_backup = level;
187 Операция — ++level
189 Если ( level < level_l )
191   Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
194     Вызывает rtree::apply_visitor(*this, *it->second)
198 Записывает в level значение level_backup
```

<a id="sym-1653663"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::gl_draw::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 201 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::gl_draw::operator ()(leaf const & n)
```

AST · строки 201–218

```
203 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
204 Объявляет — elements_type const& elements = rtree::elements(n);
206 Если ( level_f <= level )
208   Объявляет — size_t level_rel = level - level_f;
210   Вызывает glColor3f(0.25f, 0.25f, 0.25f)
212   Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
215     Вызывает detail::utilities::gl_draw_indexable(tr(*it), level_rel * z_mul)
```

<a id="sym-1653664"></a>

## boost::geometry::index::detail::rtree::utilities::gl_draw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/gl_draw.hpp, строка 231 · function

```
void boost::geometry::index::detail::rtree::utilities::gl_draw(Rtree const & tree,size_t level_first=0,size_t level_last=(std::numeric_limits<size_t>::max)(),coordinate_type_t<typename Rtree::bounds_type> z_coord_level_multiplier=1)
```

AST · строки 231–251

```
237 Операция — typedef utilities::view<Rtree> RTV;
238 Объявляет — RTV rtv(tree);
240 Если ( !tree.empty() )
242   Вызывает glColor3f(0.75f, 0.75f, 0.75f)
243   Вызывает detail::utilities::gl_draw_indexable(tree.bounds(), 0)
246 Объявляет — visitors::gl_draw< typename RTV::members_holder > gl_draw_v(rtv.translator(), level_first, level_last, z_coord_level_multiplier);
250 Вызывает rtv.apply_visitor(gl_draw_v)
```

<a id="sym-1653665"></a>

## boost::geometry::index::detail::utilities::dispatch::print_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 42 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_point::apply(std::ostream & os,Point const & p)
```

AST · строки 42–47

```
44 Вызывает print_point<Point, Dimension - 1>::apply(os, p)
46 Операция — os << ", " << geometry::get<Dimension - 1>(p)
```

<a id="sym-1653666"></a>

## boost::geometry::index::detail::utilities::dispatch::print_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 53 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_point::apply(std::ostream & os,Point const & p)
```

AST · строки 53–56

```
55 Операция — os << geometry::get<0>(p)
```

<a id="sym-1653667"></a>

## boost::geometry::index::detail::utilities::dispatch::print_corner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 64 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_corner::apply(std::ostream & os,Box const & b)
```

AST · строки 64–69

```
66 Вызывает print_corner<Box, Corner, Dimension - 1>::apply(os, b)
68 Операция — os << ", " << geometry::get<Corner, Dimension - 1>(b)
```

<a id="sym-1653668"></a>

## boost::geometry::index::detail::utilities::dispatch::print_corner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 75 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_corner::apply(std::ostream & os,Box const & b)
```

AST · строки 75–78

```
77 Операция — os << geometry::get<Corner, 0>(b)
```

<a id="sym-1653669"></a>

## boost::geometry::index::detail::utilities::dispatch::print_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 94 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_indexable::apply(std::ostream & os,Indexable const & i)
```

AST · строки 94–101

```
96 Операция — os << '('
97 Вызывает print_corner<Indexable, min_corner, dimension>::apply(os, i)
98 Операция — os << ")x("
99 Вызывает print_corner<Indexable, max_corner, dimension>::apply(os, i)
100 Операция — os << ')'
```

<a id="sym-1653670"></a>

## boost::geometry::index::detail::utilities::dispatch::print_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 109 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_indexable::apply(std::ostream & os,Indexable const & i)
```

AST · строки 109–114

```
111 Операция — os << '('
112 Вызывает print_point<Indexable, dimension>::apply(os, i)
113 Операция — os << ')'
```

<a id="sym-1653671"></a>

## boost::geometry::index::detail::utilities::dispatch::print_indexable::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 122 · function

```
void boost::geometry::index::detail::utilities::dispatch::print_indexable::apply(std::ostream & os,Indexable const & i)
```

AST · строки 122–129

```
124 Операция — os << '('
125 Вызывает print_corner<Indexable, 0, dimension>::apply(os, i)
126 Операция — os << ")-("
127 Вызывает print_corner<Indexable, 1, dimension>::apply(os, i)
128 Операция — os << ')'
```

<a id="sym-1653672"></a>

## boost::geometry::index::detail::utilities::print_indexable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 135 · function

```
void boost::geometry::index::detail::utilities::print_indexable(std::ostream & os,Indexable const & i)
```

AST · строки 135–142

```
137 Вызывает dispatch::print_indexable < Indexable, tag_t<Indexable> >::apply(os, i)
```

<a id="sym-1653673"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::print::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 159 · function

```
boost::geometry::index::detail::rtree::utilities::visitors::print::print(std::ostream & o,translator_type const & t)
```

AST · строки 159–161

```
160 Инициализирует — : os(o), tr(t), level(0)
161 Пустое тело функции.
```

<a id="sym-1653674"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 163 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::print::operator ()(internal_node const & n)
```

AST · строки 163–188

```
165 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
166 Объявляет — elements_type const& elements = rtree::elements(n);
168 Операция — spaces(level) << "INTERNAL NODE - L:" << level << " Ch:" << elements.size() << " @:" << &n << '\n'
170 Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
173   Вызывает spaces(level)
174   Вызывает detail::utilities::print_indexable(os, it->first)
175   Операция — os << " ->" << it->second << '\n'
178 Объявляет — size_t level_backup = level;
179 Операция — ++level
181 Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
184   Вызывает rtree::apply_visitor(*this, *it->second)
187 Записывает в level значение level_backup
```

<a id="sym-1653675"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 190 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::print::operator ()(leaf const & n)
```

AST · строки 190–203

```
192 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
193 Объявляет — elements_type const& elements = rtree::elements(n);
195 Операция — spaces(level) << "LEAF - L:" << level << " V:" << elements.size() << " @:" << &n << '\n'
196 Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
199   Вызывает spaces(level)
200   Вызывает detail::utilities::print_indexable(os, tr(*it))
201   Операция — os << '\n'
```

<a id="sym-1653676"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::print::spaces

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 205 · function

```
std::ostream & boost::geometry::index::detail::rtree::utilities::visitors::print::spaces(size_t level)
```

Границы Ctags · строки 205–210

```
207 Цикл — for ( size_t i = 0 ; i < 2 * level ; ++i )
208   Операция — os << ' '
209 Возвращает os
```

<a id="sym-1653677"></a>

## boost::geometry::index::detail::rtree::utilities::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/print.hpp, строка 221 · function

```
void boost::geometry::index::detail::rtree::utilities::print(std::ostream & os,Rtree const & tree)
```

AST · строки 221–230

```
223 Операция — typedef utilities::view<Rtree> RTV;
224 Объявляет — RTV rtv(tree);
226 Объявляет — visitors::print< typename RTV::members_holder > print_v(os, rtv.translator());
229 Вызывает rtv.apply_visitor(print_v)
```

<a id="sym-1653678"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::statistics::statistics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/statistics.hpp, строка 38 · function

```
boost::geometry::index::detail::rtree::utilities::visitors::statistics::statistics()
```

AST · строки 38–46

```
39 Инициализирует — : level(0) , levels(1) // count root , nodes(0) , leaves(0) , values(0) , values_min(0) , values_max(0)
46 Пустое тело функции.
```

<a id="sym-1653679"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::statistics::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/statistics.hpp, строка 48 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::statistics::operator ()(internal_node const & n)
```

AST · строки 48–67

```
50 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
51 Объявляет — elements_type const& elements = rtree::elements(n);
53 Операция — ++nodes
55 Объявляет — size_t const level_backup = level;
56 Операция — ++level
58 Обновляет levels операцией += с level++ > levels ? 1 : 0
60 Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
63   Вызывает rtree::apply_visitor(*this, *it->second)
66 Записывает в level значение level_backup
```

<a id="sym-1653680"></a>

## boost::geometry::index::detail::rtree::utilities::visitors::statistics::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/statistics.hpp, строка 69 · function

```
void boost::geometry::index::detail::rtree::utilities::visitors::statistics::operator ()(leaf const & n)
```

AST · строки 69–81

```
71 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
72 Объявляет — elements_type const& elements = rtree::elements(n);
74 Операция — ++leaves
76 Объявляет — std::size_t const v = elements.size();
78 Записывает в values_min значение (std::min)(values_min == 0 ? v : values_min, v)
79 Записывает в values_max значение (std::max)(values_max, v)
80 Обновляет values операцией += с v
```

<a id="sym-1653681"></a>

## boost::geometry::index::detail::rtree::utilities::statistics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/statistics.hpp, строка 96 · function

```
std::tuple<std::size_t,std::size_t,std::size_t,std::size_t,std::size_t,std::size_t> boost::geometry::index::detail::rtree::utilities::statistics(Rtree const & tree)
```

AST · строки 96–108

```
98 Операция — typedef utilities::view<Rtree> RTV;
99 Объявляет — RTV rtv(tree);
101 Объявляет — visitors::statistics< typename RTV::members_holder > stats_v;
105 Вызывает rtv.apply_visitor(stats_v)
107 Возвращает std::make_tuple(stats_v.levels, stats_v.nodes, stats_v.leaves, stats_v.values, stats_v.values_min, stats_v.values_max)
```

<a id="sym-1653682"></a>

## boost::geometry::index::detail::rtree::utilities::view::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/view.hpp, строка 36 · function

```
boost::geometry::index::detail::rtree::utilities::view::view(Rtree const & rt)
```

AST · строки 36–36

```
36 Инициализирует — : m_rtree(rt)
36 Пустое тело функции.
```

<a id="sym-1653683"></a>

## boost::geometry::index::detail::rtree::utilities::view::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/view.hpp, строка 39 · function

```
void boost::geometry::index::detail::rtree::utilities::view::apply_visitor(Visitor & vis) const
```

Передаёт управление m_rtree.apply_visitor с аргументами vis. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает m_rtree.apply_visitor(vis)
```

<a id="sym-1653684"></a>

## boost::geometry::index::detail::rtree::utilities::view::translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/view.hpp, строка 45 · function

```
translator_type boost::geometry::index::detail::rtree::utilities::view::translator() const
```

Возвращает результат m_rtree.translator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает m_rtree.translator()
```

<a id="sym-1653685"></a>

## boost::geometry::index::detail::rtree::utilities::view::depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/view.hpp, строка 51 · function

```
size_type boost::geometry::index::detail::rtree::utilities::view::depth() const
```

Возвращает результат m_rtree.depth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает m_rtree.depth()
```

<a id="sym-1653686"></a>

## boost::geometry::index::detail::rtree::utilities::view::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/view.hpp, строка 57 · prototype

```
boost::geometry::index::detail::rtree::utilities::view::view(view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653687"></a>

## boost::geometry::index::detail::rtree::utilities::view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/utilities/view.hpp, строка 58 · prototype

```
view & boost::geometry::index::detail::rtree::utilities::view::operator =(view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653688"></a>

## boost::geometry::index::detail::rtree::visitors::children_box::children_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/children_box.hpp, строка 38 · function

```
boost::geometry::index::detail::rtree::visitors::children_box::children_box(box_type & result,parameters_type const & parameters,translator_type const & tr)
```

AST · строки 38–42

```
41 Инициализирует — : m_result(result), m_parameters(parameters), m_tr(tr)
42 Пустое тело функции.
```

<a id="sym-1653689"></a>

## boost::geometry::index::detail::rtree::visitors::children_box::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/children_box.hpp, строка 44 · function

```
void boost::geometry::index::detail::rtree::visitors::children_box::operator ()(internal_node const & n)
```

AST · строки 44–51

```
46 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
47 Объявляет — elements_type const& elements = rtree::elements(n);
49 Записывает в m_result значение rtree::elements_box<box_type>(elements.begin(), elements.end(), m_tr, index::detail::get_strategy(m_parameters))
```

<a id="sym-1653690"></a>

## boost::geometry::index::detail::rtree::visitors::children_box::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/children_box.hpp, строка 53 · function

```
void boost::geometry::index::detail::rtree::visitors::children_box::operator ()(leaf const & n)
```

AST · строки 53–60

```
55 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
56 Объявляет — elements_type const& elements = rtree::elements(n);
58 Записывает в m_result значение rtree::values_box<box_type>(elements.begin(), elements.end(), m_tr, index::detail::get_strategy(m_parameters))
```

<a id="sym-1653691"></a>

## boost::geometry::index::detail::rtree::visitors::copy::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/copy.hpp, строка 38 · function

```
boost::geometry::index::detail::rtree::visitors::copy::copy(allocators_type & allocators)
```

AST · строки 38–41

```
39 Инициализирует — : result(0) , m_allocators(allocators)
41 Пустое тело функции.
```

<a id="sym-1653692"></a>

## boost::geometry::index::detail::rtree::visitors::copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/copy.hpp, строка 43 · function

```
void boost::geometry::index::detail::rtree::visitors::copy::operator ()(internal_node & n)
```

AST · строки 43–68

```
45 Объявляет — node_pointer raw_new_node = rtree::create_node<allocators_type, internal_node>::apply(m_allocators);
46 Объявляет — subtree_destroyer new_node(raw_new_node, m_allocators);
48 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
49 Объявляет — elements_type & elements = rtree::elements(n);
51 Объявляет — elements_type & elements_dst = rtree::elements(rtree::get<internal_node>(*new_node));
53 Цикл — for (typename elements_type::iterator it = elements.begin(); it != elements.end(); ++it)
56   Вызывает rtree::apply_visitor(*this, *it->second)
59   Объявляет — subtree_destroyer auto_result(result, m_allocators);
61   Вызывает elements_dst.push_back( rtree::make_ptr_pair(it->first, result) )
63   Вызывает auto_result.release()
66 Записывает в result значение new_node.get()
67 Вызывает new_node.release()
```

<a id="sym-1653693"></a>

## boost::geometry::index::detail::rtree::visitors::copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/copy.hpp, строка 70 · function

```
void boost::geometry::index::detail::rtree::visitors::copy::operator ()(leaf & l)
```

AST · строки 70–88

```
72 Объявляет — node_pointer raw_new_node = rtree::create_node<allocators_type, leaf>::apply(m_allocators);
73 Объявляет — subtree_destroyer new_node(raw_new_node, m_allocators);
75 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
76 Объявляет — elements_type & elements = rtree::elements(l);
78 Объявляет — elements_type & elements_dst = rtree::elements(rtree::get<leaf>(*new_node));
80 Цикл — for (typename elements_type::iterator it = elements.begin(); it != elements.end(); ++it)
83   Вызывает elements_dst.push_back(*it)
86 Записывает в result значение new_node.get()
87 Вызывает new_node.release()
```

<a id="sym-1653694"></a>

## boost::geometry::index::detail::rtree::visitors::count_helper::indexable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 33 · function

```
Translator::result_type boost::geometry::index::detail::rtree::visitors::count_helper::indexable(Indexable const & i,Translator const &)
```

AST · строки 33–36

```
35 Возвращает i
```

<a id="sym-1653695"></a>

## boost::geometry::index::detail::rtree::visitors::count_helper::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 38 · function

```
bool boost::geometry::index::detail::rtree::visitors::count_helper::equals(Indexable const & i,Value const & v,Translator const & tr,Strategy const & s)
```

AST · строки 38–41

```
40 Возвращает index::detail::equals<Indexable>::apply(i, tr(v), s)
```

<a id="sym-1653696"></a>

## boost::geometry::index::detail::rtree::visitors::count_helper::indexable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 48 · function

```
Translator::result_type boost::geometry::index::detail::rtree::visitors::count_helper::indexable(Value const & v,Translator const & tr)
```

Возвращает результат tr с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает tr(v)
```

<a id="sym-1653697"></a>

## boost::geometry::index::detail::rtree::visitors::count_helper::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 53 · function

```
bool boost::geometry::index::detail::rtree::visitors::count_helper::equals(Value const & v1,Value const & v2,Translator const & tr,Strategy const & s)
```

Возвращает результат tr.equals с аргументами v1, v2, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает tr.equals(v1, v2, s)
```

<a id="sym-1653698"></a>

## boost::geometry::index::detail::rtree::visitors::count::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 73 · function

```
boost::geometry::index::detail::rtree::visitors::count::count(ValueOrIndexable const & vori,parameters_type const & parameters,translator_type const & t)
```

AST · строки 73–75

```
74 Инициализирует — : value_or_indexable(vori), m_parameters(parameters), tr(t), found_count(0)
75 Пустое тело функции.
```

<a id="sym-1653699"></a>

## boost::geometry::index::detail::rtree::visitors::count::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 77 · function

```
void boost::geometry::index::detail::rtree::visitors::count::operator ()(internal_node const & n)
```

AST · строки 77–93

```
79 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
80 Объявляет — elements_type const& elements = rtree::elements(n);
83 Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
86   Если ( index::detail::covered_by_bounds(count_help::indexable(value_or_indexable, tr), it->first, index::detail::get_strategy(m_parameters)) )
90     Вызывает rtree::apply_visitor(*this, *it->second)
```

<a id="sym-1653700"></a>

## boost::geometry::index::detail::rtree::visitors::count::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/count.hpp, строка 95 · function

```
void boost::geometry::index::detail::rtree::visitors::count::operator ()(leaf const & n)
```

AST · строки 95–111

```
97 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
98 Объявляет — elements_type const& elements = rtree::elements(n);
101 Цикл — for (typename elements_type::const_iterator it = elements.begin(); it != elements.end(); ++it)
105   Если ( count_help::equals(value_or_indexable, *it, tr, index::detail::get_strategy(m_parameters)) )
108     Операция — ++found_count
```

<a id="sym-1653701"></a>

## boost::geometry::index::detail::rtree::visitors::destroy::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/destroy.hpp, строка 39 · function

```
boost::geometry::index::detail::rtree::visitors::destroy::destroy(node_pointer node,allocators_type & allocators)
```

AST · строки 39–42

```
40 Инициализирует — : m_current_node(node) , m_allocators(allocators)
42 Пустое тело функции.
```

<a id="sym-1653702"></a>

## boost::geometry::index::detail::rtree::visitors::destroy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/destroy.hpp, строка 44 · function

```
void boost::geometry::index::detail::rtree::visitors::destroy::operator ()(internal_node & n)
```

AST · строки 44–62

```
46 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n == &rtree::get<internal_node>(*m_current_node), "invalid pointers")
48 Объявляет — node_pointer node_to_destroy = m_current_node;
50 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
51 Объявляет — elements_type & elements = rtree::elements(n);
53 Цикл — for (typename elements_type::iterator it = elements.begin(); it != elements.end(); ++it)
56   Записывает в m_current_node значение it->second
57   Вызывает rtree::apply_visitor(*this, *m_current_node)
58   Записывает в it->second значение 0
61 Вызывает rtree::destroy_node<allocators_type, internal_node>::apply(m_allocators, node_to_destroy)
```

<a id="sym-1653703"></a>

## boost::geometry::index::detail::rtree::visitors::destroy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/destroy.hpp, строка 64 · function

```
void boost::geometry::index::detail::rtree::visitors::destroy::operator ()(leaf & l)
```

AST · строки 64–70

```
66 Вызывает boost::ignore_unused(l)
67 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&l == &rtree::get<leaf>(*m_current_node), "invalid pointers")
69 Вызывает rtree::destroy_node<allocators_type, leaf>::apply(m_allocators, m_current_node)
```

<a id="sym-1653704"></a>

## boost::geometry::index::detail::rtree::visitors::destroy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/destroy.hpp, строка 72 · function

```
void boost::geometry::index::detail::rtree::visitors::destroy::apply(node_pointer node,allocators_type & allocators)
```

AST · строки 72–76

```
74 Объявляет — destroy v(node, allocators);
75 Вызывает rtree::apply_visitor(v, *node)
```

<a id="sym-1653705"></a>

## boost::geometry::index::detail::rtree::visitors::pair_first_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 37 · function

```
bool boost::geometry::index::detail::rtree::visitors::pair_first_less::operator ()(std::pair<First,Second> const & p1,std::pair<First,Second> const & p2) const
```

Результат определяет оператор < для левого операнда p1.first и правого операнда p2.first.

AST · строки 37–41

```
40 Возвращает p1.first < p2.first
```

<a id="sym-1653706"></a>

## boost::geometry::index::detail::rtree::visitors::pair_first_greater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 47 · function

```
bool boost::geometry::index::detail::rtree::visitors::pair_first_greater::operator ()(std::pair<First,Second> const & p1,std::pair<First,Second> const & p2) const
```

Результат определяет оператор > для левого операнда p1.first и правого операнда p2.first.

AST · строки 47–51

```
50 Возвращает p1.first > p2.first
```

<a id="sym-1653707"></a>

## boost::geometry::index::detail::rtree::visitors::priority_dequeue::priority_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 57 · prototype

```
boost::geometry::index::detail::rtree::visitors::priority_dequeue::priority_dequeue()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653708"></a>

## boost::geometry::index::detail::rtree::visitors::priority_queue::priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 71 · prototype

```
boost::geometry::index::detail::rtree::visitors::priority_queue::priority_queue()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1653709"></a>

## boost::geometry::index::detail::rtree::visitors::priority_queue::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 76 · function

```
void boost::geometry::index::detail::rtree::visitors::priority_queue::clear()
```

Передаёт управление this->c.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает this->c.clear()
```

<a id="sym-1653710"></a>

## boost::geometry::index::detail::rtree::visitors::branch_data_comp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 85 · function

```
bool boost::geometry::index::detail::rtree::visitors::branch_data_comp::operator ()(BranchData const & b1,BranchData const & b2) const
```

AST · строки 85–88

```
87 Возвращает b1.distance > b2.distance || (b1.distance == b2.distance && b1.reverse_level > b2.reverse_level)
```

<a id="sym-1653711"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_result::distance_query_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 99 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query_result::distance_query_result(size_type k)
```

AST · строки 99–103

```
100 Инициализирует — : m_count(k)
102 Вызывает m_neighbors.reserve(m_count)
```

<a id="sym-1653712"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_result::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 106 · function

```
void boost::geometry::index::detail::rtree::visitors::distance_query_result::store(DistanceType const & distance,const Value * value_ptr)
```

AST · строки 106–124

```
108 Если (m_neighbors.size() < m_count)
110   Вызывает m_neighbors.push_back(std::make_pair(distance, value_ptr))
112   Если (m_neighbors.size() == m_count)
114     Вызывает std::make_heap(m_neighbors.begin(), m_neighbors.end(), pair_first_less())
117 Иначе
117   Если (distance < m_neighbors.front().first)
119     Вызывает std::pop_heap(m_neighbors.begin(), m_neighbors.end(), pair_first_less())
120     Записывает в m_neighbors.back().first значение distance
121     Записывает в m_neighbors.back().second значение value_ptr
122     Вызывает std::push_heap(m_neighbors.begin(), m_neighbors.end(), pair_first_less())
```

<a id="sym-1653713"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_result::ignore_branch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 127 · function

```
bool boost::geometry::index::detail::rtree::visitors::distance_query_result::ignore_branch(DistanceType const & distance) const
```

AST · строки 127–131

```
129 Возвращает m_neighbors.size() == m_count && m_neighbors.front().first <= distance
```

<a id="sym-1653714"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_result::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 134 · function

```
size_type boost::geometry::index::detail::rtree::visitors::distance_query_result::finish(OutIt out_it) const
```

AST · строки 134–143

```
136 Перебор — for (auto const& p : m_neighbors)
138   Записывает в *out_it значение *(p.second)
139   Операция — ++out_it
142 Возвращает m_neighbors.size()
```

<a id="sym-1653715"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_result::max_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 145 · function

```
size_type boost::geometry::index::detail::rtree::visitors::distance_query_result::max_count() const
```

AST · строки 145–148

```
147 Возвращает m_count
```

<a id="sym-1653716"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::branch_data::branch_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 189 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query::branch_data::branch_data(node_distance_type d,size_type rl,node_pointer p)
```

AST · строки 189–191

```
190 Инициализирует — : distance(d), reverse_level(rl), ptr(p)
191 Пустое тело функции.
```

<a id="sym-1653717"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::distance_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 200 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query::distance_query(MembersHolder const & members,Predicates const & pred)
```

AST · строки 200–208

```
201 Инициализирует — : m_tr(members.translator()) , m_strategy(index::detail::get_strategy(members.parameters())) , m_pred(pred)
205 Вызывает m_neighbors.reserve((std::min)(members.values_count, size_type(max_count())))
```

<a id="sym-1653718"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 211 · function

```
size_type boost::geometry::index::detail::rtree::visitors::distance_query::apply(MembersHolder const & members,OutIter out_it)
```

Возвращает результат apply с аргументами members.root, members.leafs_level, out_it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает apply(members.root, members.leafs_level, out_it)
```

<a id="sym-1653719"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 218 · function

```
size_type boost::geometry::index::detail::rtree::visitors::distance_query::apply(node_pointer ptr,size_type reverse_level,OutIter out_it)
```

AST · строки 218–286

```
220 Операция — namespace id = index::detail;
222 Если (max_count() <= 0)
224   Возвращает 0
227 Цикл — for (;;)
229   Если (reverse_level > 0)
231     Объявляет — internal_node& n = rtree::get<internal_node>(*ptr);
233     Перебор — for (auto const& p : rtree::elements(n))
235       Объявляет — node_distance_type node_distance;
238       Если (id::predicates_check<id::bounds_tag>(m_pred, 0, p.first, m_strategy) // and if distance is ok && calculate_node_distance::apply(predicate(), p.first, m_strategy, node_distance) // and if current node is closer than the furthest neighbor && ! ignore_branch(node_distance))
245         Вызывает m_branches.push(branch_data(node_distance, reverse_level - 1, p.second))
249   Иначе
251     Объявляет — leaf& n = rtree::get<leaf>(*ptr);
253     Перебор — for (auto const& v : rtree::elements(n))
255       Объявляет — value_distance_type value_distance;
258       Если (id::predicates_check<id::value_tag>(m_pred, v, m_tr(v), m_strategy) // and if distance is ok && calculate_value_distance::apply(predicate(), m_tr(v), m_strategy, value_distance))
263         Вызывает store_value(value_distance, boost::addressof(v))
268   Если (m_branches.empty() || ignore_branch(m_branches.top().distance))
271     Выходит из ближайшего цикла или switch — break;
274   Записывает в ptr значение m_branches.top().ptr
275   Записывает в reverse_level значение m_branches.top().reverse_level
276   Вызывает m_branches.pop()
279 Перебор — for (auto const& p : m_neighbors)
281   Записывает в *out_it значение *(p.second)
282   Операция — ++out_it
285 Возвращает m_neighbors.size()
```

<a id="sym-1653720"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::ignore_branch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 288 · function

```
bool boost::geometry::index::detail::rtree::visitors::distance_query::ignore_branch(node_distance_type const & node_distance) const
```

AST · строки 288–292

```
290 Возвращает m_neighbors.size() == max_count() && m_neighbors.front().first <= node_distance
```

<a id="sym-1653721"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::store_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 294 · function

```
void boost::geometry::index::detail::rtree::visitors::distance_query::store_value(value_distance_type value_distance,const value_type * value_ptr)
```

AST · строки 294–311

```
296 Если (m_neighbors.size() < max_count())
298   Вызывает m_neighbors.push_back(std::make_pair(value_distance, value_ptr))
300   Если (m_neighbors.size() == max_count())
302     Вызывает std::make_heap(m_neighbors.begin(), m_neighbors.end(), pair_first_less())
305 Иначе
305   Если (value_distance < m_neighbors.front().first)
307     Вызывает std::pop_heap(m_neighbors.begin(), m_neighbors.end(), pair_first_less())
308     Записывает в m_neighbors.back() значение std::make_pair(value_distance, value_ptr)
309     Вызывает std::push_heap(m_neighbors.begin(), m_neighbors.end(), pair_first_less())
```

<a id="sym-1653722"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::max_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 313 · function

```
std::size_t boost::geometry::index::detail::rtree::visitors::distance_query::max_count() const
```

AST · строки 313–316

```
315 Возвращает nearest_predicate_access::get(m_pred).count
```

<a id="sym-1653723"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 318 · function

```
nearest_predicate_type const & boost::geometry::index::detail::rtree::visitors::distance_query::predicate() const
```

Возвращает результат nearest_predicate_access::get с аргументами m_pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–321

```
320 Возвращает nearest_predicate_access::get(m_pred)
```

<a id="sym-1653724"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::branch_data::branch_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 372 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query_incremental::branch_data::branch_data(node_distance_type d,size_type rl,node_pointer p)
```

AST · строки 372–374

```
373 Инициализирует — : distance(d), reverse_level(rl), ptr(p)
374 Пустое тело функции.
```

<a id="sym-1653725"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::distance_query_incremental

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 383 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query_incremental::distance_query_incremental()
```

AST · строки 383–389

```
384 Инициализирует — : m_tr(nullptr) // , m_strategy() // , m_pred() , m_neighbors_count(0) , m_neighbor_ptr(nullptr)
389 Пустое тело функции.
```

<a id="sym-1653726"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::distance_query_incremental

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 391 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query_incremental::distance_query_incremental(Predicates const & pred)
```

AST · строки 391–397

```
392 Инициализирует — : m_tr(nullptr) // , m_strategy() , m_pred(pred) , m_neighbors_count(0) , m_neighbor_ptr(nullptr)
397 Пустое тело функции.
```

<a id="sym-1653727"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::distance_query_incremental

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 399 · function

```
boost::geometry::index::detail::rtree::visitors::distance_query_incremental::distance_query_incremental(MembersHolder const & members,Predicates const & pred)
```

AST · строки 399–405

```
400 Инициализирует — : m_tr(::boost::addressof(members.translator())) , m_strategy(index::detail::get_strategy(members.parameters())) , m_pred(pred) , m_neighbors_count(0) , m_neighbor_ptr(nullptr)
405 Пустое тело функции.
```

<a id="sym-1653728"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 407 · function

```
const_reference boost::geometry::index::detail::rtree::visitors::distance_query_incremental::dereference() const
```

AST · строки 407–410

```
409 Возвращает *m_neighbor_ptr
```

<a id="sym-1653729"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 412 · function

```
void boost::geometry::index::detail::rtree::visitors::distance_query_incremental::initialize(MembersHolder const & members)
```

AST · строки 412–419

```
414 Если (0 < max_count())
416   Вызывает apply(members.root, members.leafs_level)
417   Вызывает increment()
```

<a id="sym-1653730"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 421 · function

```
void boost::geometry::index::detail::rtree::visitors::distance_query_incremental::increment()
```

AST · строки 421–474

```
423 Цикл — for (;;)
425   Если (m_branches.empty())
428     Если (! m_neighbors.empty())
430       Записывает в m_neighbor_ptr значение m_neighbors.top().second
431       Операция — ++m_neighbors_count
432       Вызывает m_neighbors.pop_top()
434     Иначе
437       Записывает в m_neighbor_ptr значение nullptr
438       Записывает в m_neighbors_count значение max_count()
441     Завершает вызов без значения
443   Иначе
445     Объявляет — branch_data const& closest_branch = m_branches.top();
448     Если (! m_neighbors.empty() && m_neighbors.top().first <= closest_branch.distance )
450       Записывает в m_neighbor_ptr значение m_neighbors.top().second
451       Операция — ++m_neighbors_count
452       Вызывает m_neighbors.pop_top()
453       Завершает вызов без значения
456     Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_neighbors_count + m_neighbors.size() <= max_count(), "unexpected neighbors count")
459     Если (ignore_branch_or_value(closest_branch.distance))
461       Вызывает m_branches.clear()
462       Переходит к следующей итерации — continue;
464     Иначе
466       Объявляет — node_pointer ptr = closest_branch.ptr;
467       Объявляет — size_type reverse_level = closest_branch.reverse_level;
468       Вызывает m_branches.pop()
470       Вызывает apply(ptr, reverse_level)
```

<a id="sym-1653731"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 476 · function

```
bool boost::geometry::index::detail::rtree::visitors::distance_query_incremental::is_end() const
```

Результат определяет оператор == для левого операнда m_neighbor_ptr и правого операнда nullptr.

AST · строки 476–479

```
478 Возвращает m_neighbor_ptr == nullptr
```

<a id="sym-1653732"></a>

## boost::geometry::index::detail::rtree::visitors::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 481 · function

```
bool boost::geometry::index::detail::rtree::visitors::operator ==(distance_query_incremental const & l,distance_query_incremental const & r)
```

Результат определяет оператор == для левого операнда l.m_neighbors_count и правого операнда r.m_neighbors_count.

AST · строки 481–484

```
483 Возвращает l.m_neighbors_count == r.m_neighbors_count
```

<a id="sym-1653733"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 487 · function

```
void boost::geometry::index::detail::rtree::visitors::distance_query_incremental::apply(node_pointer ptr,size_type reverse_level)
```

AST · строки 487–542

```
489 Операция — namespace id = index::detail;
493 Если (reverse_level > 0)
495   Объявляет — internal_node& n = rtree::get<internal_node>(*ptr);
497   Перебор — for (auto const& p : rtree::elements(n))
499     Объявляет — node_distance_type node_distance;
502     Если (id::predicates_check<id::bounds_tag>(m_pred, 0, p.first, m_strategy) // and if distance is ok && calculate_node_distance::apply(predicate(), p.first, m_strategy, node_distance) // and if current node is closer than the furthest neighbor && ! ignore_branch_or_value(node_distance))
509       Вызывает m_branches.push(branch_data(node_distance, reverse_level - 1, p.second))
516 Иначе
518   Объявляет — leaf& n = rtree::get<leaf>(*ptr);
520   Перебор — for (auto const& v : rtree::elements(n))
522     Объявляет — value_distance_type value_distance;
525     Если (id::predicates_check<id::value_tag>(m_pred, v, (*m_tr)(v), m_strategy) // and if distance is ok && calculate_value_distance::apply(predicate(), (*m_tr)(v), m_strategy, value_distance) // and if current value is closer than the furthest neighbor && ! ignore_branch_or_value(value_distance))
532       Вызывает m_neighbors.push(std::make_pair(value_distance, boost::addressof(v)))
535       Если (m_neighbors_count + m_neighbors.size() > max_count())
537         Вызывает m_neighbors.pop_bottom()
```

<a id="sym-1653734"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::ignore_branch_or_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 545 · function

```
bool boost::geometry::index::detail::rtree::visitors::distance_query_incremental::ignore_branch_or_value(Distance const & distance)
```

AST · строки 545–549

```
547 Возвращает m_neighbors_count + m_neighbors.size() == max_count() && (m_neighbors.empty() || m_neighbors.bottom().first <= distance)
```

<a id="sym-1653735"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::max_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 551 · function

```
std::size_t boost::geometry::index::detail::rtree::visitors::distance_query_incremental::max_count() const
```

AST · строки 551–554

```
553 Возвращает nearest_predicate_access::get(m_pred).count
```

<a id="sym-1653736"></a>

## boost::geometry::index::detail::rtree::visitors::distance_query_incremental::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/distance_query.hpp, строка 556 · function

```
nearest_predicate_type const & boost::geometry::index::detail::rtree::visitors::distance_query_incremental::predicate() const
```

Возвращает результат nearest_predicate_access::get с аргументами m_pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 556–559

```
558 Возвращает nearest_predicate_access::get(m_pred)
```

<a id="sym-1653737"></a>

## boost::geometry::index::detail::rtree::choose_next_node::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 63 · function

```
size_t boost::geometry::index::detail::rtree::choose_next_node::apply(internal_node & n,Indexable const & indexable,parameters_type const & parameters,size_t)
```

AST · строки 63–105

```
68 Объявляет — children_type & children = rtree::elements(n);
70 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(!children.empty(), "can't choose the next node if children are empty")
72 Объявляет — size_t children_count = children.size();
75 Объявляет — size_t choosen_index = 0;
76 Объявляет — content_type smallest_content_diff = (std::numeric_limits<content_type>::max)();
77 Объявляет — content_type smallest_content = (std::numeric_limits<content_type>::max)();
80 Цикл — for ( size_t i = 0 ; i < children_count ; ++i )
82   Операция — typedef typename children_type::value_type child_type;
83   Объявляет — child_type const& ch_i = children[i];
86   Объявляет — box_type box_exp(ch_i.first);
87   Вызывает index::detail::expand(box_exp, indexable, index::detail::get_strategy(parameters))
91   Объявляет — content_type content = index::detail::content(box_exp);
92   Объявляет — content_type content_diff = content - index::detail::content(ch_i.first);
95   Если ( content_diff < smallest_content_diff || ( content_diff == smallest_content_diff && content < smallest_content ) )
98     Записывает в smallest_content_diff значение content_diff
99     Записывает в smallest_content значение content
100     Записывает в choosen_index значение i
104 Возвращает choosen_index
```

<a id="sym-1653738"></a>

## boost::geometry::index::detail::rtree::split::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 162 · function

```
void boost::geometry::index::detail::rtree::split::apply(nodes_container_type & additional_nodes,Node & n,box_type & n_box,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST с фрагментами · строки 162–221

```
172 Объявляет — node_pointer n2_ptr = rtree::create_node<allocators_type, Node>::apply(allocators);
174 Объявляет — Node & n2 = rtree::get<Node>(*n2_ptr);
176 Операция — BOOST_TRY { // NOTE: thread-safety // After throwing an exception by redistribute_elements the original node may be not changed or // both nodes may be empty. In both cases the tree won't be valid r-tree. // The alternative is to create 2 (or more) additional nodes here and store backup info // in the original node, then, if exception was thrown, the node would always have more than max // elements. // The alternative is to use moving semantics in the implementations of redistribute_elements, // it will be possible to throw from std::move() in the case of e.g. static size nodes. // redistribute elements box_type box2; redistribute_elements<MembersHolder> ::apply(n, n2, n_box, box2, parameters, translator, allocators)
193 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(parameters.get_min_elements() <= rtree::elements(n).size() && rtree::elements(n).size() <= parameters.get_max_elements(), "unexpected number of elements")
196 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(parameters.get_min_elements() <= rtree::elements(n2).size() && rtree::elements(n2).size() <= parameters.get_max_elements(), "unexpected number of elements")
201 Вызывает additional_nodes.push_back(rtree::make_ptr_pair(box2, n2_ptr))
```

<a id="sym-1653739"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::insert_traverse_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 236 · function

```
boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::insert_traverse_data()
```

AST · строки 236–238

```
237 Инициализирует — : parent(0), current_child_index(0), current_level(0)
238 Пустое тело функции.
```

<a id="sym-1653740"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::move_to_next_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 240 · function

```
void boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::move_to_next_level(InternalNodePtr new_parent,elements_size_type new_child_index)
```

AST · строки 240–246

```
243 Записывает в parent значение new_parent
244 Записывает в current_child_index значение new_child_index
245 Операция — ++current_level
```

<a id="sym-1653741"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::current_is_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 248 · function

```
bool boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::current_is_root() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда parent.

AST · строки 248–251

```
250 Возвращает 0 == parent
```

<a id="sym-1653742"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::parent_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 253 · function

```
elements_type & boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::parent_elements() const
```

Границы Ctags · строки 253–257

```
255 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(parent, "null pointer")
256 Возвращает rtree::elements(*parent)
```

<a id="sym-1653743"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::current_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 259 · function

```
element_type & boost::geometry::index::detail::rtree::visitors::detail::insert_traverse_data::current_element() const
```

Границы Ctags · строки 259–263

```
261 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(parent, "null pointer")
262 Возвращает rtree::elements(*parent)[current_child_index]
```

<a id="sym-1653744"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 293 · function

```
boost::geometry::index::detail::rtree::visitors::detail::insert::insert(node_pointer & root,size_type & leafs_level,Element const & element,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level=0)
```

AST с фрагментами · строки 293–340

```
301 Инициализирует — : m_element(element) , m_parameters(parameters) , m_translator(translator) , m_relative_level(relative_level) , m_level(leafs_level - relative_level) , m_root_node(root) , m_leafs_level(leafs_level) , m_traverse_data() , m_allocators(allocators)
311 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_relative_level <= leafs_level, "unexpected level value")
312 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_level <= m_leafs_level, "unexpected level value")
313 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 != m_root_node, "there is no root node")
323 Вызывает index::detail::bounds(rtree::element_indexable(m_element, m_translator), m_element_bounds, index::detail::get_strategy(m_parameters))
327 Ветка препроцессора — #ifdef BOOST_GEOMETRY_INDEX_EXPERIMENTAL_ENLARGE_BY_EPSILON
331   Если ((std::is_same<Element, value_type>::value) && ! index::detail::is_bounding_geometry < typename indexable_type<translator_type>::type >::value)
337     Вызывает geometry::detail::expand_by_epsilon(m_element_bounds)
```

<a id="sym-1653745"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 343 · function

```
void boost::geometry::index::detail::rtree::visitors::detail::insert::traverse(Visitor & visitor,internal_node & n)
```

AST · строки 343–359

```
346 Объявляет — size_t choosen_node_index = rtree::choose_next_node<MembersHolder> ::apply(n, rtree::element_indexable(m_element, m_translator), m_parameters, m_leafs_level - m_traverse_data.current_level);
352 Вызывает index::detail::expand( rtree::elements(n)[choosen_node_index].first, m_element_bounds, index::detail::get_strategy(m_parameters))
358 Вызывает traverse_apply_visitor(visitor, n, choosen_node_index)
```

<a id="sym-1653746"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert::post_traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 364 · function

```
void boost::geometry::index::detail::rtree::visitors::detail::insert::post_traverse(Node & n)
```

AST · строки 364–377

```
366 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_traverse_data.current_is_root() || &n == &rtree::get<Node>(*m_traverse_data.current_element().second), "if node isn't the root current_child_index should be valid")
371 Если ( m_parameters.get_max_elements() < rtree::elements(n).size() )
375   Вызывает split(n)
```

<a id="sym-1653747"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert::traverse_apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 380 · function

```
void boost::geometry::index::detail::rtree::visitors::detail::insert::traverse_apply_visitor(Visitor & visitor,internal_node & n,size_t choosen_node_index)
```

AST · строки 380–394

```
383 Объявляет — insert_traverse_data<internal_node, internal_node_pointer, size_type> backup_traverse_data = m_traverse_data;
387 Вызывает m_traverse_data.move_to_next_level(&n, choosen_node_index)
390 Вызывает rtree::apply_visitor(visitor, *rtree::elements(n)[choosen_node_index].second)
393 Записывает в m_traverse_data значение backup_traverse_data
```

<a id="sym-1653748"></a>

## boost::geometry::index::detail::rtree::visitors::detail::insert::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 399 · function

```
void boost::geometry::index::detail::rtree::visitors::detail::insert::split(Node & n) const
```

AST с фрагментами · строки 399–475

```
401 Операция — typedef rtree::split<MembersHolder> split_algo;
403 Объявляет — typename split_algo::nodes_container_type additional_nodes;
404 Объявляет — box_type n_box;
406 Вызывает split_algo::apply(additional_nodes, n, n_box, m_parameters, m_translator, m_allocators)
408 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(additional_nodes.size() == 1, "unexpected number of additional nodes")
421 Объявляет — subtree_destroyer additional_node_ptr(additional_nodes[0].second, m_allocators);
423 Ветка препроцессора — #ifdef BOOST_GEOMETRY_INDEX_EXPERIMENTAL_ENLARGE_BY_EPSILON
427   Если ((std::is_same<Node, leaf>::value) && ! index::detail::is_bounding_geometry < typename indexable_type<translator_type>::type >::value)
433     Вызывает geometry::detail::expand_by_epsilon(n_box)
434     Вызывает geometry::detail::expand_by_epsilon(additional_nodes[0].first)
440 Если ( !m_traverse_data.current_is_root() )
443   Записывает в m_traverse_data.current_element().first значение n_box
445   Вызывает m_traverse_data.parent_elements().push_back(additional_nodes[0])
448 Иначе
450   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n == &rtree::get<Node>(*m_root_node), "node should be the root")
453   Объявляет — subtree_destroyer new_root(rtree::create_node<allocators_type, internal_node>::apply(m_allocators), m_allocators);
455   Операция — BOOST_TRY { rtree::elements(rtree::get<internal_node>(*new_root)).push_back(rtree::make_ptr_pair(n_box, m_root_node))
458   Вызывает rtree::elements(rtree::get<internal_node>(*new_root)).push_back(additional_nodes[0])
460 Вложенное определение — BOOST_CATCH(...)
466 Объявляет — BOOST_CATCH_END m_root_node = new_root.get();
469 Операция — ++m_leafs_level
471 Вызывает new_root.release()
```

<a id="sym-1653749"></a>

## boost::geometry::index::detail::rtree::visitors::insert::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 528 · function

```
boost::geometry::index::detail::rtree::visitors::insert::insert(node_pointer & root,size_type & leafs_level,Element const & element,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level=0)
```

AST · строки 528–537

```
536 Инициализирует — : base(root, leafs_level, element, parameters, translator, allocators, relative_level)
537 Пустое тело функции.
```

<a id="sym-1653750"></a>

## boost::geometry::index::detail::rtree::visitors::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 539 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::operator ()(internal_node & n)
```

AST с фрагментами · строки 539–569

```
541 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_leafs_level, "unexpected level")
543 Если ( base::m_traverse_data.current_level < base::m_level )
546   Вызывает base::traverse(*this, n)
548 Иначе
550   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_level == base::m_traverse_data.current_level, "unexpected level")
552   Операция — BOOST_TRY { // push new child node rtree::elements(n).push_back(base::m_element)
557 Вложенное определение — BOOST_CATCH(...)
```

<a id="sym-1653751"></a>

## boost::geometry::index::detail::rtree::visitors::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 571 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::operator ()(leaf &)
```

Передаёт управление BOOST_GEOMETRY_INDEX_ASSERT с аргументами false, "this visitor can't be used for a leaf". Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(false, "this visitor can't be used for a leaf")
```

<a id="sym-1653752"></a>

## boost::geometry::index::detail::rtree::visitors::insert::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 597 · function

```
boost::geometry::index::detail::rtree::visitors::insert::insert(node_pointer & root,size_type & leafs_level,value_type const & value,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type relative_level=0)
```

AST · строки 597–606

```
605 Инициализирует — : base(root, leafs_level, value, parameters, translator, allocators, relative_level)
606 Пустое тело функции.
```

<a id="sym-1653753"></a>

## boost::geometry::index::detail::rtree::visitors::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 608 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::operator ()(internal_node & n)
```

AST · строки 608–617

```
610 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_leafs_level, "unexpected level")
611 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level < base::m_level, "unexpected level")
614 Вызывает base::traverse(*this, n)
616 Вызывает base::post_traverse(n)
```

<a id="sym-1653754"></a>

## boost::geometry::index::detail::rtree::visitors::insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/insert.hpp, строка 619 · function

```
void boost::geometry::index::detail::rtree::visitors::insert::operator ()(leaf & n)
```

AST · строки 619–628

```
621 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_traverse_data.current_level == base::m_leafs_level, "unexpected level")
622 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(base::m_level == base::m_traverse_data.current_level || base::m_level == (std::numeric_limits<size_t>::max)(), "unexpected level")
625 Вызывает rtree::elements(n).push_back(base::m_element)
627 Вызывает base::post_traverse(n)
```

<a id="sym-1653755"></a>

## boost::geometry::index::detail::rtree::visitors::is_leaf::is_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/is_leaf.hpp, строка 29 · function

```
boost::geometry::index::detail::rtree::visitors::is_leaf::is_leaf()
```

AST · строки 29–31

```
30 Инициализирует — : result(false)
31 Пустое тело функции.
```

<a id="sym-1653756"></a>

## boost::geometry::index::detail::rtree::visitors::is_leaf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/is_leaf.hpp, строка 33 · function

```
void boost::geometry::index::detail::rtree::visitors::is_leaf::operator ()(internal_node const &)
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-1653757"></a>

## boost::geometry::index::detail::rtree::visitors::is_leaf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/is_leaf.hpp, строка 38 · function

```
void boost::geometry::index::detail::rtree::visitors::is_leaf::operator ()(leaf const &)
```

Выполняет присваивание result из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в result значение true
```

<a id="sym-1653758"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 44 · function

```
boost::geometry::index::detail::rtree::visitors::iterator::iterator()
```

AST · строки 44–47

```
45 Инициализирует — : m_values(NULL) , m_current()
47 Пустое тело функции.
```

<a id="sym-1653759"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 49 · function

```
void boost::geometry::index::detail::rtree::visitors::iterator::operator ()(internal_node const & n)
```

AST · строки 49–55

```
51 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
52 Объявляет — elements_type const& elements = rtree::elements(n);
54 Вызывает m_internal_stack.push_back(std::make_pair(elements.begin(), elements.end()))
```

<a id="sym-1653760"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 57 · function

```
void boost::geometry::index::detail::rtree::visitors::iterator::operator ()(leaf const & n)
```

AST · строки 57–61

```
59 Записывает в m_values значение ::boost::addressof(rtree::elements(n))
60 Записывает в m_current значение rtree::elements(n).begin()
```

<a id="sym-1653761"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 63 · function

```
const_reference boost::geometry::index::detail::rtree::visitors::iterator::dereference() const
```

AST · строки 63–67

```
65 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_values, "not dereferencable")
66 Возвращает *m_current
```

<a id="sym-1653762"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 69 · function

```
void boost::geometry::index::detail::rtree::visitors::iterator::initialize(node_pointer root)
```

AST · строки 69–73

```
71 Вызывает rtree::apply_visitor(*this, *root)
72 Вызывает search_value()
```

<a id="sym-1653763"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 75 · function

```
void boost::geometry::index::detail::rtree::visitors::iterator::increment()
```

AST · строки 75–79

```
77 Операция — ++m_current
78 Вызывает search_value()
```

<a id="sym-1653764"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::search_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 81 · function

```
void boost::geometry::index::detail::rtree::visitors::iterator::search_value()
```

AST · строки 81–120

```
83 Цикл — for (;;)
86   Если ( m_values )
89     Если ( m_current != m_values->end() )
91       Завершает вызов без значения
94     Иначе
96       Записывает в m_values значение 0
100   Иначе
103     Если ( m_internal_stack.empty() )
104       Завершает вызов без значения
107     Если ( m_internal_stack.back().first == m_internal_stack.back().second )
109       Вызывает m_internal_stack.pop_back()
110       Переходит к следующей итерации — continue;
113     Объявляет — internal_iterator it = m_internal_stack.back().first;
114     Операция — ++m_internal_stack.back().first
117     Вызывает rtree::apply_visitor(*this, *(it->second))
```

<a id="sym-1653765"></a>

## boost::geometry::index::detail::rtree::visitors::iterator::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 122 · function

```
bool boost::geometry::index::detail::rtree::visitors::iterator::is_end() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда m_values.

AST · строки 122–125

```
124 Возвращает 0 == m_values
```

<a id="sym-1653766"></a>

## boost::geometry::index::detail::rtree::visitors::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/iterator.hpp, строка 127 · function

```
bool boost::geometry::index::detail::rtree::visitors::operator ==(iterator const & l,iterator const & r)
```

AST · строки 127–130

```
129 Возвращает (l.m_values == r.m_values) && (0 == l.m_values || l.m_current == r.m_current )
```

<a id="sym-1653767"></a>

## boost::geometry::index::detail::rtree::visitors::remove::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 59 · function

```
boost::geometry::index::detail::rtree::visitors::remove::remove(node_pointer & root,size_type & leafs_level,value_type const & value,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST · строки 59–79

```
65 Инициализирует — : m_value(value) , m_parameters(parameters) , m_translator(translator) , m_allocators(allocators) , m_root_node(root) , m_leafs_level(leafs_level) , m_is_value_removed(false) , m_parent(0) , m_current_child_index(0) , m_current_level(0) , m_is_underflow(false)
76 Пустое тело функции.
```

<a id="sym-1653768"></a>

## boost::geometry::index::detail::rtree::visitors::remove::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 81 · function

```
void boost::geometry::index::detail::rtree::visitors::remove::operator ()(internal_node & n)
```

AST · строки 81–159

```
83 Операция — typedef typename rtree::elements_type<internal_node>::type children_type;
84 Объявляет — children_type & children = rtree::elements(n);
87 Объявляет — internal_size_type child_node_index = 0;
88 Цикл — for ( ; child_node_index < children.size() ; ++child_node_index )
90   Если ( index::detail::covered_by_bounds(m_translator(m_value), children[child_node_index].first, index::detail::get_strategy(m_parameters)) )
95     Вызывает traverse_apply_visitor(n, child_node_index)
97     Если ( m_is_value_removed )
98       Выходит из ближайшего цикла или switch — break;
103 Если ( m_is_value_removed )
105   Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
106   Операция — typedef typename elements_type::iterator element_iterator;
107   Объявляет — elements_type & elements = rtree::elements(n);
110   Если ( m_is_underflow )
112     Объявляет — element_iterator underfl_el_it = elements.begin() + child_node_index;
113     Объявляет — size_type relative_level = m_leafs_level - m_current_level;
119     Записывает в m_is_underflow значение store_underflowed_node(elements, underfl_el_it, relative_level)
123   Если ( 0 != m_parent )
128     Вызывает BOOST_GEOMETRY_INDEX_ASSERT((elements.size() < m_parameters.get_min_elements()) == m_is_underflow, "unexpected state")
130     Записывает в rtree::elements(*m_parent)[m_current_child_index].first значение rtree::elements_box<box_type>(elements.begin(), elements.end(), m_translator, index::detail::get_strategy(m_parameters))
135   Иначе
137     Вызывает BOOST_GEOMETRY_INDEX_ASSERT(&n == &rtree::get<internal_node>(*m_root_node), "node must be the root")
140     Вызывает reinsert_removed_nodes_elements()
146     Если ( rtree::elements(n).size() <= 1 )
148       Объявляет — node_pointer root_to_destroy = m_root_node;
149       Если ( rtree::elements(n).size() == 0 )
150         Записывает в m_root_node значение 0
151       Иначе
152         Записывает в m_root_node значение rtree::elements(n)[0].second
153       Операция — --m_leafs_level
155       Вызывает rtree::destroy_node<allocators_type, internal_node>::apply(m_allocators, root_to_destroy)
```

<a id="sym-1653769"></a>

## boost::geometry::index::detail::rtree::visitors::remove::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 161 · function

```
void boost::geometry::index::detail::rtree::visitors::remove::operator ()(leaf & n)
```

AST · строки 161–194

```
163 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
164 Объявляет — elements_type & elements = rtree::elements(n);
167 Цикл — for ( typename elements_type::iterator it = elements.begin() ; it != elements.end() ; ++it )
169   Если ( m_translator.equals(*it, m_value, index::detail::get_strategy(m_parameters)) )
171     Вызывает rtree::move_from_back(elements, it)
172     Вызывает elements.pop_back()
173     Записывает в m_is_value_removed значение true
174     Выходит из ближайшего цикла или switch — break;
179 Если ( m_is_value_removed )
181   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(0 < m_parameters.get_min_elements(), "min number of elements is too small")
184   Записывает в m_is_underflow значение elements.size() < m_parameters.get_min_elements()
187   Если ( 0 != m_parent )
189     Записывает в rtree::elements(*m_parent)[m_current_child_index].first значение rtree::values_box<box_type>(elements.begin(), elements.end(), m_translator, index::detail::get_strategy(m_parameters))
```

<a id="sym-1653770"></a>

## boost::geometry::index::detail::rtree::visitors::remove::is_value_removed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 196 · function

```
bool boost::geometry::index::detail::rtree::visitors::remove::is_value_removed() const
```

AST · строки 196–199

```
198 Возвращает m_is_value_removed
```

<a id="sym-1653771"></a>

## boost::geometry::index::detail::rtree::visitors::remove::traverse_apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 205 · function

```
void boost::geometry::index::detail::rtree::visitors::remove::traverse_apply_visitor(internal_node & n,internal_size_type choosen_node_index)
```

AST · строки 205–223

```
208 Объявляет — internal_node_pointer parent_bckup = m_parent;
209 Объявляет — internal_size_type current_child_index_bckup = m_current_child_index;
210 Объявляет — size_type current_level_bckup = m_current_level;
212 Записывает в m_parent значение &n
213 Записывает в m_current_child_index значение choosen_node_index
214 Операция — ++m_current_level
217 Вызывает rtree::apply_visitor(*this, *rtree::elements(n)[choosen_node_index].second)
220 Записывает в m_parent значение parent_bckup
221 Записывает в m_current_child_index значение current_child_index_bckup
222 Записывает в m_current_level значение current_level_bckup
```

<a id="sym-1653772"></a>

## boost::geometry::index::detail::rtree::visitors::remove::store_underflowed_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 225 · function

```
bool boost::geometry::index::detail::rtree::visitors::remove::store_underflowed_node(typename rtree::elements_type<internal_node>::type & elements,typename rtree::elements_type<internal_node>::type::iterator underfl_el_it,size_type relative_level)
```

AST с фрагментами · строки 225–250

```
231 Вызывает m_underflowed_nodes.push_back(std::make_pair(relative_level, underfl_el_it->second))
233 Операция — BOOST_TRY { // NOTE: those are elements of the internal node which means that copy/move shouldn't throw
            // Though it's safer in case if the pointer type could throw in copy ctor. // In the future this try-catch block could be removed. rtree::move_from_back(elements, underfl_el_it)
239 Вызывает elements.pop_back()
```

<a id="sym-1653773"></a>

## boost::geometry::index::detail::rtree::visitors::remove::is_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 252 · function

```
bool boost::geometry::index::detail::rtree::visitors::remove::is_leaf(node const & n)
```

AST · строки 252–257

```
254 Объявляет — visitors::is_leaf<MembersHolder> ilv;
255 Вызывает rtree::apply_visitor(ilv, n)
256 Возвращает ilv.result
```

<a id="sym-1653774"></a>

## boost::geometry::index::detail::rtree::visitors::remove::reinsert_removed_nodes_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 259 · function

```
void boost::geometry::index::detail::rtree::visitors::remove::reinsert_removed_nodes_elements()
```

AST с фрагментами · строки 259–302

```
261 Объявляет — typename underflow_nodes::reverse_iterator it = m_underflowed_nodes.rbegin();
263 Операция — BOOST_TRY { // reinsert elements from removed nodes // begin with levels closer to the root for ( ; it != m_underflowed_nodes.rend() ; ++it ) { // it->first is an index of a level of a node, not children // counted from the leafs level bool const node_is_leaf = it->first == 1; BOOST_GEOMETRY_INDEX_ASSERT(node_is_leaf == is_leaf(*it->second), "unexpected condition"); if ( node_is_leaf ) { reinsert_node_elements(rtree::get<leaf>(*it->second), it->first); // MAY THROW (V, E: alloc, copy, N: alloc) rtree::destroy_node<allocators_type, leaf>::apply(m_allocators, it->second); } else { reinsert_node_elements(rtree::get<internal_node>(*it->second), it->first); // MAY THROW (V, E: alloc, copy, N: alloc) rtree::destroy_node<allocators_type, internal_node>::apply(m_allocators, it->second); } } //m_underflowed_nodes.clear(); }
289 Вложенное определение — BOOST_CATCH(...)
```

<a id="sym-1653775"></a>

## boost::geometry::index::detail::rtree::visitors::remove::reinsert_node_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/remove.hpp, строка 305 · function

```
void boost::geometry::index::detail::rtree::visitors::remove::reinsert_node_elements(Node & n,size_type node_relative_level)
```

AST с фрагментами · строки 305–331

```
307 Операция — typedef typename rtree::elements_type<Node>::type elements_type;
308 Объявляет — elements_type & elements = rtree::elements(n);
310 Объявляет — typename elements_type::iterator it = elements.begin();
311 Операция — BOOST_TRY { for ( ; it != elements.end() ; ++it ) { visitors::insert<typename elements_type::value_type, MembersHolder> insert_v(m_root_node, m_leafs_level, *it, m_parameters, m_translator, m_allocators, node_relative_level - 1); rtree::apply_visitor(insert_v, *m_root_node); // MAY THROW (V, E: alloc, copy, N: alloc) } }
323 Вложенное определение — BOOST_CATCH(...)
```

<a id="sym-1653776"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query::spatial_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 44 · function

```
boost::geometry::index::detail::rtree::visitors::spatial_query::spatial_query(MembersHolder const & members,Predicates const & p,OutIter out_it)
```

AST · строки 44–50

```
45 Инициализирует — : m_tr(members.translator()) , m_strategy(index::detail::get_strategy(members.parameters())) , m_pred(p) , m_out_iter(out_it) , m_found_count(0)
50 Пустое тело функции.
```

<a id="sym-1653777"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 52 · function

```
size_type boost::geometry::index::detail::rtree::visitors::spatial_query::apply(node_pointer ptr,size_type reverse_level)
```

AST · строки 52–85

```
54 Операция — namespace id = index::detail;
55 Если (reverse_level > 0)
57   Объявляет — internal_node& n = rtree::get<internal_node>(*ptr);
59   Перебор — for (auto const& p : rtree::elements(n))
62     Если (id::predicates_check<id::bounds_tag>(m_pred, 0, p.first, m_strategy))
64       Вызывает apply(p.second, reverse_level - 1)
68 Иначе
70   Объявляет — leaf& n = rtree::get<leaf>(*ptr);
72   Перебор — for (auto const& v : rtree::elements(n))
75     Если (id::predicates_check<id::value_tag>(m_pred, v, m_tr(v), m_strategy))
77       Записывает в *m_out_iter значение v
78       Операция — ++m_out_iter
79       Операция — ++m_found_count
84 Возвращает m_found_count
```

<a id="sym-1653778"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 87 · function

```
size_type boost::geometry::index::detail::rtree::visitors::spatial_query::apply(MembersHolder const & members)
```

Возвращает результат apply с аргументами members.root, members.leafs_level. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает apply(members.root, members.leafs_level)
```

<a id="sym-1653779"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::internal_data::internal_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 126 · function

```
boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::internal_data::internal_data(internal_iterator f,internal_iterator l,size_type rl)
```

AST · строки 126–128

```
127 Инициализирует — : first(f), last(l), reverse_level(rl)
128 Пустое тело функции.
```

<a id="sym-1653780"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::spatial_query_incremental

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 135 · function

```
boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::spatial_query_incremental()
```

AST · строки 135–141

```
136 Инициализирует — : m_translator(nullptr) // , m_strategy() // , m_pred() , m_values(nullptr) , m_current()
141 Пустое тело функции.
```

<a id="sym-1653781"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::spatial_query_incremental

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 143 · function

```
boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::spatial_query_incremental(Predicates const & p)
```

AST · строки 143–149

```
144 Инициализирует — : m_translator(nullptr) // , m_strategy() , m_pred(p) , m_values(nullptr) , m_current()
149 Пустое тело функции.
```

<a id="sym-1653782"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::spatial_query_incremental

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 151 · function

```
boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::spatial_query_incremental(MembersHolder const & members,Predicates const & p)
```

AST · строки 151–157

```
152 Инициализирует — : m_translator(::boost::addressof(members.translator())) , m_strategy(index::detail::get_strategy(members.parameters())) , m_pred(p) , m_values(nullptr) , m_current()
157 Пустое тело функции.
```

<a id="sym-1653783"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 159 · function

```
const_reference boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::dereference() const
```

AST · строки 159–163

```
161 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(m_values, "not dereferencable")
162 Возвращает *m_current
```

<a id="sym-1653784"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 165 · function

```
void boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::initialize(MembersHolder const & members)
```

AST · строки 165–169

```
167 Вызывает apply(members.root, members.leafs_level)
168 Вызывает search_value()
```

<a id="sym-1653785"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 171 · function

```
void boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::increment()
```

AST · строки 171–175

```
173 Операция — ++m_current
174 Вызывает search_value()
```

<a id="sym-1653786"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 177 · function

```
bool boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::is_end() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда m_values.

AST · строки 177–180

```
179 Возвращает 0 == m_values
```

<a id="sym-1653787"></a>

## boost::geometry::index::detail::rtree::visitors::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 182 · function

```
bool boost::geometry::index::detail::rtree::visitors::operator ==(spatial_query_incremental const & l,spatial_query_incremental const & r)
```

AST · строки 182–185

```
184 Возвращает (l.m_values == r.m_values) && (0 == l.m_values || l.m_current == r.m_current)
```

<a id="sym-1653788"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 188 · function

```
void boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::apply(node_pointer ptr,size_type reverse_level)
```

AST · строки 188–204

```
190 Операция — namespace id = index::detail;
192 Если (reverse_level > 0)
194   Объявляет — internal_node& n = rtree::get<internal_node>(*ptr);
195   Объявляет — auto const& elements = rtree::elements(n);
196   Вызывает m_internal_stack.push_back(internal_data(elements.begin(), elements.end(), reverse_level - 1))
198 Иначе
200   Объявляет — leaf& n = rtree::get<leaf>(*ptr);
201   Записывает в m_values значение ::boost::addressof(rtree::elements(n))
202   Записывает в m_current значение rtree::elements(n).begin()
```

<a id="sym-1653789"></a>

## boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::search_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/rtree/visitors/spatial_query.hpp, строка 206 · function

```
void boost::geometry::index::detail::rtree::visitors::spatial_query_incremental::search_value()
```

AST · строки 206–259

```
208 Операция — namespace id = index::detail;
209 Цикл — for (;;)
212   Если ( m_values )
214     Если ( m_current != m_values->end() )
217       Объявляет — value_type const& v = *m_current;
218       Если (id::predicates_check<id::value_tag>(m_pred, v, (*m_translator)(v), m_strategy))
220         Завершает вызов без значения
223       Операция — ++m_current
226     Иначе
228       Записывает в m_values значение 0
232   Иначе
235     Если (m_internal_stack.empty())
237       Завершает вызов без значения
240     Объявляет — internal_data& current_data = m_internal_stack.back();
243     Если (current_data.first == current_data.last)
245       Вызывает m_internal_stack.pop_back()
246       Переходит к следующей итерации — continue;
249     Объявляет — internal_iterator it = current_data.first;
250     Операция — ++current_data.first
253     Если (id::predicates_check<id::bounds_tag>(m_pred, 0, it->first, m_strategy))
255       Вызывает apply(it->second, current_data.reverse_level)
```

<a id="sym-1653790"></a>

## boost::geometry::index::detail::serialization_storage::serialization_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 58 · function

```
boost::geometry::index::detail::serialization_storage::serialization_storage(Archive & ar,unsigned int version)
```

AST · строки 58–61

```
60 Вызывает boost::serialization::load_construct_data_adl(ar, this->address(), version)
```

<a id="sym-1653791"></a>

## boost::geometry::index::detail::serialization_storage::~serialization_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 62 · function

```
boost::geometry::index::detail::serialization_storage::~serialization_storage()
```

AST · строки 62–65

```
64 Вызывает this->address()->~T()
```

<a id="sym-1653792"></a>

## boost::geometry::index::detail::serialization_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 66 · function

```
T * boost::geometry::index::detail::serialization_storage::address()
```

AST · строки 66–69

```
68 Возвращает static_cast<T*>(m_storage.address())
```

<a id="sym-1653793"></a>

## boost::geometry::index::detail::serialization_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 79 · function

```
T boost::geometry::index::detail::serialization_load(const char * name,Archive & ar)
```

AST · строки 79–86

```
81 Операция — namespace bs = boost::serialization;
82 Объявляет — serialization_storage<T> storage(ar, bs::version<T>::value);
83 Операция — ar >> boost::serialization::make_nvp(name, *storage.address())
85 Возвращает *storage.address()
```

<a id="sym-1653794"></a>

## boost::geometry::index::detail::serialization_save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 89 · function

```
void boost::geometry::index::detail::serialization_save(T const & t,const char * name,Archive & ar)
```

AST · строки 89–95

```
91 Операция — namespace bs = boost::serialization;
92 Вызывает bs::save_construct_data_adl(ar, boost::addressof(t), bs::version<T>::value)
93 Операция — ar << boost::serialization::make_nvp(name, t)
```

<a id="sym-1653795"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 105 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost::geometry::index::linear<Max,Min> * params,unsigned int)
```

AST · строки 105–110

```
107 Объявляет — size_t max = params->get_max_elements(), min = params->get_min_elements();
108 Операция — ar << boost::serialization::make_nvp("max", max)
109 Операция — ar << boost::serialization::make_nvp("min", min)
```

<a id="sym-1653796"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 112 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost::geometry::index::linear<Max,Min> * params,unsigned int)
```

AST · строки 112–122

```
114 Объявляет — size_t max, min;
115 Операция — ar >> boost::serialization::make_nvp("max", max)
116 Операция — ar >> boost::serialization::make_nvp("min", min)
117 Если ( max != params->get_max_elements() || min != params->get_min_elements() )
119   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("parameters not compatible"))
```

<a id="sym-1653797"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 123 · function

```
void boost::serialization::serialize(Archive &,boost::geometry::index::linear<Max,Min> &,unsigned int)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1653798"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 128 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost::geometry::index::quadratic<Max,Min> * params,unsigned int)
```

AST · строки 128–133

```
130 Объявляет — size_t max = params->get_max_elements(), min = params->get_min_elements();
131 Операция — ar << boost::serialization::make_nvp("max", max)
132 Операция — ar << boost::serialization::make_nvp("min", min)
```

<a id="sym-1653799"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 135 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost::geometry::index::quadratic<Max,Min> * params,unsigned int)
```

AST · строки 135–145

```
137 Объявляет — size_t max, min;
138 Операция — ar >> boost::serialization::make_nvp("max", max)
139 Операция — ar >> boost::serialization::make_nvp("min", min)
140 Если ( max != params->get_max_elements() || min != params->get_min_elements() )
142   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("parameters not compatible"))
```

<a id="sym-1653800"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 146 · function

```
void boost::serialization::serialize(Archive &,boost::geometry::index::quadratic<Max,Min> &,unsigned int)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1653801"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 151 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost::geometry::index::rstar<Max,Min,RE,OCT> * params,unsigned int)
```

AST · строки 151–161

```
153 Объявляет — size_t max = params->get_max_elements() , min = params->get_min_elements() , re = params->get_reinserted_elements() , oct = params->get_overlap_cost_threshold();
157 Операция — ar << boost::serialization::make_nvp("max", max)
158 Операция — ar << boost::serialization::make_nvp("min", min)
159 Операция — ar << boost::serialization::make_nvp("re", re)
160 Операция — ar << boost::serialization::make_nvp("oct", oct)
```

<a id="sym-1653802"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 163 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost::geometry::index::rstar<Max,Min,RE,OCT> * params,unsigned int)
```

AST · строки 163–176

```
165 Объявляет — size_t max, min, re, oct;
166 Операция — ar >> boost::serialization::make_nvp("max", max)
167 Операция — ar >> boost::serialization::make_nvp("min", min)
168 Операция — ar >> boost::serialization::make_nvp("re", re)
169 Операция — ar >> boost::serialization::make_nvp("oct", oct)
170 Если ( max != params->get_max_elements() || min != params->get_min_elements() || re != params->get_reinserted_elements() || oct != params->get_overlap_cost_threshold() )
173   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("parameters not compatible"))
```

<a id="sym-1653803"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 178 · function

```
void boost::serialization::serialize(Archive &,boost::geometry::index::rstar<Max,Min,RE,OCT> &,unsigned int)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1653804"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 183 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost::geometry::index::dynamic_linear * params,unsigned int)
```

AST · строки 183–188

```
185 Объявляет — size_t max = params->get_max_elements(), min = params->get_min_elements();
186 Операция — ar << boost::serialization::make_nvp("max", max)
187 Операция — ar << boost::serialization::make_nvp("min", min)
```

<a id="sym-1653805"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 190 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost::geometry::index::dynamic_linear * params,unsigned int)
```

AST · строки 190–196

```
192 Объявляет — size_t max, min;
193 Операция — ar >> boost::serialization::make_nvp("max", max)
194 Операция — ar >> boost::serialization::make_nvp("min", min)
195 Операция — ::new(params)boost::geometry::index::dynamic_linear(max, min)
```

<a id="sym-1653806"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 197 · function

```
void boost::serialization::serialize(Archive &,boost::geometry::index::dynamic_linear &,unsigned int)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1653807"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 202 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost::geometry::index::dynamic_quadratic * params,unsigned int)
```

AST · строки 202–207

```
204 Объявляет — size_t max = params->get_max_elements(), min = params->get_min_elements();
205 Операция — ar << boost::serialization::make_nvp("max", max)
206 Операция — ar << boost::serialization::make_nvp("min", min)
```

<a id="sym-1653808"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 209 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost::geometry::index::dynamic_quadratic * params,unsigned int)
```

AST · строки 209–215

```
211 Объявляет — size_t max, min;
212 Операция — ar >> boost::serialization::make_nvp("max", max)
213 Операция — ar >> boost::serialization::make_nvp("min", min)
214 Операция — ::new(params)boost::geometry::index::dynamic_quadratic(max, min)
```

<a id="sym-1653809"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 216 · function

```
void boost::serialization::serialize(Archive &,boost::geometry::index::dynamic_quadratic &,unsigned int)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1653810"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 221 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost::geometry::index::dynamic_rstar * params,unsigned int)
```

AST · строки 221–231

```
223 Объявляет — size_t max = params->get_max_elements() , min = params->get_min_elements() , re = params->get_reinserted_elements() , oct = params->get_overlap_cost_threshold();
227 Операция — ar << boost::serialization::make_nvp("max", max)
228 Операция — ar << boost::serialization::make_nvp("min", min)
229 Операция — ar << boost::serialization::make_nvp("re", re)
230 Операция — ar << boost::serialization::make_nvp("oct", oct)
```

<a id="sym-1653811"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 233 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost::geometry::index::dynamic_rstar * params,unsigned int)
```

AST · строки 233–241

```
235 Объявляет — size_t max, min, re, oct;
236 Операция — ar >> boost::serialization::make_nvp("max", max)
237 Операция — ar >> boost::serialization::make_nvp("min", min)
238 Операция — ar >> boost::serialization::make_nvp("re", re)
239 Операция — ar >> boost::serialization::make_nvp("oct", oct)
240 Операция — ::new(params)boost::geometry::index::dynamic_rstar(max, min, re, oct)
```

<a id="sym-1653812"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 242 · function

```
void boost::serialization::serialize(Archive &,boost::geometry::index::dynamic_rstar &,unsigned int)
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1653813"></a>

## boost::geometry::index::detail::serialize_point::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 253 · function

```
void boost::geometry::index::detail::serialize_point::save(Archive & ar,P const & p,unsigned int version)
```

AST · строки 253–258

```
255 Объявляет — coordinate_type_t<P> c = get<I>(p);
256 Операция — ar << boost::serialization::make_nvp("c", c)
257 Вызывает serialize_point<P, I+1, D>::save(ar, p, version)
```

<a id="sym-1653814"></a>

## boost::geometry::index::detail::serialize_point::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 261 · function

```
void boost::geometry::index::detail::serialize_point::load(Archive & ar,P & p,unsigned int version)
```

AST · строки 261–267

```
263 Объявляет — geometry::coordinate_type_t<P> c;
264 Операция — ar >> boost::serialization::make_nvp("c", c)
265 Вызывает set<I>(p, c)
266 Вызывает serialize_point<P, I+1, D>::load(ar, p, version)
```

<a id="sym-1653815"></a>

## boost::geometry::index::detail::serialize_point::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 273 · function

```
void boost::geometry::index::detail::serialize_point::save(Archive &,P const &,unsigned int)
```

AST · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-1653816"></a>

## boost::geometry::index::detail::serialize_point::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 274 · function

```
void boost::geometry::index::detail::serialize_point::load(Archive &,P &,unsigned int)
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-1653817"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 283 · function

```
void boost::serialization::save(Archive & ar,boost::geometry::model::point<T,D,C> const & p,unsigned int version)
```

AST · строки 283–286

```
285 Вызывает boost::geometry::index::detail::serialize_point< boost::geometry::model::point<T, D, C> >::save(ar, p, version)
```

<a id="sym-1653818"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 288 · function

```
void boost::serialization::load(Archive & ar,boost::geometry::model::point<T,D,C> & p,unsigned int version)
```

AST · строки 288–291

```
290 Вызывает boost::geometry::index::detail::serialize_point< boost::geometry::model::point<T, D, C> >::load(ar, p, version)
```

<a id="sym-1653819"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 293 · function

```
void boost::serialization::serialize(Archive & ar,boost::geometry::model::point<T,D,C> & o,const unsigned int version)
```

Передаёт управление split_free с аргументами ar, o, version. Сам вызов записан как отдельная инструкция.

AST · строки 293–293

```
293 Вызывает split_free(ar, o, version)
```

<a id="sym-1653820"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 296 · function

```
void boost::serialization::serialize(Archive & ar,boost::geometry::model::box<P> & b,const unsigned int)
```

AST · строки 296–300

```
298 Операция — ar & boost::serialization::make_nvp("min", b.min_corner())
299 Операция — ar & boost::serialization::make_nvp("max", b.max_corner())
```

<a id="sym-1653821"></a>

## boost::geometry::index::detail::rtree::visitors::save::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 318 · function

```
boost::geometry::index::detail::rtree::visitors::save::save(Archive & archive,unsigned int version)
```

AST · строки 318–320

```
319 Инициализирует — : m_archive(archive), m_version(version)
320 Пустое тело функции.
```

<a id="sym-1653822"></a>

## boost::geometry::index::detail::rtree::visitors::save::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 322 · function

```
void boost::geometry::index::detail::rtree::visitors::save::operator ()(internal_node const & n)
```

AST · строки 322–338

```
324 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
325 Объявляет — elements_type const& elements = rtree::elements(n);
329 Объявляет — size_t s = elements.size();
330 Операция — m_archive << boost::serialization::make_nvp("s", s)
332 Цикл — for (typename elements_type::const_iterator it = elements.begin() ; it != elements.end() ; ++it)
334   Вызывает serialization_save(it->first, "b", m_archive)
336   Вызывает rtree::apply_visitor(*this, *it->second)
```

<a id="sym-1653823"></a>

## boost::geometry::index::detail::rtree::visitors::save::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 340 · function

```
void boost::geometry::index::detail::rtree::visitors::save::operator ()(leaf const & l)
```

AST · строки 340–355

```
342 Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
344 Объявляет — elements_type const& elements = rtree::elements(l);
348 Объявляет — size_t s = elements.size();
349 Операция — m_archive << boost::serialization::make_nvp("s", s)
351 Цикл — for (typename elements_type::const_iterator it = elements.begin() ; it != elements.end() ; ++it)
353   Вызывает serialization_save(*it, "v", m_archive)
```

<a id="sym-1653824"></a>

## boost::geometry::index::detail::rtree::load::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 385 · function

```
node_pointer boost::geometry::index::detail::rtree::load::apply(Archive & ar,unsigned int version,size_type leafs_level,size_type & values_count,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators)
```

AST · строки 385–393

```
391 Записывает в values_count значение 0
392 Возвращает raw_apply(ar, version, leafs_level, values_count, parameters, translator, allocators)
```

<a id="sym-1653825"></a>

## boost::geometry::index::detail::rtree::load::raw_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 397 · function

```
node_pointer boost::geometry::index::detail::rtree::load::raw_apply(Archive & ar,unsigned int version,size_type leafs_level,size_type & values_count,parameters_type const & parameters,translator_type const & translator,allocators_type & allocators,size_type current_level=0)
```

AST · строки 397–468

```
406 Операция — typedef typename rtree::elements_type<internal_node>::type elements_type;
407 Операция — typedef typename elements_type::value_type element_type;
412 Объявляет — size_t elements_count;
413 Операция — ar >> boost::serialization::make_nvp("s", elements_count)
416 Если ( (elements_count < parameters.get_min_elements() && current_level > 0) || parameters.get_max_elements() < elements_count )
419   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("rtree loading error"))
422 Если ( current_level < leafs_level )
424   Объявляет — node_pointer n = rtree::create_node<allocators_type, internal_node>::apply(allocators);
425   Объявляет — subtree_destroyer auto_remover(n, allocators);
426   Объявляет — internal_node & in = rtree::get<internal_node>(*n);
428   Объявляет — elements_type & elements = rtree::elements(in);
430   Вызывает elements.reserve(elements_count)
432   Цикл — for ( size_t i = 0 ; i < elements_count ; ++i )
434     Операция — typedef typename elements_type::value_type::first_type box_type;
435     Объявляет — box_type b = serialization_load<box_type>("b", ar);
436     Объявляет — node_pointer n = raw_apply(ar, version, leafs_level, values_count, parameters, translator, allocators, current_level+1);
437     Вызывает elements.push_back(element_type(b, n))
440   Вызывает auto_remover.release()
441   Возвращает n
443 Иначе
445   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(current_level == leafs_level, "unexpected value")
447   Объявляет — node_pointer n = rtree::create_node<allocators_type, leaf>::apply(allocators);
448   Объявляет — subtree_destroyer auto_remover(n, allocators);
449   Объявляет — leaf & l = rtree::get<leaf>(*n);
451   Операция — typedef typename rtree::elements_type<leaf>::type elements_type;
452   Операция — typedef typename elements_type::value_type element_type;
453   Объявляет — elements_type & elements = rtree::elements(l);
455   Обновляет values_count операцией += с elements_count
457   Вызывает elements.reserve(elements_count)
459   Цикл — for ( size_t i = 0 ; i < elements_count ; ++i )
461     Объявляет — element_type el = serialization_load<element_type>("v", ar);
462     Вызывает elements.push_back(el)
465   Вызывает auto_remover.release()
466   Возвращает n
```

<a id="sym-1653826"></a>

## boost::geometry::index::detail::rtree::const_private_view::const_private_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 488 · function

```
boost::geometry::index::detail::rtree::const_private_view::const_private_view(Rtree const & rt)
```

AST · строки 488–488

```
488 Инициализирует — : m_rtree(rt)
488 Пустое тело функции.
```

<a id="sym-1653827"></a>

## boost::geometry::index::detail::rtree::const_private_view::members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 492 · function

```
members_holder const & boost::geometry::index::detail::rtree::const_private_view::members() const
```

Границы Ctags · строки 492–492

```
492 Возвращает m_rtree.m_members
```

<a id="sym-1653828"></a>

## boost::geometry::index::detail::rtree::const_private_view::const_private_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 495 · prototype

```
boost::geometry::index::detail::rtree::const_private_view::const_private_view(const_private_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653829"></a>

## boost::geometry::index::detail::rtree::const_private_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 496 · prototype

```
const_private_view & boost::geometry::index::detail::rtree::const_private_view::operator =(const_private_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653830"></a>

## boost::geometry::index::detail::rtree::private_view::private_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 513 · function

```
boost::geometry::index::detail::rtree::private_view::private_view(Rtree & rt)
```

AST · строки 513–513

```
513 Инициализирует — : m_rtree(rt)
513 Пустое тело функции.
```

<a id="sym-1653831"></a>

## boost::geometry::index::detail::rtree::private_view::members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 517 · function

```
members_holder & boost::geometry::index::detail::rtree::private_view::members()
```

Границы Ctags · строки 517–517

```
517 Возвращает m_rtree.m_members
```

<a id="sym-1653832"></a>

## boost::geometry::index::detail::rtree::private_view::members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 518 · function

```
members_holder const & boost::geometry::index::detail::rtree::private_view::members() const
```

Границы Ctags · строки 518–518

```
518 Возвращает m_rtree.m_members
```

<a id="sym-1653833"></a>

## boost::geometry::index::detail::rtree::private_view::private_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 521 · prototype

```
boost::geometry::index::detail::rtree::private_view::private_view(private_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653834"></a>

## boost::geometry::index::detail::rtree::private_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 522 · prototype

```
private_view & boost::geometry::index::detail::rtree::private_view::operator =(private_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1653835"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 533 · function

```
void boost::serialization::save(Archive & ar,boost::geometry::index::rtree<V,P,I,E,A> const & rt,unsigned int version)
```

AST · строки 533–559

```
535 Операция — namespace detail = boost::geometry::index::detail;
537 Операция — typedef boost::geometry::index::rtree<V, P, I, E, A> rtree;
538 Операция — typedef detail::rtree::const_private_view<rtree> view;
539 Операция — typedef typename view::translator_type translator_type;
540 Операция — typedef typename view::value_type value_type;
541 Операция — typedef typename view::options_type options_type;
542 Операция — typedef typename view::box_type box_type;
543 Операция — typedef typename view::allocators_type allocators_type;
545 Объявляет — view tree(rt);
547 Вызывает detail::serialization_save(tree.members().parameters(), "parameters", ar)
549 Операция — ar << boost::serialization::make_nvp("values_count", tree.members().values_count)
550 Операция — ar << boost::serialization::make_nvp("leafs_level", tree.members().leafs_level)
552 Если ( tree.members().values_count )
554   Вызывает BOOST_GEOMETRY_INDEX_ASSERT(tree.members().root, "root shouldn't be null_ptr")
556   Объявляет — detail::rtree::visitors::save<Archive, value_type, options_type, translator_type, box_type, allocators_type> save_v(ar, version);
557   Вызывает detail::rtree::apply_visitor(save_v, *tree.members().root)
```

<a id="sym-1653836"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 562 · function

```
void boost::serialization::load(Archive & ar,boost::geometry::index::rtree<V,P,I,E,A> & rt,unsigned int version)
```

AST · строки 562–607

```
564 Операция — namespace detail = boost::geometry::index::detail;
566 Операция — typedef boost::geometry::index::rtree<V, P, I, E, A> rtree;
567 Операция — typedef detail::rtree::private_view<rtree> view;
568 Операция — typedef typename view::size_type size_type;
569 Операция — typedef typename view::translator_type translator_type;
570 Операция — typedef typename view::value_type value_type;
571 Операция — typedef typename view::options_type options_type;
572 Операция — typedef typename view::box_type box_type;
573 Операция — typedef typename view::allocators_type allocators_type;
574 Операция — typedef typename view::members_holder members_holder;
576 Операция — typedef typename options_type::parameters_type parameters_type;
577 Операция — typedef typename allocators_type::node_pointer node_pointer;
578 Операция — typedef detail::rtree::subtree_destroyer<members_holder> subtree_destroyer;
580 Объявляет — view tree(rt);
582 Объявляет — parameters_type params = detail::serialization_load<parameters_type>("parameters", ar);
584 Объявляет — size_type values_count, leafs_level;
585 Операция — ar >> boost::serialization::make_nvp("values_count", values_count)
586 Операция — ar >> boost::serialization::make_nvp("leafs_level", leafs_level)
588 Объявляет — node_pointer n(0);
589 Если ( 0 < values_count )
591   Объявляет — size_type loaded_values_count = 0;
592   Записывает в n значение detail::rtree::load<members_holder> ::apply(ar, version, leafs_level, loaded_values_count, params, tree.members().translator(), tree.members().allocators())
595   Объявляет — subtree_destroyer remover(n, tree.members().allocators());
596   Если ( loaded_values_count != values_count )
597     Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("unexpected number of values"))
598   Вызывает remover.release()
601 Записывает в tree.members().parameters() значение params
602 Записывает в tree.members().values_count значение values_count
603 Записывает в tree.members().leafs_level значение leafs_level
605 Объявляет — subtree_destroyer remover(tree.members().root, tree.members().allocators());
606 Записывает в tree.members().root значение n
```

<a id="sym-1653837"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 610 · function

```
void boost::serialization::serialize(Archive & ar,boost::geometry::index::rtree<V,P,I,E,A> & rt,unsigned int version)
```

Передаёт управление split_free с аргументами ar, rt, version. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает split_free(ar, rt, version)
```

<a id="sym-1653838"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/serialization.hpp, строка 616 · function

```
void boost::serialization::serialize(Archive & ar,boost::geometry::index::rtree<V,P,I,E,A> const & rt,unsigned int version)
```

Передаёт управление split_free с аргументами ar, rt, version. Сам вызов записан как отдельная инструкция.

AST · строки 616–619

```
618 Вызывает split_free(ar, rt, version)
```

<a id="sym-1653839"></a>

## boost::geometry::index::detail::translator_equals::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/translator.hpp, строка 28 · function

```
bool boost::geometry::index::detail::translator_equals::apply(EqualTo const & equal_to,Value const & v1,Value const & v2,Strategy const & strategy)
```

Возвращает результат equal_to с аргументами v1, v2, strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–33

```
32 Возвращает equal_to(v1, v2, strategy)
```

<a id="sym-1653840"></a>

## boost::geometry::index::detail::translator_equals::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/translator.hpp, строка 40 · function

```
bool boost::geometry::index::detail::translator_equals::apply(EqualTo const & equal_to,Value const & v1,Value const & v2,default_strategy const &)
```

Возвращает результат equal_to с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–45

```
44 Возвращает equal_to(v1, v2)
```

<a id="sym-1653841"></a>

## boost::geometry::index::detail::translator::translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/translator.hpp, строка 55 · function

```
boost::geometry::index::detail::translator::translator(IndexableGetter const & i,EqualTo const & e)
```

AST · строки 55–57

```
56 Инициализирует — : IndexableGetter(i), EqualTo(e)
57 Пустое тело функции.
```

<a id="sym-1653842"></a>

## boost::geometry::index::detail::translator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/translator.hpp, строка 60 · function

```
result_type boost::geometry::index::detail::translator::operator ()(Value const & value) const
```

AST · строки 60–63

```
62 Возвращает IndexableGetter::operator()(value)
```

<a id="sym-1653843"></a>

## boost::geometry::index::detail::translator::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/translator.hpp, строка 66 · function

```
bool boost::geometry::index::detail::translator::equals(Value const & v1,Value const & v2,Strategy const & strategy) const
```

AST · строки 66–72

```
68 Возвращает translator_equals < Strategy >::apply(static_cast<EqualTo const&>(*this), v1, v2, strategy)
```

<a id="sym-1653844"></a>

## boost::geometry::index::detail::assign_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/utilities.hpp, строка 23 · function

```
void boost::geometry::index::detail::assign_cond(T & l,T const & r,std::true_type)
```

Выполняет присваивание l из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в l значение r
```

<a id="sym-1653845"></a>

## boost::geometry::index::detail::assign_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/utilities.hpp, строка 29 · function

```
void boost::geometry::index::detail::assign_cond(T &,T const &,std::false_type)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1653846"></a>

## boost::geometry::index::detail::move_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/utilities.hpp, строка 32 · function

```
void boost::geometry::index::detail::move_cond(T & l,T & r,std::true_type)
```

AST · строки 32–35

```
34 Записывает в l значение std::move(r)
```

<a id="sym-1653847"></a>

## boost::geometry::index::detail::move_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/utilities.hpp, строка 38 · function

```
void boost::geometry::index::detail::move_cond(T &,T &,std::false_type)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1653848"></a>

## boost::geometry::index::detail::swap_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/utilities.hpp, строка 41 · function

```
void boost::geometry::index::detail::swap_cond(T & l,T & r,std::true_type)
```

AST · строки 41–44

```
43 Вызывает ::boost::core::invoke_swap(l, r)
```

<a id="sym-1653849"></a>

## boost::geometry::index::detail::swap_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/utilities.hpp, строка 47 · function

```
void boost::geometry::index::detail::swap_cond(T &,T &,std::false_type)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1653850"></a>

## boost::geometry::index::detail::varray_detail::checker::check_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 72 · function

```
void boost::geometry::index::detail::varray_detail::checker::check_capacity(Varray const & v,size_type s)
```

AST · строки 72–77

```
74 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(s <= v.capacity(), "size too big")
76 Вызывает ::boost::ignore_unused(v, s)
```

<a id="sym-1653851"></a>

## boost::geometry::index::detail::varray_detail::checker::throw_out_of_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 79 · function

```
void boost::geometry::index::detail::varray_detail::checker::throw_out_of_bounds(Varray const & v,size_type i)
```

AST · строки 79–85

```
81 Если ( v.size() <= i )
82   Вызывает throw_out_of_range("index out of bounds")
84 Вызывает ::boost::ignore_unused(v, i)
```

<a id="sym-1653852"></a>

## boost::geometry::index::detail::varray_detail::checker::check_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 87 · function

```
void boost::geometry::index::detail::varray_detail::checker::check_index(Varray const & v,size_type i)
```

AST · строки 87–92

```
89 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(i < v.size(), "index out of bounds")
91 Вызывает ::boost::ignore_unused(v, i)
```

<a id="sym-1653853"></a>

## boost::geometry::index::detail::varray_detail::checker::check_not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 94 · function

```
void boost::geometry::index::detail::varray_detail::checker::check_not_empty(Varray const & v)
```

AST · строки 94–99

```
96 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(!v.empty(), "the container is empty")
98 Вызывает ::boost::ignore_unused(v)
```

<a id="sym-1653854"></a>

## boost::geometry::index::detail::varray_detail::checker::check_iterator_end_neq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 101 · function

```
void boost::geometry::index::detail::varray_detail::checker::check_iterator_end_neq(Varray const & v,const_iterator position)
```

AST · строки 101–106

```
103 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(v.begin() <= position && position < v.end(), "iterator out of bounds")
105 Вызывает ::boost::ignore_unused(v, position)
```

<a id="sym-1653855"></a>

## boost::geometry::index::detail::varray_detail::checker::check_iterator_end_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 108 · function

```
void boost::geometry::index::detail::varray_detail::checker::check_iterator_end_eq(Varray const & v,const_iterator position)
```

AST · строки 108–113

```
110 Вызывает BOOST_GEOMETRY_INDEX_ASSERT(v.begin() <= position && position <= v.end(), "iterator out of bounds")
112 Вызывает ::boost::ignore_unused(v, position)
```

<a id="sym-1653856"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 202 · function

```
boost::geometry::index::detail::varray::varray()
```

AST · строки 202–204

```
203 Инициализирует — : m_size(0)
204 Пустое тело функции.
```

<a id="sym-1653857"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 220 · function

```
boost::geometry::index::detail::varray::varray(size_type count)
```

AST · строки 220–224

```
221 Инициализирует — : m_size(0)
223 Вызывает this->resize(count)
```

<a id="sym-1653858"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 241 · function

```
boost::geometry::index::detail::varray::varray(size_type count,value_type const & value)
```

AST · строки 241–245

```
242 Инициализирует — : m_size(0)
244 Вызывает this->resize(count, value)
```

<a id="sym-1653859"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 265 · function

```
boost::geometry::index::detail::varray::varray(Iterator first,Iterator last)
```

AST · строки 265–271

```
266 Инициализирует — : m_size(0)
268 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversal<Iterator>))
270 Вызывает this->assign(first, last)
```

<a id="sym-1653860"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 282 · function

```
boost::geometry::index::detail::varray::varray(varray const & other)
```

AST · строки 282–287

```
283 Инициализирует — : m_size(other.size())
285 Операция — namespace sv = varray_detail;
286 Вызывает sv::uninitialized_copy(other.begin(), other.end(), this->begin())
```

<a id="sym-1653861"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 304 · function

```
boost::geometry::index::detail::varray::varray(varray<value_type,C> const & other)
```

AST · строки 304–311

```
305 Инициализирует — : m_size(other.size())
307 Вызывает errh::check_capacity(*this, other.size())
309 Операция — namespace sv = varray_detail;
310 Вызывает sv::uninitialized_copy(other.begin(), other.end(), this->begin())
```

<a id="sym-1653862"></a>

## boost::geometry::index::detail::varray::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 322 · function

```
varray & boost::geometry::index::detail::varray::operator =(varray const & other)
```

Границы Ctags · строки 322–327

```
324 Вызывает this->assign(other.begin(), other.end())
326 Возвращает *this
```

<a id="sym-1653863"></a>

## boost::geometry::index::detail::varray::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 344 · function

```
varray & boost::geometry::index::detail::varray::operator =(varray<value_type,C> const & other)
```

Границы Ctags · строки 344–349

```
346 Вызывает this->assign(other.begin(), other.end())
348 Возвращает *this
```

<a id="sym-1653864"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 364 · function

```
boost::geometry::index::detail::varray::varray(varray && other)
```

AST · строки 364–370

```
366 Операция — typedef typename vt::use_memop_in_swap_and_move use_memop_in_swap_and_move;
369 Вызывает this->move_ctor_dispatch(other, use_memop_in_swap_and_move())
```

<a id="sym-1653865"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 391 · function

```
boost::geometry::index::detail::varray::varray(varray<value_type,C> && other)
```

AST · строки 391–400

```
392 Инициализирует — : m_size(other.m_size)
394 Вызывает errh::check_capacity(*this, other.size())
396 Операция — typedef typename vt::use_memop_in_swap_and_move use_memop_in_swap_and_move;
399 Вызывает this->move_ctor_dispatch(other, use_memop_in_swap_and_move())
```

<a id="sym-1653866"></a>

## boost::geometry::index::detail::varray::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 415 · function

```
varray & boost::geometry::index::detail::varray::operator =(varray && other)
```

Границы Ctags · строки 415–426

```
417 Если ( &other == this )
418   Возвращает *this
420 Операция — typedef typename vt::use_memop_in_swap_and_move use_memop_in_swap_and_move;
423 Вызывает this->move_assign_dispatch(other, use_memop_in_swap_and_move())
425 Возвращает *this
```

<a id="sym-1653867"></a>

## boost::geometry::index::detail::varray::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 447 · function

```
varray & boost::geometry::index::detail::varray::operator =(varray<value_type,C> && other)
```

Границы Ctags · строки 447–457

```
449 Вызывает errh::check_capacity(*this, other.size())
451 Операция — typedef typename vt::use_memop_in_swap_and_move use_memop_in_swap_and_move;
454 Вызывает this->move_assign_dispatch(other, use_memop_in_swap_and_move())
456 Возвращает *this
```

<a id="sym-1653868"></a>

## boost::geometry::index::detail::varray::~varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 466 · function

```
boost::geometry::index::detail::varray::~varray()
```

AST · строки 466–470

```
468 Операция — namespace sv = varray_detail;
469 Вызывает sv::destroy(this->begin(), this->end())
```

<a id="sym-1653869"></a>

## boost::geometry::index::detail::varray::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 485 · function

```
void boost::geometry::index::detail::varray::swap(varray & other)
```

AST · строки 485–491

```
487 Операция — typedef typename vt::use_optimized_swap use_optimized_swap;
490 Вызывает this->swap_dispatch(other, use_optimized_swap())
```

<a id="sym-1653870"></a>

## boost::geometry::index::detail::varray::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 512 · function

```
void boost::geometry::index::detail::varray::swap(varray<value_type,C> & other)
```

AST · строки 512–521

```
514 Вызывает errh::check_capacity(*this, other.size())
515 Вызывает errh::check_capacity(other, this->size())
517 Операция — typedef typename vt::use_optimized_swap use_optimized_swap;
520 Вызывает this->swap_dispatch(other, use_optimized_swap())
```

<a id="sym-1653871"></a>

## boost::geometry::index::detail::varray::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 538 · function

```
void boost::geometry::index::detail::varray::resize(size_type count)
```

AST · строки 538–554

```
540 Операция — namespace sv = varray_detail;
541 Операция — typedef typename vt::disable_trivial_init dti;
543 Если ( count < m_size )
545   Вызывает sv::destroy(this->begin() + count, this->end())
547 Иначе
549   Вызывает errh::check_capacity(*this, count)
551   Вызывает sv::uninitialized_fill(this->end(), this->begin() + count, dti())
553 Записывает в m_size значение count
```

<a id="sym-1653872"></a>

## boost::geometry::index::detail::varray::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 572 · function

```
void boost::geometry::index::detail::varray::resize(size_type count,value_type const & value)
```

AST · строки 572–586

```
574 Если ( count < m_size )
576   Операция — namespace sv = varray_detail;
577   Вызывает sv::destroy(this->begin() + count, this->end())
579 Иначе
581   Вызывает errh::check_capacity(*this, count)
583   Вызывает std::uninitialized_fill(this->end(), this->begin() + count, value)
585 Записывает в m_size значение count
```

<a id="sym-1653873"></a>

## boost::geometry::index::detail::varray::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 602 · function

```
void boost::geometry::index::detail::varray::reserve(size_type count)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653874"></a>

## boost::geometry::index::detail::varray::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 621 · function

```
void boost::geometry::index::detail::varray::push_back(value_type const & value)
```

AST · строки 621–630

```
623 Операция — typedef typename vt::disable_trivial_init dti;
625 Вызывает errh::check_capacity(*this, m_size + 1)
627 Операция — namespace sv = varray_detail;
628 Вызывает sv::construct(dti(), this->end(), value)
629 Операция — ++m_size
```

<a id="sym-1653875"></a>

## boost::geometry::index::detail::varray::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 646 · function

```
void boost::geometry::index::detail::varray::push_back(value_type && value)
```

AST · строки 646–655

```
648 Операция — typedef typename vt::disable_trivial_init dti;
650 Вызывает errh::check_capacity(*this, m_size + 1)
652 Операция — namespace sv = varray_detail;
653 Вызывает sv::construct(dti(), this->end(), std::move(value))
654 Операция — ++m_size
```

<a id="sym-1653876"></a>

## boost::geometry::index::detail::varray::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 666 · function

```
void boost::geometry::index::detail::varray::pop_back()
```

AST · строки 666–673

```
668 Вызывает errh::check_not_empty(*this)
670 Операция — namespace sv = varray_detail;
671 Вызывает sv::destroy(this->end() - 1)
672 Операция — --m_size
```

<a id="sym-1653877"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 693 · function

```
iterator boost::geometry::index::detail::varray::insert(iterator position,value_type const & value)
```

AST · строки 693–717

```
695 Операция — typedef typename vt::disable_trivial_init dti;
696 Операция — namespace sv = varray_detail;
698 Вызывает errh::check_iterator_end_eq(*this, position)
699 Вызывает errh::check_capacity(*this, m_size + 1)
701 Если ( position == this->end() )
703   Вызывает sv::construct(dti(), position, value)
704   Операция — ++m_size
706 Иначе
709   Объявляет — value_type& r = *(this->end() - 1);
710   Вызывает sv::construct(dti(), this->end(), std::move(r))
711   Операция — ++m_size
712   Вызывает sv::move_backward(position, this->end() - 2, this->end() - 1)
713   Вызывает sv::assign(position, value)
716 Возвращает position
```

<a id="sym-1653878"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 736 · function

```
iterator boost::geometry::index::detail::varray::insert(iterator position,value_type && value)
```

AST · строки 736–760

```
738 Операция — typedef typename vt::disable_trivial_init dti;
739 Операция — namespace sv = varray_detail;
741 Вызывает errh::check_iterator_end_eq(*this, position)
742 Вызывает errh::check_capacity(*this, m_size + 1)
744 Если ( position == this->end() )
746   Вызывает sv::construct(dti(), position, std::move(value))
747   Операция — ++m_size
749 Иначе
752   Объявляет — value_type& r = *(this->end() - 1);
753   Вызывает sv::construct(dti(), this->end(), std::move(r))
754   Операция — ++m_size
755   Вызывает sv::move_backward(position, this->end() - 2, this->end() - 1)
756   Вызывает sv::assign(position, std::move(value))
759 Возвращает position
```

<a id="sym-1653879"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 781 · function

```
iterator boost::geometry::index::detail::varray::insert(iterator position,size_type count,value_type const & value)
```

AST · строки 781–817

```
783 Вызывает errh::check_iterator_end_eq(*this, position)
784 Вызывает errh::check_capacity(*this, m_size + count)
786 Если ( position == this->end() )
788   Вызывает std::uninitialized_fill(position, position + count, value)
789   Обновляет m_size операцией += с count
791 Иначе
793   Операция — namespace sv = varray_detail;
795   Объявляет — difference_type to_move = std::distance(position, this->end());
799   Если ( count < static_cast<size_type>(to_move) )
801     Вызывает sv::uninitialized_move(this->end() - count, this->end(), this->end())
802     Обновляет m_size операцией += с count
803     Вызывает sv::move_backward(position, position + to_move - count, this->end() - count)
804     Вызывает std::fill_n(position, count, value)
806   Иначе
808     Вызывает std::uninitialized_fill(this->end(), position + count, value)
809     Обновляет m_size операцией += с count - to_move
810     Вызывает sv::uninitialized_move(position, position + to_move, position + count)
811     Обновляет m_size операцией += с to_move
812     Вызывает std::fill_n(position, to_move, value)
816 Возвращает position
```

<a id="sym-1653880"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 840 · function

```
iterator boost::geometry::index::detail::varray::insert(iterator position,Iterator first,Iterator last)
```

AST · строки 840–848

```
842 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversal<Iterator>))
844 Операция — typedef typename boost::iterator_traversal<Iterator>::type traversal;
845 Вызывает this->insert_dispatch(position, first, last, traversal())
847 Возвращает position
```

<a id="sym-1653881"></a>

## boost::geometry::index::detail::varray::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 861 · function

```
iterator boost::geometry::index::detail::varray::erase(iterator position)
```

AST · строки 861–875

```
863 Операция — namespace sv = varray_detail;
865 Вызывает errh::check_iterator_end_neq(*this, position)
870 Вызывает sv::move(position + 1, this->end(), position)
871 Вызывает sv::destroy(this->end() - 1)
872 Операция — --m_size
874 Возвращает position
```

<a id="sym-1653882"></a>

## boost::geometry::index::detail::varray::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 891 · function

```
iterator boost::geometry::index::detail::varray::erase(iterator first,iterator last)
```

AST · строки 891–910

```
893 Операция — namespace sv = varray_detail;
895 Вызывает errh::check_iterator_end_eq(*this, first)
896 Вызывает errh::check_iterator_end_eq(*this, last)
898 Объявляет — difference_type n = std::distance(first, last);
905 Вызывает sv::move(last, this->end(), first)
906 Вызывает sv::destroy(this->end() - n, this->end())
907 Обновляет m_size операцией -= с n
909 Возвращает first
```

<a id="sym-1653883"></a>

## boost::geometry::index::detail::varray::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 925 · function

```
void boost::geometry::index::detail::varray::assign(Iterator first,Iterator last)
```

AST · строки 925–931

```
927 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversal<Iterator>))
929 Операция — typedef typename boost::iterator_traversal<Iterator>::type traversal;
930 Вызывает this->assign_dispatch(first, last, traversal())
```

<a id="sym-1653884"></a>

## boost::geometry::index::detail::varray::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 945 · function

```
void boost::geometry::index::detail::varray::assign(size_type count,value_type const & value)
```

AST · строки 945–962

```
947 Если ( count < m_size )
949   Операция — namespace sv = varray_detail;
951   Вызывает std::fill_n(this->begin(), count, value)
952   Вызывает sv::destroy(this->begin() + count, this->end())
954 Иначе
956   Вызывает errh::check_capacity(*this, count)
958   Вызывает std::fill_n(this->begin(), m_size, value)
959   Вызывает std::uninitialized_fill(this->end(), this->begin() + count, value)
961 Записывает в m_size значение count
```

<a id="sym-1653885"></a>

## boost::geometry::index::detail::varray::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 980 · function

```
void boost::geometry::index::detail::varray::emplace_back(Args &&...args)
```

AST · строки 980–989

```
982 Операция — typedef typename vt::disable_trivial_init dti;
984 Вызывает errh::check_capacity(*this, m_size + 1)
986 Операция — namespace sv = varray_detail;
987 Вызывает sv::construct(dti(), this->end(), std::forward<Args>(args)...)
988 Операция — ++m_size
```

<a id="sym-1653886"></a>

## boost::geometry::index::detail::varray::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1010 · function

```
iterator boost::geometry::index::detail::varray::emplace(iterator position,Args &&...args)
```

AST · строки 1010–1042

```
1012 Операция — typedef typename vt::disable_trivial_init dti;
1014 Операция — namespace sv = varray_detail;
1016 Вызывает errh::check_iterator_end_eq(*this, position)
1017 Вызывает errh::check_capacity(*this, m_size + 1)
1019 Если ( position == this->end() )
1021   Вызывает sv::construct(dti(), position, std::forward<Args>(args)...)
1022   Операция — ++m_size
1024 Иначе
1029   Объявляет — value_type& r = *(this->end() - 1);
1030   Вызывает sv::construct(dti(), this->end(), std::move(r))
1031   Операция — ++m_size
1032   Вызывает sv::move_backward(position, this->end() - 2, this->end() - 1)
1034   Объявляет — aligned_storage<sizeof(value_type), alignment_of<value_type>::value> temp_storage;
1035   Объявляет — value_type* val_p = static_cast<value_type*>(temp_storage.address());
1036   Вызывает sv::construct(dti(), val_p, std::forward<Args>(args)...)
1037   Объявляет — sv::scoped_destructor<value_type> d(val_p);
1038   Вызывает sv::assign(position, std::move(*val_p))
1041 Возвращает position
```

<a id="sym-1653887"></a>

## boost::geometry::index::detail::varray::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1051 · function

```
void boost::geometry::index::detail::varray::clear()
```

AST · строки 1051–1056

```
1053 Операция — namespace sv = varray_detail;
1054 Вызывает sv::destroy(this->begin(), this->end())
1055 Записывает в m_size значение 0
```

<a id="sym-1653888"></a>

## boost::geometry::index::detail::varray::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1072 · function

```
reference boost::geometry::index::detail::varray::at(size_type i)
```

AST · строки 1072–1076

```
1074 Вызывает errh::throw_out_of_bounds(*this, i)
1075 Возвращает *(this->begin() + i)
```

<a id="sym-1653889"></a>

## boost::geometry::index::detail::varray::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1092 · function

```
const_reference boost::geometry::index::detail::varray::at(size_type i) const
```

AST · строки 1092–1096

```
1094 Вызывает errh::throw_out_of_bounds(*this, i)
1095 Возвращает *(this->begin() + i)
```

<a id="sym-1653890"></a>

## boost::geometry::index::detail::varray::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1112 · function

```
reference boost::geometry::index::detail::varray::operator [](size_type i)
```

AST · строки 1112–1117

```
1115 Вызывает errh::check_index(*this, i)
1116 Возвращает *(this->begin() + i)
```

<a id="sym-1653891"></a>

## boost::geometry::index::detail::varray::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1133 · function

```
const_reference boost::geometry::index::detail::varray::operator [](size_type i) const
```

AST · строки 1133–1137

```
1135 Вызывает errh::check_index(*this, i)
1136 Возвращает *(this->begin() + i)
```

<a id="sym-1653892"></a>

## boost::geometry::index::detail::varray::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1151 · function

```
reference boost::geometry::index::detail::varray::front()
```

AST · строки 1151–1155

```
1153 Вызывает errh::check_not_empty(*this)
1154 Возвращает *(this->begin())
```

<a id="sym-1653893"></a>

## boost::geometry::index::detail::varray::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1169 · function

```
const_reference boost::geometry::index::detail::varray::front() const
```

AST · строки 1169–1173

```
1171 Вызывает errh::check_not_empty(*this)
1172 Возвращает *(this->begin())
```

<a id="sym-1653894"></a>

## boost::geometry::index::detail::varray::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1187 · function

```
reference boost::geometry::index::detail::varray::back()
```

AST · строки 1187–1191

```
1189 Вызывает errh::check_not_empty(*this)
1190 Возвращает *(this->end() - 1)
```

<a id="sym-1653895"></a>

## boost::geometry::index::detail::varray::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1205 · function

```
const_reference boost::geometry::index::detail::varray::back() const
```

AST · строки 1205–1209

```
1207 Вызывает errh::check_not_empty(*this)
1208 Возвращает *(this->end() - 1)
```

<a id="sym-1653896"></a>

## boost::geometry::index::detail::varray::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1219 · function

```
Value * boost::geometry::index::detail::varray::data()
```

AST · строки 1219–1222

```
1221 Возвращает boost::addressof(*(this->ptr()))
```

<a id="sym-1653897"></a>

## boost::geometry::index::detail::varray::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1232 · function

```
const Value * boost::geometry::index::detail::varray::data() const
```

AST · строки 1232–1235

```
1234 Возвращает boost::addressof(*(this->ptr()))
```

<a id="sym-1653898"></a>

## boost::geometry::index::detail::varray::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1247 · function

```
iterator boost::geometry::index::detail::varray::begin()
```

Возвращает результат this->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1247

```
1247 Возвращает this->ptr()
```

<a id="sym-1653899"></a>

## boost::geometry::index::detail::varray::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1258 · function

```
const_iterator boost::geometry::index::detail::varray::begin() const
```

Возвращает результат this->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1258

```
1258 Возвращает this->ptr()
```

<a id="sym-1653900"></a>

## boost::geometry::index::detail::varray::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1269 · function

```
const_iterator boost::geometry::index::detail::varray::cbegin() const
```

Возвращает результат this->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1269

```
1269 Возвращает this->ptr()
```

<a id="sym-1653901"></a>

## boost::geometry::index::detail::varray::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1280 · function

```
iterator boost::geometry::index::detail::varray::end()
```

AST · строки 1280–1280

```
1280 Возвращает this->begin() + m_size
```

<a id="sym-1653902"></a>

## boost::geometry::index::detail::varray::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1291 · function

```
const_iterator boost::geometry::index::detail::varray::end() const
```

AST · строки 1291–1291

```
1291 Возвращает this->begin() + m_size
```

<a id="sym-1653903"></a>

## boost::geometry::index::detail::varray::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1302 · function

```
const_iterator boost::geometry::index::detail::varray::cend() const
```

AST · строки 1302–1302

```
1302 Возвращает this->cbegin() + m_size
```

<a id="sym-1653904"></a>

## boost::geometry::index::detail::varray::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1314 · function

```
reverse_iterator boost::geometry::index::detail::varray::rbegin()
```

AST · строки 1314–1314

```
1314 Возвращает reverse_iterator(this->end())
```

<a id="sym-1653905"></a>

## boost::geometry::index::detail::varray::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1326 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::rbegin() const
```

AST · строки 1326–1326

```
1326 Возвращает const_reverse_iterator(this->end())
```

<a id="sym-1653906"></a>

## boost::geometry::index::detail::varray::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1338 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::crbegin() const
```

AST · строки 1338–1338

```
1338 Возвращает const_reverse_iterator(this->end())
```

<a id="sym-1653907"></a>

## boost::geometry::index::detail::varray::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1350 · function

```
reverse_iterator boost::geometry::index::detail::varray::rend()
```

AST · строки 1350–1350

```
1350 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1653908"></a>

## boost::geometry::index::detail::varray::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1362 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::rend() const
```

AST · строки 1362–1362

```
1362 Возвращает const_reverse_iterator(this->begin())
```

<a id="sym-1653909"></a>

## boost::geometry::index::detail::varray::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1374 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::crend() const
```

AST · строки 1374–1374

```
1374 Возвращает const_reverse_iterator(this->begin())
```

<a id="sym-1653910"></a>

## boost::geometry::index::detail::varray::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1385 · function

```
size_type boost::geometry::index::detail::varray::capacity()
```

AST · строки 1385–1385

```
1385 Возвращает Capacity
```

<a id="sym-1653911"></a>

## boost::geometry::index::detail::varray::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1396 · function

```
size_type boost::geometry::index::detail::varray::max_size()
```

AST · строки 1396–1396

```
1396 Возвращает Capacity
```

<a id="sym-1653912"></a>

## boost::geometry::index::detail::varray::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1407 · function

```
size_type boost::geometry::index::detail::varray::size() const
```

AST · строки 1407–1407

```
1407 Возвращает m_size
```

<a id="sym-1653913"></a>

## boost::geometry::index::detail::varray::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1419 · function

```
bool boost::geometry::index::detail::varray::empty() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда m_size.

AST · строки 1419–1419

```
1419 Возвращает 0 == m_size
```

<a id="sym-1653914"></a>

## boost::geometry::index::detail::varray::move_ctor_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1428 · function

```
void boost::geometry::index::detail::varray::move_ctor_dispatch(varray<value_type,C> & other,std::true_type)
```

AST · строки 1428–1432

```
1430 Вызывает ::memcpy(this->data(), other.data(), sizeof(Value) * other.m_size)
1431 Записывает в m_size значение other.m_size
```

<a id="sym-1653915"></a>

## boost::geometry::index::detail::varray::move_ctor_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1440 · function

```
void boost::geometry::index::detail::varray::move_ctor_dispatch(varray<value_type,C> & other,std::false_type)
```

AST · строки 1440–1445

```
1442 Операция — namespace sv = varray_detail;
1443 Вызывает sv::uninitialized_move_if_noexcept(other.begin(), other.end(), this->begin())
1444 Записывает в m_size значение other.m_size
```

<a id="sym-1653916"></a>

## boost::geometry::index::detail::varray::move_assign_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1452 · function

```
void boost::geometry::index::detail::varray::move_assign_dispatch(varray<value_type,C> & other,std::true_type)
```

AST · строки 1452–1458

```
1454 Вызывает this->clear()
1456 Вызывает ::memcpy(this->data(), other.data(), sizeof(Value) * other.m_size)
1457 Вызывает std::swap(m_size, other.m_size)
```

<a id="sym-1653917"></a>

## boost::geometry::index::detail::varray::move_assign_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1466 · function

```
void boost::geometry::index::detail::varray::move_assign_dispatch(varray<value_type,C> & other,std::false_type)
```

AST · строки 1466–1481

```
1468 Операция — namespace sv = varray_detail;
1469 Если ( m_size <= static_cast<size_type>(other.size()) )
1471   Вызывает sv::move_if_noexcept(other.begin(), other.begin() + m_size, this->begin())
1473   Вызывает sv::uninitialized_move_if_noexcept(other.begin() + m_size, other.end(), this->end())
1475 Иначе
1477   Вызывает sv::move_if_noexcept(other.begin(), other.end(), this->begin())
1478   Вызывает sv::destroy(this->begin() + other.size(), this->end())
1480 Записывает в m_size значение other.size()
```

<a id="sym-1653918"></a>

## boost::geometry::index::detail::varray::swap_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1488 · function

```
void boost::geometry::index::detail::varray::swap_dispatch(varray<value_type,C> & other,std::true_type)
```

AST · строки 1488–1505

```
1490 Операция — typedef std::conditional_t < (Capacity < C), aligned_storage_type, typename varray<value_type, C>::aligned_storage_type > storage_type;
1497 Объявляет — storage_type temp;
1498 Объявляет — Value* temp_ptr = reinterpret_cast<Value*>(temp.address());
1500 Вызывает ::memcpy(temp_ptr, this->data(), sizeof(Value) * this->size())
1501 Вызывает ::memcpy(this->data(), other.data(), sizeof(Value) * other.size())
1502 Вызывает ::memcpy(other.data(), temp_ptr, sizeof(Value) * this->size())
1504 Вызывает std::swap(m_size, other.m_size)
```

<a id="sym-1653919"></a>

## boost::geometry::index::detail::varray::swap_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1513 · function

```
void boost::geometry::index::detail::varray::swap_dispatch(varray<value_type,C> & other,std::false_type)
```

AST · строки 1513–1525

```
1515 Операция — namespace sv = varray_detail;
1517 Операция — typedef typename vt::use_memop_in_swap_and_move use_memop_in_swap_and_move;
1520 Если ( this->size() < other.size() )
1521   Вызывает swap_dispatch_impl(this->begin(), this->end(), other.begin(), other.end(), use_memop_in_swap_and_move())
1522 Иначе
1523   Вызывает swap_dispatch_impl(other.begin(), other.end(), this->begin(), this->end(), use_memop_in_swap_and_move())
1524 Вызывает std::swap(m_size, other.m_size)
```

<a id="sym-1653920"></a>

## boost::geometry::index::detail::varray::swap_dispatch_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1531 · function

```
void boost::geometry::index::detail::varray::swap_dispatch_impl(iterator first_sm,iterator last_sm,iterator first_la,iterator last_la,std::true_type)
```

AST · строки 1531–1551

```
1536 Операция — namespace sv = varray_detail;
1537 Цикл — for (; first_sm != last_sm ; ++first_sm, ++first_la)
1539   Объявляет — boost::aligned_storage< sizeof(value_type), boost::alignment_of<value_type>::value > temp_storage;
1543   Объявляет — value_type* temp_ptr = reinterpret_cast<value_type*>(temp_storage.address());
1545   Вызывает ::memcpy(temp_ptr, boost::addressof(*first_sm), sizeof(value_type))
1546   Вызывает ::memcpy(boost::addressof(*first_sm), boost::addressof(*first_la), sizeof(value_type))
1547   Вызывает ::memcpy(boost::addressof(*first_la), temp_ptr, sizeof(value_type))
1550 Вызывает ::memcpy(first_sm, first_la, sizeof(value_type) * std::distance(first_la, last_la))
```

<a id="sym-1653921"></a>

## boost::geometry::index::detail::varray::swap_dispatch_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1557 · function

```
void boost::geometry::index::detail::varray::swap_dispatch_impl(iterator first_sm,iterator last_sm,iterator first_la,iterator last_la,std::false_type)
```

AST · строки 1557–1574

```
1562 Операция — namespace sv = varray_detail;
1564 Цикл — for (; first_sm != last_sm ; ++first_sm, ++first_la)
1568   Объявляет — value_type temp(std::move(*first_sm));
1569   Записывает в *first_sm значение std::move(*first_la)
1570   Записывает в *first_la значение std::move(temp)
1572 Вызывает sv::uninitialized_move(first_la, last_la, first_sm)
1573 Вызывает sv::destroy(first_la, last_la)
```

<a id="sym-1653922"></a>

## boost::geometry::index::detail::varray::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1584 · function

```
void boost::geometry::index::detail::varray::insert_dispatch(iterator position,Iterator first,Iterator last,boost::random_access_traversal_tag const &)
```

AST · строки 1584–1606

```
1586 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::RandomAccessTraversal<Iterator>))
1588 Вызывает errh::check_iterator_end_eq(*this, position)
1590 Объявляет — typename boost::iterator_difference<Iterator>::type count = std::distance(first, last);
1593 Вызывает errh::check_capacity(*this, m_size + count)
1595 Если ( position == this->end() )
1597   Операция — namespace sv = varray_detail;
1599   Вызывает sv::uninitialized_copy(first, last, position)
1600   Обновляет m_size операцией += с count
1602 Иначе
1604   Вызывает this->insert_in_the_middle(position, first, last, count)
```

<a id="sym-1653923"></a>

## boost::geometry::index::detail::varray::insert_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1614 · function

```
void boost::geometry::index::detail::varray::insert_dispatch(iterator position,Iterator first,Iterator last,Traversal const &)
```

AST · строки 1614–1638

```
1616 Вызывает errh::check_iterator_end_eq(*this, position)
1618 Если ( position == this->end() )
1620   Операция — namespace sv = varray_detail;
1622   Объявляет — std::ptrdiff_t d = std::distance(position, this->begin() + Capacity);
1623   Объявляет — std::size_t count = sv::uninitialized_copy_s(first, last, position, d);
1625   Вызывает errh::check_capacity(*this, count <= static_cast<std::size_t>(d) ? m_size + count : Capacity + 1)
1627   Обновляет m_size операцией += с count
1629 Иначе
1631   Объявляет — typename boost::iterator_difference<Iterator>::type count = std::distance(first, last);
1634   Вызывает errh::check_capacity(*this, m_size + count)
1636   Вызывает this->insert_in_the_middle(position, first, last, count)
```

<a id="sym-1653924"></a>

## boost::geometry::index::detail::varray::insert_in_the_middle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1646 · function

```
void boost::geometry::index::detail::varray::insert_in_the_middle(iterator position,Iterator first,Iterator last,difference_type count)
```

AST · строки 1646–1672

```
1648 Операция — namespace sv = varray_detail;
1650 Объявляет — difference_type to_move = std::distance(position, this->end());
1654 Если ( count < to_move )
1656   Вызывает sv::uninitialized_move(this->end() - count, this->end(), this->end())
1657   Обновляет m_size операцией += с count
1658   Вызывает sv::move_backward(position, position + to_move - count, this->end() - count)
1659   Вызывает sv::copy(first, last, position)
1661 Иначе
1663   Объявляет — Iterator middle_iter = first;
1664   Вызывает std::advance(middle_iter, to_move)
1666   Вызывает sv::uninitialized_copy(middle_iter, last, this->end())
1667   Обновляет m_size операцией += с count - to_move
1668   Вызывает sv::uninitialized_move(position, position + to_move, position + count)
1669   Обновляет m_size операцией += с to_move
1670   Вызывает sv::copy(first, middle_iter, position)
```

<a id="sym-1653925"></a>

## boost::geometry::index::detail::varray::assign_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1681 · function

```
void boost::geometry::index::detail::varray::assign_dispatch(Iterator first,Iterator last,boost::random_access_traversal_tag const &)
```

AST · строки 1681–1702

```
1683 Операция — namespace sv = varray_detail;
1685 Объявляет — typename boost::iterator_difference<Iterator>::type s = std::distance(first, last);
1688 Вызывает errh::check_capacity(*this, s)
1690 Если ( m_size <= static_cast<size_type>(s) )
1692   Вызывает sv::copy(first, first + m_size, this->begin())
1694   Вызывает sv::uninitialized_copy(first + m_size, last, this->end())
1696 Иначе
1698   Вызывает sv::copy(first, last, this->begin())
1699   Вызывает sv::destroy(this->begin() + s, this->end())
1701 Записывает в m_size значение s
```

<a id="sym-1653926"></a>

## boost::geometry::index::detail::varray::assign_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1709 · function

```
void boost::geometry::index::detail::varray::assign_dispatch(Iterator first,Iterator last,Traversal const &)
```

AST · строки 1709–1728

```
1711 Операция — namespace sv = varray_detail;
1713 Объявляет — size_type s = 0;
1714 Объявляет — iterator it = this->begin();
1716 Цикл — for ( ; it != this->end() && first != last ; ++it, ++first, ++s )
1717   Записывает в *it значение *first
1719 Вызывает sv::destroy(it, this->end())
1721 Объявляет — std::ptrdiff_t d = std::distance(it, this->begin() + Capacity);
1722 Объявляет — std::size_t count = sv::uninitialized_copy_s(first, last, it, d);
1723 Обновляет s операцией += с count
1725 Вызывает errh::check_capacity(*this, count <= static_cast<std::size_t>(d) ? s : Capacity + 1)
1727 Записывает в m_size значение s
```

<a id="sym-1653927"></a>

## boost::geometry::index::detail::varray::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1730 · function

```
pointer boost::geometry::index::detail::varray::ptr()
```

AST · строки 1730–1733

```
1732 Возвращает pointer(static_cast<Value*>(m_storage.address()))
```

<a id="sym-1653928"></a>

## boost::geometry::index::detail::varray::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1735 · function

```
const_pointer boost::geometry::index::detail::varray::ptr() const
```

AST · строки 1735–1738

```
1737 Возвращает const_pointer(static_cast<const Value*>(m_storage.address()))
```

<a id="sym-1653929"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1767 · function

```
boost::geometry::index::detail::varray::varray()
```

AST · строки 1767–1767

```
1767 Пустое тело функции.
```

<a id="sym-1653930"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1770 · function

```
boost::geometry::index::detail::varray::varray(size_type count)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 1770–1773

```
1772 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653931"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1776 · function

```
boost::geometry::index::detail::varray::varray(size_type count,value_type const &)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 1776–1779

```
1778 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653932"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1782 · function

```
boost::geometry::index::detail::varray::varray(varray const &)
```

AST · строки 1782–1785

```
1783 Пустое тело функции.
```

<a id="sym-1653933"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1789 · function

```
boost::geometry::index::detail::varray::varray(varray<value_type,C> const & other)
```

AST · строки 1789–1792

```
1791 Вызывает errh::check_capacity(*this, other.size())
```

<a id="sym-1653934"></a>

## boost::geometry::index::detail::varray::varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1796 · function

```
boost::geometry::index::detail::varray::varray(Iterator first,Iterator last)
```

AST · строки 1796–1799

```
1798 Вызывает errh::check_capacity(*this, std::distance(first, last))
```

<a id="sym-1653935"></a>

## boost::geometry::index::detail::varray::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1802 · function

```
varray & boost::geometry::index::detail::varray::operator =(varray const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1802–1806

```
1805 Возвращает *this
```

<a id="sym-1653936"></a>

## boost::geometry::index::detail::varray::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1810 · function

```
varray & boost::geometry::index::detail::varray::operator =(varray<value_type,C> const & other)
```

Границы Ctags · строки 1810–1814

```
1812 Вызывает errh::check_capacity(*this, other.size())
1813 Возвращает *this
```

<a id="sym-1653937"></a>

## boost::geometry::index::detail::varray::~varray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1817 · function

```
boost::geometry::index::detail::varray::~varray()
```

AST · строки 1817–1817

```
1817 Пустое тело функции.
```

<a id="sym-1653938"></a>

## boost::geometry::index::detail::varray::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1820 · function

```
void boost::geometry::index::detail::varray::resize(size_type count)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 1820–1823

```
1822 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653939"></a>

## boost::geometry::index::detail::varray::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1826 · function

```
void boost::geometry::index::detail::varray::resize(size_type count,value_type const &)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 1826–1829

```
1828 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653940"></a>

## boost::geometry::index::detail::varray::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1833 · function

```
void boost::geometry::index::detail::varray::reserve(size_type count)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 1833–1836

```
1835 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653941"></a>

## boost::geometry::index::detail::varray::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1839 · function

```
void boost::geometry::index::detail::varray::push_back(value_type const &)
```

Передаёт управление errh::check_capacity с аргументами *this, 1. Сам вызов записан как отдельная инструкция.

AST · строки 1839–1842

```
1841 Вызывает errh::check_capacity(*this, 1)
```

<a id="sym-1653942"></a>

## boost::geometry::index::detail::varray::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1845 · function

```
void boost::geometry::index::detail::varray::pop_back()
```

Передаёт управление errh::check_not_empty с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1845–1848

```
1847 Вызывает errh::check_not_empty(*this)
```

<a id="sym-1653943"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1851 · function

```
void boost::geometry::index::detail::varray::insert(iterator position,value_type const &)
```

AST · строки 1851–1855

```
1853 Вызывает errh::check_iterator_end_eq(*this, position)
1854 Вызывает errh::check_capacity(*this, 1)
```

<a id="sym-1653944"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1858 · function

```
void boost::geometry::index::detail::varray::insert(iterator position,size_type count,value_type const &)
```

AST · строки 1858–1862

```
1860 Вызывает errh::check_iterator_end_eq(*this, position)
1861 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653945"></a>

## boost::geometry::index::detail::varray::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1866 · function

```
void boost::geometry::index::detail::varray::insert(iterator,Iterator first,Iterator last)
```

AST · строки 1866–1870

```
1869 Вызывает errh::check_capacity(*this, std::distance(first, last))
```

<a id="sym-1653946"></a>

## boost::geometry::index::detail::varray::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1873 · function

```
void boost::geometry::index::detail::varray::erase(iterator position)
```

Передаёт управление errh::check_iterator_end_neq с аргументами *this, position. Сам вызов записан как отдельная инструкция.

AST · строки 1873–1876

```
1875 Вызывает errh::check_iterator_end_neq(*this, position)
```

<a id="sym-1653947"></a>

## boost::geometry::index::detail::varray::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1879 · function

```
void boost::geometry::index::detail::varray::erase(iterator first,iterator last)
```

AST · строки 1879–1885

```
1881 Вызывает errh::check_iterator_end_eq(*this, first)
1882 Вызывает errh::check_iterator_end_eq(*this, last)
```

<a id="sym-1653948"></a>

## boost::geometry::index::detail::varray::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1889 · function

```
void boost::geometry::index::detail::varray::assign(Iterator first,Iterator last)
```

AST · строки 1889–1893

```
1892 Вызывает errh::check_capacity(*this, std::distance(first, last))
```

<a id="sym-1653949"></a>

## boost::geometry::index::detail::varray::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1896 · function

```
void boost::geometry::index::detail::varray::assign(size_type count,value_type const &)
```

Передаёт управление errh::check_capacity с аргументами *this, count. Сам вызов записан как отдельная инструкция.

AST · строки 1896–1899

```
1898 Вызывает errh::check_capacity(*this, count)
```

<a id="sym-1653950"></a>

## boost::geometry::index::detail::varray::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1902 · function

```
void boost::geometry::index::detail::varray::clear()
```

AST · строки 1902–1902

```
1902 Пустое тело функции.
```

<a id="sym-1653951"></a>

## boost::geometry::index::detail::varray::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1905 · function

```
reference boost::geometry::index::detail::varray::at(size_type i)
```

AST · строки 1905–1909

```
1907 Вызывает errh::throw_out_of_bounds(*this, i)
1908 Возвращает *(this->begin() + i)
```

<a id="sym-1653952"></a>

## boost::geometry::index::detail::varray::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1912 · function

```
const_reference boost::geometry::index::detail::varray::at(size_type i) const
```

AST · строки 1912–1916

```
1914 Вызывает errh::throw_out_of_bounds(*this, i)
1915 Возвращает *(this->begin() + i)
```

<a id="sym-1653953"></a>

## boost::geometry::index::detail::varray::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1919 · function

```
reference boost::geometry::index::detail::varray::operator [](size_type i)
```

AST · строки 1919–1923

```
1921 Вызывает errh::check_index(*this, i)
1922 Возвращает *(this->begin() + i)
```

<a id="sym-1653954"></a>

## boost::geometry::index::detail::varray::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1926 · function

```
const_reference boost::geometry::index::detail::varray::operator [](size_type i) const
```

AST · строки 1926–1930

```
1928 Вызывает errh::check_index(*this, i)
1929 Возвращает *(this->begin() + i)
```

<a id="sym-1653955"></a>

## boost::geometry::index::detail::varray::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1933 · function

```
reference boost::geometry::index::detail::varray::front()
```

AST · строки 1933–1937

```
1935 Вызывает errh::check_not_empty(*this)
1936 Возвращает *(this->begin())
```

<a id="sym-1653956"></a>

## boost::geometry::index::detail::varray::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1940 · function

```
const_reference boost::geometry::index::detail::varray::front() const
```

AST · строки 1940–1944

```
1942 Вызывает errh::check_not_empty(*this)
1943 Возвращает *(this->begin())
```

<a id="sym-1653957"></a>

## boost::geometry::index::detail::varray::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1947 · function

```
reference boost::geometry::index::detail::varray::back()
```

AST · строки 1947–1951

```
1949 Вызывает errh::check_not_empty(*this)
1950 Возвращает *(this->end() - 1)
```

<a id="sym-1653958"></a>

## boost::geometry::index::detail::varray::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1954 · function

```
const_reference boost::geometry::index::detail::varray::back() const
```

AST · строки 1954–1958

```
1956 Вызывает errh::check_not_empty(*this)
1957 Возвращает *(this->end() - 1)
```

<a id="sym-1653959"></a>

## boost::geometry::index::detail::varray::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1961 · function

```
Value * boost::geometry::index::detail::varray::data()
```

AST · строки 1961–1961

```
1961 Возвращает boost::addressof(*(this->ptr()))
```

<a id="sym-1653960"></a>

## boost::geometry::index::detail::varray::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1962 · function

```
const Value * boost::geometry::index::detail::varray::data() const
```

AST · строки 1962–1962

```
1962 Возвращает boost::addressof(*(this->ptr()))
```

<a id="sym-1653961"></a>

## boost::geometry::index::detail::varray::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1965 · function

```
iterator boost::geometry::index::detail::varray::begin()
```

Возвращает результат this->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1965–1965

```
1965 Возвращает this->ptr()
```

<a id="sym-1653962"></a>

## boost::geometry::index::detail::varray::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1966 · function

```
const_iterator boost::geometry::index::detail::varray::begin() const
```

Возвращает результат this->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1966–1966

```
1966 Возвращает this->ptr()
```

<a id="sym-1653963"></a>

## boost::geometry::index::detail::varray::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1967 · function

```
const_iterator boost::geometry::index::detail::varray::cbegin() const
```

Возвращает результат this->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1967–1967

```
1967 Возвращает this->ptr()
```

<a id="sym-1653964"></a>

## boost::geometry::index::detail::varray::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1968 · function

```
iterator boost::geometry::index::detail::varray::end()
```

Возвращает результат this->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1968–1968

```
1968 Возвращает this->begin()
```

<a id="sym-1653965"></a>

## boost::geometry::index::detail::varray::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1969 · function

```
const_iterator boost::geometry::index::detail::varray::end() const
```

Возвращает результат this->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1969–1969

```
1969 Возвращает this->begin()
```

<a id="sym-1653966"></a>

## boost::geometry::index::detail::varray::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1970 · function

```
const_iterator boost::geometry::index::detail::varray::cend() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1970–1970

```
1970 Возвращает this->cbegin()
```

<a id="sym-1653967"></a>

## boost::geometry::index::detail::varray::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1972 · function

```
reverse_iterator boost::geometry::index::detail::varray::rbegin()
```

AST · строки 1972–1972

```
1972 Возвращает reverse_iterator(this->end())
```

<a id="sym-1653968"></a>

## boost::geometry::index::detail::varray::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1973 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::rbegin() const
```

AST · строки 1973–1973

```
1973 Возвращает reverse_iterator(this->end())
```

<a id="sym-1653969"></a>

## boost::geometry::index::detail::varray::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1974 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::crbegin() const
```

AST · строки 1974–1974

```
1974 Возвращает reverse_iterator(this->end())
```

<a id="sym-1653970"></a>

## boost::geometry::index::detail::varray::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1975 · function

```
reverse_iterator boost::geometry::index::detail::varray::rend()
```

AST · строки 1975–1975

```
1975 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1653971"></a>

## boost::geometry::index::detail::varray::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1976 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::rend() const
```

AST · строки 1976–1976

```
1976 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1653972"></a>

## boost::geometry::index::detail::varray::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1977 · function

```
const_reverse_iterator boost::geometry::index::detail::varray::crend() const
```

AST · строки 1977–1977

```
1977 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1653973"></a>

## boost::geometry::index::detail::varray::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1980 · function

```
size_type boost::geometry::index::detail::varray::capacity() const
```

AST · строки 1980–1980

```
1980 Возвращает 0
```

<a id="sym-1653974"></a>

## boost::geometry::index::detail::varray::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1981 · function

```
size_type boost::geometry::index::detail::varray::max_size() const
```

AST · строки 1981–1981

```
1981 Возвращает 0
```

<a id="sym-1653975"></a>

## boost::geometry::index::detail::varray::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1982 · function

```
size_type boost::geometry::index::detail::varray::size() const
```

AST · строки 1982–1982

```
1982 Возвращает 0
```

<a id="sym-1653976"></a>

## boost::geometry::index::detail::varray::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1983 · function

```
bool boost::geometry::index::detail::varray::empty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1983–1983

```
1983 Возвращает true
```

<a id="sym-1653977"></a>

## boost::geometry::index::detail::varray::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1986 · function

```
pointer boost::geometry::index::detail::varray::ptr()
```

AST · строки 1986–1989

```
1988 Возвращает pointer(reinterpret_cast<Value*>(this))
```

<a id="sym-1653978"></a>

## boost::geometry::index::detail::varray::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 1991 · function

```
const_pointer boost::geometry::index::detail::varray::ptr() const
```

AST · строки 1991–1994

```
1993 Возвращает const_pointer(reinterpret_cast<const Value*>(this))
```

<a id="sym-1653979"></a>

## boost::geometry::index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2011 · function

```
bool boost::geometry::index::detail::operator ==(varray<V,C1> const & x,varray<V,C2> const & y)
```

AST · строки 2011–2014

```
2013 Возвращает x.size() == y.size() && std::equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1653980"></a>

## boost::geometry::index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2028 · function

```
bool boost::geometry::index::detail::operator !=(varray<V,C1> const & x,varray<V,C2> const & y)
```

AST · строки 2028–2031

```
2030 Возвращает !(x==y)
```

<a id="sym-1653981"></a>

## boost::geometry::index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2045 · function

```
bool boost::geometry::index::detail::operator <(varray<V,C1> const & x,varray<V,C2> const & y)
```

AST · строки 2045–2048

```
2047 Возвращает std::lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1653982"></a>

## boost::geometry::index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2062 · function

```
bool boost::geometry::index::detail::operator >(varray<V,C1> const & x,varray<V,C2> const & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 2062–2065

```
2064 Возвращает y<x
```

<a id="sym-1653983"></a>

## boost::geometry::index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2079 · function

```
bool boost::geometry::index::detail::operator <=(varray<V,C1> const & x,varray<V,C2> const & y)
```

AST · строки 2079–2082

```
2081 Возвращает !(y<x)
```

<a id="sym-1653984"></a>

## boost::geometry::index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2096 · function

```
bool boost::geometry::index::detail::operator >=(varray<V,C1> const & x,varray<V,C2> const & y)
```

AST · строки 2096–2099

```
2098 Возвращает !(x<y)
```

<a id="sym-1653985"></a>

## boost::geometry::index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray.hpp, строка 2113 · function

```
void boost::geometry::index::detail::swap(varray<V,C1> & x,varray<V,C2> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 2113–2116

```
2115 Вызывает x.swap(y)
```

<a id="sym-1653986"></a>

## boost::geometry::index::detail::varray_detail::destroy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 158 · function

```
void boost::geometry::index::detail::varray_detail::destroy_dispatch(I,I,std::true_type)
```

AST · строки 158–160

```
160 Пустое тело функции.
```

<a id="sym-1653987"></a>

## boost::geometry::index::detail::varray_detail::destroy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 163 · function

```
void boost::geometry::index::detail::varray_detail::destroy_dispatch(I first,I last,std::false_type)
```

AST · строки 163–169

```
166 Операция — typedef typename boost::iterator_value<I>::type value_type;
167 Цикл — for ( ; first != last ; ++first )
168   Вызывает first->~value_type()
```

<a id="sym-1653988"></a>

## boost::geometry::index::detail::varray_detail::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 172 · function

```
void boost::geometry::index::detail::varray_detail::destroy(I first,I last)
```

AST · строки 172–176

```
174 Операция — typedef typename boost::iterator_value<I>::type value_type;
175 Вызывает destroy_dispatch(first, last, std::is_trivially_destructible<value_type>())
```

<a id="sym-1653989"></a>

## boost::geometry::index::detail::varray_detail::destroy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 181 · function

```
void boost::geometry::index::detail::varray_detail::destroy_dispatch(I,std::true_type)
```

AST · строки 181–183

```
183 Пустое тело функции.
```

<a id="sym-1653990"></a>

## boost::geometry::index::detail::varray_detail::destroy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 186 · function

```
void boost::geometry::index::detail::varray_detail::destroy_dispatch(I pos,std::false_type)
```

AST · строки 186–191

```
189 Операция — typedef typename boost::iterator_value<I>::type value_type;
190 Вызывает pos->~value_type()
```

<a id="sym-1653991"></a>

## boost::geometry::index::detail::varray_detail::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 194 · function

```
void boost::geometry::index::detail::varray_detail::destroy(I pos)
```

AST · строки 194–198

```
196 Операция — typedef typename boost::iterator_value<I>::type value_type;
197 Вызывает destroy_dispatch(pos, std::is_trivially_destructible<value_type>())
```

<a id="sym-1653992"></a>

## boost::geometry::index::detail::varray_detail::copy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 203 · function

```
O boost::geometry::index::detail::varray_detail::copy_dispatch(I first,I last,O dst,std::true_type)
```

AST · строки 203–211

```
206 Операция — typedef typename boost::iterator_value<I>::type value_type;
207 Объявляет — typename boost::iterator_difference<I>::type d = std::distance(first, last);
209 Вызывает ::memmove(boost::addressof(*dst), boost::addressof(*first), sizeof(value_type) * d)
210 Возвращает dst + d
```

<a id="sym-1653993"></a>

## boost::geometry::index::detail::varray_detail::copy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 214 · function

```
O boost::geometry::index::detail::varray_detail::copy_dispatch(I first,I last,O dst,std::false_type)
```

Возвращает результат std::copy с аргументами first, last, dst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–218

```
217 Возвращает std::copy(first, last, dst)
```

<a id="sym-1653994"></a>

## boost::geometry::index::detail::varray_detail::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 221 · function

```
O boost::geometry::index::detail::varray_detail::copy(I first,I last,O dst)
```

AST · строки 221–224

```
223 Возвращает copy_dispatch(first, last, dst, is_memop_safe_for_range<I, O>())
```

<a id="sym-1653995"></a>

## boost::geometry::index::detail::varray_detail::uninitialized_copy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 230 · function

```
O boost::geometry::index::detail::varray_detail::uninitialized_copy_dispatch(I first,I last,O dst,std::true_type)
```

AST · строки 230–238

```
233 Операция — typedef typename boost::iterator_value<I>::type value_type;
234 Объявляет — typename boost::iterator_difference<I>::type d = std::distance(first, last);
236 Вызывает ::memcpy(boost::addressof(*dst), boost::addressof(*first), sizeof(value_type) * d)
237 Возвращает dst + d
```

<a id="sym-1653996"></a>

## boost::geometry::index::detail::varray_detail::uninitialized_copy_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 242 · function

```
F boost::geometry::index::detail::varray_detail::uninitialized_copy_dispatch(I first,I last,F dst,std::false_type)
```

Возвращает результат std::uninitialized_copy с аргументами first, last, dst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–246

```
245 Возвращает std::uninitialized_copy(first, last, dst)
```

<a id="sym-1653997"></a>

## boost::geometry::index::detail::varray_detail::uninitialized_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 250 · function

```
F boost::geometry::index::detail::varray_detail::uninitialized_copy(I first,I last,F dst)
```

AST · строки 250–253

```
252 Возвращает uninitialized_copy_dispatch(first, last, dst, is_memop_safe_for_range<I, F>())
```

<a id="sym-1653998"></a>

## boost::geometry::index::detail::varray_detail::uninitialized_move_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 259 · function

```
O boost::geometry::index::detail::varray_detail::uninitialized_move_dispatch(I first,I last,O dst,std::true_type)
```

AST · строки 259–267

```
262 Операция — typedef typename boost::iterator_value<I>::type value_type;
263 Объявляет — typename boost::iterator_difference<I>::type d = std::distance(first, last);
265 Вызывает ::memcpy(boost::addressof(*dst), boost::addressof(*first), sizeof(value_type) * d)
266 Возвращает dst + d
```

<a id="sym-1653999"></a>

## boost::geometry::index::detail::varray_detail::uninitialized_move_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 271 · function

```
O boost::geometry::index::detail::varray_detail::uninitialized_move_dispatch(I first,I last,O dst,std::false_type)
```

AST с фрагментами · строки 271–292

```
276 Объявляет — O o = dst;
278 Фрагмент с неоднозначным синтаксисом — BOOST_TRY { typedef typename std::iterator_traits<O>::value_type value_type;
281 Цикл — for (; first != last; ++first, ++o )
282   Операция — new (boost::addressof(*o)) value_type(std::move(*first))
```

<a id="sym-1654000"></a>

## boost::geometry::index::detail::varray_detail::uninitialized_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/index/detail/varray_detail.hpp, строка 296 · function

```
O boost::geometry::index::detail::varray_detail::uninitialized_move(I first,I last,O dst)
```

AST · строки 296–299

```
298 Возвращает uninitialized_move_dispatch(first, last, dst, is_memop_safe_for_range<I, O>())
```

