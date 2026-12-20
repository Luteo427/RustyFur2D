# Записи 1657001–1658000

[По модулям](README.md) · [Предыдущий том](symbols-1657.md) · [Следующий том](symbols-1659.md)

<a id="sym-1657001"></a>

## boost::geometry::strategy::transform::inverse_transformer::inverse_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/inverse_transformer.hpp, строка 44 · function

```
boost::geometry::strategy::transform::inverse_transformer::inverse_transformer(Transformer const & input)
```

AST · строки 44–47

```
46 Записывает в this->m_matrix значение boost::qvm::inverse(input.matrix())
```

<a id="sym-1657002"></a>

## boost::geometry::strategy::transform::map_transformer::map_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/map_transformer.hpp, строка 58 · function

```
boost::geometry::strategy::transform::map_transformer::map_transformer(B const & box,D const & width,D const & height)
```

AST · строки 58–64

```
60 Вызывает set_transformation( get<min_corner, 0>(box), get<min_corner, 1>(box), get<max_corner, 0>(box), get<max_corner, 1>(box), width, height)
```

<a id="sym-1657003"></a>

## boost::geometry::strategy::transform::map_transformer::map_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/map_transformer.hpp, строка 67 · function

```
boost::geometry::strategy::transform::map_transformer::map_transformer(W const & wx1,W const & wy1,W const & wx2,W const & wy2,D const & width,D const & height)
```

Передаёт управление set_transformation с аргументами wx1, wy1, wx2, wy2, width, height. Сам вызов записан как отдельная инструкция.

AST · строки 67–71

```
70 Вызывает set_transformation(wx1, wy1, wx2, wy2, width, height)
```

<a id="sym-1657004"></a>

## boost::geometry::strategy::transform::map_transformer::set_transformation_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/map_transformer.hpp, строка 76 · function

```
void boost::geometry::strategy::transform::map_transformer::set_transformation_point(W const & wx,W const & wy,P const & px,P const & py,S const & scalex,S const & scaley)
```

AST · строки 76–102

```
82 Объявляет — matrix33 t1;
83 Записывает в qvm::A<0,0>(t1) значение 1
83 Вложенное определение — qvm::A<0,1>(t1) = 0;
83 Записывает в qvm::A<0,2>(t1) значение -wx
84 Вложенное определение — qvm::A<1,0>(t1) = 0;
84 Записывает в qvm::A<1,1>(t1) значение 1
84 Записывает в qvm::A<1,2>(t1) значение -wy
85 Вложенное определение — qvm::A<2,0>(t1) = 0;
85 Вложенное определение — qvm::A<2,1>(t1) = 0;
85 Записывает в qvm::A<2,2>(t1) значение 1
88 Объявляет — matrix33 s;
89 Записывает в qvm::A<0,0>(s) значение scalex
89 Вложенное определение — qvm::A<0,1>(s) = 0;
89 Вложенное определение — qvm::A<0,2>(s) = 0;
90 Вложенное определение — qvm::A<1,0>(s) = 0;
90 Записывает в qvm::A<1,1>(s) значение scaley
90 Вложенное определение — qvm::A<1,2>(s) = 0;
91 Вложенное определение — qvm::A<2,0>(s) = 0;
91 Вложенное определение — qvm::A<2,1>(s) = 0;
91 Записывает в qvm::A<2,2>(s) значение 1
94 Объявляет — matrix33 t2;
95 Записывает в qvm::A<0,0>(t2) значение 1
95 Вложенное определение — qvm::A<0,1>(t2) = 0;
95 Записывает в qvm::A<0,2>(t2) значение px
96 Вложенное определение — qvm::A<1,0>(t2) = 0;
96 Записывает в qvm::A<1,1>(t2) значение 1
96 Записывает в qvm::A<1,2>(t2) значение py
97 Вложенное определение — qvm::A<2,0>(t2) = 0;
97 Вложенное определение — qvm::A<2,1>(t2) = 0;
97 Записывает в qvm::A<2,2>(t2) значение 1
100 Записывает в this->m_matrix значение s * t1
101 Записывает в this->m_matrix значение t2 * this->m_matrix
```

<a id="sym-1657005"></a>

## boost::geometry::strategy::transform::map_transformer::set_transformation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/map_transformer.hpp, строка 106 · function

```
void boost::geometry::strategy::transform::map_transformer::set_transformation(W const & wx1,W const & wy1,W const & wx2,W const & wy2,D const & width,D const & height)
```

AST · строки 106–161

```
109 Объявляет — D px1 = 0;
110 Объявляет — D py1 = 0;
111 Объявляет — D px2 = width;
112 Объявляет — D py2 = height;
115 Операция — typedef typename select_most_precise<D, double>::type type;
120 Объявляет — W wdx = wx2 - wx1;
121 Объявляет — W wdy = wy2 - wy1;
122 Объявляет — type sx = (px2 - px1) / util::numeric_cast<type>(wdx);
123 Объявляет — type sy = (py2 - py1) / util::numeric_cast<type>(wdy);
125 Если (SameScale)
127   Объявляет — type scale = (std::min)(sx, sy);
128   Записывает в sx значение scale
129   Записывает в sy значение scale
133 Объявляет — W wtx = wx1 + wx2;
134 Объявляет — W wty = wy1 + wy2;
135 Объявляет — W two = 2;
136 Объявляет — W wmx = wtx / two;
137 Объявляет — W wmy = wty / two;
138 Объявляет — type pmx = (px1 + px2) / 2.0;
139 Объявляет — type pmy = (py1 + py2) / 2.0;
141 Вызывает set_transformation_point(wmx, wmy, pmx, pmy, sx, sy)
143 Если (Mirror)
146   Объявляет — matrix33 m;
147   Записывает в qvm::A<0,0>(m) значение 1
147   Вложенное определение — qvm::A<0,1>(m) = 0;
147   Вложенное определение — qvm::A<0,2>(m) = 0;
148   Вложенное определение — qvm::A<1,0>(m) = 0;
148   Записывает в qvm::A<1,1>(m) значение -1
148   Вложенное определение — qvm::A<1,2>(m) = 0;
149   Вложенное определение — qvm::A<2,0>(m) = 0;
149   Вложенное определение — qvm::A<2,1>(m) = 0;
149   Записывает в qvm::A<2,2>(m) значение 1
152   Объявляет — matrix33 y;
153   Записывает в qvm::A<0,0>(y) значение 1
153   Вложенное определение — qvm::A<0,1>(y) = 0;
153   Вложенное определение — qvm::A<0,2>(y) = 0;
154   Вложенное определение — qvm::A<1,0>(y) = 0;
154   Записывает в qvm::A<1,1>(y) значение 1
154   Записывает в qvm::A<1,2>(y) значение height
155   Вложенное определение — qvm::A<2,0>(y) = 0;
155   Вложенное определение — qvm::A<2,1>(y) = 0;
155   Записывает в qvm::A<2,2>(y) значение 1
158   Записывает в this->m_matrix значение m * this->m_matrix
159   Записывает в this->m_matrix значение y * this->m_matrix
```

<a id="sym-1657006"></a>

## boost::geometry::strategy::transform::detail::matrix_transformer::set_point_from_vec::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 62 · function

```
void boost::geometry::strategy::transform::detail::matrix_transformer::set_point_from_vec::apply(Point & p,Vector const & v)
```

AST · строки 62–67

```
64 Операция — using coord_t = geometry::coordinate_type_t<Point>;
65 Вызывает set<Dimension>(p, util::numeric_cast<coord_t>(qvm::A<Dimension>(v)))
66 Вызывает set_point_from_vec<Point, Dimension + 1, DimensionCount>::apply(p, v)
```

<a id="sym-1657007"></a>

## boost::geometry::strategy::transform::detail::matrix_transformer::set_point_from_vec::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 78 · function

```
void boost::geometry::strategy::transform::detail::matrix_transformer::set_point_from_vec::apply(Point &,Vector const &)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1657008"></a>

## boost::geometry::strategy::transform::detail::matrix_transformer::set_vec_from_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 90 · function

```
void boost::geometry::strategy::transform::detail::matrix_transformer::set_vec_from_point::apply(Point const & p,Vector & v)
```

AST · строки 90–94

```
92 Записывает в qvm::A<Dimension>(v) значение get<Dimension>(p)
93 Вызывает set_vec_from_point<Point, Dimension + 1, DimensionCount>::apply(p, v)
```

<a id="sym-1657009"></a>

## boost::geometry::strategy::transform::detail::matrix_transformer::set_vec_from_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 105 · function

```
void boost::geometry::strategy::transform::detail::matrix_transformer::set_vec_from_point::apply(Point const &,Vector &)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1657010"></a>

## boost::geometry::strategy::transform::detail::matrix_transformer::matrix_transformer::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 121 · function

```
matrix_type const & boost::geometry::strategy::transform::detail::matrix_transformer::matrix_transformer::matrix() const
```

Границы Ctags · строки 121–121

```
121 Возвращает m_matrix
```

<a id="sym-1657011"></a>

## boost::geometry::strategy::transform::detail::matrix_transformer::matrix_transformer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 123 · function

```
bool boost::geometry::strategy::transform::detail::matrix_transformer::matrix_transformer::apply(P1 const & p1,P2 & p2) const
```

AST · строки 123–134

```
125 Вызывает assert_dimension_greater_equal<P1,Dimension1>()
126 Вызывает assert_dimension_greater_equal<P2,Dimension2>()
127 Объявляет — qvm::vec<ct,Dimension1 + 1> p1temp;
128 Записывает в qvm::A<Dimension1>(p1temp) значение 1
129 Объявляет — qvm::vec<ct,Dimension2 + 1> p2temp;
130 Вызывает set_vec_from_point<P1, 0, Dimension1>::apply(p1, p1temp)
131 Записывает в p2temp значение m_matrix * p1temp
132 Вызывает set_point_from_vec<P2, 0, Dimension2>::apply(p2, p2temp)
133 Возвращает true
```

<a id="sym-1657012"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 160 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(Matrix const & matrix)
```

Передаёт управление qvm::assign с аргументами this->m_matrix, matrix. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает qvm::assign(this->m_matrix, matrix)
```

<a id="sym-1657013"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 164 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1657014"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 174 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(Matrix const & matrix)
```

Передаёт управление qvm::assign с аргументами this->m_matrix, matrix. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает qvm::assign(this->m_matrix, matrix)
```

<a id="sym-1657015"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 179 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1657016"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 181 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(ct const & m_0_0,ct const & m_0_1,ct const & m_0_2,ct const & m_1_0,ct const & m_1_1,ct const & m_1_2,ct const & m_2_0,ct const & m_2_1,ct const & m_2_2)
```

AST · строки 181–189

```
186 Записывает в qvm::A<0,0>(this->m_matrix) значение m_0_0
186 Записывает в qvm::A<0,1>(this->m_matrix) значение m_0_1
186 Записывает в qvm::A<0,2>(this->m_matrix) значение m_0_2
187 Записывает в qvm::A<1,0>(this->m_matrix) значение m_1_0
187 Записывает в qvm::A<1,1>(this->m_matrix) значение m_1_1
187 Записывает в qvm::A<1,2>(this->m_matrix) значение m_1_2
188 Записывает в qvm::A<2,0>(this->m_matrix) значение m_2_0
188 Записывает в qvm::A<2,1>(this->m_matrix) значение m_2_1
188 Записывает в qvm::A<2,2>(this->m_matrix) значение m_2_2
```

<a id="sym-1657017"></a>

## boost::geometry::strategy::transform::matrix_transformer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 192 · function

```
bool boost::geometry::strategy::transform::matrix_transformer::apply(P1 const & p1,P2 & p2) const
```

AST · строки 192–205

```
194 Вызывает assert_dimension_greater_equal<P1, 2>()
195 Вызывает assert_dimension_greater_equal<P2, 2>()
197 Объявляет — ct const& c1 = get<0>(p1);
198 Объявляет — ct const& c2 = get<1>(p1);
200 Операция — using ct2 = geometry::coordinate_type_t<P2>;
201 Вызывает set<0>(p2, util::numeric_cast<ct2>(c1 * qvm::A<0,0>(this->m_matrix) + c2 * qvm::A<0,1>(this->m_matrix) + qvm::A<0,2>(this->m_matrix)))
202 Вызывает set<1>(p2, util::numeric_cast<ct2>(c1 * qvm::A<1,0>(this->m_matrix) + c2 * qvm::A<1,1>(this->m_matrix) + qvm::A<1,2>(this->m_matrix)))
204 Возвращает true
```

<a id="sym-1657018"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 216 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(Matrix const & matrix)
```

Передаёт управление qvm::assign с аргументами this->m_matrix, matrix. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает qvm::assign(this->m_matrix, matrix)
```

<a id="sym-1657019"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 221 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1657020"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 223 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(ct const & m_0_0,ct const & m_0_1,ct const & m_0_2,ct const & m_1_0,ct const & m_1_1,ct const & m_1_2,ct const & m_2_0,ct const & m_2_1,ct const & m_2_2)
```

AST · строки 223–231

```
228 Записывает в qvm::A<0,0>(this->m_matrix) значение m_0_0
228 Записывает в qvm::A<0,1>(this->m_matrix) значение m_0_1
228 Записывает в qvm::A<0,2>(this->m_matrix) значение 0
228 Записывает в qvm::A<0,3>(this->m_matrix) значение m_0_2
229 Записывает в qvm::A<1,0>(this->m_matrix) значение m_1_0
229 Записывает в qvm::A<1,1>(this->m_matrix) значение m_1_1
229 Записывает в qvm::A<1,2>(this->m_matrix) значение 0
229 Записывает в qvm::A<1,3>(this->m_matrix) значение m_1_2
230 Записывает в qvm::A<2,0>(this->m_matrix) значение m_2_0
230 Записывает в qvm::A<2,1>(this->m_matrix) значение m_2_1
230 Записывает в qvm::A<2,2>(this->m_matrix) значение 0
230 Записывает в qvm::A<2,3>(this->m_matrix) значение m_2_2
```

<a id="sym-1657021"></a>

## boost::geometry::strategy::transform::matrix_transformer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 234 · function

```
bool boost::geometry::strategy::transform::matrix_transformer::apply(P1 const & p1,P2 & p2) const
```

AST · строки 234–251

```
236 Вызывает assert_dimension_greater_equal<P1, 3>()
237 Вызывает assert_dimension_greater_equal<P2, 2>()
239 Объявляет — ct const& c1 = get<0>(p1);
240 Объявляет — ct const& c2 = get<1>(p1);
241 Объявляет — ct const& c3 = get<2>(p1);
243 Операция — using ct2 = geometry::coordinate_type_t<P2>;
245 Вызывает set<0>(p2, util::numeric_cast<ct2>( c1 * qvm::A<0,0>(this->m_matrix) + c2 * qvm::A<0,1>(this->m_matrix) + c3 * qvm::A<0,2>(this->m_matrix) + qvm::A<0,3>(this->m_matrix)))
247 Вызывает set<1>(p2, util::numeric_cast<ct2>( c1 * qvm::A<1,0>(this->m_matrix) + c2 * qvm::A<1,1>(this->m_matrix) + c3 * qvm::A<1,2>(this->m_matrix) + qvm::A<1,3>(this->m_matrix)))
250 Возвращает true
```

<a id="sym-1657022"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 262 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(Matrix const & matrix)
```

Передаёт управление qvm::assign с аргументами this->m_matrix, matrix. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает qvm::assign(this->m_matrix, matrix)
```

<a id="sym-1657023"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 267 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1657024"></a>

## boost::geometry::strategy::transform::matrix_transformer::matrix_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 269 · function

```
boost::geometry::strategy::transform::matrix_transformer::matrix_transformer(ct const & m_0_0,ct const & m_0_1,ct const & m_0_2,ct const & m_0_3,ct const & m_1_0,ct const & m_1_1,ct const & m_1_2,ct const & m_1_3,ct const & m_2_0,ct const & m_2_1,ct const & m_2_2,ct const & m_2_3,ct const & m_3_0,ct const & m_3_1,ct const & m_3_2,ct const & m_3_3)
```

AST · строки 269–280

```
276 Записывает в qvm::A<0,0>(this->m_matrix) значение m_0_0
276 Записывает в qvm::A<0,1>(this->m_matrix) значение m_0_1
276 Записывает в qvm::A<0,2>(this->m_matrix) значение m_0_2
276 Записывает в qvm::A<0,3>(this->m_matrix) значение m_0_3
277 Записывает в qvm::A<1,0>(this->m_matrix) значение m_1_0
277 Записывает в qvm::A<1,1>(this->m_matrix) значение m_1_1
277 Записывает в qvm::A<1,2>(this->m_matrix) значение m_1_2
277 Записывает в qvm::A<1,3>(this->m_matrix) значение m_1_3
278 Записывает в qvm::A<2,0>(this->m_matrix) значение m_2_0
278 Записывает в qvm::A<2,1>(this->m_matrix) значение m_2_1
278 Записывает в qvm::A<2,2>(this->m_matrix) значение m_2_2
278 Записывает в qvm::A<2,3>(this->m_matrix) значение m_2_3
279 Записывает в qvm::A<3,0>(this->m_matrix) значение m_3_0
279 Записывает в qvm::A<3,1>(this->m_matrix) значение m_3_1
279 Записывает в qvm::A<3,2>(this->m_matrix) значение m_3_2
279 Записывает в qvm::A<3,3>(this->m_matrix) значение m_3_3
```

<a id="sym-1657025"></a>

## boost::geometry::strategy::transform::matrix_transformer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 283 · function

```
bool boost::geometry::strategy::transform::matrix_transformer::apply(P1 const & p1,P2 & p2) const
```

AST · строки 283–302

```
285 Вызывает assert_dimension_greater_equal<P1, 3>()
286 Вызывает assert_dimension_greater_equal<P2, 3>()
288 Объявляет — ct const& c1 = get<0>(p1);
289 Объявляет — ct const& c2 = get<1>(p1);
290 Объявляет — ct const& c3 = get<2>(p1);
292 Операция — using ct2 = geometry::coordinate_type_t<P2>;
294 Вызывает set<0>(p2, util::numeric_cast<ct2>( c1 * qvm::A<0,0>(this->m_matrix) + c2 * qvm::A<0,1>(this->m_matrix) + c3 * qvm::A<0,2>(this->m_matrix) + qvm::A<0,3>(this->m_matrix)))
296 Вызывает set<1>(p2, util::numeric_cast<ct2>( c1 * qvm::A<1,0>(this->m_matrix) + c2 * qvm::A<1,1>(this->m_matrix) + c3 * qvm::A<1,2>(this->m_matrix) + qvm::A<1,3>(this->m_matrix)))
298 Вызывает set<2>(p2, util::numeric_cast<ct2>( c1 * qvm::A<2,0>(this->m_matrix) + c2 * qvm::A<2,1>(this->m_matrix) + c3 * qvm::A<2,2>(this->m_matrix) + qvm::A<2,3>(this->m_matrix)))
301 Возвращает true
```

<a id="sym-1657026"></a>

## boost::geometry::strategy::transform::translate_transformer::translate_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 331 · function

```
boost::geometry::strategy::transform::translate_transformer::translate_transformer(CalculationType const & translate_x,CalculationType const & translate_y,CalculationType const &=0)
```

AST · строки 331–338

```
334 Инициализирует — : matrix_transformer<CalculationType, 2, 2>( 1, 0, translate_x, 0, 1, translate_y, 0, 0, 1)
338 Пустое тело функции.
```

<a id="sym-1657027"></a>

## boost::geometry::strategy::transform::translate_transformer::translate_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 346 · function

```
boost::geometry::strategy::transform::translate_transformer::translate_transformer(CalculationType const & translate_x,CalculationType const & translate_y,CalculationType const & translate_z)
```

AST · строки 346–354

```
349 Инициализирует — : matrix_transformer<CalculationType, 3, 3>( 1, 0, 0, translate_x, 0, 1, 0, translate_y, 0, 0, 1, translate_z, 0, 0, 0, 1)
354 Пустое тело функции.
```

<a id="sym-1657028"></a>

## boost::geometry::strategy::transform::scale_transformer::scale_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 385 · function

```
boost::geometry::strategy::transform::scale_transformer::scale_transformer(CalculationType const & scale)
```

AST · строки 385–390

```
387 Вызывает boost::qvm::set_identity(this->m_matrix)
388 Обновляет this->m_matrix операцией *= с scale
389 Записывает в qvm::A<Dimension1,Dimension1>(this->m_matrix) значение 1
```

<a id="sym-1657029"></a>

## boost::geometry::strategy::transform::scale_transformer::scale_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 398 · function

```
boost::geometry::strategy::transform::scale_transformer::scale_transformer(CalculationType const & scale_x,CalculationType const & scale_y,CalculationType const &=0)
```

AST · строки 398–405

```
401 Инициализирует — : matrix_transformer<CalculationType, 2, 2>( scale_x, 0, 0, 0, scale_y, 0, 0, 0, 1)
405 Пустое тело функции.
```

<a id="sym-1657030"></a>

## boost::geometry::strategy::transform::scale_transformer::scale_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 408 · function

```
boost::geometry::strategy::transform::scale_transformer::scale_transformer(CalculationType const & scale)
```

AST · строки 408–413

```
409 Инициализирует — : matrix_transformer<CalculationType, 2, 2>( scale, 0, 0, 0, scale, 0, 0, 0, 1)
413 Пустое тело функции.
```

<a id="sym-1657031"></a>

## boost::geometry::strategy::transform::scale_transformer::scale_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 421 · function

```
boost::geometry::strategy::transform::scale_transformer::scale_transformer(CalculationType const & scale_x,CalculationType const & scale_y,CalculationType const & scale_z)
```

AST · строки 421–429

```
424 Инициализирует — : matrix_transformer<CalculationType, 3, 3>( scale_x, 0, 0, 0, 0, scale_y, 0, 0, 0, 0, scale_z, 0, 0, 0, 0, 1)
429 Пустое тело функции.
```

<a id="sym-1657032"></a>

## boost::geometry::strategy::transform::scale_transformer::scale_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 432 · function

```
boost::geometry::strategy::transform::scale_transformer::scale_transformer(CalculationType const & scale)
```

AST · строки 432–438

```
433 Инициализирует — : matrix_transformer<CalculationType, 3, 3>( scale, 0, 0, 0, 0, scale, 0, 0, 0, 0, scale, 0, 0, 0, 0, 1)
438 Пустое тело функции.
```

<a id="sym-1657033"></a>

## boost::geometry::strategy::transform::detail::as_radian::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 456 · function

```
T boost::geometry::strategy::transform::detail::as_radian::get(T const & value)
```

AST · строки 456–459

```
458 Возвращает value
```

<a id="sym-1657034"></a>

## boost::geometry::strategy::transform::detail::as_radian::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 466 · function

```
T boost::geometry::strategy::transform::detail::as_radian::get(T const & value)
```

AST · строки 466–470

```
468 Операция — typedef typename promote_floating_point<T>::type promoted_type;
469 Возвращает value * math::d2r<promoted_type>()
```

<a id="sym-1657035"></a>

## boost::geometry::strategy::transform::detail::rad_rotate_transformer::rad_rotate_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 485 · function

```
boost::geometry::strategy::transform::detail::rad_rotate_transformer::rad_rotate_transformer(CalculationType const & angle)
```

AST · строки 485–490

```
486 Инициализирует — : transform::matrix_transformer<CalculationType, Dimension1, Dimension2>( cos(angle), sin(angle), 0, -sin(angle), cos(angle), 0, 0, 0, 1)
490 Пустое тело функции.
```

<a id="sym-1657036"></a>

## boost::geometry::strategy::transform::rotate_transformer::rotate_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/matrix_transformers.hpp, строка 520 · function

```
boost::geometry::strategy::transform::rotate_transformer::rotate_transformer(CalculationType const & angle)
```

AST · строки 520–525

```
521 Инициализирует — : detail::rad_rotate_transformer < CalculationType, Dimension1, Dimension2 >(detail::as_radian<DegreeOrRadian>::get(angle))
525 Пустое тело функции.
```

<a id="sym-1657037"></a>

## boost::geometry::strategy::transform::srs_forward_transformer::srs_forward_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 36 · function

```
boost::geometry::strategy::transform::srs_forward_transformer::srs_forward_transformer()
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-1657038"></a>

## boost::geometry::strategy::transform::srs_forward_transformer::srs_forward_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 40 · function

```
boost::geometry::strategy::transform::srs_forward_transformer::srs_forward_transformer(Parameters const & parameters)
```

AST · строки 40–42

```
41 Инициализирует — : m_proj_or_transform(parameters)
42 Пустое тело функции.
```

<a id="sym-1657039"></a>

## boost::geometry::strategy::transform::srs_forward_transformer::srs_forward_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 45 · function

```
boost::geometry::strategy::transform::srs_forward_transformer::srs_forward_transformer(Parameters1 const & parameters1,Parameters2 const & parameters2)
```

AST · строки 45–47

```
46 Инициализирует — : m_proj_or_transform(parameters1, parameters2)
47 Пустое тело функции.
```

<a id="sym-1657040"></a>

## boost::geometry::strategy::transform::srs_forward_transformer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 50 · function

```
bool boost::geometry::strategy::transform::srs_forward_transformer::apply(Geometry1 const & g1,Geometry2 & g2) const
```

Возвращает результат m_proj_or_transform.forward с аргументами g1, g2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает m_proj_or_transform.forward(g1, g2)
```

<a id="sym-1657041"></a>

## boost::geometry::strategy::transform::srs_inverse_transformer::srs_inverse_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 73 · function

```
boost::geometry::strategy::transform::srs_inverse_transformer::srs_inverse_transformer()
```

AST · строки 73–74

```
74 Пустое тело функции.
```

<a id="sym-1657042"></a>

## boost::geometry::strategy::transform::srs_inverse_transformer::srs_inverse_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 77 · function

```
boost::geometry::strategy::transform::srs_inverse_transformer::srs_inverse_transformer(Parameters const & parameters)
```

AST · строки 77–79

```
78 Инициализирует — : m_proj_or_transform(parameters)
79 Пустое тело функции.
```

<a id="sym-1657043"></a>

## boost::geometry::strategy::transform::srs_inverse_transformer::srs_inverse_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 82 · function

```
boost::geometry::strategy::transform::srs_inverse_transformer::srs_inverse_transformer(Parameters1 const & parameters1,Parameters2 const & parameters2)
```

AST · строки 82–84

```
83 Инициализирует — : m_proj_or_transform(parameters1, parameters2)
84 Пустое тело функции.
```

<a id="sym-1657044"></a>

## boost::geometry::strategy::transform::srs_inverse_transformer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategies/transform/srs_transformer.hpp, строка 87 · function

```
bool boost::geometry::strategy::transform::srs_inverse_transformer::apply(Geometry1 const & g1,Geometry2 & g2) const
```

Возвращает результат m_proj_or_transform.inverse с аргументами g1, g2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает m_proj_or_transform.inverse(g1, g2)
```

<a id="sym-1657045"></a>

## boost::geometry::strategy::area::cartesian::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/area.hpp, строка 74 · function

```
boost::geometry::strategy::area::cartesian::state::state()
```

AST · строки 74–79

```
75 Инициализирует — : sum(0)
78 Вызывает assert_dimension<Geometry, 2>()
```

<a id="sym-1657046"></a>

## boost::geometry::strategy::area::cartesian::state::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/area.hpp, строка 82 · function

```
return_type boost::geometry::strategy::area::cartesian::state::area() const
```

AST · строки 82–86

```
84 Объявляет — return_type const two = 2;
85 Возвращает sum / two
```

<a id="sym-1657047"></a>

## boost::geometry::strategy::area::cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/area.hpp, строка 92 · function

```
void boost::geometry::strategy::area::cartesian::apply(PointOfSegment const & p1,PointOfSegment const & p2,state<Geometry> & st)
```

AST · строки 92–112

```
96 Операция — typedef typename state<Geometry>::return_type return_type;
110 Обновляет st.sum операцией += с (return_type(get<0>(p1)) + return_type(get<0>(p2))) * (return_type(get<1>(p1)) - return_type(get<1>(p2)))
```

<a id="sym-1657048"></a>

## boost::geometry::strategy::area::cartesian::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/area.hpp, строка 115 · function

```
auto boost::geometry::strategy::area::cartesian::result(state<Geometry> & st)
```

Возвращает результат st.area без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает st.area()
```

<a id="sym-1657049"></a>

## boost::geometry::strategy::area::cartesian_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/area_box.hpp, строка 41 · function

```
auto boost::geometry::strategy::area::cartesian_box::apply(Box const & box)
```

AST · строки 41–47

```
43 Операция — typedef typename result_type<Box>::type return_type;
45 Возвращает return_type(get<max_corner, 0>(box) - get<min_corner, 0>(box)) * return_type(get<max_corner, 1>(box) - get<min_corner, 1>(box))
```

<a id="sym-1657050"></a>

## boost::geometry::strategy::envelope::cartesian::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope.hpp, строка 49 · function

```
boost::range_iterator<Range const>::type boost::geometry::strategy::envelope::cartesian::begin(Range const & range)
```

Возвращает результат boost::begin с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает boost::begin(range)
```

<a id="sym-1657051"></a>

## boost::geometry::strategy::envelope::cartesian::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope.hpp, строка 55 · function

```
boost::range_iterator<Range const>::type boost::geometry::strategy::envelope::cartesian::end(Range const & range)
```

Возвращает результат boost::end с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает boost::end(range)
```

<a id="sym-1657052"></a>

## boost::geometry::strategy::envelope::cartesian::multi_state::multi_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope.hpp, строка 65 · function

```
boost::geometry::strategy::envelope::cartesian::multi_state::multi_state()
```

AST · строки 65–67

```
66 Инициализирует — : m_initialized(false)
67 Пустое тело функции.
```

<a id="sym-1657053"></a>

## boost::geometry::strategy::envelope::cartesian::multi_state::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope.hpp, строка 69 · function

```
void boost::geometry::strategy::envelope::cartesian::multi_state::apply(Box const & single_box)
```

AST · строки 69–80

```
71 Если (! m_initialized)
73   Записывает в m_box значение single_box
74   Записывает в m_initialized значение true
76 Иначе
78   Вызывает strategy::expand::cartesian_box::apply(m_box, single_box)
```

<a id="sym-1657054"></a>

## boost::geometry::strategy::envelope::cartesian::multi_state::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope.hpp, строка 82 · function

```
void boost::geometry::strategy::envelope::cartesian::multi_state::result(Box & box)
```

AST · строки 82–92

```
84 Если (m_initialized)
86   Записывает в box значение m_box
88 Иначе
90   Вызывает geometry::detail::envelope::initialize<Box, 0, dimension<Box>::value>::apply(box)
```

<a id="sym-1657055"></a>

## boost::geometry::detail::envelope::envelope_indexed_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_box.hpp, строка 57 · function

```
void boost::geometry::detail::envelope::envelope_indexed_box::apply(BoxIn const & box_in,BoxOut & mbr)
```

AST · строки 57–69

```
59 Объявляет — detail::indexed_point_view<BoxIn const, Index> box_in_corner(box_in);
60 Объявляет — detail::indexed_point_view<BoxOut, Index> mbr_corner(mbr);
62 Вызывает detail::conversion::point_to_point < detail::indexed_point_view<BoxIn const, Index>, detail::indexed_point_view<BoxOut, Index>, Dimension, DimensionCount >::apply(box_in_corner, mbr_corner)
```

<a id="sym-1657056"></a>

## boost::geometry::strategy::envelope::cartesian_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_box.hpp, строка 86 · function

```
void boost::geometry::strategy::envelope::cartesian_box::apply(BoxIn const & box_in,BoxOut & mbr)
```

AST · строки 86–97

```
88 Вызывает geometry::detail::envelope::envelope_indexed_box < min_corner, 0, dimension<BoxIn>::value >::apply(box_in, mbr)
93 Вызывает geometry::detail::envelope::envelope_indexed_box < max_corner, 0, dimension<BoxIn>::value >::apply(box_in, mbr)
```

<a id="sym-1657057"></a>

## boost::geometry::strategy::envelope::cartesian_boxes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_boxes.hpp, строка 35 · function

```
void boost::geometry::strategy::envelope::cartesian_boxes::apply(state<Box> & st,Box const & box)
```

AST · строки 35–46

```
37 Если (! st.m_initialized)
39   Записывает в st.m_box значение box
40   Записывает в st.m_initialized значение true
42 Иначе
44   Вызывает strategy::expand::cartesian_box::apply(st.m_box, box)
```

<a id="sym-1657058"></a>

## boost::geometry::strategy::envelope::cartesian_boxes::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_boxes.hpp, строка 49 · function

```
void boost::geometry::strategy::envelope::cartesian_boxes::result(state<Box> const & st,Box & box)
```

AST · строки 49–59

```
51 Если (st.m_initialized)
53   Записывает в box значение st.m_box
55 Иначе
57   Вызывает geometry::detail::envelope::initialize<Box, 0, dimension<Box>::value>::apply(box)
```

<a id="sym-1657059"></a>

## boost::geometry::strategy::envelope::cartesian_multipoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_multipoint.hpp, строка 36 · function

```
void boost::geometry::strategy::envelope::cartesian_multipoint::apply(MultiPoint const & multipoint,Box & mbr)
```

AST · строки 36–39

```
38 Вызывает apply(boost::begin(multipoint), boost::end(multipoint), mbr)
```

<a id="sym-1657060"></a>

## boost::geometry::strategy::envelope::cartesian_multipoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_multipoint.hpp, строка 43 · function

```
void boost::geometry::strategy::envelope::cartesian_multipoint::apply(Iterator it,Iterator last,Box & mbr)
```

AST · строки 43–58

```
47 Вызывает geometry::detail::envelope::initialize<Box, 0, dimension<Box>::value>::apply(mbr)
49 Если (it != last)
51   Вызывает strategy::envelope::cartesian_point::apply(*it, mbr)
53   Цикл — for (++it; it != last; ++it)
55     Вызывает strategy::expand::cartesian_point::apply(mbr, *it)
```

<a id="sym-1657061"></a>

## boost::geometry::detail::envelope::envelope_one_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_point.hpp, строка 47 · function

```
void boost::geometry::detail::envelope::envelope_one_point::apply(Point const & point,Box & mbr)
```

AST · строки 47–57

```
49 Объявляет — detail::indexed_point_view<Box, Index> box_corner(mbr);
50 Вызывает detail::conversion::point_to_point < Point, detail::indexed_point_view<Box, Index>, Dimension, DimensionCount >::apply(point, box_corner)
```

<a id="sym-1657062"></a>

## boost::geometry::detail::envelope::envelope_one_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_point.hpp, строка 60 · function

```
void boost::geometry::detail::envelope::envelope_one_point::apply(Point const & point,Box & mbr)
```

AST · строки 60–64

```
62 Вызывает apply<min_corner>(point, mbr)
63 Вызывает apply<max_corner>(point, mbr)
```

<a id="sym-1657063"></a>

## boost::geometry::strategy::envelope::cartesian_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_point.hpp, строка 78 · function

```
void boost::geometry::strategy::envelope::cartesian_point::apply(Point const & point,Box & mbr)
```

AST · строки 78–84

```
80 Вызывает geometry::detail::envelope::envelope_one_point < 0, dimension<Point>::value >::apply(point, mbr)
```

<a id="sym-1657064"></a>

## boost::geometry::strategy::envelope::cartesian_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_range.hpp, строка 30 · function

```
void boost::geometry::strategy::envelope::cartesian_range::apply(Range const & range,Box & mbr)
```

AST · строки 30–49

```
32 Объявляет — auto it = boost::begin(range);
33 Объявляет — auto const end = boost::end(range);
34 Если (it == end)
37   Вызывает geometry::detail::envelope::initialize<Box>::apply(mbr)
38   Завершает вызов без значения
42 Вызывает envelope::cartesian_point::apply(*it, mbr)
45 Цикл — for (++it; it != end; ++it)
47   Вызывает expand::cartesian_point::apply(mbr, *it)
```

<a id="sym-1657065"></a>

## boost::geometry::strategy::envelope::detail::envelope_one_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_segment.hpp, строка 34 · function

```
void boost::geometry::strategy::envelope::detail::envelope_one_segment::apply(Point const & p1,Point const & p2,Box & mbr)
```

AST · строки 34–47

```
38 Вызывает geometry::detail::envelope::envelope_one_point < Dimension, DimensionCount >::apply(p1, mbr)
43 Вызывает strategy::expand::detail::point_loop < Dimension, DimensionCount >::apply(mbr, p2)
```

<a id="sym-1657066"></a>

## boost::geometry::strategy::envelope::cartesian_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/envelope_segment.hpp, строка 62 · function

```
void boost::geometry::strategy::envelope::cartesian_segment::apply(Point const & point1,Point const & point2,Box & box)
```

AST · строки 62–69

```
64 Вызывает strategy::envelope::detail::envelope_one_segment < 0, dimension<Point>::value >::apply(point1, point2, box)
```

<a id="sym-1657067"></a>

## boost::geometry::strategy::expand::cartesian_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/expand_box.hpp, строка 38 · function

```
void boost::geometry::strategy::expand::cartesian_box::apply(BoxOut & box_out,BoxIn const & box_in)
```

AST · строки 38–44

```
40 Вызывает geometry::detail::expand::expand_indexed < 0, dimension<BoxIn>::value >::apply(box_out, box_in)
```

<a id="sym-1657068"></a>

## boost::geometry::strategy::expand::detail::point_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/expand_point.hpp, строка 52 · function

```
void boost::geometry::strategy::expand::detail::point_loop::apply(Box & box,Point const & source)
```

AST · строки 52–75

```
54 Операция — typedef typename select_coordinate_type < Point, Box >::type coordinate_type;
59 Объявляет — std::less<coordinate_type> less;
60 Объявляет — std::greater<coordinate_type> greater;
62 Объявляет — coordinate_type const coord = get<Dimension>(source);
64 Если (less(coord, get<min_corner, Dimension>(box)))
66   Вызывает set<min_corner, Dimension>(box, coord)
69 Если (greater(coord, get<max_corner, Dimension>(box)))
71   Вызывает set<max_corner, Dimension>(box, coord)
74 Вызывает point_loop<Dimension + 1, DimensionCount>::apply(box, source)
```

<a id="sym-1657069"></a>

## boost::geometry::strategy::expand::detail::point_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/expand_point.hpp, строка 83 · function

```
void boost::geometry::strategy::expand::detail::point_loop::apply(Box &,Point const &)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1657070"></a>

## boost::geometry::strategy::expand::cartesian_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/expand_point.hpp, строка 94 · function

```
void boost::geometry::strategy::expand::cartesian_point::apply(Box & box,Point const & point)
```

AST · строки 94–100

```
96 Вызывает expand::detail::point_loop < 0, dimension<Point>::value >::apply(box, point)
```

<a id="sym-1657071"></a>

## boost::geometry::strategy::expand::cartesian_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/expand_segment.hpp, строка 40 · function

```
void boost::geometry::strategy::expand::cartesian_segment::apply(Box & box,Segment const & segment)
```

AST · строки 40–46

```
42 Вызывает geometry::detail::expand::expand_indexed < 0, dimension<Segment>::value >::apply(box, segment)
```

<a id="sym-1657072"></a>

## boost::geometry::strategy::in_circle::in_circle_robust::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/in_circle_robust.hpp, строка 36 · function

```
int boost::geometry::strategy::in_circle::in_circle_robust::apply(P1 const & p1,P2 const & p2,P3 const & p3,P const & p)
```

AST · строки 36–54

```
38 Объявляет — std::array<CalculationType, 2> pa { { boost::geometry::get<0>(p1), boost::geometry::get<1>(p1) }};
40 Объявляет — std::array<CalculationType, 2> pb { { boost::geometry::get<0>(p2), boost::geometry::get<1>(p2) }};
42 Объявляет — std::array<CalculationType, 2> pc { { boost::geometry::get<0>(p3), boost::geometry::get<1>(p3) }};
44 Объявляет — std::array<CalculationType, 2> pd { { boost::geometry::get<0>(p), boost::geometry::get<1>(p) }};
46 Объявляет — CalculationType det = boost::geometry::detail::precise_math::incircle < CalculationType, Robustness >(pa, pb, pc, pd);
52 Возвращает det > 0 ? 1 : det < 0 ? -1 : 0
```

<a id="sym-1657073"></a>

## boost::geometry::strategy::area::precise_cartesian::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/precise_area.hpp, строка 66 · function

```
boost::geometry::strategy::area::precise_cartesian::state::state()
```

AST · строки 66–72

```
67 Инициализирует — : sum1(0) , sum2(0)
71 Вызывает assert_dimension<Geometry, 2>()
```

<a id="sym-1657074"></a>

## boost::geometry::strategy::area::precise_cartesian::state::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/precise_area.hpp, строка 75 · function

```
return_type boost::geometry::strategy::area::precise_cartesian::state::area() const
```

AST · строки 75–79

```
77 Объявляет — return_type const two = 2;
78 Возвращает (sum1 + sum2) / two
```

<a id="sym-1657075"></a>

## boost::geometry::strategy::area::precise_cartesian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/precise_area.hpp, строка 86 · function

```
void boost::geometry::strategy::area::precise_cartesian::apply(PointOfSegment const & p1,PointOfSegment const & p2,state<Geometry> & st)
```

AST · строки 86–99

```
90 Операция — typedef typename state<Geometry>::return_type return_type;
92 Объявляет — auto const det = (return_type(get<0>(p1)) + return_type(get<0>(p2))) * (return_type(get<1>(p1)) - return_type(get<1>(p2)));
95 Объявляет — auto const res = boost::geometry::detail::precise_math::two_sum(st.sum1, det);
97 Записывает в st.sum1 значение res[0]
98 Обновляет st.sum2 операцией += с res[1]
```

<a id="sym-1657076"></a>

## boost::geometry::strategy::area::precise_cartesian::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/precise_area.hpp, строка 102 · function

```
auto boost::geometry::strategy::area::precise_cartesian::result(state<Geometry> & st)
```

Возвращает результат st.area без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает st.area()
```

<a id="sym-1657077"></a>

## boost::geometry::strategy::side::side_by_triangle::eps_policy::eps_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 59 · function

```
boost::geometry::strategy::side::side_by_triangle::eps_policy::eps_policy()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1657078"></a>

## boost::geometry::strategy::side::side_by_triangle::eps_policy::eps_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 61 · function

```
boost::geometry::strategy::side::side_by_triangle::eps_policy::eps_policy(Type const & a,Type const & b,Type const & c,Type const & d)
```

AST · строки 61–63

```
62 Инициализирует — : policy(a, b, c, d)
63 Пустое тело функции.
```

<a id="sym-1657079"></a>

## boost::geometry::strategy::side::side_by_triangle::eps_empty::eps_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 69 · function

```
boost::geometry::strategy::side::side_by_triangle::eps_empty::eps_empty()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1657080"></a>

## boost::geometry::strategy::side::side_by_triangle::eps_empty::eps_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 71 · function

```
boost::geometry::strategy::side::side_by_triangle::eps_empty::eps_empty(Type const &,Type const &,Type const &,Type const &)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1657081"></a>

## boost::geometry::strategy::side::side_by_triangle::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 94 · function

```
PromotedType boost::geometry::strategy::side::side_by_triangle::side_value(P1 const & p1,P2 const & p2,P const & p,EpsPolicy & eps_policy)
```

AST · строки 94–117

```
96 Объявляет — CoordinateType const x = get<0>(p);
97 Объявляет — CoordinateType const y = get<1>(p);
99 Объявляет — CoordinateType const sx1 = get<0>(p1);
100 Объявляет — CoordinateType const sy1 = get<1>(p1);
101 Объявляет — CoordinateType const sx2 = get<0>(p2);
102 Объявляет — CoordinateType const sy2 = get<1>(p2);
104 Объявляет — PromotedType const dx = sx2 - sx1;
105 Объявляет — PromotedType const dy = sy2 - sy1;
106 Объявляет — PromotedType const dpx = x - sx1;
107 Объявляет — PromotedType const dpy = y - sy1;
109 Записывает в eps_policy значение EpsPolicy(dx, dy, dpx, dpy)
111 Возвращает geometry::detail::determinant<PromotedType> ( dx, dy, dpx, dpy )
```

<a id="sym-1657082"></a>

## boost::geometry::strategy::side::side_by_triangle::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 128 · function

```
PromotedType boost::geometry::strategy::side::side_by_triangle::side_value(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 128–132

```
130 Объявляет — eps_empty dummy;
131 Возвращает side_value<CoordinateType, PromotedType>(p1, p2, p, dummy)
```

<a id="sym-1657083"></a>

## boost::geometry::strategy::side::side_by_triangle::compute_side_value::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 144 · function

```
PromotedType boost::geometry::strategy::side::side_by_triangle::compute_side_value::apply(P1 const & p1,P2 const & p2,P const & p,EpsPolicy & epsp)
```

AST · строки 144–147

```
146 Возвращает side_value<CoordinateType, PromotedType>(p1, p2, p, epsp)
```

<a id="sym-1657084"></a>

## boost::geometry::strategy::side::side_by_triangle::compute_side_value::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 154 · function

```
PromotedType boost::geometry::strategy::side::side_by_triangle::compute_side_value::apply(P1 const & p1,P2 const & p2,P const & p,EpsPolicy & epsp)
```

AST · строки 154–202

```
159 Если (equals_point_point(p1, p2) || equals_point_point(p1, p) || equals_point_point(p2, p))
163   Возвращает PromotedType(0)
176 Операция — using less = compare::cartesian<compare::less, compare::equals_epsilon>;
178 Если (less::apply(p, p1))
180   Если (less::apply(p, p2))
183     Возвращает side_value<CoordinateType, PromotedType>(p, p1, p2, epsp)
185   Иначе
188     Возвращает side_value<CoordinateType, PromotedType>(p2, p, p1, epsp)
192 Если (less::apply(p1, p2))
195   Возвращает side_value<CoordinateType, PromotedType>(p1, p2, p, epsp)
197 Иначе
200   Возвращает side_value<CoordinateType, PromotedType>(p2, p, p1, epsp)
```

<a id="sym-1657085"></a>

## boost::geometry::strategy::side::side_by_triangle::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 207 · function

```
int boost::geometry::strategy::side::side_by_triangle::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 207–235

```
209 Объявляет — constexpr bool are_all_integral_coordinates = std::is_integral<coordinate_type_t<P1>>::value && std::is_integral<coordinate_type_t<P2>>::value && std::is_integral<coordinate_type_t<P>>::value;
217 Операция — using coor_t = typename select_calculation_type_alt<CalculationType, P1, P2, P>::type;
218 Операция — using promoted_t = std::conditional_t < are_all_integral_coordinates, typename promote_integral<coor_t>::type, typename select_most_precise<coor_t, double>::type >;
225 Объявляет — eps_policy< math::detail::equals_factor_policy<promoted_t> > epsp;
226 Объявляет — promoted_t const s = compute_side_value < coor_t, promoted_t, are_all_integral_coordinates >::apply(p1, p2, p, epsp);
231 Объявляет — static promoted_t const zero = promoted_t();
232 Возвращает math::detail::equals_by_policy(s, zero, epsp.policy) ? 0 : s > zero ? 1 : -1
```

<a id="sym-1657086"></a>

## boost::geometry::strategy::side::side_by_triangle::equals_point_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_by_triangle.hpp, строка 239 · function

```
bool boost::geometry::strategy::side::side_by_triangle::equals_point_point(P1 const & p1,P2 const & p2)
```

Возвращает результат strategy::within::cartesian_point_point::apply с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает strategy::within::cartesian_point_point::apply(p1, p2)
```

<a id="sym-1657087"></a>

## boost::geometry::strategy::side::side_non_robust::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_non_robust.hpp, строка 46 · function

```
int boost::geometry::strategy::side::side_non_robust::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 46–91

```
48 Операция — typedef typename select_calculation_type_alt < CalculationType, P1, P2, P >::type CoordinateType;
55 Операция — typedef typename select_most_precise < CoordinateType, double >::type PromotedType;
61 Объявляет — CoordinateType const x = get<0>(p);
62 Объявляет — CoordinateType const y = get<1>(p);
64 Объявляет — CoordinateType const sx1 = get<0>(p1);
65 Объявляет — CoordinateType const sy1 = get<1>(p1);
66 Объявляет — CoordinateType const sx2 = get<0>(p2);
67 Объявляет — CoordinateType const sy2 = get<1>(p2);
78 Объявляет — PromotedType const dx = sx2 - sx1;
79 Объявляет — PromotedType const dy = sy2 - sy1;
80 Объявляет — PromotedType const dpx = x - sx1;
81 Объявляет — PromotedType const dpy = y - sy1;
83 Объявляет — PromotedType sv = geometry::detail::determinant<PromotedType> ( dx, dy, dpx, dpy );
88 Объявляет — PromotedType const zero = PromotedType();
90 Возвращает sv == zero ? 0 : sv > zero ? 1 : -1
```

<a id="sym-1657088"></a>

## boost::geometry::strategy::side::epsilon_equals_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 41 · function

```
bool boost::geometry::strategy::side::epsilon_equals_policy::apply(T1 const & a,T2 const & b,Policy const & policy)
```

Возвращает результат boost::geometry::math::detail::equals_by_policy с аргументами a, b, policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает boost::geometry::math::detail::equals_by_policy(a, b, policy)
```

<a id="sym-1657089"></a>

## boost::geometry::strategy::side::fp_equals_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 51 · function

```
bool boost::geometry::strategy::side::fp_equals_policy::apply(T1 const & a,T2 const & b,Policy const &)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 51–54

```
53 Возвращает a == b
```

<a id="sym-1657090"></a>

## boost::geometry::strategy::side::side_robust::epsilon_policy::epsilon_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 80 · function

```
boost::geometry::strategy::side::side_robust::epsilon_policy::epsilon_policy()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1657091"></a>

## boost::geometry::strategy::side::side_robust::epsilon_policy::epsilon_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 83 · function

```
boost::geometry::strategy::side::side_robust::epsilon_policy::epsilon_policy(Type const & a,Type const & b,Type const & c,Type const & d)
```

AST · строки 83–85

```
84 Инициализирует — : m_policy(a, b, c, d)
85 Пустое тело функции.
```

<a id="sym-1657092"></a>

## boost::geometry::strategy::side::side_robust::epsilon_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 91 · function

```
bool boost::geometry::strategy::side::side_robust::epsilon_policy::apply(T1 a,T2 b) const
```

Возвращает результат EqualsPolicy::apply с аргументами a, b, m_policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает EqualsPolicy::apply(a, b, m_policy)
```

<a id="sym-1657093"></a>

## boost::geometry::strategy::side::side_robust::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 111 · function

```
PromotedType boost::geometry::strategy::side::side_robust::side_value(P1 const & p1,P2 const & p2,P const & p,EpsPolicyInternal & eps_policy)
```

AST · строки 111–128

```
116 Операция — using vec2d = ::boost::geometry::detail::precise_math::vec2d<PromotedType>;
117 Объявляет — vec2d pa;
118 Записывает в pa.x значение get<0>(p1)
119 Записывает в pa.y значение get<1>(p1)
120 Объявляет — vec2d pb;
121 Записывает в pb.x значение get<0>(p2)
122 Записывает в pb.y значение get<1>(p2)
123 Объявляет — vec2d pc;
124 Записывает в pc.x значение get<0>(p)
125 Записывает в pc.y значение get<1>(p)
126 Возвращает ::boost::geometry::detail::precise_math::orient2d <PromotedType, Robustness>(pa, pb, pc, eps_policy)
```

<a id="sym-1657094"></a>

## boost::geometry::strategy::side::side_robust::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 139 · function

```
auto boost::geometry::strategy::side::side_robust::side_value(P1 const & p1,P2 const & p2,P const & p,EpsPolicyInternal &)
```

AST · строки 139–143

```
142 Возвращает side_non_robust<>::apply(p1, p2, p)
```

<a id="sym-1657095"></a>

## boost::geometry::strategy::side::side_robust::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/cartesian/side_robust.hpp, строка 152 · function

```
int boost::geometry::strategy::side::side_robust::apply(P1 const & p1,P2 const & p2,P const & p)
```

AST · строки 152–175

```
154 Операция — using coordinate_type = typename select_calculation_type_alt < CalculationType, P1, P2, P >::type;
162 Операция — using promoted_type = typename select_most_precise < coordinate_type, double >::type;
168 Объявляет — epsilon_policy<promoted_type> epsp;
169 Объявляет — promoted_type sv = side_value<promoted_type>(p1, p2, p, epsp);
170 Объявляет — promoted_type const zero = promoted_type();
172 Возвращает epsp.apply(sv, zero) ? 0 : sv > zero ? 1 : -1
```

<a id="sym-1657096"></a>

## boost::geometry::strategy::area::geographic::spheroid_constants::spheroid_constants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 101 · function

```
boost::geometry::strategy::area::geographic::spheroid_constants::spheroid_constants(Spheroid const & spheroid)
```

AST · строки 101–123

```
102 Инициализирует — : m_spheroid(spheroid) , m_a2(math::sqr(get_radius<0>(spheroid))) , m_e2(formula::eccentricity_sqr<calc_t>(spheroid)) , m_ep2(m_e2 / (calc_t(1.0) - m_e2)) , m_ep(math::sqrt(m_ep2)) , m_c2(formula_dispatch::authalic_radius_sqr < calc_t, Spheroid, srs_spheroid_tag >::apply(m_a2, m_e2)) , m_f(formula::flattening<calc_t>(spheroid))
113 Операция — typedef geometry::formula::area_formulas < calc_t, SeriesOrderNorm, ExpandEpsN > area_formulas;
118 Объявляет — calc_t const n = m_f / (calc_t(2) - m_f);
122 Вызывает area_formulas::evaluate_coeffs_n(n, m_coeffs_var)
```

<a id="sym-1657097"></a>

## boost::geometry::strategy::area::geographic::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 135 · function

```
boost::geometry::strategy::area::geographic::state::state()
```

AST · строки 135–139

```
136 Инициализирует — : m_excess_sum(0) , m_correction_sum(0) , m_crosses_prime_meridian(0)
139 Пустое тело функции.
```

<a id="sym-1657098"></a>

## boost::geometry::strategy::area::geographic::state::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 142 · function

```
return_type boost::geometry::strategy::area::geographic::state::area(spheroid_constants const & spheroid_const) const
```

AST · строки 142–179

```
144 Объявляет — return_type result;
146 Объявляет — return_type const spherical_term = spheroid_const.m_c2 * m_excess_sum;
147 Объявляет — return_type const ellipsoidal_term = spheroid_const.m_e2 * spheroid_const.m_a2 * m_correction_sum;
152 Объявляет — return_type sum = math::abs(ellipsoidal_term/spherical_term) > 0.01 ? spherical_term : spherical_term + ellipsoidal_term;
156 Если (m_crosses_prime_meridian % 2 == 1)
158   Объявляет — std::size_t times_crosses_prime_meridian = 1 + (m_crosses_prime_meridian / 2);
161   Записывает в result значение return_type(2.0) * geometry::math::pi<return_type>() * spheroid_const.m_c2 * return_type(times_crosses_prime_meridian) - geometry::math::abs(sum)
167   Если (geometry::math::sign<return_type>(sum) == 1)
169     Записывает в result значение - result
173 Иначе
175   Записывает в result значение sum
178 Возвращает result
```

<a id="sym-1657099"></a>

## boost::geometry::strategy::area::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 189 · function

```
boost::geometry::strategy::area::geographic::geographic(Spheroid const & spheroid=Spheroid ())
```

AST · строки 189–191

```
190 Инициализирует — : m_spheroid_constants(spheroid)
191 Пустое тело функции.
```

<a id="sym-1657100"></a>

## boost::geometry::strategy::area::geographic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 194 · function

```
void boost::geometry::strategy::area::geographic::apply(PointOfSegment const & p1,PointOfSegment const & p2,state<Geometry> & st) const
```

AST · строки 194–227

```
198 Операция — using CT = typename result_type<Geometry>::type;
201 Если (! geometry::math::equals(get<0>(p1), get<0>(p2)))
203   Операция — typedef geometry::formula::area_formulas < CT, SeriesOrderNorm, ExpandEpsN > area_formulas;
209   Если (area_formulas::crosses_prime_meridian(p1, p2))
211     Операция — st.m_crosses_prime_meridian++
215   Если (! (geometry::math::equals(get<1>(p1), 0) && geometry::math::equals(get<1>(p2), 0)))
218     Объявляет — auto result = area_formulas::template ellipsoidal < FormulaPolicy::template inverse >(p1, p2, m_spheroid_constants);
223     Обновляет st.m_excess_sum операцией += с result.spherical_term
224     Обновляет st.m_correction_sum операцией += с result.ellipsoidal_term
```

<a id="sym-1657101"></a>

## boost::geometry::strategy::area::geographic::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 231 · function

```
result_type<Geometry>::type boost::geometry::strategy::area::geographic::result(state<Geometry> const & st) const
```

Возвращает результат st.area с аргументами m_spheroid_constants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает st.area(m_spheroid_constants)
```

<a id="sym-1657102"></a>

## boost::geometry::strategy::area::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area.hpp, строка 236 · function

```
Spheroid boost::geometry::strategy::area::geographic::model() const
```

AST · строки 236–239

```
238 Возвращает m_spheroid_constants.m_spheroid
```

<a id="sym-1657103"></a>

## boost::geometry::strategy::area::geographic_box::geographic_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area_box.hpp, строка 75 · prototype

```
boost::geometry::strategy::area::geographic_box::geographic_box()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1657104"></a>

## boost::geometry::strategy::area::geographic_box::geographic_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area_box.hpp, строка 77 · function

```
boost::geometry::strategy::area::geographic_box::geographic_box(Spheroid const & spheroid)
```

AST · строки 77–79

```
78 Инициализирует — : m_spheroid(spheroid)
79 Пустое тело функции.
```

<a id="sym-1657105"></a>

## boost::geometry::strategy::area::geographic_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area_box.hpp, строка 82 · function

```
auto boost::geometry::strategy::area::geographic_box::apply(Box const & box) const
```

AST · строки 82–173

```
84 Операция — typedef typename result_type<Box>::type return_type;
86 Объявляет — return_type const c0 = 0;
88 Объявляет — return_type x_min = get_as_radian<min_corner, 0>(box);
89 Объявляет — return_type y_min = get_as_radian<min_corner, 1>(box);
90 Объявляет — return_type x_max = get_as_radian<max_corner, 0>(box);
91 Объявляет — return_type y_max = get_as_radian<max_corner, 1>(box);
93 Вызывает math::normalize_spheroidal_box_coordinates<radian>(x_min, y_min, x_max, y_max)
95 Если (x_min == x_max || y_max == y_min)
97   Возвращает c0
100 Объявляет — return_type const e2 = formula::eccentricity_sqr<return_type>(m_spheroid);
102 Объявляет — return_type const x_diff = x_max - x_min;
103 Объявляет — return_type const sin_y_min = sin(y_min);
104 Объявляет — return_type const sin_y_max = sin(y_max);
106 Если (math::equals(e2, c0))
109   Объявляет — return_type const a = get_radius<0>(m_spheroid);
110   Возвращает x_diff * (sin_y_max - sin_y_min) * a * a
113 Объявляет — return_type const c1 = 1;
114 Объявляет — return_type const c2 = 2;
115 Объявляет — return_type const b = get_radius<2>(m_spheroid);
145 Объявляет — return_type const comp0_min = c1 / (c1 - e2 * sin_y_min * sin_y_min);
146 Объявляет — return_type const comp0_max = c1 / (c1 - e2 * sin_y_max * sin_y_max);
149 Объявляет — return_type comp1_min = 0, comp1_max = 0;
150 Если (e2 > c0)
152   Объявляет — return_type const e = math::sqrt(e2);
153   Объявляет — return_type const e_sin_y_min = e * sin_y_min;
154   Объявляет — return_type const e_sin_y_max = e * sin_y_max;
156   Записывает в comp1_min значение e_sin_y_min == c0 ? c1 : atanh(e_sin_y_min) / e_sin_y_min
157   Записывает в comp1_max значение e_sin_y_max == c0 ? c1 : atanh(e_sin_y_max) / e_sin_y_max
159 Иначе
161   Объявляет — return_type const ea = math::sqrt(-e2);
162   Объявляет — return_type const ea_sin_y_min = ea * sin_y_min;
163   Объявляет — return_type const ea_sin_y_max = ea * sin_y_max;
165   Записывает в comp1_min значение ea_sin_y_min == c0 ? c1 : atan(ea_sin_y_min) / ea_sin_y_min
166   Записывает в comp1_max значение ea_sin_y_max == c0 ? c1 : atan(ea_sin_y_max) / ea_sin_y_max
169 Объявляет — return_type const comp01_min = sin_y_min * (comp0_min + comp1_min);
170 Объявляет — return_type const comp01_max = sin_y_max * (comp0_max + comp1_max);
172 Возвращает b * b * x_diff * (comp01_max - comp01_min) / c2
```

<a id="sym-1657106"></a>

## boost::geometry::strategy::area::geographic_box::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/area_box.hpp, строка 175 · function

```
Spheroid boost::geometry::strategy::area::geographic_box::model() const
```

AST · строки 175–178

```
177 Возвращает m_spheroid
```

<a id="sym-1657107"></a>

## boost::geometry::strategy::envelope::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope.hpp, строка 52 · function

```
boost::geometry::strategy::envelope::geographic::geographic()
```

AST · строки 52–54

```
53 Инициализирует — : m_spheroid()
54 Пустое тело функции.
```

<a id="sym-1657108"></a>

## boost::geometry::strategy::envelope::geographic::geographic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope.hpp, строка 56 · function

```
boost::geometry::strategy::envelope::geographic::geographic(Spheroid const & spheroid)
```

AST · строки 56–58

```
57 Инициализирует — : m_spheroid(spheroid)
58 Пустое тело функции.
```

<a id="sym-1657109"></a>

## boost::geometry::strategy::envelope::geographic::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope.hpp, строка 60 · function

```
Spheroid boost::geometry::strategy::envelope::geographic::model() const
```

AST · строки 60–63

```
62 Возвращает m_spheroid
```

<a id="sym-1657110"></a>

## boost::geometry::strategy::envelope::geographic_linestring::geographic_linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 37 · function

```
boost::geometry::strategy::envelope::geographic_linestring::geographic_linestring()
```

AST · строки 37–39

```
38 Инициализирует — : m_spheroid()
39 Пустое тело функции.
```

<a id="sym-1657111"></a>

## boost::geometry::strategy::envelope::geographic_linestring::geographic_linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 41 · function

```
boost::geometry::strategy::envelope::geographic_linestring::geographic_linestring(Spheroid const & spheroid)
```

AST · строки 41–43

```
42 Инициализирует — : m_spheroid(spheroid)
43 Пустое тело функции.
```

<a id="sym-1657112"></a>

## boost::geometry::strategy::envelope::geographic_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 46 · function

```
void boost::geometry::strategy::envelope::geographic_linestring::apply(Range const & range,Box & mbr) const
```

AST · строки 46–57

```
48 Объявляет — auto const envelope_s = envelope::geographic_segment < FormulaPolicy, Spheroid, CalculationType >(m_spheroid);
52 Объявляет — auto const expand_s = expand::geographic_segment < FormulaPolicy, Spheroid, CalculationType >(m_spheroid);
56 Вызывает detail::spheroidal_linestring(range, mbr, envelope_s, expand_s)
```

<a id="sym-1657113"></a>

## boost::geometry::strategy::envelope::geographic_linestring::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 59 · function

```
Spheroid boost::geometry::strategy::envelope::geographic_linestring::model() const
```

AST · строки 59–62

```
61 Возвращает m_spheroid
```

<a id="sym-1657114"></a>

## boost::geometry::strategy::envelope::geographic_ring::geographic_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 79 · function

```
boost::geometry::strategy::envelope::geographic_ring::geographic_ring()
```

AST · строки 79–81

```
80 Инициализирует — : m_spheroid()
81 Пустое тело функции.
```

<a id="sym-1657115"></a>

## boost::geometry::strategy::envelope::geographic_ring::geographic_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 83 · function

```
boost::geometry::strategy::envelope::geographic_ring::geographic_ring(Spheroid const & spheroid)
```

AST · строки 83–85

```
84 Инициализирует — : m_spheroid(spheroid)
85 Пустое тело функции.
```

<a id="sym-1657116"></a>

## boost::geometry::strategy::envelope::geographic_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 88 · function

```
void boost::geometry::strategy::envelope::geographic_ring::apply(Range const & range,Box & mbr) const
```

AST · строки 88–103

```
90 Объявляет — auto const envelope_s = envelope::geographic_segment < FormulaPolicy, Spheroid, CalculationType >(m_spheroid);
94 Объявляет — auto const expand_s = expand::geographic_segment < FormulaPolicy, Spheroid, CalculationType >(m_spheroid);
98 Объявляет — auto const within_s = within::detail::spherical_winding_base < envelope::detail::side_of_pole<CalculationType>, CalculationType >();
102 Вызывает detail::spheroidal_ring(range, mbr, envelope_s, expand_s, within_s)
```

<a id="sym-1657117"></a>

## boost::geometry::strategy::envelope::geographic_ring::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_range.hpp, строка 105 · function

```
Spheroid boost::geometry::strategy::envelope::geographic_ring::model() const
```

AST · строки 105–108

```
107 Возвращает m_spheroid
```

<a id="sym-1657118"></a>

## boost::geometry::strategy::envelope::geographic_segment::geographic_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_segment.hpp, строка 42 · function

```
boost::geometry::strategy::envelope::geographic_segment::geographic_segment()
```

AST · строки 42–44

```
43 Инициализирует — : m_spheroid()
44 Пустое тело функции.
```

<a id="sym-1657119"></a>

## boost::geometry::strategy::envelope::geographic_segment::geographic_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_segment.hpp, строка 46 · function

```
boost::geometry::strategy::envelope::geographic_segment::geographic_segment(Spheroid const & spheroid)
```

AST · строки 46–48

```
47 Инициализирует — : m_spheroid(spheroid)
48 Пустое тело функции.
```

<a id="sym-1657120"></a>

## boost::geometry::strategy::envelope::geographic_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_segment.hpp, строка 51 · function

```
void boost::geometry::strategy::envelope::geographic_segment::apply(Point const & point1,Point const & point2,Box & box) const
```

AST · строки 51–86

```
53 Объявляет — Point p1_normalized, p2_normalized;
54 Вызывает strategy::normalize::spherical_point::apply(point1, p1_normalized)
55 Вызывает strategy::normalize::spherical_point::apply(point2, p2_normalized)
57 Объявляет — geometry::strategy::azimuth::geographic < FormulaPolicy, Spheroid, CalculationType > azimuth_geographic(m_spheroid);
64 Операция — typedef typename geometry::detail::cs_angular_units < Point >::type units_type;
70 Вызывает strategy::envelope::detail::envelope_segment_impl < geographic_tag >::template apply<units_type>(geometry::get<0>(p1_normalized), geometry::get<1>(p1_normalized), geometry::get<0>(p2_normalized), geometry::get<1>(p2_normalized), box, azimuth_geographic)
82 Вызывает strategy::envelope::detail::envelope_one_segment < 2, dimension<Point>::value >::apply(point1, point2, box)
```

<a id="sym-1657121"></a>

## boost::geometry::strategy::envelope::geographic_segment::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/envelope_segment.hpp, строка 88 · function

```
Spheroid boost::geometry::strategy::envelope::geographic_segment::model() const
```

AST · строки 88–91

```
90 Возвращает m_spheroid
```

<a id="sym-1657122"></a>

## boost::geometry::strategy::expand::geographic_segment::geographic_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/expand_segment.hpp, строка 55 · function

```
boost::geometry::strategy::expand::geographic_segment::geographic_segment()
```

AST · строки 55–57

```
56 Инициализирует — : m_envelope_strategy()
57 Пустое тело функции.
```

<a id="sym-1657123"></a>

## boost::geometry::strategy::expand::geographic_segment::geographic_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/expand_segment.hpp, строка 59 · function

```
boost::geometry::strategy::expand::geographic_segment::geographic_segment(Spheroid const & spheroid)
```

AST · строки 59–61

```
60 Инициализирует — : m_envelope_strategy(spheroid)
61 Пустое тело функции.
```

<a id="sym-1657124"></a>

## boost::geometry::strategy::expand::geographic_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/expand_segment.hpp, строка 64 · function

```
void boost::geometry::strategy::expand::geographic_segment::apply(Box & box,Segment const & segment) const
```

Передаёт управление detail::segment_on_spheroid::apply с аргументами box, segment, m_envelope_strategy. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает detail::segment_on_spheroid::apply(box, segment, m_envelope_strategy)
```

<a id="sym-1657125"></a>

## boost::geometry::strategy::expand::geographic_segment::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/geographic/expand_segment.hpp, строка 69 · function

```
Spheroid boost::geometry::strategy::expand::geographic_segment::model() const
```

Возвращает результат m_envelope_strategy.model без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает m_envelope_strategy.model()
```

<a id="sym-1657126"></a>

## boost::geometry::strategy::area::spherical::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 75 · function

```
boost::geometry::strategy::area::spherical::state::state()
```

AST · строки 75–78

```
76 Инициализирует — : m_sum(0) , m_crosses_prime_meridian(0)
78 Пустое тело функции.
```

<a id="sym-1657127"></a>

## boost::geometry::strategy::area::spherical::state::area

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 82 · function

```
return_type boost::geometry::strategy::area::spherical::state::area(RadiusType const & r) const
```

AST · строки 82–110

```
84 Объявляет — return_type result;
85 Объявляет — return_type radius = r;
88 Если (m_crosses_prime_meridian % 2 == 1)
90   Объявляет — size_t times_crosses_prime_meridian = 1 + (m_crosses_prime_meridian / 2);
93   Записывает в result значение return_type(2) * geometry::math::pi<return_type>() * times_crosses_prime_meridian - geometry::math::abs(m_sum)
98   Если (geometry::math::sign<return_type>(m_sum) == 1)
100     Записывает в result значение - result
103 Иначе
104   Записывает в result значение m_sum
107 Обновляет result операцией *= с radius * radius
109 Возвращает result
```

<a id="sym-1657128"></a>

## boost::geometry::strategy::area::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 121 · function

```
boost::geometry::strategy::area::spherical::spherical()
```

AST · строки 121–123

```
122 Инициализирует — : m_radius(1.0)
123 Пустое тело функции.
```

<a id="sym-1657129"></a>

## boost::geometry::strategy::area::spherical::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 126 · function

```
boost::geometry::strategy::area::spherical::spherical(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 126–131

```
127 Инициализирует — : m_radius(strategy_detail::get_radius < RadiusOrSphere >::apply(radius_or_sphere))
131 Пустое тело функции.
```

<a id="sym-1657130"></a>

## boost::geometry::strategy::area::spherical::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 134 · function

```
void boost::geometry::strategy::area::spherical::apply(PointOfSegment const & p1,PointOfSegment const & p2,state<Geometry> & st) const
```

AST · строки 134–153

```
138 Если (! geometry::math::equals(get<0>(p1), get<0>(p2)))
140   Операция — typedef geometry::formula::area_formulas < typename result_type<Geometry>::type > area_formulas;
145   Обновляет st.m_sum операцией += с area_formulas::template spherical<LongSegment>(p1, p2)
148   Если (area_formulas::crosses_prime_meridian(p1, p2))
150     Операция — st.m_crosses_prime_meridian++
```

<a id="sym-1657131"></a>

## boost::geometry::strategy::area::spherical::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 157 · function

```
result_type<Geometry>::type boost::geometry::strategy::area::spherical::result(state<Geometry> const & st) const
```

Возвращает результат st.area с аргументами m_radius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает st.area(m_radius)
```

<a id="sym-1657132"></a>

## boost::geometry::strategy::area::spherical::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area.hpp, строка 162 · function

```
srs::sphere<radius_type> boost::geometry::strategy::area::spherical::model() const
```

AST · строки 162–165

```
164 Возвращает srs::sphere<radius_type>(m_radius)
```

<a id="sym-1657133"></a>

## boost::geometry::strategy::area::spherical_box::spherical_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area_box.hpp, строка 65 · function

```
boost::geometry::strategy::area::spherical_box::spherical_box()
```

AST · строки 65–67

```
66 Инициализирует — : m_radius(1.0)
67 Пустое тело функции.
```

<a id="sym-1657134"></a>

## boost::geometry::strategy::area::spherical_box::spherical_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area_box.hpp, строка 70 · function

```
boost::geometry::strategy::area::spherical_box::spherical_box(RadiusOrSphere const & radius_or_sphere)
```

AST · строки 70–75

```
71 Инициализирует — : m_radius(strategy_detail::get_radius < RadiusOrSphere >::apply(radius_or_sphere))
75 Пустое тело функции.
```

<a id="sym-1657135"></a>

## boost::geometry::strategy::area::spherical_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area_box.hpp, строка 78 · function

```
auto boost::geometry::strategy::area::spherical_box::apply(Box const & box) const
```

AST · строки 78–97

```
80 Операция — typedef typename result_type<Box>::type return_type;
82 Объявляет — return_type x_min = get_as_radian<min_corner, 0>(box);
83 Объявляет — return_type y_min = get_as_radian<min_corner, 1>(box);
84 Объявляет — return_type x_max = get_as_radian<max_corner, 0>(box);
85 Объявляет — return_type y_max = get_as_radian<max_corner, 1>(box);
87 Если (x_min == x_max || y_max == y_min)
89   Возвращает return_type(0)
92 Вызывает math::normalize_spheroidal_box_coordinates<radian>(x_min, y_min, x_max, y_max)
94 Возвращает (x_max - x_min) * (sin(y_max) - sin(y_min)) * return_type(m_radius * m_radius)
```

<a id="sym-1657136"></a>

## boost::geometry::strategy::area::spherical_box::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/area_box.hpp, строка 99 · function

```
srs::sphere<radius_type> boost::geometry::strategy::area::spherical_box::model() const
```

AST · строки 99–102

```
101 Возвращает srs::sphere<radius_type>(m_radius)
```

<a id="sym-1657137"></a>

## boost::geometry::strategy::envelope::spherical::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope.hpp, строка 49 · function

```
geometry::segment_iterator<Range const> boost::geometry::strategy::envelope::spherical::begin(Range const & range)
```

Возвращает результат geometry::segments_begin с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает geometry::segments_begin(range)
```

<a id="sym-1657138"></a>

## boost::geometry::strategy::envelope::spherical::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope.hpp, строка 55 · function

```
geometry::segment_iterator<Range const> boost::geometry::strategy::envelope::spherical::end(Range const & range)
```

Возвращает результат geometry::segments_end с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает geometry::segments_end(range)
```

<a id="sym-1657139"></a>

## boost::geometry::strategy::envelope::spherical::multi_state::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope.hpp, строка 65 · function

```
void boost::geometry::strategy::envelope::spherical::multi_state::apply(Box const & single_box)
```

Передаёт управление m_boxes.push_back с аргументами single_box. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает m_boxes.push_back(single_box)
```

<a id="sym-1657140"></a>

## boost::geometry::strategy::envelope::spherical::multi_state::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope.hpp, строка 70 · function

```
void boost::geometry::strategy::envelope::spherical::multi_state::result(Box & box)
```

AST · строки 70–80

```
72 Если (!m_boxes.empty())
74   Вызывает geometry::detail::envelope::envelope_range_of_boxes::apply(m_boxes, box)
76 Иначе
78   Вызывает geometry::detail::envelope::initialize<Box, 0, dimension<Box>::value>::apply(box)
```

<a id="sym-1657141"></a>

## boost::geometry::strategy::envelope::spherical_boxes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_boxes.hpp, строка 36 · function

```
void boost::geometry::strategy::envelope::spherical_boxes::apply(state<Box> & st,Box const & box)
```

Передаёт управление st.m_boxes.push_back с аргументами box. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает st.m_boxes.push_back(box)
```

<a id="sym-1657142"></a>

## boost::geometry::strategy::envelope::spherical_boxes::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_boxes.hpp, строка 42 · function

```
void boost::geometry::strategy::envelope::spherical_boxes::result(state<Box> const & st,Box & box)
```

AST · строки 42–52

```
44 Если (! st.m_boxes.empty())
46   Вызывает geometry::detail::envelope::envelope_range_of_boxes::apply(st.m_boxes, box)
48 Иначе
50   Вызывает geometry::detail::envelope::initialize<Box, 0, dimension<Box>::value>::apply(box)
```

<a id="sym-1657143"></a>

## boost::geometry::strategy::envelope::spherical_multipoint::coordinate_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_multipoint.hpp, строка 64 · function

```
bool boost::geometry::strategy::envelope::spherical_multipoint::coordinate_less::operator ()(Point const & point1,Point const & point2) const
```

AST · строки 64–67

```
66 Возвращает math::smaller(geometry::get<Dim>(point1), geometry::get<Dim>(point2))
```

<a id="sym-1657144"></a>

## boost::geometry::strategy::envelope::spherical_multipoint::analyze_point_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_multipoint.hpp, строка 71 · function

```
void boost::geometry::strategy::envelope::spherical_multipoint::analyze_point_coordinates(MultiPoint const & multipoint,bool & has_south_pole,bool & has_north_pole,OutputIterator oit)
```

AST · строки 71–104

```
83 Записывает в has_south_pole значение false
84 Записывает в has_north_pole значение false
86 Цикл — for (auto it = boost::begin(multipoint); it != boost::end(multipoint); ++it)
88   Объявляет — typename boost::range_value<MultiPoint>::type point;
89   Вызывает normalize::spherical_point::apply(*it, point)
91   Если (math::equals(geometry::get<1>(point), Constants::min_latitude()))
93     Записывает в has_south_pole значение true
95   Иначе
95     Если (math::equals(geometry::get<1>(point), Constants::max_latitude()))
97       Записывает в has_north_pole значение true
99     Иначе
101       Записывает в *oit++ значение point
```

<a id="sym-1657145"></a>

## boost::geometry::strategy::envelope::spherical_multipoint::maximum_gap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_multipoint.hpp, строка 107 · function

```
Value boost::geometry::strategy::envelope::spherical_multipoint::maximum_gap(SortedRange const & sorted_range,Value & max_gap_left,Value & max_gap_right)
```

AST · строки 107–130

```
111 Объявляет — auto it1 = boost::begin(sorted_range);
112 Объявляет — auto it2 = it1;
113 Операция — ++it2
114 Записывает в max_gap_left значение geometry::get<0>(*it1)
115 Записывает в max_gap_right значение geometry::get<0>(*it2)
117 Объявляет — Value max_gap = max_gap_right - max_gap_left;
118 Цикл — for (++it1, ++it2; it2 != boost::end(sorted_range); ++it1, ++it2)
120   Объявляет — Value gap = geometry::get<0>(*it2) - geometry::get<0>(*it1);
121   Если (math::larger(gap, max_gap))
123     Записывает в max_gap_left значение geometry::get<0>(*it1)
124     Записывает в max_gap_right значение geometry::get<0>(*it2)
125     Записывает в max_gap значение gap
129 Возвращает max_gap
```

<a id="sym-1657146"></a>

## boost::geometry::strategy::envelope::spherical_multipoint::get_min_max_longitudes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_multipoint.hpp, строка 139 · function

```
void boost::geometry::strategy::envelope::spherical_multipoint::get_min_max_longitudes(PointRange & range,LongitudeLess const & lon_less,CoordinateType & lon_min,CoordinateType & lon_max)
```

AST · строки 139–169

```
145 Объявляет — auto const min_max_longitudes = std::minmax_element(boost::begin(range), boost::end(range), lon_less);
148 Записывает в lon_min значение geometry::get<0>(*min_max_longitudes.first)
149 Записывает в lon_max значение geometry::get<0>(*min_max_longitudes.second)
152 Если (math::larger(lon_max - lon_min, Constants::half_period()))
154   Вызывает std::sort(boost::begin(range), boost::end(range), lon_less)
156   Объявляет — CoordinateType max_gap_left = 0, max_gap_right = 0;
157   Объявляет — CoordinateType max_gap = maximum_gap(range, max_gap_left, max_gap_right);
160   Объявляет — CoordinateType complement_gap = Constants::period() + lon_min - lon_max;
163   Если (math::larger(max_gap, complement_gap))
165     Записывает в lon_min значение max_gap_right
166     Записывает в lon_max значение max_gap_left + Constants::period()
```

<a id="sym-1657147"></a>

## boost::geometry::strategy::envelope::spherical_multipoint::get_min_max_latitudes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_multipoint.hpp, строка 178 · function

```
void boost::geometry::strategy::envelope::spherical_multipoint::get_min_max_latitudes(Iterator const first,Iterator const last,LatitudeLess const & lat_less,bool has_south_pole,bool has_north_pole,CoordinateType & lat_min,CoordinateType & lat_max)
```

AST · строки 178–207

```
186 Если (has_south_pole && has_north_pole)
188   Записывает в lat_min значение Constants::min_latitude()
189   Записывает в lat_max значение Constants::max_latitude()
191 Иначе
191   Если (has_south_pole)
193     Записывает в lat_min значение Constants::min_latitude()
194     Записывает в lat_max значение geometry::get<1>(*std::max_element(first, last, lat_less))
196   Иначе
196     Если (has_north_pole)
198       Записывает в lat_min значение geometry::get<1>(*std::min_element(first, last, lat_less))
199       Записывает в lat_max значение Constants::max_latitude()
201     Иначе
203       Объявляет — auto const min_max_latitudes = std::minmax_element(first, last, lat_less);
204       Записывает в lat_min значение geometry::get<1>(*min_max_latitudes.first)
205       Записывает в lat_max значение geometry::get<1>(*min_max_latitudes.second)
```

<a id="sym-1657148"></a>

## boost::geometry::strategy::envelope::spherical_multipoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_multipoint.hpp, строка 211 · function

```
void boost::geometry::strategy::envelope::spherical_multipoint::apply(MultiPoint const & multipoint,Box & mbr)
```

AST · строки 211–315

```
213 Операция — using point_type = point_type_t<MultiPoint>;
214 Операция — using coordinate_type = coordinate_type_t<MultiPoint>;
215 Операция — using constants = math::detail::constants_on_spheroid < coordinate_type, typename geometry::detail::cs_angular_units<MultiPoint>::type >;
221 Если (boost::empty(multipoint))
223   Вызывает geometry::detail::envelope::initialize<Box, 0, dimension<Box>::value>::apply(mbr)
224   Завершает вызов без значения
227 Вызывает geometry::detail::envelope::initialize<Box, 0, 2>::apply(mbr)
229 Если (boost::size(multipoint) == 1)
231   Вызывает spherical_point::apply(range::front(multipoint), mbr)
232   Завершает вызов без значения
237 Объявляет — std::vector<point_type> points;
238 Объявляет — bool has_north_pole = false, has_south_pole = false;
240 Вызывает analyze_point_coordinates<constants>(multipoint, has_south_pole, has_north_pole, std::back_inserter(points))
244 Объявляет — coordinate_type lon_min, lat_min, lon_max, lat_max;
245 Если (points.size() == 1)
248   Записывает в lon_min значение geometry::get<0>(range::front(points))
249   Записывает в lon_max значение geometry::get<0>(range::front(points))
250   Записывает в lat_min значение has_south_pole ? constants::min_latitude() : constants::max_latitude()
253   Записывает в lat_max значение has_north_pole ? constants::max_latitude() : constants::min_latitude()
257 Иначе
257   Если (points.empty())
260     Вызывает BOOST_GEOMETRY_ASSERT(has_south_pole || has_north_pole)
261     Записывает в lon_min значение coordinate_type(0)
262     Записывает в lon_max значение coordinate_type(0)
263     Записывает в lat_min значение has_south_pole ? constants::min_latitude() : constants::max_latitude()
266     Записывает в lat_max значение (has_north_pole) ? constants::max_latitude() : constants::min_latitude()
270   Иначе
272     Вызывает get_min_max_longitudes<constants>(points, coordinate_less<0>(), lon_min, lon_max)
277     Вызывает get_min_max_latitudes<constants>(points.begin(), points.end(), coordinate_less<1>(), has_south_pole, has_north_pole, lat_min, lat_max)
286 Операция — typedef typename helper_geometry < Box, coordinate_type, typename geometry::detail::cs_angular_units<MultiPoint>::type >::type helper_box_type;
293 Объявляет — helper_box_type helper_mbr;
295 Вызывает geometry::set<min_corner, 0>(helper_mbr, lon_min)
296 Вызывает geometry::set<min_corner, 1>(helper_mbr, lat_min)
297 Вызывает geometry::set<max_corner, 0>(helper_mbr, lon_max)
298 Вызывает geometry::set<max_corner, 1>(helper_mbr, lat_max)
301 Вызывает geometry::detail::envelope::envelope_indexed_box_on_spheroid<min_corner, 2>::apply(helper_mbr, mbr)
302 Вызывает geometry::detail::envelope::envelope_indexed_box_on_spheroid<max_corner, 2>::apply(helper_mbr, mbr)
305 Объявляет — auto it = boost::begin(multipoint);
306 Вызывает geometry::detail::envelope::envelope_one_point<2, dimension<Box>::value>::apply(*it, mbr)
308 Цикл — for (++it; it != boost::end(multipoint); ++it)
310   Вызывает strategy::expand::detail::point_loop < 2, dimension<Box>::value >::apply(mbr, *it)
```

<a id="sym-1657149"></a>

## boost::geometry::strategy::envelope::spherical_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_point.hpp, строка 50 · function

```
void boost::geometry::strategy::envelope::spherical_point::apply(Point const & point,Box & mbr)
```

AST · строки 50–72

```
52 Объявляет — Point normalized_point;
53 Вызывает strategy::normalize::spherical_point::apply(point, normalized_point)
55 Объявляет — point_type_t<Box> box_point;
58 Вызывает geometry::detail::envelope::transform_units(normalized_point, box_point)
60 Вызывает geometry::set<min_corner, 0>(mbr, geometry::get<0>(box_point))
61 Вызывает geometry::set<min_corner, 1>(mbr, geometry::get<1>(box_point))
63 Вызывает geometry::set<max_corner, 0>(mbr, geometry::get<0>(box_point))
64 Вызывает geometry::set<max_corner, 1>(mbr, geometry::get<1>(box_point))
66 Операция — typedef geometry::detail::envelope::envelope_one_point < 2, dimension<Point>::value > per_corner;
70 Вызывает per_corner::template apply<min_corner>(normalized_point, mbr)
71 Вызывает per_corner::template apply<max_corner>(normalized_point, mbr)
```

<a id="sym-1657150"></a>

## boost::geometry::strategy::envelope::detail::spheroidal_linestring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 38 · function

```
void boost::geometry::strategy::envelope::detail::spheroidal_linestring(Range const & range,Box & mbr,EnvelopeStrategy const & envelope_strategy,ExpandStrategy const & expand_strategy)
```

AST · строки 38–74

```
42 Объявляет — auto it = boost::begin(range);
43 Объявляет — auto const end = boost::end(range);
44 Если (it == end)
47   Вызывает geometry::detail::envelope::initialize<Box>::apply(mbr)
48   Завершает вызов без значения
51 Объявляет — auto prev = it;
52 Операция — ++it
53 Если (it == end)
56   Вызывает envelope::spherical_point::apply(*prev, mbr)
57   Завершает вызов без значения
61 Вызывает envelope_strategy.apply(*prev, *it, mbr)
64 Записывает в prev значение it
65 Операция — ++it
66 Цикл с условием — while (it != end)
68   Операция — using point_t = typename boost::range_value<Range>::type;
69   Объявляет — geometry::model::referring_segment<point_t const> const seg(*prev, *it);
70   Вызывает expand_strategy.apply(mbr, seg)
71   Записывает в prev значение it
72   Операция — ++it
```

<a id="sym-1657151"></a>

## boost::geometry::strategy::envelope::detail::side_of_pole::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 86 · function

```
int boost::geometry::strategy::envelope::detail::side_of_pole::apply(P const & p1,P const & p2,P const & pole)
```

AST · строки 86–134

```
88 Операция — using calc_t = typename promote_floating_point < typename select_calculation_type_alt < CalculationType, P >::type >::type;
96 Операция — using units_t = typename geometry::detail::cs_angular_units<P>::type;
97 Операция — using constants = math::detail::constants_on_spheroid<calc_t, units_t>;
99 Объявляет — calc_t const c0 = 0;
100 Объявляет — calc_t const pi = constants::half_period();
102 Объявляет — calc_t const lon1 = get<0>(p1);
103 Объявляет — calc_t const lat1 = get<1>(p1);
104 Объявляет — calc_t const lon2 = get<0>(p2);
105 Объявляет — calc_t const lat2 = get<1>(p2);
106 Объявляет — calc_t const lat_pole = get<1>(pole);
108 Объявляет — calc_t const s_lon_diff = math::longitude_distance_signed<units_t>(lon1, lon2);
109 Объявляет — bool const s_vertical = math::equals(s_lon_diff, c0) || math::equals(s_lon_diff, pi);
112 Если (s_vertical)
114   Возвращает 0
119 Если (math::equals(lat_pole, lat1) || math::equals(lat_pole, lat2))
121   Возвращает 0
126 Если (lat_pole >= c0)
128   Возвращает s_lon_diff < c0 ? -1 : 1
130 Иначе
132   Возвращает s_lon_diff > c0 ? -1 : 1
```

<a id="sym-1657152"></a>

## boost::geometry::strategy::envelope::detail::point_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 139 · function

```
int boost::geometry::strategy::envelope::detail::point_in_range(Point const & point,Range const & range,Strategy const & strategy)
```

AST · строки 139–154

```
141 Объявляет — typename Strategy::state_type state;
143 Объявляет — auto it = boost::begin(range);
144 Объявляет — auto const end = boost::end(range);
145 Цикл — for (auto previous = it++ ; it != end ; ++previous, ++it )
147   Если (! strategy.apply(point, *previous, *it, state))
149     Выходит из ближайшего цикла или switch — break;
153 Возвращает strategy.result(state)
```

<a id="sym-1657153"></a>

## boost::geometry::strategy::envelope::detail::pole_within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 158 · function

```
bool boost::geometry::strategy::envelope::detail::pole_within(T const & lat_pole,Ring const & ring,PoleWithinStrategy const & pole_within_strategy)
```

AST · строки 158–175

```
161 Если (boost::size(ring) < core_detail::closure::minimum_ring_size < geometry::closure<Ring>::value >::value)
166   Возвращает false
169 Операция — using point_t = geometry::point_type_t<Ring>;
170 Объявляет — point_t point;
171 Вызывает geometry::assign_zero(point)
172 Вызывает geometry::set<1>(point, lat_pole)
173 Объявляет — geometry::detail::closed_clockwise_view<Ring const> view(ring);
174 Возвращает point_in_range(point, view, pole_within_strategy) > 0
```

<a id="sym-1657154"></a>

## boost::geometry::strategy::envelope::detail::spheroidal_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 185 · function

```
void boost::geometry::strategy::envelope::detail::spheroidal_ring(Range const & range,Box & mbr,EnvelopeStrategy const & envelope_strategy,ExpandStrategy const & expand_strategy,PoleWithinStrategy const & pole_within_strategy)
```

AST · строки 185–240

```
190 Объявляет — geometry::detail::closed_view<Range const> closed_range(range);
192 Вызывает spheroidal_linestring(closed_range, mbr, envelope_strategy, expand_strategy)
194 Операция — using coord_t = geometry::coordinate_type_t<Box>;
195 Операция — using point_t = geometry::point_type_t<Box>;
196 Операция — using units_t = typename geometry::detail::cs_angular_units<point_t>::type;
197 Операция — using constants_t = math::detail::constants_on_spheroid<coord_t, units_t>;
198 Объявляет — coord_t const two_pi = constants_t::period();
199 Объявляет — coord_t const lon_min = geometry::get<0, 0>(mbr);
200 Объявляет — coord_t const lon_max = geometry::get<1, 0>(mbr);
206 Если (lon_max - lon_min >= two_pi)
208   Объявляет — coord_t const lat_n_pole = constants_t::max_latitude();
209   Объявляет — coord_t const lat_s_pole = constants_t::min_latitude();
210   Объявляет — coord_t lat_min = geometry::get<0, 1>(mbr);
211   Объявляет — coord_t lat_max = geometry::get<1, 1>(mbr);
213   Если (math::equals(lat_min, lat_s_pole))
215     Записывает в lat_min значение lat_s_pole
217   Если (math::equals(lat_max, lat_n_pole))
219     Записывает в lat_max значение lat_n_pole
222   Если (lat_max < lat_n_pole)
224     Если (pole_within(lat_n_pole, range, pole_within_strategy))
226       Записывает в lat_max значение lat_n_pole
229   Если (lat_min > lat_s_pole)
231     Если (pole_within(lat_s_pole, range, pole_within_strategy))
233       Записывает в lat_min значение lat_s_pole
237   Вызывает geometry::set<0, 1>(mbr, lat_min)
238   Вызывает geometry::set<1, 1>(mbr, lat_max)
```

<a id="sym-1657155"></a>

## boost::geometry::strategy::envelope::spherical_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 250 · function

```
void boost::geometry::strategy::envelope::spherical_linestring::apply(Range const & range,Box & mbr)
```

AST · строки 250–255

```
252 Вызывает detail::spheroidal_linestring(range, mbr, envelope::spherical_segment<CalculationType>(), expand::spherical_segment<CalculationType>())
```

<a id="sym-1657156"></a>

## boost::geometry::strategy::envelope::spherical_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_range.hpp, строка 263 · function

```
void boost::geometry::strategy::envelope::spherical_ring::apply(Range const & range,Box & mbr)
```

AST · строки 263–273

```
265 Вызывает detail::spheroidal_ring(range, mbr, envelope::spherical_segment<CalculationType>(), expand::spherical_segment<CalculationType>(), within::detail::spherical_winding_base < envelope::detail::side_of_pole<CalculationType>, CalculationType >())
```

<a id="sym-1657157"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_call_vertex_latitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 55 · function

```
CalculationType boost::geometry::strategy::envelope::detail::envelope_segment_call_vertex_latitude::apply(T1 const & lat1,T2 const & alp1,Strategy const &)
```

AST · строки 55–61

```
59 Возвращает geometry::formula::vertex_latitude<CalculationType, CS_Tag> ::apply(lat1, alp1)
```

<a id="sym-1657158"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_call_vertex_latitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 68 · function

```
CalculationType boost::geometry::strategy::envelope::detail::envelope_segment_call_vertex_latitude::apply(T1 const & lat1,T2 const & alp1,Strategy const & strategy)
```

AST · строки 68–74

```
72 Возвращает geometry::formula::vertex_latitude<CalculationType, geographic_tag> ::apply(lat1, alp1, strategy.model())
```

<a id="sym-1657159"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 81 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::pre(T &,T &)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1657160"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 84 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::post(T &,T &)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1657161"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 91 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::pre(T & lat1,T & lat2)
```

AST · строки 91–95

```
93 Записывает в lat1 значение math::latitude_convert_ep<Units>(lat1)
94 Записывает в lat2 значение math::latitude_convert_ep<Units>(lat2)
```

<a id="sym-1657162"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 98 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_convert_polar::post(T & lat1,T & lat2)
```

AST · строки 98–103

```
100 Записывает в lat1 значение math::latitude_convert_ep<Units>(lat1)
101 Записывает в lat2 значение math::latitude_convert_ep<Units>(lat2)
102 Вызывает std::swap(lat1, lat2)
```

<a id="sym-1657163"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 113 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_impl::swap(CalculationType & lon1,CalculationType & lat1,CalculationType & lon2,CalculationType & lat2)
```

AST · строки 113–120

```
118 Вызывает std::swap(lon1, lon2)
119 Вызывает std::swap(lat1, lat2)
```

<a id="sym-1657164"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::contains_pi_half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 124 · function

```
bool boost::geometry::strategy::envelope::detail::envelope_segment_impl::contains_pi_half(CalculationType const & a1,CalculationType const & a2)
```

AST · строки 124–134

```
129 Объявляет — static CalculationType const pi_half = math::half_pi<CalculationType>();
131 Возвращает (a1 < a2) ? (a1 < pi_half && pi_half < a2) : (a1 > pi_half && pi_half > a2)
```

<a id="sym-1657165"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::crosses_antimeridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 138 · function

```
bool boost::geometry::strategy::envelope::detail::envelope_segment_impl::crosses_antimeridian(CoordinateType const & lon1,CoordinateType const & lon2)
```

AST · строки 138–147

```
141 Операция — typedef math::detail::constants_on_spheroid < CoordinateType, Units > constants;
146 Возвращает math::abs(lon1 - lon2) > constants::half_period()
```

<a id="sym-1657166"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::compute_box_corners

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 151 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_impl::compute_box_corners(CalculationType & lon1,CalculationType & lat1,CalculationType & lon2,CalculationType & lat2,CalculationType a1,CalculationType a2,Strategy const & strategy)
```

AST · строки 151–204

```
160 Вызывает BOOST_GEOMETRY_ASSERT(lon1 <= lon2)
161 Вызывает boost::ignore_unused(lon1, lon2)
163 Объявляет — CalculationType lat1_rad = math::as_radian<Units>(lat1);
164 Объявляет — CalculationType lat2_rad = math::as_radian<Units>(lat2);
166 Если (lat1 > lat2)
168   Вызывает std::swap(lat1, lat2)
169   Вызывает std::swap(lat1_rad, lat2_rad)
170   Вызывает std::swap(a1, a2)
173 Если (contains_pi_half(a1, a2))
175   Объявляет — CalculationType p_max = envelope_segment_call_vertex_latitude <CalculationType, CS_Tag>::apply(lat1_rad, a1, strategy);
178   Объявляет — CalculationType const mid_lat = lat1 + lat2;
179   Если (mid_lat < 0)
182     Объявляет — CalculationType const lat_min_rad = -p_max;
183     Объявляет — CalculationType const lat_min = math::from_radian<Units>(lat_min_rad);
186     Если (lat1 > lat_min)
188       Записывает в lat1 значение lat_min
191   Иначе
194     Объявляет — CalculationType const lat_max_rad = p_max;
195     Объявляет — CalculationType const lat_max = math::from_radian<Units>(lat_max_rad);
198     Если (lat2 < lat_max)
200       Записывает в lat2 значение lat_max
```

<a id="sym-1657167"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::special_cases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 207 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_impl::special_cases(CalculationType & lon1,CalculationType & lat1,CalculationType & lon2,CalculationType & lat2)
```

AST · строки 207–265

```
212 Операция — typedef math::detail::constants_on_spheroid < CalculationType, Units > constants;
217 Объявляет — bool is_pole1 = math::equals(math::abs(lat1), constants::max_latitude());
218 Объявляет — bool is_pole2 = math::equals(math::abs(lat2), constants::max_latitude());
220 Если (is_pole1 && is_pole2)
225   Записывает в lon1 значение 0
226   Записывает в lon2 значение 0
228 Иначе
228   Если (is_pole1 && !is_pole2)
233     Записывает в lon1 значение lon2
235   Иначе
235     Если (!is_pole1 && is_pole2)
240       Записывает в lon2 значение lon1
243 Если (lon1 == lon2)
246   Если (lat1 > lat2)
248     Вызывает std::swap(lat1, lat2)
250   Завершает вызов без значения
253 Вызывает BOOST_GEOMETRY_ASSERT(!is_pole1 && !is_pole2)
255 Если (lon1 > lon2)
257   Вызывает swap(lon1, lat1, lon2, lat2)
260 Если (crosses_antimeridian<Units>(lon1, lon2))
262   Обновляет lon1 операцией += с constants::period()
263   Вызывает swap(lon1, lat1, lon2, lat2)
```

<a id="sym-1657168"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::create_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 273 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_impl::create_box(CalculationType lon1,CalculationType lat1,CalculationType lon2,CalculationType lat2,Box & mbr)
```

AST · строки 273–309

```
279 Операция — using box_coordinate_type = coordinate_type_t<Box>;
281 Операция — using helper_box_type = typename helper_geometry < Box, box_coordinate_type, Units >::type;
286 Объявляет — helper_box_type helper_mbr;
288 Вызывает geometry::set < min_corner, 0 >(helper_mbr, util::numeric_cast<box_coordinate_type>(lon1))
293 Вызывает geometry::set < min_corner, 1 >(helper_mbr, util::numeric_cast<box_coordinate_type>(lat1))
298 Вызывает geometry::set < max_corner, 0 >(helper_mbr, util::numeric_cast<box_coordinate_type>(lon2))
303 Вызывает geometry::set < max_corner, 1 >(helper_mbr, util::numeric_cast<box_coordinate_type>(lat2))
308 Вызывает geometry::detail::envelope::transform_units(helper_mbr, mbr)
```

<a id="sym-1657169"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 313 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_impl::apply(CalculationType & lon1,CalculationType & lat1,CalculationType & lon2,CalculationType & lat2,Strategy const & strategy)
```

AST · строки 313–329

```
319 Вызывает special_cases<Units>(lon1, lat1, lon2, lat2)
321 Объявляет — CalculationType lon1_rad = math::as_radian<Units>(lon1);
322 Объявляет — CalculationType lat1_rad = math::as_radian<Units>(lat1);
323 Объявляет — CalculationType lon2_rad = math::as_radian<Units>(lon2);
324 Объявляет — CalculationType lat2_rad = math::as_radian<Units>(lat2);
325 Объявляет — CalculationType alp1, alp2;
326 Вызывает strategy.apply(lon1_rad, lat1_rad, lon2_rad, lat2_rad, alp1, alp2)
328 Вызывает compute_box_corners<Units>(lon1, lat1, lon2, lat2, alp1, alp2, strategy)
```

<a id="sym-1657170"></a>

## boost::geometry::strategy::envelope::detail::envelope_segment_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 339 · function

```
void boost::geometry::strategy::envelope::detail::envelope_segment_impl::apply(CalculationType lon1,CalculationType lat1,CalculationType lon2,CalculationType lat2,Box & mbr,Strategy const & strategy)
```

AST · строки 339–355

```
346 Операция — using convert_polar = envelope_segment_convert_polar<Units, cs_tag_t<Box>>;
348 Вызывает convert_polar::pre(lat1, lat2)
350 Вызывает apply<Units>(lon1, lat1, lon2, lat2, strategy)
352 Вызывает convert_polar::post(lat1, lat2)
354 Вызывает create_box<Units>(lon1, lat1, lon2, lat2, mbr)
```

<a id="sym-1657171"></a>

## boost::geometry::strategy::envelope::spherical_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/envelope_segment.hpp, строка 371 · function

```
void boost::geometry::strategy::envelope::spherical_segment::apply(Point const & point1,Point const & point2,Box & box)
```

AST · строки 371–399

```
374 Объявляет — Point p1_normalized, p2_normalized;
375 Вызывает strategy::normalize::spherical_point::apply(point1, p1_normalized)
376 Вызывает strategy::normalize::spherical_point::apply(point2, p2_normalized)
378 Объявляет — geometry::strategy::azimuth::spherical<CalculationType> azimuth_spherical;
380 Операция — typedef typename geometry::detail::cs_angular_units<Point>::type units_type;
383 Вызывает strategy::envelope::detail::envelope_segment_impl < spherical_equatorial_tag >::template apply<units_type>(geometry::get<0>(p1_normalized), geometry::get<1>(p1_normalized), geometry::get<0>(p2_normalized), geometry::get<1>(p2_normalized), box, azimuth_spherical)
395 Вызывает strategy::envelope::detail::envelope_one_segment < 2, dimension<Point>::value >::apply(point1, point2, box)
```

<a id="sym-1657172"></a>

## boost::geometry::detail::envelope::envelope_indexed_box_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_box.hpp, строка 61 · function

```
void boost::geometry::detail::envelope::envelope_indexed_box_on_spheroid::apply(BoxIn const & box_in,BoxOut & mbr)
```

AST · строки 61–80

```
66 Объявляет — detail::indexed_point_view<BoxIn const, Index> box_in_corner(box_in);
67 Объявляет — detail::indexed_point_view<BoxOut, Index> mbr_corner(mbr);
70 Вызывает transform_units(box_in_corner, mbr_corner)
73 Вызывает detail::conversion::point_to_point < detail::indexed_point_view<BoxIn const, Index>, detail::indexed_point_view<BoxOut, Index>, 2, DimensionCount >::apply(box_in_corner, mbr_corner)
```

<a id="sym-1657173"></a>

## boost::geometry::detail::envelope::envelope_box_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_box.hpp, строка 86 · function

```
void boost::geometry::detail::envelope::envelope_box_on_spheroid::apply(BoxIn const & box_in,BoxOut & mbr)
```

AST · строки 86–106

```
89 Объявляет — typename helper_geometry<BoxIn>::type box_in_normalized;
90 Вызывает geometry::convert(box_in, box_in_normalized)
92 Если (! is_inverse_spheroidal_coordinates(box_in))
94   Вызывает strategy::normalize::spherical_box::apply(box_in, box_in_normalized)
97 Вызывает geometry::detail::envelope::envelope_indexed_box_on_spheroid < min_corner, dimension<BoxIn>::value >::apply(box_in_normalized, mbr)
102 Вызывает geometry::detail::envelope::envelope_indexed_box_on_spheroid < max_corner, dimension<BoxIn>::value >::apply(box_in_normalized, mbr)
```

<a id="sym-1657174"></a>

## boost::geometry::strategy::expand::detail::box_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_box.hpp, строка 123 · function

```
void boost::geometry::strategy::expand::detail::box_on_spheroid::apply(BoxOut & box_out,BoxIn const & box_in)
```

AST · строки 123–132

```
126 Объявляет — BoxOut mbrs[2];
127 Вызывает geometry::detail::envelope::envelope_box_on_spheroid::apply(box_in, mbrs[0])
128 Вызывает geometry::detail::envelope::envelope_box_on_spheroid::apply(box_out, mbrs[1])
131 Вызывает geometry::detail::envelope::envelope_range_of_boxes::apply(mbrs, box_out)
```

<a id="sym-1657175"></a>

## boost::geometry::strategy::expand::detail::point_loop_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_point.hpp, строка 62 · function

```
void boost::geometry::strategy::expand::detail::point_loop_on_spheroid::apply(Box & box,Point const & point)
```

AST · строки 62–174

```
64 Операция — using box_point_type = point_type_t<Box>;
65 Операция — using box_coordinate_type = coordinate_type_t<Box>;
66 Операция — using units_type = typename geometry::detail::cs_angular_units<Box>::type;
67 Операция — using constants = math::detail::constants_on_spheroid < box_coordinate_type, units_type >;
74 Объявляет — Point p_normalized;
75 Вызывает strategy::normalize::spherical_point::apply(point, p_normalized)
78 Объявляет — box_point_type box_point;
79 Вызывает geometry::detail::envelope::transform_units(p_normalized, box_point)
81 Если (is_inverse_spheroidal_coordinates(box))
83   Вызывает geometry::set_from_radian<min_corner, 0>(box, geometry::get_as_radian<0>(p_normalized))
84   Вызывает geometry::set_from_radian<min_corner, 1>(box, geometry::get_as_radian<1>(p_normalized))
85   Вызывает geometry::set_from_radian<max_corner, 0>(box, geometry::get_as_radian<0>(p_normalized))
86   Вызывает geometry::set_from_radian<max_corner, 1>(box, geometry::get_as_radian<1>(p_normalized))
88 Иначе
90   Вызывает strategy::normalize::spherical_box::apply(box, box)
92   Объявляет — box_coordinate_type p_lon = geometry::get<0>(box_point);
93   Объявляет — box_coordinate_type p_lat = geometry::get<1>(box_point);
95   Объявляет — box_coordinate_type b_lon_min = geometry::get<min_corner, 0>(box);
96   Объявляет — box_coordinate_type b_lat_min = geometry::get<min_corner, 1>(box);
97   Объявляет — box_coordinate_type b_lon_max = geometry::get<max_corner, 0>(box);
98   Объявляет — box_coordinate_type b_lat_max = geometry::get<max_corner, 1>(box);
100   Если (math::is_latitude_pole<units_type, IsEquatorial>(p_lat))
106     Вызывает geometry::set<min_corner, 1>(box, (std::min)(p_lat, b_lat_min))
107     Вызывает geometry::set<max_corner, 1>(box, (std::max)(p_lat, b_lat_max))
108     Завершает вызов без значения
111   Если (math::equals(b_lat_min, b_lat_max) && math::is_latitude_pole<units_type, IsEquatorial>(b_lat_min))
118     Вызывает geometry::set<min_corner, 0>(box, p_lon)
119     Вызывает geometry::set<min_corner, 1>(box, (std::min)(p_lat, b_lat_min))
120     Вызывает geometry::set<max_corner, 0>(box, p_lon)
121     Вызывает geometry::set<max_corner, 1>(box, (std::max)(p_lat, b_lat_max))
122     Завершает вызов без значения
126   Записывает в b_lat_min значение (std::min)(b_lat_min, p_lat)
127   Записывает в b_lat_max значение (std::max)(b_lat_max, p_lat)
130   Если (math::smaller(p_lon, b_lon_min))
132     Объявляет — box_coordinate_type p_lon_shifted = p_lon + constants::period();
134     Если (math::larger(p_lon_shifted, b_lon_max))
137       Если (math::smaller(b_lon_min - p_lon, p_lon_shifted - b_lon_max))
139         Записывает в b_lon_min значение p_lon
141       Иначе
143         Записывает в b_lon_max значение p_lon_shifted
147   Иначе
147     Если (math::larger(p_lon, b_lon_max))
151       Если (b_lon_min < 0 && math::larger(p_lon - b_lon_max, constants::period() - p_lon + b_lon_min))
155         Записывает в b_lon_min значение p_lon
156         Обновляет b_lon_max операцией += с constants::period()
158       Иначе
160         Записывает в b_lon_max значение p_lon
164   Вызывает geometry::set<min_corner, 0>(box, b_lon_min)
165   Вызывает geometry::set<min_corner, 1>(box, b_lat_min)
166   Вызывает geometry::set<max_corner, 0>(box, b_lon_max)
167   Вызывает geometry::set<max_corner, 1>(box, b_lat_max)
170 Вызывает point_loop < 2, DimensionCount >::apply(box, point)
```

<a id="sym-1657176"></a>

## boost::geometry::strategy::expand::spherical_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_point.hpp, строка 185 · function

```
void boost::geometry::strategy::expand::spherical_point::apply(Box & box,Point const & point)
```

AST · строки 185–192

```
187 Вызывает expand::detail::point_loop_on_spheroid < dimension<Point>::value, ! std::is_same<cs_tag_t<Point>, spherical_polar_tag>::value >::apply(box, point)
```

<a id="sym-1657177"></a>

## boost::geometry::strategy::expand::detail::segment_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_segment.hpp, строка 52 · function

```
void boost::geometry::strategy::expand::detail::segment_on_spheroid::apply(Box & box,Segment const & segment,Strategy const & strategy)
```

AST · строки 52–64

```
54 Объявляет — Box mbrs[2];
57 Вызывает geometry::detail::envelope::envelope_segment::apply(segment, mbrs[0], strategy)
60 Вызывает strategy::envelope::spherical_box::apply(box, mbrs[1])
63 Вызывает geometry::detail::envelope::envelope_range_of_boxes::apply(mbrs, box)
```

<a id="sym-1657178"></a>

## boost::geometry::strategy::expand::spherical_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/strategy/spherical/expand_segment.hpp, строка 79 · function

```
void boost::geometry::strategy::expand::spherical_segment::apply(Box & box,Segment const & segment)
```

AST · строки 79–83

```
81 Вызывает detail::segment_on_spheroid::apply(box, segment, strategy::envelope::spherical_segment<CalculationType>())
```

<a id="sym-1657179"></a>

## boost::geometry::detail::for_each_index_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 38 · function

```
void boost::geometry::detail::for_each_index_impl2::apply(UnaryFunction & function)
```

AST · строки 38–42

```
40 Вызывает for_each_index_impl2<N1>::template apply<Offset>(function)
41 Вызывает for_each_index_impl2<N2>::template apply<Offset + N1>(function)
```

<a id="sym-1657180"></a>

## boost::geometry::detail::for_each_index_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 49 · function

```
void boost::geometry::detail::for_each_index_impl2::apply(UnaryFunction & function)
```

AST · строки 49–54

```
51 Вызывает function(util::index_constant<Offset>())
52 Вызывает function(util::index_constant<Offset + 1>())
53 Вызывает function(util::index_constant<Offset + 2>())
```

<a id="sym-1657181"></a>

## boost::geometry::detail::for_each_index_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 61 · function

```
void boost::geometry::detail::for_each_index_impl2::apply(UnaryFunction & function)
```

AST · строки 61–65

```
63 Вызывает function(util::index_constant<Offset>())
64 Вызывает function(util::index_constant<Offset + 1>())
```

<a id="sym-1657182"></a>

## boost::geometry::detail::for_each_index_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 72 · function

```
void boost::geometry::detail::for_each_index_impl2::apply(UnaryFunction & function)
```

AST · строки 72–75

```
74 Вызывает function(util::index_constant<Offset>())
```

<a id="sym-1657183"></a>

## boost::geometry::detail::for_each_index_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 82 · function

```
void boost::geometry::detail::for_each_index_impl2::apply(UnaryFunction &)
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1657184"></a>

## boost::geometry::detail::for_each_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 89 · function

```
UnaryFunction boost::geometry::detail::for_each_index(UnaryFunction function)
```

AST · строки 89–96

```
91 Вызывает for_each_index_impl2 < N >::template apply<0>(function)
95 Возвращает function
```

<a id="sym-1657185"></a>

## boost::geometry::detail::for_each_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 99 · function

```
UnaryFunction boost::geometry::detail::for_each_dimension(UnaryFunction function)
```

AST · строки 99–106

```
101 Вызывает for_each_index_impl2 < geometry::dimension<Geometry>::value >::template apply<0>(function)
105 Возвращает function
```

<a id="sym-1657186"></a>

## boost::geometry::detail::all_indexes_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 119 · function

```
bool boost::geometry::detail::all_indexes_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 119–123

```
121 Возвращает all_indexes_of_impl2<N1>::template apply<Offset>(predicate) && all_indexes_of_impl2<N2>::template apply<Offset + N1>(predicate)
```

<a id="sym-1657187"></a>

## boost::geometry::detail::all_indexes_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 130 · function

```
bool boost::geometry::detail::all_indexes_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 130–135

```
132 Возвращает predicate(util::index_constant<Offset>()) && predicate(util::index_constant<Offset + 1>()) && predicate(util::index_constant<Offset + 2>())
```

<a id="sym-1657188"></a>

## boost::geometry::detail::all_indexes_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 142 · function

```
bool boost::geometry::detail::all_indexes_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 142–146

```
144 Возвращает predicate(util::index_constant<Offset>()) && predicate(util::index_constant<Offset + 1>())
```

<a id="sym-1657189"></a>

## boost::geometry::detail::all_indexes_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 153 · function

```
bool boost::geometry::detail::all_indexes_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 153–156

```
155 Возвращает predicate(util::index_constant<Offset>())
```

<a id="sym-1657190"></a>

## boost::geometry::detail::all_indexes_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 163 · function

```
bool boost::geometry::detail::all_indexes_of_impl2::apply(UnaryPredicate &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–166

```
165 Возвращает true
```

<a id="sym-1657191"></a>

## boost::geometry::detail::all_indexes_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 172 · function

```
bool boost::geometry::detail::all_indexes_of(UnaryPredicate predicate)
```

AST · строки 172–175

```
174 Возвращает all_indexes_of_impl2<N>::template apply<0>(predicate)
```

<a id="sym-1657192"></a>

## boost::geometry::detail::all_dimensions_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 178 · function

```
bool boost::geometry::detail::all_dimensions_of(UnaryPredicate predicate)
```

AST · строки 178–184

```
180 Возвращает all_indexes_of_impl2 < geometry::dimension<Geometry>::value >::template apply<0>(predicate)
```

<a id="sym-1657193"></a>

## boost::geometry::detail::any_index_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 197 · function

```
bool boost::geometry::detail::any_index_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 197–201

```
199 Возвращает any_index_of_impl2<N1>::template apply<Offset>(predicate) || any_index_of_impl2<N2>::template apply<Offset + N1>(predicate)
```

<a id="sym-1657194"></a>

## boost::geometry::detail::any_index_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 208 · function

```
bool boost::geometry::detail::any_index_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 208–213

```
210 Возвращает predicate(util::index_constant<Offset>()) || predicate(util::index_constant<Offset + 1>()) || predicate(util::index_constant<Offset + 2>())
```

<a id="sym-1657195"></a>

## boost::geometry::detail::any_index_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 220 · function

```
bool boost::geometry::detail::any_index_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 220–224

```
222 Возвращает predicate(util::index_constant<Offset>()) || predicate(util::index_constant<Offset + 1>())
```

<a id="sym-1657196"></a>

## boost::geometry::detail::any_index_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 231 · function

```
bool boost::geometry::detail::any_index_of_impl2::apply(UnaryPredicate & predicate)
```

AST · строки 231–234

```
233 Возвращает predicate(util::index_constant<Offset>())
```

<a id="sym-1657197"></a>

## boost::geometry::detail::any_index_of_impl2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 241 · function

```
bool boost::geometry::detail::any_index_of_impl2::apply(UnaryPredicate &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 241–244

```
243 Возвращает false
```

<a id="sym-1657198"></a>

## boost::geometry::detail::any_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 250 · function

```
bool boost::geometry::detail::any_index_of(UnaryPredicate predicate)
```

AST · строки 250–253

```
252 Возвращает any_index_of_impl2<N>::template apply<0>(predicate)
```

<a id="sym-1657199"></a>

## boost::geometry::detail::any_dimension_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 256 · function

```
bool boost::geometry::detail::any_dimension_of(UnaryPredicate predicate)
```

AST · строки 256–262

```
258 Возвращает any_index_of_impl2 < geometry::dimension<Geometry>::value >::template apply<0>(predicate)
```

<a id="sym-1657200"></a>

## boost::geometry::detail::none_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 265 · function

```
bool boost::geometry::detail::none_index_of(UnaryPredicate predicate)
```

AST · строки 265–268

```
267 Возвращает ! any_index_of_impl2<N>::template apply<0>(predicate)
```

<a id="sym-1657201"></a>

## boost::geometry::detail::none_dimension_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/algorithm.hpp, строка 271 · function

```
bool boost::geometry::detail::none_dimension_of(UnaryPredicate predicate)
```

AST · строки 271–277

```
273 Возвращает ! any_index_of_impl2 < geometry::dimension<Geometry>::value >::template apply<0>(predicate)
```

<a id="sym-1657202"></a>

## boost::geometry::util::bounds::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/bounds.hpp, строка 22 · function

```
CT boost::geometry::util::bounds::lowest()
```

AST · строки 22–22

```
22 Возвращает boost::numeric::bounds<CT>::lowest()
```

<a id="sym-1657203"></a>

## boost::geometry::util::bounds::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/bounds.hpp, строка 23 · function

```
CT boost::geometry::util::bounds::highest()
```

AST · строки 23–23

```
23 Возвращает boost::numeric::bounds<CT>::highest()
```

<a id="sym-1657204"></a>

## boost::geometry::detail::coordinate_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/coordinate_cast.hpp, строка 36 · function

```
CoordinateType boost::geometry::detail::coordinate_cast::apply(std::string const & source)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if defined(BOOST_GEOMETRY_NO_LEXICAL_CAST)
39   Возвращает atof(source.c_str())
40   Ветка препроцессора — #else
41     Возвращает boost::lexical_cast<CoordinateType>(source)
```

<a id="sym-1657205"></a>

## boost::geometry::detail::coordinates_scanner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/for_each_coordinate.hpp, строка 40 · function

```
Op boost::geometry::detail::coordinates_scanner::apply(Point & point,Op operation)
```

AST · строки 40–48

```
42 Вызывает operation.template apply<Point, Dimension>(point)
43 Возвращает coordinates_scanner < Point, Dimension + 1 >::apply(point, operation)
```

<a id="sym-1657206"></a>

## boost::geometry::detail::coordinates_scanner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/for_each_coordinate.hpp, строка 55 · function

```
Op boost::geometry::detail::coordinates_scanner::apply(Point &,Op operation)
```

AST · строки 55–58

```
57 Возвращает operation
```

<a id="sym-1657207"></a>

## boost::geometry::for_each_coordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/for_each_coordinate.hpp, строка 65 · function

```
void boost::geometry::for_each_coordinate(Point & point,Op operation)
```

AST · строки 65–70

```
67 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point>) )
69 Вызывает detail::coordinates_scanner<Point>::apply(point, operation)
```

<a id="sym-1657208"></a>

## boost::geometry::for_each_coordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/for_each_coordinate.hpp, строка 73 · function

```
Op boost::geometry::for_each_coordinate(Point const & point,Op operation)
```

AST · строки 73–78

```
75 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point>) )
77 Возвращает detail::coordinates_scanner<Point const>::apply(point, operation)
```

<a id="sym-1657209"></a>

## boost::geometry::detail::isinf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_infinite_coordinate.hpp, строка 31 · function

```
bool boost::geometry::detail::isinf::apply(T const & t)
```

Возвращает результат boost::math::isinf с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает boost::math::isinf(t)
```

<a id="sym-1657210"></a>

## boost::geometry::has_infinite_coordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_infinite_coordinate.hpp, строка 41 · function

```
bool boost::geometry::has_infinite_coordinate(Point const & point)
```

AST · строки 41–52

```
43 Возвращает detail::has_coordinate_with_property < Point, detail::isinf, std::is_floating_point < coordinate_type_t<Point> >::value >::apply(point)
```

<a id="sym-1657211"></a>

## boost::geometry::detail::isnan::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_nan_coordinate.hpp, строка 35 · function

```
bool boost::geometry::detail::isnan::apply(T const & t)
```

Возвращает результат boost::math::isnan с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает boost::math::isnan(t)
```

<a id="sym-1657212"></a>

## boost::geometry::detail::has_coordinate_with_property::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_nan_coordinate.hpp, строка 51 · function

```
bool boost::geometry::detail::has_coordinate_with_property::apply(Point const & point)
```

AST · строки 51–58

```
53 Возвращает Predicate::apply(geometry::get<I>(point)) || has_coordinate_with_property < Point, Predicate, Enable, I+1, N >::apply(point)
```

<a id="sym-1657213"></a>

## boost::geometry::detail::has_coordinate_with_property::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_nan_coordinate.hpp, строка 64 · function

```
bool boost::geometry::detail::has_coordinate_with_property::apply(Point const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–67

```
66 Возвращает false
```

<a id="sym-1657214"></a>

## boost::geometry::detail::has_coordinate_with_property::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_nan_coordinate.hpp, строка 73 · function

```
bool boost::geometry::detail::has_coordinate_with_property::apply(Point const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1657215"></a>

## boost::geometry::has_nan_coordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_nan_coordinate.hpp, строка 83 · function

```
bool boost::geometry::has_nan_coordinate(Point const & point)
```

AST · строки 83–94

```
85 Возвращает detail::has_coordinate_with_property < Point, detail::isnan, std::is_floating_point < coordinate_type_t<Point> >::value >::apply(point)
```

<a id="sym-1657216"></a>

## boost::geometry::detail::is_not_finite::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_non_finite_coordinate.hpp, строка 31 · function

```
bool boost::geometry::detail::is_not_finite::apply(T const & t)
```

AST · строки 31–34

```
33 Возвращает ! boost::math::isfinite(t)
```

<a id="sym-1657217"></a>

## boost::geometry::has_non_finite_coordinate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/has_non_finite_coordinate.hpp, строка 41 · function

```
bool boost::geometry::has_non_finite_coordinate(Point const & point)
```

AST · строки 41–52

```
43 Возвращает detail::has_coordinate_with_property < Point, detail::is_not_finite, std::is_floating_point < coordinate_type_t<Point> >::value >::apply(point)
```

<a id="sym-1657218"></a>

## boost::geometry::is_inverse_spheroidal_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/is_inverse_spheroidal_coordinates.hpp, строка 26 · function

```
bool boost::geometry::is_inverse_spheroidal_coordinates(Box const & box)
```

AST · строки 26–38

```
28 Операция — using point_type = point_type_t<Box>;
29 Операция — using bound_type = coordinate_type_t<point_type>;
31 Объявляет — bound_type const high = util::bounds<bound_type>::highest();
32 Объявляет — bound_type const low = util::bounds<bound_type>::lowest();
34 Возвращает (geometry::get<0, 0>(box) == high) && (geometry::get<0, 1>(box) == high) && (geometry::get<1, 0>(box) == low) && (geometry::get<1, 1>(box) == low)
```

<a id="sym-1657219"></a>

## boost::geometry::math::detail::greatest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 51 · function

```
T const & boost::geometry::math::detail::greatest(T const & v1,T const & v2)
```

Границы Ctags · строки 51–54

```
53 Возвращает (std::max)(v1, v2)
```

<a id="sym-1657220"></a>

## boost::geometry::math::detail::greatest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 57 · function

```
T const & boost::geometry::math::detail::greatest(T const & v1,T const & v2,T const & v3)
```

Границы Ctags · строки 57–60

```
59 Возвращает (std::max)(greatest(v1, v2), v3)
```

<a id="sym-1657221"></a>

## boost::geometry::math::detail::greatest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 63 · function

```
T const & boost::geometry::math::detail::greatest(T const & v1,T const & v2,T const & v3,T const & v4)
```

Границы Ctags · строки 63–66

```
65 Возвращает (std::max)(greatest(v1, v2, v3), v4)
```

<a id="sym-1657222"></a>

## boost::geometry::math::detail::greatest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 69 · function

```
T const & boost::geometry::math::detail::greatest(T const & v1,T const & v2,T const & v3,T const & v4,T const & v5)
```

Границы Ctags · строки 69–72

```
71 Возвращает (std::max)(greatest(v1, v2, v3, v4), v5)
```

<a id="sym-1657223"></a>

## boost::geometry::math::detail::bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 76 · function

```
T boost::geometry::math::detail::bounded(T const & v,T const & lower,T const & upper)
```

AST · строки 76–79

```
78 Возвращает (std::min)((std::max)(v, lower), upper)
```

<a id="sym-1657224"></a>

## boost::geometry::math::detail::bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 82 · function

```
T boost::geometry::math::detail::bounded(T const & v,T const & lower)
```

AST · строки 82–85

```
84 Возвращает (std::max)(v, lower)
```

<a id="sym-1657225"></a>

## boost::geometry::math::detail::abs::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 92 · function

```
T boost::geometry::math::detail::abs::apply(T const & value)
```

AST · строки 92–96

```
94 Объявляет — T const zero = T();
95 Возвращает value < zero ? -value : value
```

<a id="sym-1657226"></a>

## boost::geometry::math::detail::abs::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 102 · function

```
T boost::geometry::math::detail::abs::apply(T const & value)
```

AST · строки 102–108

```
104 Объявляет — using ::fabs;
105 Объявляет — using std::fabs;
107 Возвращает fabs(value)
```

<a id="sym-1657227"></a>

## boost::geometry::math::detail::equals_default_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 115 · function

```
T boost::geometry::math::detail::equals_default_policy::apply(T const & a,T const & b)
```

AST · строки 115–119

```
118 Возвращает greatest(abs<T>::apply(a), abs<T>::apply(b), T(1))
```

<a id="sym-1657228"></a>

## boost::geometry::math::detail::equals_factor_policy::equals_factor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 126 · function

```
boost::geometry::math::detail::equals_factor_policy::equals_factor_policy()
```

AST · строки 126–127

```
127 Инициализирует — : factor(1)
127 Пустое тело функции.
```

<a id="sym-1657229"></a>

## boost::geometry::math::detail::equals_factor_policy::equals_factor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 128 · function

```
boost::geometry::math::detail::equals_factor_policy::equals_factor_policy(T const & v)
```

AST · строки 128–130

```
129 Инициализирует — : factor(greatest(abs<T>::apply(v), T(1)))
130 Пустое тело функции.
```

<a id="sym-1657230"></a>

## boost::geometry::math::detail::equals_factor_policy::equals_factor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 131 · function

```
boost::geometry::math::detail::equals_factor_policy::equals_factor_policy(T const & v0,T const & v1,T const & v2,T const & v3)
```

AST · строки 131–135

```
132 Инициализирует — : factor(greatest(abs<T>::apply(v0), abs<T>::apply(v1), abs<T>::apply(v2), abs<T>::apply(v3), T(1)))
135 Пустое тело функции.
```

<a id="sym-1657231"></a>

## boost::geometry::math::detail::equals_factor_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 137 · function

```
T const & boost::geometry::math::detail::equals_factor_policy::apply(T const &,T const &) const
```

Границы Ctags · строки 137–140

```
139 Возвращает factor
```

<a id="sym-1657232"></a>

## boost::geometry::math::detail::equals_factor_policy::multiply_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 143 · function

```
void boost::geometry::math::detail::equals_factor_policy::multiply_epsilon(E const & multiplier)
```

AST · строки 143–146

```
145 Обновляет factor операцией *= с multiplier
```

<a id="sym-1657233"></a>

## boost::geometry::math::detail::equals_factor_policy::equals_factor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 154 · function

```
boost::geometry::math::detail::equals_factor_policy::equals_factor_policy()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1657234"></a>

## boost::geometry::math::detail::equals_factor_policy::equals_factor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 155 · function

```
boost::geometry::math::detail::equals_factor_policy::equals_factor_policy(T const &)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1657235"></a>

## boost::geometry::math::detail::equals_factor_policy::equals_factor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 156 · function

```
boost::geometry::math::detail::equals_factor_policy::equals_factor_policy(T const &,T const &,T const &,T const &)
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-1657236"></a>

## boost::geometry::math::detail::equals_factor_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 158 · function

```
T boost::geometry::math::detail::equals_factor_policy::apply(T const &,T const &)
```

Возвращает результат T с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает T(1)
```

<a id="sym-1657237"></a>

## boost::geometry::math::detail::equals_factor_policy::multiply_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 163 · function

```
void boost::geometry::math::detail::equals_factor_policy::multiply_epsilon(T const &)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1657238"></a>

## boost::geometry::math::detail::equals::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 171 · function

```
bool boost::geometry::math::detail::equals::apply(Type const & a,Type const & b,Policy const &)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 171–174

```
173 Возвращает a == b
```

<a id="sym-1657239"></a>

## boost::geometry::math::detail::equals::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 181 · function

```
bool boost::geometry::math::detail::equals::apply(Type const & a,Type const & b,Policy const & policy)
```

AST · строки 181–201

```
183 Вызывает boost::ignore_unused(policy)
185 Если (a == b)
187   Возвращает true
190 Если (boost::math::isfinite(a) && boost::math::isfinite(b))
194   Возвращает abs<Type>::apply(a - b) <= std::numeric_limits<Type>::epsilon() * policy.apply(a, b)
197 Иначе
199   Возвращает a == b
```

<a id="sym-1657240"></a>

## boost::geometry::math::detail::equals_by_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 205 · function

```
bool boost::geometry::math::detail::equals_by_policy(T1 const & a,T2 const & b,Policy const & policy)
```

AST · строки 205–211

```
207 Возвращает detail::equals < typename select_most_precise<T1, T2>::type >::apply(a, b, policy)
```

<a id="sym-1657241"></a>

## boost::geometry::math::detail::smaller::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 217 · function

```
bool boost::geometry::math::detail::smaller::apply(Type const & a,Type const & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 217–220

```
219 Возвращает a < b
```

<a id="sym-1657242"></a>

## boost::geometry::math::detail::smaller::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 226 · function

```
bool boost::geometry::math::detail::smaller::apply(Type const & a,Type const & b)
```

AST · строки 226–234

```
228 Если (!(a < b))
230   Возвращает false
233 Возвращает ! equals<Type, true>::apply(b, a, equals_default_policy())
```

<a id="sym-1657243"></a>

## boost::geometry::math::detail::smaller_or_equals::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 241 · function

```
bool boost::geometry::math::detail::smaller_or_equals::apply(Type const & a,Type const & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 241–244

```
243 Возвращает a <= b
```

<a id="sym-1657244"></a>

## boost::geometry::math::detail::smaller_or_equals::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 250 · function

```
bool boost::geometry::math::detail::smaller_or_equals::apply(Type const & a,Type const & b)
```

AST · строки 250–258

```
252 Если (a <= b)
254   Возвращает true
257 Возвращает equals<Type, true>::apply(a, b, equals_default_policy())
```

<a id="sym-1657245"></a>

## boost::geometry::math::detail::square_root::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 277 · function

```
T boost::geometry::math::detail::square_root::apply(T const & value)
```

AST · строки 277–288

```
284 Объявляет — using ::sqrt;
285 Объявляет — using std::sqrt;
287 Возвращает sqrt(value)
```

<a id="sym-1657246"></a>

## boost::geometry::math::detail::square_root_for_fundamental_fp::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 296 · function

```
FundamentalFP boost::geometry::math::detail::square_root_for_fundamental_fp::apply(FundamentalFP const & value)
```

AST · строки 296–318

```
298 Ветка препроцессора — #ifdef BOOST_GEOMETRY_SQRT_CHECK_FINITENESS
305   Если (boost::math::isfinite(value))
307     Возвращает std::sqrt(value)
309   Иначе
309     Если (boost::math::isinf(value) && value < 0)
311       Возвращает -std::numeric_limits<FundamentalFP>::quiet_NaN()
313   Возвращает value
314   Ветка препроцессора — #else
316     Возвращает std::sqrt(value)
```

<a id="sym-1657247"></a>

## boost::geometry::math::detail::square_root::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 344 · function

```
double boost::geometry::math::detail::square_root::apply(T const & value)
```

AST · строки 344–355

```
351 Возвращает square_root_for_fundamental_fp < double >::apply(util::numeric_cast<double>(value))
```

<a id="sym-1657248"></a>

## boost::geometry::math::detail::modulo::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 369 · function

```
T boost::geometry::math::detail::modulo::apply(T const & value1,T const & value2)
```

Возвращает результат mod с аргументами value1, value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–376

```
375 Возвращает mod(value1, value2)
```

<a id="sym-1657249"></a>

## boost::geometry::math::detail::modulo_for_fundamental::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 388 · function

```
Fundamental boost::geometry::math::detail::modulo_for_fundamental::apply(Fundamental const & value1,Fundamental const & value2)
```

AST · строки 388–392

```
391 Возвращает value1 % value2
```

<a id="sym-1657250"></a>

## boost::geometry::math::detail::modulo_for_fundamental::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 401 · function

```
Fundamental boost::geometry::math::detail::modulo_for_fundamental::apply(Fundamental const & value1,Fundamental const & value2)
```

Возвращает результат std::fmod с аргументами value1, value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–405

```
404 Возвращает std::fmod(value1, value2)
```

<a id="sym-1657251"></a>

## boost::geometry::math::detail::define_pi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 423 · function

```
T boost::geometry::math::detail::define_pi::apply()
```

AST · строки 423–427

```
426 Возвращает boost::math::constants::pi<T>()
```

<a id="sym-1657252"></a>

## boost::geometry::math::detail::define_two_pi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 433 · function

```
T boost::geometry::math::detail::define_two_pi::apply()
```

AST · строки 433–437

```
436 Возвращает boost::math::constants::two_pi<T>()
```

<a id="sym-1657253"></a>

## boost::geometry::math::detail::define_half_pi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 443 · function

```
T boost::geometry::math::detail::define_half_pi::apply()
```

AST · строки 443–447

```
446 Возвращает boost::math::constants::half_pi<T>()
```

<a id="sym-1657254"></a>

## boost::geometry::math::detail::relaxed_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 453 · function

```
T boost::geometry::math::detail::relaxed_epsilon::apply(T const & factor)
```

AST · строки 453–456

```
455 Возвращает factor * std::numeric_limits<T>::epsilon()
```

<a id="sym-1657255"></a>

## boost::geometry::math::detail::scaled_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 467 · function

```
T boost::geometry::math::detail::scaled_epsilon::apply(T const & val)
```

AST · строки 467–471

```
469 Возвращает (std::max)(abs<T>::apply(val), T(1)) * std::numeric_limits<T>::epsilon()
```

<a id="sym-1657256"></a>

## boost::geometry::math::detail::scaled_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 473 · function

```
T boost::geometry::math::detail::scaled_epsilon::apply(T const & val,T const & eps)
```

AST · строки 473–477

```
475 Возвращает (std::max)(abs<T>::apply(val), T(1)) * eps
```

<a id="sym-1657257"></a>

## boost::geometry::math::detail::scaled_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 483 · function

```
T boost::geometry::math::detail::scaled_epsilon::apply(T const &)
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает T(0)
```

<a id="sym-1657258"></a>

## boost::geometry::math::detail::scaled_epsilon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 488 · function

```
T boost::geometry::math::detail::scaled_epsilon::apply(T const &,T const &)
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает T(0)
```

<a id="sym-1657259"></a>

## boost::geometry::math::detail::rounding_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 500 · function

```
Result boost::geometry::math::detail::rounding_cast::apply(Source const & v)
```

AST · строки 500–503

```
502 Возвращает util::numeric_cast<Result>(v)
```

<a id="sym-1657260"></a>

## boost::geometry::math::detail::rounding_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 510 · function

```
Source boost::geometry::math::detail::rounding_cast::apply(Source const & v)
```

AST · строки 510–513

```
512 Возвращает v
```

<a id="sym-1657261"></a>

## boost::geometry::math::detail::rounding_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 520 · function

```
Result boost::geometry::math::detail::rounding_cast::apply(Source const & v)
```

AST · строки 520–525

```
522 Возвращает util::numeric_cast<Result>(v < Source(0) ? v - Source(0.5) : v + Source(0.5))
```

<a id="sym-1657262"></a>

## boost::geometry::math::detail::divide::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 531 · function

```
T boost::geometry::math::detail::divide::apply(T const & n,T const & d)
```

AST · строки 531–534

```
533 Возвращает n / d
```

<a id="sym-1657263"></a>

## boost::geometry::math::detail::divide::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 540 · function

```
T boost::geometry::math::detail::divide::apply(T const & n,T const & d)
```

AST · строки 540–549

```
542 Возвращает n == 0 ? 0 : n < 0 ? (d < 0 ? (n + (-d + 1) / 2) / d + 1 : (n + ( d + 1) / 2) / d - 1 ) : (d < 0 ? (n - (-d + 1) / 2) / d - 1 : (n - ( d + 1) / 2) / d + 1 )
```

<a id="sym-1657264"></a>

## boost::geometry::math::pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 557 · function

```
T boost::geometry::math::pi()
```

AST · строки 557–557

```
557 Возвращает detail::define_pi<T>::apply()
```

<a id="sym-1657265"></a>

## boost::geometry::math::two_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 560 · function

```
T boost::geometry::math::two_pi()
```

AST · строки 560–560

```
560 Возвращает detail::define_two_pi<T>::apply()
```

<a id="sym-1657266"></a>

## boost::geometry::math::half_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 563 · function

```
T boost::geometry::math::half_pi()
```

AST · строки 563–563

```
563 Возвращает detail::define_half_pi<T>::apply()
```

<a id="sym-1657267"></a>

## boost::geometry::math::relaxed_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 566 · function

```
T boost::geometry::math::relaxed_epsilon(T const & factor)
```

AST · строки 566–569

```
568 Возвращает detail::relaxed_epsilon<T>::apply(factor)
```

<a id="sym-1657268"></a>

## boost::geometry::math::scaled_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 572 · function

```
T boost::geometry::math::scaled_epsilon(T const & value)
```

AST · строки 572–575

```
574 Возвращает detail::scaled_epsilon<T>::apply(value)
```

<a id="sym-1657269"></a>

## boost::geometry::math::scaled_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 578 · function

```
T boost::geometry::math::scaled_epsilon(T const & value,T const & eps)
```

AST · строки 578–581

```
580 Возвращает detail::scaled_epsilon<T>::apply(value, eps)
```

<a id="sym-1657270"></a>

## boost::geometry::math::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 599 · function

```
bool boost::geometry::math::equals(T1 const & a,T2 const & b)
```

AST · строки 599–605

```
601 Возвращает detail::equals < typename select_most_precise<T1, T2>::type >::apply(a, b, detail::equals_default_policy())
```

<a id="sym-1657271"></a>

## boost::geometry::math::equals_with_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 608 · function

```
bool boost::geometry::math::equals_with_epsilon(T1 const & a,T2 const & b)
```

AST · строки 608–614

```
610 Возвращает detail::equals_with_epsilon < typename select_most_precise<T1, T2>::type >::apply(a, b, detail::equals_default_policy())
```

<a id="sym-1657272"></a>

## boost::geometry::math::smaller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 617 · function

```
bool boost::geometry::math::smaller(T1 const & a,T2 const & b)
```

AST · строки 617–623

```
619 Возвращает detail::smaller < typename select_most_precise<T1, T2>::type >::apply(a, b)
```

<a id="sym-1657273"></a>

## boost::geometry::math::larger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 626 · function

```
bool boost::geometry::math::larger(T1 const & a,T2 const & b)
```

AST · строки 626–632

```
628 Возвращает detail::smaller < typename select_most_precise<T1, T2>::type >::apply(b, a)
```

<a id="sym-1657274"></a>

## boost::geometry::math::smaller_or_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 635 · function

```
bool boost::geometry::math::smaller_or_equals(T1 const & a,T2 const & b)
```

AST · строки 635–641

```
637 Возвращает detail::smaller_or_equals < typename select_most_precise<T1, T2>::type >::apply(a, b)
```

<a id="sym-1657275"></a>

## boost::geometry::math::larger_or_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 644 · function

```
bool boost::geometry::math::larger_or_equals(T1 const & a,T2 const & b)
```

AST · строки 644–650

```
646 Возвращает detail::smaller_or_equals < typename select_most_precise<T1, T2>::type >::apply(b, a)
```

<a id="sym-1657276"></a>

## boost::geometry::math::d2r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 654 · function

```
T boost::geometry::math::d2r()
```

AST · строки 654–658

```
656 Объявляет — static T const conversion_coefficient = geometry::math::pi<T>() / T(180.0);
657 Возвращает conversion_coefficient
```

<a id="sym-1657277"></a>

## boost::geometry::math::r2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 661 · function

```
T boost::geometry::math::r2d()
```

AST · строки 661–665

```
663 Объявляет — static T const conversion_coefficient = T(180.0) / geometry::math::pi<T>();
664 Возвращает conversion_coefficient
```

<a id="sym-1657278"></a>

## boost::geometry::math::wrap_azimuth_in_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 671 · function

```
T boost::geometry::math::wrap_azimuth_in_radian(T const & azimuth)
```

AST · строки 671–679

```
673 Объявляет — static T const pi = geometry::math::pi<T>();
674 Объявляет — static T const two_pi = geometry::math::two_pi<T>();
675 Объявляет — T result = azimuth;
676 Цикл с условием — while (result > pi)
676   Обновляет result операцией -= с two_pi
677 Цикл с условием — while (result < -pi)
677   Обновляет result операцией += с two_pi
678 Возвращает result
```

<a id="sym-1657279"></a>

## boost::geometry::math::detail::as_radian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 689 · function

```
T boost::geometry::math::detail::as_radian::apply(T const & value)
```

AST · строки 689–692

```
691 Возвращает value
```

<a id="sym-1657280"></a>

## boost::geometry::math::detail::as_radian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 699 · function

```
T boost::geometry::math::detail::as_radian::apply(T const & value)
```

AST · строки 699–702

```
701 Возвращает value * d2r<T>()
```

<a id="sym-1657281"></a>

## boost::geometry::math::detail::from_radian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 709 · function

```
T boost::geometry::math::detail::from_radian::apply(T const & value)
```

AST · строки 709–712

```
711 Возвращает value
```

<a id="sym-1657282"></a>

## boost::geometry::math::detail::from_radian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 719 · function

```
T boost::geometry::math::detail::from_radian::apply(T const & value)
```

AST · строки 719–722

```
721 Возвращает value * r2d<T>()
```

<a id="sym-1657283"></a>

## boost::geometry::math::as_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 729 · function

```
T boost::geometry::math::as_radian(T const & value)
```

AST · строки 729–732

```
731 Возвращает detail::as_radian<DegreeOrRadian>::apply(value)
```

<a id="sym-1657284"></a>

## boost::geometry::math::from_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 735 · function

```
T boost::geometry::math::from_radian(T const & value)
```

AST · строки 735–738

```
737 Возвращает detail::from_radian<DegreeOrRadian>::apply(value)
```

<a id="sym-1657285"></a>

## boost::geometry::math::hav

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 748 · function

```
T boost::geometry::math::hav(T const & theta)
```

AST · строки 748–753

```
750 Объявляет — T const half = T(0.5);
751 Объявляет — T const sn = sin(half * theta);
752 Возвращает sn * sn
```

<a id="sym-1657286"></a>

## boost::geometry::math::sqr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 762 · function

```
T boost::geometry::math::sqr(T const & value)
```

AST · строки 762–765

```
764 Возвращает value * value
```

<a id="sym-1657287"></a>

## boost::geometry::math::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 775 · function

```
detail::square_root<T>::return_type boost::geometry::math::sqrt(T const & value)
```

AST · строки 775–781

```
777 Возвращает detail::square_root < T, std::is_fundamental<T>::value >::apply(value)
```

<a id="sym-1657288"></a>

## boost::geometry::math::mod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 793 · function

```
detail::modulo<T>::return_type boost::geometry::math::mod(T const & value1,T const & value2)
```

AST · строки 793–799

```
795 Возвращает detail::modulo < T, std::is_fundamental<T>::value >::apply(value1, value2)
```

<a id="sym-1657289"></a>

## boost::geometry::math::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 807 · function

```
T boost::geometry::math::abs(T const & value)
```

AST · строки 807–810

```
809 Возвращает detail::abs<T>::apply(value)
```

<a id="sym-1657290"></a>

## boost::geometry::math::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 817 · function

```
int boost::geometry::math::sign(T const & value)
```

AST · строки 817–821

```
819 Объявляет — T const zero = T();
820 Возвращает value > zero ? 1 : value < zero ? -1 : 0
```

<a id="sym-1657291"></a>

## boost::geometry::math::rounding_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 832 · function

```
Result boost::geometry::math::rounding_cast(T const & v)
```

AST · строки 832–835

```
834 Возвращает detail::rounding_cast<Result, T>::apply(v)
```

<a id="sym-1657292"></a>

## boost::geometry::math::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 843 · function

```
T boost::geometry::math::divide(T const & n,T const & d)
```

AST · строки 843–846

```
845 Возвращает detail::divide<T>::apply(n, d)
```

<a id="sym-1657293"></a>

## boost::geometry::math::sin_cos_degrees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 856 · function

```
void boost::geometry::math::sin_cos_degrees(T const & x,T & sinx,T & cosx)
```

AST с фрагментами · строки 856–887

```
863 Объявляет — T remainder = math::mod(x, T(360));
864 Объявляет — T const quotient = std::floor(remainder / T(90) + T(0.5));
865 Обновляет remainder операцией -= с T(90) * quotient
868 Обновляет remainder операцией *= с d2r<T>()
870 Объявляет — T const s = sin(remainder);
871 Объявляет — T const c = cos(remainder);
873 Выбор ветви — switch (unsigned(quotient) & 3U)
875   Ветка 0U
875     Записывает в sinx значение s
875     Записывает в cosx значение c
875     Выходит из ближайшего цикла или switch — break;
876   Ветка 1U
876     Записывает в sinx значение c
876     Записывает в cosx значение -s
876     Выходит из ближайшего цикла или switch — break;
877   Ветка 2U
877     Записывает в sinx значение -s
877     Записывает в cosx значение -c
877     Выходит из ближайшего цикла или switch — break;
878   Ветка default
878     Записывает в sinx значение -c
878     Записывает в cosx значение s
878     Выходит из ближайшего цикла или switch — break;
882 Если (x != 0)
884   Обновляет sinx операцией += с T(0)
885   Обновляет cosx операцией += с T(0)
```

<a id="sym-1657294"></a>

## boost::geometry::math::round_angle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 893 · function

```
T boost::geometry::math::round_angle(T const & x)
```

AST · строки 893–907

```
894 Объявляет — static const T z = 1/T(16);
896 Если (x == 0)
898   Возвращает 0
901 Объявляет — T y = math::abs(x);
904 Записывает в y значение y < z ? z - (z - y) : y
906 Возвращает x < 0 ? -y : y
```

<a id="sym-1657295"></a>

## boost::geometry::math::horner_evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 915 · function

```
NT boost::geometry::math::horner_evaluate(NT const & x,IteratorType begin,IteratorType end)
```

AST · строки 915–927

```
919 Объявляет — NT result(0);
920 Объявляет — IteratorType it = end;
921 Тело цикла — do
923   Записывает в result значение result * x + *--it
921 Условие продолжения — (it != begin)
926 Возвращает result
```

<a id="sym-1657296"></a>

## boost::geometry::math::polyval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 933 · function

```
CT boost::geometry::math::polyval(IteratorType first,IteratorType last,CT const & eps)
```

AST · строки 933–948

```
937 Объявляет — int N = std::distance(first, last) - 1;
938 Объявляет — int index = 0;
940 Объявляет — CT y = N < 0 ? 0 : *(first + (index++));
942 Цикл с условием — while (--N >= 0)
944   Записывает в y значение y * eps + *(first + (index++))
947 Возвращает y
```

<a id="sym-1657297"></a>

## boost::geometry::math::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/math.hpp, строка 955 · function

```
T1 boost::geometry::math::pow(T1 const & a,T2 const & b)
```

AST · строки 955–959

```
957 Объявляет — using std::pow;
958 Возвращает pow(a, b)
```

<a id="sym-1657298"></a>

## boost::geometry::math::detail::normalize_spheroidal_box_coordinates::is_band

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 37 · function

```
bool boost::geometry::math::detail::normalize_spheroidal_box_coordinates::is_band(CoordinateType const & longitude1,CoordinateType const & longitude2)
```

AST · строки 37–42

```
40 Возвращает math::larger_or_equals(math::abs(longitude1 - longitude2), constants::period())
```

<a id="sym-1657299"></a>

## boost::geometry::math::detail::normalize_spheroidal_box_coordinates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 45 · function

```
void boost::geometry::math::detail::normalize_spheroidal_box_coordinates::apply(CoordinateType & longitude1,CoordinateType & latitude1,CoordinateType & longitude2,CoordinateType & latitude2,bool band)
```

AST · строки 45–95

```
51 Вызывает normalize::apply(longitude1, latitude1, false)
52 Вызывает normalize::apply(longitude2, latitude2, false)
54 Вызывает latitude_convert_if_polar<Units, IsEquatorial>::apply(latitude1)
55 Вызывает latitude_convert_if_polar<Units, IsEquatorial>::apply(latitude2)
57 Если (math::equals(latitude1, constants::min_latitude()) && math::equals(latitude2, constants::min_latitude()))
61   Записывает в longitude1 значение longitude2 = CoordinateType(0)
63 Иначе
63   Если (math::equals(latitude1, constants::max_latitude()) && math::equals(latitude2, constants::max_latitude()))
67     Записывает в longitude1 значение longitude2 = CoordinateType(0)
69   Иначе
69     Если (band)
73       Записывает в longitude1 значение constants::min_longitude()
74       Записывает в longitude2 значение constants::max_longitude()
76     Иначе
76       Если (longitude1 > longitude2)
80         Обновляет longitude2 операцией += с constants::period()
83 Вызывает latitude_convert_if_polar<Units, IsEquatorial>::apply(latitude1)
84 Вызывает latitude_convert_if_polar<Units, IsEquatorial>::apply(latitude2)
86 Ветка препроцессора — #ifdef BOOST_GEOMETRY_NORMALIZE_LATITUDE
87   Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(latitude1, latitude2))
88   Вызывает BOOST_GEOMETRY_ASSERT(! math::smaller(latitude1, constants::min_latitude()))
89   Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(latitude2, constants::max_latitude()))
92 Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(longitude1, longitude2))
93 Вызывает BOOST_GEOMETRY_ASSERT(! math::smaller(longitude1, constants::min_longitude()))
94 Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(longitude2 - longitude1, constants::period()))
```

<a id="sym-1657300"></a>

## boost::geometry::math::detail::normalize_spheroidal_box_coordinates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 97 · function

```
void boost::geometry::math::detail::normalize_spheroidal_box_coordinates::apply(CoordinateType & longitude1,CoordinateType & latitude1,CoordinateType & longitude2,CoordinateType & latitude2)
```

AST · строки 97–105

```
102 Объявляет — bool const band = is_band(longitude1, longitude2);
104 Вызывает apply(longitude1, latitude1, longitude2, latitude2, band)
```

<a id="sym-1657301"></a>

## boost::geometry::math::normalize_spheroidal_box_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 124 · function

```
void boost::geometry::math::normalize_spheroidal_box_coordinates(CoordinateType & longitude1,CoordinateType & latitude1,CoordinateType & longitude2,CoordinateType & latitude2)
```

AST · строки 124–133

```
129 Вызывает detail::normalize_spheroidal_box_coordinates < Units, CoordinateType >::apply(longitude1, latitude1, longitude2, latitude2)
```

<a id="sym-1657302"></a>

## boost::geometry::math::normalize_spheroidal_box_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 136 · function

```
void boost::geometry::math::normalize_spheroidal_box_coordinates(CoordinateType & longitude1,CoordinateType & latitude1,CoordinateType & longitude2,CoordinateType & latitude2)
```

AST · строки 136–145

```
141 Вызывает detail::normalize_spheroidal_box_coordinates < Units, CoordinateType, IsEquatorial >::apply(longitude1, latitude1, longitude2, latitude2)
```

<a id="sym-1657303"></a>

## boost::geometry::math::normalize_spheroidal_box_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 160 · function

```
void boost::geometry::math::normalize_spheroidal_box_coordinates(CoordinateType & longitude1,CoordinateType & latitude1,CoordinateType & longitude2,CoordinateType & latitude2,bool band)
```

AST · строки 160–170

```
166 Вызывает detail::normalize_spheroidal_box_coordinates < Units, CoordinateType >::apply(longitude1, latitude1, longitude2, latitude2, band)
```

<a id="sym-1657304"></a>

## boost::geometry::math::normalize_spheroidal_box_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_box_coordinates.hpp, строка 173 · function

```
void boost::geometry::math::normalize_spheroidal_box_coordinates(CoordinateType & longitude1,CoordinateType & latitude1,CoordinateType & longitude2,CoordinateType & latitude2,bool band)
```

AST · строки 173–183

```
179 Вызывает detail::normalize_spheroidal_box_coordinates < Units, CoordinateType, IsEquatorial >::apply(longitude1, latitude1, longitude2, latitude2, band)
```

<a id="sym-1657305"></a>

## boost::geometry::math::detail::constants_on_spheroid::period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 37 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::period()
```

AST · строки 37–40

```
39 Возвращает math::two_pi<CoordinateType>()
```

<a id="sym-1657306"></a>

## boost::geometry::math::detail::constants_on_spheroid::half_period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 42 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::half_period()
```

AST · строки 42–45

```
44 Возвращает math::pi<CoordinateType>()
```

<a id="sym-1657307"></a>

## boost::geometry::math::detail::constants_on_spheroid::quarter_period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 47 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::quarter_period()
```

AST · строки 47–52

```
49 Объявляет — static CoordinateType const pi_half = math::pi<CoordinateType>() / CoordinateType(2);
51 Возвращает pi_half
```

<a id="sym-1657308"></a>

## boost::geometry::math::detail::constants_on_spheroid::min_longitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 54 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::min_longitude()
```

AST · строки 54–58

```
56 Объявляет — static CoordinateType const minus_pi = -math::pi<CoordinateType>();
57 Возвращает minus_pi
```

<a id="sym-1657309"></a>

## boost::geometry::math::detail::constants_on_spheroid::max_longitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 60 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::max_longitude()
```

AST · строки 60–63

```
62 Возвращает math::pi<CoordinateType>()
```

<a id="sym-1657310"></a>

## boost::geometry::math::detail::constants_on_spheroid::min_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 65 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::min_latitude()
```

AST · строки 65–70

```
67 Объявляет — static CoordinateType const minus_half_pi = -math::half_pi<CoordinateType>();
69 Возвращает minus_half_pi
```

<a id="sym-1657311"></a>

## boost::geometry::math::detail::constants_on_spheroid::max_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 72 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::max_latitude()
```

AST · строки 72–75

```
74 Возвращает math::half_pi<CoordinateType>()
```

<a id="sym-1657312"></a>

## boost::geometry::math::detail::constants_on_spheroid::min_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 82 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::min_latitude()
```

Возвращает результат CoordinateType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает CoordinateType(0)
```

<a id="sym-1657313"></a>

## boost::geometry::math::detail::constants_on_spheroid::max_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 87 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::max_latitude()
```

AST · строки 87–90

```
89 Возвращает math::pi<CoordinateType>()
```

<a id="sym-1657314"></a>

## boost::geometry::math::detail::constants_on_spheroid::period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 96 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::period()
```

Возвращает результат CoordinateType с аргументами 360.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает CoordinateType(360.0)
```

<a id="sym-1657315"></a>

## boost::geometry::math::detail::constants_on_spheroid::half_period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 101 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::half_period()
```

Возвращает результат CoordinateType с аргументами 180.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает CoordinateType(180.0)
```

<a id="sym-1657316"></a>

## boost::geometry::math::detail::constants_on_spheroid::quarter_period

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 106 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::quarter_period()
```

Возвращает результат CoordinateType с аргументами 90.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает CoordinateType(90.0)
```

<a id="sym-1657317"></a>

## boost::geometry::math::detail::constants_on_spheroid::min_longitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 111 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::min_longitude()
```

Возвращает результат CoordinateType с аргументами -180.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает CoordinateType(-180.0)
```

<a id="sym-1657318"></a>

## boost::geometry::math::detail::constants_on_spheroid::max_longitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 116 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::max_longitude()
```

Возвращает результат CoordinateType с аргументами 180.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает CoordinateType(180.0)
```

<a id="sym-1657319"></a>

## boost::geometry::math::detail::constants_on_spheroid::min_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 121 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::min_latitude()
```

Возвращает результат CoordinateType с аргументами -90.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает CoordinateType(-90.0)
```

<a id="sym-1657320"></a>

## boost::geometry::math::detail::constants_on_spheroid::max_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 126 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::max_latitude()
```

Возвращает результат CoordinateType с аргументами 90.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает CoordinateType(90.0)
```

<a id="sym-1657321"></a>

## boost::geometry::math::detail::constants_on_spheroid::min_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 136 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::min_latitude()
```

Возвращает результат CoordinateType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает CoordinateType(0)
```

<a id="sym-1657322"></a>

## boost::geometry::math::detail::constants_on_spheroid::max_latitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 141 · function

```
CoordinateType boost::geometry::math::detail::constants_on_spheroid::max_latitude()
```

Возвращает результат CoordinateType с аргументами 180.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает CoordinateType(180.0)
```

<a id="sym-1657323"></a>

## boost::geometry::math::latitude_convert_ep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 153 · function

```
CoordinateType boost::geometry::math::latitude_convert_ep(CoordinateType const & lat)
```

AST · строки 153–158

```
155 Операция — using constants = math::detail::constants_on_spheroid<CoordinateType, Units>;
157 Возвращает constants::quarter_period() - lat
```

<a id="sym-1657324"></a>

## boost::geometry::math::is_latitude_pole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 162 · function

```
bool boost::geometry::math::is_latitude_pole(T const & lat)
```

AST · строки 162–170

```
164 Операция — using constants = math::detail::constants_on_spheroid<T, Units>;
166 Возвращает math::equals(math::abs(IsEquatorial ? lat : math::latitude_convert_ep<Units>(lat)), constants::quarter_period())
```

<a id="sym-1657325"></a>

## boost::geometry::math::is_longitude_antimeridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 174 · function

```
bool boost::geometry::math::is_longitude_antimeridian(T const & lon)
```

AST · строки 174–179

```
176 Операция — using constants = math::detail::constants_on_spheroid<T, Units>;
178 Возвращает math::equals(math::abs(lon), constants::half_period())
```

<a id="sym-1657326"></a>

## boost::geometry::math::detail::latitude_convert_if_polar::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 191 · function

```
void boost::geometry::math::detail::latitude_convert_if_polar::apply(T &)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1657327"></a>

## boost::geometry::math::detail::latitude_convert_if_polar::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 198 · function

```
void boost::geometry::math::detail::latitude_convert_if_polar::apply(T & lat)
```

AST · строки 198–201

```
200 Записывает в lat значение latitude_convert_ep<Units>(lat)
```

<a id="sym-1657328"></a>

## boost::geometry::math::detail::normalize_spheroidal_coordinates::normalize_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 211 · function

```
CoordinateType boost::geometry::math::detail::normalize_spheroidal_coordinates::normalize_up(CoordinateType const & value)
```

AST · строки 211–216

```
213 Возвращает math::mod(value + constants::half_period(), constants::period()) - constants::half_period()
```

<a id="sym-1657329"></a>

## boost::geometry::math::detail::normalize_spheroidal_coordinates::normalize_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 218 · function

```
CoordinateType boost::geometry::math::detail::normalize_spheroidal_coordinates::normalize_down(CoordinateType const & value)
```

AST · строки 218–223

```
220 Возвращает math::mod(value - constants::half_period(), constants::period()) + constants::half_period()
```

<a id="sym-1657330"></a>

## boost::geometry::math::detail::normalize_spheroidal_coordinates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 226 · function

```
void boost::geometry::math::detail::normalize_spheroidal_coordinates::apply(CoordinateType & longitude,bool exact=true)
```

AST · строки 226–250

```
229 Объявляет — CoordinateType const epsilon = std::numeric_limits<float>::epsilon();
230 Объявляет — static constexpr bool is_integer = std::numeric_limits<CoordinateType>::is_integer;
232 Если (exact || is_integer ? math::equals(math::abs(longitude), constants::half_period()) : math::abs(math::abs(longitude) - constants::half_period()) <= epsilon)
235   Записывает в longitude значение constants::half_period()
237 Иначе
237   Если (longitude > constants::half_period())
239     Записывает в longitude значение normalize_up(longitude)
240     Если (exact || is_integer ? math::equals(longitude, -constants::half_period()) : math::abs(longitude + constants::half_period()) <= epsilon)
243       Записывает в longitude значение constants::half_period()
246   Иначе
246     Если (longitude < -constants::half_period())
248       Записывает в longitude значение normalize_down(longitude)
```

<a id="sym-1657331"></a>

## boost::geometry::math::detail::normalize_spheroidal_coordinates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 252 · function

```
void boost::geometry::math::detail::normalize_spheroidal_coordinates::apply(CoordinateType & longitude,CoordinateType & latitude,bool normalize_poles=true,bool exact=true)
```

AST · строки 252–306

```
257 Вызывает latitude_convert_if_polar<Units, IsEquatorial>::apply(latitude)
259 Ветка препроцессора — #ifdef BOOST_GEOMETRY_NORMALIZE_LATITUDE
261   Если (math::larger(latitude, constants::half_period()))
263     Записывает в latitude значение normalize_up(latitude)
265   Иначе
265     Если (math::smaller(latitude, -constants::half_period()))
267       Записывает в latitude значение normalize_down(latitude)
271   Если (latitude < constants::min_latitude())
273     Записывает в latitude значение -constants::half_period() - latitude
274     Обновляет longitude операцией -= с constants::half_period()
276   Иначе
276     Если (latitude > constants::max_latitude())
278       Записывает в latitude значение constants::half_period() - latitude
279       Обновляет longitude операцией -= с constants::half_period()
284 Вызывает apply(longitude, exact)
287 Если (normalize_poles)
289   Если (math::equals(math::abs(latitude), constants::max_latitude()))
293     Записывает в longitude значение CoordinateType(0)
297 Вызывает latitude_convert_if_polar<Units, IsEquatorial>::apply(latitude)
299 Ветка препроцессора — #ifdef BOOST_GEOMETRY_NORMALIZE_LATITUDE
300   Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(constants::min_latitude(), latitude))
301   Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(latitude, constants::max_latitude()))
304 Вызывает BOOST_GEOMETRY_ASSERT(! math::larger_or_equals(constants::min_longitude(), longitude))
305 Вызывает BOOST_GEOMETRY_ASSERT(! math::larger(longitude, constants::max_longitude()))
```

<a id="sym-1657332"></a>

## boost::geometry::math::detail::normalize_angle_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 311 · function

```
void boost::geometry::math::detail::normalize_angle_loop(CoordinateType & angle)
```

AST · строки 311–320

```
313 Операция — using constants = constants_on_spheroid<CoordinateType, Units>;
314 Объявляет — CoordinateType const pi = constants::half_period();
315 Объявляет — CoordinateType const two_pi = constants::period();
316 Цикл с условием — while (angle > pi)
317   Обновляет angle операцией -= с two_pi
318 Цикл с условием — while (angle <= -pi)
319   Обновляет angle операцией += с two_pi
```

<a id="sym-1657333"></a>

## boost::geometry::math::detail::normalize_angle_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 323 · function

```
void boost::geometry::math::detail::normalize_angle_cond(CoordinateType & angle)
```

AST · строки 323–332

```
325 Операция — using constants = constants_on_spheroid<CoordinateType, Units>;
326 Объявляет — CoordinateType const pi = constants::half_period();
327 Объявляет — CoordinateType const two_pi = constants::period();
328 Если (angle > pi)
329   Обновляет angle операцией -= с two_pi
330 Иначе
330   Если (angle <= -pi)
331     Обновляет angle операцией += с two_pi
```

<a id="sym-1657334"></a>

## boost::geometry::math::normalize_spheroidal_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 348 · function

```
void boost::geometry::math::normalize_spheroidal_coordinates(CoordinateType & longitude,CoordinateType & latitude,bool exact=true)
```

AST · строки 348–356

```
352 Вызывает detail::normalize_spheroidal_coordinates < Units, CoordinateType >::apply(longitude, latitude, true, exact)
```

<a id="sym-1657335"></a>

## boost::geometry::math::normalize_spheroidal_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 359 · function

```
void boost::geometry::math::normalize_spheroidal_coordinates(CoordinateType & longitude,CoordinateType & latitude,bool exact=true)
```

AST · строки 359–367

```
363 Вызывает detail::normalize_spheroidal_coordinates < Units, CoordinateType, IsEquatorial >::apply(longitude, latitude, true, exact)
```

<a id="sym-1657336"></a>

## boost::geometry::math::normalize_longitude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 379 · function

```
void boost::geometry::math::normalize_longitude(CoordinateType & longitude,bool exact=true)
```

AST · строки 379–385

```
381 Вызывает detail::normalize_spheroidal_coordinates < Units, CoordinateType >::apply(longitude, exact)
```

<a id="sym-1657337"></a>

## boost::geometry::math::normalize_azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 396 · function

```
void boost::geometry::math::normalize_azimuth(CoordinateType & angle)
```

AST · строки 396–399

```
398 Вызывает math::normalize_longitude<Units, CoordinateType>(angle, true)
```

<a id="sym-1657338"></a>

## boost::geometry::math::normalize_unit_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 410 · function

```
void boost::geometry::math::normalize_unit_vector(ValueType & x,ValueType & y)
```

AST · строки 410–417

```
412 Объявляет — ValueType h = boost::math::hypot(x, y);
414 Вызывает BOOST_GEOMETRY_ASSERT(h > 0)
416 Обновляет x операцией /= с h
416 Обновляет y операцией /= с h
```

<a id="sym-1657339"></a>

## boost::geometry::math::longitude_distance_signed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 429 · function

```
CoordinateType boost::geometry::math::longitude_distance_signed(CoordinateType const & longitude1,CoordinateType const & longitude2)
```

AST · строки 429–435

```
432 Объявляет — CoordinateType diff = longitude2 - longitude1;
433 Вызывает math::normalize_longitude<Units, CoordinateType>(diff, true)
434 Возвращает diff
```

<a id="sym-1657340"></a>

## boost::geometry::math::longitude_distance_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 448 · function

```
CoordinateType boost::geometry::math::longitude_distance_unsigned(CoordinateType const & longitude1,CoordinateType const & longitude2)
```

AST · строки 448–460

```
451 Операция — using constants = math::detail::constants_on_spheroid<CoordinateType, Units>;
453 Объявляет — CoordinateType const c0 = 0;
454 Объявляет — CoordinateType diff = longitude_distance_signed<Units>(longitude1, longitude2);
455 Если (diff < c0)
457   Обновляет diff операцией += с constants::period()
459 Возвращает diff
```

<a id="sym-1657341"></a>

## boost::geometry::math::longitude_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 471 · function

```
CoordinateType boost::geometry::math::longitude_difference(CoordinateType const & longitude1,CoordinateType const & longitude2)
```

AST · строки 471–475

```
474 Возвращает math::abs(math::longitude_distance_signed<Units>(longitude1, longitude2))
```

<a id="sym-1657342"></a>

## boost::geometry::math::longitude_interval_distance_signed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/normalize_spheroidal_coordinates.hpp, строка 478 · function

```
CoordinateType boost::geometry::math::longitude_interval_distance_signed(CoordinateType const & longitude_a1,CoordinateType const & longitude_a2,CoordinateType const & longitude_b)
```

AST · строки 478–494

```
482 Объявляет — CoordinateType const c0 = 0;
483 Объявляет — CoordinateType dist_a12 = longitude_distance_signed<Units>(longitude_a1, longitude_a2);
484 Объявляет — CoordinateType dist_a1b = longitude_distance_signed<Units>(longitude_a1, longitude_b);
485 Если (dist_a12 < c0)
487   Записывает в dist_a12 значение -dist_a12
488   Записывает в dist_a1b значение -dist_a1b
491 Возвращает dist_a1b < c0 ? dist_a1b : dist_a1b > dist_a12 ? dist_a1b - dist_a12 : c0
```

<a id="sym-1657343"></a>

## boost::geometry::util::detail::numeric_caster::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/numeric_cast.hpp, строка 26 · function

```
Target boost::geometry::util::detail::numeric_caster::apply(Source const & source)
```

AST · строки 26–29

```
28 Возвращает boost::numeric_cast<Target>(source)
```

<a id="sym-1657344"></a>

## boost::geometry::util::numeric_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/numeric_cast.hpp, строка 38 · function

```
Target boost::geometry::util::numeric_cast(Source const & source)
```

AST · строки 38–41

```
40 Возвращает detail::numeric_caster<Target, Source>::apply(source)
```

<a id="sym-1657345"></a>

## boost::geometry::detail::precise_math::fast_two_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 43 · function

```
std::array<RealNumber,2> boost::geometry::detail::precise_math::fast_two_sum(RealNumber const a,RealNumber const b)
```

AST · строки 43–49

```
46 Объявляет — RealNumber x = a + b;
47 Объявляет — RealNumber b_virtual = x - a;
48 Возвращает {{x, b - b_virtual}}
```

<a id="sym-1657346"></a>

## boost::geometry::detail::precise_math::two_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 56 · function

```
std::array<RealNumber,2> boost::geometry::detail::precise_math::two_sum(RealNumber const a,RealNumber const b)
```

AST · строки 56–66

```
59 Объявляет — RealNumber x = a + b;
60 Объявляет — RealNumber b_virtual = x - a;
61 Объявляет — RealNumber a_virtual = x - b_virtual;
62 Объявляет — RealNumber b_roundoff = b - b_virtual;
63 Объявляет — RealNumber a_roundoff = a - a_virtual;
64 Объявляет — RealNumber y = a_roundoff + b_roundoff;
65 Возвращает {{ x, y }}
```

<a id="sym-1657347"></a>

## boost::geometry::detail::precise_math::two_diff_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 73 · function

```
RealNumber boost::geometry::detail::precise_math::two_diff_tail(RealNumber const a,RealNumber const b,RealNumber const x)
```

AST · строки 73–82

```
77 Объявляет — RealNumber b_virtual = a - x;
78 Объявляет — RealNumber a_virtual = x + b_virtual;
79 Объявляет — RealNumber b_roundoff = b_virtual - b;
80 Объявляет — RealNumber a_roundoff = a - a_virtual;
81 Возвращает a_roundoff + b_roundoff
```

<a id="sym-1657348"></a>

## boost::geometry::detail::precise_math::two_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 89 · function

```
std::array<RealNumber,2> boost::geometry::detail::precise_math::two_diff(RealNumber const a,RealNumber const b)
```

AST · строки 89–95

```
92 Объявляет — RealNumber x = a - b;
93 Объявляет — RealNumber y = two_diff_tail(a, b, x);
94 Возвращает {{ x, y }}
```

<a id="sym-1657349"></a>

## boost::geometry::detail::precise_math::two_product_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 102 · function

```
RealNumber boost::geometry::detail::precise_math::two_product_tail(RealNumber const a,RealNumber const b,RealNumber const x)
```

Возвращает результат std::fma с аргументами a, b, -x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–107

```
106 Возвращает std::fma(a, b, -x)
```

<a id="sym-1657350"></a>

## boost::geometry::detail::precise_math::two_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 114 · function

```
std::array<RealNumber,2> boost::geometry::detail::precise_math::two_product(RealNumber const a,RealNumber const b)
```

AST · строки 114–120

```
117 Объявляет — RealNumber x = a * b;
118 Объявляет — RealNumber y = two_product_tail(a, b, x);
119 Возвращает {{ x , y }}
```

<a id="sym-1657351"></a>

## boost::geometry::detail::precise_math::two_two_expansion_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 130 · function

```
std::array<RealNumber,4> boost::geometry::detail::precise_math::two_two_expansion_diff(std::array<RealNumber,2> const a,std::array<RealNumber,2> const b)
```

AST · строки 130–145

```
134 Объявляет — std::array<RealNumber, 4> h;
135 Объявляет — std::array<RealNumber, 2> Qh = two_diff(a[1], b[1]);
136 Записывает в h[0] значение Qh[1]
137 Записывает в Qh значение two_sum( a[0], Qh[0] )
138 Объявляет — RealNumber _j = Qh[0];
139 Записывает в Qh значение two_diff(Qh[1], b[0])
140 Записывает в h[1] значение Qh[1]
141 Записывает в Qh значение two_sum( _j, Qh[0] )
142 Записывает в h[2] значение Qh[1]
143 Записывает в h[3] значение Qh[0]
144 Возвращает h
```

<a id="sym-1657352"></a>

## boost::geometry::detail::precise_math::fast_expansion_sum_zeroelim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 158 · function

```
int boost::geometry::detail::precise_math::fast_expansion_sum_zeroelim(std::array<RealNumber,InSize1> const & e,std::array<RealNumber,InSize2> const & f,std::array<RealNumber,OutSize> & h,int m=InSize1,int n=InSize2)
```

AST · строки 158–229

```
165 Объявляет — std::array<RealNumber, 2> Qh;
166 Объявляет — int i_e = 0;
167 Объявляет — int i_f = 0;
168 Объявляет — int i_h = 0;
169 Если (std::abs(f[0]) > std::abs(e[0]))
171   Записывает в Qh[0] значение e[i_e++]
173 Иначе
175   Записывает в Qh[0] значение f[i_f++]
177 Записывает в i_h значение 0
178 Если ((i_e < m) && (i_f < n))
180   Если (std::abs(f[i_f]) > std::abs(e[i_e]))
182     Записывает в Qh значение fast_two_sum(e[i_e++], Qh[0])
184   Иначе
186     Записывает в Qh значение fast_two_sum(f[i_f++], Qh[0])
188   Если (Qh[1] != 0.0)
190     Записывает в h[i_h++] значение Qh[1]
192   Цикл с условием — while ((i_e < m) && (i_f < n))
194     Если (std::abs(f[i_f]) > std::abs(e[i_e]))
196       Записывает в Qh значение two_sum(Qh[0], e[i_e++])
198     Иначе
200       Записывает в Qh значение two_sum(Qh[0], f[i_f++])
202     Если (Qh[1] != 0.0)
204       Записывает в h[i_h++] значение Qh[1]
208 Цикл с условием — while (i_e < m)
210   Записывает в Qh значение two_sum(Qh[0], e[i_e++])
211   Если (Qh[1] != 0.0)
213     Записывает в h[i_h++] значение Qh[1]
216 Цикл с условием — while (i_f < n)
218   Записывает в Qh значение two_sum(Qh[0], f[i_f++])
219   Если (Qh[1] != 0.0)
221     Записывает в h[i_h++] значение Qh[1]
224 Если ((Qh[0] != 0.0) || (i_h == 0))
226   Записывает в h[i_h++] значение Qh[0]
228 Возвращает i_h
```

<a id="sym-1657353"></a>

## boost::geometry::detail::precise_math::scale_expansion_zeroelim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 239 · function

```
int boost::geometry::detail::precise_math::scale_expansion_zeroelim(std::array<RealNumber,InSize> const & e,RealNumber const b,std::array<RealNumber,2* InSize> & h,int e_non_zeros=InSize)
```

AST · строки 239–270

```
245 Объявляет — std::array<RealNumber, 2> Qh = two_product(e[0], b);
246 Объявляет — int i_h = 0;
247 Если (Qh[1] != 0)
249   Записывает в h[i_h++] значение Qh[1]
251 Цикл — for (int i_e = 1; i_e < e_non_zeros; i_e++)
253   Объявляет — std::array<RealNumber, 2> Tt = two_product(e[i_e], b);
254   Записывает в Qh значение two_sum(Qh[0], Tt[1])
255   Если (Qh[1] != 0)
257     Записывает в h[i_h++] значение Qh[1]
259   Записывает в Qh значение fast_two_sum(Tt[0], Qh[0])
260   Если (Qh[1] != 0)
262     Записывает в h[i_h++] значение Qh[1]
265 Если ((Qh[0] != 0.0) || (i_h == 0))
267   Записывает в h[i_h++] значение Qh[0]
269 Возвращает i_h
```

<a id="sym-1657354"></a>

## boost::geometry::detail::precise_math::orient2dtail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 284 · function

```
RealNumber boost::geometry::detail::precise_math::orient2dtail(vec2d<RealNumber> const & p1,vec2d<RealNumber> const & p2,vec2d<RealNumber> const & p3,std::array<RealNumber,2> & t1,std::array<RealNumber,2> & t2,std::array<RealNumber,2> & t3,std::array<RealNumber,2> & t4,std::array<RealNumber,2> & t5_01,std::array<RealNumber,2> & t6_01,RealNumber const & magnitude)
```

AST · строки 284–358

```
295 Записывает в t5_01[1] значение two_product_tail(t1[0], t2[0], t5_01[0])
296 Записывает в t6_01[1] значение two_product_tail(t3[0], t4[0], t6_01[0])
297 Объявляет — std::array<RealNumber, 4> tA_03 = two_two_expansion_diff(t5_01, t6_01);
298 Объявляет — RealNumber det = std::accumulate(tA_03.begin(), tA_03.end(), static_cast<RealNumber>(0));
299 Если (BOOST_GEOMETRY_CONDITION(Robustness == 1))
301   Возвращает det
304 Объявляет — RealNumber B_relative_bound = (1 + 3 * std::numeric_limits<RealNumber>::epsilon()) * std::numeric_limits<RealNumber>::epsilon();
307 Объявляет — RealNumber absolute_bound = B_relative_bound * magnitude;
308 Если (std::abs(det) >= absolute_bound)
310   Возвращает det
312 Записывает в t1[1] значение two_diff_tail(p1.x, p3.x, t1[0])
313 Записывает в t2[1] значение two_diff_tail(p2.y, p3.y, t2[0])
314 Записывает в t3[1] значение two_diff_tail(p1.y, p3.y, t3[0])
315 Записывает в t4[1] значение two_diff_tail(p2.x, p3.x, t4[0])
317 Если ((t1[1] == 0) && (t3[1] == 0) && (t2[1] == 0) && (t4[1] == 0))
319   Возвращает det
321 Объявляет — RealNumber sub_bound = (1.5 + 2 * std::numeric_limits<RealNumber>::epsilon()) * std::numeric_limits<RealNumber>::epsilon();
325 Объявляет — RealNumber C_relative_bound = (2.25 + 8 * std::numeric_limits<RealNumber>::epsilon()) * std::numeric_limits<RealNumber>::epsilon() * std::numeric_limits<RealNumber>::epsilon();
329 Записывает в absolute_bound значение C_relative_bound * magnitude + sub_bound * std::abs(det)
330 Обновляет det операцией += с (t1[0] * t2[1] + t2[0] * t1[1]) - (t3[0] * t4[1] + t4[0] * t3[1])
331 Если (BOOST_GEOMETRY_CONDITION(Robustness == 2) || std::abs(det) >= absolute_bound)
333   Возвращает det
335 Объявляет — std::array<RealNumber, 8> D_left;
336 Объявляет — int D_left_nz;
338 Объявляет — std::array<RealNumber, 2> t5_23 = two_product(t1[1], t2[0]);
339 Объявляет — std::array<RealNumber, 2> t6_23 = two_product(t3[1], t4[0]);
340 Объявляет — std::array<RealNumber, 4> tA_47 = two_two_expansion_diff(t5_23, t6_23);
341 Записывает в D_left_nz значение fast_expansion_sum_zeroelim(tA_03, tA_47, D_left)
343 Объявляет — std::array<RealNumber, 8> D_right;
344 Объявляет — int D_right_nz;
346 Объявляет — std::array<RealNumber, 2> t5_45 = two_product(t1[0], t2[1]);
347 Объявляет — std::array<RealNumber, 2> t6_45 = two_product(t3[0], t4[1]);
348 Объявляет — std::array<RealNumber, 4> tA_8_11 = two_two_expansion_diff(t5_45, t6_45);
349 Объявляет — std::array<RealNumber, 2> t5_67 = two_product(t1[1], t2[1]);
350 Объявляет — std::array<RealNumber, 2> t6_67 = two_product(t3[1], t4[1]);
351 Объявляет — std::array<RealNumber, 4> tA_12_15 = two_two_expansion_diff(t5_67, t6_67);
352 Записывает в D_right_nz значение fast_expansion_sum_zeroelim(tA_8_11, tA_12_15, D_right)
354 Объявляет — std::array<RealNumber, 16> D;
355 Объявляет — int D_nz = fast_expansion_sum_zeroelim(D_left, D_right, D, D_left_nz, D_right_nz);
357 Возвращает (D[D_nz - 1])
```

<a id="sym-1657355"></a>

## boost::geometry::detail::precise_math::orient2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 368 · function

```
RealNumber boost::geometry::detail::precise_math::orient2d(vec2d<RealNumber> const & p1,vec2d<RealNumber> const & p2,vec2d<RealNumber> const & p3,EpsPolicy & eps_policy)
```

AST · строки 368–411

```
373 Объявляет — std::array<RealNumber, 2> t1, t2, t3, t4;
374 Записывает в t1[0] значение p1.x - p3.x
375 Записывает в t2[0] значение p2.y - p3.y
376 Записывает в t3[0] значение p1.y - p3.y
377 Записывает в t4[0] значение p2.x - p3.x
379 Записывает в eps_policy значение EpsPolicy(t1[0], t2[0], t3[0], t4[0])
381 Объявляет — std::array<RealNumber, 2> t5_01, t6_01;
382 Записывает в t5_01[0] значение t1[0] * t2[0]
383 Записывает в t6_01[0] значение t3[0] * t4[0]
384 Объявляет — RealNumber det = t5_01[0] - t6_01[0];
386 Если (BOOST_GEOMETRY_CONDITION(Robustness == 0))
388   Возвращает det
391 Объявляет — RealNumber const magnitude = std::abs(t5_01[0]) + std::abs(t6_01[0]);
394 Объявляет — RealNumber const A_relative_bound = (1.5 + 4 * std::numeric_limits<RealNumber>::epsilon()) * std::numeric_limits<RealNumber>::epsilon();
397 Объявляет — RealNumber absolute_bound = A_relative_bound * magnitude;
398 Если ( std::abs(det) >= absolute_bound )
400   Возвращает det
403 Если ( (t5_01[0] > 0 && t6_01[0] <= 0) || (t5_01[0] < 0 && t6_01[0] >= 0) )
407   Возвращает det
409 Возвращает orient2dtail<RealNumber, Robustness>(p1, p2, p3, t1, t2, t3, t4, t5_01, t6_01, magnitude)
```

<a id="sym-1657356"></a>

## boost::geometry::detail::precise_math::incircle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/precise_math.hpp, строка 427 · function

```
RealNumber boost::geometry::detail::precise_math::incircle(std::array<RealNumber,2> const & p1,std::array<RealNumber,2> const & p2,std::array<RealNumber,2> const & p3,std::array<RealNumber,2> const & p4)
```

AST · строки 427–633

```
432 Объявляет — RealNumber A_11 = p1[0] - p4[0];
433 Объявляет — RealNumber A_21 = p2[0] - p4[0];
434 Объявляет — RealNumber A_31 = p3[0] - p4[0];
435 Объявляет — RealNumber A_12 = p1[1] - p4[1];
436 Объявляет — RealNumber A_22 = p2[1] - p4[1];
437 Объявляет — RealNumber A_32 = p3[1] - p4[1];
439 Объявляет — std::array<RealNumber, 2> A_21_x_A_32, A_31_x_A_22, A_31_x_A_12, A_11_x_A_32, A_11_x_A_22, A_21_x_A_12;
445 Записывает в A_21_x_A_32[0] значение A_21 * A_32
446 Записывает в A_31_x_A_22[0] значение A_31 * A_22
447 Объявляет — RealNumber A_13 = A_11 * A_11 + A_12 * A_12;
449 Записывает в A_31_x_A_12[0] значение A_31 * A_12
450 Записывает в A_11_x_A_32[0] значение A_11 * A_32
451 Объявляет — RealNumber A_23 = A_21 * A_21 + A_22 * A_22;
453 Записывает в A_11_x_A_22[0] значение A_11 * A_22
454 Записывает в A_21_x_A_12[0] значение A_21 * A_12
455 Объявляет — RealNumber A_33 = A_31 * A_31 + A_32 * A_32;
457 Объявляет — RealNumber det = A_13 * (A_21_x_A_32[0] - A_31_x_A_22[0]) + A_23 * (A_31_x_A_12[0] - A_11_x_A_32[0]) + A_33 * (A_11_x_A_22[0] - A_21_x_A_12[0]);
460 Если (BOOST_GEOMETRY_CONDITION(Robustness == 0))
462   Возвращает det
465 Объявляет — RealNumber magnitude = (std::abs(A_21_x_A_32[0]) + std::abs(A_31_x_A_22[0])) * A_13 + (std::abs(A_31_x_A_12[0]) + std::abs(A_11_x_A_32[0])) * A_23 + (std::abs(A_11_x_A_22[0]) + std::abs(A_21_x_A_12[0])) * A_33;
469 Объявляет — RealNumber A_relative_bound = (5 + 24 * std::numeric_limits<RealNumber>::epsilon()) * std::numeric_limits<RealNumber>::epsilon();
472 Объявляет — RealNumber absolute_bound = A_relative_bound * magnitude;
473 Если (std::abs(det) > absolute_bound)
475   Возвращает det
478 Записывает в A_21_x_A_32[1] значение two_product_tail(A_21, A_32, A_21_x_A_32[0])
480 Записывает в A_31_x_A_22[1] значение two_product_tail(A_31, A_22, A_31_x_A_22[0])
482 Объявляет — std::array<RealNumber, 4> C_13 = two_two_expansion_diff(A_21_x_A_32, A_31_x_A_22);
483 Объявляет — std::array<RealNumber, 8> C_13_x_A11;
485 Объявляет — int C_13_x_A11_nz = scale_expansion_zeroelim(C_13, A_11, C_13_x_A11);
486 Объявляет — std::array<RealNumber, 16> C_13_x_A11_sq;
488 Объявляет — int C_13_x_A11_sq_nz = scale_expansion_zeroelim(C_13_x_A11, A_11, C_13_x_A11_sq, C_13_x_A11_nz);
493 Объявляет — std::array<RealNumber, 8> C_13_x_A12;
495 Объявляет — int C_13_x_A12_nz = scale_expansion_zeroelim(C_13, A_12, C_13_x_A12);
497 Объявляет — std::array<RealNumber, 16> C_13_x_A12_sq;
499 Объявляет — int C_13_x_A12_sq_nz = scale_expansion_zeroelim(C_13_x_A12, A_12, C_13_x_A12_sq, C_13_x_A12_nz);
503 Объявляет — std::array<RealNumber, 32> A_13_x_C13;
506 Объявляет — int A_13_x_C13_nz = fast_expansion_sum_zeroelim(C_13_x_A11_sq, C_13_x_A12_sq, A_13_x_C13, C_13_x_A11_sq_nz, C_13_x_A12_sq_nz);
513 Записывает в A_31_x_A_12[1] значение two_product_tail(A_31, A_12, A_31_x_A_12[0])
515 Записывает в A_11_x_A_32[1] значение two_product_tail(A_11, A_32, A_11_x_A_32[0])
517 Объявляет — std::array<RealNumber, 4> C_23 = two_two_expansion_diff(A_31_x_A_12, A_11_x_A_32);
519 Объявляет — std::array<RealNumber, 8> C_23_x_A_21;
521 Объявляет — int C_23_x_A_21_nz = scale_expansion_zeroelim(C_23, A_21, C_23_x_A_21);
522 Объявляет — std::array<RealNumber, 16> C_23_x_A_21_sq;
524 Объявляет — int C_23_x_A_21_sq_nz = scale_expansion_zeroelim(C_23_x_A_21, A_21, C_23_x_A_21_sq, C_23_x_A_21_nz);
527 Объявляет — std::array<RealNumber, 8> C_23_x_A_22;
529 Объявляет — int C_23_x_A_22_nz = scale_expansion_zeroelim(C_23, A_22, C_23_x_A_22);
530 Объявляет — std::array<RealNumber, 16> C_23_x_A_22_sq;
532 Объявляет — int C_23_x_A_22_sq_nz = scale_expansion_zeroelim(C_23_x_A_22, A_22, C_23_x_A_22_sq, C_23_x_A_22_nz);
535 Объявляет — std::array<RealNumber, 32> A_23_x_C_23;
538 Объявляет — int A_23_x_C_23_nz = fast_expansion_sum_zeroelim(C_23_x_A_21_sq, C_23_x_A_22_sq, A_23_x_C_23, C_23_x_A_21_sq_nz, C_23_x_A_22_sq_nz);
545 Записывает в A_11_x_A_22[1] значение two_product_tail(A_11, A_22, A_11_x_A_22[0])
547 Записывает в A_21_x_A_12[1] значение two_product_tail(A_21, A_12, A_21_x_A_12[0])
549 Объявляет — std::array<RealNumber, 4> C_33 = two_two_expansion_diff(A_11_x_A_22, A_21_x_A_12);
551 Объявляет — std::array<RealNumber, 8> C_33_x_A31;
553 Объявляет — int C_33_x_A31_nz = scale_expansion_zeroelim(C_33, A_31, C_33_x_A31);
554 Объявляет — std::array<RealNumber, 16> C_33_x_A31_sq;
556 Объявляет — int C_33_x_A31_sq_nz = scale_expansion_zeroelim(C_33_x_A31, A_31, C_33_x_A31_sq, C_33_x_A31_nz);
559 Объявляет — std::array<RealNumber, 8> C_33_x_A_32;
561 Объявляет — int C_33_x_A_32_nz = scale_expansion_zeroelim(C_33, A_32, C_33_x_A_32);
562 Объявляет — std::array<RealNumber, 16> C_33_x_A_32_sq;
564 Объявляет — int C_33_x_A_32_sq_nz = scale_expansion_zeroelim(C_33_x_A_32, A_32, C_33_x_A_32_sq, C_33_x_A_32_nz);
568 Объявляет — std::array<RealNumber, 32> A_33_x_C_33;
569 Объявляет — int A_33_x_C_33_nz = fast_expansion_sum_zeroelim(C_33_x_A31_sq, C_33_x_A_32_sq, A_33_x_C_33, C_33_x_A31_sq_nz, C_33_x_A_32_sq_nz);
574 Объявляет — std::array<RealNumber, 64> A_13_x_C13_p_A_13_x_C13;
575 Объявляет — int A_13_x_C13_p_A_13_x_C13_nz = fast_expansion_sum_zeroelim( A_13_x_C13, A_23_x_C_23, A_13_x_C13_p_A_13_x_C13, A_13_x_C13_nz, A_23_x_C_23_nz);
580 Объявляет — std::array<RealNumber, 96> det_expansion;
581 Объявляет — int det_expansion_nz = fast_expansion_sum_zeroelim( A_13_x_C13_p_A_13_x_C13, A_33_x_C_33, det_expansion, A_13_x_C13_p_A_13_x_C13_nz, A_33_x_C_33_nz);
588 Записывает в det значение std::accumulate(det_expansion.begin(), det_expansion.begin() + det_expansion_nz, static_cast<RealNumber>(0))
591 Если (BOOST_GEOMETRY_CONDITION(Robustness == 1))
593   Возвращает det
595 Объявляет — RealNumber B_relative_bound = (2 + 12 * std::numeric_limits<RealNumber>::epsilon()) * std::numeric_limits<RealNumber>::epsilon();
598 Записывает в absolute_bound значение B_relative_bound * magnitude
599 Если (std::abs(det) >= absolute_bound)
601   Возвращает det
603 Объявляет — RealNumber A_11tail = two_diff_tail(p1[0], p4[0], A_11);
604 Объявляет — RealNumber A_12tail = two_diff_tail(p1[1], p4[1], A_12);
605 Объявляет — RealNumber A_21tail = two_diff_tail(p2[0], p4[0], A_21);
606 Объявляет — RealNumber A_22tail = two_diff_tail(p2[1], p4[1], A_22);
607 Объявляет — RealNumber A_31tail = two_diff_tail(p3[0], p4[0], A_31);
608 Объявляет — RealNumber A_32tail = two_diff_tail(p3[1], p4[1], A_32);
609 Если ((A_11tail == 0) && (A_21tail == 0) && (A_31tail == 0) && (A_12tail == 0) && (A_22tail == 0) && (A_32tail == 0))
612   Возвращает det
620 Обновляет det операцией += с ((A_11 * A_11 + A_12 * A_12) * ((A_21 * A_32tail + A_32 * A_21tail) - (A_22 * A_31tail + A_31 * A_22tail)) + 2 * (A_11 * A_11tail + A_12 * A_12tail) * (A_21 * A_32 - A_22 * A_31)) + ((A_21 * A_21 + A_22 * A_22) * ((A_31 * A_12tail + A_12 * A_31tail) - (A_32 * A_11tail + A_11 * A_32tail)) + 2 * (A_21 * A_21tail + A_22 * A_22tail) * (A_31 * A_12 - A_32 * A_11)) + ((A_31 * A_31 + A_32 * A_32) * ((A_11 * A_22tail + A_22 * A_11tail) - (A_12 * A_21tail + A_21 * A_12tail)) + 2 * (A_31 * A_31tail + A_32 * A_32tail) * (A_11 * A_22 - A_12 * A_21))
631 Возвращает det
```

<a id="sym-1657357"></a>

## boost::geometry::range::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 92 · function

```
boost::range_iterator<RandomAccessRange>::type boost::geometry::range::pos(RandomAccessRange && rng,typename boost::range_size<RandomAccessRange>::type i)
```

AST · строки 92–99

```
95 Вызывает BOOST_RANGE_CONCEPT_ASSERT((boost::RandomAccessRangeConcept<RandomAccessRange>))
96 Вызывает BOOST_GEOMETRY_ASSERT(i <= boost::size(rng))
97 Возвращает boost::begin(rng) + static_cast<typename boost::range_difference<RandomAccessRange>::type>(i)
```

<a id="sym-1657358"></a>

## boost::geometry::range::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 107 · function

```
boost::range_reference<RandomAccessRange>::type boost::geometry::range::at(RandomAccessRange && rng,typename boost::range_size<RandomAccessRange>::type i)
```

AST · строки 107–111

```
110 Возвращает *pos(rng, i)
```

<a id="sym-1657359"></a>

## boost::geometry::range::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 119 · function

```
boost::range_reference<Range>::type boost::geometry::range::front(Range && rng)
```

AST · строки 119–123

```
121 Вызывает BOOST_GEOMETRY_ASSERT(!boost::empty(rng))
122 Возвращает *boost::begin(rng)
```

<a id="sym-1657360"></a>

## boost::geometry::range::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 131 · function

```
boost::range_reference<BidirectionalRange>::type boost::geometry::range::back(BidirectionalRange && rng)
```

AST · строки 131–137

```
133 Вызывает BOOST_RANGE_CONCEPT_ASSERT((boost::BidirectionalRangeConcept<BidirectionalRange>))
134 Вызывает BOOST_GEOMETRY_ASSERT(!boost::empty(rng))
135 Объявляет — auto it = boost::end(rng);
136 Возвращает *(--it)
```

<a id="sym-1657361"></a>

## boost::geometry::range::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 150 · function

```
void boost::geometry::range::clear(Range && rng)
```

AST · строки 150–156

```
152 Вызывает geometry::traits::clear < std::remove_reference_t<Range> >::apply(rng)
```

<a id="sym-1657362"></a>

## boost::geometry::range::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 168 · function

```
void boost::geometry::range::push_back(Range && rng,typename boost::range_value<Range>::type const & value)
```

AST · строки 168–175

```
171 Вызывает geometry::traits::push_back < std::remove_reference_t<Range> >::apply(rng, value)
```

<a id="sym-1657363"></a>

## boost::geometry::range::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 187 · function

```
void boost::geometry::range::push_back(Range && rng,typename boost::range_value<Range>::type && value)
```

AST · строки 187–194

```
190 Вызывает geometry::traits::push_back < std::remove_reference_t<Range> >::apply(rng, std::move(value))
```

<a id="sym-1657364"></a>

## boost::geometry::range::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 207 · function

```
void boost::geometry::range::emplace_back(Range && rng,Args &&...args)
```

AST · строки 207–213

```
209 Вызывает geometry::traits::emplace_back < std::remove_reference_t<Range> >::apply(rng, std::forward<Args>(args)...)
```

<a id="sym-1657365"></a>

## boost::geometry::range::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 225 · function

```
void boost::geometry::range::resize(Range && rng,typename boost::range_size<Range>::type new_size)
```

AST · строки 225–232

```
228 Вызывает geometry::traits::resize < std::remove_reference_t<Range> >::apply(rng, new_size)
```

<a id="sym-1657366"></a>

## boost::geometry::range::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 244 · function

```
void boost::geometry::range::pop_back(Range && rng)
```

AST · строки 244–248

```
246 Вызывает BOOST_GEOMETRY_ASSERT(!boost::empty(rng))
247 Вызывает range::resize(rng, boost::size(rng) - 1)
```

<a id="sym-1657367"></a>

## boost::geometry::range::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 261 · function

```
boost::range_iterator<Range>::type boost::geometry::range::erase(Range && rng,typename boost::range_iterator<Range>::type it)
```

AST · строки 261–284

```
264 Вызывает BOOST_GEOMETRY_ASSERT(!boost::empty(rng))
265 Вызывает BOOST_GEOMETRY_ASSERT(it != boost::end(rng))
267 Объявляет — typename boost::range_difference<Range>::type const d = std::distance(boost::begin(rng), it);
270 Объявляет — typename boost::range_iterator<Range>::type next = it;
272 Операция — ++next
274 Вызывает std::move(next, boost::end(rng), it)
275 Вызывает range::resize(rng, boost::size(rng) - 1)
283 Возвращает boost::begin(rng) + d
```

<a id="sym-1657368"></a>

## boost::geometry::range::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 297 · function

```
boost::range_iterator<Range>::type boost::geometry::range::erase(Range && rng,typename boost::range_iterator<std::remove_reference_t<Range> const>::type cit)
```

AST · строки 297–307

```
300 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( boost::RandomAccessRangeConcept<Range> ))
302 Объявляет — typename boost::range_iterator<Range>::type it = boost::begin(rng) + std::distance(boost::const_begin(rng), cit);
306 Возвращает range::erase(rng, it)
```

<a id="sym-1657369"></a>

## boost::geometry::range::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 320 · function

```
boost::range_iterator<Range>::type boost::geometry::range::erase(Range && rng,typename boost::range_iterator<Range>::type first,typename boost::range_iterator<Range>::type last)
```

AST · строки 320–349

```
324 Объявляет — typename boost::range_difference<Range>::type const diff = std::distance(first, last);
326 Вызывает BOOST_GEOMETRY_ASSERT(diff >= 0)
328 Объявляет — std::size_t const count = static_cast<std::size_t>(diff);
329 Вызывает BOOST_GEOMETRY_ASSERT(count <= boost::size(rng))
331 Если ( count > 0 )
333   Объявляет — typename boost::range_difference<Range>::type const d = std::distance(boost::begin(rng), first);
336   Вызывает std::move(last, boost::end(rng), first)
337   Вызывает range::resize(rng, boost::size(rng) - count)
345   Возвращает boost::begin(rng) + d
348 Возвращает first
```

<a id="sym-1657370"></a>

## boost::geometry::range::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 362 · function

```
boost::range_iterator<Range>::type boost::geometry::range::erase(Range && rng,typename boost::range_iterator<std::remove_reference_t<Range> const>::type cfirst,typename boost::range_iterator<std::remove_reference_t<Range> const>::type clast)
```

AST · строки 362–376

```
366 Вызывает BOOST_RANGE_CONCEPT_ASSERT(( boost::RandomAccessRangeConcept<Range> ))
368 Объявляет — typename boost::range_iterator<Range>::type first = boost::begin(rng) + std::distance(boost::const_begin(rng), cfirst);
371 Объявляет — typename boost::range_iterator<Range>::type last = boost::begin(rng) + std::distance(boost::const_begin(rng), clast);
375 Возвращает range::erase(rng, first, last)
```

<a id="sym-1657371"></a>

## boost::geometry::range::back_insert_iterator::back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 392 · function

```
boost::geometry::range::back_insert_iterator::back_insert_iterator(Container & c)
```

AST · строки 392–394

```
393 Инициализирует — : container(boost::addressof(c))
394 Пустое тело функции.
```

<a id="sym-1657372"></a>

## boost::geometry::range::back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 396 · function

```
back_insert_iterator & boost::geometry::range::back_insert_iterator::operator =(typename Container::value_type const & value)
```

Границы Ctags · строки 396–400

```
398 Вызывает range::push_back(*container, value)
399 Возвращает *this
```

<a id="sym-1657373"></a>

## boost::geometry::range::back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 402 · function

```
back_insert_iterator & boost::geometry::range::back_insert_iterator::operator =(typename Container::value_type && value)
```

Границы Ctags · строки 402–406

```
404 Вызывает range::push_back(*container, std::move(value))
405 Возвращает *this
```

<a id="sym-1657374"></a>

## boost::geometry::range::back_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 408 · function

```
back_insert_iterator & boost::geometry::range::back_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 408–411

```
410 Возвращает *this
```

<a id="sym-1657375"></a>

## boost::geometry::range::back_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 413 · function

```
back_insert_iterator & boost::geometry::range::back_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 413–416

```
415 Возвращает *this
```

<a id="sym-1657376"></a>

## boost::geometry::range::back_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 418 · function

```
back_insert_iterator boost::geometry::range::back_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 418–421

```
420 Возвращает *this
```

<a id="sym-1657377"></a>

## boost::geometry::range::back_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/range.hpp, строка 428 · function

```
back_insert_iterator<Range> boost::geometry::range::back_inserter(Range & rng)
```

AST · строки 428–431

```
430 Возвращает back_insert_iterator<Range>(rng)
```

<a id="sym-1657378"></a>

## boost::geometry::detail::coordinate_cast::split_parts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/rational.hpp, строка 39 · function

```
void boost::geometry::detail::coordinate_cast::split_parts(std::string const & source,std::string::size_type p,T & before,T & after,bool & negate,std::string::size_type & len)
```

AST · строки 39–55

```
42 Объявляет — std::string before_part = source.substr(0, p);
43 Объявляет — std::string const after_part = source.substr(p + 1);
45 Записывает в negate значение false
47 Если (before_part.size() > 0 && before_part[0] == '-')
49   Записывает в negate значение true
50   Вызывает before_part.erase(0, 1)
52 Записывает в before значение atol(before_part.c_str())
53 Записывает в after значение atol(after_part.c_str())
54 Записывает в len значение after_part.length()
```

<a id="sym-1657379"></a>

## boost::geometry::detail::coordinate_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/rational.hpp, строка 58 · function

```
rational<T> boost::geometry::detail::coordinate_cast::apply(std::string const & source)
```

AST · строки 58–95

```
60 Объявляет — T before, after;
61 Объявляет — bool negate;
62 Объявляет — std::string::size_type len;
66 Объявляет — std::string::size_type p = source.find('.');
67 Если (p == std::string::npos)
69   Записывает в p значение source.find('/')
70   Если (p == std::string::npos)
72     Возвращает rational<T>(atol(source.c_str()))
74   Вызывает split_parts(source, p, before, after, negate, len)
76   Возвращает negate ? -rational<T>(before, after) : rational<T>(before, after)
83 Вызывает split_parts(source, p, before, after, negate, len)
85 Объявляет — T den = 1;
86 Цикл — for (std::string::size_type i = 0; i < len; i++)
88   Обновляет den операцией *= с 10
91 Возвращает negate ? -rational<T>(before) - rational<T>(after, den) : rational<T>(before) + rational<T>(after, den)
```

<a id="sym-1657380"></a>

## boost::geometry::util::detail::numeric_caster::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/rational.hpp, строка 128 · function

```
Target boost::geometry::util::detail::numeric_caster::apply(rational<T> const & source)
```

AST · строки 128–131

```
130 Возвращает boost::rational_cast<Target>(source)
```

<a id="sym-1657381"></a>

## boost::geometry::util::bounds::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/rational.hpp, строка 143 · function

```
rational<T> boost::geometry::util::bounds::lowest()
```

AST · строки 143–146

```
145 Возвращает rational<T>(bounds<T>::lowest(), 1)
```

<a id="sym-1657382"></a>

## boost::geometry::util::bounds::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/rational.hpp, строка 147 · function

```
rational<T> boost::geometry::util::bounds::highest()
```

AST · строки 147–150

```
149 Возвращает rational<T>(bounds<T>::highest(), 1)
```

<a id="sym-1657383"></a>

## boost::geometry::series_expansion::evaluate_A1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 65 · function

```
CT boost::geometry::series_expansion::evaluate_A1(CT const & eps)
```

AST · строки 65–88

```
67 Объявляет — CT const eps2 = math::sqr(eps);
68 Объявляет — CT t;
69 Выбор ветви — switch (SeriesOrder/2)
71   Ветка 0
72     Записывает в t значение CT(0)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка 1
75     Записывает в t значение eps2/CT(4)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка 2
78     Записывает в t значение eps2*(eps2+CT(16))/CT(64)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка 3
81     Записывает в t значение eps2*(eps2*(eps2+CT(4))+CT(64))/CT(256)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка default
84     Записывает в t значение eps2*(eps2*(eps2*(CT(25)*eps2+CT(64))+CT(256))+CT(4096))/CT(16384)
85     Выходит из ближайшего цикла или switch — break;
87 Возвращает (t + eps) / (CT(1) - eps)
```

<a id="sym-1657384"></a>

## boost::geometry::series_expansion::evaluate_A2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 111 · function

```
CT boost::geometry::series_expansion::evaluate_A2(CT const & eps)
```

AST · строки 111–134

```
113 Объявляет — CT const eps2 = math::sqr(eps);
114 Объявляет — CT t;
115 Выбор ветви — switch (SeriesOrder/2)
117   Ветка 0
118     Записывает в t значение CT(0)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка 1
121     Записывает в t значение -CT(3)*eps2/CT(4)
122     Выходит из ближайшего цикла или switch — break;
123   Ветка 2
124     Записывает в t значение (-CT(7)*eps2-CT(48))*eps2/CT(64)
125     Выходит из ближайшего цикла или switch — break;
126   Ветка 3
127     Записывает в t значение eps2*((-CT(11)*eps2-CT(28))*eps2-CT(192))/CT(256)
128     Выходит из ближайшего цикла или switch — break;
129   Ветка default
130     Записывает в t значение eps2*(eps2*((-CT(375)*eps2-CT(704))*eps2-CT(1792))-CT(12288))/CT(16384)
131     Выходит из ближайшего цикла или switch — break;
133 Возвращает (t - eps) / (CT(1) + eps)
```

<a id="sym-1657385"></a>

## boost::geometry::series_expansion::evaluate_coeffs_A3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 157 · function

```
void boost::geometry::series_expansion::evaluate_coeffs_A3(Coeffs & c,CT const & n)
```

AST · строки 157–216

```
159 Выбор ветви — switch (int(Coeffs::static_size))
161   Ветка 0
162     Выходит из ближайшего цикла или switch — break;
163   Ветка 1
164     Записывает в c[0] значение CT(1)
165     Выходит из ближайшего цикла или switch — break;
166   Ветка 2
167     Записывает в c[0] значение CT(1)
168     Записывает в c[1] значение -CT(1)/CT(2)
169     Выходит из ближайшего цикла или switch — break;
170   Ветка 3
171     Записывает в c[0] значение CT(1)
172     Записывает в c[1] значение (n-CT(1))/CT(2)
173     Записывает в c[2] значение -CT(1)/CT(4)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка 4
176     Записывает в c[0] значение CT(1)
177     Записывает в c[1] значение (n-CT(1))/CT(2)
178     Записывает в c[2] значение (-n-CT(2))/CT(8)
179     Записывает в c[3] значение -CT(1)/CT(16)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка 5
182     Записывает в c[0] значение CT(1)
183     Записывает в c[1] значение (n-CT(1))/CT(2)
184     Записывает в c[2] значение (n*(CT(3)*n-CT(1))-CT(2))/CT(8)
185     Записывает в c[3] значение (-CT(3)*n-CT(1))/CT(16)
186     Записывает в c[4] значение -CT(3)/CT(64)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка 6
189     Записывает в c[0] значение CT(1)
190     Записывает в c[1] значение (n-CT(1))/CT(2)
191     Записывает в c[2] значение (n*(CT(3)*n-CT(1))-CT(2))/CT(8)
192     Записывает в c[3] значение ((-n-CT(3))*n-CT(1))/CT(16)
193     Записывает в c[4] значение (-CT(2)*n-CT(3))/CT(64)
194     Записывает в c[5] значение -CT(3)/CT(128)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка 7
197     Записывает в c[0] значение CT(1)
198     Записывает в c[1] значение (n-CT(1))/CT(2)
199     Записывает в c[2] значение (n*(CT(3)*n-CT(1))-CT(2))/CT(8)
200     Записывает в c[3] значение (n*(n*(CT(5)*n-CT(1))-CT(3))-CT(1))/CT(16)
201     Записывает в c[4] значение ((-CT(10)*n-CT(2))*n-CT(3))/CT(64)
202     Записывает в c[5] значение (-CT(5)*n-CT(3))/CT(128)
203     Записывает в c[6] значение -CT(5)/CT(256)
204     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Записывает в c[0] значение CT(1)
207     Записывает в c[1] значение (n-CT(1))/CT(2)
208     Записывает в c[2] значение (n*(CT(3)*n-CT(1))-CT(2))/CT(8)
209     Записывает в c[3] значение (n*(n*(CT(5)*n-CT(1))-CT(3))-CT(1))/CT(16)
210     Записывает в c[4] значение (n*((-CT(5)*n-CT(20))*n-CT(4))-CT(6))/CT(128)
211     Записывает в c[5] значение ((-CT(5)*n-CT(10))*n-CT(6))/CT(256)
212     Записывает в c[6] значение (-CT(15)*n-CT(20))/CT(1024)
213     Записывает в c[7] значение -CT(25)/CT(2048)
214     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1657386"></a>

## boost::geometry::series_expansion::evaluate_coeffs_C1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 227 · function

```
void boost::geometry::series_expansion::evaluate_coeffs_C1(Coeffs & c,CT const & eps)
```

AST · строки 227–316

```
229 Объявляет — CT const eps2 = math::sqr(eps);
230 Объявляет — CT d = eps;
231 Выбор ветви — switch (int(Coeffs::static_size) - 1)
233   Ветка 0
234     Выходит из ближайшего цикла или switch — break;
235   Ветка 1
236     Записывает в c[1] значение -d/CT(2)
237     Выходит из ближайшего цикла или switch — break;
238   Ветка 2
239     Записывает в c[1] значение -d/CT(2)
240     Обновляет d операцией *= с eps
241     Записывает в c[2] значение -d/CT(16)
242     Выходит из ближайшего цикла или switch — break;
243   Ветка 3
244     Записывает в c[1] значение d*(CT(3)*eps2-CT(8))/CT(16)
245     Обновляет d операцией *= с eps
246     Записывает в c[2] значение -d/CT(16)
247     Обновляет d операцией *= с eps
248     Записывает в c[3] значение -d/CT(48)
249     Выходит из ближайшего цикла или switch — break;
250   Ветка 4
251     Записывает в c[1] значение d*(CT(3)*eps2-CT(8))/CT(16)
252     Обновляет d операцией *= с eps
253     Записывает в c[2] значение d*(eps2-CT(2))/CT(32)
254     Обновляет d операцией *= с eps
255     Записывает в c[3] значение -d/CT(48)
256     Обновляет d операцией *= с eps
257     Записывает в c[4] значение -CT(5)*d/CT(512)
258     Выходит из ближайшего цикла или switch — break;
259   Ветка 5
260     Записывает в c[1] значение d*((CT(6)-eps2)*eps2-CT(16))/CT(32)
261     Обновляет d операцией *= с eps
262     Записывает в c[2] значение d*(eps2-CT(2))/CT(32)
263     Обновляет d операцией *= с eps
264     Записывает в c[3] значение d*(CT(9)*eps2-CT(16))/CT(768)
265     Обновляет d операцией *= с eps
266     Записывает в c[4] значение -CT(5)*d/CT(512)
267     Обновляет d операцией *= с eps
268     Записывает в c[5] значение -CT(7)*d/CT(1280)
269     Выходит из ближайшего цикла или switch — break;
270   Ветка 6
271     Записывает в c[1] значение d*((CT(6)-eps2)*eps2-CT(16))/CT(32)
272     Обновляет d операцией *= с eps
273     Записывает в c[2] значение d*((CT(64)-CT(9)*eps2)*eps2-CT(128))/CT(2048)
274     Обновляет d операцией *= с eps
275     Записывает в c[3] значение d*(CT(9)*eps2-CT(16))/CT(768)
276     Обновляет d операцией *= с eps
277     Записывает в c[4] значение d*(CT(3)*eps2-CT(5))/CT(512)
278     Обновляет d операцией *= с eps
279     Записывает в c[5] значение -CT(7)*d/CT(1280)
280     Обновляет d операцией *= с eps
281     Записывает в c[6] значение -CT(7)*d/CT(2048)
282     Выходит из ближайшего цикла или switch — break;
283   Ветка 7
284     Записывает в c[1] значение d*(eps2*(eps2*(CT(19)*eps2-CT(64))+CT(384))-CT(1024))/CT(2048)
285     Обновляет d операцией *= с eps
286     Записывает в c[2] значение d*((CT(64)-CT(9)*eps2)*eps2-CT(128))/CT(2048)
287     Обновляет d операцией *= с eps
288     Записывает в c[3] значение d*((CT(72)-CT(9)*eps2)*eps2-CT(128))/CT(6144)
289     Обновляет d операцией *= с eps
290     Записывает в c[4] значение d*(CT(3)*eps2-CT(5))/CT(512)
291     Обновляет d операцией *= с eps
292     Записывает в c[5] значение d*(CT(35)*eps2-CT(56))/CT(10240)
293     Обновляет d операцией *= с eps
294     Записывает в c[6] значение -CT(7)*d/CT(2048)
295     Обновляет d операцией *= с eps
296     Записывает в c[7] значение -CT(33)*d/CT(14336)
297     Выходит из ближайшего цикла или switch — break;
298   Ветка default
299     Записывает в c[1] значение d*(eps2*(eps2*(CT(19)*eps2-CT(64))+CT(384))-CT(1024))/CT(2048)
300     Обновляет d операцией *= с eps
301     Записывает в c[2] значение d*(eps2*(eps2*(CT(7)*eps2-CT(18))+CT(128))-CT(256))/CT(4096)
302     Обновляет d операцией *= с eps
303     Записывает в c[3] значение d*((CT(72)-CT(9)*eps2)*eps2-CT(128))/CT(6144)
304     Обновляет d операцией *= с eps
305     Записывает в c[4] значение d*((CT(96)-CT(11)*eps2)*eps2-CT(160))/CT(16384)
306     Обновляет d операцией *= с eps
307     Записывает в c[5] значение d*(CT(35)*eps2-CT(56))/CT(10240)
308     Обновляет d операцией *= с eps
309     Записывает в c[6] значение d*(CT(9)*eps2-CT(14))/CT(4096)
310     Обновляет d операцией *= с eps
311     Записывает в c[7] значение -CT(33)*d/CT(14336)
312     Обновляет d операцией *= с eps
313     Записывает в c[8] значение -CT(429)*d/CT(262144)
314     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1657387"></a>

## boost::geometry::series_expansion::evaluate_coeffs_C1p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 327 · function

```
void boost::geometry::series_expansion::evaluate_coeffs_C1p(Coeffs & c,CT const & eps)
```

AST · строки 327–416

```
329 Объявляет — CT const eps2 = math::sqr(eps);
330 Объявляет — CT d = eps;
331 Выбор ветви — switch (int(Coeffs::static_size) - 1)
333   Ветка 0
334     Выходит из ближайшего цикла или switch — break;
335   Ветка 1
336     Записывает в c[1] значение d/CT(2)
337     Выходит из ближайшего цикла или switch — break;
338   Ветка 2
339     Записывает в c[1] значение d/CT(2)
340     Обновляет d операцией *= с eps
341     Записывает в c[2] значение CT(5)*d/CT(16)
342     Выходит из ближайшего цикла или switch — break;
343   Ветка 3
344     Записывает в c[1] значение d*(CT(16)-CT(9)*eps2)/CT(32)
345     Обновляет d операцией *= с eps
346     Записывает в c[2] значение CT(5)*d/CT(16)
347     Обновляет d операцией *= с eps
348     Записывает в c[3] значение CT(29)*d/CT(96)
349     Выходит из ближайшего цикла или switch — break;
350   Ветка 4
351     Записывает в c[1] значение d*(CT(16)-CT(9)*eps2)/CT(32)
352     Обновляет d операцией *= с eps
353     Записывает в c[2] значение d*(CT(30)-CT(37)*eps2)/CT(96)
354     Обновляет d операцией *= с eps
355     Записывает в c[3] значение CT(29)*d/CT(96)
356     Обновляет d операцией *= с eps
357     Записывает в c[4] значение CT(539)*d/CT(1536)
358     Выходит из ближайшего цикла или switch — break;
359   Ветка 5
360     Записывает в c[1] значение d*(eps2*(CT(205)*eps2-CT(432))+CT(768))/CT(1536)
361     Обновляет d операцией *= с eps
362     Записывает в c[2] значение d*(CT(30)-CT(37)*eps2)/CT(96)
363     Обновляет d операцией *= с eps
364     Записывает в c[3] значение d*(CT(116)-CT(225)*eps2)/CT(384)
365     Обновляет d операцией *= с eps
366     Записывает в c[4] значение CT(539)*d/CT(1536)
367     Обновляет d операцией *= с eps
368     Записывает в c[5] значение CT(3467)*d/CT(7680)
369     Выходит из ближайшего цикла или switch — break;
370   Ветка 6
371     Записывает в c[1] значение d*(eps2*(CT(205)*eps2-CT(432))+CT(768))/CT(1536)
372     Обновляет d операцией *= с eps
373     Записывает в c[2] значение d*(eps2*(CT(4005)*eps2-CT(4736))+CT(3840))/CT(12288)
374     Обновляет d операцией *= с eps
375     Записывает в c[3] значение d*(CT(116)-CT(225)*eps2)/CT(384)
376     Обновляет d операцией *= с eps
377     Записывает в c[4] значение d*(CT(2695)-CT(7173)*eps2)/CT(7680)
378     Обновляет d операцией *= с eps
379     Записывает в c[5] значение CT(3467)*d/CT(7680)
380     Обновляет d операцией *= с eps
381     Записывает в c[6] значение CT(38081)*d/CT(61440)
382     Выходит из ближайшего цикла или switch — break;
383   Ветка 7
384     Записывает в c[1] значение d*(eps2*((CT(9840)-CT(4879)*eps2)*eps2-CT(20736))+CT(36864))/CT(73728)
385     Обновляет d операцией *= с eps
386     Записывает в c[2] значение d*(eps2*(CT(4005)*eps2-CT(4736))+CT(3840))/CT(12288)
387     Обновляет d операцией *= с eps
388     Записывает в c[3] значение d*(eps2*(CT(8703)*eps2-CT(7200))+CT(3712))/CT(12288)
389     Обновляет d операцией *= с eps
390     Записывает в c[4] значение d*(CT(2695)-CT(7173)*eps2)/CT(7680)
391     Обновляет d операцией *= с eps
392     Записывает в c[5] значение d*(CT(41604)-CT(141115)*eps2)/CT(92160)
393     Обновляет d операцией *= с eps
394     Записывает в c[6] значение CT(38081)*d/CT(61440)
395     Обновляет d операцией *= с eps
396     Записывает в c[7] значение CT(459485)*d/CT(516096)
397     Выходит из ближайшего цикла или switch — break;
398   Ветка default
399     Записывает в c[1] значение d*(eps2*((CT(9840)-CT(4879)*eps2)*eps2-CT(20736))+CT(36864))/CT(73728)
400     Обновляет d операцией *= с eps
401     Записывает в c[2] значение d*(eps2*((CT(120150)-CT(86171)*eps2)*eps2-CT(142080))+CT(115200))/CT(368640)
402     Обновляет d операцией *= с eps
403     Записывает в c[3] значение d*(eps2*(CT(8703)*eps2-CT(7200))+CT(3712))/CT(12288)
404     Обновляет d операцией *= с eps
405     Записывает в c[4] значение d*(eps2*(CT(1082857)*eps2-CT(688608))+CT(258720))/CT(737280)
406     Обновляет d операцией *= с eps
407     Записывает в c[5] значение d*(CT(41604)-CT(141115)*eps2)/CT(92160)
408     Обновляет d операцией *= с eps
409     Записывает в c[6] значение d*(CT(533134)-CT(2200311)*eps2)/CT(860160)
410     Обновляет d операцией *= с eps
411     Записывает в c[7] значение CT(459485)*d/CT(516096)
412     Обновляет d операцией *= с eps
413     Записывает в c[8] значение CT(109167851)*d/CT(82575360)
414     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1657388"></a>

## boost::geometry::series_expansion::evaluate_coeffs_C2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 427 · function

```
void boost::geometry::series_expansion::evaluate_coeffs_C2(Coeffs & c,CT const & eps)
```

AST · строки 427–516

```
429 Объявляет — CT const eps2 = math::sqr(eps);
430 Объявляет — CT d = eps;
431 Выбор ветви — switch (int(Coeffs::static_size) - 1)
433   Ветка 0
434     Выходит из ближайшего цикла или switch — break;
435   Ветка 1
436     Записывает в c[1] значение d/CT(2)
437     Выходит из ближайшего цикла или switch — break;
438   Ветка 2
439     Записывает в c[1] значение d/CT(2)
440     Обновляет d операцией *= с eps
441     Записывает в c[2] значение CT(3)*d/CT(16)
442     Выходит из ближайшего цикла или switch — break;
443   Ветка 3
444     Записывает в c[1] значение d*(eps2+CT(8))/CT(16)
445     Обновляет d операцией *= с eps
446     Записывает в c[2] значение CT(3)*d/CT(16)
447     Обновляет d операцией *= с eps
448     Записывает в c[3] значение CT(5)*d/CT(48)
449     Выходит из ближайшего цикла или switch — break;
450   Ветка 4
451     Записывает в c[1] значение d*(eps2+CT(8))/CT(16)
452     Обновляет d операцией *= с eps
453     Записывает в c[2] значение d*(eps2+CT(6))/CT(32)
454     Обновляет d операцией *= с eps
455     Записывает в c[3] значение CT(5)*d/CT(48)
456     Обновляет d операцией *= с eps
457     Записывает в c[4] значение CT(35)*d/CT(512)
458     Выходит из ближайшего цикла или switch — break;
459   Ветка 5
460     Записывает в c[1] значение d*(eps2*(eps2+CT(2))+CT(16))/CT(32)
461     Обновляет d операцией *= с eps
462     Записывает в c[2] значение d*(eps2+CT(6))/CT(32)
463     Обновляет d операцией *= с eps
464     Записывает в c[3] значение d*(CT(15)*eps2+CT(80))/CT(768)
465     Обновляет d операцией *= с eps
466     Записывает в c[4] значение CT(35)*d/CT(512)
467     Обновляет d операцией *= с eps
468     Записывает в c[5] значение CT(63)*d/CT(1280)
469     Выходит из ближайшего цикла или switch — break;
470   Ветка 6
471     Записывает в c[1] значение d*(eps2*(eps2+CT(2))+CT(16))/CT(32)
472     Обновляет d операцией *= с eps
473     Записывает в c[2] значение d*(eps2*(CT(35)*eps2+CT(64))+CT(384))/CT(2048)
474     Обновляет d операцией *= с eps
475     Записывает в c[3] значение d*(CT(15)*eps2+CT(80))/CT(768)
476     Обновляет d операцией *= с eps
477     Записывает в c[4] значение d*(CT(7)*eps2+CT(35))/CT(512)
478     Обновляет d операцией *= с eps
479     Записывает в c[5] значение CT(63)*d/CT(1280)
480     Обновляет d операцией *= с eps
481     Записывает в c[6] значение CT(77)*d/CT(2048)
482     Выходит из ближайшего цикла или switch — break;
483   Ветка 7
484     Записывает в c[1] значение d*(eps2*(eps2*(CT(41)*eps2+CT(64))+CT(128))+CT(1024))/CT(2048)
485     Обновляет d операцией *= с eps
486     Записывает в c[2] значение d*(eps2*(CT(35)*eps2+CT(64))+CT(384))/CT(2048)
487     Обновляет d операцией *= с eps
488     Записывает в c[3] значение d*(eps2*(CT(69)*eps2+CT(120))+CT(640))/CT(6144)
489     Обновляет d операцией *= с eps
490     Записывает в c[4] значение d*(CT(7)*eps2+CT(35))/CT(512)
491     Обновляет d операцией *= с eps
492     Записывает в c[5] значение d*(CT(105)*eps2+CT(504))/CT(10240)
493     Обновляет d операцией *= с eps
494     Записывает в c[6] значение CT(77)*d/CT(2048)
495     Обновляет d операцией *= с eps
496     Записывает в c[7] значение CT(429)*d/CT(14336)
497     Выходит из ближайшего цикла или switch — break;
498   Ветка default
499     Записывает в c[1] значение d*(eps2*(eps2*(CT(41)*eps2+CT(64))+CT(128))+CT(1024))/CT(2048)
500     Обновляет d операцией *= с eps
501     Записывает в c[2] значение d*(eps2*(eps2*(CT(47)*eps2+CT(70))+CT(128))+CT(768))/CT(4096)
502     Обновляет d операцией *= с eps
503     Записывает в c[3] значение d*(eps2*(CT(69)*eps2+CT(120))+CT(640))/CT(6144)
504     Обновляет d операцией *= с eps
505     Записывает в c[4] значение d*(eps2*(CT(133)*eps2+CT(224))+CT(1120))/CT(16384)
506     Обновляет d операцией *= с eps
507     Записывает в c[5] значение d*(CT(105)*eps2+CT(504))/CT(10240)
508     Обновляет d операцией *= с eps
509     Записывает в c[6] значение d*(CT(33)*eps2+CT(154))/CT(4096)
510     Обновляет d операцией *= с eps
511     Записывает в c[7] значение CT(429)*d/CT(14336)
512     Обновляет d операцией *= с eps
513     Записывает в c[8] значение CT(6435)*d/CT(262144)
514     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1657389"></a>

## boost::geometry::series_expansion::evaluate_coeffs_C3x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 527 · function

```
void boost::geometry::series_expansion::evaluate_coeffs_C3x(Coeffs & c,CT const & n)
```

AST · строки 527–636

```
528 Вызывает BOOST_GEOMETRY_ASSERT((Coeffs::static_size == (SeriesOrder * (SeriesOrder - 1)) / 2))
530 Объявляет — CT const n2 = math::sqr(n);
531 Выбор ветви — switch (SeriesOrder)
533   Ветка 0
534     Выходит из ближайшего цикла или switch — break;
535   Ветка 1
536     Выходит из ближайшего цикла или switch — break;
537   Ветка 2
538     Записывает в c[0] значение (CT(1)-n)/CT(4)
539     Выходит из ближайшего цикла или switch — break;
540   Ветка 3
541     Записывает в c[0] значение (CT(1)-n)/CT(4)
542     Записывает в c[1] значение (CT(1)-n2)/CT(8)
543     Записывает в c[2] значение ((n-CT(3))*n+CT(2))/CT(32)
544     Выходит из ближайшего цикла или switch — break;
545   Ветка 4
546     Записывает в c[0] значение (CT(1)-n)/CT(4)
547     Записывает в c[1] значение (CT(1)-n2)/CT(8)
548     Записывает в c[2] значение (n*((-CT(5)*n-CT(1))*n+CT(3))+CT(3))/CT(64)
549     Записывает в c[3] значение ((n-CT(3))*n+CT(2))/CT(32)
550     Записывает в c[4] значение (n*(n*(CT(2)*n-CT(3))-CT(2))+CT(3))/CT(64)
551     Записывает в c[5] значение (n*((CT(5)-n)*n-CT(9))+CT(5))/CT(192)
552     Выходит из ближайшего цикла или switch — break;
553   Ветка 5
554     Записывает в c[0] значение (CT(1)-n)/CT(4)
555     Записывает в c[1] значение (CT(1)-n2)/CT(8)
556     Записывает в c[2] значение (n*((-CT(5)*n-CT(1))*n+CT(3))+CT(3))/CT(64)
557     Записывает в c[3] значение (n*((CT(2)-CT(2)*n)*n+CT(2))+CT(5))/CT(128)
558     Записывает в c[4] значение ((n-CT(3))*n+CT(2))/CT(32)
559     Записывает в c[5] значение (n*(n*(CT(2)*n-CT(3))-CT(2))+CT(3))/CT(64)
560     Записывает в c[6] значение (n*((-CT(6)*n-CT(9))*n+CT(2))+CT(6))/CT(256)
561     Записывает в c[7] значение (n*((CT(5)-n)*n-CT(9))+CT(5))/CT(192)
562     Записывает в c[8] значение (n*(n*(CT(10)*n-CT(6))-CT(10))+CT(9))/CT(384)
563     Записывает в c[9] значение (n*((CT(20)-CT(7)*n)*n-CT(28))+CT(14))/CT(1024)
564     Выходит из ближайшего цикла или switch — break;
565   Ветка 6
566     Записывает в c[0] значение (CT(1)-n)/CT(4)
567     Записывает в c[1] значение (CT(1)-n2)/CT(8)
568     Записывает в c[2] значение (n*((-CT(5)*n-CT(1))*n+CT(3))+CT(3))/CT(64)
569     Записывает в c[3] значение (n*((CT(2)-CT(2)*n)*n+CT(2))+CT(5))/CT(128)
570     Записывает в c[4] значение (n*(CT(3)*n+CT(11))+CT(12))/CT(512)
571     Записывает в c[5] значение ((n-CT(3))*n+CT(2))/CT(32)
572     Записывает в c[6] значение (n*(n*(CT(2)*n-CT(3))-CT(2))+CT(3))/CT(64)
573     Записывает в c[7] значение (n*((-CT(6)*n-CT(9))*n+CT(2))+CT(6))/CT(256)
574     Записывает в c[8] значение ((CT(1)-CT(2)*n)*n+CT(5))/CT(256)
575     Записывает в c[9] значение (n*((CT(5)-n)*n-CT(9))+CT(5))/CT(192)
576     Записывает в c[10] значение (n*(n*(CT(10)*n-CT(6))-CT(10))+CT(9))/CT(384)
577     Записывает в c[11] значение ((-CT(77)*n-CT(8))*n+CT(42))/CT(3072)
578     Записывает в c[12] значение (n*((CT(20)-CT(7)*n)*n-CT(28))+CT(14))/CT(1024)
579     Записывает в c[13] значение ((-CT(7)*n-CT(40))*n+CT(28))/CT(2048)
580     Записывает в c[14] значение (n*(CT(75)*n-CT(90))+CT(42))/CT(5120)
581     Выходит из ближайшего цикла или switch — break;
582   Ветка 7
583     Записывает в c[0] значение (CT(1)-n)/CT(4)
584     Записывает в c[1] значение (CT(1)-n2)/CT(8)
585     Записывает в c[2] значение (n*((-CT(5)*n-CT(1))*n+CT(3))+CT(3))/CT(64)
586     Записывает в c[3] значение (n*((CT(2)-CT(2)*n)*n+CT(2))+CT(5))/CT(128)
587     Записывает в c[4] значение (n*(CT(3)*n+CT(11))+CT(12))/CT(512)
588     Записывает в c[5] значение (CT(10)*n+CT(21))/CT(1024)
589     Записывает в c[6] значение ((n-CT(3))*n+CT(2))/CT(32)
590     Записывает в c[7] значение (n*(n*(CT(2)*n-CT(3))-CT(2))+CT(3))/CT(64)
591     Записывает в c[8] значение (n*((-CT(6)*n-CT(9))*n+CT(2))+CT(6))/CT(256)
592     Записывает в c[9] значение ((CT(1)-CT(2)*n)*n+CT(5))/CT(256)
593     Записывает в c[10] значение (CT(69)*n+CT(108))/CT(8192)
594     Записывает в c[11] значение (n*((CT(5)-n)*n-CT(9))+CT(5))/CT(192)
595     Записывает в c[12] значение (n*(n*(CT(10)*n-CT(6))-CT(10))+CT(9))/CT(384)
596     Записывает в c[13] значение ((-CT(77)*n-CT(8))*n+CT(42))/CT(3072)
597     Записывает в c[14] значение (CT(12)-n)/CT(1024)
598     Записывает в c[15] значение (n*((CT(20)-CT(7)*n)*n-CT(28))+CT(14))/CT(1024)
599     Записывает в c[16] значение ((-CT(7)*n-CT(40))*n+CT(28))/CT(2048)
600     Записывает в c[17] значение (CT(72)-CT(43)*n)/CT(8192)
601     Записывает в c[18] значение (n*(CT(75)*n-CT(90))+CT(42))/CT(5120)
602     Записывает в c[19] значение (CT(9)-CT(15)*n)/CT(1024)
603     Записывает в c[20] значение (CT(44)-CT(99)*n)/CT(8192)
604     Выходит из ближайшего цикла или switch — break;
605   Ветка default
606     Записывает в c[0] значение (CT(1)-n)/CT(4)
607     Записывает в c[1] значение (CT(1)-n2)/CT(8)
608     Записывает в c[2] значение (n*((-CT(5)*n-CT(1))*n+CT(3))+CT(3))/CT(64)
609     Записывает в c[3] значение (n*((CT(2)-CT(2)*n)*n+CT(2))+CT(5))/CT(128)
610     Записывает в c[4] значение (n*(CT(3)*n+CT(11))+CT(12))/CT(512)
611     Записывает в c[5] значение (CT(10)*n+CT(21))/CT(1024)
612     Записывает в c[6] значение CT(243)/CT(16384)
613     Записывает в c[7] значение ((n-CT(3))*n+CT(2))/CT(32)
614     Записывает в c[8] значение (n*(n*(CT(2)*n-CT(3))-CT(2))+CT(3))/CT(64)
615     Записывает в c[9] значение (n*((-CT(6)*n-CT(9))*n+CT(2))+CT(6))/CT(256)
616     Записывает в c[10] значение ((CT(1)-CT(2)*n)*n+CT(5))/CT(256)
617     Записывает в c[11] значение (CT(69)*n+CT(108))/CT(8192)
618     Записывает в c[12] значение CT(187)/CT(16384)
619     Записывает в c[13] значение (n*((CT(5)-n)*n-CT(9))+CT(5))/CT(192)
620     Записывает в c[14] значение (n*(n*(CT(10)*n-CT(6))-CT(10))+CT(9))/CT(384)
621     Записывает в c[15] значение ((-CT(77)*n-CT(8))*n+CT(42))/CT(3072)
622     Записывает в c[16] значение (CT(12)-n)/CT(1024)
623     Записывает в c[17] значение CT(139)/CT(16384)
624     Записывает в c[18] значение (n*((CT(20)-CT(7)*n)*n-CT(28))+CT(14))/CT(1024)
625     Записывает в c[19] значение ((-CT(7)*n-CT(40))*n+CT(28))/CT(2048)
626     Записывает в c[20] значение (CT(72)-CT(43)*n)/CT(8192)
627     Записывает в c[21] значение CT(127)/CT(16384)
628     Записывает в c[22] значение (n*(CT(75)*n-CT(90))+CT(42))/CT(5120)
629     Записывает в c[23] значение (CT(9)-CT(15)*n)/CT(1024)
630     Записывает в c[24] значение CT(99)/CT(16384)
631     Записывает в c[25] значение (CT(44)-CT(99)*n)/CT(8192)
632     Записывает в c[26] значение CT(99)/CT(16384)
633     Записывает в c[27] значение CT(429)/CT(114688)
634     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1657390"></a>

## boost::geometry::series_expansion::evaluate_coeffs_C3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 645 · function

```
void boost::geometry::series_expansion::evaluate_coeffs_C3(Coeffs1 & coeffs1,Coeffs2 & coeffs2,CT const & eps)
```

AST · строки 645–663

```
647 Объявляет — CT mult = 1;
648 Объявляет — size_t offset = 0;
651 Цикл — for (size_t i = 1; i < Coeffs1::static_size; ++i)
654   Объявляет — size_t m = Coeffs1::static_size - i;
655   Обновляет mult операцией *= с eps
657   Записывает в coeffs1[i] значение mult * math::horner_evaluate(eps, coeffs2.begin() + offset, coeffs2.begin() + offset + m)
660   Обновляет offset операцией += с m
```

<a id="sym-1657391"></a>

## boost::geometry::series_expansion::sin_cos_series

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 673 · function

```
CT boost::geometry::series_expansion::sin_cos_series(CT const & sinx,CT const & cosx,Coeffs const & coeffs)
```

AST · строки 673–695

```
675 Объявляет — size_t n = Coeffs::static_size - 1;
676 Объявляет — size_t index = 0;
679 Обновляет index операцией += с (n + 1)
680 Объявляет — CT ar = 2 * (cosx - sinx) * (cosx + sinx);
683 Объявляет — CT k0 = n & 1 ? coeffs[--index] : 0;
684 Объявляет — CT k1 = 0;
687 Обновляет n операцией /= с 2
688 Цикл с условием — while (n--)
690   Записывает в k1 значение ar * k0 - k1 + coeffs[--index]
691   Записывает в k0 значение ar * k1 - k0 + coeffs[--index]
694 Возвращает 2 * sinx * cosx * k0
```

<a id="sym-1657392"></a>

## boost::geometry::series_expansion::coeffs_C1::coeffs_C1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 704 · function

```
boost::geometry::series_expansion::coeffs_C1::coeffs_C1(CT const & epsilon)
```

Передаёт управление evaluate_coeffs_C1 с аргументами *this, epsilon. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает evaluate_coeffs_C1(*this, epsilon)
```

<a id="sym-1657393"></a>

## boost::geometry::series_expansion::coeffs_C1p::coeffs_C1p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 713 · function

```
boost::geometry::series_expansion::coeffs_C1p::coeffs_C1p(CT const & epsilon)
```

Передаёт управление evaluate_coeffs_C1p с аргументами *this, epsilon. Сам вызов записан как отдельная инструкция.

AST · строки 713–716

```
715 Вызывает evaluate_coeffs_C1p(*this, epsilon)
```

<a id="sym-1657394"></a>

## boost::geometry::series_expansion::coeffs_C2::coeffs_C2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 722 · function

```
boost::geometry::series_expansion::coeffs_C2::coeffs_C2(CT const & epsilon)
```

Передаёт управление evaluate_coeffs_C2 с аргументами *this, epsilon. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает evaluate_coeffs_C2(*this, epsilon)
```

<a id="sym-1657395"></a>

## boost::geometry::series_expansion::coeffs_C3x::coeffs_C3x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 731 · function

```
boost::geometry::series_expansion::coeffs_C3x::coeffs_C3x(CT const & n)
```

AST · строки 731–734

```
733 Вызывает evaluate_coeffs_C3x<SeriesOrder>(*this, n)
```

<a id="sym-1657396"></a>

## boost::geometry::series_expansion::coeffs_C3::coeffs_C3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 740 · function

```
boost::geometry::series_expansion::coeffs_C3::coeffs_C3(CT const & n,CT const & epsilon)
```

AST · строки 740–745

```
742 Объявляет — coeffs_C3x<SeriesOrder, CT> coeffs_C3x(n);
744 Вызывает evaluate_coeffs_C3(*this, coeffs_C3x, epsilon)
```

<a id="sym-1657397"></a>

## boost::geometry::series_expansion::coeffs_A3::coeffs_A3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/series_expansion.hpp, строка 751 · function

```
boost::geometry::series_expansion::coeffs_A3::coeffs_A3(CT const & n)
```

Передаёт управление evaluate_coeffs_A3 с аргументами *this, n. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает evaluate_coeffs_A3(*this, n)
```

<a id="sym-1657398"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 119 · function

```
std::tuple_element<I,std::tuple<Ts...>>::type & boost::geometry::tuples::get(std::tuple<Ts...> & t)
```

AST · строки 119–122

```
121 Возвращает std::get<I>(t)
```

<a id="sym-1657399"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 126 · function

```
std::tuple_element<I,std::tuple<Ts...>>::type const & boost::geometry::tuples::get(std::tuple<Ts...> const & t)
```

AST · строки 126–129

```
128 Возвращает std::get<I>(t)
```

<a id="sym-1657400"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 133 · function

```
std::tuple_element<I,std::pair<HT,TT>>::type & boost::geometry::tuples::get(std::pair<HT,TT> & t)
```

AST · строки 133–136

```
135 Возвращает std::get<I>(t)
```

<a id="sym-1657401"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 140 · function

```
std::tuple_element<I,std::pair<HT,TT>>::type const & boost::geometry::tuples::get(std::pair<HT,TT> const & t)
```

AST · строки 140–143

```
142 Возвращает std::get<I>(t)
```

<a id="sym-1657402"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 150 · function

```
boost::tuples::access_traits<typename boost::tuples::element<I,boost::tuples::tuple<Ts...>>::type>::non_const_type boost::geometry::tuples::get(boost::tuples::tuple<Ts...> & t)
```

AST · строки 150–153

```
152 Возвращает boost::tuples::get<I>(t)
```

<a id="sym-1657403"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 160 · function

```
boost::tuples::access_traits<typename boost::tuples::element<I,boost::tuples::tuple<Ts...>>::type>::const_type boost::geometry::tuples::get(boost::tuples::tuple<Ts...> const & t)
```

AST · строки 160–163

```
162 Возвращает boost::tuples::get<I>(t)
```

<a id="sym-1657404"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 171 · function

```
boost::geometry::tuples::get(boost::tuples::cons<HT,TT> & tup)
```

AST · строки 171–174

```
173 Возвращает boost::tuples::get<I>(tup)
```

<a id="sym-1657405"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 181 · function

```
boost::geometry::tuples::get(boost::tuples::cons<HT,TT> const & tup)
```

AST · строки 181–184

```
183 Возвращает boost::tuples::get<I>(tup)
```

<a id="sym-1657406"></a>

## boost::geometry::tuples::push_back_bt::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 305 · function

```
type boost::geometry::tuples::push_back_bt::apply(Tuple const & tup,T const & t)
```

AST · строки 305–312

```
307 Возвращает type( geometry::tuples::get<I>(tup), push_back_bt<Tuple, T, I+1, N>::apply(tup, t) )
```

<a id="sym-1657407"></a>

## boost::geometry::tuples::push_back_bt::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 320 · function

```
type boost::geometry::tuples::push_back_bt::apply(Tuple const &,T const & t)
```

AST · строки 320–323

```
322 Возвращает type(t, boost::tuples::null_type())
```

<a id="sym-1657408"></a>

## boost::geometry::tuples::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 336 · function

```
type boost::geometry::tuples::push_back::apply(std::pair<F,S> const & p,T const & t)
```

Возвращает результат type с аргументами p.first, p.second, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает type(p.first, p.second, t)
```

<a id="sym-1657409"></a>

## boost::geometry::tuples::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 341 · function

```
type boost::geometry::tuples::push_back::apply(std::pair<F,S> && p,T const & t)
```

AST · строки 341–344

```
343 Возвращает type(std::move(p.first), std::move(p.second), t)
```

<a id="sym-1657410"></a>

## boost::geometry::tuples::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 346 · function

```
type boost::geometry::tuples::push_back::apply(std::pair<F,S> && p,T && t)
```

AST · строки 346–349

```
348 Возвращает type(std::move(p.first), std::move(p.second), std::move(t))
```

<a id="sym-1657411"></a>

## boost::geometry::tuples::push_back_st::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 360 · function

```
type boost::geometry::tuples::push_back_st::apply(std::tuple<Ts...> const & tup,T const & t)
```

AST · строки 360–363

```
362 Возвращает type(std::get<Is>(tup)..., t)
```

<a id="sym-1657412"></a>

## boost::geometry::tuples::push_back_st::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 365 · function

```
type boost::geometry::tuples::push_back_st::apply(std::tuple<Ts...> && tup,T const & t)
```

AST · строки 365–368

```
367 Возвращает type(std::move(std::get<Is>(tup))..., t)
```

<a id="sym-1657413"></a>

## boost::geometry::tuples::push_back_st::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/util/tuples.hpp, строка 370 · function

```
type boost::geometry::tuples::push_back_st::apply(std::tuple<Ts...> && tup,T && t)
```

AST · строки 370–373

```
372 Возвращает type(std::move(std::get<Is>(tup))..., std::move(t))
```

<a id="sym-1657414"></a>

## boost::geometry::box_view::box_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/box_view.hpp, строка 72 · function

```
boost::geometry::box_view::box_view(Box const & box)
```

AST · строки 72–76

```
74 Вызывает detail::assign_box_corners_oriented<!Clockwise>(box, m_array)
75 Записывает в m_array[4] значение m_array[0]
```

<a id="sym-1657415"></a>

## boost::geometry::box_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/box_view.hpp, строка 78 · function

```
const_iterator boost::geometry::box_view::begin() const
```

Возвращает результат m_array.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает m_array.begin()
```

<a id="sym-1657416"></a>

## boost::geometry::box_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/box_view.hpp, строка 79 · function

```
const_iterator boost::geometry::box_view::end() const
```

Возвращает результат m_array.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает m_array.end()
```

<a id="sym-1657417"></a>

## boost::geometry::detail::closing_view::closing_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/closeable_view.hpp, строка 46 · function

```
boost::geometry::detail::closing_view::closing_view(Range const & r)
```

AST · строки 46–49

```
47 Инициализирует — : m_begin(r) , m_end(r, true)
49 Пустое тело функции.
```

<a id="sym-1657418"></a>

## boost::geometry::detail::closing_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/closeable_view.hpp, строка 51 · function

```
const_iterator boost::geometry::detail::closing_view::begin() const
```

AST · строки 51–51

```
51 Возвращает m_begin
```

<a id="sym-1657419"></a>

## boost::geometry::detail::closing_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/closeable_view.hpp, строка 52 · function

```
const_iterator boost::geometry::detail::closing_view::end() const
```

AST · строки 52–52

```
52 Возвращает m_end
```

<a id="sym-1657420"></a>

## boost::geometry::detail::closed_view::closed_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/closeable_view.hpp, строка 68 · function

```
boost::geometry::detail::closed_view::closed_view(Range const & r)
```

AST · строки 68–70

```
69 Инициализирует — : identity_view<Range const>(r)
70 Пустое тело функции.
```

<a id="sym-1657421"></a>

## boost::geometry::detail::closed_view::closed_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/closeable_view.hpp, строка 77 · function

```
boost::geometry::detail::closed_view::closed_view(Range const & r)
```

AST · строки 77–79

```
78 Инициализирует — : closing_view<Range const>(r)
79 Пустое тело функции.
```

<a id="sym-1657422"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 78 · function

```
boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator()
```

AST · строки 78–81

```
79 Инициализирует — : m_polygon(NULL) , m_index(0)
81 Пустое тело функции.
```

<a id="sym-1657423"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 84 · function

```
boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator(Polygon & polygon)
```

AST · строки 84–87

```
85 Инициализирует — : m_polygon(boost::addressof(polygon)) , m_index(0)
87 Пустое тело функции.
```

<a id="sym-1657424"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 90 · function

```
boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator(Polygon & polygon,bool)
```

AST · строки 90–93

```
91 Инициализирует — : m_polygon(boost::addressof(polygon)) , m_index(static_cast<size_type>(num_rings(polygon)))
93 Пустое тело функции.
```

<a id="sym-1657425"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 102 · function

```
boost::geometry::detail::boundary_views::polygon_rings_iterator::polygon_rings_iterator(polygon_rings_iterator<OtherPolygon,OtherValue,OtherReference,OtherDifference> const & other)
```

AST · строки 102–118

```
109 Инициализирует — : m_polygon(other.m_polygon) , m_index(other.m_index)
112 Объявляет — static const bool is_convertible = std::is_convertible<OtherPolygon, Polygon>::value;
115 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((is_convertible), "OtherPolygon has to be convertible to Polygon.", OtherPolygon, Polygon)
```

<a id="sym-1657426"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::num_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 133 · function

```
std::size_t boost::geometry::detail::boundary_views::polygon_rings_iterator::num_rings(Polygon const & polygon)
```

AST · строки 133–136

```
135 Возвращает geometry::num_interior_rings(polygon) + 1
```

<a id="sym-1657427"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 138 · function

```
Reference boost::geometry::detail::boundary_views::polygon_rings_iterator::dereference() const
```

AST · строки 138–145

```
140 Если (m_index == 0)
142   Возвращает exterior_ring(*m_polygon)
144 Возвращает range::at(interior_rings(*m_polygon), m_index - 1)
```

<a id="sym-1657428"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 154 · function

```
bool boost::geometry::detail::boundary_views::polygon_rings_iterator::equal(polygon_rings_iterator<OtherPolygon,OtherValue,OtherReference,OtherDifference> const & other) const
```

AST · строки 154–164

```
162 Вызывает BOOST_GEOMETRY_ASSERT(m_polygon == other.m_polygon)
163 Возвращает m_index == other.m_index
```

<a id="sym-1657429"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 166 · function

```
void boost::geometry::detail::boundary_views::polygon_rings_iterator::increment()
```

AST · строки 166–169

```
168 Операция — ++m_index
```

<a id="sym-1657430"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 171 · function

```
void boost::geometry::detail::boundary_views::polygon_rings_iterator::decrement()
```

AST · строки 171–174

```
173 Операция — --m_index
```

<a id="sym-1657431"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 183 · function

```
Difference boost::geometry::detail::boundary_views::polygon_rings_iterator::distance_to(polygon_rings_iterator<OtherPolygon,OtherValue,OtherReference,OtherDifference> const & other) const
```

AST · строки 183–193

```
191 Возвращает static_cast<Difference>(other.m_index) - static_cast<Difference>(m_index)
```

<a id="sym-1657432"></a>

## boost::geometry::detail::boundary_views::polygon_rings_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 195 · function

```
void boost::geometry::detail::boundary_views::polygon_rings_iterator::advance(Difference n)
```

AST · строки 195–198

```
197 Обновляет m_index операцией += с n
```

<a id="sym-1657433"></a>

## boost::geometry::detail::boundary_views::ring_boundary::ring_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 218 · function

```
boost::geometry::detail::boundary_views::ring_boundary::ring_boundary(Ring & ring)
```

AST · строки 218–219

```
219 Инициализирует — : base_type(ring)
219 Пустое тело функции.
```

<a id="sym-1657434"></a>

## boost::geometry::detail::boundary_views::ring_boundary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 221 · function

```
iterator boost::geometry::detail::boundary_views::ring_boundary::begin()
```

Возвращает результат base_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает base_type::begin()
```

<a id="sym-1657435"></a>

## boost::geometry::detail::boundary_views::ring_boundary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 222 · function

```
iterator boost::geometry::detail::boundary_views::ring_boundary::end()
```

Возвращает результат base_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает base_type::end()
```

<a id="sym-1657436"></a>

## boost::geometry::detail::boundary_views::ring_boundary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 223 · function

```
const_iterator boost::geometry::detail::boundary_views::ring_boundary::begin() const
```

Возвращает результат base_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает base_type::begin()
```

<a id="sym-1657437"></a>

## boost::geometry::detail::boundary_views::ring_boundary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 224 · function

```
const_iterator boost::geometry::detail::boundary_views::ring_boundary::end() const
```

Возвращает результат base_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает base_type::end()
```

<a id="sym-1657438"></a>

## boost::geometry::detail::boundary_views::num_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 235 · function

```
std::size_t boost::geometry::detail::boundary_views::num_rings::apply(Polygon const & polygon)
```

AST · строки 235–238

```
237 Возвращает geometry::num_interior_rings(polygon) + 1
```

<a id="sym-1657439"></a>

## boost::geometry::detail::boundary_views::num_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 244 · function

```
std::size_t boost::geometry::detail::boundary_views::num_rings::apply(MultiPolygon const & multipolygon)
```

AST · строки 244–248

```
246 Возвращает geometry::num_interior_rings(multipolygon) + static_cast<std::size_t>(boost::size(multipolygon))
```

<a id="sym-1657440"></a>

## boost::geometry::detail::boundary_views::views_container_initializer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 260 · function

```
void boost::geometry::detail::boundary_views::views_container_initializer::apply(Polygon const & polygon,BoundaryView * views)
```

AST · строки 260–267

```
262 Операция — typedef polygon_rings_iterator<Polygon> rings_iterator_type;
264 Вызывает std::uninitialized_copy(rings_iterator_type(polygon), rings_iterator_type(polygon, true), views)
```

<a id="sym-1657441"></a>

## boost::geometry::detail::boundary_views::views_container_initializer::polygon_rings_begin::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 284 · function

```
inner_iterator_type boost::geometry::detail::boundary_views::views_container_initializer::polygon_rings_begin::apply(polygon_type & polygon)
```

Возвращает результат inner_iterator_type с аргументами polygon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает inner_iterator_type(polygon)
```

<a id="sym-1657442"></a>

## boost::geometry::detail::boundary_views::views_container_initializer::polygon_rings_end::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 292 · function

```
inner_iterator_type boost::geometry::detail::boundary_views::views_container_initializer::polygon_rings_end::apply(polygon_type & polygon)
```

Возвращает результат inner_iterator_type с аргументами polygon, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает inner_iterator_type(polygon, true)
```

<a id="sym-1657443"></a>

## boost::geometry::detail::boundary_views::views_container_initializer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 310 · function

```
void boost::geometry::detail::boundary_views::views_container_initializer::apply(MultiPolygon const & multipolygon,BoundaryView * views)
```

AST · строки 310–318

```
313 Объявляет — rings_iterator_type first(boost::begin(multipolygon), boost::end(multipolygon));
315 Объявляет — rings_iterator_type last(boost::end(multipolygon));
317 Вызывает std::uninitialized_copy(first, last, views)
```

<a id="sym-1657444"></a>

## boost::geometry::detail::boundary_views::areal_boundary::automatic_deallocator::automatic_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 331 · function

```
boost::geometry::detail::boundary_views::areal_boundary::automatic_deallocator::automatic_deallocator(T * ptr)
```

AST · строки 331–331

```
331 Инициализирует — : m_ptr(ptr)
331 Пустое тело функции.
```

<a id="sym-1657445"></a>

## boost::geometry::detail::boundary_views::areal_boundary::automatic_deallocator::~automatic_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 333 · function

```
boost::geometry::detail::boundary_views::areal_boundary::automatic_deallocator::~automatic_deallocator()
```

AST с фрагментами · строки 333–336

```
335 Фрагмент с неоднозначным синтаксисом — operator delete(m_ptr)
335 Операция — ;
```

<a id="sym-1657446"></a>

## boost::geometry::detail::boundary_views::areal_boundary::automatic_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 338 · function

```
void boost::geometry::detail::boundary_views::areal_boundary::automatic_deallocator::release()
```

Выполняет присваивание m_ptr из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–338

```
338 Записывает в m_ptr значение NULL
```

<a id="sym-1657447"></a>

## boost::geometry::detail::boundary_views::areal_boundary::initialize_views

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 343 · function

```
void boost::geometry::detail::boundary_views::areal_boundary::initialize_views(Areal const & areal)
```

AST с фрагментами · строки 343–368

```
346 Объявляет — std::size_t n_rings = num_rings<Areal>::apply(areal);
348 Если (n_rings == 0)
350   Завершает вызов без значения
354 Объявляет — boundary_view_type* views_ptr = static_cast < boundary_view_type* >(operator new(sizeof(boundary_view_type) * n_rings));
361 Объявляет — automatic_deallocator<boundary_view_type> deallocator(views_ptr);
362 Вызывает exception_safe_initializer::apply(areal, views_ptr)
363 Вызывает deallocator.release()
366 Записывает в m_views значение views_ptr
367 Записывает в m_num_rings значение n_rings
```

<a id="sym-1657448"></a>

## boost::geometry::detail::boundary_views::areal_boundary::areal_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 371 · prototype

```
boost::geometry::detail::boundary_views::areal_boundary::areal_boundary(areal_boundary const &)
```

Комментарий исходника

```
disallow copies and/or assignments
```

<a id="sym-1657449"></a>

## boost::geometry::detail::boundary_views::areal_boundary::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 372 · prototype

```
areal_boundary & boost::geometry::detail::boundary_views::areal_boundary::operator =(areal_boundary const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657450"></a>

## boost::geometry::detail::boundary_views::areal_boundary::areal_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 380 · function

```
boost::geometry::detail::boundary_views::areal_boundary::areal_boundary(Areal & areal)
```

AST · строки 380–385

```
381 Инициализирует — : m_views(NULL) , m_num_rings(0)
384 Вызывает initialize_views(areal)
```

<a id="sym-1657451"></a>

## boost::geometry::detail::boundary_views::areal_boundary::~areal_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 387 · function

```
boost::geometry::detail::boundary_views::areal_boundary::~areal_boundary()
```

AST с фрагментами · строки 387–395

```
389 Объявляет — boundary_view_type* last = m_views + m_num_rings;
390 Цикл — for (boundary_view_type* it = m_views; it != last; ++it)
392   Вызывает it->~boundary_view_type()
394 Фрагмент с неоднозначным синтаксисом — operator delete(m_views)
394 Операция — ;
```

<a id="sym-1657452"></a>

## boost::geometry::detail::boundary_views::areal_boundary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 397 · function

```
iterator boost::geometry::detail::boundary_views::areal_boundary::begin()
```

AST · строки 397–397

```
397 Возвращает m_views
```

<a id="sym-1657453"></a>

## boost::geometry::detail::boundary_views::areal_boundary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 398 · function

```
iterator boost::geometry::detail::boundary_views::areal_boundary::end()
```

AST · строки 398–398

```
398 Возвращает m_views + m_num_rings
```

<a id="sym-1657454"></a>

## boost::geometry::detail::boundary_views::areal_boundary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 399 · function

```
const_iterator boost::geometry::detail::boundary_views::areal_boundary::begin() const
```

AST · строки 399–399

```
399 Возвращает m_views
```

<a id="sym-1657455"></a>

## boost::geometry::detail::boundary_views::areal_boundary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 400 · function

```
const_iterator boost::geometry::detail::boundary_views::areal_boundary::end() const
```

AST · строки 400–400

```
400 Возвращает m_views + m_num_rings
```

<a id="sym-1657456"></a>

## boost::geometry::detail_dispatch::boundary_view::boundary_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 421 · function

```
boost::geometry::detail_dispatch::boundary_view::boundary_view(Ring & ring)
```

AST · строки 421–423

```
422 Инициализирует — : detail::boundary_views::ring_boundary<Ring>(ring)
423 Пустое тело функции.
```

<a id="sym-1657457"></a>

## boost::geometry::detail_dispatch::boundary_view::boundary_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 430 · function

```
boost::geometry::detail_dispatch::boundary_view::boundary_view(Polygon & polygon)
```

AST · строки 430–432

```
431 Инициализирует — : detail::boundary_views::areal_boundary<Polygon>(polygon)
432 Пустое тело функции.
```

<a id="sym-1657458"></a>

## boost::geometry::detail_dispatch::boundary_view::boundary_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/implementation.hpp, строка 439 · function

```
boost::geometry::detail_dispatch::boundary_view::boundary_view(MultiPolygon & multipolygon)
```

AST · строки 439–444

```
440 Инициализирует — : detail::boundary_views::areal_boundary < MultiPolygon >(multipolygon)
444 Пустое тело функции.
```

<a id="sym-1657459"></a>

## boost::geometry::detail::boundary_view::boundary_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/boundary_view/interface.hpp, строка 42 · function

```
boost::geometry::detail::boundary_view::boundary_view(Geometry & geometry)
```

AST · строки 42–44

```
43 Инициализирует — : detail_dispatch::boundary_view<Geometry>(geometry)
44 Пустое тело функции.
```

<a id="sym-1657460"></a>

## boost::geometry::detail::closed_clockwise_view::closed_clockwise_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/closed_clockwise_view.hpp, строка 52 · function

```
boost::geometry::detail::closed_clockwise_view::closed_clockwise_view(Range const & r)
```

AST · строки 52–54

```
53 Инициализирует — : m_view(closed_view(r))
54 Пустое тело функции.
```

<a id="sym-1657461"></a>

## boost::geometry::detail::closed_clockwise_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/closed_clockwise_view.hpp, строка 59 · function

```
const_iterator boost::geometry::detail::closed_clockwise_view::begin() const
```

Возвращает результат boost::begin с аргументами m_view. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает boost::begin(m_view)
```

<a id="sym-1657462"></a>

## boost::geometry::detail::closed_clockwise_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/closed_clockwise_view.hpp, строка 60 · function

```
const_iterator boost::geometry::detail::closed_clockwise_view::end() const
```

Возвращает результат boost::end с аргументами m_view. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает boost::end(m_view)
```

<a id="sym-1657463"></a>

## boost::geometry::detail::geometry_collection_view::geometry_collection_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/geometry_collection_view.hpp, строка 35 · function

```
boost::geometry::detail::geometry_collection_view::geometry_collection_view(Geometry const & geometry)
```

AST · строки 35–37

```
36 Инициализирует — : m_geometry(geometry)
37 Пустое тело функции.
```

<a id="sym-1657464"></a>

## boost::geometry::detail::geometry_collection_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/geometry_collection_view.hpp, строка 39 · function

```
const_iterator boost::geometry::detail::geometry_collection_view::begin() const
```

Возвращает результат boost::addressof с аргументами m_geometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает boost::addressof(m_geometry)
```

<a id="sym-1657465"></a>

## boost::geometry::detail::geometry_collection_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/geometry_collection_view.hpp, строка 40 · function

```
const_iterator boost::geometry::detail::geometry_collection_view::end() const
```

AST · строки 40–40

```
40 Возвращает boost::addressof(m_geometry) + 1
```

<a id="sym-1657466"></a>

## boost::geometry::traits::iter_visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/geometry_collection_view.hpp, строка 71 · function

```
void boost::geometry::traits::iter_visit::apply(Function && function,Iterator iterator)
```

Передаёт управление function с аргументами *iterator. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает function(*iterator)
```

<a id="sym-1657467"></a>

## boost::geometry::detail::indexed_point_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/indexed_point_view.hpp, строка 37 · prototype

```
indexed_point_view & boost::geometry::detail::indexed_point_view::operator =(indexed_point_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657468"></a>

## boost::geometry::detail::indexed_point_view::indexed_point_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/indexed_point_view.hpp, строка 43 · function

```
boost::geometry::detail::indexed_point_view::indexed_point_view(Geometry & geometry)
```

AST · строки 43–45

```
44 Инициализирует — : m_geometry(geometry)
45 Пустое тело функции.
```

<a id="sym-1657469"></a>

## boost::geometry::detail::indexed_point_view::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/indexed_point_view.hpp, строка 48 · function

```
coordinate_type boost::geometry::detail::indexed_point_view::get() const
```

AST · строки 48–51

```
50 Возвращает geometry::get<Index, Dimension>(m_geometry)
```

<a id="sym-1657470"></a>

## boost::geometry::detail::indexed_point_view::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/indexed_point_view.hpp, строка 54 · function

```
void boost::geometry::detail::indexed_point_view::set(coordinate_type const & value)
```

AST · строки 54–57

```
56 Вызывает geometry::set<Index, Dimension>(m_geometry, value)
```

<a id="sym-1657471"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/indexed_point_view.hpp, строка 103 · function

```
coordinate_type boost::geometry::traits::access::get(geometry::detail::indexed_point_view<Geometry,Index> const & p)
```

AST · строки 103–107

```
106 Возвращает p.template get<Dimension>()
```

<a id="sym-1657472"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/indexed_point_view.hpp, строка 109 · function

```
void boost::geometry::traits::access::set(geometry::detail::indexed_point_view<Geometry,Index> & p,coordinate_type const & value)
```

AST · строки 109–114

```
113 Вызывает p.template set<Dimension>(value)
```

<a id="sym-1657473"></a>

## boost::geometry::detail::random_access_view::random_access_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 78 · function

```
boost::geometry::detail::random_access_view::random_access_view(GeometryCollection & geometry)
```

AST · строки 78–86

```
80 Вызывает this->reserve(boost::size(geometry))
81 Вызывает detail::visit_breadth_first_impl<true>::apply([&](auto&&, auto iter) { this->push_back(iter); return true; }, geometry)
```

<a id="sym-1657474"></a>

## boost::geometry::detail::random_access_view::random_access_view::__anond7c29d660102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 82 · function

```
boost::geometry::detail::random_access_view::random_access_view::__anond7c29d660102(auto&&, auto iter)
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [&]
83 Вызывает this->push_back(iter)
84 Возвращает true
```

<a id="sym-1657475"></a>

## boost::geometry::detail::random_access_view::random_access_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 96 · function

```
boost::geometry::detail::random_access_view::random_access_view(GeometryCollection & geometry)
```

AST · строки 96–99

```
97 Инициализирует — : m_begin(boost::begin(geometry)) , m_end(boost::end(geometry))
99 Пустое тело функции.
```

<a id="sym-1657476"></a>

## boost::geometry::detail::random_access_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 101 · function

```
iterator boost::geometry::detail::random_access_view::begin()
```

AST · строки 101–101

```
101 Возвращает m_begin
```

<a id="sym-1657477"></a>

## boost::geometry::detail::random_access_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 102 · function

```
iterator boost::geometry::detail::random_access_view::end()
```

AST · строки 102–102

```
102 Возвращает m_end
```

<a id="sym-1657478"></a>

## boost::geometry::detail::random_access_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 103 · function

```
const_iterator boost::geometry::detail::random_access_view::begin() const
```

AST · строки 103–103

```
103 Возвращает m_begin
```

<a id="sym-1657479"></a>

## boost::geometry::detail::random_access_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 104 · function

```
const_iterator boost::geometry::detail::random_access_view::end() const
```

AST · строки 104–104

```
104 Возвращает m_end
```

<a id="sym-1657480"></a>

## boost::geometry::detail::random_access_view_iter_visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 115 · function

```
void boost::geometry::detail::random_access_view_iter_visit::apply(Function && function,Iterator iterator)
```

AST · строки 115–121

```
117 Вызывает geometry::traits::iter_visit < std::remove_const_t<GeometryCollection> >::apply(std::forward<Function>(function), *iterator)
```

<a id="sym-1657481"></a>

## boost::geometry::traits::iter_visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/random_access_view.hpp, строка 186 · function

```
void boost::geometry::traits::iter_visit::apply(Function && function,Iterator iterator)
```

AST · строки 186–192

```
188 Вызывает geometry::traits::iter_visit < std::remove_const_t<GeometryCollection> >::apply(std::forward<Function>(function), iterator)
```

<a id="sym-1657482"></a>

## boost::geometry::detail::two_dimensional_view::two_dimensional_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/two_dimensional_view.hpp, строка 62 · function

```
boost::geometry::detail::two_dimensional_view::two_dimensional_view(Point & point)
```

AST · строки 62–64

```
63 Инициализирует — : m_point(point)
64 Пустое тело функции.
```

<a id="sym-1657483"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/two_dimensional_view.hpp, строка 150 · function

```
coordinate_type boost::geometry::traits::access::get(view_type const & view)
```

AST · строки 150–153

```
152 Возвращает geometry::get<Dimension1>(view.m_point)
```

<a id="sym-1657484"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/two_dimensional_view.hpp, строка 155 · function

```
void boost::geometry::traits::access::set(view_type & view,coordinate_type const & value)
```

AST · строки 155–158

```
157 Вызывает geometry::set<Dimension1>(view.m_point, value)
```

<a id="sym-1657485"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/two_dimensional_view.hpp, строка 177 · function

```
coordinate_type boost::geometry::traits::access::get(view_type const & view)
```

AST · строки 177–180

```
179 Возвращает geometry::get<Dimension2>(view.m_point)
```

<a id="sym-1657486"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/detail/two_dimensional_view.hpp, строка 182 · function

```
void boost::geometry::traits::access::set(view_type & view,coordinate_type const & value)
```

AST · строки 182–185

```
184 Вызывает geometry::set<Dimension2>(view.m_point, value)
```

<a id="sym-1657487"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::enumerating_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 67 · function

```
boost::geometry::util::enumerated_view::enumerating_iterator::enumerating_iterator(Range & range)
```

AST · строки 67–71

```
68 Инициализирует — : m_begin(boost::begin(range)) , m_end(boost::end(range)) , m_iterator(boost::begin(range))
71 Пустое тело функции.
```

<a id="sym-1657488"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::enumerating_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 74 · function

```
boost::geometry::util::enumerated_view::enumerating_iterator::enumerating_iterator(Range & range,bool)
```

AST · строки 74–78

```
75 Инициализирует — : m_begin(boost::begin(range)) , m_end(boost::end(range)) , m_iterator(boost::end(range))
78 Пустое тело функции.
```

<a id="sym-1657489"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::enumerating_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 81 · prototype

```
boost::geometry::util::enumerated_view::enumerating_iterator::enumerating_iterator()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1657490"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 83 · function

```
reference boost::geometry::util::enumerated_view::enumerating_iterator::dereference() const
```

AST · строки 83–89

```
85 Объявляет — constexpr difference_type zero = 0;
86 Объявляет — const std::size_t index = (std::max)(zero, std::distance(m_begin, m_iterator));
87 Объявляет — const value_with_index result{index, *m_iterator};
88 Возвращает result
```

<a id="sym-1657491"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 91 · function

```
difference_type boost::geometry::util::enumerated_view::enumerating_iterator::distance_to(enumerating_iterator const & other) const
```

Возвращает результат std::distance с аргументами other.m_iterator, m_iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает std::distance(other.m_iterator, m_iterator)
```

<a id="sym-1657492"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 96 · function

```
bool boost::geometry::util::enumerated_view::enumerating_iterator::equal(enumerating_iterator const & other) const
```

AST · строки 96–102

```
98 Возвращает m_begin == other.m_begin && m_end == other.m_end && m_iterator == other.m_iterator
```

<a id="sym-1657493"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 104 · function

```
void boost::geometry::util::enumerated_view::enumerating_iterator::increment()
```

AST · строки 104–107

```
106 Операция — ++m_iterator
```

<a id="sym-1657494"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 109 · function

```
void boost::geometry::util::enumerated_view::enumerating_iterator::decrement()
```

AST · строки 109–112

```
111 Операция — --m_iterator
```

<a id="sym-1657495"></a>

## boost::geometry::util::enumerated_view::enumerating_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 114 · function

```
void boost::geometry::util::enumerated_view::enumerating_iterator::advance(difference_type n)
```

Передаёт управление std::advance с аргументами m_iterator, n. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает std::advance(m_iterator, n)
```

<a id="sym-1657496"></a>

## boost::geometry::util::enumerated_view::enumerated_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 129 · function

```
boost::geometry::util::enumerated_view::enumerated_view(Range & range)
```

AST · строки 129–132

```
130 Инициализирует — : m_begin(range) , m_end(range, true)
132 Пустое тело функции.
```

<a id="sym-1657497"></a>

## boost::geometry::util::enumerated_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 134 · function

```
iterator boost::geometry::util::enumerated_view::begin() const
```

AST · строки 134–134

```
134 Возвращает m_begin
```

<a id="sym-1657498"></a>

## boost::geometry::util::enumerated_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 135 · function

```
iterator boost::geometry::util::enumerated_view::end() const
```

AST · строки 135–135

```
135 Возвращает m_end
```

<a id="sym-1657499"></a>

## boost::geometry::util::enumerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 144 · function

```
auto boost::geometry::util::enumerate(Range const & range)
```

AST · строки 144–147

```
146 Возвращает util::enumerated_view<Range const>(range)
```

<a id="sym-1657500"></a>

## boost::geometry::util::enumerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/enumerate_view.hpp, строка 151 · function

```
auto boost::geometry::util::enumerate(Range & range)
```

AST · строки 151–154

```
153 Возвращает util::enumerated_view<Range>(range)
```

<a id="sym-1657501"></a>

## boost::geometry::identity_view::identity_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/identity_view.hpp, строка 47 · function

```
boost::geometry::identity_view::identity_view(Range & r)
```

AST · строки 47–50

```
48 Инициализирует — : m_begin(boost::begin(r)) , m_end(boost::end(r))
50 Пустое тело функции.
```

<a id="sym-1657502"></a>

## boost::geometry::identity_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/identity_view.hpp, строка 52 · function

```
const_iterator boost::geometry::identity_view::begin() const
```

AST · строки 52–52

```
52 Возвращает m_begin
```

<a id="sym-1657503"></a>

## boost::geometry::identity_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/identity_view.hpp, строка 53 · function

```
const_iterator boost::geometry::identity_view::end() const
```

AST · строки 53–53

```
53 Возвращает m_end
```

<a id="sym-1657504"></a>

## boost::geometry::identity_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/identity_view.hpp, строка 55 · function

```
iterator boost::geometry::identity_view::begin()
```

AST · строки 55–55

```
55 Возвращает m_begin
```

<a id="sym-1657505"></a>

## boost::geometry::identity_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/identity_view.hpp, строка 56 · function

```
iterator boost::geometry::identity_view::end()
```

AST · строки 56–56

```
56 Возвращает m_end
```

<a id="sym-1657506"></a>

## boost::geometry::detail::clockwise_view::clockwise_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/reversible_view.hpp, строка 53 · function

```
boost::geometry::detail::clockwise_view::clockwise_view(Range & r)
```

AST · строки 53–55

```
54 Инициализирует — : identity_view<Range>(r)
55 Пустое тело функции.
```

<a id="sym-1657507"></a>

## boost::geometry::detail::clockwise_view::clockwise_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/reversible_view.hpp, строка 62 · function

```
boost::geometry::detail::clockwise_view::clockwise_view(Range & r)
```

AST · строки 62–64

```
63 Инициализирует — : boost::reversed_range<Range>(r)
64 Пустое тело функции.
```

<a id="sym-1657508"></a>

## boost::geometry::segment_view::segment_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/segment_view.hpp, строка 68 · function

```
boost::geometry::segment_view::segment_view(Segment const & segment)
```

AST · строки 68–72

```
70 Вызывает geometry::detail::assign_point_from_index<0>(segment, m_array[0])
71 Вызывает geometry::detail::assign_point_from_index<1>(segment, m_array[1])
```

<a id="sym-1657509"></a>

## boost::geometry::segment_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/segment_view.hpp, строка 74 · function

```
const_iterator boost::geometry::segment_view::begin() const
```

Возвращает результат m_array.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает m_array.begin()
```

<a id="sym-1657510"></a>

## boost::geometry::segment_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/views/segment_view.hpp, строка 75 · function

```
const_iterator boost::geometry::segment_view::end() const
```

Возвращает результат m_array.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает m_array.end()
```

<a id="sym-1657511"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/get_pointer.hpp, строка 20 · function

```
T * boost::get_pointer(T * p)
```

AST · строки 20–23

```
22 Возвращает p
```

<a id="sym-1657512"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/get_pointer.hpp, строка 48 · function

```
T * boost::get_pointer(std::auto_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает p.get()
```

<a id="sym-1657513"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/get_pointer.hpp, строка 62 · function

```
T * boost::get_pointer(std::unique_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает p.get()
```

<a id="sym-1657514"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/get_pointer.hpp, строка 67 · function

```
T * boost::get_pointer(std::shared_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает p.get()
```

<a id="sym-1657515"></a>

## boost::gil::binary_operation_obj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 92 · function

```
result_type boost::gil::binary_operation_obj::operator ()(const std::pair<const V1 *,const V2 * > & p) const
```

AST с фрагментами · строки 92–94

```
93 Возвращает apply(*p.first, *p.second, typename views_are_compatible<V1,V2>::type())
```

<a id="sym-1657516"></a>

## boost::gil::binary_operation_obj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 97 · function

```
result_type boost::gil::binary_operation_obj::operator ()(const V1 & v1,const V2 & v2) const
```

AST с фрагментами · строки 97–99

```
98 Возвращает apply(v1, v2, typename views_are_compatible<V1,V2>::type())
```

<a id="sym-1657517"></a>

## boost::gil::binary_operation_obj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 101 · function

```
result_type boost::gil::binary_operation_obj::operator ()(const error_t &) const
```

AST · строки 101–101

```
101 Выбрасывает исключение — throw std::bad_cast();
```

<a id="sym-1657518"></a>

## boost::gil::binary_operation_obj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 107 · function

```
result_type boost::gil::binary_operation_obj::apply(V1 const & v1,V2 const & v2,std::false_type) const
```

AST · строки 107–110

```
109 Возвращает ((const Derived*)this)->apply_incompatible(v1, v2)
```

<a id="sym-1657519"></a>

## boost::gil::binary_operation_obj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 115 · function

```
result_type boost::gil::binary_operation_obj::apply(V1 const & v1,V2 const & v2,std::true_type) const
```

AST · строки 115–118

```
117 Возвращает ((const Derived*)this)->apply_compatible(v1, v2)
```

<a id="sym-1657520"></a>

## boost::gil::binary_operation_obj::apply_incompatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 123 · function

```
result_type boost::gil::binary_operation_obj::apply_incompatible(V1 const &,V2 const &) const
```

AST · строки 123–126

```
125 Выбрасывает исключение — throw std::bad_cast();
```

<a id="sym-1657521"></a>

## std::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 145 · function

```
boost::gil::pixel<T,CS> * std::copy(boost::gil::pixel<T,CS> * first,boost::gil::pixel<T,CS> * last,boost::gil::pixel<T,CS> * dst)
```

AST · строки 145–153

```
151 Объявляет — auto p = std::copy((unsigned char*)first, (unsigned char*)last, (unsigned char*)dst);
152 Возвращает reinterpret_cast<boost::gil::pixel<T, CS>*>(p)
```

<a id="sym-1657522"></a>

## std::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 159 · function

```
boost::gil::pixel<T,CS> * std::copy(const boost::gil::pixel<T,CS> * first,const boost::gil::pixel<T,CS> * last,boost::gil::pixel<T,CS> * dst)
```

AST · строки 159–163

```
162 Возвращает (boost::gil::pixel<T,CS>*)std::copy((unsigned char*)first,(unsigned char*)last, (unsigned char*)dst)
```

<a id="sym-1657523"></a>

## boost::gil::detail::copy_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 169 · function

```
BOOST_FORCEINLINE I boost::gil::detail::copy_fn::operator ()(I first,I last,O dst) const
```

Возвращает результат std::copy с аргументами first,last,dst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает std::copy(first,last,dst)
```

<a id="sym-1657524"></a>

## std::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 178 · function

```
boost::gil::planar_pixel_iterator<IC2,CS> std::copy(boost::gil::planar_pixel_iterator<IC1,CS> first,boost::gil::planar_pixel_iterator<IC1,CS> last,boost::gil::planar_pixel_iterator<IC2,CS> dst)
```

AST · строки 178–183

```
180 Вызывает boost::gil::gil_function_requires<boost::gil::ChannelsCompatibleConcept<typename std::iterator_traits<IC1>::value_type,typename std::iterator_traits<IC2>::value_type>>()
181 Вызывает static_for_each(first,last,dst,boost::gil::detail::copy_fn<IC1,IC2>())
182 Возвращает dst+(last-first)
```

<a id="sym-1657525"></a>

## boost::gil::detail::copier_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 192 · function

```
BOOST_FORCEINLINE void boost::gil::detail::copier_n::operator ()(I src,typename std::iterator_traits<I>::difference_type n,O dst) const
```

Передаёт управление std::copy с аргументами src,src+n, dst. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает std::copy(src,src+n, dst)
```

<a id="sym-1657526"></a>

## boost::gil::detail::copier_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 199 · function

```
BOOST_FORCEINLINE void boost::gil::detail::copier_n::operator ()(iterator_from_2d<IL> src,diff_t n,O dst) const
```

AST · строки 199–210

```
200 Вызывает gil_function_requires<PixelLocatorConcept<IL>>()
201 Вызывает gil_function_requires<MutablePixelIteratorConcept<O>>()
202 Цикл с условием — while (n>0)
203   Объявляет — diff_t l=src.width()-src.x_pos();
204   Объявляет — diff_t numToCopy=(n<l ? n:l);
205   Вызывает detail::copy_n(src.x(), numToCopy, dst)
206   Обновляет dst операцией += с numToCopy
207   Обновляет src операцией += с numToCopy
208   Обновляет n операцией -= с numToCopy
```

<a id="sym-1657527"></a>

## boost::gil::detail::copier_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 217 · function

```
BOOST_FORCEINLINE void boost::gil::detail::copier_n::operator ()(I src,diff_t n,iterator_from_2d<OL> dst) const
```

AST · строки 217–228

```
218 Вызывает gil_function_requires<PixelIteratorConcept<I>>()
219 Вызывает gil_function_requires<MutablePixelLocatorConcept<OL>>()
220 Цикл с условием — while (n>0)
221   Объявляет — diff_t l=dst.width()-dst.x_pos();
222   Объявляет — diff_t numToCopy=(n<l ? n:l);
223   Вызывает detail::copy_n(src, numToCopy, dst.x())
224   Обновляет dst операцией += с numToCopy
225   Обновляет src операцией += с numToCopy
226   Обновляет n операцией -= с numToCopy
```

<a id="sym-1657528"></a>

## boost::gil::detail::copier_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 235 · function

```
BOOST_FORCEINLINE void boost::gil::detail::copier_n::operator ()(iterator_from_2d<IL> src,diff_t n,iterator_from_2d<OL> dst) const
```

AST · строки 235–251

```
236 Вызывает gil_function_requires<PixelLocatorConcept<IL>>()
237 Вызывает gil_function_requires<MutablePixelLocatorConcept<OL>>()
238 Если (src.x_pos()!=dst.x_pos() || src.width()!=dst.width())
239   Цикл с условием — while(n-->0)
240     Записывает в *dst++ значение *src++
243 Цикл с условием — while (n>0)
244   Объявляет — diff_t l=dst.width()-dst.x_pos();
245   Объявляет — diff_t numToCopy=(n<l ? n : l);
246   Вызывает detail::copy_n(src.x(), numToCopy, dst.x())
247   Обновляет dst операцией += с numToCopy
248   Обновляет src операцией += с numToCopy
249   Обновляет n операцией -= с numToCopy
```

<a id="sym-1657529"></a>

## boost::gil::detail::copy_with_2d_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 255 · function

```
DstIterator boost::gil::detail::copy_with_2d_iterators(SrcIterator first,SrcIterator last,DstIterator dst)
```

AST · строки 255–273

```
256 Операция — using src_x_iterator = typename SrcIterator::x_iterator;
257 Операция — using dst_x_iterator = typename DstIterator::x_iterator;
259 Объявляет — typename SrcIterator::difference_type n = last - first;
261 Если (first.is_1d_traversable())
262   Если (dst.is_1d_traversable())
263     Вызывает copier_n<src_x_iterator,dst_x_iterator>()(first.x(),n, dst.x())
264   Иначе
265     Вызывает copier_n<src_x_iterator,DstIterator >()(first.x(),n, dst)
266 Иначе
267   Если (dst.is_1d_traversable())
268     Вызывает copier_n<SrcIterator,dst_x_iterator>()(first,n, dst.x())
269   Иначе
270     Вызывает copier_n<SrcIterator,DstIterator>()(first,n,dst)
272 Возвращает dst+n
```

<a id="sym-1657530"></a>

## std::copy1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 281 · function

```
boost::gil::iterator_from_2d<OL> std::copy1(boost::gil::iterator_from_2d<IL> first,boost::gil::iterator_from_2d<IL> last,boost::gil::iterator_from_2d<OL> dst)
```

Возвращает результат boost::gil::detail::copy_with_2d_iterators с аргументами first,last,dst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает boost::gil::detail::copy_with_2d_iterators(first,last,dst)
```

<a id="sym-1657531"></a>

## boost::gil::copy_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 292 · function

```
BOOST_FORCEINLINE void boost::gil::copy_pixels(const View1 & src,const View2 & dst)
```

AST · строки 292–296

```
294 Вызывает BOOST_ASSERT(src.dimensions() == dst.dimensions())
295 Вызывает detail::copy_with_2d_iterators(src.begin(),src.end(),dst.begin())
```

<a id="sym-1657532"></a>

## boost::gil::detail::copy_and_convert_pixels_fn::copy_and_convert_pixels_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 316 · function

```
boost::gil::detail::copy_and_convert_pixels_fn::copy_and_convert_pixels_fn()
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-1657533"></a>

## boost::gil::detail::copy_and_convert_pixels_fn::copy_and_convert_pixels_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 317 · function

```
boost::gil::detail::copy_and_convert_pixels_fn::copy_and_convert_pixels_fn(CC cc_in)
```

AST · строки 317–317

```
317 Инициализирует — : _cc(cc_in)
317 Пустое тело функции.
```

<a id="sym-1657534"></a>

## boost::gil::detail::copy_and_convert_pixels_fn::apply_incompatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 320 · function

```
result_type boost::gil::detail::copy_and_convert_pixels_fn::apply_incompatible(const V1 & src,const V2 & dst) const
```

AST · строки 320–322

```
321 Вызывает copy_pixels(color_converted_view<typename V2::value_type>(src,_cc),dst)
```

<a id="sym-1657535"></a>

## boost::gil::detail::copy_and_convert_pixels_fn::apply_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 326 · function

```
result_type boost::gil::detail::copy_and_convert_pixels_fn::apply_compatible(const V1 & src,const V2 & dst) const
```

Передаёт управление copy_pixels с аргументами src,dst. Сам вызов записан как отдельная инструкция.

AST · строки 326–328

```
327 Вызывает copy_pixels(src,dst)
```

<a id="sym-1657536"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 335 · function

```
BOOST_FORCEINLINE void boost::gil::copy_and_convert_pixels(const V1 & src,const V2 & dst,CC cc)
```

AST · строки 335–338

```
336 Объявляет — detail::copy_and_convert_pixels_fn<CC> ccp(cc);
337 Вызывает ccp(src,dst)
```

<a id="sym-1657537"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 345 · function

```
BOOST_FORCEINLINE void boost::gil::copy_and_convert_pixels(const View1 & src,const View2 & dst)
```

AST · строки 345–348

```
346 Объявляет — detail::copy_and_convert_pixels_fn<default_color_converter> ccp;
347 Вызывает ccp(src,dst)
```

<a id="sym-1657538"></a>

## std::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 369 · function

```
void std::fill(boost::gil::iterator_from_2d<IL> first,boost::gil::iterator_from_2d<IL> last,const V & val)
```

AST · строки 369–383

```
370 Вызывает boost::gil::gil_function_requires<boost::gil::MutablePixelLocatorConcept<IL>>()
371 Если (first.is_1d_traversable())
372   Вызывает std::fill(first.x(), last.x(), val)
373 Иначе
375   Объявляет — std::ptrdiff_t n=last-first;
376   Цикл с условием — while (n>0)
377     Объявляет — std::ptrdiff_t numToDo=std::min<const std::ptrdiff_t>(n,(std::ptrdiff_t)(first.width()-first.x_pos()));
378     Вызывает std::fill_n(first.x(), numToDo, val)
379     Обновляет first операцией += с numToDo
380     Обновляет n операцией -= с numToDo
```

<a id="sym-1657539"></a>

## boost::gil::detail::std_fill_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 393 · function

```
void boost::gil::detail::std_fill_t::operator ()(It first,It last,const P & p_in)
```

Передаёт управление std::fill с аргументами first,last,p_in. Сам вызов записан как отдельная инструкция.

AST · строки 393–395

```
394 Вызывает std::fill(first,last,p_in)
```

<a id="sym-1657540"></a>

## boost::gil::detail::fill_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 401 · function

```
BOOST_FORCEINLINE void boost::gil::detail::fill_aux(It first,It last,P const & p,std::true_type)
```

AST · строки 401–404

```
403 Вызывает static_for_each(first, last, p, std_fill_t())
```

<a id="sym-1657541"></a>

## boost::gil::detail::fill_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 409 · function

```
BOOST_FORCEINLINE void boost::gil::detail::fill_aux(It first,It last,P const & p,std::false_type)
```

Передаёт управление std::fill с аргументами first, last, p. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает std::fill(first, last, p)
```

<a id="sym-1657542"></a>

## boost::gil::fill_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 420 · function

```
BOOST_FORCEINLINE void boost::gil::fill_pixels(View const & view,Value const & value)
```

AST · строки 420–433

```
422 Если (view.is_1d_traversable())
424   Вызывает detail::fill_aux( view.begin().x(), view.end().x(), value, is_planar<View>())
427 Иначе
429   Цикл — for (std::ptrdiff_t y = 0; y < view.height(); ++y)
430     Вызывает detail::fill_aux( view.row_begin(y), view.row_end(y), value, is_planar<View>())
```

<a id="sym-1657543"></a>

## boost::gil::detail::destruct_range_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 446 · function

```
BOOST_FORCEINLINE void boost::gil::detail::destruct_range_impl(Iterator first,Iterator last,typename std::enable_if<mp11::mp_and<std::is_pointer<Iterator>,mp11::mp_not<detail::is_trivially_destructible<typename std::iterator_traits<Iterator>::value_type>>>::value>::type * =0)
```

AST · строки 446–464

```
459 Цикл с условием — while (first != last)
461   Вызывает first->~value_t()
462   Операция — ++first
```

<a id="sym-1657544"></a>

## boost::gil::detail::destruct_range_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 468 · function

```
BOOST_FORCEINLINE void boost::gil::detail::destruct_range_impl(Iterator,Iterator,typename std::enable_if<mp11::mp_or<mp11::mp_not<std::is_pointer<Iterator>>,detail::is_trivially_destructible<typename std::iterator_traits<Iterator>::value_type>>::value>::type * =nullptr)
```

AST · строки 468–478

```
477 Пустое тело функции.
```

<a id="sym-1657545"></a>

## boost::gil::detail::destruct_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 482 · function

```
BOOST_FORCEINLINE void boost::gil::detail::destruct_range(Iterator first,Iterator last)
```

Передаёт управление destruct_range_impl с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает destruct_range_impl(first, last)
```

<a id="sym-1657546"></a>

## boost::gil::detail::std_destruct_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 490 · function

```
void boost::gil::detail::std_destruct_t::operator ()(Iterator first,Iterator last) const
```

Передаёт управление destruct_range с аргументами first,last. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает destruct_range(first,last)
```

<a id="sym-1657547"></a>

## boost::gil::detail::destruct_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 499 · function

```
BOOST_FORCEINLINE void boost::gil::detail::destruct_aux(It first,It last,std::true_type)
```

AST · строки 499–502

```
501 Вызывает static_for_each(first,last,std_destruct_t())
```

<a id="sym-1657548"></a>

## boost::gil::detail::destruct_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 507 · function

```
BOOST_FORCEINLINE void boost::gil::detail::destruct_aux(It first,It last,std::false_type)
```

Передаёт управление destruct_range с аргументами first,last. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает destruct_range(first,last)
```

<a id="sym-1657549"></a>

## boost::gil::destruct_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 518 · function

```
BOOST_FORCEINLINE void boost::gil::destruct_pixels(View const & view)
```

AST · строки 518–531

```
520 Если (view.is_1d_traversable())
522   Вызывает detail::destruct_aux( view.begin().x(), view.end().x(), is_planar<View>())
525 Иначе
527   Цикл — for (std::ptrdiff_t y = 0; y < view.height(); ++y)
528     Вызывает detail::destruct_aux( view.row_begin(y), view.row_end(y), is_planar<View>())
```

<a id="sym-1657550"></a>

## boost::gil::detail::uninitialized_fill_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 547 · function

```
BOOST_FORCEINLINE void boost::gil::detail::uninitialized_fill_aux(It first,It last,P const & p,std::true_type)
```

AST · строки 547–569

```
549 Объявляет — std::size_t channel = 0;
550 Защищённый блок — try
552   Операция — using pixel_t = typename std::iterator_traits<It>::value_type;
553   Цикл с условием — while (channel < num_channels<pixel_t>::value)
555     Вызывает std::uninitialized_fill( dynamic_at_c(first,channel), dynamic_at_c(last,channel), dynamic_at_c(p,channel))
560     Операция — ++channel
563   Обработчик исключения — catch (...)
565     Цикл — for (std::size_t c = 0; c < channel; ++c)
566       Вызывает destruct_range(dynamic_at_c(first, c), dynamic_at_c(last, c))
567     Выбрасывает исключение — throw;
```

<a id="sym-1657551"></a>

## boost::gil::detail::uninitialized_fill_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 575 · function

```
BOOST_FORCEINLINE void boost::gil::detail::uninitialized_fill_aux(It first,It last,P const & p,std::false_type)
```

Передаёт управление std::uninitialized_fill с аргументами first,last,p. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает std::uninitialized_fill(first,last,p)
```

<a id="sym-1657552"></a>

## boost::gil::uninitialized_fill_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 587 · function

```
void boost::gil::uninitialized_fill_pixels(const View & view,const Value & val)
```

AST · строки 587–603

```
588 Если (view.is_1d_traversable())
589   Вызывает detail::uninitialized_fill_aux(view.begin().x(), view.end().x(), val,is_planar<View>())
591 Иначе
592   Объявляет — typename View::y_coord_t y = 0;
593   Защищённый блок — try
594     Цикл — for (y=0; y<view.height(); ++y)
595       Вызывает detail::uninitialized_fill_aux(view.row_begin(y),view.row_end(y), val,is_planar<View>())
597     Обработчик исключения — catch(...)
598       Цикл — for (typename View::y_coord_t y0=0; y0<y; ++y0)
599         Вызывает detail::destruct_aux(view.row_begin(y0),view.row_end(y0), is_planar<View>())
600       Выбрасывает исключение — throw;
```

<a id="sym-1657553"></a>

## boost::gil::detail::default_construct_range_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 615 · function

```
BOOST_FORCEINLINE void boost::gil::detail::default_construct_range_impl(It first,It last,std::true_type)
```

AST · строки 615–632

```
617 Объявляет — It first1 = first;
618 Защищённый блок — try
620   Операция — using value_t = typename std::iterator_traits<It>::value_type;
621   Цикл с условием — while (first != last)
623     Операция — new (first) value_t()
624     Операция — ++first
627   Обработчик исключения — catch (...)
629     Вызывает destruct_range(first1, first)
630     Выбрасывает исключение — throw;
```

<a id="sym-1657554"></a>

## boost::gil::detail::default_construct_range_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 636 · function

```
BOOST_FORCEINLINE void boost::gil::detail::default_construct_range_impl(It,It,std::false_type)
```

AST · строки 636–636

```
636 Пустое тело функции.
```

<a id="sym-1657555"></a>

## boost::gil::detail::default_construct_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 640 · function

```
BOOST_FORCEINLINE void boost::gil::detail::default_construct_range(It first,It last)
```

AST с фрагментами · строки 640–643

```
642 Фрагмент с неоднозначным синтаксисом — default_construct_range_impl(first, last, typename std::is_pointer<It>::type())
642 Операция — ;
```

<a id="sym-1657556"></a>

## boost::gil::detail::default_construct_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 648 · function

```
BOOST_FORCEINLINE void boost::gil::detail::default_construct_aux(It first,It last,std::true_type)
```

AST · строки 648–666

```
650 Объявляет — std::size_t channel = 0;
651 Защищённый блок — try
653   Операция — using pixel_t = typename std::iterator_traits<It>::value_type;
654   Цикл с условием — while (channel < num_channels<pixel_t>::value)
656     Вызывает default_construct_range(dynamic_at_c(first, channel), dynamic_at_c(last, channel))
657     Операция — ++channel
660   Обработчик исключения — catch (...)
662     Цикл — for (std::size_t c = 0; c < channel; ++c)
663       Вызывает destruct_range(dynamic_at_c(first, c), dynamic_at_c(last, c))
664     Выбрасывает исключение — throw;
```

<a id="sym-1657557"></a>

## boost::gil::detail::default_construct_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 671 · function

```
BOOST_FORCEINLINE void boost::gil::detail::default_construct_aux(It first,It last,std::false_type)
```

Передаёт управление default_construct_range с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает default_construct_range(first, last)
```

<a id="sym-1657558"></a>

## boost::gil::detail::default_construct_pixels_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 688 · function

```
BOOST_FORCEINLINE void boost::gil::detail::default_construct_pixels_impl(View const & view,std::enable_if<!IsTriviallyConstructible> * =nullptr)
```

AST · строки 688–715

```
692 Если (view.is_1d_traversable())
694   Вызывает detail::default_construct_aux( view.begin().x(), view.end().x(), is_planar<View>())
697 Иначе
699   Объявляет — typename View::y_coord_t y = 0;
700   Защищённый блок — try
702     Цикл — for( y = 0; y < view.height(); ++y )
703       Вызывает detail::default_construct_aux( view.row_begin(y), view.row_end(y), is_planar<View>())
706     Обработчик исключения — catch(...)
708       Цикл — for (typename View::y_coord_t y0 = 0; y0 < y; ++y0 )
709         Вызывает detail::destruct_aux( view.row_begin(y0), view.row_end(y0), is_planar<View>())
712       Выбрасывает исключение — throw;
```

<a id="sym-1657559"></a>

## boost::gil::default_construct_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 724 · function

```
void boost::gil::default_construct_pixels(View const & view)
```

AST · строки 724–735

```
726 Вызывает detail::default_construct_pixels_impl < View, detail::has_trivial_pixel_constructor < View, is_planar<View>::value >::value >(view)
```

<a id="sym-1657560"></a>

## boost::gil::detail::uninitialized_copy_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 773 · function

```
BOOST_FORCEINLINE void boost::gil::detail::uninitialized_copy_aux(It1 first1,It1 last1,It2 first2,It2 last2,planar_to_planar_type)
```

AST · строки 773–795

```
775 Объявляет — std::size_t channel=0;
776 Защищённый блок — try
777   Операция — using pixel_t = typename std::iterator_traits<It1>::value_type;
778   Цикл с условием — while (channel < num_channels<pixel_t>::value)
780     Вызывает std::uninitialized_copy( dynamic_at_c(first1, channel), dynamic_at_c(last1, channel), dynamic_at_c(first2, channel))
784     Операция — ++channel
787   Обработчик исключения — catch (...)
789     Объявляет — It2 last2 = first2;
790     Вызывает std::advance(last2, std::distance(first1, last1))
791     Цикл — for (std::size_t c = 0; c < channel; ++c)
792       Вызывает destruct_range(dynamic_at_c(first2, c), dynamic_at_c(last2, c))
793     Выбрасывает исключение — throw;
```

<a id="sym-1657561"></a>

## boost::gil::detail::uninitialized_copy_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 800 · function

```
BOOST_FORCEINLINE void boost::gil::detail::uninitialized_copy_aux(It1 first1,It1 last1,It2 first2,It2,mixed_to_interleaved_type)
```

Передаёт управление std::uninitialized_copy с аргументами first1, last1, first2. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает std::uninitialized_copy(first1, last1, first2)
```

<a id="sym-1657562"></a>

## boost::gil::detail::uninitialized_copy_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 808 · function

```
BOOST_FORCEINLINE void boost::gil::detail::uninitialized_copy_aux(It1 first1,It1,It2 first2,It2 last2,interleaved_to_planar_type)
```

AST · строки 808–815

```
811 Вызывает default_construct_aux(first2, last2, std::true_type())
813 Объявляет — typename It2::difference_type n = last2 - first2;
814 Вызывает copier_n<It1,It2>()(first1, n, first2)
```

<a id="sym-1657563"></a>

## boost::gil::uninitialized_copy_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 823 · function

```
void boost::gil::uninitialized_copy_pixels(View1 const & view1,View2 const & view2)
```

AST · строки 823–861

```
825 Операция — using copy_planarity_condition = detail::copy_planarity_condition;
826 Операция — using copy_planarity_condition_type = std::integral_constant < copy_planarity_condition, !is_planar<View2>::value ? copy_planarity_condition::mixed_to_interleaved : (is_planar<View1>::value ? copy_planarity_condition::planar_to_planar : copy_planarity_condition::interleaved_to_planar) >;
836 Вызывает BOOST_ASSERT(view1.dimensions() == view2.dimensions())
838 Если (view1.is_1d_traversable() && view2.is_1d_traversable())
840   Вызывает detail::uninitialized_copy_aux( view1.begin().x(), view1.end().x(), view2.begin().x(), view2.end().x(), copy_planarity_condition_type())
844 Иначе
846   Объявляет — typename View1::y_coord_t y = 0;
847   Защищённый блок — try
849     Цикл — for (y = 0; y < view1.height(); ++y)
850       Вызывает detail::uninitialized_copy_aux( view1.row_begin(y), view1.row_end(y), view2.row_begin(y), view2.row_end(y), copy_planarity_condition_type())
854     Обработчик исключения — catch(...)
856       Цикл — for (typename View1::y_coord_t y0 = 0; y0 < y; ++y0)
857         Вызывает detail::destruct_aux(view2.row_begin(y0), view2.row_end(y0), is_planar<View2>())
858       Выбрасывает исключение — throw;
```

<a id="sym-1657564"></a>

## boost::gil::for_each_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 878 · function

```
F boost::gil::for_each_pixel(View const & view,F fun)
```

AST · строки 878–891

```
880 Если (view.is_1d_traversable())
882   Возвращает std::for_each(view.begin().x(), view.end().x(), fun)
884 Иначе
886   Цикл — for (std::ptrdiff_t y = 0; y < view.height(); ++y)
887     Цикл — for (auto begin = view.row_begin(y), end = view.row_end(y); begin != end; ++begin)
888       Вызывает fun(*begin)
889   Возвращает fun
```

<a id="sym-1657565"></a>

## boost::gil::for_each_pixel_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 899 · function

```
F boost::gil::for_each_pixel_position(View const & view,F fun)
```

AST · строки 899–909

```
901 Объявляет — typename View::xy_locator loc = view.xy_at(0, 0);
902 Цикл — for (std::ptrdiff_t y = 0; y < view.height(); ++y)
904   Цикл — for (std::ptrdiff_t x = 0; x < view.width(); ++x, ++loc.x())
905     Вызывает fun(loc)
906   Обновляет loc.x() операцией -= с view.width()
906   Операция — ++loc.y()
908 Возвращает fun
```

<a id="sym-1657566"></a>

## boost::gil::generate_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 922 · function

```
void boost::gil::generate_pixels(View const & view,F fun)
```

AST · строки 922–933

```
924 Если (view.is_1d_traversable())
926   Вызывает std::generate(view.begin().x(), view.end().x(), fun)
928 Иначе
930   Цикл — for (std::ptrdiff_t y = 0; y < view.height(); ++y)
931     Вызывает std::generate(view.row_begin(y), view.row_end(y), fun)
```

<a id="sym-1657567"></a>

## boost::gil::equal_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 945 · prototype

```
BOOST_FORCEINLINE bool boost::gil::equal_n(I1 i1,std::ptrdiff_t n,I2 i2)
```

[Разбор связанной реализации](symbols-1658.md#sym-1657574)

<a id="sym-1657568"></a>

## boost::gil::detail::equal_n_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 953 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::equal_n_fn::operator ()(I1 i1,std::ptrdiff_t n,I2 i2) const
```

Возвращает результат std::equal с аргументами i1, i1 + n, i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–956

```
955 Возвращает std::equal(i1, i1 + n, i2)
```

<a id="sym-1657569"></a>

## boost::gil::detail::pixel::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 965 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::pixel::operator ()(pixel<T,CS> const * i1,std::ptrdiff_t n,pixel<T,CS> const * i2) const
```

AST · строки 965–968

```
967 Возвращает memcmp(i1, i2, n * sizeof(pixel<T, CS>)) == 0
```

<a id="sym-1657570"></a>

## boost::gil::detail::equal_n_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 983 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::equal_n_fn::operator ()(planar_pixel_iterator<IC,CS> const i1,std::ptrdiff_t n,planar_pixel_iterator<IC,CS> const i2) const
```

AST · строки 983–993

```
986 Объявляет — constexpr std::ptrdiff_t byte_size = n * sizeof(typename std::iterator_traits<IC>::value_type);
987 Цикл — for (std::ptrdiff_t i = 0; i < mp11::mp_size<CS>::value; ++i)
989   Если (memcmp(dynamic_at_c(i1, i), dynamic_at_c(i2, i), byte_size) != 0)
990     Возвращает false
992 Возвращает true
```

<a id="sym-1657571"></a>

## boost::gil::detail::equal_n_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1003 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::equal_n_fn::operator ()(boost::gil::iterator_from_2d<Loc> i1,std::ptrdiff_t n,It i2) const
```

AST · строки 1003–1017

```
1005 Вызывает gil_function_requires<boost::gil::PixelLocatorConcept<Loc>>()
1006 Вызывает gil_function_requires<boost::gil::PixelIteratorConcept<It>>()
1007 Цикл с условием — while (n > 0)
1009   Объявляет — std::ptrdiff_t const num = std::min<std::ptrdiff_t>(n, i1.width() - i1.x_pos());
1010   Если (!equal_n(i1.x(), num, i2))
1011     Возвращает false
1012   Обновляет i1 операцией += с num
1013   Обновляет i2 операцией += с num
1014   Обновляет n операцией -= с num
1016 Возвращает true
```

<a id="sym-1657572"></a>

## boost::gil::detail::equal_n_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1027 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::equal_n_fn::operator ()(It i1,std::ptrdiff_t n,boost::gil::iterator_from_2d<Loc> i2) const
```

AST · строки 1027–1041

```
1029 Вызывает gil_function_requires<boost::gil::PixelIteratorConcept<It>>()
1030 Вызывает gil_function_requires<boost::gil::PixelLocatorConcept<Loc>>()
1031 Цикл с условием — while (n > 0)
1033   Объявляет — std::ptrdiff_t const num = std::min<std::ptrdiff_t>(n, i2.width() - i2.x_pos());
1034   Если (!equal_n(i1, num, i2.x()))
1035     Возвращает false
1036   Обновляет i1 операцией += с num
1037   Обновляет i2 операцией += с num
1038   Обновляет n операцией -= с num
1040 Возвращает true
```

<a id="sym-1657573"></a>

## boost::gil::detail::equal_n_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1047 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::equal_n_fn::operator ()(boost::gil::iterator_from_2d<Loc1> i1,std::ptrdiff_t n,boost::gil::iterator_from_2d<Loc2> i2) const
```

AST · строки 1047–1064

```
1048 Вызывает gil_function_requires<boost::gil::PixelLocatorConcept<Loc1>>()
1049 Вызывает gil_function_requires<boost::gil::PixelLocatorConcept<Loc2>>()
1050 Если (i1.x_pos()!=i2.x_pos() || i1.width()!=i2.width())
1051   Цикл с условием — while(n-->0)
1052     Если (*i1++!=*i2++)
1052       Возвращает false
1055 Цикл с условием — while (n>0)
1056   Объявляет — std::ptrdiff_t num=std::min<const std::ptrdiff_t>(n,i2.width()-i2.x_pos());
1057   Если (!equal_n(i1.x(), num, i2.x()))
1058     Возвращает false
1059   Обновляет i1 операцией += с num
1060   Обновляет i2 операцией += с num
1061   Обновляет n операцией -= с num
1063 Возвращает true
```

<a id="sym-1657574"></a>

## boost::gil::equal_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1069 · function

```
BOOST_FORCEINLINE bool boost::gil::equal_n(I1 i1,std::ptrdiff_t n,I2 i2)
```

AST · строки 1069–1071

```
1070 Возвращает detail::equal_n_fn<I1,I2>()(i1,n,i2)
```

<a id="sym-1657575"></a>

## std::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1087 · function

```
BOOST_FORCEINLINE bool std::equal(boost::gil::iterator_from_2d<Loc1> first,boost::gil::iterator_from_2d<Loc1> last,boost::gil::iterator_from_2d<Loc2> first2)
```

AST · строки 1087–1102

```
1088 Вызывает boost::gil::gil_function_requires<boost::gil::PixelLocatorConcept<Loc1>>()
1089 Вызывает boost::gil::gil_function_requires<boost::gil::PixelLocatorConcept<Loc2>>()
1090 Объявляет — std::ptrdiff_t n=last-first;
1091 Если (first.is_1d_traversable())
1092   Если (first2.is_1d_traversable())
1093     Возвращает boost::gil::detail::equal_n_fn<typename Loc1::x_iterator,typename Loc2::x_iterator>()(first.x(),n, first2.x())
1094   Иначе
1095     Возвращает boost::gil::detail::equal_n_fn<typename Loc1::x_iterator,boost::gil::iterator_from_2d<Loc2>>()(first.x(),n, first2)
1096 Иначе
1097   Если (first2.is_1d_traversable())
1098     Возвращает boost::gil::detail::equal_n_fn<boost::gil::iterator_from_2d<Loc1>,typename Loc2::x_iterator>()(first,n, first2.x())
1099   Иначе
1100     Возвращает boost::gil::detail::equal_n_fn<boost::gil::iterator_from_2d<Loc1>,boost::gil::iterator_from_2d<Loc2>>()(first,n,first2)
```

<a id="sym-1657576"></a>

## boost::gil::equal_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1109 · function

```
BOOST_FORCEINLINE bool boost::gil::equal_pixels(const View1 & v1,const View2 & v2)
```

AST · строки 1109–1112

```
1110 Вызывает BOOST_ASSERT(v1.dimensions() == v2.dimensions())
1111 Возвращает std::equal(v1.begin(),v1.end(),v2.begin())
```

<a id="sym-1657577"></a>

## boost::gil::transform_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1127 · function

```
BOOST_FORCEINLINE F boost::gil::transform_pixels(const View1 & src,const View2 & dst,F fun)
```

AST · строки 1127–1136

```
1128 Вызывает BOOST_ASSERT(src.dimensions() == dst.dimensions())
1129 Цикл — for (std::ptrdiff_t y=0; y<src.height(); ++y)
1130   Объявляет — typename View1::x_iterator srcIt=src.row_begin(y);
1131   Объявляет — typename View2::x_iterator dstIt=dst.row_begin(y);
1132   Цикл — for (std::ptrdiff_t x=0; x<src.width(); ++x)
1133     Записывает в dstIt[x] значение fun(srcIt[x])
1135 Возвращает fun
```

<a id="sym-1657578"></a>

## boost::gil::transform_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1141 · function

```
BOOST_FORCEINLINE F boost::gil::transform_pixels(const View1 & src1,const View2 & src2,const View3 & dst,F fun)
```

AST · строки 1141–1150

```
1142 Цикл — for (std::ptrdiff_t y=0; y<dst.height(); ++y)
1143   Объявляет — typename View1::x_iterator srcIt1=src1.row_begin(y);
1144   Объявляет — typename View2::x_iterator srcIt2=src2.row_begin(y);
1145   Объявляет — typename View3::x_iterator dstIt=dst.row_begin(y);
1146   Цикл — for (std::ptrdiff_t x=0; x<dst.width(); ++x)
1147     Записывает в dstIt[x] значение fun(srcIt1[x],srcIt2[x])
1149 Возвращает fun
```

<a id="sym-1657579"></a>

## boost::gil::transform_pixel_positions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1159 · function

```
BOOST_FORCEINLINE F boost::gil::transform_pixel_positions(const View1 & src,const View2 & dst,F fun)
```

AST · строки 1159–1169

```
1160 Вызывает BOOST_ASSERT(src.dimensions() == dst.dimensions())
1161 Объявляет — typename View1::xy_locator loc=src.xy_at(0,0);
1162 Цикл — for (std::ptrdiff_t y=0; y<src.height(); ++y)
1163   Объявляет — typename View2::x_iterator dstIt=dst.row_begin(y);
1164   Цикл — for (std::ptrdiff_t x=0; x<src.width(); ++x, ++loc.x())
1165     Записывает в dstIt[x] значение fun(loc)
1166   Обновляет loc.x() операцией -= с src.width()
1166   Операция — ++loc.y()
1168 Возвращает fun
```

<a id="sym-1657580"></a>

## boost::gil::transform_pixel_positions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1174 · function

```
BOOST_FORCEINLINE F boost::gil::transform_pixel_positions(const View1 & src1,const View2 & src2,const View3 & dst,F fun)
```

AST · строки 1174–1187

```
1175 Вызывает BOOST_ASSERT(src1.dimensions() == dst.dimensions())
1176 Вызывает BOOST_ASSERT(src2.dimensions() == dst.dimensions())
1177 Объявляет — typename View1::xy_locator loc1=src1.xy_at(0,0);
1178 Объявляет — typename View2::xy_locator loc2=src2.xy_at(0,0);
1179 Цикл — for (std::ptrdiff_t y=0; y<src1.height(); ++y)
1180   Объявляет — typename View3::x_iterator dstIt=dst.row_begin(y);
1181   Цикл — for (std::ptrdiff_t x=0; x<src1.width(); ++x, ++loc1.x(), ++loc2.x())
1182     Записывает в dstIt[x] значение fun(loc1,loc2)
1183   Обновляет loc1.x() операцией -= с src1.width()
1183   Операция — ++loc1.y()
1184   Обновляет loc2.x() операцией -= с src2.width()
1184   Операция — ++loc2.y()
1186 Возвращает fun
```

<a id="sym-1657581"></a>

## boost::gil::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1201 · function

```
BinaryFunction boost::gil::for_each(Iterator1 first1,Iterator1 last1,Iterator2 first2,BinaryFunction f)
```

AST · строки 1201–1206

```
1203 Цикл с условием — while (first1 != last1)
1204   Вызывает f(*first1++, *first2++)
1205 Возвращает f
```

<a id="sym-1657582"></a>

## boost::gil::assign_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1210 · function

```
DstIterator boost::gil::assign_pixels(SrcIterator src,SrcIterator src_end,DstIterator dst)
```

AST · строки 1210–1219

```
1212 Вызывает for_each(src, src_end, dst, pixel_assigns_t < typename pixel_proxy<typename std::iterator_traits<SrcIterator>::value_type>::type, typename pixel_proxy<typename std::iterator_traits<DstIterator>::value_type>::type >())
1218 Возвращает dst + (src_end - src)
```

<a id="sym-1657583"></a>

## boost::gil::detail::inner_product_k_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1234 · function

```
T boost::gil::detail::inner_product_k_t::apply(InputIterator1 first1,InputIterator2 first2,T init,BinaryOperation1 binary_op1,BinaryOperation2 binary_op2)
```

AST · строки 1234–1243

```
1240 Записывает в init значение binary_op1(init, binary_op2(*first1, *first2))
1241 Возвращает inner_product_k_t<Size - 1>::template apply( first1 + 1, first2 + 1, init, binary_op1, binary_op2)
```

<a id="sym-1657584"></a>

## boost::gil::detail::inner_product_k_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1257 · function

```
T boost::gil::detail::inner_product_k_t::apply(InputIterator1 first1,InputIterator2 first2,T init,BinaryOperation1 binary_op1,BinaryOperation2 binary_op2)
```

AST · строки 1257–1265

```
1264 Возвращает init
```

<a id="sym-1657585"></a>

## boost::gil::inner_product_k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1281 · function

```
BOOST_FORCEINLINE T boost::gil::inner_product_k(InputIterator1 first1,InputIterator2 first2,T init,BinaryOperation1 binary_op1,BinaryOperation2 binary_op2)
```

AST · строки 1281–1290

```
1288 Возвращает detail::inner_product_k_t<Size>::template apply( first1, first2, init, binary_op1, binary_op2)
```

<a id="sym-1657586"></a>

## boost::gil::correlate_pixels_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1302 · function

```
DstIterator boost::gil::correlate_pixels_n(SrcIterator src_begin,SrcIterator src_end,KernelIterator kernel_begin,Size kernel_size,DstIterator dst_begin)
```

AST · строки 1302–1338

```
1310 Операция — using src_pixel_ref_t = typename pixel_proxy < typename std::iterator_traits<SrcIterator>::value_type >::type;
1314 Операция — using dst_pixel_ref_t = typename pixel_proxy < typename std::iterator_traits<DstIterator>::value_type >::type;
1318 Операция — using kernel_value_t = typename std::iterator_traits<KernelIterator>::value_type;
1320 Объявляет — PixelAccum accum_zero;
1321 Вызывает pixel_zeros_t<PixelAccum>()(accum_zero)
1322 Цикл с условием — while (src_begin != src_end)
1324   Вызывает pixel_assigns_t<PixelAccum, dst_pixel_ref_t>()( std::inner_product( src_begin, src_begin + kernel_size, kernel_begin, accum_zero, pixel_plus_t<PixelAccum, PixelAccum, PixelAccum>(), pixel_multiplies_scalar_t<src_pixel_ref_t, kernel_value_t, PixelAccum>()), *dst_begin)
1334   Операция — ++src_begin
1335   Операция — ++dst_begin
1337 Возвращает dst_begin
```

<a id="sym-1657587"></a>

## boost::gil::correlate_pixels_k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1350 · function

```
DstIterator boost::gil::correlate_pixels_k(SrcIterator src_begin,SrcIterator src_end,KernelIterator kernel_begin,DstIterator dst_begin)
```

AST · строки 1350–1384

```
1357 Операция — using src_pixel_ref_t = typename pixel_proxy < typename std::iterator_traits<SrcIterator>::value_type >::type;
1361 Операция — using dst_pixel_ref_t = typename pixel_proxy < typename std::iterator_traits<DstIterator>::value_type >::type;
1365 Операция — using kernel_type = typename std::iterator_traits<KernelIterator>::value_type;
1367 Объявляет — PixelAccum accum_zero;
1368 Вызывает pixel_zeros_t<PixelAccum>()(accum_zero)
1369 Цикл с условием — while (src_begin != src_end)
1371   Вызывает pixel_assigns_t<PixelAccum, dst_pixel_ref_t>()( inner_product_k<Size>( src_begin, kernel_begin, accum_zero, pixel_plus_t<PixelAccum, PixelAccum, PixelAccum>(), pixel_multiplies_scalar_t<src_pixel_ref_t, kernel_type, PixelAccum>()), *dst_begin)
1380   Операция — ++src_begin
1381   Операция — ++dst_begin
1383 Возвращает dst_begin
```

<a id="sym-1657588"></a>

## boost::gil::view_multiplies_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1392 · function

```
void boost::gil::view_multiplies_scalar(SrcView const & src_view,Scalar const & scalar,DstView const & dst_view)
```

AST · строки 1392–1416

```
1394 Операция — static_assert(std::is_scalar<Scalar>::value, "Scalar is not scalar");
1395 Вызывает BOOST_ASSERT(src_view.dimensions() == dst_view.dimensions())
1396 Операция — using src_pixel_ref_t = typename pixel_proxy<typename SrcView::value_type>::type;
1397 Операция — using dst_pixel_ref_t = typename pixel_proxy<typename DstView::value_type>::type;
1398 Операция — using y_coord_t = typename SrcView::y_coord_t;
1400 Объявляет — y_coord_t const height = src_view.height();
1401 Цикл — for (y_coord_t y = 0; y < height; ++y)
1403   Объявляет — typename SrcView::x_iterator it_src = src_view.row_begin(y);
1404   Объявляет — typename DstView::x_iterator it_dst = dst_view.row_begin(y);
1405   Объявляет — typename SrcView::x_iterator it_src_end = src_view.row_end(y);
1406   Цикл с условием — while (it_src != it_src_end)
1408     Вызывает pixel_assigns_t<PixelAccum, dst_pixel_ref_t>()( pixel_multiplies_scalar_t<src_pixel_ref_t, Scalar, PixelAccum>()(*it_src, scalar), *it_dst)
1412     Операция — ++it_src
1413     Операция — ++it_dst
```

<a id="sym-1657589"></a>

## boost::gil::detail::extend_row_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1434 · function

```
void boost::gil::detail::extend_row_impl(SrcView const & src_view,RltView result_view,std::size_t extend_count,boundary_option option)
```

AST · строки 1434–1512

```
1440 Объявляет — std::ptrdiff_t extend_count_ = static_cast<std::ptrdiff_t>(extend_count);
1442 Если (option == boundary_option::extend_constant)
1444   Цикл — for (std::ptrdiff_t i = 0; i < result_view.height(); i++)
1446     Если (i >= extend_count_ && i < extend_count_ + src_view.height())
1448       Вызывает assign_pixels( src_view.row_begin(i - extend_count_), src_view.row_end(i - extend_count_), result_view.row_begin(i) )
1454     Иначе
1454       Если (i < extend_count_)
1456         Вызывает assign_pixels(src_view.row_begin(0), src_view.row_end(0), result_view.row_begin(i))
1458       Иначе
1460         Вызывает assign_pixels( src_view.row_begin(src_view.height() - 1), src_view.row_end(src_view.height() - 1), result_view.row_begin(i) )
1469 Иначе
1469   Если (option == boundary_option::extend_zero)
1471     Объявляет — typename SrcView::value_type acc_zero;
1472     Вызывает pixel_zeros_t<typename SrcView::value_type>()(acc_zero)
1474     Цикл — for (std::ptrdiff_t i = 0; i < result_view.height(); i++)
1476       Если (i >= extend_count_ && i < extend_count_ + src_view.height())
1478         Вызывает assign_pixels( src_view.row_begin(i - extend_count_), src_view.row_end(i - extend_count_), result_view.row_begin(i) )
1484       Иначе
1486         Вызывает std::fill_n(result_view.row_begin(i), result_view.width(), acc_zero)
1490   Иначе
1490     Если (option == boundary_option::extend_padded)
1492       Объявляет — auto original_view = subimage_view( src_view, 0, -extend_count, src_view.width(), src_view.height() + (2 * extend_count) );
1499       Цикл — for (std::ptrdiff_t i = 0; i < result_view.height(); i++)
1501         Вызывает assign_pixels( original_view.row_begin(i), original_view.row_end(i), result_view.row_begin(i) )
1508     Иначе
1510       Вызывает BOOST_ASSERT_MSG(false, "Invalid boundary option")
```

<a id="sym-1657590"></a>

## boost::gil::extend_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1524 · function

```
gil::image<typename SrcView::value_type> boost::gil::extend_row(SrcView const & src_view,std::size_t extend_count,boundary_option option)
```

AST · строки 1524–1536

```
1530 Объявляет — typename gil::image<typename SrcView::value_type> result_img(src_view.width(), src_view.height() + (2 * extend_count));
1533 Объявляет — auto result_view = view(result_img);
1534 Вызывает detail::extend_row_impl(src_view, result_view, extend_count, option)
1535 Возвращает result_img
```

<a id="sym-1657591"></a>

## boost::gil::extend_col

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1546 · function

```
gil::image<typename SrcView::value_type> boost::gil::extend_col(SrcView const & src_view,std::size_t extend_count,boundary_option option)
```

AST · строки 1546–1560

```
1552 Объявляет — auto src_view_rotate = rotated90cw_view(src_view);
1554 Объявляет — typename gil::image<typename SrcView::value_type> result_img(src_view.width() + (2 * extend_count), src_view.height());
1557 Объявляет — auto result_view = rotated90cw_view(view(result_img));
1558 Вызывает detail::extend_row_impl(src_view_rotate, result_view, extend_count, option)
1559 Возвращает result_img
```

<a id="sym-1657592"></a>

## boost::gil::extend_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/algorithm.hpp, строка 1569 · function

```
gil::image<typename SrcView::value_type> boost::gil::extend_boundary(SrcView const & src_view,std::size_t extend_count,boundary_option option)
```

AST · строки 1569–1603

```
1575 Если (option == boundary_option::extend_padded)
1577   Объявляет — typename gil::image<typename SrcView::value_type> result_img(src_view.width()+(2 * extend_count), src_view.height()+(2 * extend_count));
1579   Объявляет — typename gil::image<typename SrcView::value_type>::view_t result_view = view(result_img);
1581   Объявляет — auto original_view = subimage_view( src_view, -extend_count, -extend_count, src_view.width() + (2 * extend_count), src_view.height() + (2 * extend_count) );
1589   Цикл — for (std::ptrdiff_t i = 0; i < result_view.height(); i++)
1591     Вызывает assign_pixels( original_view.row_begin(i), original_view.row_end(i), result_view.row_begin(i) )
1598   Возвращает result_img
1601 Объявляет — auto auxilary_img = extend_col(src_view, extend_count, option);
1602 Возвращает extend_row(view(auxilary_img), extend_count, option)
```

<a id="sym-1657593"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 55 · function

```
boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1657594"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 56 · function

```
boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator(const bit_aligned_pixel_iterator & p)
```

AST · строки 56–56

```
56 Инициализирует — : _bit_range(p._bit_range)
56 Пустое тело функции.
```

<a id="sym-1657595"></a>

## boost::gil::bit_aligned_pixel_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 57 · function

```
bit_aligned_pixel_iterator & boost::gil::bit_aligned_pixel_iterator::operator =(const bit_aligned_pixel_iterator & p)
```

Границы Ctags · строки 57–57

```
57 Записывает в _bit_range значение p._bit_range
57 Возвращает *this
```

<a id="sym-1657596"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 59 · function

```
boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator(const bit_aligned_pixel_iterator<Ref> & p)
```

AST · строки 59–59

```
59 Инициализирует — : _bit_range(p._bit_range)
59 Пустое тело функции.
```

<a id="sym-1657597"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 61 · function

```
boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator(reference * ref)
```

AST · строки 61–61

```
61 Инициализирует — : _bit_range(ref->bit_range())
61 Пустое тело функции.
```

<a id="sym-1657598"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 62 · function

```
boost::gil::bit_aligned_pixel_iterator::bit_aligned_pixel_iterator(typename bit_range_t::byte_t * data,int bit_offset=0)
```

AST · строки 62–62

```
62 Инициализирует — : _bit_range(data,bit_offset)
62 Пустое тело функции.
```

<a id="sym-1657599"></a>

## boost::gil::bit_aligned_pixel_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 66 · function

```
reference boost::gil::bit_aligned_pixel_iterator::operator [](difference_type d) const
```

AST · строки 66–66

```
66 Объявляет — bit_aligned_pixel_iterator it=*this;
66 Вызывает it.advance(d)
66 Возвращает *it
```

<a id="sym-1657600"></a>

## boost::gil::bit_aligned_pixel_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 68 · function

```
reference boost::gil::bit_aligned_pixel_iterator::operator ->() const
```

AST · строки 68–68

```
68 Возвращает **this
```

<a id="sym-1657601"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 69 · function

```
bit_range_t const & boost::gil::bit_aligned_pixel_iterator::bit_range() const
```

AST · строки 69–69

```
69 Возвращает _bit_range
```

<a id="sym-1657602"></a>

## boost::gil::bit_aligned_pixel_iterator::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 70 · function

```
bit_range_t & boost::gil::bit_aligned_pixel_iterator::bit_range()
```

AST · строки 70–70

```
70 Возвращает _bit_range
```

<a id="sym-1657603"></a>

## boost::gil::bit_aligned_pixel_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 76 · function

```
reference boost::gil::bit_aligned_pixel_iterator::dereference() const
```

Возвращает результат NonAlignedPixelReference с аргументами _bit_range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает NonAlignedPixelReference(_bit_range)
```

<a id="sym-1657604"></a>

## boost::gil::bit_aligned_pixel_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 77 · function

```
void boost::gil::bit_aligned_pixel_iterator::increment()
```

AST · строки 77–77

```
77 Операция — ++_bit_range
```

<a id="sym-1657605"></a>

## boost::gil::bit_aligned_pixel_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 78 · function

```
void boost::gil::bit_aligned_pixel_iterator::decrement()
```

AST · строки 78–78

```
78 Операция — --_bit_range
```

<a id="sym-1657606"></a>

## boost::gil::bit_aligned_pixel_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 79 · function

```
void boost::gil::bit_aligned_pixel_iterator::advance(difference_type d)
```

Передаёт управление _bit_range.bit_advance с аргументами d*bit_size. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает _bit_range.bit_advance(d*bit_size)
```

<a id="sym-1657607"></a>

## boost::gil::bit_aligned_pixel_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 81 · function

```
difference_type boost::gil::bit_aligned_pixel_iterator::distance_to(bit_aligned_pixel_iterator const & it) const
```

AST · строки 81–81

```
81 Возвращает _bit_range.bit_distance_to(it._bit_range) / bit_size
```

<a id="sym-1657608"></a>

## boost::gil::bit_aligned_pixel_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 82 · function

```
bool boost::gil::bit_aligned_pixel_iterator::equal(const bit_aligned_pixel_iterator & it) const
```

Результат определяет оператор == для левого операнда _bit_range и правого операнда it._bit_range.

AST · строки 82–82

```
82 Возвращает _bit_range==it._bit_range
```

<a id="sym-1657609"></a>

## boost::gil::memunit_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 125 · function

```
std::ptrdiff_t boost::gil::memunit_step(const bit_aligned_pixel_iterator<NonAlignedPixelReference> &)
```

AST · строки 125–128

```
127 Возвращает NonAlignedPixelReference::bit_size
```

<a id="sym-1657610"></a>

## boost::gil::memunit_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 131 · function

```
std::ptrdiff_t boost::gil::memunit_distance(bit_aligned_pixel_iterator<NonAlignedPixelReference> const & p1,bit_aligned_pixel_iterator<NonAlignedPixelReference> const & p2)
```

AST · строки 131–134

```
133 Возвращает (p2.bit_range().current_byte() - p1.bit_range().current_byte())*8 + p2.bit_range().bit_offset() - p1.bit_range().bit_offset()
```

<a id="sym-1657611"></a>

## boost::gil::memunit_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 137 · function

```
void boost::gil::memunit_advance(bit_aligned_pixel_iterator<NonAlignedPixelReference> & p,std::ptrdiff_t diff)
```

AST · строки 137–139

```
138 Вызывает p.bit_range().bit_advance(diff)
```

<a id="sym-1657612"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 142 · function

```
bit_aligned_pixel_iterator<NonAlignedPixelReference> boost::gil::memunit_advanced(bit_aligned_pixel_iterator<NonAlignedPixelReference> const & p,std::ptrdiff_t diff)
```

AST · строки 142–146

```
143 Объявляет — bit_aligned_pixel_iterator<NonAlignedPixelReference> ret=p;
144 Вызывает memunit_advance(ret, diff)
145 Возвращает ret
```

<a id="sym-1657613"></a>

## boost::gil::memunit_advanced_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 149 · function

```
NonAlignedPixelReference boost::gil::memunit_advanced_ref(bit_aligned_pixel_iterator<NonAlignedPixelReference> it,std::ptrdiff_t diff)
```

AST · строки 149–152

```
151 Возвращает *memunit_advanced(it,diff)
```

<a id="sym-1657614"></a>

## std::uninitialized_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_iterator.hpp, строка 189 · function

```
boost::gil::bit_aligned_pixel_iterator<NonAlignedPixelReference> std::uninitialized_copy(boost::gil::bit_aligned_pixel_iterator<NonAlignedPixelReference> first,boost::gil::bit_aligned_pixel_iterator<NonAlignedPixelReference> last,boost::gil::bit_aligned_pixel_iterator<NonAlignedPixelReference> dst)
```

Возвращает результат std::copy с аргументами first,last,dst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–195

```
194 Возвращает std::copy(first,last,dst)
```

<a id="sym-1657615"></a>

## boost::gil::bit_range::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 44 · function

```
boost::gil::bit_range::bit_range()
```

AST · строки 44–44

```
44 Инициализирует — : _current_byte(nullptr), _bit_offset(0)
44 Пустое тело функции.
```

<a id="sym-1657616"></a>

## boost::gil::bit_range::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 45 · function

```
boost::gil::bit_range::bit_range(byte_t * current_byte,int bit_offset)
```

AST · строки 45–50

```
46 Инициализирует — : _current_byte(current_byte) , _bit_offset(bit_offset)
49 Вызывает BOOST_ASSERT(bit_offset >= 0 && bit_offset < 8)
```

<a id="sym-1657617"></a>

## boost::gil::bit_range::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 52 · function

```
boost::gil::bit_range::bit_range(bit_range const & br)
```

AST · строки 52–52

```
52 Инициализирует — : _current_byte(br._current_byte), _bit_offset(br._bit_offset)
52 Пустое тело функции.
```

<a id="sym-1657618"></a>

## boost::gil::bit_range::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 53 · function

```
boost::gil::bit_range::bit_range(const bit_range<RangeSize,M> & br)
```

AST · строки 53–53

```
53 Инициализирует — : _current_byte(br._current_byte), _bit_offset(br._bit_offset)
53 Пустое тело функции.
```

<a id="sym-1657619"></a>

## boost::gil::bit_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 55 · function

```
bit_range & boost::gil::bit_range::operator =(bit_range const & br)
```

AST · строки 55–55

```
55 Записывает в _current_byte значение br._current_byte
55 Записывает в _bit_offset значение br._bit_offset
55 Возвращает *this
```

<a id="sym-1657620"></a>

## boost::gil::bit_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 56 · function

```
bool boost::gil::bit_range::operator ==(bit_range const & br) const
```

AST · строки 56–56

```
56 Возвращает _current_byte==br._current_byte && _bit_offset==br._bit_offset
```

<a id="sym-1657621"></a>

## boost::gil::bit_range::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 58 · function

```
bit_range & boost::gil::bit_range::operator ++()
```

AST · строки 58–62

```
59 Обновляет _current_byte операцией += с (_bit_offset+RangeSize) / 8
60 Записывает в _bit_offset значение (_bit_offset+RangeSize) % 8
61 Возвращает *this
```

<a id="sym-1657622"></a>

## boost::gil::bit_range::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 63 · function

```
bit_range & boost::gil::bit_range::operator --()
```

AST · строки 63–63

```
63 Вызывает bit_advance(-RangeSize)
63 Возвращает *this
```

<a id="sym-1657623"></a>

## boost::gil::bit_range::bit_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 65 · function

```
void boost::gil::bit_range::bit_advance(difference_type num_bits)
```

AST · строки 65–73

```
66 Объявляет — int new_offset = int(_bit_offset+num_bits);
67 Обновляет _current_byte операцией += с new_offset / 8
68 Записывает в _bit_offset значение new_offset % 8
69 Если (_bit_offset<0)
70   Обновляет _bit_offset операцией += с 8
71   Операция — --_current_byte
```

<a id="sym-1657624"></a>

## boost::gil::bit_range::bit_distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 75 · function

```
difference_type boost::gil::bit_range::bit_distance_to(bit_range const & b) const
```

AST · строки 75–78

```
77 Возвращает (b.current_byte() - current_byte())*8 + b.bit_offset()-bit_offset()
```

<a id="sym-1657625"></a>

## boost::gil::bit_range::current_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 79 · function

```
byte_t * boost::gil::bit_range::current_byte() const
```

AST · строки 79–79

```
79 Возвращает _current_byte
```

<a id="sym-1657626"></a>

## boost::gil::bit_range::bit_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 80 · function

```
int boost::gil::bit_range::bit_offset() const
```

AST · строки 80–80

```
80 Возвращает _bit_offset
```

<a id="sym-1657627"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 139 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1657628"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 140 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference(data_ptr_t data_ptr,int bit_offset)
```

AST · строки 140–140

```
140 Инициализирует — : _bit_range(data_ptr, bit_offset)
140 Пустое тело функции.
```

<a id="sym-1657629"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 141 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference(bit_range_t const & bit_range)
```

AST · строки 141–141

```
141 Инициализирует — : _bit_range(bit_range)
141 Пустое тело функции.
```

<a id="sym-1657630"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 144 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference(bit_aligned_pixel_reference<BitField,ChannelBitSizes,Layout,IsMutable2> const & p)
```

AST · строки 144–144

```
144 Инициализирует — : _bit_range(p._bit_range)
144 Пустое тело функции.
```

<a id="sym-1657631"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 147 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference(typename kth_element_type<bit_aligned_pixel_reference,0>::type const channel0)
```

AST · строки 147–151

```
148 Инициализирует — : _bit_range(static_cast<data_ptr_t>(&channel0), channel0.first_bit())
150 Операция — static_assert(num_channels<bit_aligned_pixel_reference>::value == 1, "");
```

<a id="sym-1657632"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 154 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference(bit_aligned_pixel_reference const & p)
```

AST · строки 154–155

```
155 Инициализирует — : _bit_range(p._bit_range)
155 Пустое тело функции.
```

<a id="sym-1657633"></a>

## boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 159 · function

```
boost::gil::bit_aligned_pixel_reference::bit_aligned_pixel_reference(packed_pixel<BF,CR,Layout> & p)
```

AST · строки 159–163

```
160 Инициализирует — : _bit_range(static_cast<data_ptr_t>(&gil::at_c<0>(p)), gil::at_c<0>(p).first_bit())
162 Вызывает check_compatible<packed_pixel<BF, CR, Layout>>()
```

<a id="sym-1657634"></a>

## boost::gil::bit_aligned_pixel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 165 · function

```
bit_aligned_pixel_reference const & boost::gil::bit_aligned_pixel_reference::operator =(bit_aligned_pixel_reference const & p) const
```

AST · строки 165–170

```
168 Вызывает static_copy(p, *this)
169 Возвращает *this
```

<a id="sym-1657635"></a>

## boost::gil::bit_aligned_pixel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 173 · function

```
bit_aligned_pixel_reference const & boost::gil::bit_aligned_pixel_reference::operator =(P const & p) const
```

AST · строки 173–177

```
175 Вызывает assign(p, is_pixel<P>())
176 Возвращает *this
```

<a id="sym-1657636"></a>

## boost::gil::bit_aligned_pixel_reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 180 · function

```
bool boost::gil::bit_aligned_pixel_reference::operator ==(P const & p) const
```

AST · строки 180–183

```
182 Возвращает equal(p, is_pixel<P>())
```

<a id="sym-1657637"></a>

## boost::gil::bit_aligned_pixel_reference::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 186 · function

```
bool boost::gil::bit_aligned_pixel_reference::operator !=(P const & p) const
```

AST · строки 186–186

```
186 Возвращает !(*this==p)
```

<a id="sym-1657638"></a>

## boost::gil::bit_aligned_pixel_reference::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 188 · function

```
bit_aligned_pixel_reference const * boost::gil::bit_aligned_pixel_reference::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 188–188

```
188 Возвращает this
```

<a id="sym-1657639"></a>

## boost::gil::bit_aligned_pixel_reference::bit_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 190 · function

```
bit_range_t const & boost::gil::bit_aligned_pixel_reference::bit_range() const
```

AST · строки 190–190

```
190 Возвращает _bit_range
```

<a id="sym-1657640"></a>

## boost::gil::bit_aligned_pixel_reference::check_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 197 · function

```
void boost::gil::bit_aligned_pixel_reference::check_compatible()
```

AST · строки 197–197

```
197 Вызывает gil_function_requires<PixelsCompatibleConcept<Pixel,bit_aligned_pixel_reference> >()
```

<a id="sym-1657641"></a>

## boost::gil::bit_aligned_pixel_reference::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 200 · function

```
void boost::gil::bit_aligned_pixel_reference::assign(Pixel const & p,std::true_type) const
```

AST · строки 200–204

```
202 Вызывает check_compatible<Pixel>()
203 Вызывает static_copy(p, *this)
```

<a id="sym-1657642"></a>

## boost::gil::bit_aligned_pixel_reference::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 207 · function

```
bool boost::gil::bit_aligned_pixel_reference::equal(Pixel const & p,std::true_type) const
```

AST · строки 207–211

```
209 Вызывает check_compatible<Pixel>()
210 Возвращает static_equal(*this, p)
```

<a id="sym-1657643"></a>

## boost::gil::bit_aligned_pixel_reference::check_gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 214 · function

```
void boost::gil::bit_aligned_pixel_reference::check_gray()
```

AST · строки 214–217

```
216 Операция — static_assert(std::is_same<typename Layout::color_space_t, gray_t>::value, "");
```

<a id="sym-1657644"></a>

## boost::gil::bit_aligned_pixel_reference::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 220 · function

```
void boost::gil::bit_aligned_pixel_reference::assign(Channel const & channel,std::false_type) const
```

AST · строки 220–224

```
222 Вызывает check_gray()
223 Записывает в gil::at_c<0>(*this) значение channel
```

<a id="sym-1657645"></a>

## boost::gil::bit_aligned_pixel_reference::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 227 · function

```
bool boost::gil::bit_aligned_pixel_reference::equal(Channel const & channel,std::false_type) const
```

AST · строки 227–231

```
229 Вызывает check_gray()
230 Возвращает gil::at_c<0>(*this) == channel
```

<a id="sym-1657646"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 281 · function

```
kth_element_reference_type<bit_aligned_pixel_reference<BitField,ChannelBitSizes,L,IsMutable>,K>::type boost::gil::at_c(const bit_aligned_pixel_reference<BitField,ChannelBitSizes,L,IsMutable> & p)
```

AST · строки 281–292

```
284 Операция — using pixel_t = bit_aligned_pixel_reference<BitField, ChannelBitSizes, L, IsMutable>;
285 Операция — using channel_t = typename kth_element_reference_type<pixel_t, K>::type;
286 Операция — using bit_range_t = typename pixel_t::bit_range_t;
288 Объявляет — bit_range_t bit_range(p.bit_range());
289 Вызывает bit_range.bit_advance(detail::sum_k<ChannelBitSizes, K>::value)
291 Возвращает channel_t(bit_range.current_byte(), bit_range.bit_offset())
```

<a id="sym-1657647"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 377 · function

```
void std::swap(boost::gil::bit_aligned_pixel_reference<B,C,L,true> const x,R & y)
```

AST · строки 377–379

```
378 Вызывает boost::gil::swap_proxy<typename boost::gil::bit_aligned_pixel_reference<B,C,L,true>::value_type>(x,y)
```

<a id="sym-1657648"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 383 · function

```
void std::swap(typename boost::gil::bit_aligned_pixel_reference<B,C,L,true>::value_type & x,const boost::gil::bit_aligned_pixel_reference<B,C,L,true> y)
```

AST · строки 383–385

```
384 Вызывает boost::gil::swap_proxy<typename boost::gil::bit_aligned_pixel_reference<B,C,L,true>::value_type>(x,y)
```

<a id="sym-1657649"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/bit_aligned_pixel_reference.hpp, строка 389 · function

```
void std::swap(boost::gil::bit_aligned_pixel_reference<B,C,L,true> const x,const boost::gil::bit_aligned_pixel_reference<B,C,L,true> y)
```

AST · строки 389–391

```
390 Вызывает boost::gil::swap_proxy<typename boost::gil::bit_aligned_pixel_reference<B,C,L,true>::value_type>(x,y)
```

<a id="sym-1657650"></a>

## boost::gil::detail::channel_traits_impl::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 86 · function

```
value_type boost::gil::detail::channel_traits_impl::min_value()
```

Возвращает результат T::min_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает T::min_value()
```

<a id="sym-1657651"></a>

## boost::gil::detail::channel_traits_impl::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 87 · function

```
value_type boost::gil::detail::channel_traits_impl::max_value()
```

Возвращает результат T::max_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает T::max_value()
```

<a id="sym-1657652"></a>

## boost::gil::detail::channel_traits_impl::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 100 · function

```
value_type boost::gil::detail::channel_traits_impl::min_value()
```

AST · строки 100–100

```
100 Возвращает (std::numeric_limits<T>::min)()
```

<a id="sym-1657653"></a>

## boost::gil::detail::channel_traits_impl::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 101 · function

```
value_type boost::gil::detail::channel_traits_impl::max_value()
```

AST · строки 101–101

```
101 Возвращает (std::numeric_limits<T>::max)()
```

<a id="sym-1657654"></a>

## boost::gil::scoped_channel_value::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 188 · function

```
value_type boost::gil::scoped_channel_value::min_value()
```

Возвращает результат MinVal::apply без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает MinVal::apply()
```

<a id="sym-1657655"></a>

## boost::gil::scoped_channel_value::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 189 · function

```
value_type boost::gil::scoped_channel_value::max_value()
```

Возвращает результат MaxVal::apply без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает MaxVal::apply()
```

<a id="sym-1657656"></a>

## boost::gil::scoped_channel_value::scoped_channel_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 191 · prototype

```
boost::gil::scoped_channel_value::scoped_channel_value()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1657657"></a>

## boost::gil::scoped_channel_value::scoped_channel_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 192 · function

```
boost::gil::scoped_channel_value::scoped_channel_value(scoped_channel_value const & other)
```

AST · строки 192–192

```
192 Инициализирует — : value_(other.value_)
192 Пустое тело функции.
```

<a id="sym-1657658"></a>

## boost::gil::scoped_channel_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 193 · prototype

```
scoped_channel_value & boost::gil::scoped_channel_value::operator =(scoped_channel_value const & other)
```

Явное объявление · строки 193–193

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1657659"></a>

## boost::gil::scoped_channel_value::scoped_channel_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 194 · function

```
boost::gil::scoped_channel_value::scoped_channel_value(BaseChannelValue value)
```

AST · строки 194–194

```
194 Инициализирует — : value_(value)
194 Пустое тело функции.
```

<a id="sym-1657660"></a>

## boost::gil::scoped_channel_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 195 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator =(BaseChannelValue value)
```

Границы Ctags · строки 195–199

```
197 Записывает в value_ значение value
198 Возвращает *this
```

<a id="sym-1657661"></a>

## boost::gil::scoped_channel_value::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 201 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator ++()
```

AST · строки 201–201

```
201 Операция — ++value_
201 Возвращает *this
```

<a id="sym-1657662"></a>

## boost::gil::scoped_channel_value::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 202 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator --()
```

AST · строки 202–202

```
202 Операция — --value_
202 Возвращает *this
```

<a id="sym-1657663"></a>

## boost::gil::scoped_channel_value::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 204 · function

```
scoped_channel_value boost::gil::scoped_channel_value::operator ++(int)
```

AST с фрагментами · строки 204–208

```
206 Объявляет — scoped_channel_value tmp=*this;
207 Вызывает this->operator++()
207 Возвращает tmp
```

<a id="sym-1657664"></a>

## boost::gil::scoped_channel_value::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 210 · function

```
scoped_channel_value boost::gil::scoped_channel_value::operator --(int)
```

AST с фрагментами · строки 210–214

```
212 Объявляет — scoped_channel_value tmp=*this;
213 Вызывает this->operator--()
213 Возвращает tmp
```

<a id="sym-1657665"></a>

## boost::gil::scoped_channel_value::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 217 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator +=(Scalar2 v)
```

AST · строки 217–217

```
217 Обновляет value_ операцией += с v
217 Возвращает *this
```

<a id="sym-1657666"></a>

## boost::gil::scoped_channel_value::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 220 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator -=(Scalar2 v)
```

AST · строки 220–220

```
220 Обновляет value_ операцией -= с v
220 Возвращает *this
```

<a id="sym-1657667"></a>

## boost::gil::scoped_channel_value::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 223 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator *=(Scalar2 v)
```

AST · строки 223–223

```
223 Обновляет value_ операцией *= с v
223 Возвращает *this
```

<a id="sym-1657668"></a>

## boost::gil::scoped_channel_value::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 226 · function

```
scoped_channel_value & boost::gil::scoped_channel_value::operator /=(Scalar2 v)
```

AST · строки 226–226

```
226 Обновляет value_ операцией /= с v
226 Возвращает *this
```

<a id="sym-1657669"></a>

## boost::gil::scoped_channel_value::operator BaseChannelValue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 228 · function

```
boost::gil::scoped_channel_value::operator BaseChannelValue() const
```

Границы Ctags · строки 228–228

```
228 Возвращает value_
```

<a id="sym-1657670"></a>

## boost::gil::float_point_zero::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 236 · function

```
T boost::gil::float_point_zero::apply()
```

AST · строки 236–236

```
236 Возвращает 0.0f
```

<a id="sym-1657671"></a>

## boost::gil::float_point_one::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 242 · function

```
T boost::gil::float_point_one::apply()
```

AST · строки 242–242

```
242 Возвращает 1.0f
```

<a id="sym-1657672"></a>

## boost::gil::packed_channel_value::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 317 · function

```
value_type boost::gil::packed_channel_value::min_value()
```

AST · строки 317–317

```
317 Возвращает 0
```

<a id="sym-1657673"></a>

## boost::gil::packed_channel_value::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 318 · function

```
value_type boost::gil::packed_channel_value::max_value()
```

AST · строки 318–318

```
318 Возвращает low_bits_mask_t< NumBits >::sig_bits
```

<a id="sym-1657674"></a>

## boost::gil::packed_channel_value::packed_channel_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 320 · prototype

```
boost::gil::packed_channel_value::packed_channel_value()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1657675"></a>

## boost::gil::packed_channel_value::packed_channel_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 321 · function

```
boost::gil::packed_channel_value::packed_channel_value(integer_t v)
```

AST · строки 321–324

```
323 Записывает в value_ значение static_cast<integer_t>(v & low_bits_mask_t<NumBits>::sig_bits_fast)
```

<a id="sym-1657676"></a>

## boost::gil::packed_channel_value::packed_channel_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 327 · function

```
boost::gil::packed_channel_value::packed_channel_value(Scalar v)
```

AST · строки 327–330

```
329 Записывает в value_ значение packed_channel_value(static_cast<integer_t>(v))
```

<a id="sym-1657677"></a>

## boost::gil::packed_channel_value::num_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 332 · function

```
unsigned int boost::gil::packed_channel_value::num_bits()
```

AST · строки 332–332

```
332 Возвращает NumBits
```

<a id="sym-1657678"></a>

## boost::gil::packed_channel_value::operator integer_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 334 · function

```
boost::gil::packed_channel_value::operator integer_t() const
```

Границы Ctags · строки 334–334

```
334 Возвращает value_
```

<a id="sym-1657679"></a>

## boost::gil::detail::static_copy_bytes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 345 · function

```
void boost::gil::detail::static_copy_bytes::operator ()(unsigned char const * from,unsigned char * to) const
```

AST · строки 345–349

```
347 Записывает в *to значение *from
348 Вызывает static_copy_bytes<K - 1>()(++from, ++to)
```

<a id="sym-1657680"></a>

## boost::gil::detail::static_copy_bytes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 355 · function

```
void boost::gil::detail::static_copy_bytes::operator ()(unsigned char const *,unsigned char *) const
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-1657681"></a>

## boost::gil::detail::packed_channel_reference_base::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 373 · function

```
value_type boost::gil::detail::packed_channel_reference_base::min_value()
```

AST · строки 373–373

```
373 Возвращает channel_traits<value_type>::min_value()
```

<a id="sym-1657682"></a>

## boost::gil::detail::packed_channel_reference_base::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 374 · function

```
value_type boost::gil::detail::packed_channel_reference_base::max_value()
```

AST · строки 374–374

```
374 Возвращает channel_traits<value_type>::max_value()
```

<a id="sym-1657683"></a>

## boost::gil::detail::packed_channel_reference_base::packed_channel_reference_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 379 · function

```
boost::gil::detail::packed_channel_reference_base::packed_channel_reference_base(data_ptr_t data_ptr)
```

AST · строки 379–379

```
379 Инициализирует — : _data_ptr(data_ptr)
379 Пустое тело функции.
```

<a id="sym-1657684"></a>

## boost::gil::detail::packed_channel_reference_base::packed_channel_reference_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 380 · function

```
boost::gil::detail::packed_channel_reference_base::packed_channel_reference_base(packed_channel_reference_base const & ref)
```

AST · строки 380–380

```
380 Инициализирует — : _data_ptr(ref._data_ptr)
380 Пустое тело функции.
```

<a id="sym-1657685"></a>

## boost::gil::detail::packed_channel_reference_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 382 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator =(integer_t v) const
```

AST · строки 382–382

```
382 Вызывает set(v)
382 Возвращает derived()
```

<a id="sym-1657686"></a>

## boost::gil::detail::packed_channel_reference_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 384 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator ++() const
```

AST · строки 384–384

```
384 Вызывает set(get()+1)
384 Возвращает derived()
```

<a id="sym-1657687"></a>

## boost::gil::detail::packed_channel_reference_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 385 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator --() const
```

AST · строки 385–385

```
385 Вызывает set(get()-1)
385 Возвращает derived()
```

<a id="sym-1657688"></a>

## boost::gil::detail::packed_channel_reference_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 387 · function

```
Derived boost::gil::detail::packed_channel_reference_base::operator ++(int) const
```

AST с фрагментами · строки 387–391

```
389 Объявляет — Derived tmp=derived();
390 Вызывает this->operator++()
390 Возвращает tmp
```

<a id="sym-1657689"></a>

## boost::gil::detail::packed_channel_reference_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 393 · function

```
Derived boost::gil::detail::packed_channel_reference_base::operator --(int) const
```

AST с фрагментами · строки 393–398

```
395 Объявляет — Derived tmp=derived();
396 Вызывает this->operator--()
397 Возвращает tmp
```

<a id="sym-1657690"></a>

## boost::gil::detail::packed_channel_reference_base::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 401 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator +=(Scalar2 v) const
```

AST · строки 401–405

```
403 Вызывает set( static_cast<integer_t>( get() + v ))
404 Возвращает derived()
```

<a id="sym-1657691"></a>

## boost::gil::detail::packed_channel_reference_base::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 408 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator -=(Scalar2 v) const
```

AST · строки 408–411

```
410 Вызывает set( static_cast<integer_t>( get() - v ))
410 Возвращает derived()
```

<a id="sym-1657692"></a>

## boost::gil::detail::packed_channel_reference_base::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 414 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator *=(Scalar2 v) const
```

AST · строки 414–418

```
416 Вызывает set( static_cast<integer_t>( get() * v ))
417 Возвращает derived()
```

<a id="sym-1657693"></a>

## boost::gil::detail::packed_channel_reference_base::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 421 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::operator /=(Scalar2 v) const
```

AST · строки 421–425

```
423 Вызывает set( static_cast<integer_t>( get() / v ))
424 Возвращает derived()
```

<a id="sym-1657694"></a>

## boost::gil::detail::packed_channel_reference_base::operator integer_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 427 · function

```
boost::gil::detail::packed_channel_reference_base::operator integer_t() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 427–427

```
427 Возвращает get()
```

<a id="sym-1657695"></a>

## boost::gil::detail::packed_channel_reference_base::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 428 · function

```
data_ptr_t boost::gil::detail::packed_channel_reference_base::operator &() const
```

AST · строки 428–428

```
428 Возвращает _data_ptr
```

<a id="sym-1657696"></a>

## boost::gil::detail::packed_channel_reference_base::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 439 · function

```
const bitfield_t & boost::gil::detail::packed_channel_reference_base::get_data() const
```

Границы Ctags · строки 439–439

```
439 Возвращает *static_cast<const bitfield_t*>(_data_ptr)
```

<a id="sym-1657697"></a>

## boost::gil::detail::packed_channel_reference_base::set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 440 · function

```
void boost::gil::detail::packed_channel_reference_base::set_data(const bitfield_t & val) const
```

AST · строки 440–440

```
440 Записывает в *static_cast< bitfield_t*>(_data_ptr) значение val
```

<a id="sym-1657698"></a>

## boost::gil::detail::packed_channel_reference_base::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 442 · function

```
bitfield_t boost::gil::detail::packed_channel_reference_base::get_data() const
```

AST · строки 442–447

```
444 Объявляет — bitfield_t ret;
445 Вызывает static_copy_bytes<sizeof(bitfield_t) >()(gil_reinterpret_cast_c<const unsigned char*>(_data_ptr),gil_reinterpret_cast<unsigned char*>(&ret))
446 Возвращает ret
```

<a id="sym-1657699"></a>

## boost::gil::detail::packed_channel_reference_base::set_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 449 · function

```
void boost::gil::detail::packed_channel_reference_base::set_data(bitfield_t const & val) const
```

AST · строки 449–452

```
451 Вызывает static_copy_bytes<sizeof(bitfield_t) >()(gil_reinterpret_cast_c<const unsigned char*>(&val),gil_reinterpret_cast<unsigned char*>(_data_ptr))
```

<a id="sym-1657700"></a>

## boost::gil::detail::packed_channel_reference_base::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 456 · function

```
void boost::gil::detail::packed_channel_reference_base::set(integer_t value) const
```

AST · строки 456–458

```
457 Вызывает this->derived().set_unsafe(((value % num_values) + num_values) % num_values)
```

<a id="sym-1657701"></a>

## boost::gil::detail::packed_channel_reference_base::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 459 · function

```
integer_t boost::gil::detail::packed_channel_reference_base::get() const
```

AST · строки 459–459

```
459 Возвращает derived().get()
```

<a id="sym-1657702"></a>

## boost::gil::detail::packed_channel_reference_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 460 · function

```
Derived const & boost::gil::detail::packed_channel_reference_base::derived() const
```

AST · строки 460–460

```
460 Возвращает static_cast<const Derived&>(*this)
```

<a id="sym-1657703"></a>

## boost::gil::packed_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 514 · prototype

```
void boost::gil::packed_channel_reference::operator =(packed_channel_reference const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657704"></a>

## boost::gil::packed_channel_reference::packed_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 520 · function

```
boost::gil::packed_channel_reference::packed_channel_reference(const void * data_ptr)
```

AST · строки 520–520

```
520 Инициализирует — : parent_t(data_ptr)
520 Пустое тело функции.
```

<a id="sym-1657705"></a>

## boost::gil::packed_channel_reference::packed_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 521 · function

```
boost::gil::packed_channel_reference::packed_channel_reference(const packed_channel_reference & ref)
```

AST · строки 521–521

```
521 Инициализирует — : parent_t(ref._data_ptr)
521 Пустое тело функции.
```

<a id="sym-1657706"></a>

## boost::gil::packed_channel_reference::packed_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 522 · function

```
boost::gil::packed_channel_reference::packed_channel_reference(const mutable_reference & ref)
```

AST · строки 522–522

```
522 Инициализирует — : parent_t(ref._data_ptr)
522 Пустое тело функции.
```

<a id="sym-1657707"></a>

## boost::gil::packed_channel_reference::first_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 524 · function

```
unsigned int boost::gil::packed_channel_reference::first_bit() const
```

AST · строки 524–524

```
524 Возвращает FirstBit
```

<a id="sym-1657708"></a>

## boost::gil::packed_channel_reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 526 · function

```
integer_t boost::gil::packed_channel_reference::get() const
```

AST · строки 526–526

```
526 Возвращает integer_t((this->get_data()&channel_mask) >> FirstBit)
```

<a id="sym-1657709"></a>

## boost::gil::packed_channel_reference::packed_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 545 · function

```
boost::gil::packed_channel_reference::packed_channel_reference(void * data_ptr)
```

AST · строки 545–545

```
545 Инициализирует — : parent_t(data_ptr)
545 Пустое тело функции.
```

<a id="sym-1657710"></a>

## boost::gil::packed_channel_reference::packed_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 546 · function

```
boost::gil::packed_channel_reference::packed_channel_reference(const packed_channel_reference & ref)
```

AST · строки 546–546

```
546 Инициализирует — : parent_t(ref._data_ptr)
546 Пустое тело функции.
```

<a id="sym-1657711"></a>

## boost::gil::packed_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 548 · function

```
packed_channel_reference const & boost::gil::packed_channel_reference::operator =(integer_t value) const
```

Границы Ctags · строки 548–553

```
550 Вызывает BOOST_ASSERT(value <= parent_t::max_val)
551 Вызывает set_unsafe(value)
552 Возвращает *this
```

<a id="sym-1657712"></a>

## boost::gil::packed_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 555 · function

```
packed_channel_reference const & boost::gil::packed_channel_reference::operator =(mutable_reference const & ref) const
```

AST · строки 555–555

```
555 Вызывает set_from_reference(ref.get_data())
555 Возвращает *this
```

<a id="sym-1657713"></a>

## boost::gil::packed_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 556 · function

```
packed_channel_reference const & boost::gil::packed_channel_reference::operator =(const_reference const & ref) const
```

AST · строки 556–556

```
556 Вызывает set_from_reference(ref.get_data())
556 Возвращает *this
```

<a id="sym-1657714"></a>

## boost::gil::packed_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 559 · function

```
packed_channel_reference const & boost::gil::packed_channel_reference::operator =(packed_dynamic_channel_reference<BitField,NumBits,Mutable1> const & ref) const
```

AST · строки 559–559

```
559 Вызывает set_unsafe(ref.get())
559 Возвращает *this
```

<a id="sym-1657715"></a>

## boost::gil::packed_channel_reference::first_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 561 · function

```
unsigned int boost::gil::packed_channel_reference::first_bit() const
```

AST · строки 561–561

```
561 Возвращает FirstBit
```

<a id="sym-1657716"></a>

## boost::gil::packed_channel_reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 563 · function

```
integer_t boost::gil::packed_channel_reference::get() const
```

AST · строки 563–563

```
563 Возвращает integer_t((this->get_data()&channel_mask) >> FirstBit)
```

<a id="sym-1657717"></a>

## boost::gil::packed_channel_reference::set_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 564 · function

```
void boost::gil::packed_channel_reference::set_unsafe(integer_t value) const
```

AST · строки 564–564

```
564 Вызывает this->set_data((this->get_data() & ~channel_mask) | (( static_cast< BitField >( value )<<FirstBit)))
```

<a id="sym-1657718"></a>

## boost::gil::packed_channel_reference::set_from_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 567 · function

```
void boost::gil::packed_channel_reference::set_from_reference(const BitField & other_bits) const
```

AST · строки 567–567

```
567 Вызывает this->set_data((this->get_data() & ~channel_mask) | (other_bits & channel_mask))
```

<a id="sym-1657719"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 583 · function

```
void std::swap(boost::gil::packed_channel_reference<BF,FB,NB,M> const x,R & y)
```

AST · строки 583–589

```
585 Вызывает boost::gil::swap_proxy < typename boost::gil::packed_channel_reference<BF, FB, NB, M>::value_type >(x, y)
```

<a id="sym-1657720"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 596 · function

```
void std::swap(typename boost::gil::packed_channel_reference<BF,FB,NB,M>::value_type & x,boost::gil::packed_channel_reference<BF,FB,NB,M> const y)
```

AST · строки 596–604

```
600 Вызывает boost::gil::swap_proxy < typename boost::gil::packed_channel_reference<BF, FB, NB, M>::value_type >(x,y)
```

<a id="sym-1657721"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 609 · function

```
void std::swap(boost::gil::packed_channel_reference<BF,FB,NB,M> const x,boost::gil::packed_channel_reference<BF,FB,NB,M> const y)
```

AST · строки 609–617

```
613 Вызывает boost::gil::swap_proxy < typename boost::gil::packed_channel_reference<BF, FB, NB, M>::value_type >(x,y)
```

<a id="sym-1657722"></a>

## boost::gil::packed_dynamic_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 650 · prototype

```
void boost::gil::packed_dynamic_channel_reference::operator =(const packed_dynamic_channel_reference &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657723"></a>

## boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 656 · function

```
boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference(void const * data_ptr,unsigned first_bit)
```

AST · строки 656–656

```
656 Инициализирует — : parent_t(data_ptr), _first_bit(first_bit)
656 Пустое тело функции.
```

<a id="sym-1657724"></a>

## boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 657 · function

```
boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference(const_reference const & ref)
```

AST · строки 657–657

```
657 Инициализирует — : parent_t(ref._data_ptr), _first_bit(ref._first_bit)
657 Пустое тело функции.
```

<a id="sym-1657725"></a>

## boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 658 · function

```
boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference(mutable_reference const & ref)
```

AST · строки 658–658

```
658 Инициализирует — : parent_t(ref._data_ptr), _first_bit(ref._first_bit)
658 Пустое тело функции.
```

<a id="sym-1657726"></a>

## boost::gil::packed_dynamic_channel_reference::first_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 660 · function

```
unsigned int boost::gil::packed_dynamic_channel_reference::first_bit() const
```

AST · строки 660–660

```
660 Возвращает _first_bit
```

<a id="sym-1657727"></a>

## boost::gil::packed_dynamic_channel_reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 662 · function

```
integer_t boost::gil::packed_dynamic_channel_reference::get() const
```

AST · строки 662–666

```
664 Объявляет — const BitField channel_mask = static_cast< integer_t >( parent_t::max_val ) <<_first_bit;
665 Возвращает static_cast< integer_t >(( this->get_data()&channel_mask ) >> _first_bit )
```

<a id="sym-1657728"></a>

## boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 686 · function

```
boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference(void * data_ptr,unsigned first_bit)
```

AST · строки 686–686

```
686 Инициализирует — : parent_t(data_ptr), _first_bit(first_bit)
686 Пустое тело функции.
```

<a id="sym-1657729"></a>

## boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 687 · function

```
boost::gil::packed_dynamic_channel_reference::packed_dynamic_channel_reference(packed_dynamic_channel_reference const & ref)
```

AST · строки 687–687

```
687 Инициализирует — : parent_t(ref._data_ptr), _first_bit(ref._first_bit)
687 Пустое тело функции.
```

<a id="sym-1657730"></a>

## boost::gil::packed_dynamic_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 689 · function

```
packed_dynamic_channel_reference const & boost::gil::packed_dynamic_channel_reference::operator =(integer_t value) const
```

AST · строки 689–694

```
691 Вызывает BOOST_ASSERT(value <= parent_t::max_val)
692 Вызывает set_unsafe(value)
693 Возвращает *this
```

<a id="sym-1657731"></a>

## boost::gil::packed_dynamic_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 696 · function

```
packed_dynamic_channel_reference const & boost::gil::packed_dynamic_channel_reference::operator =(mutable_reference const & ref) const
```

AST · строки 696–696

```
696 Вызывает set_unsafe(ref.get())
696 Возвращает *this
```

<a id="sym-1657732"></a>

## boost::gil::packed_dynamic_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 697 · function

```
packed_dynamic_channel_reference const & boost::gil::packed_dynamic_channel_reference::operator =(const_reference const & ref) const
```

AST · строки 697–697

```
697 Вызывает set_unsafe(ref.get())
697 Возвращает *this
```

<a id="sym-1657733"></a>

## boost::gil::packed_dynamic_channel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 700 · function

```
packed_dynamic_channel_reference const & boost::gil::packed_dynamic_channel_reference::operator =(packed_channel_reference<BitField1,FirstBit1,NumBits,Mutable1> const & ref) const
```

AST · строки 700–704

```
702 Вызывает set_unsafe(ref.get())
703 Возвращает *this
```

<a id="sym-1657734"></a>

## boost::gil::packed_dynamic_channel_reference::first_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 706 · function

```
unsigned int boost::gil::packed_dynamic_channel_reference::first_bit() const
```

AST · строки 706–706

```
706 Возвращает _first_bit
```

<a id="sym-1657735"></a>

## boost::gil::packed_dynamic_channel_reference::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 708 · function

```
integer_t boost::gil::packed_dynamic_channel_reference::get() const
```

AST · строки 708–712

```
710 Объявляет — BitField const channel_mask = static_cast< integer_t >( parent_t::max_val ) << _first_bit;
711 Возвращает static_cast< integer_t >(( this->get_data()&channel_mask ) >> _first_bit )
```

<a id="sym-1657736"></a>

## boost::gil::packed_dynamic_channel_reference::set_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 714 · function

```
void boost::gil::packed_dynamic_channel_reference::set_unsafe(integer_t value) const
```

AST · строки 714–717

```
715 Объявляет — const BitField channel_mask = static_cast< integer_t >( parent_t::max_val ) << _first_bit;
716 Вызывает this->set_data((this->get_data() & ~channel_mask) | value<<_first_bit)
```

<a id="sym-1657737"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 732 · function

```
void std::swap(const boost::gil::packed_dynamic_channel_reference<BF,NB,M> x,R & y)
```

AST · строки 732–734

```
733 Вызывает boost::gil::swap_proxy<typename boost::gil::packed_dynamic_channel_reference<BF,NB,M>::value_type>(x,y)
```

<a id="sym-1657738"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 740 · function

```
void std::swap(typename boost::gil::packed_dynamic_channel_reference<BF,NB,M>::value_type & x,const boost::gil::packed_dynamic_channel_reference<BF,NB,M> y)
```

AST · строки 740–742

```
741 Вызывает boost::gil::swap_proxy<typename boost::gil::packed_dynamic_channel_reference<BF,NB,M>::value_type>(x,y)
```

<a id="sym-1657739"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel.hpp, строка 747 · function

```
void std::swap(const boost::gil::packed_dynamic_channel_reference<BF,NB,M> x,const boost::gil::packed_dynamic_channel_reference<BF,NB,M> y)
```

AST · строки 747–749

```
748 Вызывает boost::gil::swap_proxy<typename boost::gil::packed_dynamic_channel_reference<BF,NB,M>::value_type>(x,y)
```

<a id="sym-1657740"></a>

## boost::gil::detail::channel_converter_unsigned_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 151 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_impl::operator ()(SrcChannelV src) const
```

AST · строки 151–155

```
153 Возвращает DstChannelV(channel_traits<DstChannelV>::min_value() + (src - channel_traits<SrcChannelV>::min_value()) / channel_range<SrcChannelV>() * channel_range<DstChannelV>())
```

<a id="sym-1657741"></a>

## boost::gil::detail::channel_converter_unsigned_impl::channel_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 159 · function

```
double boost::gil::detail::channel_converter_unsigned_impl::channel_range()
```

AST · строки 159–162

```
161 Возвращает double(channel_traits<C>::max_value()) - double(channel_traits<C>::min_value())
```

<a id="sym-1657742"></a>

## boost::gil::detail::channel_converter_unsigned_integral_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 204 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_integral_impl::operator ()(SrcChannelV src) const
```

AST · строки 204–209

```
206 Операция — using integer_t = typename unsigned_integral_max_value<DstChannelV>::value_type;
207 Объявляет — static const integer_t mul = unsigned_integral_max_value<DstChannelV>::value / unsigned_integral_max_value<SrcChannelV>::value;
208 Возвращает DstChannelV(src * mul)
```

<a id="sym-1657743"></a>

## boost::gil::detail::channel_converter_unsigned_integral_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 217 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_integral_impl::operator ()(SrcChannelV src) const
```

AST · строки 217–223

```
219 Операция — using integer_t = typename unsigned_integral_max_value<SrcChannelV>::value_type;
220 Объявляет — static const integer_t div = unsigned_integral_max_value<SrcChannelV>::value / unsigned_integral_max_value<DstChannelV>::value;
221 Объявляет — static const integer_t div2 = div/2;
222 Возвращает DstChannelV((src + div2) / div)
```

<a id="sym-1657744"></a>

## boost::gil::detail::channel_converter_unsigned_integral_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 229 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_integral_impl::operator ()(uintmax_t src) const
```

AST · строки 229–236

```
231 Объявляет — static const uintmax_t div = unsigned_integral_max_value<uint32_t>::value / unsigned_integral_max_value<DstChannelV>::value;
232 Объявляет — static const uintmax_t div2 = div/2;
233 Если (src > unsigned_integral_max_value<uintmax_t>::value - div2)
234   Возвращает unsigned_integral_max_value<DstChannelV>::value
235 Возвращает DstChannelV((src + div2) / div)
```

<a id="sym-1657745"></a>

## boost::gil::detail::channel_converter_unsigned_integral_nondivisible::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 268 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_integral_nondivisible::operator ()(SrcChannelV src) const
```

AST · строки 268–274

```
270 Операция — using dest_t = typename base_channel_type<DstChannelV>::type;
271 Возвращает DstChannelV( static_cast<dest_t>(src * unsigned_integral_max_value<DstChannelV>::value) / unsigned_integral_max_value<SrcChannelV>::value)
```

<a id="sym-1657746"></a>

## boost::gil::detail::channel_converter_unsigned_integral_nondivisible::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 284 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_integral_nondivisible::operator ()(SrcChannelV src) const
```

AST · строки 284–290

```
286 Объявляет — static const double mul = unsigned_integral_max_value<DstChannelV>::value / double(unsigned_integral_max_value<SrcChannelV>::value);
289 Возвращает DstChannelV(src * mul)
```

<a id="sym-1657747"></a>

## boost::gil::detail::channel_converter_unsigned_integral_nondivisible::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 299 · function

```
DstChannelV boost::gil::detail::channel_converter_unsigned_integral_nondivisible::operator ()(SrcChannelV src) const
```

AST · строки 299–310

```
301 Операция — using src_integer_t = typename detail::unsigned_integral_max_value<SrcChannelV>::value_type;
302 Операция — using dst_integer_t = typename detail::unsigned_integral_max_value<DstChannelV>::value_type;
304 Объявляет — static const double div = unsigned_integral_max_value<SrcChannelV>::value / static_cast< double >( unsigned_integral_max_value<DstChannelV>::value );
307 Объявляет — static const src_integer_t div2 = static_cast< src_integer_t >( div / 2.0 );
309 Возвращает DstChannelV( static_cast< dst_integer_t >(( static_cast< double >( src + div2 ) / div )))
```

<a id="sym-1657748"></a>

## boost::gil::channel_converter_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 322 · function

```
DstChannelV boost::gil::channel_converter_unsigned::operator ()(float32_t x) const
```

AST · строки 322–326

```
324 Операция — using dst_integer_t = typename detail::unsigned_integral_max_value<DstChannelV>::value_type;
325 Возвращает DstChannelV( static_cast< dst_integer_t >(x*channel_traits<DstChannelV>::max_value()+0.5f ))
```

<a id="sym-1657749"></a>

## boost::gil::channel_converter_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 332 · function

```
float32_t boost::gil::channel_converter_unsigned::operator ()(SrcChannelV x) const
```

AST · строки 332–332

```
332 Возвращает float32_t(x/float(channel_traits<SrcChannelV>::max_value()))
```

<a id="sym-1657750"></a>

## boost::gil::channel_converter_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 338 · function

```
float32_t boost::gil::channel_converter_unsigned::operator ()(float32_t x) const
```

AST · строки 338–338

```
338 Возвращает x
```

<a id="sym-1657751"></a>

## boost::gil::channel_converter_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 346 · function

```
float32_t boost::gil::channel_converter_unsigned::operator ()(uint32_t x) const
```

AST · строки 346–351

```
349 Если (x>=channel_traits<uint32_t>::max_value())
349   Возвращает channel_traits<float32_t>::max_value()
350 Возвращает float(x) / float(channel_traits<uint32_t>::max_value())
```

<a id="sym-1657752"></a>

## boost::gil::channel_converter_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 357 · function

```
uint32_t boost::gil::channel_converter_unsigned::operator ()(float32_t x) const
```

AST · строки 357–366

```
360 Если (x>=channel_traits<float32_t>::max_value())
361   Возвращает channel_traits<uint32_t>::max_value()
363 Объявляет — auto const max_value = channel_traits<uint32_t>::max_value();
364 Объявляет — auto const result = x * static_cast<float32_t::base_channel_t>(max_value) + 0.5f;
365 Возвращает static_cast<uint32_t>(result)
```

<a id="sym-1657753"></a>

## boost::gil::detail::channel_convert_to_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 383 · function

```
type boost::gil::detail::channel_convert_to_unsigned::operator ()(int8_t val) const
```

AST · строки 383–385

```
384 Возвращает static_cast<uint8_t>(static_cast<uint32_t>(val) + 128u)
```

<a id="sym-1657754"></a>

## boost::gil::detail::channel_convert_to_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 392 · function

```
type boost::gil::detail::channel_convert_to_unsigned::operator ()(int16_t val) const
```

AST · строки 392–394

```
393 Возвращает static_cast<uint16_t>(static_cast<uint32_t>(val) + 32768u)
```

<a id="sym-1657755"></a>

## boost::gil::detail::channel_convert_to_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 401 · function

```
type boost::gil::detail::channel_convert_to_unsigned::operator ()(int32_t val) const
```

AST · строки 401–403

```
402 Возвращает static_cast<uint32_t>(val)+(1u<<31)
```

<a id="sym-1657756"></a>

## boost::gil::detail::channel_convert_from_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 418 · function

```
type boost::gil::detail::channel_convert_from_unsigned::operator ()(uint8_t val) const
```

AST · строки 418–420

```
419 Возвращает static_cast<int8_t>(static_cast<int32_t>(val) - 128)
```

<a id="sym-1657757"></a>

## boost::gil::detail::channel_convert_from_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 427 · function

```
type boost::gil::detail::channel_convert_from_unsigned::operator ()(uint16_t val) const
```

AST · строки 427–429

```
428 Возвращает static_cast<int16_t>(static_cast<int32_t>(val) - 32768)
```

<a id="sym-1657758"></a>

## boost::gil::detail::channel_convert_from_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 436 · function

```
type boost::gil::detail::channel_convert_from_unsigned::operator ()(uint32_t val) const
```

AST · строки 436–438

```
437 Возвращает static_cast<int32_t>(val - (1u<<31))
```

<a id="sym-1657759"></a>

## boost::gil::channel_converter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 449 · function

```
DstChannelV boost::gil::channel_converter::operator ()(SrcChannelV const & src) const
```

AST · строки 449–455

```
451 Операция — using to_unsigned = detail::channel_convert_to_unsigned<SrcChannelV>;
452 Операция — using from_unsigned = detail::channel_convert_from_unsigned<DstChannelV>;
453 Операция — using converter_unsigned = channel_converter_unsigned<typename to_unsigned::result_type, typename from_unsigned::argument_type>;
454 Возвращает from_unsigned()(converter_unsigned()(to_unsigned()(src)))
```

<a id="sym-1657760"></a>

## boost::gil::channel_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 461 · function

```
channel_traits<DstChannel>::value_type boost::gil::channel_convert(SrcChannel const & src)
```

AST · строки 461–465

```
463 Возвращает channel_converter<typename channel_traits<SrcChannel>::value_type, typename channel_traits<DstChannel>::value_type>()(src)
```

<a id="sym-1657761"></a>

## boost::gil::default_channel_converter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 473 · function

```
void boost::gil::default_channel_converter::operator ()(Ch1 const & src,Ch2 & dst) const
```

AST · строки 473–476

```
475 Записывает в dst значение channel_convert<Ch2>(src)
```

<a id="sym-1657762"></a>

## boost::gil::detail::div255

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 482 · function

```
uint32_t boost::gil::detail::div255(uint32_t in)
```

AST · строки 482–486

```
484 Объявляет — uint32_t tmp = in + 128;
485 Возвращает (tmp + (tmp >> 8)) >> 8
```

<a id="sym-1657763"></a>

## boost::gil::detail::div32768

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 489 · function

```
uint32_t boost::gil::detail::div32768(uint32_t in)
```

AST · строки 489–492

```
491 Возвращает (in + 16384) >> 15
```

<a id="sym-1657764"></a>

## boost::gil::channel_multiplier_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 514 · function

```
ChannelValue boost::gil::channel_multiplier_unsigned::operator ()(ChannelValue a,ChannelValue b) const
```

AST · строки 514–517

```
516 Возвращает ChannelValue(static_cast<typename base_channel_type<ChannelValue>::type>(a / double(channel_traits<ChannelValue>::max_value()) * b))
```

<a id="sym-1657765"></a>

## boost::gil::channel_multiplier_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 525 · function

```
uint8_t boost::gil::channel_multiplier_unsigned::operator ()(uint8_t a,uint8_t b) const
```

AST · строки 525–525

```
525 Возвращает uint8_t(detail::div255(uint32_t(a) * uint32_t(b)))
```

<a id="sym-1657766"></a>

## boost::gil::channel_multiplier_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 533 · function

```
uint16_t boost::gil::channel_multiplier_unsigned::operator ()(uint16_t a,uint16_t b) const
```

AST · строки 533–533

```
533 Возвращает uint16_t((uint32_t(a) * uint32_t(b))/65535)
```

<a id="sym-1657767"></a>

## boost::gil::channel_multiplier_unsigned::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 541 · function

```
float32_t boost::gil::channel_multiplier_unsigned::operator ()(float32_t a,float32_t b) const
```

AST · строки 541–541

```
541 Возвращает a*b
```

<a id="sym-1657768"></a>

## boost::gil::channel_multiplier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 550 · function

```
ChannelValue boost::gil::channel_multiplier::operator ()(ChannelValue a,ChannelValue b) const
```

AST · строки 550–556

```
552 Операция — using to_unsigned = detail::channel_convert_to_unsigned<ChannelValue>;
553 Операция — using from_unsigned = detail::channel_convert_from_unsigned<ChannelValue>;
554 Операция — using multiplier_unsigned = channel_multiplier_unsigned<typename to_unsigned::result_type>;
555 Возвращает from_unsigned()(multiplier_unsigned()(to_unsigned()(a), to_unsigned()(b)))
```

<a id="sym-1657769"></a>

## boost::gil::channel_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 561 · function

```
channel_traits<Channel>::value_type boost::gil::channel_multiply(Channel a,Channel b)
```

AST · строки 561–564

```
563 Возвращает channel_multiplier<typename channel_traits<Channel>::value_type>()(a,b)
```

<a id="sym-1657770"></a>

## boost::gil::channel_invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_algorithm.hpp, строка 582 · function

```
channel_traits<Channel>::value_type boost::gil::channel_invert(Channel x)
```

AST · строки 582–592

```
584 Операция — using base_t = typename base_channel_type<Channel>::type;
585 Операция — using promoted_t = typename promote_integral<base_t>::type;
586 Объявляет — promoted_t const promoted_x = x;
587 Объявляет — promoted_t const promoted_max = channel_traits<Channel>::max_value();
588 Объявляет — promoted_t const promoted_min = channel_traits<Channel>::min_value();
589 Объявляет — promoted_t const promoted_inverted_x = promoted_max - promoted_x + promoted_min;
590 Объявляет — auto const inverted_x = static_cast<base_t>(promoted_inverted_x);
591 Возвращает inverted_x
```

<a id="sym-1657771"></a>

## boost::gil::channel_plus_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 46 · function

```
ChannelResult boost::gil::channel_plus_t::operator ()(ChannelRef1 ch1,ChannelRef2 ch2) const
```

AST · строки 46–49

```
48 Возвращает ChannelResult(ch1) + ChannelResult(ch2)
```

<a id="sym-1657772"></a>

## boost::gil::channel_minus_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 67 · function

```
ChannelResult boost::gil::channel_minus_t::operator ()(ChannelRef1 ch1,ChannelRef2 ch2) const
```

AST · строки 67–70

```
69 Возвращает ChannelResult(ch1) - ChannelResult(ch2)
```

<a id="sym-1657773"></a>

## boost::gil::channel_multiplies_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 88 · function

```
ChannelResult boost::gil::channel_multiplies_t::operator ()(ChannelRef1 ch1,ChannelRef2 ch2) const
```

AST · строки 88–91

```
90 Возвращает ChannelResult(ch1) * ChannelResult(ch2)
```

<a id="sym-1657774"></a>

## boost::gil::channel_divides_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 109 · function

```
ChannelResult boost::gil::channel_divides_t::operator ()(ChannelRef1 ch1,ChannelRef2 ch2) const
```

AST · строки 109–112

```
111 Возвращает ChannelResult(ch1) / ChannelResult(ch2)
```

<a id="sym-1657775"></a>

## boost::gil::channel_plus_scalar_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 128 · function

```
ChannelResult boost::gil::channel_plus_scalar_t::operator ()(ChannelRef channel,Scalar const & scalar) const
```

AST · строки 128–131

```
130 Возвращает ChannelResult(channel) + ChannelResult(scalar)
```

<a id="sym-1657776"></a>

## boost::gil::channel_minus_scalar_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 149 · function

```
ChannelResult boost::gil::channel_minus_scalar_t::operator ()(ChannelRef channel,Scalar const & scalar) const
```

Возвращает результат ChannelResult с аргументами channel - scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–153

```
152 Возвращает ChannelResult(channel - scalar)
```

<a id="sym-1657777"></a>

## boost::gil::channel_multiplies_scalar_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 171 · function

```
ChannelResult boost::gil::channel_multiplies_scalar_t::operator ()(ChannelRef channel,Scalar const & scalar) const
```

AST · строки 171–174

```
173 Возвращает ChannelResult(channel) * ChannelResult(scalar)
```

<a id="sym-1657778"></a>

## boost::gil::channel_divides_scalar_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 192 · function

```
ChannelResult boost::gil::channel_divides_scalar_t::operator ()(ChannelRef channel,Scalar const & scalar) const
```

AST · строки 192–195

```
194 Возвращает ChannelResult(channel) / ChannelResult(scalar)
```

<a id="sym-1657779"></a>

## boost::gil::channel_halves_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 206 · function

```
ChannelRef boost::gil::channel_halves_t::operator ()(ChannelRef channel) const
```

AST · строки 206–213

```
211 Обновляет channel операцией /= с 2.0
212 Возвращает channel
```

<a id="sym-1657780"></a>

## boost::gil::channel_zeros_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 224 · function

```
ChannelRef boost::gil::channel_zeros_t::operator ()(ChannelRef channel) const
```

AST · строки 224–228

```
226 Записывает в channel значение Channel(0)
227 Возвращает channel
```

<a id="sym-1657781"></a>

## boost::gil::channel_assigns_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/channel_numeric_operations.hpp, строка 244 · function

```
ChannelRef2 boost::gil::channel_assigns_t::operator ()(ChannelRef1 ch1,ChannelRef2 ch2) const
```

AST · строки 244–248

```
246 Записывает в ch2 значение Channel2(ch1)
247 Возвращает ch2
```

<a id="sym-1657782"></a>

## boost::gil::planar_cmyk_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/cmyk.hpp, строка 43 · function

```
type_from_x_iterator<planar_pixel_iterator<IC,cmyk_t>>::view_t boost::gil::planar_cmyk_view(std::size_t width,std::size_t height,IC c,IC m,IC y,IC k,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 43–48

```
46 Операция — using view_t = typename type_from_x_iterator<planar_pixel_iterator<IC,cmyk_t> >::view_t;
47 Возвращает view_t(width, height, typename view_t::locator(planar_pixel_iterator<IC,cmyk_t>(c,m,y,k), rowsize_in_bytes))
```

<a id="sym-1657783"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 24 · prototype

```
P * boost::gil::memunit_advanced(const P * p,std::ptrdiff_t diff)
```

[Разбор связанной реализации](symbols-1660.md#sym-1659408)

Комментарий исходника

```
Forward-declare
```

<a id="sym-1657784"></a>

## boost::gil::semantic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 28 · prototype

```
std::enable_if<!std::is_const<ColorBase>::value,typename kth_semantic_element_reference_type<ColorBase,K>::type>::type boost::gil::semantic_at_c(ColorBase & p)
```

[Разбор связанной реализации](symbols-1658.md#sym-1657866)

Комментарий исходника

```
Forward-declare semantic_at_c
```

<a id="sym-1657785"></a>

## boost::gil::semantic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 37 · prototype

```
kth_semantic_element_const_reference_type<ColorBase,K>::type boost::gil::semantic_at_c(const ColorBase & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657786"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 87 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base()
```

AST · строки 87–87

```
87 Инициализирует — : v0_{}
87 Пустое тело функции.
```

<a id="sym-1657787"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 89 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v)
```

AST · строки 89–89

```
89 Инициализирует — : v0_(v)
89 Пустое тело функции.
```

<a id="sym-1657788"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 92 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,1> const & c)
```

AST · строки 92–94

```
93 Инициализирует — : v0_(gil::at_c<0>(c))
94 Пустое тело функции.
```

<a id="sym-1657789"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 96 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>)
```

AST · строки 96–98

```
98 Возвращает v0_
```

<a id="sym-1657790"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 100 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>) const
```

AST · строки 100–102

```
102 Возвращает v0_
```

<a id="sym-1657791"></a>

## boost::gil::detail::homogeneous_color_base::operator Element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 106 · function

```
boost::gil::detail::homogeneous_color_base::operator Element() const
```

Границы Ctags · строки 106–106

```
106 Возвращает v0_
```

<a id="sym-1657792"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 125 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base()
```

AST · строки 125–125

```
125 Инициализирует — : v0_{}, v1_{}
125 Пустое тело функции.
```

<a id="sym-1657793"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 127 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v)
```

AST · строки 127–127

```
127 Инициализирует — : v0_(v), v1_(v)
127 Пустое тело функции.
```

<a id="sym-1657794"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 129 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v0,Element v1)
```

AST · строки 129–129

```
129 Инициализирует — : v0_(v0), v1_(v1)
129 Пустое тело функции.
```

<a id="sym-1657795"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 132 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,2> const & c)
```

AST · строки 132–135

```
133 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c))
135 Пустое тело функции.
```

<a id="sym-1657796"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 139 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,2> & c)
```

AST · строки 139–142

```
140 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c))
142 Пустое тело функции.
```

<a id="sym-1657797"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 146 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(P * p,bool)
```

AST · строки 146–149

```
147 Инициализирует — : v0_(&semantic_at_c<0>(*p)) , v1_(&semantic_at_c<1>(*p))
149 Пустое тело функции.
```

<a id="sym-1657798"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 153 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Ptr const & ptr,std::ptrdiff_t diff)
```

AST · строки 153–156

```
154 Инициализирует — : v0_(*memunit_advanced(semantic_at_c<0>(ptr), diff)) , v1_(*memunit_advanced(semantic_at_c<1>(ptr), diff))
156 Пустое тело функции.
```

<a id="sym-1657799"></a>

## boost::gil::detail::homogeneous_color_base::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 159 · function

```
Ref boost::gil::detail::homogeneous_color_base::deref() const
```

AST · строки 159–162

```
161 Возвращает Ref(*semantic_at_c<0>(*this), *semantic_at_c<1>(*this))
```

<a id="sym-1657800"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 164 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>)
```

AST · строки 164–166

```
166 Возвращает v0_
```

<a id="sym-1657801"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 168 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>) const
```

AST · строки 168–170

```
170 Возвращает v0_
```

<a id="sym-1657802"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 172 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>)
```

AST · строки 172–174

```
174 Возвращает v1_
```

<a id="sym-1657803"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 176 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>) const
```

AST · строки 176–178

```
178 Возвращает v1_
```

<a id="sym-1657804"></a>

## boost::gil::detail::homogeneous_color_base::at_c_dynamic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 181 · function

```
Element boost::gil::detail::homogeneous_color_base::at_c_dynamic(std::size_t i) const
```

AST · строки 181–187

```
183 Если (i == 0)
184   Возвращает v0_
185 Иначе
186   Возвращает v1_
```

<a id="sym-1657805"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 207 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base()
```

AST · строки 207–207

```
207 Инициализирует — : v0_{}, v1_{}, v2_{}
207 Пустое тело функции.
```

<a id="sym-1657806"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 209 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v)
```

AST · строки 209–209

```
209 Инициализирует — : v0_(v), v1_(v), v2_(v)
209 Пустое тело функции.
```

<a id="sym-1657807"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 211 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v0,Element v1,Element v2)
```

AST · строки 211–213

```
212 Инициализирует — : v0_(v0), v1_(v1), v2_(v2)
213 Пустое тело функции.
```

<a id="sym-1657808"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 216 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,3> const & c)
```

AST · строки 216–220

```
217 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c)) , v2_(gil::at_c<mapping_transform<Layout, L2, 2>::value>(c))
220 Пустое тело функции.
```

<a id="sym-1657809"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 224 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,3> & c)
```

AST · строки 224–228

```
225 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c)) , v2_(gil::at_c<mapping_transform<Layout, L2, 2>::value>(c))
228 Пустое тело функции.
```

<a id="sym-1657810"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 232 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(P * p,bool)
```

AST · строки 232–236

```
233 Инициализирует — : v0_(&semantic_at_c<0>(*p)) , v1_(&semantic_at_c<1>(*p)) , v2_(&semantic_at_c<2>(*p))
236 Пустое тело функции.
```

<a id="sym-1657811"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 240 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Ptr const & ptr,std::ptrdiff_t diff)
```

AST · строки 240–244

```
241 Инициализирует — : v0_(*memunit_advanced(semantic_at_c<0>(ptr), diff)) , v1_(*memunit_advanced(semantic_at_c<1>(ptr), diff)) , v2_(*memunit_advanced(semantic_at_c<2>(ptr), diff))
244 Пустое тело функции.
```

<a id="sym-1657812"></a>

## boost::gil::detail::homogeneous_color_base::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 247 · function

```
Ref boost::gil::detail::homogeneous_color_base::deref() const
```

AST · строки 247–253

```
249 Возвращает Ref( *semantic_at_c<0>(*this), *semantic_at_c<1>(*this), *semantic_at_c<2>(*this))
```

<a id="sym-1657813"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 255 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>)
```

AST · строки 255–257

```
257 Возвращает v0_
```

<a id="sym-1657814"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 259 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>) const
```

AST · строки 259–261

```
261 Возвращает v0_
```

<a id="sym-1657815"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 263 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>)
```

AST · строки 263–265

```
265 Возвращает v1_
```

<a id="sym-1657816"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 267 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>) const
```

AST · строки 267–269

```
269 Возвращает v1_
```

<a id="sym-1657817"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 271 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,2>)
```

AST · строки 271–273

```
273 Возвращает v2_
```

<a id="sym-1657818"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 275 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,2>) const
```

AST · строки 275–277

```
277 Возвращает v2_
```

<a id="sym-1657819"></a>

## boost::gil::detail::homogeneous_color_base::at_c_dynamic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 280 · function

```
Element boost::gil::detail::homogeneous_color_base::at_c_dynamic(std::size_t i) const
```

AST · строки 280–288

```
282 Выбор ветви — switch (i)
284   Ветка 0
284     Возвращает v0_
285   Ветка 1
285     Возвращает v1_
287 Возвращает v2_
```

<a id="sym-1657820"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 309 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base()
```

AST · строки 309–309

```
309 Инициализирует — : v0_{}, v1_{}, v2_{}, v3_{}
309 Пустое тело функции.
```

<a id="sym-1657821"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 311 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v)
```

AST · строки 311–311

```
311 Инициализирует — : v0_(v), v1_(v), v2_(v), v3_(v)
311 Пустое тело функции.
```

<a id="sym-1657822"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 313 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v0,Element v1,Element v2,Element v3)
```

AST · строки 313–315

```
314 Инициализирует — : v0_(v0), v1_(v1), v2_(v2), v3_(v3)
315 Пустое тело функции.
```

<a id="sym-1657823"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 318 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,4> const & c)
```

AST · строки 318–323

```
319 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c)) , v2_(gil::at_c<mapping_transform<Layout, L2, 2>::value>(c)) , v3_(gil::at_c<mapping_transform<Layout, L2, 3>::value>(c))
323 Пустое тело функции.
```

<a id="sym-1657824"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 327 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,4> & c)
```

AST · строки 327–332

```
328 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c)) , v2_(gil::at_c<mapping_transform<Layout, L2, 2>::value>(c)) , v3_(gil::at_c<mapping_transform<Layout, L2, 3>::value>(c))
332 Пустое тело функции.
```

<a id="sym-1657825"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 336 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(P * p,bool)
```

AST · строки 336–341

```
337 Инициализирует — : v0_(&semantic_at_c<0>(*p)) , v1_(&semantic_at_c<1>(*p)) , v2_(&semantic_at_c<2>(*p)) , v3_(&semantic_at_c<3>(*p))
341 Пустое тело функции.
```

<a id="sym-1657826"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 345 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Ptr const & ptr,std::ptrdiff_t diff)
```

AST · строки 345–350

```
346 Инициализирует — : v0_(*memunit_advanced(semantic_at_c<0>(ptr), diff)) , v1_(*memunit_advanced(semantic_at_c<1>(ptr), diff)) , v2_(*memunit_advanced(semantic_at_c<2>(ptr), diff)) , v3_(*memunit_advanced(semantic_at_c<3>(ptr), diff))
350 Пустое тело функции.
```

<a id="sym-1657827"></a>

## boost::gil::detail::homogeneous_color_base::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 353 · function

```
Ref boost::gil::detail::homogeneous_color_base::deref() const
```

AST · строки 353–360

```
355 Возвращает Ref( *semantic_at_c<0>(*this), *semantic_at_c<1>(*this), *semantic_at_c<2>(*this), *semantic_at_c<3>(*this))
```

<a id="sym-1657828"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 362 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>)
```

AST · строки 362–364

```
364 Возвращает v0_
```

<a id="sym-1657829"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 366 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>) const
```

AST · строки 366–368

```
368 Возвращает v0_
```

<a id="sym-1657830"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 370 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>)
```

AST · строки 370–372

```
372 Возвращает v1_
```

<a id="sym-1657831"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 374 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>) const
```

AST · строки 374–376

```
376 Возвращает v1_
```

<a id="sym-1657832"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 378 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,2>)
```

AST · строки 378–380

```
380 Возвращает v2_
```

<a id="sym-1657833"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 382 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,2>) const
```

AST · строки 382–384

```
384 Возвращает v2_
```

<a id="sym-1657834"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 386 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,3>)
```

AST · строки 386–388

```
388 Возвращает v3_
```

<a id="sym-1657835"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 390 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,3>) const
```

AST · строки 390–392

```
392 Возвращает v3_
```

<a id="sym-1657836"></a>

## boost::gil::detail::homogeneous_color_base::at_c_dynamic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 395 · function

```
Element boost::gil::detail::homogeneous_color_base::at_c_dynamic(std::size_t i) const
```

AST · строки 395–404

```
397 Выбор ветви — switch (i)
399   Ветка 0
399     Возвращает v0_
400   Ветка 1
400     Возвращает v1_
401   Ветка 2
401     Возвращает v2_
403 Возвращает v3_
```

<a id="sym-1657837"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 426 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base()
```

AST · строки 426–428

```
427 Инициализирует — : v0_{}, v1_{}, v2_{}, v3_{}, v4_{}
428 Пустое тело функции.
```

<a id="sym-1657838"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 430 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v)
```

AST · строки 430–432

```
431 Инициализирует — : v0_(v), v1_(v), v2_(v), v3_(v), v4_(v)
432 Пустое тело функции.
```

<a id="sym-1657839"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 434 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Element v0,Element v1,Element v2,Element v3,Element v4)
```

AST · строки 434–436

```
435 Инициализирует — : v0_(v0), v1_(v1), v2_(v2), v3_(v3), v4_(v4)
436 Пустое тело функции.
```

<a id="sym-1657840"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 439 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,5> const & c)
```

AST · строки 439–445

```
440 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c)) , v2_(gil::at_c<mapping_transform<Layout, L2, 2>::value>(c)) , v3_(gil::at_c<mapping_transform<Layout, L2, 3>::value>(c)) , v4_(gil::at_c<mapping_transform<Layout, L2, 4>::value>(c))
445 Пустое тело функции.
```

<a id="sym-1657841"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 449 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(homogeneous_color_base<E2,L2,5> & c)
```

AST · строки 449–455

```
450 Инициализирует — : v0_(gil::at_c<mapping_transform<Layout, L2, 0>::value>(c)) , v1_(gil::at_c<mapping_transform<Layout, L2, 1>::value>(c)) , v2_(gil::at_c<mapping_transform<Layout, L2, 2>::value>(c)) , v3_(gil::at_c<mapping_transform<Layout, L2, 3>::value>(c)) , v4_(gil::at_c<mapping_transform<Layout, L2, 4>::value>(c))
455 Пустое тело функции.
```

<a id="sym-1657842"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 459 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(P * p,bool)
```

AST · строки 459–465

```
460 Инициализирует — : v0_(&semantic_at_c<0>(*p)) , v1_(&semantic_at_c<1>(*p)) , v2_(&semantic_at_c<2>(*p)) , v3_(&semantic_at_c<3>(*p)) , v4_(&semantic_at_c<4>(*p))
465 Пустое тело функции.
```

<a id="sym-1657843"></a>

## boost::gil::detail::homogeneous_color_base::homogeneous_color_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 469 · function

```
boost::gil::detail::homogeneous_color_base::homogeneous_color_base(Ptr const & ptr,std::ptrdiff_t diff)
```

AST · строки 469–475

```
470 Инициализирует — : v0_(*memunit_advanced(semantic_at_c<0>(ptr), diff)) , v1_(*memunit_advanced(semantic_at_c<1>(ptr), diff)) , v2_(*memunit_advanced(semantic_at_c<2>(ptr), diff)) , v3_(*memunit_advanced(semantic_at_c<3>(ptr), diff)) , v4_(*memunit_advanced(semantic_at_c<4>(ptr), diff))
475 Пустое тело функции.
```

<a id="sym-1657844"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 478 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>)
```

AST · строки 478–480

```
480 Возвращает v0_
```

<a id="sym-1657845"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 482 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,0>) const
```

AST · строки 482–484

```
484 Возвращает v0_
```

<a id="sym-1657846"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 486 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>)
```

AST · строки 486–488

```
488 Возвращает v1_
```

<a id="sym-1657847"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 490 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,1>) const
```

AST · строки 490–492

```
492 Возвращает v1_
```

<a id="sym-1657848"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 494 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,2>)
```

AST · строки 494–496

```
496 Возвращает v2_
```

<a id="sym-1657849"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 498 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,2>) const
```

AST · строки 498–500

```
500 Возвращает v2_
```

<a id="sym-1657850"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 502 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,3>)
```

AST · строки 502–504

```
504 Возвращает v3_
```

<a id="sym-1657851"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 506 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,3>) const
```

AST · строки 506–508

```
508 Возвращает v3_
```

<a id="sym-1657852"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 510 · function

```
element_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,4>)
```

AST · строки 510–512

```
512 Возвращает v4_
```

<a id="sym-1657853"></a>

## boost::gil::detail::homogeneous_color_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 514 · function

```
element_const_reference_type<homogeneous_color_base>::type boost::gil::detail::homogeneous_color_base::at(std::integral_constant<int,4>) const
```

AST · строки 514–516

```
516 Возвращает v4_
```

<a id="sym-1657854"></a>

## boost::gil::detail::homogeneous_color_base::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 519 · function

```
Ref boost::gil::detail::homogeneous_color_base::deref() const
```

AST · строки 519–527

```
521 Возвращает Ref( *semantic_at_c<0>(*this), *semantic_at_c<1>(*this), *semantic_at_c<2>(*this), *semantic_at_c<3>(*this), *semantic_at_c<4>(*this))
```

<a id="sym-1657855"></a>

## boost::gil::detail::homogeneous_color_base::at_c_dynamic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 530 · function

```
Element boost::gil::detail::homogeneous_color_base::at_c_dynamic(std::size_t i) const
```

AST · строки 530–540

```
532 Выбор ветви — switch (i)
534   Ветка 0
534     Возвращает v0_
535   Ветка 1
535     Возвращает v1_
536   Ветка 2
536     Возвращает v2_
537   Ветка 3
537     Возвращает v3_
539 Возвращает v4_
```

<a id="sym-1657856"></a>

## boost::gil::detail::dynamic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 565 · function

```
element_reference_type<homogeneous_color_base<Element,Layout,K>>::type boost::gil::detail::dynamic_at_c(homogeneous_color_base<Element,Layout,K> & cb,std::size_t i)
```

AST · строки 565–570

```
568 Вызывает BOOST_ASSERT(i < K)
569 Возвращает (gil_reinterpret_cast<Element*>(&cb))[i]
```

<a id="sym-1657857"></a>

## boost::gil::detail::dynamic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 573 · function

```
element_const_reference_type<homogeneous_color_base<Element,Layout,K>>::type boost::gil::detail::dynamic_at_c(homogeneous_color_base<Element,Layout,K> const & cb,std::size_t i)
```

AST · строки 573–581

```
579 Вызывает BOOST_ASSERT(i < K)
580 Возвращает (gil_reinterpret_cast_c<const Element*>(&cb))[i]
```

<a id="sym-1657858"></a>

## boost::gil::detail::dynamic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 584 · function

```
element_reference_type<homogeneous_color_base<Element &,Layout,K>>::type boost::gil::detail::dynamic_at_c(homogeneous_color_base<Element &,Layout,K> const & cb,std::size_t i)
```

AST · строки 584–592

```
590 Вызывает BOOST_ASSERT(i < K)
591 Возвращает cb.at_c_dynamic(i)
```

<a id="sym-1657859"></a>

## boost::gil::detail::dynamic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 595 · function

```
element_const_reference_type<homogeneous_color_base<Element const &,Layout,K>>::type boost::gil::detail::dynamic_at_c(homogeneous_color_base<Element const &,Layout,K> const & cb,std::size_t i)
```

AST · строки 595–604

```
602 Вызывает BOOST_ASSERT(i < K)
603 Возвращает cb.at_c_dynamic(i)
```

<a id="sym-1657860"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 632 · function

```
std::add_lvalue_reference<E>::type boost::gil::at_c(detail::homogeneous_color_base<E,L,N> & p)
```

AST · строки 632–636

```
635 Возвращает p.at(std::integral_constant<int, K>())
```

<a id="sym-1657861"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 642 · function

```
std::add_lvalue_reference<typename std::add_const<E>::type>::type boost::gil::at_c(const detail::homogeneous_color_base<E,L,N> & p)
```

AST · строки 642–646

```
645 Возвращает p.at(std::integral_constant<int, K>())
```

<a id="sym-1657862"></a>

## boost::gil::detail::swap_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 654 · function

```
void boost::gil::detail::swap_fn::operator ()(T & x,T & y) const
```

AST · строки 654–658

```
656 Объявляет — using std::swap;
657 Вызывает swap(x, y)
```

<a id="sym-1657863"></a>

## boost::gil::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base.hpp, строка 665 · function

```
void boost::gil::swap(detail::homogeneous_color_base<E,L,N> & x,detail::homogeneous_color_base<E,L,N> & y)
```

AST · строки 665–670

```
669 Вызывает static_for_each(x, y, detail::swap_fn())
```

<a id="sym-1657864"></a>

## boost::gil::kth_semantic_element_reference_type::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 98 · function

```
type boost::gil::kth_semantic_element_reference_type::get(ColorBase & cb)
```

AST · строки 98–98

```
98 Возвращает gil::at_c<semantic_index>(cb)
```

<a id="sym-1657865"></a>

## boost::gil::kth_semantic_element_const_reference_type::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 112 · function

```
type boost::gil::kth_semantic_element_const_reference_type::get(const ColorBase & cb)
```

AST · строки 112–112

```
112 Возвращает gil::at_c<semantic_index>(cb)
```

<a id="sym-1657866"></a>

## boost::gil::semantic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 119 · function

```
std::enable_if<!std::is_const<ColorBase>::value,typename kth_semantic_element_reference_type<ColorBase,K>::type>::type boost::gil::semantic_at_c(ColorBase & p)
```

AST · строки 119–127

```
126 Возвращает kth_semantic_element_reference_type<ColorBase, K>::get(p)
```

<a id="sym-1657867"></a>

## boost::gil::semantic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 133 · function

```
kth_semantic_element_const_reference_type<ColorBase,K>::type boost::gil::semantic_at_c(ColorBase const & p)
```

AST · строки 133–137

```
136 Возвращает kth_semantic_element_const_reference_type<ColorBase, K>::get(p)
```

<a id="sym-1657868"></a>

## boost::gil::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 190 · function

```
color_element_reference_type<ColorBase,Color>::type boost::gil::get_color(ColorBase & cb,Color=Color ())
```

AST · строки 190–194

```
193 Возвращает color_element_reference_type<ColorBase,Color>::get(cb)
```

<a id="sym-1657869"></a>

## boost::gil::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 199 · function

```
color_element_const_reference_type<ColorBase,Color>::type boost::gil::get_color(const ColorBase & cb,Color=Color ())
```

AST · строки 199–203

```
202 Возвращает color_element_const_reference_type<ColorBase,Color>::get(cb)
```

<a id="sym-1657870"></a>

## boost::gil::detail::element_recursion::static_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 252 · function

```
bool boost::gil::detail::element_recursion::static_equal(const P1 & p1,const P2 & p2)
```

AST · строки 252–256

```
254 Возвращает element_recursion<N-1>::static_equal(p1,p2) && semantic_at_c<N-1>(p1)==semantic_at_c<N-1>(p2)
```

<a id="sym-1657871"></a>

## boost::gil::detail::element_recursion::static_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 259 · function

```
void boost::gil::detail::element_recursion::static_copy(const P1 & p1,P2 & p2)
```

AST · строки 259–263

```
261 Вызывает element_recursion<N-1>::static_copy(p1,p2)
262 Записывает в semantic_at_c<N-1>(p2) значение semantic_at_c<N-1>(p1)
```

<a id="sym-1657872"></a>

## boost::gil::detail::element_recursion::static_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 266 · function

```
void boost::gil::detail::element_recursion::static_fill(P & p,T2 v)
```

AST · строки 266–270

```
268 Вызывает element_recursion<N-1>::static_fill(p,v)
269 Записывает в semantic_at_c<N-1>(p) значение v
```

<a id="sym-1657873"></a>

## boost::gil::detail::element_recursion::static_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 273 · function

```
void boost::gil::detail::element_recursion::static_generate(Dst & dst,Op op)
```

AST · строки 273–277

```
275 Вызывает element_recursion<N-1>::static_generate(dst,op)
276 Записывает в semantic_at_c<N-1>(dst) значение op()
```

<a id="sym-1657874"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 285 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,Op op)
```

AST · строки 285–289

```
286 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,op));
287 Вызывает op2(semantic_at_c<N-1>(p1))
288 Возвращает op2
```

<a id="sym-1657875"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 291 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,Op op)
```

AST · строки 291–295

```
292 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,op));
293 Вызывает op2(semantic_at_c<N-1>(p1))
294 Возвращает op2
```

<a id="sym-1657876"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 298 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,P2 & p2,Op op)
```

AST · строки 298–302

```
299 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,op));
300 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2))
301 Возвращает op2
```

<a id="sym-1657877"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 304 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,const P2 & p2,Op op)
```

AST · строки 304–308

```
305 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,op));
306 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2))
307 Возвращает op2
```

<a id="sym-1657878"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 310 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,P2 & p2,Op op)
```

AST · строки 310–314

```
311 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,op));
312 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2))
313 Возвращает op2
```

<a id="sym-1657879"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 316 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,const P2 & p2,Op op)
```

AST · строки 316–320

```
317 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,op));
318 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2))
319 Возвращает op2
```

<a id="sym-1657880"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 323 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,P2 & p2,P3 & p3,Op op)
```

AST · строки 323–327

```
324 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
325 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
326 Возвращает op2
```

<a id="sym-1657881"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 329 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,P2 & p2,const P3 & p3,Op op)
```

AST · строки 329–333

```
330 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
331 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
332 Возвращает op2
```

<a id="sym-1657882"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 335 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,const P2 & p2,P3 & p3,Op op)
```

AST · строки 335–339

```
336 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
337 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
338 Возвращает op2
```

<a id="sym-1657883"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 341 · function

```
Op boost::gil::detail::element_recursion::static_for_each(P1 & p1,const P2 & p2,const P3 & p3,Op op)
```

AST · строки 341–345

```
342 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
343 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
344 Возвращает op2
```

<a id="sym-1657884"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 347 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,P2 & p2,P3 & p3,Op op)
```

AST · строки 347–351

```
348 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
349 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
350 Возвращает op2
```

<a id="sym-1657885"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 353 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,P2 & p2,const P3 & p3,Op op)
```

AST · строки 353–357

```
354 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
355 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
356 Возвращает op2
```

<a id="sym-1657886"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 359 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,const P2 & p2,P3 & p3,Op op)
```

AST · строки 359–363

```
360 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
361 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
362 Возвращает op2
```

<a id="sym-1657887"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 365 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 & p1,const P2 & p2,const P3 & p3,Op op)
```

AST · строки 365–369

```
366 Объявляет — Op op2(element_recursion<N-1>::static_for_each(p1,p2,p3,op));
367 Вызывает op2(semantic_at_c<N-1>(p1), semantic_at_c<N-1>(p2), semantic_at_c<N-1>(p3))
368 Возвращает op2
```

<a id="sym-1657888"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 372 · function

```
Op boost::gil::detail::element_recursion::static_transform(P1 & src,Dst & dst,Op op)
```

AST · строки 372–376

```
373 Объявляет — Op op2(element_recursion<N-1>::static_transform(src,dst,op));
374 Записывает в semantic_at_c<N-1>(dst) значение op2(semantic_at_c<N-1>(src))
375 Возвращает op2
```

<a id="sym-1657889"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 378 · function

```
Op boost::gil::detail::element_recursion::static_transform(const P1 & src,Dst & dst,Op op)
```

AST · строки 378–382

```
379 Объявляет — Op op2(element_recursion<N-1>::static_transform(src,dst,op));
380 Записывает в semantic_at_c<N-1>(dst) значение op2(semantic_at_c<N-1>(src))
381 Возвращает op2
```

<a id="sym-1657890"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 385 · function

```
Op boost::gil::detail::element_recursion::static_transform(P1 & src1,P2 & src2,Dst & dst,Op op)
```

AST · строки 385–389

```
386 Объявляет — Op op2(element_recursion<N-1>::static_transform(src1,src2,dst,op));
387 Записывает в semantic_at_c<N-1>(dst) значение op2(semantic_at_c<N-1>(src1), semantic_at_c<N-1>(src2))
388 Возвращает op2
```

<a id="sym-1657891"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 391 · function

```
Op boost::gil::detail::element_recursion::static_transform(P1 & src1,const P2 & src2,Dst & dst,Op op)
```

AST · строки 391–395

```
392 Объявляет — Op op2(element_recursion<N-1>::static_transform(src1,src2,dst,op));
393 Записывает в semantic_at_c<N-1>(dst) значение op2(semantic_at_c<N-1>(src1), semantic_at_c<N-1>(src2))
394 Возвращает op2
```

<a id="sym-1657892"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 397 · function

```
Op boost::gil::detail::element_recursion::static_transform(const P1 & src1,P2 & src2,Dst & dst,Op op)
```

AST · строки 397–401

```
398 Объявляет — Op op2(element_recursion<N-1>::static_transform(src1,src2,dst,op));
399 Записывает в semantic_at_c<N-1>(dst) значение op2(semantic_at_c<N-1>(src1), semantic_at_c<N-1>(src2))
400 Возвращает op2
```

<a id="sym-1657893"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 403 · function

```
Op boost::gil::detail::element_recursion::static_transform(const P1 & src1,const P2 & src2,Dst & dst,Op op)
```

AST · строки 403–407

```
404 Объявляет — Op op2(element_recursion<N-1>::static_transform(src1,src2,dst,op));
405 Записывает в semantic_at_c<N-1>(dst) значение op2(semantic_at_c<N-1>(src1), semantic_at_c<N-1>(src2))
406 Возвращает op2
```

<a id="sym-1657894"></a>

## boost::gil::detail::element_recursion::static_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 414 · function

```
bool boost::gil::detail::element_recursion::static_equal(const P1 &,const P2 &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 414–414

```
414 Возвращает true
```

<a id="sym-1657895"></a>

## boost::gil::detail::element_recursion::static_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 417 · function

```
void boost::gil::detail::element_recursion::static_copy(const P1 &,const P2 &)
```

AST · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-1657896"></a>

## boost::gil::detail::element_recursion::static_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 420 · function

```
void boost::gil::detail::element_recursion::static_fill(const P &,T2)
```

AST · строки 420–420

```
420 Пустое тело функции.
```

<a id="sym-1657897"></a>

## boost::gil::detail::element_recursion::static_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 423 · function

```
void boost::gil::detail::element_recursion::static_generate(const Dst &,Op)
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-1657898"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 426 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 &,Op op)
```

AST · строки 426–426

```
426 Возвращает op
```

<a id="sym-1657899"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 429 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 &,const P2 &,Op op)
```

AST · строки 429–429

```
429 Возвращает op
```

<a id="sym-1657900"></a>

## boost::gil::detail::element_recursion::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 432 · function

```
Op boost::gil::detail::element_recursion::static_for_each(const P1 &,const P2 &,const P3 &,Op op)
```

AST · строки 432–432

```
432 Возвращает op
```

<a id="sym-1657901"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 435 · function

```
Op boost::gil::detail::element_recursion::static_transform(const P1 &,const Dst &,Op op)
```

AST · строки 435–435

```
435 Возвращает op
```

<a id="sym-1657902"></a>

## boost::gil::detail::element_recursion::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 438 · function

```
Op boost::gil::detail::element_recursion::static_transform(const P1 &,const P2 &,const Dst &,Op op)
```

AST · строки 438–438

```
438 Возвращает op
```

<a id="sym-1657903"></a>

## boost::gil::detail::mutable_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 443 · function

```
Q const & boost::gil::detail::mutable_min(Q const & x,Q const & y)
```

AST · строки 443–443

```
443 Возвращает x<y ? x : y
```

<a id="sym-1657904"></a>

## boost::gil::detail::mutable_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 446 · function

```
Q & boost::gil::detail::mutable_min(Q & x,Q & y)
```

AST · строки 446–446

```
446 Возвращает x<y ? x : y
```

<a id="sym-1657905"></a>

## boost::gil::detail::mutable_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 449 · function

```
Q const & boost::gil::detail::mutable_max(Q const & x,Q const & y)
```

AST · строки 449–449

```
449 Возвращает x<y ? y : x
```

<a id="sym-1657906"></a>

## boost::gil::detail::mutable_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 452 · function

```
Q & boost::gil::detail::mutable_max(Q & x,Q & y)
```

AST · строки 452–452

```
452 Возвращает x<y ? y : x
```

<a id="sym-1657907"></a>

## boost::gil::detail::min_max_recur::max_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 460 · function

```
element_const_reference_type<P>::type boost::gil::detail::min_max_recur::max_(P const & p)
```

AST · строки 460–463

```
462 Возвращает mutable_max(min_max_recur<N-1>::max_(p),semantic_at_c<N-1>(p))
```

<a id="sym-1657908"></a>

## boost::gil::detail::min_max_recur::max_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 466 · function

```
element_reference_type<P>::type boost::gil::detail::min_max_recur::max_(P & p)
```

AST · строки 466–469

```
468 Возвращает mutable_max(min_max_recur<N-1>::max_(p),semantic_at_c<N-1>(p))
```

<a id="sym-1657909"></a>

## boost::gil::detail::min_max_recur::min_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 472 · function

```
element_const_reference_type<P>::type boost::gil::detail::min_max_recur::min_(P const & p)
```

AST · строки 472–475

```
474 Возвращает mutable_min(min_max_recur<N-1>::min_(p),semantic_at_c<N-1>(p))
```

<a id="sym-1657910"></a>

## boost::gil::detail::min_max_recur::min_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 478 · function

```
element_reference_type<P>::type boost::gil::detail::min_max_recur::min_(P & p)
```

AST · строки 478–481

```
480 Возвращает mutable_min(min_max_recur<N-1>::min_(p),semantic_at_c<N-1>(p))
```

<a id="sym-1657911"></a>

## boost::gil::detail::min_max_recur::max_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 489 · function

```
element_const_reference_type<P>::type boost::gil::detail::min_max_recur::max_(P const & p)
```

AST · строки 489–489

```
489 Возвращает semantic_at_c<0>(p)
```

<a id="sym-1657912"></a>

## boost::gil::detail::min_max_recur::max_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 492 · function

```
element_reference_type<P>::type boost::gil::detail::min_max_recur::max_(P & p)
```

AST · строки 492–492

```
492 Возвращает semantic_at_c<0>(p)
```

<a id="sym-1657913"></a>

## boost::gil::detail::min_max_recur::min_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 495 · function

```
element_const_reference_type<P>::type boost::gil::detail::min_max_recur::min_(P const & p)
```

AST · строки 495–495

```
495 Возвращает semantic_at_c<0>(p)
```

<a id="sym-1657914"></a>

## boost::gil::detail::min_max_recur::min_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 498 · function

```
element_reference_type<P>::type boost::gil::detail::min_max_recur::min_(P & p)
```

AST · строки 498–498

```
498 Возвращает semantic_at_c<0>(p)
```

<a id="sym-1657915"></a>

## boost::gil::static_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 517 · function

```
element_const_reference_type<P>::type boost::gil::static_max(P const & p)
```

AST · строки 517–517

```
517 Возвращает detail::min_max_recur<size<P>::value>::max_(p)
```

<a id="sym-1657916"></a>

## boost::gil::static_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 521 · function

```
element_reference_type<P>::type boost::gil::static_max(P & p)
```

AST · строки 521–521

```
521 Возвращает detail::min_max_recur<size<P>::value>::max_(p)
```

<a id="sym-1657917"></a>

## boost::gil::static_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 525 · function

```
element_const_reference_type<P>::type boost::gil::static_min(P const & p)
```

AST · строки 525–525

```
525 Возвращает detail::min_max_recur<size<P>::value>::min_(p)
```

<a id="sym-1657918"></a>

## boost::gil::static_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 529 · function

```
element_reference_type<P>::type boost::gil::static_min(P & p)
```

AST · строки 529–529

```
529 Возвращает detail::min_max_recur<size<P>::value>::min_(p)
```

<a id="sym-1657919"></a>

## boost::gil::static_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 549 · function

```
BOOST_FORCEINLINE bool boost::gil::static_equal(P1 const & p1,const P2 & p2)
```

AST · строки 549–549

```
549 Возвращает detail::element_recursion<size<P1>::value>::static_equal(p1,p2)
```

<a id="sym-1657920"></a>

## boost::gil::static_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 570 · function

```
BOOST_FORCEINLINE void boost::gil::static_copy(const Src & src,Dst & dst)
```

AST · строки 570–573

```
572 Вызывает detail::element_recursion<size<Dst>::value>::static_copy(src, dst)
```

<a id="sym-1657921"></a>

## boost::gil::static_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 591 · function

```
BOOST_FORCEINLINE void boost::gil::static_fill(P & p,const V & v)
```

AST · строки 591–594

```
593 Вызывает detail::element_recursion<size<P>::value>::static_fill(p,v)
```

<a id="sym-1657922"></a>

## boost::gil::static_generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 619 · function

```
BOOST_FORCEINLINE void boost::gil::static_generate(P1 & dst,Op op)
```

AST · строки 619–619

```
619 Вызывает detail::element_recursion<size<P1>::value>::static_generate(dst,op)
```

<a id="sym-1657923"></a>

## boost::gil::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 651 · function

```
BOOST_FORCEINLINE Op boost::gil::static_transform(Src & src,Dst & dst,Op op)
```

AST · строки 651–651

```
651 Возвращает detail::element_recursion<size<Dst>::value>::static_transform(src,dst,op)
```

<a id="sym-1657924"></a>

## boost::gil::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 654 · function

```
BOOST_FORCEINLINE Op boost::gil::static_transform(const Src & src,Dst & dst,Op op)
```

AST · строки 654–654

```
654 Возвращает detail::element_recursion<size<Dst>::value>::static_transform(src,dst,op)
```

<a id="sym-1657925"></a>

## boost::gil::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 658 · function

```
BOOST_FORCEINLINE Op boost::gil::static_transform(P2 & p2,P3 & p3,Dst & dst,Op op)
```

AST · строки 658–658

```
658 Возвращает detail::element_recursion<size<Dst>::value>::static_transform(p2,p3,dst,op)
```

<a id="sym-1657926"></a>

## boost::gil::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 661 · function

```
BOOST_FORCEINLINE Op boost::gil::static_transform(P2 & p2,const P3 & p3,Dst & dst,Op op)
```

AST · строки 661–661

```
661 Возвращает detail::element_recursion<size<Dst>::value>::static_transform(p2,p3,dst,op)
```

<a id="sym-1657927"></a>

## boost::gil::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 664 · function

```
BOOST_FORCEINLINE Op boost::gil::static_transform(const P2 & p2,P3 & p3,Dst & dst,Op op)
```

AST · строки 664–664

```
664 Возвращает detail::element_recursion<size<Dst>::value>::static_transform(p2,p3,dst,op)
```

<a id="sym-1657928"></a>

## boost::gil::static_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 667 · function

```
BOOST_FORCEINLINE Op boost::gil::static_transform(const P2 & p2,const P3 & p3,Dst & dst,Op op)
```

AST · строки 667–667

```
667 Возвращает detail::element_recursion<size<Dst>::value>::static_transform(p2,p3,dst,op)
```

<a id="sym-1657929"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 698 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,Op op)
```

AST · строки 698–698

```
698 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,op)
```

<a id="sym-1657930"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 701 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,Op op)
```

AST · строки 701–701

```
701 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,op)
```

<a id="sym-1657931"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 705 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,P2 & p2,Op op)
```

AST · строки 705–705

```
705 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,op)
```

<a id="sym-1657932"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 708 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,const P2 & p2,Op op)
```

AST · строки 708–708

```
708 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,op)
```

<a id="sym-1657933"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 711 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,P2 & p2,Op op)
```

AST · строки 711–711

```
711 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,op)
```

<a id="sym-1657934"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 714 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,const P2 & p2,Op op)
```

AST · строки 714–714

```
714 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,op)
```

<a id="sym-1657935"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 718 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,P2 & p2,P3 & p3,Op op)
```

AST · строки 718–718

```
718 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657936"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 721 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,P2 & p2,const P3 & p3,Op op)
```

AST · строки 721–721

```
721 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657937"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 724 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,const P2 & p2,P3 & p3,Op op)
```

AST · строки 724–724

```
724 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657938"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 727 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(P1 & p1,const P2 & p2,const P3 & p3,Op op)
```

AST · строки 727–727

```
727 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657939"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 730 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,P2 & p2,P3 & p3,Op op)
```

AST · строки 730–730

```
730 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657940"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 733 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,P2 & p2,const P3 & p3,Op op)
```

AST · строки 733–733

```
733 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657941"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 736 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,const P2 & p2,P3 & p3,Op op)
```

AST · строки 736–736

```
736 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657942"></a>

## boost::gil::static_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_base_algorithm.hpp, строка 739 · function

```
BOOST_FORCEINLINE Op boost::gil::static_for_each(const P1 & p1,const P2 & p2,const P3 & p3,Op op)
```

AST · строки 739–739

```
739 Возвращает detail::element_recursion<size<P1>::value>::static_for_each(p1,p2,p3,op)
```

<a id="sym-1657943"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 54 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 54–56

```
55 Вызывает static_for_each(src,dst,default_channel_converter())
```

<a id="sym-1657944"></a>

## boost::gil::detail::rgb_to_luminance_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 66 · function

```
GrayChannelValue boost::gil::detail::rgb_to_luminance_fn::operator ()(const RedChannel & red,const GreenChannel & green,const BlueChannel & blue) const
```

AST · строки 66–72

```
68 Возвращает channel_convert<GrayChannelValue>(float32_t( channel_convert<float32_t>(red )*0.30f + channel_convert<float32_t>(green)*0.59f + channel_convert<float32_t>(blue )*0.11f) )
```

<a id="sym-1657945"></a>

## boost::gil::detail::rgb_to_luminance_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 78 · function

```
GrayChannelValue boost::gil::detail::rgb_to_luminance_fn::operator ()(uint8_t red,uint8_t green,uint8_t blue) const
```

AST · строки 78–82

```
80 Возвращает channel_convert<GrayChannelValue>(uint8_t( ((uint32_t(red )*4915 + uint32_t(green)*9667 + uint32_t(blue )*1802) + 8192) >> 14))
```

<a id="sym-1657946"></a>

## boost::gil::detail::rgb_to_luminance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 86 · function

```
channel_traits<GrayChannel>::value_type boost::gil::detail::rgb_to_luminance(const RedChannel & red,const GreenChannel & green,const BlueChannel & blue)
```

AST · строки 86–90

```
88 Возвращает rgb_to_luminance_fn<RedChannel,GreenChannel,BlueChannel, typename channel_traits<GrayChannel>::value_type>()(red,green,blue)
```

<a id="sym-1657947"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 99 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 99–106

```
100 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type<P2, red_t >::type>(get_color(src,gray_color_t()))
102 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type<P2, green_t>::type>(get_color(src,gray_color_t()))
104 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type<P2, blue_t >::type>(get_color(src,gray_color_t()))
```

<a id="sym-1657948"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 116 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 116–125

```
117 Записывает в get_color(dst,cyan_t()) значение channel_traits<typename color_element_type<P2, cyan_t >::type>::min_value()
119 Записывает в get_color(dst,magenta_t()) значение channel_traits<typename color_element_type<P2, magenta_t>::type>::min_value()
121 Записывает в get_color(dst,yellow_t()) значение channel_traits<typename color_element_type<P2, yellow_t >::type>::min_value()
123 Записывает в get_color(dst,black_t()) значение channel_convert<typename color_element_type<P2, black_t >::type>(get_color(src,gray_color_t()))
```

<a id="sym-1657949"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 133 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 133–138

```
134 Записывает в get_color(dst,gray_color_t()) значение detail::rgb_to_luminance<typename color_element_type<P2,gray_color_t>::type>( get_color(src,red_t()), get_color(src,green_t()), get_color(src,blue_t()) )
```

<a id="sym-1657950"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 160 · function

```
void boost::gil::default_color_converter_impl::operator ()(SrcPixel const & src,DstPixel & dst) const
```

AST · строки 160–196

```
162 Операция — using src_t = typename channel_type<SrcPixel>::type;
163 Объявляет — src_t const r = get_color(src, red_t());
164 Объявляет — src_t const g = get_color(src, green_t());
165 Объявляет — src_t const b = get_color(src, blue_t());
167 Операция — using uint_t = typename channel_type<cmyk8_pixel_t>::type;
168 Объявляет — uint_t c = channel_invert(channel_convert<uint_t>(r));
169 Объявляет — uint_t m = channel_invert(channel_convert<uint_t>(g));
170 Объявляет — uint_t y = channel_invert(channel_convert<uint_t>(b));
171 Объявляет — uint_t k = (std::min)(c,(std::min)(m,y));
175 Объявляет — uint_t const dst_max = channel_traits<uint_t>::max_value();
176 Объявляет — uint_t const s_div = static_cast<uint_t>(dst_max - k);
177 Если (s_div != 0)
179   Объявляет — double const s = dst_max / static_cast<double>(s_div);
180   Записывает в c значение static_cast<uint_t>((c - k) * s)
181   Записывает в m значение static_cast<uint_t>((m - k) * s)
182   Записывает в y значение static_cast<uint_t>((y - k) * s)
184 Иначе
187   Записывает в c значение channel_traits<uint_t>::min_value()
188   Записывает в m значение channel_traits<uint_t>::min_value()
189   Записывает в y значение channel_traits<uint_t>::min_value()
191 Операция — using dst_t = typename channel_type<DstPixel>::type;
192 Записывает в get_color(dst, cyan_t()) значение channel_convert<dst_t>(c)
193 Записывает в get_color(dst, magenta_t()) значение channel_convert<dst_t>(m)
194 Записывает в get_color(dst, yellow_t()) значение channel_convert<dst_t>(y)
195 Записывает в get_color(dst, black_t()) значение channel_convert<dst_t>(k)
```

<a id="sym-1657951"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 209 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 209–226

```
210 Операция — using T1 = typename channel_type<P1>::type;
211 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type<P2,red_t>::type>( channel_invert<T1>( (std::min)(channel_traits<T1>::max_value(), T1(channel_multiply(get_color(src,cyan_t()),channel_invert(get_color(src,black_t())))+get_color(src,black_t())))))
216 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type<P2,green_t>::type>( channel_invert<T1>( (std::min)(channel_traits<T1>::max_value(), T1(channel_multiply(get_color(src,magenta_t()),channel_invert(get_color(src,black_t())))+get_color(src,black_t())))))
221 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type<P2,blue_t>::type>( channel_invert<T1>( (std::min)(channel_traits<T1>::max_value(), T1(channel_multiply(get_color(src,yellow_t()),channel_invert(get_color(src,black_t())))+get_color(src,black_t())))))
```

<a id="sym-1657952"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 237 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 237–249

```
238 Записывает в get_color(dst,gray_color_t()) значение channel_convert<typename color_element_type<P2,gray_color_t>::type>( channel_multiply( channel_invert( detail::rgb_to_luminance<typename color_element_type<P1,black_t>::type>( get_color(src,cyan_t()), get_color(src,magenta_t()), get_color(src,yellow_t()) ) ), channel_invert(get_color(src,black_t()))))
```

<a id="sym-1657953"></a>

## boost::gil::detail::alpha_or_max_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 255 · function

```
channel_type<Pixel>::type boost::gil::detail::alpha_or_max_impl(Pixel const & p,std::true_type)
```

AST · строки 255–258

```
257 Возвращает get_color(p,alpha_t())
```

<a id="sym-1657954"></a>

## boost::gil::detail::alpha_or_max_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 260 · function

```
channel_type<Pixel>::type boost::gil::detail::alpha_or_max_impl(Pixel const &,std::false_type)
```

AST · строки 260–263

```
262 Возвращает channel_traits<typename channel_type<Pixel>::type>::max_value()
```

<a id="sym-1657955"></a>

## boost::gil::alpha_or_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 269 · function

```
channel_type<Pixel>::type boost::gil::alpha_or_max(Pixel const & p)
```

AST · строки 269–274

```
271 Возвращает detail::alpha_or_max_impl( p, mp11::mp_contains<typename color_space_type<Pixel>::type, alpha_t>())
```

<a id="sym-1657956"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 282 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 282–290

```
283 Операция — using T2 = typename channel_type<P2>::type;
284 Объявляет — pixel<T2,rgb_layout_t> tmp;
285 Вызывает default_color_converter_impl<C1,rgb_t>()(src,tmp)
286 Записывает в get_color(dst,red_t()) значение get_color(tmp,red_t())
287 Записывает в get_color(dst,green_t()) значение get_color(tmp,green_t())
288 Записывает в get_color(dst,blue_t()) значение get_color(tmp,blue_t())
289 Записывает в get_color(dst,alpha_t()) значение channel_convert<T2>(alpha_or_max(src))
```

<a id="sym-1657957"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 302 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 302–309

```
303 Операция — using T1 = typename channel_type<P1>::type;
304 Вызывает default_color_converter_impl<rgb_t,C2>()( pixel<T1,rgb_layout_t>(channel_multiply(get_color(src,red_t()), get_color(src,alpha_t())), channel_multiply(get_color(src,green_t()),get_color(src,alpha_t())), channel_multiply(get_color(src,blue_t()), get_color(src,alpha_t()))) ,dst)
```

<a id="sym-1657958"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 317 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 317–319

```
318 Вызывает static_for_each(src,dst,default_channel_converter())
```

<a id="sym-1657959"></a>

## boost::gil::default_color_converter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 330 · function

```
void boost::gil::default_color_converter::operator ()(const SrcP & src,DstP & dst) const
```

AST · строки 330–334

```
331 Операция — using SrcColorSpace = typename color_space_type<SrcP>::type;
332 Операция — using DstColorSpace = typename color_space_type<DstP>::type;
333 Вызывает default_color_converter_impl<SrcColorSpace,DstColorSpace>()(src,dst)
```

<a id="sym-1657960"></a>

## boost::gil::color_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/color_convert.hpp, строка 342 · function

```
void boost::gil::color_convert(const SrcP & src,DstP & dst)
```

AST · строки 342–344

```
343 Вызывает default_color_converter()(src,dst)
```

<a id="sym-1657961"></a>

## boost::gil::DefaultConstructible::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 45 · function

```
void boost::gil::DefaultConstructible::constraints()
```

AST · строки 45–48

```
47 Вызывает function_requires<boost::DefaultConstructibleConcept<T>>()
```

<a id="sym-1657962"></a>

## boost::gil::CopyConstructible::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 64 · function

```
void boost::gil::CopyConstructible::constraints()
```

AST · строки 64–67

```
66 Вызывает function_requires<boost::CopyConstructibleConcept<T>>()
```

<a id="sym-1657963"></a>

## boost::gil::Assignable::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 83 · function

```
void boost::gil::Assignable::constraints()
```

AST · строки 83–86

```
85 Вызывает function_requires<boost::AssignableConcept<T>>()
```

<a id="sym-1657964"></a>

## boost::gil::EqualityComparable::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 102 · function

```
void boost::gil::EqualityComparable::constraints()
```

AST · строки 102–105

```
104 Вызывает function_requires<boost::EqualityComparableConcept<T>>()
```

<a id="sym-1657965"></a>

## boost::gil::Swappable::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 120 · function

```
void boost::gil::Swappable::constraints()
```

AST · строки 120–124

```
122 Объявляет — using std::swap;
123 Вызывает swap(x,y)
```

<a id="sym-1657966"></a>

## boost::gil::Regular::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 143 · function

```
void boost::gil::Regular::constraints()
```

AST · строки 143–150

```
145 Вызывает gil_function_requires< boost::DefaultConstructibleConcept<T>>()
146 Вызывает gil_function_requires< boost::CopyConstructibleConcept<T>>()
147 Вызывает gil_function_requires< boost::EqualityComparableConcept<T>>()
148 Вызывает gil_function_requires< boost::AssignableConcept<T>>()
149 Вызывает gil_function_requires< Swappable<T>>()
```

<a id="sym-1657967"></a>

## boost::gil::Metafunction::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 165 · function

```
void boost::gil::Metafunction::constraints()
```

AST · строки 165–168

```
167 Операция — using type = typename T::type;
```

<a id="sym-1657968"></a>

## boost::gil::SameType::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/basic.hpp, строка 180 · function

```
void boost::gil::SameType::constraints()
```

AST · строки 180–183

```
182 Операция — static_assert(std::is_same<T, U>::value, "");
```

<a id="sym-1657969"></a>

## boost::gil::channel_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 38 · prototype

```
channel_traits<DstT>::value_type boost::gil::channel_convert(SrcT const & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657970"></a>

## boost::gil::ChannelConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 76 · function

```
void boost::gil::ChannelConcept::constraints()
```

AST · строки 76–88

```
78 Вызывает gil_function_requires<boost::EqualityComparableConcept<T>>()
80 Операция — using v = typename channel_traits<T>::value_type;
81 Операция — using r = typename channel_traits<T>::reference;
82 Операция — using p = typename channel_traits<T>::pointer;
83 Операция — using cr = typename channel_traits<T>::const_reference;
84 Операция — using cp = typename channel_traits<T>::const_pointer;
86 Вызывает channel_traits<T>::min_value()
87 Вызывает channel_traits<T>::max_value()
```

<a id="sym-1657971"></a>

## boost::gil::detail::ChannelIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 100 · function

```
void boost::gil::detail::ChannelIsMutableConcept::constraints()
```

AST · строки 100–105

```
102 Записывает в c1 значение c2
103 Объявляет — using std::swap;
104 Вызывает swap(c1, c2)
```

<a id="sym-1657972"></a>

## boost::gil::MutableChannelConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 120 · function

```
void boost::gil::MutableChannelConcept::constraints()
```

AST · строки 120–124

```
122 Вызывает gil_function_requires<ChannelConcept<T>>()
123 Вызывает gil_function_requires<detail::ChannelIsMutableConcept<T>>()
```

<a id="sym-1657973"></a>

## boost::gil::ChannelValueConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 135 · function

```
void boost::gil::ChannelValueConcept::constraints()
```

AST · строки 135–139

```
137 Вызывает gil_function_requires<ChannelConcept<T>>()
138 Вызывает gil_function_requires<Regular<T>>()
```

<a id="sym-1657974"></a>

## boost::gil::ChannelsCompatibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 175 · function

```
void boost::gil::ChannelsCompatibleConcept::constraints()
```

AST · строки 175–178

```
177 Операция — static_assert(channels_are_compatible<Channel1, Channel2>::value, "");
```

<a id="sym-1657975"></a>

## boost::gil::ChannelConvertibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/channel.hpp, строка 195 · function

```
void boost::gil::ChannelConvertibleConcept::constraints()
```

AST · строки 195–201

```
197 Вызывает gil_function_requires<ChannelConcept<SrcChannel>>()
198 Вызывает gil_function_requires<MutableChannelConcept<DstChannel>>()
199 Записывает в dst значение channel_convert<DstChannel, SrcChannel>(src)
200 Вызывает ignore_unused_variable_warning(dst)
```

<a id="sym-1657976"></a>

## boost::gil::ColorSpaceConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color.hpp, строка 39 · function

```
void boost::gil::ColorSpaceConcept::constraints()
```

AST · строки 39–44

```
40 Пустое тело функции.
```

<a id="sym-1657977"></a>

## boost::gil::ColorSpacesCompatibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color.hpp, строка 62 · function

```
void boost::gil::ColorSpacesCompatibleConcept::constraints()
```

AST · строки 62–65

```
64 Операция — static_assert(color_spaces_are_compatible<CS1, CS2>::value, "");
```

<a id="sym-1657978"></a>

## boost::gil::ChannelMappingConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color.hpp, строка 80 · function

```
void boost::gil::ChannelMappingConcept::constraints()
```

AST · строки 80–86

```
81 Пустое тело функции.
```

<a id="sym-1657979"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 41 · prototype

```
std::add_lvalue_reference<E>::type boost::gil::at_c(detail::homogeneous_color_base<E,L,N> & p)
```

[Разбор связанной реализации](symbols-1658.md#sym-1657860)

<a id="sym-1657980"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 45 · prototype

```
std::add_lvalue_reference<typename std::add_const<E>::type>::type boost::gil::at_c(detail::homogeneous_color_base<E,L,N> const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657981"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 52 · prototype

```
kth_element_reference_type<packed_pixel<P,C,L>,K>::type boost::gil::at_c(packed_pixel<P,C,L> & p)
```

[Разбор связанной реализации](symbols-1660.md#sym-1659380)

<a id="sym-1657982"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 56 · prototype

```
kth_element_const_reference_type<packed_pixel<P,C,L>,K>::type boost::gil::at_c(packed_pixel<P,C,L> const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657983"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 63 · prototype

```
kth_element_reference_type<bit_aligned_pixel_reference<B,C,L,M>,K>::type boost::gil::at_c(bit_aligned_pixel_reference<B,C,L,M> const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1657984"></a>

## boost::gil::semantic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 72 · prototype

```
std::enable_if<!std::is_const<ColorBase>::value,typename kth_semantic_element_reference_type<ColorBase,K>::type>::type boost::gil::semantic_at_c(ColorBase & p)
```

[Разбор связанной реализации](symbols-1658.md#sym-1657866)

Комментарий исходника

```
Forward declarations of semantic_at_c
```

<a id="sym-1657985"></a>

## boost::gil::semantic_at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 80 · prototype

```
kth_semantic_element_const_reference_type<ColorBase,K>::type boost::gil::semantic_at_c(ColorBase const & p)
```

[Разбор связанной реализации](symbols-1658.md#sym-1657867)

<a id="sym-1657986"></a>

## boost::gil::ColorBaseConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 139 · function

```
void boost::gil::ColorBaseConcept::constraints()
```

AST · строки 139–163

```
141 Вызывает gil_function_requires<CopyConstructible<ColorBase>>()
142 Вызывает gil_function_requires<EqualityComparable<ColorBase>>()
144 Операция — using color_space_t = typename ColorBase::layout_t::color_space_t;
145 Вызывает gil_function_requires<ColorSpaceConcept<color_space_t>>()
147 Операция — using channel_mapping_t = typename ColorBase::layout_t::channel_mapping_t;
150 Объявляет — static const int num_elements = size<ColorBase>::value;
152 Операция — using TN = typename kth_element_type<ColorBase, num_elements - 1>::type;
153 Операция — using RN = typename kth_element_const_reference_type<ColorBase, num_elements - 1>::type;
155 Объявляет — RN r = gil::at_c<num_elements - 1>(cb);
156 Вызывает boost::ignore_unused(r)
159 Вызывает semantic_at_c<0>(cb)
160 Вызывает semantic_at_c<num_elements-1>(cb)
```

<a id="sym-1657987"></a>

## boost::gil::MutableColorBaseConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 185 · function

```
void boost::gil::MutableColorBaseConcept::constraints()
```

AST · строки 185–195

```
187 Вызывает gil_function_requires<ColorBaseConcept<ColorBase>>()
188 Вызывает gil_function_requires<Assignable<ColorBase>>()
189 Вызывает gil_function_requires<Swappable<ColorBase>>()
191 Операция — using R0 = typename kth_element_reference_type<ColorBase, 0>::type;
193 Объявляет — R0 r = gil::at_c<0>(cb);
194 Записывает в gil::at_c<0>(cb) значение r
```

<a id="sym-1657988"></a>

## boost::gil::ColorBaseValueConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 209 · function

```
void boost::gil::ColorBaseValueConcept::constraints()
```

AST · строки 209–213

```
211 Вызывает gil_function_requires<MutableColorBaseConcept<ColorBase>>()
212 Вызывает gil_function_requires<Regular<ColorBase>>()
```

<a id="sym-1657989"></a>

## boost::gil::HomogeneousColorBaseConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 229 · function

```
void boost::gil::HomogeneousColorBaseConcept::constraints()
```

AST · строки 229–243

```
231 Вызывает gil_function_requires<ColorBaseConcept<ColorBase>>()
233 Объявляет — static const int num_elements = size<ColorBase>::value;
235 Операция — using T0 = typename kth_element_type<ColorBase, 0>::type;
236 Операция — using TN = typename kth_element_type<ColorBase, num_elements - 1>::type;
238 Операция — static_assert(std::is_same<T0, TN>::value, "");
240 Операция — using R0 = typename kth_element_const_reference_type<ColorBase, 0>::type;
241 Объявляет — R0 r = dynamic_at_c(cb, 0);
242 Вызывает boost::ignore_unused(r)
```

<a id="sym-1657990"></a>

## boost::gil::MutableHomogeneousColorBaseConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 259 · function

```
void boost::gil::MutableHomogeneousColorBaseConcept::constraints()
```

AST · строки 259–267

```
261 Вызывает gil_function_requires<ColorBaseConcept<ColorBase>>()
262 Вызывает gil_function_requires<HomogeneousColorBaseConcept<ColorBase>>()
263 Операция — using R0 = typename kth_element_reference_type<ColorBase, 0>::type;
264 Объявляет — R0 r = dynamic_at_c(cb, 0);
265 Вызывает boost::ignore_unused(r)
266 Записывает в dynamic_at_c(cb, 0) значение dynamic_at_c(cb, 0)
```

<a id="sym-1657991"></a>

## boost::gil::HomogeneousColorBaseValueConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 284 · function

```
void boost::gil::HomogeneousColorBaseValueConcept::constraints()
```

AST · строки 284–288

```
286 Вызывает gil_function_requires<MutableHomogeneousColorBaseConcept<ColorBase>>()
287 Вызывает gil_function_requires<Regular<ColorBase>>()
```

<a id="sym-1657992"></a>

## boost::gil::ColorBasesCompatibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/color_base.hpp, строка 305 · function

```
void boost::gil::ColorBasesCompatibleConcept::constraints()
```

AST · строки 305–316

```
307 Операция — static_assert(std::is_same < typename ColorBase1::layout_t::color_space_t, typename ColorBase2::layout_t::color_space_t >::value, "");
```

<a id="sym-1657993"></a>

## boost::gil::gil_function_requires

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/concept_check.hpp, строка 50 · function

```
void boost::gil::gil_function_requires()
```

AST · строки 50–50

```
50 Вызывает function_requires<Concept>()
```

<a id="sym-1657994"></a>

## boost::gil::detail::initialize_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/detail/utility.hpp, строка 15 · function

```
void boost::gil::detail::initialize_it(T &)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1657995"></a>

## boost::gil::HasDynamicXStepTypeConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/dynamic_step.hpp, строка 41 · function

```
void boost::gil::HasDynamicXStepTypeConcept::constraints()
```

AST · строки 41–45

```
43 Операция — using type = typename dynamic_x_step_type<T>::type;
44 Вызывает ignore_unused_variable_warning(type{})
```

<a id="sym-1657996"></a>

## boost::gil::HasDynamicYStepTypeConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/dynamic_step.hpp, строка 61 · function

```
void boost::gil::HasDynamicYStepTypeConcept::constraints()
```

AST · строки 61–65

```
63 Операция — using type = typename dynamic_y_step_type<T>::type;
64 Вызывает ignore_unused_variable_warning(type{})
```

<a id="sym-1657997"></a>

## boost::gil::RandomAccessNDImageConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image.hpp, строка 59 · function

```
void boost::gil::RandomAccessNDImageConcept::constraints()
```

AST · строки 59–84

```
61 Вызывает gil_function_requires<Regular<Image>>()
63 Операция — using view_t = typename Image::view_t;
64 Вызывает gil_function_requires<MutableRandomAccessNDImageViewConcept<view_t>>()
66 Операция — using const_view_t = typename Image::const_view_t;
67 Операция — using pixel_t = typename Image::value_type;
68 Операция — using point_t = typename Image::point_t;
69 Вызывает gil_function_requires<PointNDConcept<point_t>>()
71 Объявляет — const_view_t cv = const_view(image);
72 Вызывает ignore_unused_variable_warning(cv)
73 Объявляет — view_t v = view(image);
74 Вызывает ignore_unused_variable_warning(v)
76 Объявляет — pixel_t fill_value;
77 Объявляет — point_t pt = image.dimensions();
78 Объявляет — Image image1(pt);
79 Объявляет — Image image2(pt, 1);
80 Объявляет — Image image3(pt, fill_value, 1);
81 Вызывает image.recreate(pt)
82 Вызывает image.recreate(pt, 1)
83 Вызывает image.recreate(pt, fill_value, 1)
```

<a id="sym-1657998"></a>

## boost::gil::RandomAccess2DImageConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image.hpp, строка 111 · function

```
void boost::gil::RandomAccess2DImageConcept::constraints()
```

AST · строки 111–129

```
113 Вызывает gil_function_requires<RandomAccessNDImageConcept<Image>>()
114 Операция — using x_coord_t = typename Image::x_coord_t;
115 Операция — using y_coord_t = typename Image::y_coord_t;
116 Операция — using value_t = typename Image::value_type;
118 Вызывает gil_function_requires<MutableRandomAccess2DImageViewConcept<typename Image::view_t>>()
120 Объявляет — x_coord_t w=image.width();
121 Объявляет — y_coord_t h=image.height();
122 Объявляет — value_t fill_value;
123 Объявляет — Image im1(w,h);
124 Объявляет — Image im2(w,h,1);
125 Объявляет — Image im3(w,h,fill_value,1);
126 Вызывает image.recreate(w,h)
127 Вызывает image.recreate(w,h,1)
128 Вызывает image.recreate(w,h,fill_value,1)
```

<a id="sym-1657999"></a>

## boost::gil::ImageConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image.hpp, строка 146 · function

```
void boost::gil::ImageConcept::constraints()
```

AST · строки 146–155

```
148 Вызывает gil_function_requires<RandomAccess2DImageConcept<Image>>()
149 Вызывает gil_function_requires<MutableImageViewConcept<typename Image::view_t>>()
150 Операция — using coord_t = typename Image::coord_t;
151 Операция — static_assert(num_channels<Image>::value == mp11::mp_size<typename color_space_type<Image>::type>::value, "");
153 Операция — static_assert(std::is_same<coord_t, typename Image::x_coord_t>::value, "");
154 Операция — static_assert(std::is_same<coord_t, typename Image::y_coord_t>::value, "");
```

<a id="sym-1658000"></a>

## boost::gil::RandomAccessNDImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 105 · function

```
void boost::gil::RandomAccessNDImageViewConcept::constraints()
```

AST · строки 105–178

```
107 Вызывает gil_function_requires<Regular<View>>()
109 Операция — using value_type = typename View::value_type;
110 Операция — using reference = typename View::reference;
111 Операция — using pointer = typename View::pointer;
112 Операция — using difference_type = typename View::difference_type;
113 Операция — using const_t = typename View::const_t;
114 Операция — using point_t = typename View::point_t;
115 Операция — using locator = typename View::locator;
116 Операция — using iterator = typename View::iterator;
117 Операция — using const_iterator = typename View::const_iterator;
118 Операция — using reverse_iterator = typename View::reverse_iterator;
119 Операция — using size_type = typename View::size_type;
120 Объявляет — static const std::size_t N=View::num_dimensions;
122 Вызывает gil_function_requires<RandomAccessNDLocatorConcept<locator>>()
123 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<iterator>>()
124 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<reverse_iterator>>()
126 Операция — using first_it_type = typename View::template axis<0>::iterator;
127 Операция — using last_it_type = typename View::template axis<N-1>::iterator;
128 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<first_it_type>>()
129 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<last_it_type>>()
135 Вызывает gil_function_requires<PointNDConcept<point_t>>()
136 Операция — static_assert(point_t::num_dimensions == N, "");
137 Операция — static_assert(std::is_same < typename std::iterator_traits<first_it_type>::difference_type, typename point_t::template axis<0>::coord_t >::value, "");
142 Операция — static_assert(std::is_same < typename std::iterator_traits<last_it_type>::difference_type, typename point_t::template axis<N-1>::coord_t >::value, "");
148 Объявляет — point_t p;
149 Объявляет — locator lc;
150 Объявляет — iterator it;
151 Объявляет — reverse_iterator rit;
152 Объявляет — difference_type d;
152 Вызывает detail::initialize_it(d)
152 Вызывает ignore_unused_variable_warning(d)
154 Вызывает View(p,lc)
156 Записывает в p значение view.dimensions()
157 Записывает в lc значение view.pixels()
158 Объявляет — size_type sz = view.size();
158 Вызывает ignore_unused_variable_warning(sz)
159 Объявляет — bool is_contiguous = view.is_1d_traversable();
160 Вызывает ignore_unused_variable_warning(is_contiguous)
162 Записывает в it значение view.begin()
163 Записывает в it значение view.end()
164 Записывает в rit значение view.rbegin()
165 Записывает в rit значение view.rend()
167 Объявляет — reference r1 = view[d];
167 Вызывает ignore_unused_variable_warning(r1)
168 Объявляет — reference r2 = view(p);
168 Вызывает ignore_unused_variable_warning(r2)
171 Объявляет — first_it_type fi = view.template axis_iterator<0>(p);
172 Вызывает ignore_unused_variable_warning(fi)
173 Объявляет — last_it_type li = view.template axis_iterator<N-1>(p);
174 Вызывает ignore_unused_variable_warning(li)
176 Операция — using deref_t = PixelDereferenceAdaptorArchetype<typename View::value_type>;
177 Операция — using dtype = typename View::template add_deref<deref_t>::type;
```

